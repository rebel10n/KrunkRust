// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-audio/src/voice.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x9c5020 | source=crates/kr-audio/src/voice.rs:117 | blocks=70 | chunks=2
#[allow(dead_code)]
struct Locals9C5020 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i32,
    n: u64,
    src: i64,
    v10: i64,
    v11: bool,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: u64,
    v16: u64,
    v17: i64,
    v18: u64,
    v19: i64,
    v20: i64,
    v21: u64,
    v22: i32,
    v23: u64,
    v24: i32,
    v25: u64,
    v26: i64,
    v27: i64,
    v28: u64,
    v29: u64,
    v30: i64,
    v31: u64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: u64,
    v36: u64,
    v37: i64,
    v38: i32,
    v39: i64,
    v40: i32,
    v41: u64,
    v43: u64,
    v44: i64,
    v47: i32,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i64,
    v6: i64,
    v7: u64,
    v8: i64,
    v9: u64,
}

// split-helper 1/2 | addr=0x9c5020 | source=crates/kr-audio/src/voice.rs:117 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9c5020_part0(l: &mut Locals9C5020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16cac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_197dd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v47 = ((l.a5 as i64) as i32);
            l.v5 = l.a2;
            l.v50 = l.a1;
            l.v44 = 0_i64;
            l.src = (0_i64.wrapping_add(1_i64));
            l.n = (0_i64 as u64);
            l.v48 = (l.a2.wrapping_add((16_i64.wrapping_mul(l.a3))));
            l.v49 = l.a3;
            return Some(if (l.a3 != 0_i64) { 1 } else { 10 });
        }
        1 => {
            l.v6 = (0_i64.wrapping_add(1_i64));
            l.v7 = (0_i64 as u64);
            l.v8 = l.a2;
            return Some(2);
        }
        2 => {
            l.v9 = ((l.v8.wrapping_add(8_i64)) as u64);
            l.v10 = l.v44;
            return Some(3);
        }
        3 => {
            l.v12 = 255_i64;
            return Some(if ((l.v9 as i64) < 255_i64) { 4 } else { 5 });
        }
        4 => {
            l.v12 = (l.v9 as i64);
            return Some(5);
        }
        5 => {
            return Some(if ((l.v7 as i64) == l.v10) { 6 } else { 7 });
        }
        6 => {
            let _ = sub_16cac0(&[0_i64]);
            l.v10 = l.v44;
            l.v6 = l.src;
            return Some(7);
        }
        7 => {
            let _ = ((l.v6.wrapping_add(0_i64)), l.v12);
            l.n = ((l.v7 as i64) as u64);
            l.v11 = ((if ((l.v9 as i64) <= 254_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v9 = ((l.v9 as i64).wrapping_sub(l.v12) as u64);
            return Some(if (!((l.v11 as i64) != 0_i64)) { 3 } else { 8 });
        }
        8 => {
            l.v8 = (l.v8 as i64).wrapping_add(16_i64);
            return Some(if (l.v8 != l.v48) { 2 } else { 9 });
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.v13 = l.v50;
            l.v14 = l.v50;
            l.v15 = ((l.v50.wrapping_add(2_i64)) as u64);
            l.v16 = ((l.v15 as i64) as u64);
            return Some(if ((l.v50.wrapping_sub((l.v15 as i64))) <= 3_i64) { 11 } else { 12 });
        }
        11 => {
            let _ = sub_197dd0(&[0_i64, (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64, 0_i64]);
            l.v14 = l.v13;
            l.v16 = ((l.v13.wrapping_add(2_i64)) as u64);
            return Some(12);
        }
        12 => {
            l.v17 = (l.v13.wrapping_add(1_i64));
            let _ = ((l.v17.wrapping_add((l.v16 as i64))), 1399285583_i64);
            let _ = ((l.v13.wrapping_add(2_i64)), ((l.v16 as i64).wrapping_add(4_i64)));
            return Some(if (((l.v16 as i64).wrapping_add(4_i64)) == l.v14) { 13 } else { 14 });
        }
        13 => {
            let _ = sub_16cac0(&[0_i64]);
            l.v14 = l.v13;
            l.v17 = (l.v13.wrapping_add(1_i64));
            return Some(14);
        }
        14 => {
            let _ = ((l.v17.wrapping_add(((l.v16 as i64).wrapping_add(4_i64)))), 0_i64);
            let _ = ((l.v13.wrapping_add(2_i64)), ((l.v16 as i64).wrapping_add(5_i64)));
            return Some(if (((l.v16 as i64).wrapping_add(5_i64)) == l.v14) { 15 } else { 16 });
        }
        15 => {
            let _ = sub_16cac0(&[0_i64]);
            l.v17 = (l.v13.wrapping_add(1_i64));
            return Some(16);
        }
        16 => {
            let _ = ((l.v17.wrapping_add(((l.v16 as i64).wrapping_add(5_i64)))), (l.v47 as i64));
            l.v18 = (((l.v16 as i64).wrapping_add(6_i64)) as u64);
            let _ = ((l.v13.wrapping_add(2_i64)), (l.v18 as i64));
            l.v19 = l.v13;
            return Some(if ((l.v13.wrapping_sub((l.v18 as i64))) <= 7_i64) { 17 } else { 18 });
        }
        17 => {
            let _ = sub_197dd0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v19 = l.v13;
            l.v18 = ((l.v13.wrapping_add(2_i64)) as u64);
            return Some(18);
        }
        18 => {
            l.v20 = (l.v13.wrapping_add(1_i64));
            let _ = ((l.v20.wrapping_add((l.v18 as i64))), l.a4);
            l.v21 = (((l.v18 as i64).wrapping_add(8_i64)) as u64);
            let _ = ((l.v13.wrapping_add(2_i64)), (l.v21 as i64));
            l.v22 = ((l.v13.wrapping_add(6_i64)) as i32);
            return Some(if ((l.v19.wrapping_sub((l.v21 as i64))) <= 3_i64) { 19 } else { 20 });
        }
        19 => {
            let _ = sub_197dd0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v21 = ((l.v13.wrapping_add(2_i64)) as u64);
            l.v19 = l.v13;
            l.v20 = (l.v13.wrapping_add(1_i64));
            return Some(20);
        }
        20 => {
            let _ = ((l.v20.wrapping_add((l.v21 as i64))), (l.v22 as i64));
            l.v23 = (((l.v21 as i64).wrapping_add(4_i64)) as u64);
            let _ = ((l.v13.wrapping_add(2_i64)), (l.v23 as i64));
            l.v24 = ((l.v13.wrapping_add(7_i64)) as i32);
            return Some(if ((l.v19.wrapping_sub((l.v23 as i64))) <= 3_i64) { 21 } else { 22 });
        }
        21 => {
            let _ = sub_197dd0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v20 = (l.v13.wrapping_add(1_i64));
            l.v23 = ((l.v13.wrapping_add(2_i64)) as u64);
            return Some(22);
        }
        22 => {
            let _ = ((l.v20.wrapping_add((l.v23 as i64))), (l.v24 as i64));
            l.v25 = (((l.v23 as i64).wrapping_add(4_i64)) as u64);
            let _ = ((l.v13.wrapping_add(2_i64)), (l.v25 as i64));
            l.v26 = l.v13;
            return Some(if ((l.v13.wrapping_sub((l.v25 as i64))) <= 3_i64) { 23 } else { 24 });
        }
        23 => {
            let _ = sub_197dd0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v26 = l.v13;
            l.v25 = ((l.v13.wrapping_add(2_i64)) as u64);
            return Some(24);
        }
        24 => {
            l.v43 = ((l.v15 as i64) as u64);
            l.v27 = (l.v13.wrapping_add(1_i64));
            let _ = ((l.v27.wrapping_add((l.v25 as i64))), 0_i64);
            let _ = ((l.v13.wrapping_add(2_i64)), ((l.v25 as i64).wrapping_add(4_i64)));
            l.v28 = ((l.n as i64) as u64);
            return Some(if (((l.v25 as i64).wrapping_add(4_i64)) == l.v26) { 25 } else { 26 });
        }
        25 => {
            let _ = sub_16cac0(&[0_i64]);
            l.v26 = l.v13;
            l.v27 = (l.v13.wrapping_add(1_i64));
            return Some(26);
        }
        26 => {
            let _ = ((l.v27.wrapping_add(((l.v25 as i64).wrapping_add(4_i64)))), (l.v28 as i64));
            l.v29 = (((l.v25 as i64).wrapping_add(5_i64)) as u64);
            let _ = ((l.v13.wrapping_add(2_i64)), (l.v29 as i64));
            l.v30 = l.src;
            return Some(if ((l.v28 as i64) > (l.v26.wrapping_sub((l.v29 as i64)))) { 27 } else { 28 });
        }
        27 => {
            let _ = sub_197dd0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v27 = (l.v13.wrapping_add(1_i64));
            l.v29 = ((l.v13.wrapping_add(2_i64)) as u64);
            return Some(32);
        }
        28 => {
            return Some(if ((l.v28 as i64) == 0_i64) { 29 } else { 31 });
        }
        29 => {
            return Some(33);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(32);
        }
        32 => {
            let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v29 as i64).wrapping_add(l.v27))]); 0_i64 }), 0_i64, 0_i64]);
            return Some(33);
        }
        33 => {
            l.v31 = (((l.v28 as i64).wrapping_add((l.v29 as i64))) as u64);
            let _ = ((l.v13.wrapping_add(2_i64)), (l.v31 as i64));
            return Some(if (l.v49 != 0_i64) { 34 } else { 44 });
        }
        34 => {
            l.v32 = l.v13;
            return Some(35);
        }
        35 => {
            l.v34 = l.v5;
            l.v35 = ((l.v5.wrapping_add(8_i64)) as u64);
            return Some(if ((l.v35 as i64) > (l.v32.wrapping_sub((l.v31 as i64)))) { 36 } else { 37 });
        }
        36 => {
            l.v33 = l.v5;
            let _ = sub_197dd0(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v5.wrapping_add(8_i64))]); 0_i64 }), 0_i64, 0_i64]);
            l.v34 = l.v33;
            l.v32 = l.v13;
            l.v31 = ((l.v13.wrapping_add(2_i64)) as u64);
            return Some(41);
        }
        37 => {
            return Some(if ((l.v35 as i64) == 0_i64) { 38 } else { 40 });
        }
        38 => {
            return Some(42);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0x9c5020 | source=crates/kr-audio/src/voice.rs:117 | blocks=40..70
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9c5020_part1(l: &mut Locals9C5020, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_199a50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v31 as i64).wrapping_add((l.v13.wrapping_add(1_i64))))]); 0_i64 }), 0_i64, 0_i64]);
            return Some(42);
        }
        42 => {
            l.v31 = ((l.v31 as i64).wrapping_add((l.v35 as i64)) as u64);
            let _ = ((l.v13.wrapping_add(2_i64)), (l.v31 as i64));
            l.v5 = (l.v5 as i64).wrapping_add(16_i64);
            return Some(if (l.v5 != l.v48) { 35 } else { 43 });
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v36 = (((l.v31 as i64).wrapping_sub((l.v15 as i64))) as u64);
            return Some(if ((l.v31 as i64) < (l.v43 as i64)) { 45 } else { 46 });
        }
        45 => {
            let _ = sub_172550(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(46);
        }
        46 => {
            l.v37 = (l.v13.wrapping_add(1_i64));
            return Some(if (0_i64 != 0_i64) { 47 } else { 51 });
        }
        47 => {
            let _ = sub_199a50(&[]);
            l.v38 = (0_i64 as i32);
            return Some(if ((l.v31 as i64) == (l.v43 as i64)) { 48 } else { 50 });
        }
        48 => {
            return Some(65);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(55);
        }
        51 => {
            l.v38 = (0_i64 as i32);
            return Some(if ((l.v31 as i64) == (l.v43 as i64)) { 52 } else { 54 });
        }
        52 => {
            return Some(65);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(if ((l.v31 as i64) == ((l.v43 as i64).wrapping_add(1_i64))) { 56 } else { 59 });
        }
        56 => {
            l.v39 = 0_i64;
            l.v38 = (0_i64 as i32);
            return Some(57);
        }
        57 => {
            l.v38 = (((0_i64.wrapping_add((((l.v43 as i64).wrapping_add((l.v37.wrapping_add(l.v39)))) ^ (((((l.v38 as i64) as u64) >> 8) as u8) as i64)))) ^ ((l.v38 as i64).wrapping_shl((8_i64 as u32)))) as i32);
            return Some(65);
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v39 = 0_i64;
            l.v38 = (0_i64 as i32);
            return Some(60);
        }
        60 => {
            l.v40 = (((0_i64.wrapping_add(((l.v37.wrapping_add(((l.v43 as i64).wrapping_add(l.v39)))) ^ (((((l.v38 as i64) as u64) >> 8) as u8) as i64)))) ^ ((l.v38 as i64).wrapping_shl((8_i64 as u32)))) as i32);
            l.v38 = (((0_i64.wrapping_add(((l.v37.wrapping_add(((l.v43 as i64).wrapping_add((1_i64.wrapping_add(l.v39)))))) ^ (((((l.v40 as i64) as u64) >> 8) as u8) as i64)))) ^ ((l.v40 as i64).wrapping_shl((8_i64 as u32)))) as i32);
            l.v39 = (l.v39 as i64).wrapping_add(2_i64);
            return Some(if (((l.v36 as i64) & -2_i64) != l.v39) { 60 } else { 61 });
        }
        61 => {
            return Some(if (((l.v36 as i64) & 1_i64) != 0_i64) { 62 } else { 64 });
        }
        62 => {
            return Some(57);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v41 = ((l.v13.wrapping_add(2_i64)) as u64);
            return Some(if (((l.v43 as i64).wrapping_add(26_i64)) > (l.v41 as i64)) { 66 } else { 67 });
        }
        66 => {
            let _ = sub_172550(&[(0_i64.wrapping_add(22_i64)), (0_i64.wrapping_add(26_i64)), 0_i64, 0_i64]);
            return Some(67);
        }
        67 => {
            let _ = (((l.v13.wrapping_add(1_i64)).wrapping_add(((l.v43 as i64).wrapping_add(22_i64)))), (l.v38 as i64));
            let _ = ({ let _ = (0_i64, [(l.v13.wrapping_add(7_i64))]); 0_i64 });
            return Some(if (l.v44 != 0_i64) { 68 } else { 69 });
        }
        68 => {
            let _ = free(&[0_i64]);
            return Some(69);
        }
        69 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x9c5020 | size=1267B | source=crates/kr-audio/src/voice.rs:117
// attributed_module=kr_audio::voice | attr_crate=kr-audio | attr_source=crates/kr-audio/src/voice.rs:117 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_9c5020(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i32) {
    let mut l = Locals9C5020 {
        a1,
        a2,
        a3,
        a4,
        a5,
        n: 0_u64,
        src: 0_i64,
        v10: 0_i64,
        v11: false,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_u64,
        v16: 0_u64,
        v17: 0_i64,
        v18: 0_u64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_u64,
        v22: 0_i32,
        v23: 0_u64,
        v24: 0_i32,
        v25: 0_u64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_u64,
        v29: 0_u64,
        v30: 0_i64,
        v31: 0_u64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_u64,
        v36: 0_u64,
        v37: 0_i64,
        v38: 0_i32,
        v39: 0_i64,
        v40: 0_i32,
        v41: 0_u64,
        v43: 0_u64,
        v44: 0_i64,
        v47: 0_i32,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v6: 0_i64,
        v7: 0_u64,
        v8: 0_i64,
        v9: 0_u64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_9c5020_part0(&mut l, _pc),
            1 => sub_9c5020_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x9cb0b0 | source=crates/kr-audio/src/voice.rs:297 | blocks=444 | chunks=12
#[allow(dead_code)]
struct Locals9CB0B0 {
    a1: i64,
    a2: i64,
    a3: u64,
    dest: i64,
    n: u64,
    na: u64,
    nb: i64,
    nc: f64,
    ptr: i64,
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
    v11: u64,
    v110: i64,
    v111: f32,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: i64,
    v120: u64,
    v121: i64,
    v122: i64,
    v123: i64,
    v124: i32,
    v125: u64,
    v126: u64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: i32,
    v131: f64,
    v132: i64,
    v137: i64,
    v138: i64,
    v14: u64,
    v140: i64,
    v142: i64,
    v143: i64,
    v144: u64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: u64,
    v150: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: u64,
    v20: i64,
    v21: i8,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: i64,
    v31: u64,
    v32: i64,
    v33: i64,
    v34: u64,
    v35: u64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: bool,
    v45: i64,
    v46: u64,
    v47: u64,
    v48: u64,
    v49: i64,
    v50: u32,
    v51: u64,
    v52: u32,
    v53: u32,
    v54: u64,
    v55: u64,
    v56: u64,
    v57: i64,
    v58: u64,
    v59: u64,
    v6: f64,
    v60: i64,
    v61: u32,
    v62: u64,
    v63: bool,
    v64: i64,
    v65: i64,
    v66: u64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: u64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: u64,
    v74: u64,
    v75: u64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: u64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: u64,
    v87: i64,
    v88: u32,
    v89: i64,
    v9: i64,
    v90: i64,
    v91: u64,
    v92: u64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
}

// split-helper 1/12 | addr=0x9cb0b0 | source=crates/kr-audio/src/voice.rs:297 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9cb0b0_part0(l: &mut Locals9CB0B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            return Some(if (((l.a3 as i64) < 5_i64) || (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64)) { 1 } else { 3 });
        }
        1 => {
            return Some(65);
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v7 = (((l.a3 as i64).wrapping_sub(5_i64)) as u64);
            l.v8 = (l.a2.wrapping_add(5_i64));
            l.v9 = (l.a2.wrapping_add(13_i64));
            l.v10 = (0_i64 as u64);
            l.v142 = l.a1;
            return Some(4);
        }
        4 => {
            return Some(5);
        }
        5 => {
            return Some(if true { 6 } else { 46 });
        }
        6 => {
            l.v11 = (((l.v7 as i64).wrapping_sub((l.v10 as i64))) as u64);
            l.v12 = (l.v8.wrapping_add((l.v10 as i64)));
            return Some(if (((l.v7 as i64).wrapping_sub((l.v10 as i64))) <= 15_i64) { 7 } else { 18 });
        }
        7 => {
            return Some(if ((l.v7 as i64) == (l.v10 as i64)) { 8 } else { 10 });
        }
        8 => {
            return Some(65);
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.v13 = 0_i64;
            return Some(11);
        }
        11 => {
            return Some(if ((l.v12.wrapping_add(l.v13)) != 44_i64) { 12 } else { 16 });
        }
        12 => {
            return Some(if ((l.v11 as i64) == 0_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(65);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(11);
        }
        16 => {
            return Some(38);
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v14 = ((((l.v12.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v12)) as u64);
            return Some(if ((l.v14 as i64) != 0_i64) { 19 } else { 21 });
        }
        19 => {
            return Some(46);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v15 = (((l.v11 as i64).wrapping_sub(16_i64)) as u64);
            l.v14 = (0_i64 as u64);
            return Some(22);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(if (((((l.v9.wrapping_add(((l.v10 as i64).wrapping_add((l.v14 as i64))))) ^ 3182967604875373612_i64) | (72340172838076672_i64.wrapping_sub(((l.v9.wrapping_add(((l.v10 as i64).wrapping_add((l.v14 as i64))))) ^ 3182967604875373612_i64)))) & (((l.v9.wrapping_add((((l.v10 as i64).wrapping_sub(8_i64)).wrapping_add((l.v14 as i64))))) | (72340172838076672_i64.wrapping_sub(((l.v9.wrapping_add((((l.v10 as i64).wrapping_sub(8_i64)).wrapping_add((l.v14 as i64))))) ^ 3182967604875373612_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 24 } else { 26 });
        }
        24 => {
            return Some(27);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v14 = ((l.v14 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v14 as i64) <= (l.v15 as i64)) { 22 } else { 27 });
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.a1 = l.v142;
            return Some(if ((l.v11 as i64) == (l.v14 as i64)) { 29 } else { 31 });
        }
        29 => {
            return Some(65);
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v17 = (l.v12.wrapping_add((l.v14 as i64)));
            l.v18 = 0_i64;
            return Some(32);
        }
        32 => {
            return Some(if ((l.v17.wrapping_add(l.v18)) != 44_i64) { 33 } else { 37 });
        }
        33 => {
            return Some(if (((l.v7 as i64).wrapping_sub(((l.v14 as i64).wrapping_sub((l.v10 as i64))))) == 0_i64) { 34 } else { 36 });
        }
        34 => {
            return Some(65);
        }
        35 => {
            return Some(36);
        }
        36 => {
            return Some(32);
        }
        37 => {
            l.v13 = ((l.v14 as i64).wrapping_add(l.v18));
            return Some(38);
        }
        38 => {
            l.v19 = (((l.v10 as i64).wrapping_add((l.v13.wrapping_add(1_i64)))) as u64);
            l.v20 = ((l.v10 as i64).wrapping_add(l.v13));
            return Some(if (l.v20 < (l.v7 as i64)) { 39 } else { 41 });
        }
        39 => {
            return Some(59);
        }
        _ => None,
    }
}

// split-helper 2/12 | addr=0x9cb0b0 | source=crates/kr-audio/src/voice.rs:297 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9cb0b0_part1(l: &mut Locals9CB0B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v10 = ((l.v19 as i64) as u64);
            return Some(if ((l.v19 as i64) > (l.v7 as i64)) { 43 } else { 45 });
        }
        43 => {
            return Some(65);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(5);
        }
        46 => {
            l.v16 = 0_i64;
            return Some(47);
        }
        47 => {
            return Some(if ((l.v12.wrapping_add(l.v16)) != 44_i64) { 48 } else { 55 });
        }
        48 => {
            return Some(if ((l.v14 as i64) == 0_i64) { 49 } else { 54 });
        }
        49 => {
            l.v15 = (((l.v11 as i64).wrapping_sub(16_i64)) as u64);
            return Some(if ((l.v14 as i64) > ((l.v11 as i64).wrapping_sub(16_i64))) { 50 } else { 52 });
        }
        50 => {
            return Some(28);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(23);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(47);
        }
        55 => {
            l.a1 = l.v142;
            l.v19 = (((l.v10 as i64).wrapping_add((l.v16.wrapping_add(1_i64)))) as u64);
            l.v20 = ((l.v10 as i64).wrapping_add(l.v16));
            return Some(if (l.v20 >= (l.v7 as i64)) { 56 } else { 58 });
        }
        56 => {
            return Some(42);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v21 = ((l.v20.wrapping_add(l.v8)) as i8);
            return Some(if ((l.v19 as i64) > (l.v7 as i64)) { 60 } else { 62 });
        }
        60 => {
            return Some(63);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v10 = ((l.v19 as i64) as u64);
            return Some(if ((l.v21 as i64) != 44_i64) { 4 } else { 63 });
        }
        63 => {
            return Some(if ((l.v21 as i64) != 44_i64) { 64 } else { 67 });
        }
        64 => {
            return Some(65);
        }
        65 => {
            let _ = (l.a1, -1_i64);
            return None;
        }
        66 => {
            return Some(67);
        }
        67 => {
            l.v22 = (l.v20.wrapping_add(1_i64));
            l.n = (((l.v7 as i64).wrapping_sub((l.v20.wrapping_add(1_i64)))) as u64);
            return Some(if (((l.v7 as i64) > (l.v20.wrapping_add(1_i64))) && ((l.v22.wrapping_add(l.v8)) < -64_i64)) { 68 } else { 69 });
        }
        68 => {
            let _ = sub_1726a0(&[0_i64, 0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64, 0_i64]);
            return Some(69);
        }
        69 => {
            l.v137 = (l.v20.wrapping_add(l.v8));
            l.v23 = (l.v22.wrapping_add(l.v8));
            l.v24 = 0_i64;
            return Some(70);
        }
        70 => {
            return Some(if (2_i64 != 0_i64) { 71 } else { 91 });
        }
        71 => {
            l.v25 = (l.v24.wrapping_add(l.v8));
            return Some(if ((l.v20.wrapping_sub(l.v24)) <= 15_i64) { 72 } else { 82 });
        }
        72 => {
            return Some(if (l.v20 == l.v24) { 73 } else { 75 });
        }
        73 => {
            return Some(91);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v26 = 0_i64;
            return Some(76);
        }
        76 => {
            return Some(if ((l.v25.wrapping_add(l.v26)) != 59_i64) { 77 } else { 81 });
        }
        77 => {
            return Some(if ((l.v20.wrapping_sub(l.v24)) == 0_i64) { 78 } else { 80 });
        }
        78 => {
            return Some(92);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/12 | addr=0x9cb0b0 | source=crates/kr-audio/src/voice.rs:297 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9cb0b0_part2(l: &mut Locals9CB0B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_352c50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9caf30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(76);
        }
        81 => {
            return Some(86);
        }
        82 => {
            return Some(if ((sub_352c50(&[0_i64, 0_i64, (0_i64.wrapping_sub(l.v24))]) & 1_i64) == 0_i64) { 83 } else { 85 });
        }
        83 => {
            return Some(91);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(86);
        }
        86 => {
            l.v27 = l.v24;
            l.v24 = (l.v24 as i64).wrapping_add((l.v26.wrapping_add(1_i64)));
            l.v28 = (l.v27.wrapping_add(l.v26));
            return Some(if ((l.v28.wrapping_add(l.v8)) == 59_i64) { 87 } else { 89 });
        }
        87 => {
            return Some(93);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(70);
        }
        90 => {
            return Some(70);
        }
        91 => {
            return Some(92);
        }
        92 => {
            l.v28 = l.v20;
            return Some(93);
        }
        93 => {
            l.v29 = sub_a05910(&[0_i64, 0_i64]);
            return Some(if (l.v30 < 0_i64) { 94 } else { 95 });
        }
        94 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
            return Some(95);
        }
        95 => {
            l.v35 = (l.v30 as u64);
            return Some(if (l.v30 == 0_i64) { 96 } else { 98 });
        }
        96 => {
            l.ptr = 1_i64;
            return Some(102);
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v36 = l.v29;
            l.v37 = sub_308640(&[0_i64, 0_i64]);
            return Some(if (l.v37 == 0_i64) { 99 } else { 101 });
        }
        99 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(116);
        }
        100 => {
            return Some(101);
        }
        101 => {
            l.ptr = l.v37;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(102);
        }
        102 => {
            l.a1 = l.v142;
            return Some(if ((l.v20 >= 7_i64) && (bcmp(&[(0_i64.wrapping_add(5_i64)), (0_i64.wrapping_sub(7_i64)), 0_i64]) == 0_i64)) { 103 } else { 113 });
        }
        103 => {
            let _ = sub_9caf30(&[0_i64, 0_i64, 0_i64]);
            l.v42 = (l.v140.wrapping_add(0_i64));
            return Some(if ((l.v140.wrapping_add(0_i64)) != -1_i64) { 104 } else { 109 });
        }
        104 => {
            l.v38 = (l.v140.wrapping_add(1_i64));
            l.v20 = (l.v140.wrapping_add(2_i64));
            return Some(if ((l.v35 as i64) != 0_i64) { 105 } else { 107 });
        }
        105 => {
            return Some(121);
        }
        106 => {
            return Some(107);
        }
        107 => {
            return Some(123);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(if ((l.v35 as i64) != 0_i64) { 110 } else { 111 });
        }
        110 => {
            let _ = free(&[l.ptr]);
            return Some(111);
        }
        111 => {
            return Some(65);
        }
        112 => {
            return Some(113);
        }
        113 => {
            l.v38 = 1_i64;
            l.v20 = ((l.v7 as i64).wrapping_sub((l.v20.wrapping_add(1_i64))));
            return Some(if ((l.v7 as i64) != l.v22) { 114 } else { 119 });
        }
        114 => {
            l.v39 = sub_308640(&[0_i64, 0_i64]);
            return Some(if (l.v39 == 0_i64) { 115 } else { 118 });
        }
        115 => {
            return Some(116);
        }
        116 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(117);
        }
        117 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(118);
        }
        118 => {
            l.v40 = l.v23;
            l.v41 = l.v39;
            let _ = memcpy(&[0_i64, 0_i64, (l.n as i64)]);
            l.v38 = l.v41;
            return Some(119);
        }
        119 => {
            l.v42 = (l.n as i64);
            return Some(if ((l.v35 as i64) != 0_i64) { 120 } else { 122 });
        }
        _ => None,
    }
}

// split-helper 4/12 | addr=0x9cb0b0 | source=crates/kr-audio/src/voice.rs:297 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9cb0b0_part3(l: &mut Locals9CB0B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_197dd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            l.v43 = l.v38;
            let _ = free(&[l.ptr]);
            l.v38 = l.v43;
            return Some(122);
        }
        122 => {
            return Some(123);
        }
        123 => {
            return Some(if (l.v20 <= 3_i64) { 124 } else { 126 });
        }
        124 => {
            return Some(212);
        }
        125 => {
            return Some(126);
        }
        126 => {
            l.v44 = ((if (l.v38 == 1399285583_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v138 = l.v38;
            l.v145 = l.v42;
            l.na = (l.v20 as u64);
            return Some(if ((l.v44 as i64) != 0_i64) { 127 } else { 267 });
        }
        127 => {
            l.v147 = 0_i64;
            l.v148 = 0_i64;
            l.v149 = 0_i64;
            let _ = ((l.v146.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v146.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v146.wrapping_add(2_i64)), 0_i64);
            return Some(if (l.v20 < 27_i64) { 128 } else { 130 });
        }
        128 => {
            l.ptr = 8_i64;
            l.dest = 0_i64;
            l.v65 = 0_i64;
            return Some(218);
        }
        129 => {
            return Some(130);
        }
        130 => {
            l.v70 = 27_i64;
            l.v71 = (0_i64.wrapping_add(1_i64));
            l.ptr = 8_i64;
            l.v65 = 0_i64;
            l.v72 = 0_i64;
            l.v73 = (0_i64 as u64);
            return Some(131);
        }
        131 => {
            return Some(if true { 132 } else { 175 });
        }
        132 => {
            l.v74 = (((l.v73 as i64).wrapping_add(4_i64)) as u64);
            return Some(if (((l.v73 as i64) > -5_i64) || ((l.v74 as i64) > (l.na as i64))) { 133 } else { 134 });
        }
        133 => {
            let _ = sub_172550(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(134);
        }
        134 => {
            return Some(if ((l.v38.wrapping_add((l.v73 as i64))) != 1399285583_i64) { 135 } else { 137 });
        }
        135 => {
            return Some(175);
        }
        136 => {
            return Some(137);
        }
        137 => {
            l.v20 = ((l.v73 as i64).wrapping_add(26_i64));
            l.v75 = ((l.na as i64) as u64);
            return Some(if (l.v20 >= (l.na as i64)) { 138 } else { 140 });
        }
        138 => {
            return Some(117);
        }
        139 => {
            return Some(140);
        }
        140 => {
            l.v34 = ((l.v20.wrapping_add(l.v38)) as u64);
            l.v76 = (l.v70.wrapping_add((l.v34 as i64)));
            return Some(if ((l.v70.wrapping_add((l.v34 as i64))) > (l.na as i64)) { 141 } else { 143 });
        }
        141 => {
            return Some(177);
        }
        142 => {
            return Some(143);
        }
        143 => {
            return Some(if ((l.v20.wrapping_add(l.v38)) != 0_i64) { 144 } else { 167 });
        }
        144 => {
            l.v77 = (l.v38.wrapping_add(l.v70));
            l.v78 = 0_i64;
            l.dest = l.v77;
            l.v143 = (l.v34 as i64);
            return Some(145);
        }
        145 => {
            return Some(if true { 146 } else { 166 });
        }
        146 => {
            l.v79 = ((l.v78.wrapping_add(l.v77)) as u64);
            l.v73 = ((l.v76.wrapping_add((l.v79 as i64))) as u64);
            return Some(if ((l.v76.wrapping_add((l.v79 as i64))) > (l.na as i64)) { 147 } else { 149 });
        }
        147 => {
            return Some(177);
        }
        148 => {
            return Some(149);
        }
        149 => {
            return Some(if (((l.v146.wrapping_add(0_i64)).wrapping_sub(l.v72)) < (l.v79 as i64)) { 150 } else { 151 });
        }
        150 => {
            l.v144 = (l.v76 as u64);
            l.v80 = l.v38;
            let _ = sub_197dd0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v38 = l.v80;
            l.v76 = (l.v144 as i64);
            l.v71 = (l.v146.wrapping_add(1_i64));
            l.v72 = (l.v146.wrapping_add(2_i64));
            return Some(158);
        }
        151 => {
            return Some(if ((l.v78.wrapping_add(l.v77)) == 0_i64) { 152 } else { 157 });
        }
        152 => {
            let _ = ((l.v146.wrapping_add(2_i64)), l.v72);
            return Some(153);
        }
        153 => {
            let _ = qmemcpy(&[l.v140, l.v146, 0_i64]);
            let _ = ((l.v146.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v146.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v146.wrapping_add(2_i64)), 0_i64);
            return Some(if (l.v65 == l.v147) { 154 } else { 155 });
        }
        154 => {
            let _ = sub_224400(&[0_i64]);
            l.v34 = (l.v143 as u64);
            l.v77 = l.dest;
            l.ptr = l.v148;
            return Some(155);
        }
        155 => {
            let _ = qmemcpy(&[(l.ptr.wrapping_add((24_i64.wrapping_mul(l.v65)))), l.v140, 24_i64]);
            l.v65 = (l.v65.wrapping_add(1_i64));
            l.v149 = l.v65;
            l.v71 = 1_i64;
            l.v72 = 0_i64;
            return Some(162);
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(158);
        }
        158 => {
            let _ = memcpy(&[(0_i64.wrapping_add(l.v71)), (0_i64.wrapping_add(l.v38)), 0_i64]);
            l.v72 = (l.v72 as i64).wrapping_add((l.v79 as i64));
            let _ = ((l.v146.wrapping_add(2_i64)), l.v72);
            l.v77 = l.dest;
            l.v34 = (l.v143 as u64);
            return Some(if ((l.v79 as i64) != 255_i64) { 159 } else { 161 });
        }
        159 => {
            return Some(153);
        }
        _ => None,
    }
}

// split-helper 5/12 | addr=0x9cb0b0 | source=crates/kr-audio/src/voice.rs:297 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9cb0b0_part4(l: &mut Locals9CB0B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            return Some(162);
        }
        162 => {
            l.v38 = l.v138;
            l.v78 = (l.v78 as i64).wrapping_add(1_i64) as i64;
            l.v76 = (l.v73 as i64);
            return Some(if ((l.v34 as i64) == l.v78) { 163 } else { 165 });
        }
        163 => {
            return Some(168);
        }
        164 => {
            return Some(165);
        }
        165 => {
            return Some(145);
        }
        166 => {
            return Some(167);
        }
        167 => {
            l.v73 = ((l.v70.wrapping_add((l.v34 as i64))) as u64);
            return Some(168);
        }
        168 => {
            l.v70 = ((l.v73 as i64).wrapping_add(27_i64));
            return Some(if (((l.v73 as i64).wrapping_add(27_i64)) > (l.na as i64)) { 169 } else { 174 });
        }
        169 => {
            l.dest = l.v147;
            l.ptr = l.v148;
            return Some(if ((l.v146.wrapping_add(0_i64)) != 0_i64) { 170 } else { 172 });
        }
        170 => {
            l.v81 = (l.v146.wrapping_add(1_i64));
            return Some(216);
        }
        171 => {
            return Some(172);
        }
        172 => {
            return Some(218);
        }
        173 => {
            return Some(174);
        }
        174 => {
            return Some(131);
        }
        175 => {
            return Some(if (l.v65 == 0_i64) { 176 } else { 214 });
        }
        176 => {
            l.v65 = 0_i64;
            return Some(177);
        }
        177 => {
            return Some(if ((l.v146.wrapping_add(0_i64)) != 0_i64) { 178 } else { 179 });
        }
        178 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(179);
        }
        179 => {
            l.v122 = l.v148;
            return Some(if (l.v65 != 0_i64) { 180 } else { 185 });
        }
        180 => {
            l.v123 = (l.v148.wrapping_add(8_i64));
            return Some(181);
        }
        181 => {
            return Some(if ((l.v123.wrapping_sub(1_i64)) != 0_i64) { 182 } else { 183 });
        }
        182 => {
            let _ = free(&[0_i64]);
            return Some(183);
        }
        183 => {
            l.v123 = (l.v123 as i64).wrapping_add(3_i64);
            l.v65 = (l.v65.wrapping_sub(1_i64));
            return Some(if (l.v65 != 0_i64) { 181 } else { 184 });
        }
        184 => {
            return Some(185);
        }
        185 => {
            return Some(if (l.v147 != 0_i64) { 186 } else { 187 });
        }
        186 => {
            let _ = free(&[0_i64]);
            return Some(187);
        }
        187 => {
            l.v38 = l.v138;
            l.v42 = l.v145;
            l.v20 = (l.na as i64);
            return Some(188);
        }
        188 => {
            l.a1 = l.v142;
            return Some(if ((l.v20 >= 44_i64) && ((l.v38 == 1179011410_i64) && ((l.v38.wrapping_add(8_i64)) == 1163280727_i64))) { 189 } else { 211 });
        }
        189 => {
            l.v124 = (0_i64 as i32);
            l.v125 = (12_i64 as u64);
            l.v126 = (20_i64 as u64);
            return Some(190);
        }
        190 => {
            return Some(if ((l.v126 as i64) < ((l.v125 as i64).wrapping_add(4_i64))) { 191 } else { 192 });
        }
        191 => {
            let _ = sub_172550(&[(0_i64.wrapping_add(4_i64)), 0_i64, 0_i64, 0_i64]);
            return Some(192);
        }
        192 => {
            return Some(if ((l.v125 as i64) >= -4_i64) { 193 } else { 194 });
        }
        193 => {
            let _ = sub_172550(&[0_i64, (0_i64.wrapping_add(4_i64)), 0_i64, 0_i64]);
            return Some(194);
        }
        194 => {
            l.v129 = (l.v38.wrapping_add(((l.v125 as i64).wrapping_add(4_i64))));
            l.v130 = ((l.v38.wrapping_add((l.v125 as i64))) as i32);
            return Some(if ((l.v130 as i64) == 100_i64) { 195 } else { 202 });
        }
        195 => {
            return Some(if (((l.v38.wrapping_add(((l.v125 as i64).wrapping_add(1_i64)))) != 97_i64) || (((l.v38.wrapping_add(((l.v125 as i64).wrapping_add(2_i64)))) != 116_i64) || ((l.v38.wrapping_add(((l.v125 as i64).wrapping_add(3_i64)))) != 97_i64))) { 196 } else { 198 });
        }
        196 => {
            return Some(209);
        }
        197 => {
            return Some(198);
        }
        198 => {
            return Some(if ((l.v124 as i64) != 0_i64) { 199 } else { 201 });
        }
        199 => {
            l.v131 = (({ let _d = (l.v124 as i64); if _d == 0 { 0_i64 } else { l.v129.wrapping_div(_d) } }) as f64);
            l.v132 = l.v142;
            let _ = (l.v142, l.v145);
            let _ = ((l.v132.wrapping_add(1_i64)), l.v138);
            let _ = ((l.v132.wrapping_add(2_i64)), (l.na as i64));
            let _ = ((l.v132.wrapping_add(3_i64)), (l.v131 as i64));
            return None;
        }
        _ => None,
    }
}

