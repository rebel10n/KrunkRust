// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-ui/src/viewstack.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x1303ef0 | source=crates/kr-ui/src/viewstack.rs:272 | blocks=89 | chunks=3
#[allow(dead_code)]
struct Locals1303EF0 {
    a1: i64,
    a2: u64,
    a3: i64,
    result: i64,
    v1: i64,
    v10: i64,
    v11: u64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v2: u64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: i64,
    v30: i64,
    v31: u64,
    v32: u64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: i64,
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
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v6: i64,
    v7: i64,
    v8: i64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/3 | addr=0x1303ef0 | source=crates/kr-ui/src/viewstack.rs:272 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1303ef0_part0(l: &mut Locals1303EF0, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v1 = (l.a1.wrapping_add(16_i64));
            l.v2 = (0_i64 as u64);
            l.v3 = (l.v2 as i64);
            return Some(if ((l.v2 as i64) <= (l.a2 as i64)) { 1 } else { 3 });
        }
        1 => {
            return Some(42);
        }
        2 => {
            return Some(41);
        }
        3 => {
            l.v18 = 0_i64;
            l.v19 = l.v18;
            l.v20 = 0_i64;
            // memcpy: memcpy(&v21, (int64_t *)(v18 + 8), 168);
            l.v9 = (-1_i64.wrapping_sub((l.a2 as i64)));
            // memmove(v19, (int64_t *)(v18 + 176), 176 * (int32_t)(v2 + v9));
            l.v22 = ((l.v2 as i64).wrapping_sub(1_i64));
            // *v1 = v22;
            l.v5 = -1_i64;
            l.v3 = l.v22;
            return Some(if (l.v20 == -1_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(42);
        }
        5 => {
            return Some(40);
        }
        6 => {
            l.v8 = l.v20;
            // memcpy: memcpy(&v23, &v21, 168);
            l.v10 = (l.a1.wrapping_add(40_i64));
            l.v11 = (0_i64 as u64);
            l.v6 = 168_i64;
            l.v7 = 0_i64;
            return Some(if ((l.v11 as i64) <= (l.a2 as i64)) { 7 } else { 9 });
        }
        7 => {
            return Some(45);
        }
        8 => {
            return Some(39);
        }
        9 => {
            l.v12 = (l.a1.wrapping_add(32_i64));
            l.v13 = 0_i64;
            l.v14 = 0_i64;
            l.v15 = l.v14;
            return Some(if (0_i64 != 1_i64) { 10 } else { 12 });
        }
        10 => {
            l.v24 = (l.v14.wrapping_add(24_i64));
            l.v25 = 0_i64;
            // memmove((int64_t *)v14, (int64_t *)v24, (int32_t)v25);
            // *v10 = v11 - 1;
            l.v6 = l.v25;
            l.v7 = l.v24;
            return Some(45);
        }
        11 => {
            return Some(38);
        }
        12 => {
            l.v26 = (l.v14.wrapping_add(8_i64));
            l.v27 = 0_i64;
            l.v28 = 0_i64;
            // *v27 = v28;
            l.v5 = (l.v11 as i64);
            l.v3 = 0_i64;
            return Some(if (l.v28 == 0_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(42);
        }
        14 => {
            return Some(37);
        }
        15 => {
            l.v16 = 0_i64;
            l.v17 = 0_i64;
            return Some(if ((l.v11 as i64) < 2_i64) { 16 } else { 18 });
        }
        16 => {
            return Some(57);
        }
        17 => {
            return Some(36);
        }
        18 => {
            return Some(if (0_i64 == 0_i64) { 19 } else { 21 });
        }
        19 => {
            return Some(57);
        }
        20 => {
            return Some(35);
        }
        21 => {
            l.v29 = l.v16;
            l.v30 = 0_i64;
            // *v29 = v30;
            return Some(if (l.v30 == 0_i64) { 22 } else { 28 });
        }
        22 => {
            // function_1303bb0(v16, v17, a3, (int64_t)&g93, v17);
            l.v31 = (0_i64 as u64);
            l.v4 = (l.v31 as i64);
            l.v6 = l.a3;
            l.v7 = l.v17;
            return Some(if ((l.v31 as i64) <= (l.a2 as i64)) { 23 } else { 25 });
        }
        23 => {
            return Some(45);
        }
        24 => {
            return Some(27);
        }
        25 => {
            return Some(76);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(34);
        }
        28 => {
            l.v32 = (0_i64 as u64);
            l.v4 = (l.v32 as i64);
            l.v6 = l.a3;
            l.v7 = l.a1;
            return Some(if ((l.v32 as i64) > (l.a2 as i64)) { 29 } else { 31 });
        }
        29 => {
            return Some(76);
        }
        30 => {
            return Some(33);
        }
        31 => {
            return Some(45);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(34);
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
            return Some(38);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x1303ef0 | source=crates/kr-ui/src/viewstack.rs:272 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1303ef0_part1(l: &mut Locals1303EF0, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(42);
        }
        42 => {
            panic!("slice index out of bounds");
            l.v33 = l.v5;
            return Some(43);
        }
        43 => {
            panic!("slice index out of bounds");
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(if (l.v35 == 0_i64) { 46 } else { 47 });
        }
        46 => {
            l.v34 = 0_i64;
            return Some(50);
        }
        47 => {
            l.v36 = 0_i64;
            l.v37 = l.v35;
            l.v38 = 0_i64;
            // *v37 = v38;
            l.v34 = l.v36;
            return Some(if (l.v38 == 0_i64) { 48 } else { 49 });
        }
        48 => {
            l.v34 = 0_i64;
            return Some(49);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.result = l.v34;
            return Some(if (l.v35 >= 1_i64) { 51 } else { 52 });
        }
        51 => {
            // free((int64_t *)v35);
            l.result = 0_i64;
            return Some(52);
        }
        52 => {
            return Some(if (l.v35 < 1_i64) { 53 } else { 55 });
        }
        53 => {
            l._ret = l.result;
            return None;
        }
        54 => {
            return Some(55);
        }
        55 => {
            // free((int64_t *)v35);
            l._ret = 0_i64;
            return None;
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v39 = 0_i64;
            // memmove((int64_t *)v14, (int64_t *)(v14 + 24), (int32_t)v39);
            l.v40 = ((l.v11 as i64).wrapping_sub(1_i64));
            // *v10 = v40;
            l.v33 = l.v40;
            return Some(match 0_i64 {
                _ => 67, /* unrecovered default arm at 0x1303ef0 */
            });
        }
        58 => {
            l.v41 = l.v16;
            return Some(68);
        }
        59 => {
            return Some(60);
        }
        60 => {
            panic!("slice index out of bounds");
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v42 = l.v16;
            l.v43 = 0_i64;
            // *v42 = v43;
            l.v41 = l.v42;
            return Some(if (l.v43 == 0_i64) { 63 } else { 64 });
        }
        63 => {
            // function_1303bb0(v16, v17, v39, v35, v17);
            l.v41 = l.v42;
            return Some(64);
        }
        64 => {
            return Some(68);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(68);
        }
        68 => {
            l.v44 = 0_i64;
            // *v41 = v44;
            l.v45 = l.v39;
            l.v46 = l.v17;
            l.v47 = l.v16;
            l.v6 = l.v39;
            l.v7 = l.v17;
            return Some(if (l.v44 != 0_i64) { 69 } else { 71 });
        }
        69 => {
            return Some(45);
        }
        70 => {
            return Some(73);
        }
        71 => {
            return Some(74);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(74);
        }
        74 => {
            // function_1303bb0(v47, v46, v45, v48, v17);
            l.v6 = l.v45;
            l.v7 = l.v46;
            return Some(45);
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v49 = 0_i64;
            l.v50 = 0_i64;
            l.v51 = 0_i64;
            l.v52 = (l.v49.wrapping_add(24_i64));
            l.v53 = 0_i64;
            // memmove((int64_t *)v49, (int64_t *)v52, (int32_t)v53);
            l.v54 = (l.v4.wrapping_sub(1_i64));
            // *v10 = v54;
            l.v6 = l.v53;
            l.v7 = l.v52;
            l.v33 = l.v54;
            return Some(match 0_i64 {
                _ => 88, /* unrecovered default arm at 0x1303ef0 */
            });
        }
        77 => {
            return Some(45);
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(43);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x1303ef0 | source=crates/kr-ui/src/viewstack.rs:272 | blocks=80..89
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1303ef0_part2(l: &mut Locals1303EF0, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            l.v55 = l.v50;
            l.v56 = 0_i64;
            // *v55 = v56;
            l.v48 = l.v51;
            l.v45 = l.v53;
            l.v46 = l.v51;
            l.v47 = l.v50;
            l.v6 = l.v53;
            l.v7 = l.v52;
            return Some(if (l.v56 == 0_i64) { 82 } else { 84 });
        }
        82 => {
            return Some(74);
        }
        83 => {
            return Some(86);
        }
        84 => {
            return Some(45);
        }
        85 => {
            return Some(86);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(88);
        }
        88 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x1303ef0 | size=784B | source=crates/kr-ui/src/viewstack.rs:272
// attributed_module=kr_ui::viewstack | attr_crate=kr-ui | attr_source=crates/kr-ui/src/viewstack.rs:272 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_1303ef0(a1: i64, a2: u64, a3: i64) -> i64 {
    let mut l = Locals1303EF0 {
        a1,
        a2,
        a3,
        result: 0_i64,
        v1: 0_i64,
        v10: 0_i64,
        v11: 0_u64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v2: 0_u64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_u64,
        v32: 0_u64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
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
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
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
            0 => sub_1303ef0_part0(&mut l, _pc),
            1 => sub_1303ef0_part1(&mut l, _pc),
            2 => sub_1303ef0_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
