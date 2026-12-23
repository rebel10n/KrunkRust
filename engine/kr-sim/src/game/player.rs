// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-sim/src/game/player.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0x10416b0 | size=1083B | source=crates/kr-sim/src/game/player.rs:968
// attributed_module=kr_sim::game::player | attr_crate=kr-sim | attr_source=crates/kr-sim/src/game/player.rs:968 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_10416b0(mut a1: i64, mut a2: i64, mut a3: i64) {
    let mut i: u64 = 0_u64;
    let mut ptr: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: f64 = 0.0_f64;
    let mut v18: u64 = 0_u64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: f64 = 0.0_f64;
    let mut v27: f64 = 0.0_f64;
    let mut v28: f64 = 0.0_f64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: u64 = 0_u64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1041af0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1abc10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v5 = (a1.wrapping_add(816_i64));
                v30 = 0_i64;
                v31 = 0_i64;
                _pc = if (v5 != 0_i64) { 1 } else { 5 };
            }
            1 => {
                v6 = (a1.wrapping_add(808_i64));
                v7 = ((8_i64.wrapping_mul(v5)) as u64);
                v8 = malloc(&[(8_i64.wrapping_mul(v5))]);
                _pc = if (v8 == 0_i64) { 2 } else { 4 };
            }
            2 => {
                _pc = 15;
            }
            3 => {
                _pc = 4;
            }
            4 => {
                v31 = v8;
                let _ = memcpy(&[v8, v6, (8_i64.wrapping_mul(v5))]);
                _pc = 5;
            }
            5 => {
                v32 = (a1.wrapping_add(768_i64));
                _pc = if (v32 != 0_i64) { 6 } else { 10 };
            }
            6 => {
                v9 = (a1.wrapping_add(760_i64));
                v7 = ((8_i64.wrapping_mul(v32)) as u64);
                v10 = malloc(&[(8_i64.wrapping_mul(v32))]);
                _pc = if (v10 == 0_i64) { 7 } else { 9 };
            }
            7 => {
                _pc = 15;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                v30 = v10;
                let _ = memcpy(&[v10, v9, (v7 as i64)]);
                _pc = 10;
            }
            10 => {
                v35 = v5;
                v11 = (a1.wrapping_add(792_i64));
                v34 = v11;
                _pc = if (v11 == 0_i64) { 11 } else { 13 };
            }
            11 => {
                ptr = 0_i64;
                _pc = 18;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                v12 = (a1.wrapping_add(784_i64));
                v7 = ((8_i64.wrapping_mul(v11)) as u64);
                v13 = malloc(&[(8_i64.wrapping_mul(v11))]);
                _pc = if (v13 == 0_i64) { 14 } else { 17 };
            }
            14 => {
                _pc = 15;
            }
            15 => {
                v26 = (sub_16c973(&[8_i64, (v7 as i64)]) as f64);
                let _ = sub_1041af0(&[(v26 as i64)]);
                return;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                ptr = v13;
                let _ = memcpy(&[v13, v12, (v7 as i64)]);
                _pc = 18;
            }
            18 => {
                let _ = ((a1.wrapping_add(816_i64)), 0_i64);
                let _ = ((a1.wrapping_add(768_i64)), 0_i64);
                let _ = ((a1.wrapping_add(792_i64)), 0_i64);
                let _ = ((a1.wrapping_add(3960_i64)), 0_i64);
                v14 = (a1.wrapping_add(696_i64));
                _pc = if (v14 != 0_i64) { 19 } else { 53 };
            }
            19 => {
                i = (0_i64 as u64);
                _pc = 20;
            }
            20 => {
                _pc = if ((i as i64) != v14) { 21 } else { 52 };
            }
            21 => {
                v18 = ((a1.wrapping_add(696_i64)) as u64);
                _pc = if ((i as i64) >= (v18 as i64)) { 23 } else { 24 };
            }
            22 => {
                i = (i as i64).wrapping_add(1_i64) as u64;
                _pc = 20;
            }
            23 => {
                let _ = sub_172658(&[(i as i64), (v18 as i64), 0_i64]);
                _pc = 24;
            }
            24 => {
                v19 = ((a1.wrapping_add(688_i64)).wrapping_add((8_i64.wrapping_mul((i as i64)))));
                _pc = if (v19 < 0_i64) { 25 } else { 26 };
            }
            25 => {
                v20 = (a1.wrapping_add(800_i64));
                v21 = (a1.wrapping_add(816_i64));
                _pc = 43;
            }
            26 => {
                v20 = (a1.wrapping_add(800_i64));
                v21 = (a1.wrapping_add(816_i64));
                _pc = if (v19 < (a2.wrapping_add(32_i64))) { 27 } else { 42 };
            }
            27 => {
                v22 = ((a2.wrapping_add(24_i64)).wrapping_add((2696_i64.wrapping_mul(v19))));
                _pc = if (v21 == v20) { 28 } else { 29 };
            }
            28 => {
                let _ = sub_1abc10(&[(a1.wrapping_add(800_i64))]);
                _pc = 29;
            }
            29 => {
                let _ = (((a1.wrapping_add(808_i64)).wrapping_add((8_i64.wrapping_mul(v21)))), 0_i64);
                let _ = ((a1.wrapping_add(816_i64)), (v21.wrapping_add(1_i64)));
                v17 = (0_i64 as f64);
                _pc = if ((v22.wrapping_add(160_i64)) == 1_i64) { 30 } else { 33 };
            }
            30 => {
                v23 = (v22.wrapping_add(168_i64));
                _pc = if (((a3.wrapping_add(464_i64)) & 1_i64) != 0_i64) { 31 } else { 32 };
            }
            31 => {
                v23 = (a3.wrapping_add(472_i64));
                _pc = 32;
            }
            32 => {
                v17 = (v23 as f64);
                _pc = 33;
            }
            33 => {
                v24 = (a1.wrapping_add(768_i64));
                _pc = if (v24 == (a1.wrapping_add(752_i64))) { 34 } else { 35 };
            }
            34 => {
                v28 = ((v17 as i64) as f64);
                let _ = sub_1abc10(&[(a1.wrapping_add(752_i64))]);
                v17 = ((v28 as i64) as f64);
                _pc = 35;
            }
            35 => {
                let _ = (((a1.wrapping_add(760_i64)).wrapping_add((8_i64.wrapping_mul(v24)))), (v17 as i64));
                let _ = ((a1.wrapping_add(768_i64)), (v24.wrapping_add(1_i64)));
                _pc = if ((v22.wrapping_add(720_i64)) == 1_i64) { 36 } else { 37 };
            }
            36 => {
                v17 = (((v17 as i64).wrapping_mul((v22.wrapping_add(728_i64)))) as f64);
                _pc = 37;
            }
            37 => {
                v16 = (a1.wrapping_add(792_i64));
                _pc = if (v16 != (a1.wrapping_add(776_i64))) { 38 } else { 40 };
            }
            38 => {
                _pc = 51;
            }
            39 => {
                _pc = 40;
            }
            40 => {
                _pc = 49;
            }
            41 => {
                _pc = 42;
            }
            42 => {
                _pc = 43;
            }
            43 => {
                _pc = if (v21 == v20) { 44 } else { 45 };
            }
            44 => {
                let _ = sub_1abc10(&[(a1.wrapping_add(800_i64))]);
                _pc = 45;
            }
            45 => {
                let _ = (((a1.wrapping_add(808_i64)).wrapping_add((8_i64.wrapping_mul(v21)))), 0_i64);
                let _ = ((a1.wrapping_add(816_i64)), (v21.wrapping_add(1_i64)));
                v25 = (a1.wrapping_add(768_i64));
                _pc = if (v25 == (a1.wrapping_add(752_i64))) { 46 } else { 47 };
            }
            46 => {
                let _ = sub_1abc10(&[(a1.wrapping_add(752_i64))]);
                _pc = 47;
            }
            47 => {
                let _ = (((a1.wrapping_add(760_i64)).wrapping_add((8_i64.wrapping_mul(v25)))), 9221120237041090560_i64);
                let _ = ((a1.wrapping_add(768_i64)), (v25.wrapping_add(1_i64)));
                v16 = (a1.wrapping_add(792_i64));
                v17 = (0_i64 as f64);
                _pc = if (v16 == (a1.wrapping_add(776_i64))) { 48 } else { 50 };
            }
            48 => {
                _pc = 49;
            }
            49 => {
                v27 = ((v17 as i64) as f64);
                let _ = sub_1abc10(&[(a1.wrapping_add(776_i64))]);
                v17 = ((v27 as i64) as f64);
                _pc = 50;
            }
            50 => {
                _pc = 51;
            }
            51 => {
                let _ = (((a1.wrapping_add(784_i64)).wrapping_add((8_i64.wrapping_mul(v16)))), (v17 as i64));
                let _ = ((a1.wrapping_add(792_i64)), (v16.wrapping_add(1_i64)));
                _pc = 20;
            }
            52 => {
                _pc = 53;
            }
            53 => {
                _pc = if (v34 != 0_i64) { 54 } else { 55 };
            }
            54 => {
                let _ = free(&[ptr]);
                _pc = 55;
            }
            55 => {
                _pc = if (v32 != 0_i64) { 56 } else { 57 };
            }
            56 => {
                let _ = free(&[v30]);
                _pc = 57;
            }
            57 => {
                _pc = if (v35 != 0_i64) { 58 } else { 59 };
            }
            58 => {
                let _ = free(&[v31]);
                _pc = 59;
            }
            59 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// split-locals | addr=0x1036050 | source=crates/kr-sim/src/game/player.rs:1021 | blocks=93 | chunks=3