// split-helper 6/12 | addr=0x9cb0b0 | source=crates/kr-audio/src/voice.rs:297 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9cb0b0_part5(l: &mut Locals9CB0B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            l.a1 = l.v142;
            l.v38 = l.v138;
            return Some(208);
        }
        202 => {
            return Some(if (((l.v130 as i64) != 102_i64) || (((l.v38.wrapping_add(((l.v125 as i64).wrapping_add(1_i64)))) != 109_i64) || (((l.v38.wrapping_add(((l.v125 as i64).wrapping_add(2_i64)))) != 116_i64) || ((l.v129 < 12_i64) || ((l.v38.wrapping_add(((l.v125 as i64).wrapping_add(3_i64)))) != 32_i64))))) { 203 } else { 205 });
        }
        203 => {
            return Some(209);
        }
        204 => {
            return Some(205);
        }
        205 => {
            return Some(if (((l.v125 as i64).wrapping_add(20_i64)) > l.v20) { 206 } else { 207 });
        }
        206 => {
            let _ = sub_172550(&[(0_i64.wrapping_add(16_i64)), (0_i64.wrapping_add(20_i64)), 0_i64, 0_i64]);
            return Some(207);
        }
        207 => {
            l.v38 = l.v138;
            l.v124 = ((l.v138.wrapping_add(((l.v125 as i64).wrapping_add(16_i64)))) as i32);
            l.a1 = l.v142;
            return Some(208);
        }
        208 => {
            l.v42 = l.v145;
            l.v20 = (l.na as i64);
            return Some(209);
        }
        209 => {
            l.v127 = (l.v129 & 1_i64);
            l.v128 = (l.v129.wrapping_add((l.v125 as i64)));
            l.v126 = ((l.v127.wrapping_add((l.v128.wrapping_add(16_i64)))) as u64);
            l.v125 = ((l.v127.wrapping_add((l.v128.wrapping_add(8_i64)))) as u64);
            return Some(if ((l.v126 as i64) <= l.v20) { 190 } else { 210 });
        }
        210 => {
            return Some(211);
        }
        211 => {
            return Some(212);
        }
        212 => {
            let _ = (l.a1, -1_i64);
            return Some(441);
        }
        213 => {
            return Some(214);
        }
        214 => {
            l.dest = l.v147;
            return Some(if ((l.v146.wrapping_add(0_i64)) != 0_i64) { 215 } else { 217 });
        }
        215 => {
            l.v81 = l.v71;
            return Some(216);
        }
        216 => {
            let _ = free(&[0_i64]);
            return Some(217);
        }
        217 => {
            return Some(218);
        }
        218 => {
            l.v38 = l.v138;
            l.v42 = l.v145;
            l.v20 = (l.na as i64);
            return Some(if (l.dest == -1_i64) { 219 } else { 221 });
        }
        219 => {
            return Some(188);
        }
        220 => {
            return Some(221);
        }
        221 => {
            return Some(if (l.v65 != 0_i64) { 222 } else { 263 });
        }
        222 => {
            l.v66 = ((l.ptr.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v66 as i64) >= 8_i64) { 223 } else { 258 });
        }
        223 => {
            l.v67 = (l.ptr.wrapping_add(8_i64));
            return Some(if ((l.v67 == 7233173838382854223_i64) && ((l.v66 as i64) >= 12_i64)) { 224 } else { 257 });
        }
        224 => {
            return Some(if ((l.v66 as i64) <= 10_i64) { 225 } else { 227 });
        }
        225 => {
            return Some(411);
        }
        226 => {
            return Some(227);
        }
        227 => {
            return Some(if ((l.v66 as i64) == 11_i64) { 228 } else { 229 });
        }
        228 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(229);
        }
        229 => {
            l.v144 = ((l.v67.wrapping_add(5_i64)) as u64);
            return Some(if (l.ptr != 0_i64) { 230 } else { 231 });
        }
        230 => {
            let _ = free(&[0_i64]);
            return Some(231);
        }
        231 => {
            l.v31 = (l.ptr as u64);
            l.v68 = (l.ptr.wrapping_add((24_i64.wrapping_mul(l.v65))));
            return Some(if (l.v65 == (0_i64.wrapping_add(1_i64))) { 232 } else { 233 });
        }
        232 => {
            l.v69 = (l.ptr.wrapping_add(24_i64));
            return Some(248);
        }
        233 => {
            l.v69 = (l.ptr.wrapping_add(48_i64));
            l.v116 = (l.ptr.wrapping_add(24_i64));
            return Some(if (l.v116 != -1_i64) { 234 } else { 247 });
        }
        234 => {
            return Some(if (l.v116 != 0_i64) { 235 } else { 236 });
        }
        235 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.ptr.wrapping_add(32_i64))]); 0_i64 })]);
            return Some(236);
        }
        236 => {
            l.v117 = l.ptr;
            return Some(if (l.v65 != (0_i64.wrapping_add(2_i64))) { 237 } else { 245 });
        }
        237 => {
            l.v117 = l.ptr;
            return Some(238);
        }
        238 => {
            l.v118 = l.v69;
            l.v119 = (l.v69.wrapping_add(1_i64));
            l.v31 = ((l.v69.wrapping_add(2_i64)) as u64);
            return Some(if ((l.v31 as i64) != 0_i64) { 239 } else { 240 });
        }
        239 => {
            let _ = (l.v117, l.v118);
            let _ = ((l.v117.wrapping_add(1_i64)), l.v119);
            let _ = ((l.v117.wrapping_add(2_i64)), (l.v31 as i64));
            l.v117 = (l.v117 as i64).wrapping_add(24_i64);
            return Some(243);
        }
        _ => None,
    }
}

