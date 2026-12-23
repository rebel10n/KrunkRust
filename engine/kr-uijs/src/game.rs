// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-uijs/src/game.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x1333a90 | source=crates/kr-uijs/src/game.rs:175 | blocks=69 | chunks=2
#[allow(dead_code)]
struct Locals1333A90 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: u64,
    a5: i64,
    a6: u64,
    ptr: i64,
    v10: i64,
    v11: u64,
    v12: u64,
    v13: i128,
    v14: i128,
    v15: i128,
    v18: i8,
    v19: i128,
    v20: i64,
    v21: i64,
    v22: i8,
    v23: i64,
    v24: bool,
    v25: i32,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i128,
    v30: i128,
    v31: i128,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i32,
    v36: i64,
    v37: i128,
    v39: i64,
    v40: i128,
    v41: i128,
    v42: i128,
    v43: i128,
    v44: i64,
    v46: i64,
    v47: i8,
    v48: i64,
    v49: i128,
    v50: i128,
    v51: i64,
    v52: i128,
    v53: i64,
    v54: u64,
    v55: i64,
    v56: i64,
    v7: i64,
    v9: i64,
}

// split-helper 1/2 | addr=0x1333a90 | source=crates/kr-uijs/src/game.rs:175 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1333a90_part0(l: &mut Locals1333A90, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1334830 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1334c80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1337410 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d99b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        0 => {
            return Some(if ((l.a4 as i64) >= (l.a2.wrapping_add(40_i64))) { 1 } else { 2 });
        }
        1 => {
            let _ = sub_172658(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(40_i64))]); 0_i64 }), 0_i64]);
            return Some(2);
        }
        2 => {
            l.v7 = ((l.a2.wrapping_add(32_i64)).wrapping_add((32_i64.wrapping_mul((l.a4 as i64)))));
            return Some(if (l.v7 != 0_i64) { 3 } else { 38 });
        }
        3 => {
            return Some(if ((l.a6 as i64) != 0_i64) { 4 } else { 10 });
        }
        4 => {
            l.v9 = (8_i64.wrapping_mul((l.a6 as i64)));
            l.v10 = 0_i64;
            return Some(5);
        }
        5 => {
            let _ = sub_1337410(&[0_i64, 0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a5.wrapping_add((8_i64.wrapping_mul(l.v10))))]); 0_i64 })]);
            return Some(if ((l.v40 as i64) != 255_i64) { 6 } else { 8 });
        }
        6 => {
            return Some(19);
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v10 = (l.v10 as i64).wrapping_add(1_i64) as i64;
            l.v9 = (l.v9 as i64).wrapping_sub(8_i64);
            return Some(if (l.v9 != 0_i64) { 5 } else { 9 });
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.v11 = ((l.v7.wrapping_add(24_i64)) as u64);
            return Some(if ((l.a6 as i64) < (l.v11 as i64)) { 11 } else { 17 });
        }
        11 => {
            l.v12 = ((l.a6 as i64) as u64);
            return Some(12);
        }
        12 => {
            l.v52 = ((((((l.v52 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i128);
            let _ = sub_1334c80(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v40 as i64) != 255_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(19);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(if ((l.v11 as i64) != 0_i64) { 12 } else { 16 });
        }
        16 => {
            return Some(17);
        }
        17 => {
            let _ = sub_1334830(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v40 as i64) != 255_i64) { 18 } else { 21 });
        }
        18 => {
            return Some(19);
        }
        19 => {
            let _ = ((l.a1.wrapping_add(64_i64)), l.v44);
            l.v13 = ((l.v40 as i64) as i128);
            l.v14 = ((l.v41 as i64) as i128);
            l.v15 = ((l.v42 as i64) as i128);
            let _ = ((l.a1.wrapping_add(48_i64)), (l.v43 as i64));
            let _ = ((l.a1.wrapping_add(32_i64)), (l.v15 as i64));
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v14 as i64));
            let _ = (l.a1, (l.v13 as i64));
            return None;
        }
        20 => {
            return Some(21);
        }
        21 => {
            let _ = ((l.v7.wrapping_add(24_i64)), (l.a6 as i64));
            l.v23 = l.v7;
            return Some(if ((l.v7 == -1_i64) || ({ let _ = ({ l.v24 = ((if ((l.v23.wrapping_add(8_i64)) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64); (l.v24 as i64) }); ({ let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v23.wrapping_add(8_i64))]); 0_i64 }); (!((l.v24 as i64) != 0_i64)) }) })) { 22 } else { 36 });
        }
        22 => {
            l.v25 = ((l.v7.wrapping_add(16_i64)) as i32);
            l.v26 = (l.v7.wrapping_add(8_i64));
            return Some(if (l.v26 == 0_i64) { 23 } else { 25 });
        }
        23 => {
            return Some(32);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(if (l.v26 == (0_i64.wrapping_add(1_i64))) { 26 } else { 30 });
        }
        26 => {
            l.v27 = malloc(&[0_i64]);
            return Some(if (l.v27 == 0_i64) { 27 } else { 28 });
        }
        27 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(28);
        }
        28 => {
            l.v28 = l.v27;
            let _ = ((l.v27.wrapping_add(1_i64)), 1_i64);
            l.v26 = (l.v27.wrapping_add(2_i64));
            let _ = ((l.v7.wrapping_add(8_i64)), l.v26);
            let _ = (l.v28, 2_i64);
            return Some(32);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v24 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v24 as i64) != 0_i64)) { 31 } else { 35 });
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v33 = l.a1;
            let _ = ((l.a1.wrapping_add(8_i64)), 7_i64);
            let _ = ((l.a1.wrapping_add(16_i64)), l.v23);
            let _ = ((l.a1.wrapping_add(24_i64)), l.v26);
            let _ = ((l.a1.wrapping_add(32_i64)), (l.v25 as i64));
            return Some(33);
        }
        33 => {
            let _ = (l.v33, -1_i64);
            return None;
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(36);
        }
        36 => {
            return Some(37);
        }
        37 => {
            let _ = BUG(&[]);
            return Some(38);
        }
        38 => {
            l.v46 = l.a2;
            let _ = sub_13d99b0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v18 = ((l.v47 as i64) as i8);
            return Some(if ((l.v47 as i64) != -1_i64) { 39 } else { 41 });
        }
        39 => {
            let _ = ((l.a1.wrapping_add(64_i64)), l.v51);
            l.v19 = ((l.v49 as i64) as i128);
            let _ = ((l.a1.wrapping_add(48_i64)), (l.v50 as i64));
            let _ = ((l.a1.wrapping_add(32_i64)), (l.v19 as i64));
            let _ = qmemcpy(&[(l.a1.wrapping_add(1_i64)), l.v48, 31_i64]);
            let _ = (l.a1, (l.v18 as i64));
            return None;
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0x1333a90 | source=crates/kr-uijs/src/game.rs:175 | blocks=40..69
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_1333a90_part1(l: &mut Locals1333A90, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13342e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1334800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1337410 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6ba9e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v39 = l.a1;
            return Some(if ((l.a6 as i64) == 0_i64) { 42 } else { 55 });
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v53 = (l.v48.wrapping_add(23_i64));
            l.v52 = ((l.v48.wrapping_add(7_i64)) as i128);
            l.v54 = ((l.a6 as i64) as u64);
            let _ = sub_13342e0(&[0_i64, (0_i64.wrapping_add(168_i64)), 0_i64]);
            l.v22 = ((l.v55.wrapping_add(0_i64)) as i8);
            return Some(if ((((l.v55.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 44 } else { 46 });
        }
        44 => {
            let _ = ((l.v39.wrapping_add(64_i64)), l.v56);
            let _ = ((l.v39.wrapping_add(48_i64)), (l.v55.wrapping_add(6_i64)));
            let _ = qmemcpy(&[(l.v39.wrapping_add(1_i64)), (l.v55.wrapping_add(1_i64)), 47_i64]);
            let _ = (l.v39, (l.v22 as i64));
            return None;
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v40 = ((l.v55.wrapping_add(1_i64)) as i128);
            let _ = ((l.v42 as i64), (l.v55.wrapping_add(5_i64)));
            l.v41 = ((l.v55.wrapping_add(3_i64)) as i128);
            return Some(if ((((l.v55.wrapping_add(1_i64)) as u8) as i64) == 7_i64) { 47 } else { 53 });
        }
        47 => {
            l.v34 = ((l.v40 as i64).wrapping_add(1_i64));
            return Some(if (((l.v40 as i64).wrapping_add(1_i64)) != -1_i64) { 48 } else { 52 });
        }
        48 => {
            l.v24 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v24 as i64) != 0_i64) { 49 } else { 51 });
        }
        49 => {
            return Some(37);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v35 = (DWORD2(&[(l.v41 as i64)]) as i32);
            l.v36 = sub_6ba9e0(&[0_i64]);
            let _ = sub_1334800(&[0_i64]);
            let _ = (l.v7, l.v34);
            let _ = ((l.v7.wrapping_add(8_i64)), l.v36);
            let _ = ((l.v7.wrapping_add(16_i64)), (l.v35 as i64));
            let _ = ((l.v7.wrapping_add(24_i64)), (l.a6 as i64));
            return Some(53);
        }
        53 => {
            l.v33 = l.v39;
            let _ = ((l.v39.wrapping_add(40_i64)), (l.v42 as i64));
            l.v37 = ((l.v40 as i64) as i128);
            let _ = ((l.v39.wrapping_add(24_i64)), (l.v41 as i64));
            let _ = ((l.v39.wrapping_add(8_i64)), (l.v37 as i64));
            return Some(33);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.ptr = (l.v48.wrapping_add(7_i64));
            l.v20 = (8_i64.wrapping_mul((l.a6 as i64)));
            l.v21 = 1_i64;
            return Some(56);
        }
        56 => {
            return Some(if true { 57 } else { 64 });
        }
        57 => {
            let _ = sub_1337410(&[0_i64, (0_i64.wrapping_add(7_i64)), 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a5.wrapping_add(((8_i64.wrapping_mul(l.v21)).wrapping_sub(8_i64))))]); 0_i64 })]);
            return Some(if ((l.v40 as i64) != 255_i64) { 58 } else { 60 });
        }
        58 => {
            return Some(64);
        }
        59 => {
            return Some(60);
        }
        60 => {
            l.v21 = (l.v21 as i64).wrapping_add(1_i64) as i64;
            l.v20 = (l.v20 as i64).wrapping_sub(8_i64);
            return Some(if (l.v20 == 0_i64) { 61 } else { 63 });
        }
        61 => {
            return Some(43);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(56);
        }
        64 => {
            let _ = ((l.v39.wrapping_add(64_i64)), l.v44);
            l.v29 = ((l.v40 as i64) as i128);
            l.v30 = ((l.v41 as i64) as i128);
            l.v31 = ((l.v42 as i64) as i128);
            let _ = ((l.v39.wrapping_add(48_i64)), (l.v43 as i64));
            let _ = ((l.v39.wrapping_add(32_i64)), (l.v31 as i64));
            let _ = ((l.v39.wrapping_add(16_i64)), (l.v30 as i64));
            let _ = (l.v39, (l.v29 as i64));
            let _ = sub_13cdfd0(&[(0_i64.wrapping_add(7_i64))]);
            l.v32 = l.ptr;
            return Some(if (l.ptr != -1_i64) { 65 } else { 68 });
        }
        65 => {
            l.v24 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v24 as i64) != 0_i64) { 66 } else { 67 });
        }
        66 => {
            let _ = free(&[0_i64]);
            return Some(67);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x1333a90 | size=1063B | source=crates/kr-uijs/src/game.rs:175
// attributed_module=kr_uijs::game | attr_crate=kr-uijs | attr_source=crates/kr-uijs/src/game.rs:175 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_1333a90(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u64, mut a5: i64, mut a6: u64) {
    let mut l = Locals1333A90 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        ptr: 0_i64,
        v10: 0_i64,
        v11: 0_u64,
        v12: 0_u64,
        v13: 0_i128,
        v14: 0_i128,
        v15: 0_i128,
        v18: 0_i8,
        v19: 0_i128,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i8,
        v23: 0_i64,
        v24: false,
        v25: 0_i32,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i128,
        v30: 0_i128,
        v31: 0_i128,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i32,
        v36: 0_i64,
        v37: 0_i128,
        v39: 0_i64,
        v40: 0_i128,
        v41: 0_i128,
        v42: 0_i128,
        v43: 0_i128,
        v44: 0_i64,
        v46: 0_i64,
        v47: 0_i8,
        v48: 0_i64,
        v49: 0_i128,
        v50: 0_i128,
        v51: 0_i64,
        v52: 0_i128,
        v53: 0_i64,
        v54: 0_u64,
        v55: 0_i64,
        v56: 0_i64,
        v7: 0_i64,
        v9: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_1333a90_part0(&mut l, _pc),
            1 => sub_1333a90_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x62ef00 | source=crates/kr-uijs/src/game.rs:175 | blocks=223 | chunks=6
#[allow(dead_code)]
struct Locals62EF00 {
    a1: u64,
    a2: i64,
    ptr: i64,
    result: i64,
    si128: i128,
    v10: i64,
    v100: i32,
    v101: i64,
    v102: i8,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i32,
    v108: i64,
    v109: i64,
    v11: f64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i128,
    v116: i128,
    v117: i128,
    v118: i128,
    v119: i64,
    v12: f64,
    v120: f64,
    v121: i32,
    v122: i128,
    v123: i32,
    v124: i64,
    v125: i128,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i128,
    v133: i128,
    v134: i128,
    v135: i128,
    v136: u64,
    v137: i64,
    v138: i64,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: i64,
    v142: i64,
    v143: i128,
    v144: i128,
    v145: i128,
    v146: i64,
    v147: f64,
    v148: f64,
    v149: f32,
    v15: i64,
    v150: f64,
    v151: i32,
    v152: f64,
    v153: i64,
    v154: i128,
    v155: i64,
    v156: i128,
    v157: i64,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: i8,
    v161: i32,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: i64,
    v166: i128,
    v167: i64,
    v168: i128,
    v169: u64,
    v17: i64,
    v170: f64,
    v171: i128,
    v172: i64,
    v173: u64,
    v174: i64,
    v176: f64,
    v177: i64,
    v178: i64,
    v179: i32,
    v18: i64,
    v180: i64,
    v181: i64,
    v183: i64,
    v184: i128,
    v185: i128,
    v186: i64,
    v187: i128,
    v188: i64,
    v189: i64,
    v19: f64,
    v190: f64,
    v191: f64,
    v192: f64,
    v193: f64,
    v194: i64,
    v195: i64,
    v196: i128,
    v197: i64,
    v199: i64,
    v20: f64,
    v200: i128,
    v201: i128,
    v202: i64,
    v203: i128,
    v204: i128,
    v205: i64,
    v206: i64,
    v207: i64,
    v208: u64,
    v209: i64,
    v21: u64,
    v210: i128,
    v211: i128,
    v212: i64,
    v213: i64,
    v214: i64,
    v215: i128,
    v216: i64,
    v217: i8,
    v218: i64,
    v219: i128,
    v22: i128,
    v220: i64,
    v221: i8,
    v222: i64,
    v223: i64,
    v224: i128,
    v225: i64,
    v226: i8,
    v227: i64,
    v228: i64,
    v229: i128,
    v23: f64,
    v230: i64,
    v231: i8,
    v232: i64,
    v233: i64,
    v234: i128,
    v235: i64,
    v236: i128,
    v237: i128,
    v238: i128,
    v239: i128,
    v24: f64,
    v240: i128,
    v241: i128,
    v242: i128,
    v243: i8,
    v244: i64,
    v245: i64,
    v25: f64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: i64,
    v31: i128,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: f64,
    v36: f64,
    v37: i128,
    v38: i128,
    v39: i128,
    v40: i128,
    v41: u64,
    v42: f64,
    v43: i128,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i128,
    v51: f64,
    v52: i128,
    v53: i128,
    v54: i128,
    v55: i128,
    v56: i128,
    v57: i128,
    v58: f64,
    v59: f64,
    v6: i64,
    v60: i32,
    v61: i128,
    v62: f64,
    v63: i128,
    v65: i32,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: f64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: f64,
    v74: i128,
    v75: i128,
    v77: i64,
    v78: i64,
    v79: u64,
    v8: i64,
    v80: f64,
    v81: f64,
    v82: u64,
    v83: i64,
    v84: f64,
    v85: i64,
    v86: u64,
    v87: i64,
    v88: i64,
    v89: i8,
    v9: i64,
    v90: u64,
    v91: u64,
    v92: i8,
    v93: i128,
    v94: i32,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: bool,
    _ret: i64,
}

// split-helper 1/6 | addr=0x62ef00 | source=crates/kr-uijs/src/game.rs:175 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_62ef00_part0(l: &mut Locals62EF00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andnot_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtepi32_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtps_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_slli_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_srai_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1333a90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16f4262 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e5100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62e0d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            // __m256i v182;
            // __m256i v198;
            l.result = sub_62e0d0(&[]);
            return Some(if (l.result == 0_i64) { 1 } else { 221 });
        }
        1 => {
            l.v19 = (sub_b68380(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) as f64);
            l.v193 = ((l.v19 as i64) as f64);
            return Some(if (((l.a1 as i64).wrapping_add(7600_i64)) == -1_i64) { 2 } else { 4 });
        }
        2 => {
            return Some(105);
        }
        3 => {
            return Some(4);
        }
        4 => {
            l.v21 = (((l.a1 as i64).wrapping_add(7600_i64)) as u64);
            let _ = (l.v163, ((l.a1 as i64).wrapping_add(7600_i64)));
            let _ = (((l.a1 as i64).wrapping_add(7600_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(7608_i64)), 8_i64);
            l.v22 = (_mm_cvtps_pd(&[(l.a2.wrapping_add(204_i64))]) as i128);
            let _ = (((l.a1 as i64).wrapping_add(7616_i64)), 0_i64);
            l.v23 = ((l.a2.wrapping_add(212_i64)) as f64);
            let _ = ((l.v163.wrapping_add(2_i64)), 0_i64);
            l.v24 = ((l.a2.wrapping_add(248_i64)) as f64);
            l.v25 = ((l.a2.wrapping_add(216_i64)) as f64);
            l.v26 = (l.v163.wrapping_add(0_i64));
            return Some(if ((l.v163.wrapping_add(0_i64)) <= 0_i64) { 5 } else { 6 });
        }
        5 => {
            l.v166 = ((l.v22 as i64) as i128);
            let _ = (((l.v168 as i64).wrapping_add(0_i64)), (l.v23 as i64));
            let _ = ((l.v171 as i64), (l.v24 as i64));
            l.v170 = ((l.v25 as i64) as f64);
            let _ = sub_1e5100(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v25 = ((l.v170 as i64) as f64);
            l.v24 = ((l.v171 as i64) as f64);
            l.v23 = (((l.v168 as i64).wrapping_add(0_i64)) as f64);
            l.v22 = ((l.v166 as i64) as i128);
            l.v26 = (l.v163.wrapping_add(0_i64));
            l.v27 = (l.v163.wrapping_add(2_i64));
            return Some(7);
        }
        6 => {
            l.v27 = 0_i64;
            return Some(7);
        }
        7 => {
            l.v28 = (l.v163.wrapping_add(1_i64));
            let _ = (((l.v163.wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_mul(l.v27)))), (l.v22 as i64));
            let _ = ((l.v28.wrapping_add((l.v27.wrapping_add(2_i64)))), (l.v23 as i64));
            let _ = ((l.v28.wrapping_add((l.v27.wrapping_add(3_i64)))), (l.v24 as i64));
            let _ = ((l.v28.wrapping_add((l.v27.wrapping_add(4_i64)))), (l.v25 as i64));
            l.v29 = (l.v27.wrapping_add(5_i64));
            let _ = ((l.v163.wrapping_add(2_i64)), l.v29);
            return Some(if ((l.v26.wrapping_sub(l.v29)) <= 2_i64) { 8 } else { 9 });
        }
        8 => {
            let _ = sub_1e5100(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v29 = (l.v163.wrapping_add(2_i64));
            l.v26 = (l.v163.wrapping_add(0_i64));
            l.v28 = (l.v163.wrapping_add(1_i64));
            return Some(9);
        }
        9 => {
            let _ = ((l.v28.wrapping_add(l.v29)), _mm_cvtps_pd(&[(l.a2.wrapping_add(220_i64))]));
            let _ = ((l.v28.wrapping_add((l.v29.wrapping_add(2_i64)))), (l.a2.wrapping_add(228_i64)));
            l.v30 = (l.v29.wrapping_add(3_i64));
            let _ = ((l.v163.wrapping_add(2_i64)), l.v30);
            l.v31 = (_mm_cvtps_pd(&[(l.a2.wrapping_add(232_i64))]) as i128);
            return Some(if ((l.v26.wrapping_sub(l.v30)) <= 1_i64) { 10 } else { 11 });
        }
        10 => {
            l.v166 = ((l.v31 as i64) as i128);
            let _ = sub_1e5100(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(0_i64))]);
            l.v31 = ((l.v166 as i64) as i128);
            l.v28 = (l.v163.wrapping_add(1_i64));
            l.v30 = (l.v163.wrapping_add(2_i64));
            return Some(11);
        }
        11 => {
            let _ = ((l.v28.wrapping_add(l.v30)), (l.v31 as i64));
            l.v32 = (l.v30.wrapping_add(2_i64));
            let _ = ((l.v163.wrapping_add(2_i64)), l.v32);
            return Some(if (((l.v163.wrapping_add(0_i64)).wrapping_sub(l.v32)) <= (0_i64.wrapping_add(6_i64))) { 12 } else { 13 });
        }
        12 => {
            let _ = sub_1e5100(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(0_i64))]);
            l.v32 = (l.v163.wrapping_add(2_i64));
            return Some(13);
        }
        13 => {
            l.v33 = (l.v163.wrapping_add(1_i64));
            let _ = (((l.v163.wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_mul(l.v32)))), _mm_cvtps_pd(&[(l.a2.wrapping_add(112_i64))]));
            let _ = ((l.v33.wrapping_add(((8_i64.wrapping_mul(l.v32)).wrapping_add(16_i64)))), _mm_cvtps_pd(&[(l.a2.wrapping_add(120_i64))]));
            let _ = ((l.v33.wrapping_add(((8_i64.wrapping_mul(l.v32)).wrapping_add(32_i64)))), _mm_cvtps_pd(&[(l.a2.wrapping_add(128_i64))]));
            let _ = ((l.v33.wrapping_add(((8_i64.wrapping_mul(l.v32)).wrapping_add(48_i64)))), _mm_cvtps_pd(&[(l.a2.wrapping_add(136_i64))]));
            let _ = ((l.v33.wrapping_add(((8_i64.wrapping_mul(l.v32)).wrapping_add(64_i64)))), _mm_cvtps_pd(&[(l.a2.wrapping_add(144_i64))]));
            let _ = ((l.v33.wrapping_add(((8_i64.wrapping_mul(l.v32)).wrapping_add(80_i64)))), _mm_cvtps_pd(&[(l.a2.wrapping_add(152_i64))]));
            let _ = ((l.v33.wrapping_add(((8_i64.wrapping_mul(l.v32)).wrapping_add(96_i64)))), _mm_cvtps_pd(&[(l.a2.wrapping_add(160_i64))]));
            let _ = ((l.v33.wrapping_add(((8_i64.wrapping_mul(l.v32)).wrapping_add(112_i64)))), _mm_cvtps_pd(&[(l.a2.wrapping_add(168_i64))]));
            l.v34 = (l.v32.wrapping_add(16_i64));
            l.v35 = ((l.a2.wrapping_add(240_i64)) as f64);
            let _ = ((l.v163.wrapping_add(2_i64)), l.v34);
            l.v36 = ((l.a2.wrapping_add(244_i64)) as f64);
            l.v37 = (_mm_loadu_si128(&[(l.a2.wrapping_add(96_i64))]) as i128);
            l.v33 = (((((l.v33 as i64) >> 32) << 32) | ((_mm_movemask_ps(&[_mm_slli_epi32(&[(l.v37 as i64), 31_i64])]) as u32) as i64)));
            l.v38 = (_mm_srai_epi32(&[_mm_slli_epi32(&[_mm_shuffle_epi32(&[_mm_unpacklo_epi64(&[_mm_cvtsi32_si128(&[l.v33]), _mm_cvtsi32_si128(&[(if ((l.v33 & 4_i64) != 0_i64) { 1_i64 } else { 0_i64 })])]), 160_i64]), 31_i64]), 31_i64]) as i128);
            l.v39 = (_mm_and_si128(&[_mm_cvtepi32_pd(&[_mm_shuffle_epi32(&[(l.v37 as i64), 237_i64])]), (l.v38 as i64)]) as i128);
            l.v40 = (_mm_or_si128(&[_mm_andnot_si128(&[(l.v38 as i64), 0_i64]), (l.v39 as i64)]) as i128);
            return Some(if (((l.v163.wrapping_add(0_i64)).wrapping_sub(l.v34)) <= (0_i64.wrapping_add(3_i64))) { 14 } else { 15 });
        }
        14 => {
            let _ = (((l.v166 as i64).wrapping_add(0_i64)), (l.v35 as i64));
            let _ = (((l.v168 as i64).wrapping_add(0_i64)), (l.v36 as i64));
            l.v171 = ((l.v40 as i64) as i128);
            let _ = sub_1e5100(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v40 = (_mm_load_si128(&[(l.v171 as i64)]) as i128);
            l.v36 = (((l.v168 as i64).wrapping_add(0_i64)) as f64);
            l.v35 = (((l.v166 as i64).wrapping_add(0_i64)) as f64);
            l.v34 = (l.v163.wrapping_add(2_i64));
            return Some(15);
        }
        15 => {
            l.v41 = (((l.a1 as i64).wrapping_add(9632_i64)) as u64);
            l.v42 = ((l.v163.wrapping_add(1_i64)) as f64);
            let _ = (((l.v163.wrapping_add(1_i64)).wrapping_add(l.v34)), (l.v35 as i64));
            let _ = (((l.v42 as i64).wrapping_add(((8_i64.wrapping_mul(l.v34)).wrapping_add(8_i64)))), (l.v36 as i64));
            let _ = (((l.v42 as i64).wrapping_add(((8_i64.wrapping_mul(l.v34)).wrapping_add(16_i64)))), (l.v40 as i64));
            let _ = sub_1333a90(&[0_i64, (0_i64.wrapping_add(7600_i64)), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.a1 as i64).wrapping_add(9840_i64))]); 0_i64 }), 0_i64, 0_i64, (0_i64.wrapping_add(4_i64))]);
            return Some(if ((l.v217 as i64) != -1_i64) { 16 } else { 21 });
        }
        16 => {
            let _ = ((l.v167.wrapping_add(8_i64)), l.v220);
            l.v43 = (_mm_loadu_si128(&[(l.v218.wrapping_add(31_i64))]) as i128);
            let _ = ((l.v167.wrapping_add(6_i64)), (l.v219 as i64));
            let _ = qmemcpy(&[(l.v167.wrapping_add(1_i64)), l.v218, 32_i64]);
            let _ = ((l.v167.wrapping_add(4_i64)), (l.v43 as i64));
            let _ = ((((l.v167.wrapping_add(0_i64)) as u8) as i64), (l.v217 as i64));
            return Some(if ((l.v163.wrapping_add(0_i64)) == 0_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(97);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(110);
        }
        20 => {
            return Some(21);
        }
        21 => {
            let _ = qmemcpy(&[l.v209, (l.v218.wrapping_add(7_i64)), 40_i64]);
            let _ = ((l.v163.wrapping_add(2_i64)), 0_i64);
            l.v181 = l.a2;
            l.v44 = (l.a2.wrapping_add(16_i64));
            l.v180 = ((l.a1 as i64).wrapping_add(7600_i64));
            l.v173 = ((l.a1 as i64) as u64);
            l.v169 = (((l.a1 as i64).wrapping_add(9632_i64)) as u64);
            return Some(if (l.v44 != 0_i64) { 22 } else { 34 });
        }
        22 => {
            l.v45 = malloc(&[(0_i64.wrapping_mul(l.v44))]);
            return Some(if (l.v45 == 0_i64) { 23 } else { 25 });
        }
        23 => {
            let _ = sub_16c973(&[0_i64, (0_i64.wrapping_mul(l.v44))]);
            return Some(220);
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v174 = (2_i64.wrapping_mul(l.v44));
            l.ptr = l.v45;
            l.v176 = (((0.0_f64).to_bits() as i64) as f64);
            l.v46 = (l.v181.wrapping_add(8_i64));
            let _ = (((l.v168 as i64).wrapping_add(0_i64)), (l.v163.wrapping_add(0_i64)));
            l.v47 = 0_i64;
            l.v48 = 0_i64;
            let _ = (((l.v171 as i64).wrapping_add(0_i64)), (l.v44.wrapping_shl((7_i64 as u32))));
            return Some(26);
        }
        26 => {
            l.v50 = (_mm_cvtepi32_pd(&[(l.v46.wrapping_add((l.v48.wrapping_add(56_i64))))]) as i128);
            l.v51 = ((l.v46.wrapping_add((l.v48.wrapping_add(64_i64)))) as f64);
            l.v52 = (_mm_cvtepi32_pd(&[_mm_unpacklo_epi16(&[_mm_unpacklo_epi8(&[_mm_loadl_epi64(&[(l.v46.wrapping_add((l.v48.wrapping_add(120_i64))))]), 0_i64]), 0_i64])]) as i128);
            l.v53 = (_mm_cvtps_pd(&[(l.v46.wrapping_add((l.v48.wrapping_add(68_i64))))]) as i128);
            l.v54 = (_mm_cvtps_pd(&[(l.v46.wrapping_add((l.v48.wrapping_add(76_i64))))]) as i128);
            l.v55 = (_mm_cvtps_pd(&[(l.v46.wrapping_add((l.v48.wrapping_add(84_i64))))]) as i128);
            l.v56 = (_mm_cvtps_pd(&[(l.v46.wrapping_add((l.v48.wrapping_add(92_i64))))]) as i128);
            l.v57 = (_mm_cvtepi32_pd(&[(l.v46.wrapping_add((l.v48.wrapping_add(104_i64))))]) as i128);
            l.v58 = ((l.v46.wrapping_add((l.v48.wrapping_add(100_i64)))) as f64);
            l.v59 = ((l.v46.wrapping_add((l.v48.wrapping_add(112_i64)))) as f64);
            l.v60 = ((l.v46.wrapping_add((l.v48.wrapping_add(122_i64)))) as i32);
            l.v61 = (_mm_cvtps_pd(&[_mm_unpacklo_ps(&[(l.v46.wrapping_add((l.v48.wrapping_add(116_i64)))), (l.v46.wrapping_add((l.v48.wrapping_add(48_i64))))])]) as i128);
            l.v62 = ((l.v46.wrapping_add((l.v48.wrapping_add(52_i64)))) as f64);
            l.v63 = (_mm_unpacklo_epi16(&[_mm_unpacklo_epi8(&[_mm_cvtsi32_si128(&[(l.v46.wrapping_add((l.v48.wrapping_add(123_i64))))]), 0_i64]), 0_i64]) as i128);
            l.si128 = (_mm_cvtepi32_pd(&[(l.v63 as i64)]) as i128);
            l.v65 = ((l.v46.wrapping_add((l.v48.wrapping_add(125_i64)))) as i32);
            return Some(if ((((l.v168 as i64).wrapping_add(0_i64)).wrapping_sub(l.v47)) <= 23_i64) { 27 } else { 28 });
        }
        27 => {
            l.v166 = ((l.v50 as i64) as i128);
            l.v170 = ((l.v51 as i64) as f64);
            let _ = (l.v189, (l.v52 as i64));
            l.v242 = ((l.v53 as i64) as i128);
            l.v241 = ((l.v54 as i64) as i128);
            l.v240 = ((l.v55 as i64) as i128);
            l.v239 = ((l.v56 as i64) as i128);
            l.v238 = ((l.v57 as i64) as i128);
            l.v192 = ((l.v59 as i64) as f64);
            l.v191 = ((l.v58 as i64) as f64);
            l.v237 = ((l.v61 as i64) as i128);
            l.v190 = ((l.v62 as i64) as f64);
            l.v236 = ((l.si128 as i64) as i128);
            let _ = sub_1e5100(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.si128 = (_mm_load_si128(&[(l.v236 as i64)]) as i128);
            l.v62 = ((l.v190 as i64) as f64);
            l.v61 = ((l.v237 as i64) as i128);
            l.v58 = ((l.v191 as i64) as f64);
            l.v59 = ((l.v192 as i64) as f64);
            l.v57 = ((l.v238 as i64) as i128);
            l.v56 = ((l.v239 as i64) as i128);
            l.v55 = ((l.v240 as i64) as i128);
            l.v54 = ((l.v241 as i64) as i128);
            l.v53 = ((l.v242 as i64) as i128);
            l.v52 = (l.v189 as i128);
            l.v51 = ((l.v170 as i64) as f64);
            l.v50 = ((l.v166 as i64) as i128);
            l.v47 = (l.v163.wrapping_add(2_i64));
            let _ = (((l.v168 as i64).wrapping_add(0_i64)), (l.v163.wrapping_add(0_i64)));
            l.v42 = ((l.v163.wrapping_add(1_i64)) as f64);
            return Some(28);
        }
        28 => {
            let _ = (((l.v42 as i64).wrapping_add((8_i64.wrapping_mul(l.v47)))), (l.v50 as i64));
            let _ = (((l.v42 as i64).wrapping_add(((8_i64.wrapping_mul(l.v47)).wrapping_add(16_i64)))), (l.v51 as i64));
            let _ = (((l.v42 as i64).wrapping_add(((8_i64.wrapping_mul(l.v47)).wrapping_add(24_i64)))), (l.v52 as i64));
            let _ = (((l.v42 as i64).wrapping_add(((8_i64.wrapping_mul(l.v47)).wrapping_add(40_i64)))), (l.v53 as i64));
            let _ = (((l.v42 as i64).wrapping_add(((8_i64.wrapping_mul(l.v47)).wrapping_add(56_i64)))), (l.v54 as i64));
            let _ = (((l.v42 as i64).wrapping_add(((8_i64.wrapping_mul(l.v47)).wrapping_add(72_i64)))), (l.v55 as i64));
            let _ = (((l.v42 as i64).wrapping_add(((8_i64.wrapping_mul(l.v47)).wrapping_add(88_i64)))), (l.v56 as i64));
            let _ = (((l.v42 as i64).wrapping_add(((8_i64.wrapping_mul(l.v47)).wrapping_add(104_i64)))), (l.v58 as i64));
            let _ = (((l.v42 as i64).wrapping_add(((8_i64.wrapping_mul(l.v47)).wrapping_add(112_i64)))), (l.v57 as i64));
            let _ = (((l.v42 as i64).wrapping_add(((8_i64.wrapping_mul(l.v47)).wrapping_add(128_i64)))), (l.v59 as i64));
            let _ = (((l.v42 as i64).wrapping_add(((8_i64.wrapping_mul(l.v47)).wrapping_add(136_i64)))), (l.v60 as i64));
            let _ = (((l.v42 as i64).wrapping_add(((8_i64.wrapping_mul(l.v47)).wrapping_add(144_i64)))), (l.v61 as i64));
            let _ = (((l.v42 as i64).wrapping_add(((8_i64.wrapping_mul(l.v47)).wrapping_add(160_i64)))), (l.v62 as i64));
            let _ = (((l.v42 as i64).wrapping_add(((8_i64.wrapping_mul(l.v47)).wrapping_add(168_i64)))), (l.si128 as i64));
            let _ = (((l.v166 as i64).wrapping_add(0_i64)), (l.v42 as i64));
            let _ = (((l.v42 as i64).wrapping_add(((8_i64.wrapping_mul(l.v47)).wrapping_add(184_i64)))), (l.v65 as i64));
            l.v47 = (l.v47.wrapping_add(24_i64));
            let _ = ((l.v163.wrapping_add(2_i64)), l.v47);
            l.v66 = (l.v46.wrapping_add((l.v48.wrapping_add(8_i64))));
            l.v67 = (l.v46.wrapping_add((l.v48.wrapping_add(16_i64))));
            l.v68 = l.v174;
            l.v69 = ((l.v176 as i64) as f64);
            return Some(if ((l.v176 as i64) == l.v174) { 29 } else { 30 });
        }
        29 => {
            let _ = sub_16f4262(&[0_i64]);
            l.v68 = l.v174;
            return Some(30);
        }
        30 => {
            l.v70 = l.ptr;
            l.v71 = (16_i64.wrapping_mul((l.v69 as i64)));
            let _ = ((l.ptr.wrapping_add(l.v71)), l.v66);
            let _ = ((l.v70.wrapping_add((l.v71.wrapping_add(8_i64)))), l.v67);
            let _ = ((l.v176 as i64), ((l.v69 as i64).wrapping_add(1_i64)));
            l.v72 = (l.v46.wrapping_add((l.v48.wrapping_add(32_i64))));
            l.v73 = ((l.v46.wrapping_add((l.v48.wrapping_add(40_i64)))) as f64);
            return Some(if (((l.v69 as i64).wrapping_add(1_i64)) == l.v68) { 31 } else { 32 });
        }
        31 => {
            l.v170 = ((l.v46.wrapping_add((l.v48.wrapping_add(40_i64)))) as f64);
            let _ = sub_16f4262(&[0_i64]);
            l.v73 = ((l.v170 as i64) as f64);
            l.v70 = l.ptr;
            return Some(32);
        }
        32 => {
            l.v49 = (16_i64.wrapping_mul(((l.v69 as i64).wrapping_add(1_i64))));
            let _ = ((l.v70.wrapping_add(l.v49)), l.v72);
            let _ = ((l.v70.wrapping_add((l.v49.wrapping_add(8_i64)))), (l.v73 as i64));
            let _ = ((l.v176 as i64), ((l.v69 as i64).wrapping_add(2_i64)));
            l.v48 = (l.v48 as i64).wrapping_add(128_i64);
            l.v42 = (((l.v166 as i64).wrapping_add(0_i64)) as f64);
            return Some(if (((l.v171 as i64).wrapping_add(0_i64)) != l.v48) { 26 } else { 33 });
        }
        33 => {
            l.v42 = ((l.v163.wrapping_add(1_i64)) as f64);
            l.a1 = ((l.v173 as i64) as u64);
            l.v41 = ((l.v169 as i64) as u64);
            l.v21 = (l.v180 as u64);
            return Some(35);
        }
        34 => {
            l.v174 = 0_i64;
            l.ptr = 0_i64;
            l.v176 = (((0.0_f64).to_bits() as i64) as f64);
            l.v47 = 0_i64;
            return Some(35);
        }
        35 => {
            let _ = sub_1333a90(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.a1 as i64).wrapping_add(9840_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v221 as i64) != -1_i64) { 36 } else { 41 });
        }
        36 => {
            let _ = ((l.v167.wrapping_add(8_i64)), l.v225);
            l.v74 = (_mm_loadu_si128(&[(l.v222.wrapping_add(31_i64))]) as i128);
            let _ = ((l.v167.wrapping_add(6_i64)), (l.v224 as i64));
            let _ = qmemcpy(&[(l.v167.wrapping_add(1_i64)), l.v222, 32_i64]);
            let _ = ((l.v167.wrapping_add(4_i64)), (l.v74 as i64));
            let _ = ((((l.v167.wrapping_add(0_i64)) as u8) as i64), (l.v221 as i64));
            return Some(if (l.v174 == 0_i64) { 37 } else { 39 });
        }
        37 => {
            return Some(95);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(113);
        }
        _ => None,
    }
}