#[allow(dead_code)]
struct Locals1036050 {
    a1: i64,
    a10: u64,
    a11: u8,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: u64,
    a7: i64,
    a8: u64,
    a9: i64,
    v11: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: u64,
    v17: i64,
    v18: u64,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i32,
    v23: u64,
    v24: u64,
    v25: i64,
    v26: u64,
    v27: f64,
    v28: i64,
    v29: i64,
    v30: u64,
    v31: i64,
    v32: f64,
    v33: i64,
    v34: i64,
    v35: f64,
    v36: i64,
    v37: f64,
    v38: i64,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: u64,
    v44: i64,
    v45: i64,
    v46: u64,
    v47: i64,
    v48: i64,
    v49: f64,
    v51: i64,
    v53: f64,
    v54: f64,
    v55: f64,
}

// split-helper 1/3 | addr=0x1036050 | source=crates/kr-sim/src/game/player.rs:1021 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1036050_part0(l: &mut Locals1036050, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1abc10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b749a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v11 = l.a2;
            let _ = ((l.a1.wrapping_add(720_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(3944_i64)), l.a4);
            let _ = ((l.a1.wrapping_add(816_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(768_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(792_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(696_i64)), 0_i64);
            l.v13 = -1_i64;
            return Some(if (((l.a6 as i64) != 0_i64) && (l.a5 == 1_i64)) { 1 } else { 2 });
        }
        1 => {
            l.v13 = (l.a5.wrapping_add(8_i64));
            return Some(2);
        }
        2 => {
            return Some(if ((l.a1.wrapping_add(680_i64)) == 0_i64) { 3 } else { 4 });
        }
        3 => {
            l.v42 = l.a5;
            l.v43 = ((l.a6 as i64) as u64);
            let _ = sub_1abc10(&[(0_i64.wrapping_add(680_i64))]);
            l.v11 = l.a2;
            l.a6 = ((l.v43 as i64) as u64);
            l.a5 = l.v42;
            return Some(4);
        }
        4 => {
            l.v14 = (l.a1.wrapping_add(688_i64));
            let _ = (l.v14, l.v13);
            let _ = ((l.a1.wrapping_add(696_i64)), 1_i64);
            let _ = ((l.a1.wrapping_add(4592_i64)), 1_i64);
            l.v15 = 1_i64;
            return Some(if ((l.a6 as i64) >= 2_i64) { 5 } else { 20 });
        }
        5 => {
            return Some(if ((l.a5.wrapping_add(16_i64)) != 0_i64) { 6 } else { 9 });
        }
        6 => {
            l.v16 = ((l.a6 as i64) as u64);
            l.v17 = l.a5;
            l.v18 = ((l.a5.wrapping_add(24_i64)) as u64);
            return Some(if ((l.a1.wrapping_add(680_i64)) == 1_i64) { 7 } else { 8 });
        }
        7 => {
            let _ = sub_1abc10(&[(0_i64.wrapping_add(680_i64))]);
            l.v14 = (l.a1.wrapping_add(688_i64));
            return Some(8);
        }
        8 => {
            let _ = ((l.v14.wrapping_add(1_i64)), (l.v18 as i64));
            let _ = ((l.a1.wrapping_add(696_i64)), 2_i64);
            let _ = sub_b749a0(&[(0_i64.wrapping_add(1528_i64))]);
            let _ = ((l.a1.wrapping_add(1528_i64)), -9223372036854775806_i64);
            let _ = ((l.a1.wrapping_add(1536_i64)), ((l.v18 as i64).wrapping_shr((63_i64 as u32))));
            let _ = ((l.a1.wrapping_add(1544_i64)), (l.v18 as i64));
            l.v15 = 2_i64;
            l.a5 = l.v17;
            l.a6 = ((l.v16 as i64) as u64);
            l.v11 = l.a2;
            return Some(9);
        }
        9 => {
            return Some(if ((l.a6 as i64) != 2_i64) { 10 } else { 19 });
        }
        10 => {
            return Some(if ((l.a5.wrapping_add(32_i64)) != 0_i64) { 11 } else { 14 });
        }
        11 => {
            l.v19 = (l.a5.wrapping_add(40_i64));
            return Some(if (l.v15 == (l.a1.wrapping_add(680_i64))) { 12 } else { 13 });
        }
        12 => {
            l.v44 = l.v15;
            l.v45 = l.a5;
            l.v46 = ((l.a6 as i64) as u64);
            let _ = sub_1abc10(&[(0_i64.wrapping_add(680_i64))]);
            l.v15 = l.v44;
            l.v11 = l.a2;
            l.a6 = ((l.v46 as i64) as u64);
            l.a5 = l.v45;
            l.v14 = (l.a1.wrapping_add(688_i64));
            return Some(13);
        }
        13 => {
            let _ = ((l.v14.wrapping_add(0_i64)), l.v19);
            let _ = ((l.a1.wrapping_add(696_i64)), l.v15);
            return Some(14);
        }
        14 => {
            return Some(if (((l.a6 as i64) > 3_i64) && ((l.a5.wrapping_add(48_i64)) != 0_i64)) { 15 } else { 18 });
        }
        15 => {
            l.v20 = (l.a5.wrapping_add(56_i64));
            return Some(if (l.v15 == (l.a1.wrapping_add(680_i64))) { 16 } else { 17 });
        }
        16 => {
            l.v48 = l.v15;
            let _ = sub_1abc10(&[(0_i64.wrapping_add(680_i64))]);
            l.v15 = l.v48;
            l.v11 = l.a2;
            return Some(17);
        }
        17 => {
            let _ = (((l.a1.wrapping_add(688_i64)).wrapping_add((8_i64.wrapping_mul(0_i64)))), l.v20);
            let _ = ((l.a1.wrapping_add(696_i64)), l.v15);
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v21 = (l.a1.wrapping_add(688_i64));
            return Some(if (l.v21 != 12_i64) { 21 } else { 48 });
        }
        21 => {
            l.v22 = (((8_i64.wrapping_mul(l.v15)) & 56_i64) as i32);
            return Some(if ((l.v22 as i64) == 8_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(35);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(if ((l.v21.wrapping_add(1_i64)) == 12_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(49);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(if ((l.v22 as i64) == 16_i64) { 28 } else { 30 });
        }
        28 => {
            return Some(35);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(if ((l.v21.wrapping_add(2_i64)) == 12_i64) { 31 } else { 33 });
        }
        31 => {
            return Some(49);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(if ((l.v22 as i64) == 24_i64) { 34 } else { 39 });
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(if ((l.a11 as i64) != 0_i64) { 36 } else { 38 });
        }
        36 => {
            return Some(49);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(43);
        }
        39 => {
            return Some(if (((l.v21.wrapping_add(3_i64)) == 12_i64) || (((l.a11 as i64) | (if ((l.v22 as i64) != 32_i64) { 1_i64 } else { 0_i64 })) != 0_i64)) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x1036050 | source=crates/kr-sim/src/game/player.rs:1021 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1036050_part1(l: &mut Locals1036050, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1abc10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(49);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(if ((l.a3.wrapping_add(1844_i64)) != 1_i64) { 44 } else { 47 });
        }
        44 => {
            return Some(if (l.v15 == (l.a1.wrapping_add(680_i64))) { 45 } else { 46 });
        }
        45 => {
            l.v47 = l.v15;
            let _ = sub_1abc10(&[(0_i64.wrapping_add(680_i64))]);
            l.v15 = l.v47;
            l.v11 = l.a2;
            l.v21 = (l.a1.wrapping_add(688_i64));
            return Some(46);
        }
        46 => {
            let _ = ((l.v21.wrapping_add(0_i64)), 12_i64);
            let _ = ((l.a1.wrapping_add(696_i64)), l.v15);
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v23 = ((l.a10 as i64) as u64);
            l.v24 = ((l.a8 as i64) as u64);
            l.v25 = 1_i64;
            l.v26 = (0_i64 as u64);
            l.v51 = l.v15;
            return Some(50);
        }
        50 => {
            l.v29 = (l.a1.wrapping_add(816_i64));
            return Some(if (l.v29 == (l.a1.wrapping_add(800_i64))) { 51 } else { 52 });
        }
        51 => {
            let _ = sub_1abc10(&[(0_i64.wrapping_add(800_i64))]);
            l.v24 = ((l.a8 as i64) as u64);
            l.v23 = ((l.a10 as i64) as u64);
            l.v15 = l.v51;
            l.v11 = l.a2;
            return Some(52);
        }
        52 => {
            let _ = (((l.a1.wrapping_add(808_i64)).wrapping_add((8_i64.wrapping_mul(l.v29)))), 0_i64);
            let _ = ((l.a1.wrapping_add(816_i64)), (l.v29.wrapping_add(1_i64)));
            l.v30 = ((l.a1.wrapping_add(696_i64)) as u64);
            return Some(if ((l.v26 as i64) >= (l.v30 as i64)) { 53 } else { 54 });
        }
        53 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(54);
        }
        54 => {
            l.v31 = ((l.a1.wrapping_add(688_i64)).wrapping_add((8_i64.wrapping_mul((l.v26 as i64)))));
            l.v32 = (0_i64 as f64);
            l.v27 = (0_i64 as f64);
            return Some(if (l.v31 >= 0_i64) { 55 } else { 65 });
        }
        55 => {
            l.v32 = (0_i64 as f64);
            l.v27 = (0_i64 as f64);
            return Some(if (l.v31 < (l.v11.wrapping_add(32_i64))) { 56 } else { 64 });
        }
        56 => {
            l.v33 = ((l.v11.wrapping_add(24_i64)).wrapping_add((2696_i64.wrapping_mul(l.v31))));
            l.v32 = (0_i64 as f64);
            return Some(if ((l.v33.wrapping_add(160_i64)) == 1_i64) { 57 } else { 60 });
        }
        57 => {
            l.v34 = (l.v33.wrapping_add(168_i64));
            return Some(if (((l.a3.wrapping_add(464_i64)) & 1_i64) != 0_i64) { 58 } else { 59 });
        }
        58 => {
            l.v34 = (l.a3.wrapping_add(472_i64));
            return Some(59);
        }
        59 => {
            l.v32 = (l.v34 as f64);
            return Some(60);
        }
        60 => {
            return Some(if ((l.v33.wrapping_add(720_i64)) == 1_i64) { 61 } else { 62 });
        }
        61 => {
            l.v27 = (((l.v33.wrapping_add(728_i64)).wrapping_mul((l.v32 as i64))) as f64);
            return Some(63);
        }
        62 => {
            l.v27 = ((l.v32 as i64) as f64);
            return Some(63);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(if ((l.a7 != 0_i64) && (((l.v26 as i64) < (l.v24 as i64)) && ((l.a7.wrapping_add(((8_i64.wrapping_mul(l.v25)).wrapping_sub(8_i64)))) == 1_i64))) { 66 } else { 69 });
        }
        66 => {
            l.v35 = ((l.a7.wrapping_add((8_i64.wrapping_mul(l.v25)))) as f64);
            return Some(if ((((l.v35 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 67 } else { 68 });
        }
        67 => {
            l.v35 = ((l.v32 as i64) as f64);
            return Some(68);
        }
        68 => {
            l.v32 = ((l.v35 as i64) as f64);
            return Some(69);
        }
        69 => {
            l.v36 = (l.a1.wrapping_add(768_i64));
            return Some(if (l.v36 == (l.a1.wrapping_add(752_i64))) { 70 } else { 71 });
        }
        70 => {
            l.v54 = ((l.v27 as i64) as f64);
            l.v55 = ((l.v32 as i64) as f64);
            let _ = sub_1abc10(&[(0_i64.wrapping_add(752_i64))]);
            l.v32 = ((l.v55 as i64) as f64);
            l.v27 = ((l.v54 as i64) as f64);
            l.v24 = ((l.a8 as i64) as u64);
            l.v23 = ((l.a10 as i64) as u64);
            l.v15 = l.v51;
            l.v11 = l.a2;
            return Some(71);
        }
        71 => {
            let _ = (((l.a1.wrapping_add(760_i64)).wrapping_add((8_i64.wrapping_mul(l.v36)))), (l.v32 as i64));
            let _ = ((l.a1.wrapping_add(768_i64)), (l.v36.wrapping_add(1_i64)));
            return Some(if ((l.a9 != 0_i64) && (((l.v26 as i64) < (l.v23 as i64)) && ((l.a9.wrapping_add(((8_i64.wrapping_mul(l.v25)).wrapping_sub(8_i64)))) == 1_i64))) { 72 } else { 75 });
        }
        72 => {
            l.v37 = ((l.a9.wrapping_add((8_i64.wrapping_mul(l.v25)))) as f64);
            return Some(if ((((l.v37 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 73 } else { 74 });
        }
        73 => {
            l.v37 = ((l.v27 as i64) as f64);
            return Some(74);
        }
        74 => {
            l.v27 = ((l.v37 as i64) as f64);
            return Some(75);
        }
        75 => {
            l.v28 = (l.a1.wrapping_add(792_i64));
            return Some(if (l.v28 == (l.a1.wrapping_add(776_i64))) { 76 } else { 77 });
        }
        76 => {
            l.v53 = ((l.v27 as i64) as f64);
            let _ = sub_1abc10(&[(0_i64.wrapping_add(776_i64))]);
            l.v27 = ((l.v53 as i64) as f64);
            l.v24 = ((l.a8 as i64) as u64);
            l.v23 = ((l.a10 as i64) as u64);
            l.v15 = l.v51;
            l.v11 = l.a2;
            return Some(77);
        }
        77 => {
            l.v26 = (l.v26 as i64).wrapping_add(1_i64) as u64;
            let _ = (((l.a1.wrapping_add(784_i64)).wrapping_add((8_i64.wrapping_mul(l.v28)))), (l.v27 as i64));
            let _ = ((l.a1.wrapping_add(792_i64)), (l.v28.wrapping_add(1_i64)));
            l.v25 = (l.v25 as i64).wrapping_add(2_i64);
            return Some(if (l.v15 != (l.v26 as i64)) { 50 } else { 78 });
        }
        78 => {
            l.v38 = (l.a1.wrapping_add(696_i64));
            return Some(if (l.v38 == 0_i64) { 79 } else { 84 });
        }
        79 => {
            l.v41 = 8_i64;
            l.v38 = 0_i64;
            return Some(if ((l.a1.wrapping_add(992_i64)) <= 0_i64) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x1036050 | source=crates/kr-sim/src/game/player.rs:1021 | blocks=80..93
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_1036050_part2(l: &mut Locals1036050, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1036670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    match pc {
        80 => {
            return Some(87);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(90);
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v39 = (l.a1.wrapping_add(688_i64));
            l.v40 = malloc(&[(0_i64.wrapping_mul(l.v38))]);
            return Some(if (l.v40 != 0_i64) { 85 } else { 92 });
        }
        85 => {
            l.v41 = l.v40;
            let _ = memcpy(&[0_i64, 0_i64, (0_i64.wrapping_mul(l.v38))]);
            return Some(if ((l.a1.wrapping_add(992_i64)) <= 0_i64) { 86 } else { 89 });
        }
        86 => {
            return Some(87);
        }
        87 => {
            let _ = ((l.a1.wrapping_add(992_i64)), l.v38);
            let _ = ((l.a1.wrapping_add(1000_i64)), l.v41);
            let _ = ((l.a1.wrapping_add(1008_i64)), l.v38);
            return None;
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(90);
        }
        90 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(1000_i64))]); 0_i64 })]);
            return Some(87);
        }
        91 => {
            return Some(92);
        }
        92 => {
            l.v49 = (sub_16c973(&[0_i64, (0_i64.wrapping_mul(l.v38))]) as f64);
            let _ = sub_1036670(&[0_i64]);
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x1036050 | size=1558B | source=crates/kr-sim/src/game/player.rs:1021
// attributed_module=kr_sim::game::player | attr_crate=kr-sim | attr_source=crates/kr-sim/src/game/player.rs:1021 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_1036050(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: u64, mut a7: i64, mut a8: u64, mut a9: i64, mut a10: u64, mut a11: u8) {
    let mut l = Locals1036050 {
        a1,
        a10,
        a11,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        a9,
        v11: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_u64,
        v17: 0_i64,
        v18: 0_u64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i32,
        v23: 0_u64,
        v24: 0_u64,
        v25: 0_i64,
        v26: 0_u64,
        v27: 0.0_f64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_u64,
        v31: 0_i64,
        v32: 0.0_f64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0.0_f64,
        v36: 0_i64,
        v37: 0.0_f64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_u64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_u64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0.0_f64,
        v51: 0_i64,
        v53: 0.0_f64,
        v54: 0.0_f64,
        v55: 0.0_f64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_1036050_part0(&mut l, _pc),
            1 => sub_1036050_part1(&mut l, _pc),
            2 => sub_1036050_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