// split-helper 7/12 | addr=0x9cb0b0 | source=crates/kr-audio/src/voice.rs:297 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9cb0b0_part6(l: &mut Locals9CB0B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _BitScanReverse = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { if (x as u32) == 0 { 0_i64 } else { (u32::BITS - 1 - (x as u32).leading_zeros()) as i64 } } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(if (l.v118 != 0_i64) { 241 } else { 242 });
        }
        241 => {
            let _ = free(&[0_i64]);
            return Some(242);
        }
        242 => {
            return Some(243);
        }
        243 => {
            l.v69 = (l.v69 as i64).wrapping_add(24_i64);
            return Some(if (l.v69 != l.v68) { 238 } else { 244 });
        }
        244 => {
            return Some(245);
        }
        245 => {
            return Some(255);
        }
        246 => {
            return Some(247);
        }
        247 => {
            return Some(248);
        }
        248 => {
            l.v117 = l.ptr;
            return Some(if (l.v68 != l.v69) { 249 } else { 254 });
        }
        249 => {
            l.v120 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v68.wrapping_sub(l.v69)).wrapping_div(_d) } }) as u64);
            l.v121 = (l.v69.wrapping_add(8_i64));
            return Some(250);
        }
        250 => {
            return Some(if ((l.v121.wrapping_sub(1_i64)) != 0_i64) { 251 } else { 252 });
        }
        251 => {
            let _ = free(&[0_i64]);
            return Some(252);
        }
        252 => {
            l.v121 = (l.v121 as i64).wrapping_add(3_i64);
            l.v120 = (l.v120 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v120 as i64) != 0_i64) { 250 } else { 253 });
        }
        253 => {
            l.v117 = l.ptr;
            return Some(254);
        }
        254 => {
            return Some(255);
        }
        255 => {
            l.v46 = ((-6148914691236517205_i64.wrapping_mul(((l.v117.wrapping_add((l.ptr.wrapping_neg()))).wrapping_shr((3_i64 as u32))))) as u64);
            return Some(378);
        }
        256 => {
            return Some(257);
        }
        257 => {
            return Some(258);
        }
        258 => {
            l.v90 = (l.ptr.wrapping_add(8_i64));
            return Some(259);
        }
        259 => {
            return Some(if ((l.v90.wrapping_sub(1_i64)) != 0_i64) { 260 } else { 261 });
        }
        260 => {
            let _ = free(&[0_i64]);
            return Some(261);
        }
        261 => {
            l.v90 = (l.v90 as i64).wrapping_add(3_i64);
            l.v65 = (l.v65.wrapping_sub(1_i64));
            return Some(if (l.v65 != 0_i64) { 259 } else { 262 });
        }
        262 => {
            return Some(263);
        }
        263 => {
            l.v38 = l.v138;
            l.v42 = l.v145;
            l.v20 = (l.na as i64);
            return Some(if (l.dest != 0_i64) { 264 } else { 265 });
        }
        264 => {
            let _ = free(&[l.ptr]);
            l.v38 = l.v138;
            return Some(265);
        }
        265 => {
            return Some(188);
        }
        266 => {
            return Some(267);
        }
        267 => {
            return Some(if (l.v38 != -1545648870_i64) { 268 } else { 270 });
        }
        268 => {
            return Some(188);
        }
        269 => {
            return Some(270);
        }
        270 => {
            let _ = ((l.v140.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v140.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v140.wrapping_add(2_i64)), 0_i64);
            l.v45 = 0_i64;
            l.v46 = (0_i64 as u64);
            l.v144 = (0_i64 as u64);
            l.v47 = (0_i64 as u64);
            return Some(271);
        }
        271 => {
            l.v48 = ((l.v47 as i64) as u64);
            return Some(272);
        }
        272 => {
            return Some(if true { 273 } else { 369 });
        }
        273 => {
            l.v49 = (l.v38.wrapping_add((l.v48 as i64)));
            return Some(if ((l.v38.wrapping_add((l.v48 as i64))) == 0_i64) { 274 } else { 276 });
        }
        274 => {
            return Some(369);
        }
        275 => {
            return Some(276);
        }
        276 => {
            let _ = _BitScanReverse(&[(l.v50 as i64), l.v49]);
            l.v31 = (((l.v50 as i64) ^ 7_i64) as u64);
            return Some(if ((l.v20.wrapping_add(((l.v48 as i64).wrapping_neg()))) <= (l.v31 as i64)) { 277 } else { 279 });
        }
        277 => {
            return Some(369);
        }
        278 => {
            return Some(279);
        }
        279 => {
            return Some(if ((l.v31 as i64) != 0_i64) { 280 } else { 290 });
        }
        _ => None,
    }
}