// split-helper 2/6 | addr=0x62ef00 | source=crates/kr-uijs/src/game.rs:175 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_62ef00_part1(l: &mut Locals62EF00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1333ec0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1334830 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1334c80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v212 = l.v223;
            l.v211 = ((l.v222.wrapping_add(23_i64)) as i128);
            l.v210 = ((l.v222.wrapping_add(7_i64)) as i128);
            l.v82 = (((l.a1 as i64).wrapping_add(7640_i64)) as u64);
            return Some(if ((l.v82 as i64) >= 3_i64) { 42 } else { 219 });
        }
        42 => {
            l.v83 = l.ptr;
            l.v84 = ((l.v176 as i64) as f64);
            l.v85 = ((l.a1 as i64).wrapping_add(7632_i64));
            let _ = (((l.v168 as i64).wrapping_add(0_i64)), (l.v85.wrapping_add(64_i64)));
            let _ = (((l.v171 as i64).wrapping_add(0_i64)), l.v85);
            return Some(if ((l.v85.wrapping_add(64_i64)) != 0_i64) { 43 } else { 185 });
        }
        43 => {
            let _ = (((l.v166 as i64).wrapping_add(0_i64)), (l.v42 as i64));
            l.v86 = ((l.v176 as i64) as u64);
            return Some(if ((l.v176 as i64) != ((0.0_f64).to_bits() as i64)) { 44 } else { 50 });
        }
        44 => {
            l.v87 = (l.ptr.wrapping_add((16_i64.wrapping_mul((l.v176 as i64)))));
            l.v88 = 0_i64;
            return Some(45);
        }
        45 => {
            let _ = sub_1333ec0(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64, ({ let _ = (0_i64, [(l.v83.wrapping_add(1_i64))]); 0_i64 })]);
            l.v89 = ((l.v167.wrapping_add(0_i64)) as i8);
            return Some(if ((((l.v167.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 46 } else { 48 });
        }
        46 => {
            return Some(61);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v88 = (l.v88 as i64).wrapping_add(1_i64) as i64;
            l.v83 = (l.v83 as i64).wrapping_add(16_i64);
            return Some(if (l.v83 != l.v87) { 45 } else { 49 });
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v90 = ((((l.v171 as i64).wrapping_add(0_i64)).wrapping_add(88_i64)) as u64);
            return Some(if ((l.v86 as i64) < (l.v90 as i64)) { 51 } else { 64 });
        }
        51 => {
            l.v91 = ((l.v86 as i64) as u64);
            return Some(52);
        }
        52 => {
            return Some(if true { 53 } else { 60 });
        }
        53 => {
            l.v184 = ((((((l.v184 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i128);
            let _ = sub_1334c80(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64]);
            l.v89 = ((l.v167.wrapping_add(0_i64)) as i8);
            return Some(if ((((l.v167.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 54 } else { 56 });
        }
        54 => {
            return Some(60);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(if ((l.v90 as i64) == 0_i64) { 57 } else { 59 });
        }
        57 => {
            return Some(65);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(52);
        }
        60 => {
            return Some(61);
        }
        61 => {
            let _ = ((l.v165.wrapping_add(3_i64)), ((((l.v167.wrapping_add(0_i64)) as u64) >> 32) as i64));
            let _ = (l.v165, (l.v167.wrapping_add(1_i64)));
            l.v92 = ((l.v167.wrapping_add(1_i64)) as i8);
            let _ = ((l.v164.wrapping_add(0_i64)), ((l.v167.wrapping_add(1_i64)).wrapping_add(1_i64)));
            let _ = ((l.v164.wrapping_add(3_i64)), ((((l.v167.wrapping_add(1_i64)) as u64) >> 32) as i64));
            l.v93 = ((l.v167.wrapping_add(2_i64)) as i128);
            l.v94 = ((l.v167.wrapping_add(4_i64)) as i32);
            let _ = qmemcpy(&[l.v177, ((l.v167.wrapping_add(4_i64)).wrapping_add(4_i64)), 36_i64]);
            l.a1 = ((l.v173 as i64) as u64);
            return Some(62);
        }
        62 => {
            l.v41 = ((l.v169 as i64) as u64);
            return Some(67);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(65);
        }
        65 => {
            let _ = sub_1334830(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64]);
            l.v89 = ((l.v167.wrapping_add(0_i64)) as i8);
            l.v41 = ((l.v169 as i64) as u64);
            return Some(if ((((l.v167.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 66 } else { 69 });
        }
        66 => {
            let _ = ((l.v165.wrapping_add(3_i64)), ((((l.v167.wrapping_add(0_i64)) as u64) >> 32) as i64));
            let _ = (l.v165, (l.v167.wrapping_add(1_i64)));
            l.v92 = ((l.v167.wrapping_add(1_i64)) as i8);
            let _ = ((l.v164.wrapping_add(0_i64)), ((l.v167.wrapping_add(1_i64)).wrapping_add(1_i64)));
            let _ = ((l.v164.wrapping_add(3_i64)), ((((l.v167.wrapping_add(1_i64)) as u64) >> 32) as i64));
            l.v93 = ((l.v167.wrapping_add(2_i64)) as i128);
            l.v94 = ((l.v167.wrapping_add(4_i64)) as i32);
            let _ = qmemcpy(&[l.v177, ((l.v167.wrapping_add(4_i64)).wrapping_add(4_i64)), 36_i64]);
            l.a1 = ((l.v173 as i64) as u64);
            return Some(67);
        }
        67 => {
            l.v42 = (((l.v166 as i64).wrapping_add(0_i64)) as f64);
            return Some(187);
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v97 = ((l.v171 as i64).wrapping_add(0_i64));
            let _ = ((((l.v171 as i64).wrapping_add(0_i64)).wrapping_add(88_i64)), (l.v86 as i64));
            l.v98 = (l.v97.wrapping_add(64_i64));
            l.a1 = ((l.v173 as i64) as u64);
            l.v42 = (((l.v166 as i64).wrapping_add(0_i64)) as f64);
            return Some(if ((l.v98 == -1_i64) || ({ let _ = ({ l.v99 = ((if ((l.v98.wrapping_add(8_i64)) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64); (l.v99 as i64) }); ({ let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v98.wrapping_add(8_i64))]); 0_i64 }); (!((l.v99 as i64) != 0_i64)) }) })) { 70 } else { 183 });
        }
        70 => {
            l.v100 = ((((l.v171 as i64).wrapping_add(0_i64)).wrapping_add(80_i64)) as i32);
            l.v101 = (((l.v171 as i64).wrapping_add(0_i64)).wrapping_add(72_i64));
            l.v102 = (7_i64 as i8);
            return Some(if (l.v101 != 0_i64) { 71 } else { 80 });
        }
        71 => {
            return Some(if (l.v101 == (0_i64.wrapping_add(1_i64))) { 72 } else { 75 });
        }
        72 => {
            l.v103 = malloc(&[0_i64]);
            return Some(if (l.v103 == 0_i64) { 73 } else { 74 });
        }
        73 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(74);
        }
        74 => {
            l.v104 = l.v103;
            let _ = ((l.v103.wrapping_add(1_i64)), 1_i64);
            l.v101 = (l.v103.wrapping_add(2_i64));
            let _ = ((((l.v171 as i64).wrapping_add(0_i64)).wrapping_add(72_i64)), l.v101);
            let _ = (l.v104, 2_i64);
            return Some(79);
        }
        75 => {
            l.v99 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v99 as i64) != 0_i64) { 76 } else { 78 });
        }
        76 => {
            return Some(184);
        }
        77 => {
            return Some(78);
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

// split-helper 3/6 | addr=0x62ef00 | source=crates/kr-uijs/src/game.rs:175 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_62ef00_part2(l: &mut Locals62EF00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtps_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1333a90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13369f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1336e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1337ca0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e5100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62d220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e78350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            let _ = ((l.v172.wrapping_add(0_i64)), (l.v164.wrapping_add(0_i64)));
            let _ = ((l.v172.wrapping_add(3_i64)), (l.v164.wrapping_add(3_i64)));
            l.v178 = (l.v177.wrapping_add(0_i64));
            l.v179 = ((l.v177.wrapping_add(1_i64)) as i32);
            let _ = (((l.v187 as i64).wrapping_add(1_i64)), (l.v172.wrapping_add(0_i64)));
            let _ = (DWORD1(&[(l.v187 as i64)]), (l.v164.wrapping_add(3_i64)));
            let _ = ((l.v188.wrapping_add(5_i64)), (l.v177.wrapping_add(1_i64)));
            let _ = ((l.v188.wrapping_add(3_i64)), (l.v177.wrapping_add(0_i64)));
            l.v187 = ((((((l.v187 as i64) >> 8) << 8) | (((l.v102 as i64) as u8) as i64))) as i128);
            let _ = (((l.v187 as i64).wrapping_add(1_i64)), l.v98);
            let _ = (l.v188, l.v101);
            let _ = ((l.v188.wrapping_add(2_i64)), (l.v100 as i64));
            let _ = ((l.v163.wrapping_add(2_i64)), 0_i64);
            l.v110 = (l.v181.wrapping_add(40_i64));
            return Some(if (l.v110 != 0_i64) { 82 } else { 89 });
        }
        82 => {
            l.v111 = (l.v181.wrapping_add(32_i64));
            l.v112 = (l.v111.wrapping_add((44_i64.wrapping_mul(l.v110))));
            l.v113 = (l.v163.wrapping_add(0_i64));
            l.v114 = 0_i64;
            return Some(83);
        }
        83 => {
            l.v115 = (l.v111 as i128);
            l.v116 = ((l.v111.wrapping_add(1_i64)) as i128);
            l.v117 = ((l.v111.wrapping_add(2_i64)) as i128);
            return Some(if ((l.v113.wrapping_sub(l.v114)) <= 5_i64) { 84 } else { 85 });
        }
        84 => {
            l.v166 = (l.v111 as i128);
            l.v168 = ((l.v116 as i64) as i128);
            l.v171 = ((l.v117 as i64) as i128);
            let _ = sub_1e5100(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v117 = ((l.v171 as i64) as i128);
            l.v116 = ((l.v168 as i64) as i128);
            l.v115 = ((l.v166 as i64) as i128);
            l.v42 = ((l.v163.wrapping_add(1_i64)) as f64);
            l.v114 = (l.v163.wrapping_add(2_i64));
            return Some(85);
        }
        85 => {
            l.v118 = (_mm_cvtps_pd(&[(l.v117 as i64)]) as i128);
            let _ = (((l.v42 as i64).wrapping_add((8_i64.wrapping_mul(l.v114)))), _mm_cvtps_pd(&[(l.v115 as i64)]));
            let _ = (((l.v42 as i64).wrapping_add(((8_i64.wrapping_mul(l.v114)).wrapping_add(16_i64)))), _mm_cvtps_pd(&[(l.v116 as i64)]));
            let _ = (((l.v42 as i64).wrapping_add(((8_i64.wrapping_mul(l.v114)).wrapping_add(32_i64)))), (l.v118 as i64));
            l.v119 = (l.v114.wrapping_add(6_i64));
            let _ = ((l.v163.wrapping_add(2_i64)), l.v119);
            l.v120 = ((l.v111.wrapping_add(6_i64)) as f64);
            l.v121 = ((l.v111.wrapping_add(40_i64)) as i32);
            l.v122 = (_mm_cvtps_pd(&[(l.v111.wrapping_add(28_i64))]) as i128);
            l.v123 = ((l.v111.wrapping_add(9_i64)) as i32);
            l.v113 = (l.v163.wrapping_add(0_i64));
            return Some(if (((l.v163.wrapping_add(0_i64)).wrapping_sub(l.v119)) <= 0_i64) { 86 } else { 87 });
        }
        86 => {
            let _ = (((l.v166 as i64).wrapping_add(0_i64)), (l.v111.wrapping_add(6_i64)));
            l.v168 = ((l.v122 as i64) as i128);
            let _ = (((l.v171 as i64).wrapping_add(0_i64)), (l.v123 as i64));
            let _ = sub_1e5100(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(0_i64))]);
            l.v123 = (((l.v171 as i64).wrapping_add(0_i64)) as i32);
            l.v122 = ((l.v168 as i64) as i128);
            l.v120 = (((l.v166 as i64).wrapping_add(0_i64)) as f64);
            l.v113 = (l.v163.wrapping_add(0_i64));
            l.v119 = (l.v163.wrapping_add(2_i64));
            return Some(87);
        }
        87 => {
            l.v42 = ((l.v163.wrapping_add(1_i64)) as f64);
            let _ = (((l.v163.wrapping_add(1_i64)).wrapping_add(l.v119)), (l.v120 as i64));
            let _ = (((l.v42 as i64).wrapping_add(((8_i64.wrapping_mul(l.v119)).wrapping_add(8_i64)))), (l.v121 as i64));
            let _ = (((l.v42 as i64).wrapping_add(((8_i64.wrapping_mul(l.v119)).wrapping_add(16_i64)))), (l.v122 as i64));
            let _ = (((l.v42 as i64).wrapping_add(((8_i64.wrapping_mul(l.v119)).wrapping_add(32_i64)))), (l.v123 as i64));
            l.v114 = (l.v119.wrapping_add(5_i64));
            let _ = ((l.v163.wrapping_add(2_i64)), l.v114);
            l.v111 = (l.v111.wrapping_add(44_i64));
            return Some(if (l.v111 != l.v112) { 83 } else { 88 });
        }
        88 => {
            return Some(90);
        }
        89 => {
            l.v114 = 0_i64;
            return Some(90);
        }
        90 => {
            l.v124 = l.v180;
            let _ = sub_1333a90(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.a1 as i64).wrapping_add(9840_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v226 as i64) != -1_i64) { 91 } else { 115 });
        }
        91 => {
            let _ = ((l.v167.wrapping_add(8_i64)), l.v230);
            l.v125 = (_mm_loadu_si128(&[(l.v227.wrapping_add(31_i64))]) as i128);
            let _ = ((l.v167.wrapping_add(6_i64)), (l.v229 as i64));
            let _ = qmemcpy(&[(l.v167.wrapping_add(1_i64)), l.v227, 32_i64]);
            let _ = ((l.v167.wrapping_add(4_i64)), (l.v125 as i64));
            let _ = ((((l.v167.wrapping_add(0_i64)) as u8) as i64), (l.v226 as i64));
            l.v41 = ((l.v169 as i64) as u64);
            return Some(92);
        }
        92 => {
            let _ = sub_e78350(&[0_i64]);
            return Some(93);
        }
        93 => {
            let _ = sub_e78350(&[0_i64]);
            return Some(if (l.v174 == 0_i64) { 94 } else { 112 });
        }
        94 => {
            return Some(95);
        }
        95 => {
            let _ = sub_e78350(&[0_i64]);
            return Some(if ((l.v163.wrapping_add(0_i64)) == 0_i64) { 96 } else { 109 });
        }
        96 => {
            return Some(97);
        }
        97 => {
            let _ = ((l.v183.wrapping_add(4_i64)), (l.v167.wrapping_add(8_i64)));
            l.v75 = (_mm_loadu_si128(&[(l.v167.wrapping_add(4_i64))]) as i128);
            let _ = ((l.v183.wrapping_add(2_i64)), (l.v167.wrapping_add(6_i64)));
            let _ = (l.v183, (l.v75 as i64));
            let _ = (0_i64, l.v167);
            return Some(if (0_i64 > 1_i64) { 98 } else { 103 });
        }
        98 => {
            let _ = (l.v213, 0_i64);
            let _ = ((l.v213.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v194.wrapping_add(48_i64)), 2_i64);
            let _ = ((l.v194.wrapping_add(56_i64)), 0_i64);
            let _ = ((l.v194.wrapping_add(64_i64)), 18_i64);
            let _ = ((l.v196 as i64), 0_i64);
            let _ = (((l.v196 as i64).wrapping_add(1_i64)), l.v213);
            let _ = (l.v194, 0_i64);
            let _ = ((l.v194.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v194.wrapping_add(16_i64)), 18_i64);
            let _ = ((l.v194.wrapping_add(32_i64)), 33670623_i64);
            let _ = ((l.v194.wrapping_add(40_i64)), 30_i64);
            l.v195 = 5626407157761_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 99 } else { 100 });
        }
        99 => {
            let _ = (0_i64, 0_i64);
            return Some(100);
        }
        100 => {
            l.v77 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 101 } else { 102 });
        }
        101 => {
            l.v77 = 0_i64;
            return Some(102);
        }
        102 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [0_i64, 0_i64]); 0_i64 });
            return Some(103);
        }
        103 => {
            let _ = sub_62d220(&[0_i64]);
            return Some(104);
        }
        104 => {
            l.v79 = (__readfsqword(&[4294966816_i64]) as u64);
            let _ = __writefsqword(&[4294966816_i64, (l.a1 as i64)]);
            let _ = sub_13369f0(&[0_i64]);
            let _ = sub_1337ca0(&[0_i64]);
            let _ = sub_1336e80(&[(l.a1 as i64)]);
            let _ = __writefsqword(&[4294966816_i64, (l.v79 as i64)]);
            return Some(105);
        }
        105 => {
            l.v80 = (sub_b68380(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) as f64);
            l.v81 = ((((l.v80 as i64).wrapping_sub((l.v193 as i64))).wrapping_mul(((1000.0_f64).to_bits() as i64))) as f64);
            let _ = (((l.a1 as i64).wrapping_add(12720_i64)), (((l.a1 as i64).wrapping_add(12720_i64)).wrapping_add((l.v81 as i64))));
            l.result = ((l.a1 as i64).wrapping_add(12728_i64));
            return Some(if (l.result != 0_i64) { 106 } else { 107 });
        }
        106 => {
            let _ = ((l.result.wrapping_add(208_i64)), ((l.v81 as i64).wrapping_add((l.result.wrapping_add(208_i64)))));
            return Some(107);
        }
        107 => {
            l._ret = l.result;
            return None;
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(110);
        }
        110 => {
            let _ = free(&[0_i64]);
            return Some(97);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(113);
        }
        113 => {
            let _ = free(&[l.ptr]);
            return Some(95);
        }
        114 => {
            return Some(115);
        }
        115 => {
            l.v186 = l.v228;
            l.v185 = ((l.v227.wrapping_add(23_i64)) as i128);
            l.v184 = ((l.v227.wrapping_add(7_i64)) as i128);
            let _ = ((l.v163.wrapping_add(2_i64)), 0_i64);
            l.v126 = l.v181;
            l.v127 = (l.v181.wrapping_add(64_i64));
            return Some(if (l.v127 != 0_i64) { 116 } else { 121 });
        }
        116 => {
            l.v128 = (l.v181.wrapping_add(56_i64));
            l.v129 = (l.v128.wrapping_add((3_i64.wrapping_mul(l.v127))));
            l.v130 = (l.v163.wrapping_add(0_i64));
            l.v131 = 0_i64;
            return Some(117);
        }
        117 => {
            l.v132 = (l.v128 as i128);
            l.v133 = ((l.v128.wrapping_add(1_i64)) as i128);
            l.v134 = ((l.v128.wrapping_add(2_i64)) as i128);
            return Some(if ((l.v130.wrapping_sub(l.v131)) <= 5_i64) { 118 } else { 119 });
        }
        118 => {
            l.v166 = (l.v128 as i128);
            l.v168 = ((l.v133 as i64) as i128);
            l.v171 = ((l.v134 as i64) as i128);
            let _ = sub_1e5100(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v134 = ((l.v171 as i64) as i128);
            l.v133 = ((l.v168 as i64) as i128);
            l.v132 = ((l.v166 as i64) as i128);
            l.v131 = (l.v163.wrapping_add(2_i64));
            l.v130 = (l.v163.wrapping_add(0_i64));
            l.v42 = ((l.v163.wrapping_add(1_i64)) as f64);
            return Some(119);
        }
        119 => {
            let _ = (((l.v42 as i64).wrapping_add((8_i64.wrapping_mul(l.v131)))), _mm_cvtps_pd(&[(l.v132 as i64)]));
            let _ = (((l.v42 as i64).wrapping_add(((8_i64.wrapping_mul(l.v131)).wrapping_add(16_i64)))), _mm_cvtps_pd(&[(l.v133 as i64)]));
            let _ = (((l.v42 as i64).wrapping_add(((8_i64.wrapping_mul(l.v131)).wrapping_add(32_i64)))), _mm_cvtps_pd(&[(l.v134 as i64)]));
            l.v131 = (l.v131.wrapping_add(6_i64));
            let _ = ((l.v163.wrapping_add(2_i64)), l.v131);
            l.v128 = (l.v128 as i64).wrapping_add(3_i64);
            return Some(if (l.v128 != l.v129) { 117 } else { 120 });
        }
        _ => None,
    }
}