// split-helper 8/12 | addr=0x9cb0b0 | source=crates/kr-audio/src/voice.rs:297 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9cb0b0_part7(l: &mut Locals9CB0B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _BitScanReverse = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { if (x as u32) == 0 { 0_i64 } else { (u32::BITS - 1 - (x as u32).leading_zeros()) as i64 } } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            l.v49 = ((l.v38.wrapping_add(((l.v48 as i64).wrapping_add(1_i64)))) | (l.v49.wrapping_shl((8_i64 as u32))));
            return Some(if ((l.v31 as i64) != 1_i64) { 281 } else { 289 });
        }
        281 => {
            l.v49 = ((l.v38.wrapping_add(((l.v48 as i64).wrapping_add(2_i64)))) | (l.v49.wrapping_shl((8_i64 as u32))));
            return Some(if ((l.v31 as i64) != 2_i64) { 282 } else { 288 });
        }
        282 => {
            l.v49 = ((l.v38.wrapping_add(((l.v48 as i64).wrapping_add(3_i64)))) | (l.v49.wrapping_shl((8_i64 as u32))));
            return Some(if ((l.v31 as i64) != 3_i64) { 283 } else { 287 });
        }
        283 => {
            l.v49 = ((l.v38.wrapping_add(((l.v48 as i64).wrapping_add(4_i64)))) | (l.v49.wrapping_shl((8_i64 as u32))));
            return Some(if (((l.v31 as i64) == 4_i64) || (({ let _ = ({ l.v49 = ((l.v138.wrapping_add(((l.v48 as i64).wrapping_add(5_i64)))) | (l.v49.wrapping_shl((8_i64 as u32)))); (l.v49 as i64) }); ((l.v31 as i64) == 5_i64) }) || (({ let _ = ({ l.v49 = ((l.v138.wrapping_add(((l.v48 as i64).wrapping_add(6_i64)))) | (l.v49.wrapping_shl((8_i64 as u32)))); (l.v49 as i64) }); ((l.v31 as i64) == 6_i64) }) || ({ let _ = ({ l.v49 = ((l.v138.wrapping_add(((l.v48 as i64).wrapping_add(7_i64)))) | (l.v49.wrapping_shl((8_i64 as u32)))); (l.v49 as i64) }); ((l.v31 as i64) == 7_i64) })))) { 284 } else { 285 });
        }
        284 => {
            l.v38 = l.v138;
            return Some(286);
        }
        285 => {
            l.v38 = l.v138;
            l.v49 = ((l.v138.wrapping_add(((l.v48 as i64).wrapping_add(8_i64)))) | (l.v49.wrapping_shl((8_i64 as u32))));
            return Some(286);
        }
        286 => {
            l.v20 = (l.na as i64);
            return Some(287);
        }
        287 => {
            return Some(288);
        }
        288 => {
            return Some(289);
        }
        289 => {
            return Some(290);
        }
        290 => {
            l.v51 = (((l.v48 as i64).wrapping_add(((l.v31 as i64).wrapping_add(1_i64)))) as u64);
            l.v31 = ((l.v20.wrapping_add(((l.v51 as i64).wrapping_neg()))) as u64);
            return Some(if (l.v20 < (l.v51 as i64)) { 291 } else { 292 });
        }
        291 => {
            let _ = sub_172550(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(292);
        }
        292 => {
            return Some(if (l.v20 == (l.v51 as i64)) { 293 } else { 295 });
        }
        293 => {
            return Some(369);
        }
        294 => {
            return Some(295);
        }
        295 => {
            l.v52 = ((l.v38.wrapping_add((l.v51 as i64))) as u32);
            return Some(if ((l.v38.wrapping_add((l.v51 as i64))) == 0_i64) { 296 } else { 298 });
        }
        296 => {
            return Some(369);
        }
        297 => {
            return Some(298);
        }
        298 => {
            let _ = _BitScanReverse(&[(l.v53 as i64), (l.v52 as i64)]);
            l.v54 = (((l.v53 as i64) ^ 7_i64) as u64);
            return Some(if ((l.v31 as i64) <= (l.v54 as i64)) { 299 } else { 301 });
        }
        299 => {
            return Some(369);
        }
        300 => {
            return Some(301);
        }
        301 => {
            l.v34 = (((0_i64.wrapping_shr(((l.v54 as i64) as u32))).wrapping_sub(1_i64)) as u64);
            l.v55 = (((l.v34 as i64) & (l.v52 as i64)) as u64);
            return Some(if ((l.v54 as i64) != 0_i64) { 302 } else { 312 });
        }
        302 => {
            l.v55 = (((l.v38.wrapping_add(((l.v51 as i64).wrapping_add(1_i64)))) | ((l.v55 as i64).wrapping_shl((8_i64 as u32)))) as u64);
            return Some(if ((l.v54 as i64) != 1_i64) { 303 } else { 311 });
        }
        303 => {
            l.v55 = (((l.v38.wrapping_add(((l.v51 as i64).wrapping_add(2_i64)))) | ((l.v55 as i64).wrapping_shl((8_i64 as u32)))) as u64);
            return Some(if ((l.v54 as i64) != 2_i64) { 304 } else { 310 });
        }
        304 => {
            l.v55 = (((l.v38.wrapping_add(((l.v51 as i64).wrapping_add(3_i64)))) | ((l.v55 as i64).wrapping_shl((8_i64 as u32)))) as u64);
            return Some(if ((l.v54 as i64) != 3_i64) { 305 } else { 309 });
        }
        305 => {
            l.v55 = (((l.v38.wrapping_add(((l.v51 as i64).wrapping_add(4_i64)))) | ((l.v55 as i64).wrapping_shl((8_i64 as u32)))) as u64);
            return Some(if (((l.v54 as i64) == 4_i64) || (({ let _ = ({ l.v55 = (((l.v138.wrapping_add(((l.v51 as i64).wrapping_add(5_i64)))) | ((l.v55 as i64).wrapping_shl((8_i64 as u32)))) as u64); (l.v55 as i64) }); ((l.v54 as i64) == 5_i64) }) || (({ let _ = ({ l.v55 = (((l.v138.wrapping_add(((l.v51 as i64).wrapping_add(6_i64)))) | ((l.v55 as i64).wrapping_shl((8_i64 as u32)))) as u64); (l.v55 as i64) }); ((l.v54 as i64) == 6_i64) }) || ({ let _ = ({ l.v55 = (((l.v138.wrapping_add(((l.v51 as i64).wrapping_add(7_i64)))) | ((l.v55 as i64).wrapping_shl((8_i64 as u32)))) as u64); (l.v55 as i64) }); ((l.v54 as i64) == 7_i64) })))) { 306 } else { 307 });
        }
        306 => {
            l.v38 = l.v138;
            return Some(308);
        }
        307 => {
            l.v38 = l.v138;
            l.v55 = (((l.v138.wrapping_add(((l.v51 as i64).wrapping_add(8_i64)))) | ((l.v55 as i64).wrapping_shl((8_i64 as u32)))) as u64);
            return Some(308);
        }
        308 => {
            l.v20 = (l.na as i64);
            return Some(309);
        }
        309 => {
            return Some(310);
        }
        310 => {
            return Some(311);
        }
        311 => {
            return Some(312);
        }
        312 => {
            l.v56 = (((l.v54 as i64).wrapping_add(1_i64)) as u64);
            l.v31 = ((7_i64.wrapping_mul((l.v56 as i64))) as u64);
            l.v57 = ((l.v55 as i64) ^ (-1_i64.wrapping_shl(((7_i64.wrapping_mul((l.v56 as i64))) as u32))));
            return Some(if (l.v57 != -1_i64) { 313 } else { 314 });
        }
        313 => {
            l.v57 = (l.v55 as i64);
            return Some(314);
        }
        314 => {
            l.v48 = (((l.v51 as i64).wrapping_add((l.v56 as i64))) as u64);
            return Some(if ((l.v49 == 440786851_i64) && (l.v57 != -1_i64)) { 315 } else { 316 });
        }
        315 => {
            l.v48 = ((l.v48 as i64).wrapping_add(l.v57) as u64);
            return Some(365);
        }
        316 => {
            return Some(if (l.v49 > 408125542_i64) { 317 } else { 360 });
        }
        317 => {
            return Some(if ((l.v49 != 408125543_i64) && ((l.v49 != 440786851_i64) && (l.v49 != 524531317_i64))) { 318 } else { 359 });
        }
        318 => {
            return Some(319);
        }
        319 => {
            return Some(if (l.v57 == -1_i64) { 320 } else { 322 });
        }
        _ => None,
    }
}

// split-helper 9/12 | addr=0x9cb0b0 | source=crates/kr-audio/src/voice.rs:297 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9cb0b0_part8(l: &mut Locals9CB0B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _BitScanReverse = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { if (x as u32) == 0 { 0_i64 } else { (u32::BITS - 1 - (x as u32).leading_zeros()) as i64 } } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(350);
        }
        321 => {
            return Some(322);
        }
        322 => {
            l.v58 = (((l.v48 as i64).wrapping_add(l.v57)) as u64);
            l.v47 = ((l.v58 as i64) as u64);
            return Some(if ((l.na as i64) < (l.v58 as i64)) { 323 } else { 324 });
        }
        323 => {
            l.v47 = ((l.na as i64) as u64);
            return Some(324);
        }
        324 => {
            l.v59 = (((l.v47 as i64).wrapping_sub((l.v48 as i64))) as u64);
            return Some(if ((l.v47 as i64) < (l.v48 as i64)) { 325 } else { 326 });
        }
        325 => {
            let _ = sub_172550(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(326);
        }
        326 => {
            l.v31 = (l.v138 as u64);
            l.v60 = (l.v138.wrapping_add((l.v48 as i64)));
            return Some(if ((l.v49 != 161_i64) && (l.v49 != 163_i64)) { 327 } else { 331 });
        }
        327 => {
            return Some(if ((l.v49 == 25506_i64) && (((l.v59 as i64) > 11_i64) && (l.v60 == 7233173838382854223_i64))) { 328 } else { 329 });
        }
        328 => {
            l.v144 = ((l.v60.wrapping_add(5_i64)) as u64);
            return Some(329);
        }
        329 => {
            return Some(348);
        }
        330 => {
            return Some(331);
        }
        331 => {
            return Some(if ((l.v47 as i64) == (l.v48 as i64)) { 332 } else { 334 });
        }
        332 => {
            return Some(348);
        }
        333 => {
            return Some(334);
        }
        334 => {
            l.v31 = (l.v60 as u64);
            return Some(if (l.v60 == 0_i64) { 335 } else { 337 });
        }
        335 => {
            return Some(348);
        }
        336 => {
            return Some(337);
        }
        337 => {
            let _ = _BitScanReverse(&[(l.v61 as i64), (l.v31 as i64)]);
            l.v62 = (((l.v61 as i64) ^ 7_i64) as u64);
            return Some(if ((l.v59 as i64) <= (l.v62 as i64)) { 338 } else { 340 });
        }
        338 => {
            return Some(348);
        }
        339 => {
            return Some(340);
        }
        340 => {
            l.v31 = (((l.v62 as i64).wrapping_add(4_i64)) as u64);
            l.ptr = ((l.v62 as i64).wrapping_add(4_i64));
            l.v63 = ((if ((l.v59 as i64) <= ((l.v62 as i64).wrapping_add(4_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v20 = ((l.v59 as i64).wrapping_sub(((l.v62 as i64).wrapping_add(4_i64))));
            return Some(if ((!((l.v63 as i64) != 0_i64)) && (((l.v60.wrapping_add(((l.v62 as i64).wrapping_add(3_i64)))) & 6_i64) == 0_i64)) { 341 } else { 347 });
        }
        341 => {
            l.dest = sub_308640(&[0_i64, 0_i64]);
            return Some(if (l.dest == 0_i64) { 342 } else { 344 });
        }
        342 => {
            return Some(116);
        }
        343 => {
            return Some(344);
        }
        344 => {
            let _ = memcpy(&[l.dest, (0_i64.wrapping_add(l.ptr)), 0_i64]);
            return Some(if ((l.v46 as i64) == (l.v140.wrapping_add(0_i64))) { 345 } else { 346 });
        }
        345 => {
            let _ = sub_224400(&[0_i64]);
            l.v45 = (l.v140.wrapping_add(1_i64));
            return Some(346);
        }
        346 => {
            l.v64 = (3_i64.wrapping_mul((l.v46 as i64)));
            let _ = ((l.v45.wrapping_add(l.v64)), l.v20);
            l.v31 = (l.dest as u64);
            let _ = ((l.v45.wrapping_add((l.v64.wrapping_add(1_i64)))), l.dest);
            let _ = ((l.v45.wrapping_add((l.v64.wrapping_add(2_i64)))), l.v20);
            let _ = ((l.v140.wrapping_add(2_i64)), 0_i64);
            return Some(347);
        }
        347 => {
            return Some(348);
        }
        348 => {
            l.v20 = (l.na as i64);
            l.v38 = l.v138;
            return Some(if ((l.v58 as i64) >= (l.na as i64)) { 349 } else { 357 });
        }
        349 => {
            return Some(350);
        }
        350 => {
            l.dest = (l.v140.wrapping_add(0_i64));
            return Some(if ((l.v46 as i64) != 0_i64) { 351 } else { 352 });
        }
        351 => {
            l.ptr = (l.v140.wrapping_add(1_i64));
            return Some(355);
        }
        352 => {
            return Some(if (l.dest != 0_i64) { 353 } else { 354 });
        }
        353 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(354);
        }
        354 => {
            l.dest = -1_i64;
            return Some(355);
        }
        355 => {
            return Some(378);
        }
        356 => {
            return Some(357);
        }
        357 => {
            return Some(271);
        }
        358 => {
            return Some(359);
        }
        359 => {
            return Some(364);
        }
        _ => None,
    }
}

// split-helper 10/12 | addr=0x9cb0b0 | source=crates/kr-audio/src/voice.rs:297 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9cb0b0_part9(l: &mut Locals9CB0B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let calloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let j_free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_197dd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1f0d620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1f0dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(if ((l.v49 != 160_i64) && ((l.v49 != 174_i64) && (l.v49 != 374648427_i64))) { 361 } else { 363 });
        }
        361 => {
            return Some(319);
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
            return Some(if ((l.v48 as i64) >= l.v20) { 366 } else { 368 });
        }
        366 => {
            return Some(350);
        }
        367 => {
            return Some(368);
        }
        368 => {
            return Some(272);
        }
        369 => {
            l.v82 = (l.v140.wrapping_add(1_i64));
            return Some(if ((l.v46 as i64) != 0_i64) { 370 } else { 375 });
        }
        370 => {
            l.v83 = ((l.v140.wrapping_add(1_i64)).wrapping_add(8_i64));
            return Some(371);
        }
        371 => {
            return Some(if ((l.v83.wrapping_sub(1_i64)) != 0_i64) { 372 } else { 373 });
        }
        372 => {
            let _ = free(&[0_i64]);
            return Some(373);
        }
        373 => {
            l.v83 = (l.v83 as i64).wrapping_add(3_i64);
            l.v46 = (l.v46 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v46 as i64) != 0_i64) { 371 } else { 374 });
        }
        374 => {
            return Some(375);
        }
        375 => {
            l.dest = -1_i64;
            return Some(if ((l.v140.wrapping_add(0_i64)) != 0_i64) { 376 } else { 377 });
        }
        376 => {
            let _ = free(&[0_i64]);
            return Some(377);
        }
        377 => {
            return Some(378);
        }
        378 => {
            l.v38 = l.v138;
            l.v42 = l.v145;
            l.v20 = (l.na as i64);
            return Some(if (l.dest == -1_i64) { 379 } else { 381 });
        }
        379 => {
            return Some(188);
        }
        380 => {
            return Some(381);
        }
        381 => {
            let _ = ((((l.v146.wrapping_add(0_i64)) as u32) as i64), 0_i64);
            l.nb = sub_1f0d620(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.nb == 0_i64) || ((((l.v146.wrapping_add(0_i64)) as u32) as i64) != 0_i64)) { 382 } else { 384 });
        }
        382 => {
            let _ = (l.v142, -1_i64);
            return Some(432);
        }
        383 => {
            return Some(384);
        }
        384 => {
            let _ = ((l.v140.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v140.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v140.wrapping_add(2_i64)), 0_i64);
            l.v84 = calloc(&[0_i64, 0_i64]);
            return Some(if (l.v84 == 0_i64) { 385 } else { 387 });
        }
        385 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(409);
        }
        386 => {
            return Some(387);
        }
        387 => {
            l.v85 = l.v84;
            return Some(if ((l.v46 as i64) != 0_i64) { 388 } else { 397 });
        }
        388 => {
            l.v143 = 0_i64;
            l.v86 = (0_i64 as u64);
            l.v87 = 0_i64;
            return Some(389);
        }
        389 => {
            l.v88 = (sub_1f0dd80(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.ptr.wrapping_add((l.v87.wrapping_add(8_i64))))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.ptr.wrapping_add((l.v87.wrapping_add(16_i64))))]); 0_i64 }), 0_i64, 0_i64, 0_i64]) as u32);
            return Some(if ((l.v88 as i64) > 0_i64) { 390 } else { 395 });
        }
        390 => {
            l.v89 = (l.v88 as i64);
            return Some(if ((l.v88 as i64) >= 5761_i64) { 391 } else { 392 });
        }
        391 => {
            let _ = sub_172550(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(392);
        }
        392 => {
            return Some(if (((l.v140.wrapping_add(0_i64)).wrapping_sub((l.v86 as i64))) < (l.v88 as i64)) { 393 } else { 394 });
        }
        393 => {
            let _ = sub_197dd0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v143 = (l.v140.wrapping_add(1_i64));
            l.v86 = ((l.v140.wrapping_add(2_i64)) as u64);
            return Some(394);
        }
        394 => {
            let _ = memcpy(&[(0_i64.wrapping_add((4_i64.wrapping_mul((l.v86 as i64))))), 0_i64, (0_i64.wrapping_mul(l.v89))]);
            l.v86 = ((l.v86 as i64).wrapping_add(l.v89) as u64);
            let _ = ((l.v140.wrapping_add(2_i64)), (l.v86 as i64));
            return Some(395);
        }
        395 => {
            l.v87 = (l.v87 as i64).wrapping_add(24_i64);
            return Some(if ((24_i64.wrapping_mul((l.v46 as i64))) != l.v87) { 389 } else { 396 });
        }
        396 => {
            return Some(398);
        }
        397 => {
            l.v86 = (0_i64 as u64);
            return Some(398);
        }
        398 => {
            let _ = j_free(&[0_i64]);
            l.v91 = ((l.v144 as i64) as u64);
            return Some(if ((l.v86 as i64) < (l.v144 as i64)) { 399 } else { 400 });
        }
        399 => {
            l.v91 = ((l.v86 as i64) as u64);
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/12 | addr=0x9cb0b0 | source=crates/kr-audio/src/voice.rs:297 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9cb0b0_part10(l: &mut Locals9CB0B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let fmaxf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).max(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fminf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).min(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_197dd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            l.v92 = (((l.v86 as i64).wrapping_sub((l.v91 as i64))) as u64);
            l.v150 = (4_i64.wrapping_mul(((l.v86 as i64).wrapping_sub((l.v91 as i64)))));
            l.v143 = 0_i64;
            return Some(if ((l.v86 as i64) > (l.v144 as i64)) { 401 } else { 405 });
        }
        401 => {
            l.v143 = malloc(&[(0_i64.wrapping_mul((l.v92 as i64)))]);
            return Some(if (l.v143 == 0_i64) { 402 } else { 404 });
        }
        402 => {
            return Some(410);
        }
        403 => {
            return Some(404);
        }
        404 => {
            return Some(405);
        }
        405 => {
            l.v93 = (l.v140.wrapping_add(1_i64));
            let _ = memcpy(&[0_i64, ((0_i64.wrapping_add(1_i64)).wrapping_add((4_i64.wrapping_mul((l.v91 as i64))))), (0_i64.wrapping_mul((l.v92 as i64)))]);
            let _ = free(&[0_i64]);
            return Some(if ((l.v140.wrapping_add(0_i64)) != 0_i64) { 406 } else { 407 });
        }
        406 => {
            let _ = free(&[0_i64]);
            return Some(407);
        }
        407 => {
            l.v94 = (2_i64.wrapping_mul((l.v92 as i64)));
            l.v42 = (l.v94.wrapping_add(44_i64));
            l.v95 = malloc(&[(0_i64.wrapping_add(44_i64))]);
            return Some(if (l.v95 == 0_i64) { 408 } else { 412 });
        }
        408 => {
            return Some(409);
        }
        409 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(410);
        }
        410 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(411);
        }
        411 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(412);
        }
        412 => {
            let _ = ((l.v140.wrapping_add(0_i64)), (l.v94.wrapping_add(44_i64)));
            let _ = ((l.v140.wrapping_add(1_i64)), l.v95);
            let _ = (l.v95, 1179011410_i64);
            let _ = ((l.v95.wrapping_add(1_i64)), (l.v94.wrapping_add(36_i64)));
            let _ = ((l.v95.wrapping_add(1_i64)), 2338614392529502551_i64);
            let _ = ((l.v95.wrapping_add(4_i64)), 16_i64);
            let _ = ((l.v95.wrapping_add(10_i64)), 1_i64);
            let _ = ((l.v95.wrapping_add(11_i64)), 1_i64);
            let _ = ((l.v140.wrapping_add(2_i64)), 0_i64);
            l.v96 = (l.v140.wrapping_add(0_i64));
            l.v97 = 0_i64;
            return Some(if (((l.v140.wrapping_add(0_i64)) & -4_i64) == 24_i64) { 413 } else { 414 });
        }
        413 => {
            let _ = sub_197dd0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v96 = (l.v140.wrapping_add(0_i64));
            l.v97 = (l.v140.wrapping_add(2_i64));
            return Some(414);
        }
        414 => {
            l.v98 = (l.v140.wrapping_add(1_i64));
            let _ = (((l.v140.wrapping_add(1_i64)).wrapping_add(l.v97)), 48000_i64);
            l.v99 = (l.v97.wrapping_add(4_i64));
            let _ = ((l.v140.wrapping_add(2_i64)), l.v99);
            return Some(if ((l.v96.wrapping_sub(l.v99)) <= 3_i64) { 415 } else { 416 });
        }
        415 => {
            let _ = sub_197dd0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v99 = (l.v140.wrapping_add(2_i64));
            l.v96 = (l.v140.wrapping_add(0_i64));
            l.v98 = (l.v140.wrapping_add(1_i64));
            return Some(416);
        }
        416 => {
            let _ = ((l.v99.wrapping_add(l.v98)), 96000_i64);
            l.v100 = (l.v99.wrapping_add(4_i64));
            let _ = ((l.v140.wrapping_add(2_i64)), l.v100);
            return Some(if ((l.v96.wrapping_sub(l.v100)) <= 1_i64) { 417 } else { 418 });
        }
        417 => {
            let _ = sub_197dd0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v98 = (l.v140.wrapping_add(1_i64));
            l.v100 = (l.v140.wrapping_add(2_i64));
            return Some(418);
        }
        418 => {
            let _ = ((l.v100.wrapping_add(l.v98)), 2_i64);
            l.v101 = (l.v100.wrapping_add(2_i64));
            let _ = ((l.v140.wrapping_add(2_i64)), l.v101);
            l.v102 = (l.v140.wrapping_add(0_i64));
            return Some(if (((l.v140.wrapping_add(0_i64)).wrapping_sub(l.v101)) <= (0_i64.wrapping_add(1_i64))) { 419 } else { 420 });
        }
        419 => {
            let _ = sub_197dd0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v102 = (l.v140.wrapping_add(0_i64));
            l.v101 = (l.v140.wrapping_add(2_i64));
            return Some(420);
        }
        420 => {
            l.v103 = (l.v140.wrapping_add(1_i64));
            let _ = (((l.v140.wrapping_add(1_i64)).wrapping_add(l.v101)), 16_i64);
            l.v104 = (l.v101.wrapping_add(2_i64));
            let _ = ((l.v140.wrapping_add(2_i64)), l.v104);
            return Some(if ((l.v102.wrapping_sub(l.v104)) <= 3_i64) { 421 } else { 422 });
        }
        421 => {
            let _ = sub_197dd0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v104 = (l.v140.wrapping_add(2_i64));
            l.v102 = (l.v140.wrapping_add(0_i64));
            l.v103 = (l.v140.wrapping_add(1_i64));
            return Some(422);
        }
        422 => {
            let _ = ((l.v104.wrapping_add(l.v103)), 1635017060_i64);
            l.v105 = (l.v104.wrapping_add(4_i64));
            let _ = ((l.v140.wrapping_add(2_i64)), l.v105);
            return Some(if ((l.v102.wrapping_sub(l.v105)) <= 3_i64) { 423 } else { 424 });
        }
        423 => {
            let _ = sub_197dd0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v103 = (l.v140.wrapping_add(1_i64));
            l.v105 = (l.v140.wrapping_add(2_i64));
            return Some(424);
        }
        424 => {
            l.nc = (({ let _d = ((48000.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v92 as i64).wrapping_div(_d) } }) as f64);
            let _ = ((l.v105.wrapping_add(l.v103)), l.v94);
            l.v106 = (l.v105.wrapping_add(4_i64));
            let _ = ((l.v140.wrapping_add(2_i64)), l.v106);
            return Some(if ((l.v86 as i64) <= (l.v144 as i64)) { 425 } else { 426 });
        }
        425 => {
            l.v113 = l.v142;
            let _ = qmemcpy(&[l.v142, l.v140, 24_i64]);
            let _ = ((l.v113.wrapping_add(3_i64)), (l.nc as i64));
            return Some(431);
        }
        426 => {
            l.v107 = (l.v140.wrapping_add(0_i64));
            l.v108 = 0_i64;
            l.v109 = l.v150;
            l.v110 = l.v143;
            return Some(427);
        }
        427 => {
            l.v111 = (fmaxf(&[((-1.0_f64).to_bits() as i64), (l.v110.wrapping_add(l.v108))]) as f32);
            return Some(if ((l.v107.wrapping_sub(l.v106)) <= 1_i64) { 428 } else { 429 });
        }
        428 => {
            l.v112 = l.v110;
            let _ = ((l.v144 as i64), (l.v111 as i64));
            let _ = sub_197dd0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v111 = ((l.v144 as i64) as f32);
            l.v110 = l.v112;
            l.v107 = (l.v140.wrapping_add(0_i64));
            l.v106 = (l.v140.wrapping_add(2_i64));
            return Some(429);
        }
        429 => {
            let _ = (((l.v140.wrapping_add(1_i64)).wrapping_add(l.v106)), fminf(&[((32767.0_f64).to_bits() as i64), fmaxf(&[((-32768.0_f64).to_bits() as i64), (fminf(&[((1.0_f64).to_bits() as i64), (l.v111 as i64)]).wrapping_mul(((32767.0_f64).to_bits() as i64)))])]));
            l.v106 = (l.v106 as i64).wrapping_add(2_i64);
            let _ = ((l.v140.wrapping_add(2_i64)), l.v106);
            l.v108 = (l.v108 as i64).wrapping_add(4_i64);
            return Some(if (l.v109 != l.v108) { 427 } else { 430 });
        }
        430 => {
            l.v114 = l.v142;
            let _ = qmemcpy(&[l.v142, l.v140, 24_i64]);
            let _ = ((l.v114.wrapping_add(3_i64)), (l.nc as i64));
            let _ = free(&[0_i64]);
            return Some(431);
        }
        431 => {
            return Some(432);
        }
        432 => {
            return Some(if ((l.v46 as i64) != 0_i64) { 433 } else { 438 });
        }
        433 => {
            l.v115 = (l.ptr.wrapping_add(8_i64));
            return Some(434);
        }
        434 => {
            return Some(if ((l.v115.wrapping_sub(1_i64)) != 0_i64) { 435 } else { 436 });
        }
        435 => {
            let _ = free(&[0_i64]);
            return Some(436);
        }
        436 => {
            l.v115 = (l.v115 as i64).wrapping_add(3_i64);
            l.v46 = (l.v46 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v46 as i64) != 0_i64) { 434 } else { 437 });
        }
        437 => {
            return Some(438);
        }
        438 => {
            l.v38 = l.v138;
            l.v42 = l.v145;
            return Some(if (l.dest != 0_i64) { 439 } else { 440 });
        }
        439 => {
            let _ = free(&[l.ptr]);
            l.v38 = l.v138;
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/12 | addr=0x9cb0b0 | source=crates/kr-audio/src/voice.rs:297 | blocks=440..444
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9cb0b0_part11(l: &mut Locals9CB0B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(441);
        }
        441 => {
            return Some(if (l.v42 != 0_i64) { 442 } else { 443 });
        }
        442 => {
            let _ = free(&[0_i64]);
            return Some(443);
        }
        443 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x9cb0b0 | size=5481B | source=crates/kr-audio/src/voice.rs:297
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_9cb0b0(mut a1: i64, mut a2: i64, mut a3: u64) {
    let mut l = Locals9CB0B0 {
        a1,
        a2,
        a3,
        dest: 0_i64,
        n: 0_u64,
        na: 0_u64,
        nb: 0_i64,
        nc: 0.0_f64,
        ptr: 0_i64,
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
        v11: 0_u64,
        v110: 0_i64,
        v111: 0.0_f32,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_u64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i32,
        v125: 0_u64,
        v126: 0_u64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i32,
        v131: 0.0_f64,
        v132: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v14: 0_u64,
        v140: 0_i64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_u64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_u64,
        v150: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_u64,
        v20: 0_i64,
        v21: 0_i8,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_u64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_u64,
        v35: 0_u64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: false,
        v45: 0_i64,
        v46: 0_u64,
        v47: 0_u64,
        v48: 0_u64,
        v49: 0_i64,
        v50: 0_u32,
        v51: 0_u64,
        v52: 0_u32,
        v53: 0_u32,
        v54: 0_u64,
        v55: 0_u64,
        v56: 0_u64,
        v57: 0_i64,
        v58: 0_u64,
        v59: 0_u64,
        v6: 0.0_f64,
        v60: 0_i64,
        v61: 0_u32,
        v62: 0_u64,
        v63: false,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_u64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_u64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_u64,
        v74: 0_u64,
        v75: 0_u64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_u64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_u64,
        v87: 0_i64,
        v88: 0_u32,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_u64,
        v92: 0_u64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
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
            0 => sub_9cb0b0_part0(&mut l, _pc),
            1 => sub_9cb0b0_part1(&mut l, _pc),
            2 => sub_9cb0b0_part2(&mut l, _pc),
            3 => sub_9cb0b0_part3(&mut l, _pc),
            4 => sub_9cb0b0_part4(&mut l, _pc),
            5 => sub_9cb0b0_part5(&mut l, _pc),
            6 => sub_9cb0b0_part6(&mut l, _pc),
            7 => sub_9cb0b0_part7(&mut l, _pc),
            8 => sub_9cb0b0_part8(&mut l, _pc),
            9 => sub_9cb0b0_part9(&mut l, _pc),
            10 => sub_9cb0b0_part10(&mut l, _pc),
            11 => sub_9cb0b0_part11(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