// split-helper 4/6 | addr=0x62ef00 | source=crates/kr-uijs/src/game.rs:175 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_62ef00_part3(l: &mut Locals62EF00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtps_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1333a90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13350b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1335140 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1335400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e5100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e78350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v42 = ((l.v163.wrapping_add(1_i64)) as f64);
            l.v124 = l.v180;
            l.v126 = l.v181;
            return Some(122);
        }
        121 => {
            l.v131 = 0_i64;
            return Some(122);
        }
        122 => {
            let _ = sub_1333a90(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.a1 as i64).wrapping_add(9840_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
            l.v41 = ((l.v169 as i64) as u64);
            return Some(if ((l.v231 as i64) != -1_i64) { 123 } else { 126 });
        }
        123 => {
            let _ = ((l.v167.wrapping_add(8_i64)), l.v235);
            l.v135 = (_mm_loadu_si128(&[(l.v232.wrapping_add(31_i64))]) as i128);
            let _ = ((l.v167.wrapping_add(6_i64)), (l.v234 as i64));
            let _ = qmemcpy(&[(l.v167.wrapping_add(1_i64)), l.v232, 32_i64]);
            let _ = ((l.v167.wrapping_add(4_i64)), (l.v135 as i64));
            let _ = ((((l.v167.wrapping_add(0_i64)) as u8) as i64), (l.v231 as i64));
            return Some(124);
        }
        124 => {
            let _ = sub_e78350(&[0_i64]);
            return Some(92);
        }
        125 => {
            return Some(126);
        }
        126 => {
            l.v136 = ((l.a1 as i64) as u64);
            let _ = ((l.v183.wrapping_add(0_i64)), l.v233);
            let _ = (0_i64, (l.v232.wrapping_add(7_i64)));
            let _ = ((l.v163.wrapping_add(2_i64)), 0_i64);
            l.v137 = (l.v126.wrapping_add(88_i64));
            return Some(if (l.v137 != 0_i64) { 127 } else { 140 });
        }
        127 => {
            l.v138 = (l.v126.wrapping_add(80_i64));
            l.v139 = (52_i64.wrapping_mul(l.v137));
            l.v140 = (l.v163.wrapping_add(0_i64));
            l.v141 = 0_i64;
            l.v142 = 0_i64;
            return Some(128);
        }
        128 => {
            l.v143 = ((l.v138.wrapping_add((l.v142.wrapping_add(16_i64)))) as i128);
            l.v144 = ((l.v138.wrapping_add((l.v142.wrapping_add(24_i64)))) as i128);
            l.v145 = ((l.v138.wrapping_add((l.v142.wrapping_add(32_i64)))) as i128);
            return Some(if ((l.v140.wrapping_sub(l.v141)) <= 5_i64) { 129 } else { 130 });
        }
        129 => {
            l.v166 = ((l.v138.wrapping_add((l.v142.wrapping_add(16_i64)))) as i128);
            l.v168 = ((l.v144 as i64) as i128);
            l.v171 = ((l.v145 as i64) as i128);
            let _ = sub_1e5100(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v145 = ((l.v171 as i64) as i128);
            l.v144 = ((l.v168 as i64) as i128);
            l.v143 = ((l.v166 as i64) as i128);
            l.v42 = ((l.v163.wrapping_add(1_i64)) as f64);
            l.v141 = (l.v163.wrapping_add(2_i64));
            return Some(130);
        }
        130 => {
            let _ = (((l.v42 as i64).wrapping_add((8_i64.wrapping_mul(l.v141)))), _mm_cvtps_pd(&[(l.v143 as i64)]));
            let _ = (((l.v42 as i64).wrapping_add(((8_i64.wrapping_mul(l.v141)).wrapping_add(16_i64)))), _mm_cvtps_pd(&[(l.v144 as i64)]));
            let _ = (((l.v42 as i64).wrapping_add(((8_i64.wrapping_mul(l.v141)).wrapping_add(32_i64)))), _mm_cvtps_pd(&[(l.v145 as i64)]));
            l.v146 = (l.v141.wrapping_add(6_i64));
            let _ = ((l.v163.wrapping_add(2_i64)), l.v146);
            return Some(if ((l.v138.wrapping_add(l.v142)) != 0_i64) { 131 } else { 132 });
        }
        131 => {
            l.v147 = ((l.v138.wrapping_add((l.v142.wrapping_add(4_i64)))) as f64);
            return Some(133);
        }
        132 => {
            l.v147 = (((-1.0_f64).to_bits() as i64) as f64);
            return Some(133);
        }
        133 => {
            let _ = ((l.v148 as i64), (l.v138.wrapping_add((l.v142.wrapping_add(40_i64)))));
            l.v149 = ((l.v138.wrapping_add((l.v142.wrapping_add(44_i64)))) as f32);
            return Some(if ((l.v138.wrapping_add((l.v142.wrapping_add(8_i64)))) != 0_i64) { 134 } else { 135 });
        }
        134 => {
            l.v150 = ((l.v138.wrapping_add((l.v142.wrapping_add(12_i64)))) as f64);
            return Some(136);
        }
        135 => {
            l.v150 = (((-1.0_f64).to_bits() as i64) as f64);
            return Some(136);
        }
        136 => {
            l.v151 = ((l.v138.wrapping_add((l.v142.wrapping_add(48_i64)))) as i32);
            l.v140 = (l.v163.wrapping_add(0_i64));
            return Some(if (((l.v163.wrapping_add(0_i64)).wrapping_sub(l.v146)) <= 0_i64) { 137 } else { 138 });
        }
        137 => {
            let _ = (((l.v166 as i64).wrapping_add(0_i64)), (l.v147 as i64));
            let _ = (((l.v168 as i64).wrapping_add(0_i64)), (l.v150 as i64));
            let _ = (((l.v171 as i64).wrapping_add(0_i64)), (((l.v148 as i64) as u32) as i64));
            let _ = ((l.v170 as i64), (l.v149 as i64));
            let _ = sub_1e5100(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v149 = ((l.v170 as i64) as f32);
            l.v148 = ((((((l.v148 as i64) >> 32) << 32) | ((((l.v171 as i64).wrapping_add(0_i64)) as u32) as i64))) as f64);
            l.v150 = (((l.v168 as i64).wrapping_add(0_i64)) as f64);
            l.v147 = (((l.v166 as i64).wrapping_add(0_i64)) as f64);
            l.v140 = (l.v163.wrapping_add(0_i64));
            l.v146 = (l.v163.wrapping_add(2_i64));
            return Some(138);
        }
        138 => {
            l.v152 = ((l.v151 as i64) as f64);
            l.v42 = ((l.v163.wrapping_add(1_i64)) as f64);
            let _ = (((l.v163.wrapping_add(1_i64)).wrapping_add(l.v146)), (l.v147 as i64));
            let _ = (((l.v42 as i64).wrapping_add(((8_i64.wrapping_mul(l.v146)).wrapping_add(8_i64)))), (l.v148 as i64));
            let _ = (((l.v42 as i64).wrapping_add(((8_i64.wrapping_mul(l.v146)).wrapping_add(16_i64)))), (l.v150 as i64));
            let _ = (((l.v42 as i64).wrapping_add(((8_i64.wrapping_mul(l.v146)).wrapping_add(24_i64)))), (l.v149 as i64));
            let _ = (((l.v42 as i64).wrapping_add(((8_i64.wrapping_mul(l.v146)).wrapping_add(32_i64)))), (l.v152 as i64));
            l.v141 = (l.v146.wrapping_add(5_i64));
            let _ = ((l.v163.wrapping_add(2_i64)), l.v141);
            l.v142 = (l.v142 as i64).wrapping_add(52_i64);
            return Some(if (l.v139 != l.v142) { 128 } else { 139 });
        }
        139 => {
            return Some(141);
        }
        140 => {
            l.v141 = 0_i64;
            return Some(141);
        }
        141 => {
            l.a1 = ((l.v136 as i64) as u64);
            l.v153 = l.v180;
            let _ = sub_1333a90(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v136 as i64).wrapping_add(9840_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
            l.v41 = ((l.v169 as i64) as u64);
            return Some(if ((l.v243 as i64) != -1_i64) { 142 } else { 145 });
        }
        142 => {
            let _ = ((l.v167.wrapping_add(8_i64)), l.v245);
            l.v154 = (_mm_loadu_si128(&[(l.v244.wrapping_add(31_i64))]) as i128);
            let _ = ((l.v167.wrapping_add(6_i64)), (l.v244.wrapping_add(47_i64)));
            let _ = qmemcpy(&[(l.v167.wrapping_add(1_i64)), l.v244, 32_i64]);
            let _ = ((l.v167.wrapping_add(4_i64)), (l.v154 as i64));
            let _ = ((((l.v167.wrapping_add(0_i64)) as u8) as i64), (l.v243 as i64));
            return Some(143);
        }
        143 => {
            let _ = sub_e78350(&[0_i64]);
            return Some(124);
        }
        144 => {
            return Some(145);
        }
        145 => {
            let _ = ((l.v163.wrapping_add(2_i64)), 0_i64);
            return Some(if ((l.v181.wrapping_add(176_i64)) == 1_i64) { 146 } else { 147 });
        }
        146 => {
            let _ = sub_13350b0(&[0_i64, (0_i64.wrapping_add(180_i64))]);
            l.v42 = ((l.v163.wrapping_add(1_i64)) as f64);
            l.v155 = (l.v163.wrapping_add(2_i64));
            return Some(148);
        }
        147 => {
            l.v155 = 0_i64;
            return Some(148);
        }
        148 => {
            let _ = sub_1333a90(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v136 as i64).wrapping_add(9840_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v213.wrapping_add(0_i64)) != 255_i64) { 149 } else { 151 });
        }
        149 => {
            let _ = ((l.v167.wrapping_add(8_i64)), l.v216);
            l.v156 = (_mm_loadu_si128(&[(l.v213.wrapping_add(32_i64))]) as i128);
            let _ = ((l.v167.wrapping_add(6_i64)), (l.v215 as i64));
            let _ = qmemcpy(&[l.v167, l.v213, 33_i64]);
            let _ = ((l.v167.wrapping_add(4_i64)), (l.v156 as i64));
            let _ = sub_e78350(&[(0_i64.wrapping_add(7_i64))]);
            return Some(143);
        }
        150 => {
            return Some(151);
        }
        151 => {
            return Some(if (l.v153 != 0_i64) { 152 } else { 153 });
        }
        152 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v136 as i64).wrapping_add(7608_i64))]); 0_i64 })]);
            return Some(153);
        }
        153 => {
            let _ = qmemcpy(&[l.v153, l.v163, 24_i64]);
            let _ = sub_1335140(&[0_i64, (0_i64.wrapping_add(9696_i64))]);
            return Some(if (((l.v194.wrapping_add(0_i64)) == 255_i64) && ((l.v194.wrapping_add(8_i64)) != 0_i64)) { 154 } else { 174 });
        }
        154 => {
            return Some(if ((l.v194.wrapping_add(8_i64)) != 1_i64) { 155 } else { 157 });
        }
        155 => {
            l.v178 = (((((l.v178 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            let _ = sub_1335400(&[0_i64]);
            l.a1 = ((l.v136 as i64) as u64);
            return Some(159);
        }
        156 => {
            return Some(157);
        }
        157 => {
            l.v160 = ((l.v194.wrapping_add(9_i64)) as i8);
            l.v178 = (((((l.v178 as i64) >> 8) << 8) | (((l.v194.wrapping_add(9_i64)) as u8) as i64)));
            let _ = sub_1335400(&[0_i64]);
            l.a1 = ((l.v136 as i64) as u64);
            return Some(if ((l.v160 as i64) != 0_i64) { 158 } else { 173 });
        }
        158 => {
            return Some(159);
        }
        159 => {
            l.v157 = ((l.a1 as i64).wrapping_add(7696_i64));
            l.v158 = 13_i64;
            l.v159 = 112_i64;
            return Some(if (l.v157 == -1_i64) { 160 } else { 161 });
        }
        _ => None,
    }
}

// split-helper 5/6 | addr=0x62ef00 | source=crates/kr-uijs/src/game.rs:175 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_62ef00_part4(l: &mut Locals62EF00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1333ec0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1335400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1335420 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d99b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_653b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6ba9e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v157 = -1_i64;
            l.a1 = ((l.v136 as i64) as u64);
            return Some(165);
        }
        161 => {
            l.v99 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.a1 = ((l.v136 as i64) as u64);
            return Some(if ((l.v99 as i64) != 0_i64) { 162 } else { 164 });
        }
        162 => {
            return Some(184);
        }
        163 => {
            return Some(164);
        }
        164 => {
            return Some(165);
        }
        165 => {
            return Some(166);
        }
        166 => {
            l.v161 = (((l.a1 as i64).wrapping_add((l.v159.wrapping_add(7600_i64)))) as i32);
            l.v162 = sub_6ba9e0(&[(0_i64.wrapping_add(l.v158))]);
            let _ = ((l.v177.wrapping_add(0_i64)), l.v157);
            let _ = ((l.v177.wrapping_add(1_i64)), l.v162);
            let _ = ((((l.v177.wrapping_add(2_i64)) as u32) as i64), (l.v161 as i64));
            l.v206 = l.v178;
            l.v207 = l.v177;
            let _ = qmemcpy(&[l.v194, l.v209, 40_i64]);
            let _ = ((l.v194.wrapping_add(40_i64)), (l.v210 as i64));
            let _ = ((l.v194.wrapping_add(56_i64)), (l.v211 as i64));
            l.v195 = l.v212;
            l.v196 = ((l.v187 as i64) as i128);
            let _ = qmemcpy(&[l.v197, l.v188, 24_i64]);
            let _ = ((l.v197.wrapping_add(7_i64)), l.v186);
            let _ = ((l.v197.wrapping_add(5_i64)), (l.v185 as i64));
            let _ = ((l.v197.wrapping_add(3_i64)), (l.v184 as i64));
            l.v199 = (l.v183.wrapping_add(0_i64));
            let _ = (0_i64, 0_i64);
            l.v202 = (l.v244.wrapping_add(39_i64));
            l.v201 = ((l.v244.wrapping_add(23_i64)) as i128);
            l.v200 = ((l.v244.wrapping_add(7_i64)) as i128);
            l.v205 = l.v214;
            l.v204 = ((l.v213.wrapping_add(24_i64)) as i128);
            l.v203 = ((l.v213.wrapping_add(8_i64)) as i128);
            l.v208 = ((l.v169 as i64) as u64);
            let _ = sub_1335420(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_653b00(&[0_i64]);
            return Some(if (l.v174 != 0_i64) { 167 } else { 168 });
        }
        167 => {
            let _ = free(&[l.ptr]);
            return Some(168);
        }
        168 => {
            l.v41 = ((l.v169 as i64) as u64);
            return Some(if ((((l.v167.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 169 } else { 171 });
        }
        169 => {
            return Some(104);
        }
        170 => {
            return Some(171);
        }
        171 => {
            return Some(97);
        }
        172 => {
            return Some(173);
        }
        173 => {
            return Some(175);
        }
        174 => {
            l.v178 = (((((l.v178 as i64) >> 8) << 8) | ((0_i64 as u8) as i64)));
            let _ = sub_1335400(&[0_i64]);
            return Some(175);
        }
        175 => {
            l.v157 = ((l.a1 as i64).wrapping_add(7672_i64));
            l.v158 = 10_i64;
            l.v159 = 88_i64;
            return Some(if (l.v157 == -1_i64) { 176 } else { 177 });
        }
        176 => {
            l.v157 = -1_i64;
            return Some(181);
        }
        177 => {
            l.v99 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v99 as i64) != 0_i64) { 178 } else { 180 });
        }
        178 => {
            return Some(184);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(181);
        }
        181 => {
            return Some(166);
        }
        182 => {
            return Some(183);
        }
        183 => {
            return Some(184);
        }
        184 => {
            let _ = BUG(&[]);
            return Some(185);
        }
        185 => {
            let _ = sub_13d99b0(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.a1 as i64).wrapping_add(9840_i64))]); 0_i64 }), 0_i64, 0_i64]);
            l.v89 = ((0_i64.wrapping_add(0_i64)) as i8);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 186 } else { 189 });
        }
        186 => {
            l.v94 = ((l.v183.wrapping_add(0_i64)) as i32);
            let _ = qmemcpy(&[l.v177, (l.v183.wrapping_add(4_i64)), 36_i64]);
            let _ = (l.v165, (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v165.wrapping_add(3_i64)), (0_i64.wrapping_add(1_i64)));
            l.v92 = ((0_i64.wrapping_add(8_i64)) as i8);
            let _ = ((l.v164.wrapping_add(0_i64)), ((0_i64.wrapping_add(2_i64)).wrapping_add(1_i64)));
            let _ = ((l.v164.wrapping_add(3_i64)), (0_i64.wrapping_add(3_i64)));
            l.v93 = ((0_i64.wrapping_add(2_i64)) as i128);
            return Some(187);
        }
        187 => {
            let _ = ((l.v172.wrapping_add(0_i64)), (l.v164.wrapping_add(0_i64)));
            let _ = ((l.v172.wrapping_add(3_i64)), (l.v164.wrapping_add(3_i64)));
            l.v178 = (l.v177.wrapping_add(0_i64));
            l.v179 = ((l.v177.wrapping_add(1_i64)) as i32);
            let _ = qmemcpy(&[((l.v167.wrapping_add(4_i64)).wrapping_add(4_i64)), l.v177, 36_i64]);
            let _ = (((((l.v167.wrapping_add(1_i64)) as u64) >> 32) as i64), (l.v164.wrapping_add(3_i64)));
            let _ = (((l.v167.wrapping_add(1_i64)).wrapping_add(1_i64)), (l.v172.wrapping_add(0_i64)));
            let _ = ((((l.v167.wrapping_add(0_i64)) as u8) as i64), (l.v89 as i64));
            let _ = (((((l.v167.wrapping_add(0_i64)) as u64) >> 32) as i64), (l.v165.wrapping_add(3_i64)));
            let _ = ((l.v167.wrapping_add(1_i64)), l.v165);
            let _ = ((((l.v167.wrapping_add(1_i64)) as u8) as i64), (l.v92 as i64));
            let _ = ((l.v167.wrapping_add(2_i64)), (l.v93 as i64));
            let _ = ((((l.v167.wrapping_add(4_i64)) as u32) as i64), (l.v94 as i64));
            return Some(93);
        }
        188 => {
            return Some(189);
        }
        189 => {
            let _ = (((l.v166 as i64).wrapping_add(0_i64)), (l.v42 as i64));
            l.v170 = ((l.v84 as i64) as f64);
            return Some(if ((l.v84 as i64) != ((0.0_f64).to_bits() as i64)) { 190 } else { 206 });
        }
        190 => {
            let _ = ((l.v189.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            l.v95 = (l.v83.wrapping_add((16_i64.wrapping_mul((l.v170 as i64)))));
            l.v96 = 1_i64;
            return Some(191);
        }
        191 => {
            return Some(if true { 192 } else { 199 });
        }
        192 => {
            let _ = sub_1333ec0(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64, ({ let _ = (0_i64, [(l.v83.wrapping_add(1_i64))]); 0_i64 })]);
            l.v89 = ((l.v167.wrapping_add(0_i64)) as i8);
            return Some(if ((((l.v167.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 193 } else { 195 });
        }
        193 => {
            return Some(199);
        }
        194 => {
            return Some(195);
        }
        195 => {
            l.v83 = (l.v83 as i64).wrapping_add(16_i64);
            l.v96 = (l.v96 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v83 == l.v95) { 196 } else { 198 });
        }
        196 => {
            return Some(207);
        }
        197 => {
            return Some(198);
        }
        198 => {
            return Some(191);
        }
        199 => {
            let _ = ((l.v165.wrapping_add(3_i64)), ((((l.v167.wrapping_add(0_i64)) as u64) >> 32) as i64));
            let _ = (l.v165, (l.v167.wrapping_add(1_i64)));
            l.v92 = ((l.v167.wrapping_add(1_i64)) as i8);
            let _ = ((l.v164.wrapping_add(0_i64)), ((l.v167.wrapping_add(1_i64)).wrapping_add(1_i64)));
            let _ = ((l.v164.wrapping_add(3_i64)), ((((l.v167.wrapping_add(1_i64)) as u64) >> 32) as i64));
            l.v168 = ((l.v167.wrapping_add(2_i64)) as i128);
            l.v94 = ((l.v167.wrapping_add(4_i64)) as i32);
            let _ = qmemcpy(&[l.v177, ((l.v167.wrapping_add(4_i64)).wrapping_add(4_i64)), 36_i64]);
            let _ = sub_13cdfd0(&[(0_i64.wrapping_add(1_i64))]);
            l.v105 = (l.v189.wrapping_add(0_i64));
            return Some(if ((l.v189.wrapping_add(0_i64)) == -1_i64) { 200 } else { 201 });
        }
        _ => None,
    }
}

// split-helper 6/6 | addr=0x62ef00 | source=crates/kr-uijs/src/game.rs:175 | blocks=200..223
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_62ef00_part5(l: &mut Locals62EF00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13342e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1334800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_6ba9e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.a1 = ((l.v173 as i64) as u64);
            l.v41 = ((l.v169 as i64) as u64);
            return Some(204);
        }
        201 => {
            l.v99 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.a1 = ((l.v173 as i64) as u64);
            l.v41 = ((l.v169 as i64) as u64);
            return Some(if ((l.v99 as i64) != 0_i64) { 202 } else { 203 });
        }
        202 => {
            let _ = free(&[0_i64]);
            return Some(203);
        }
        203 => {
            return Some(204);
        }
        204 => {
            l.v42 = (((l.v166 as i64).wrapping_add(0_i64)) as f64);
            l.v93 = ((l.v168 as i64) as i128);
            return Some(187);
        }
        205 => {
            return Some(206);
        }
        206 => {
            return Some(207);
        }
        207 => {
            l.a1 = ((l.v173 as i64) as u64);
            let _ = ((l.v185 as i64), (0_i64.wrapping_add(3_i64)));
            l.v184 = ((0_i64.wrapping_add(1_i64)) as i128);
            let _ = (((l.v185 as i64).wrapping_add(1_i64)), (l.v170 as i64));
            let _ = sub_13342e0(&[0_i64, (0_i64.wrapping_add(7768_i64)), 0_i64]);
            l.v89 = ((l.v194.wrapping_add(0_i64)) as i8);
            return Some(if ((l.v194.wrapping_add(0_i64)) != 255_i64) { 208 } else { 210 });
        }
        208 => {
            let _ = qmemcpy(&[l.v177, (l.v194.wrapping_add(36_i64)), 36_i64]);
            let _ = (l.v165, (l.v194.wrapping_add(1_i64)));
            let _ = ((l.v165.wrapping_add(3_i64)), (l.v194.wrapping_add(4_i64)));
            l.v92 = ((l.v194.wrapping_add(8_i64)) as i8);
            let _ = ((l.v164.wrapping_add(0_i64)), (l.v194.wrapping_add(9_i64)));
            let _ = ((l.v164.wrapping_add(3_i64)), (l.v194.wrapping_add(12_i64)));
            l.v93 = ((l.v194.wrapping_add(16_i64)) as i128);
            l.v94 = ((l.v194.wrapping_add(32_i64)) as i32);
            return Some(62);
        }
        209 => {
            return Some(210);
        }
        210 => {
            let _ = qmemcpy(&[l.v167, (l.v194.wrapping_add(8_i64)), 40_i64]);
            l.v102 = ((l.v194.wrapping_add(8_i64)) as i8);
            l.v42 = (((l.v166 as i64).wrapping_add(0_i64)) as f64);
            return Some(if ((l.v194.wrapping_add(8_i64)) == 7_i64) { 211 } else { 217 });
        }
        211 => {
            l.v106 = (l.v167.wrapping_add(1_i64));
            return Some(if ((l.v167.wrapping_add(1_i64)) != -1_i64) { 212 } else { 216 });
        }
        212 => {
            l.v99 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v99 as i64) != 0_i64) { 213 } else { 215 });
        }
        213 => {
            return Some(184);
        }
        214 => {
            return Some(215);
        }
        215 => {
            return Some(216);
        }
        216 => {
            l.v107 = ((l.v167.wrapping_add(3_i64)) as i32);
            l.v108 = sub_6ba9e0(&[(0_i64.wrapping_add(2_i64))]);
            let _ = sub_1334800(&[(0_i64.wrapping_add(0_i64))]);
            l.v109 = ((l.v171 as i64).wrapping_add(0_i64));
            let _ = ((((l.v171 as i64).wrapping_add(0_i64)).wrapping_add(64_i64)), l.v106);
            let _ = ((l.v109.wrapping_add(72_i64)), l.v108);
            let _ = ((l.v109.wrapping_add(80_i64)), (l.v107 as i64));
            let _ = ((l.v109.wrapping_add(88_i64)), (l.v170 as i64));
            l.v102 = ((l.v167.wrapping_add(0_i64)) as i8);
            return Some(217);
        }
        217 => {
            let _ = ((l.v164.wrapping_add(3_i64)), ((((l.v167.wrapping_add(0_i64)) as u64) >> 32) as i64));
            let _ = ((l.v164.wrapping_add(0_i64)), (l.v167.wrapping_add(1_i64)));
            l.v98 = (l.v167.wrapping_add(1_i64));
            l.v101 = (l.v167.wrapping_add(2_i64));
            l.v100 = ((l.v167.wrapping_add(3_i64)) as i32);
            let _ = ((l.v177.wrapping_add(0_i64)), ((l.v167.wrapping_add(3_i64)).wrapping_add(4_i64)));
            let _ = ((((l.v177.wrapping_add(1_i64)) as u32) as i64), ((((l.v167.wrapping_add(4_i64)) as u64) >> 32) as i64));
            return Some(81);
        }
        218 => {
            return Some(219);
        }
        219 => {
            return Some(220);
        }
        220 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(221);
        }
        221 => {
            l._ret = l.result;
            return None;
        }
        222 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x62ef00 | size=7463B | source=crates/kr-uijs/src/game.rs:175
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_62ef00(mut a1: u64, mut a2: i64) -> i64 {
    let mut l = Locals62EF00 {
        a1,
        a2,
        ptr: 0_i64,
        result: 0_i64,
        si128: 0_i128,
        v10: 0_i64,
        v100: 0_i32,
        v101: 0_i64,
        v102: 0_i8,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i32,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0.0_f64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i128,
        v116: 0_i128,
        v117: 0_i128,
        v118: 0_i128,
        v119: 0_i64,
        v12: 0.0_f64,
        v120: 0.0_f64,
        v121: 0_i32,
        v122: 0_i128,
        v123: 0_i32,
        v124: 0_i64,
        v125: 0_i128,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i128,
        v133: 0_i128,
        v134: 0_i128,
        v135: 0_i128,
        v136: 0_u64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i128,
        v144: 0_i128,
        v145: 0_i128,
        v146: 0_i64,
        v147: 0.0_f64,
        v148: 0.0_f64,
        v149: 0.0_f32,
        v15: 0_i64,
        v150: 0.0_f64,
        v151: 0_i32,
        v152: 0.0_f64,
        v153: 0_i64,
        v154: 0_i128,
        v155: 0_i64,
        v156: 0_i128,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i8,
        v161: 0_i32,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_i128,
        v167: 0_i64,
        v168: 0_i128,
        v169: 0_u64,
        v17: 0_i64,
        v170: 0.0_f64,
        v171: 0_i128,
        v172: 0_i64,
        v173: 0_u64,
        v174: 0_i64,
        v176: 0.0_f64,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_i32,
        v18: 0_i64,
        v180: 0_i64,
        v181: 0_i64,
        v183: 0_i64,
        v184: 0_i128,
        v185: 0_i128,
        v186: 0_i64,
        v187: 0_i128,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0.0_f64,
        v190: 0.0_f64,
        v191: 0.0_f64,
        v192: 0.0_f64,
        v193: 0.0_f64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_i128,
        v197: 0_i64,
        v199: 0_i64,
        v20: 0.0_f64,
        v200: 0_i128,
        v201: 0_i128,
        v202: 0_i64,
        v203: 0_i128,
        v204: 0_i128,
        v205: 0_i64,
        v206: 0_i64,
        v207: 0_i64,
        v208: 0_u64,
        v209: 0_i64,
        v21: 0_u64,
        v210: 0_i128,
        v211: 0_i128,
        v212: 0_i64,
        v213: 0_i64,
        v214: 0_i64,
        v215: 0_i128,
        v216: 0_i64,
        v217: 0_i8,
        v218: 0_i64,
        v219: 0_i128,
        v22: 0_i128,
        v220: 0_i64,
        v221: 0_i8,
        v222: 0_i64,
        v223: 0_i64,
        v224: 0_i128,
        v225: 0_i64,
        v226: 0_i8,
        v227: 0_i64,
        v228: 0_i64,
        v229: 0_i128,
        v23: 0.0_f64,
        v230: 0_i64,
        v231: 0_i8,
        v232: 0_i64,
        v233: 0_i64,
        v234: 0_i128,
        v235: 0_i64,
        v236: 0_i128,
        v237: 0_i128,
        v238: 0_i128,
        v239: 0_i128,
        v24: 0.0_f64,
        v240: 0_i128,
        v241: 0_i128,
        v242: 0_i128,
        v243: 0_i8,
        v244: 0_i64,
        v245: 0_i64,
        v25: 0.0_f64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i128,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0.0_f64,
        v36: 0.0_f64,
        v37: 0_i128,
        v38: 0_i128,
        v39: 0_i128,
        v40: 0_i128,
        v41: 0_u64,
        v42: 0.0_f64,
        v43: 0_i128,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i128,
        v51: 0.0_f64,
        v52: 0_i128,
        v53: 0_i128,
        v54: 0_i128,
        v55: 0_i128,
        v56: 0_i128,
        v57: 0_i128,
        v58: 0.0_f64,
        v59: 0.0_f64,
        v6: 0_i64,
        v60: 0_i32,
        v61: 0_i128,
        v62: 0.0_f64,
        v63: 0_i128,
        v65: 0_i32,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0.0_f64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0.0_f64,
        v74: 0_i128,
        v75: 0_i128,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_u64,
        v8: 0_i64,
        v80: 0.0_f64,
        v81: 0.0_f64,
        v82: 0_u64,
        v83: 0_i64,
        v84: 0.0_f64,
        v85: 0_i64,
        v86: 0_u64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i8,
        v9: 0_i64,
        v90: 0_u64,
        v91: 0_u64,
        v92: 0_i8,
        v93: 0_i128,
        v94: 0_i32,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i64,
        v99: false,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_62ef00_part0(&mut l, _pc),
            1 => sub_62ef00_part1(&mut l, _pc),
            2 => sub_62ef00_part2(&mut l, _pc),
            3 => sub_62ef00_part3(&mut l, _pc),
            4 => sub_62ef00_part4(&mut l, _pc),
            5 => sub_62ef00_part5(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
