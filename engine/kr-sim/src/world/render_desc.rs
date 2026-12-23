// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-sim/src/world/render_desc.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0xf63700 | source=crates/kr-sim/src/world/render_desc.rs:393 | blocks=124 | chunks=4
#[allow(dead_code)]
struct LocalsF63700 {
    a1: i64,
    a2: u64,
    i: i64,
    result: i8,
    v10: i64,
    v11: i64,
    v12: u64,
    v13: u64,
    v14: u8,
    v15: i64,
    v16: i32,
    v17: i32,
    v18: i32,
    v19: i32,
    v2: i64,
    v20: u8,
    v21: i64,
    v23: i32,
    v24: i32,
    v25: i32,
    v26: i32,
    v27: u8,
    v28: u64,
    v29: i64,
    v3: i64,
    v30: i64,
    v31: i32,
    v32: i32,
    v33: i32,
    v34: i32,
    v35: u8,
    v36: i64,
    v4: i64,
    v5: i64,
    v6: i64,
    v8: u64,
    v9: u64,
    _ret: i8,
}

// split-helper 1/4 | addr=0xf63700 | source=crates/kr-sim/src/world/render_desc.rs:393 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f63700_part0(l: &mut LocalsF63700, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v36 = l.v2;
            l.v3 = 0_i64;
            l.v4 = 72340172838076672_i64;
            return Some(1);
        }
        1 => {
            return Some(2);
        }
        2 => {
            return Some(if true { 3 } else { 55 });
        }
        3 => {
            l.v5 = ((l.a2 as i64).wrapping_sub(l.v3));
            l.v6 = (l.a1.wrapping_add(l.v3));
            return Some(if (((l.a2 as i64).wrapping_sub(l.v3)) <= 15_i64) { 4 } else { 15 });
        }
        4 => {
            return Some(if ((l.a2 as i64) == l.v3) { 5 } else { 7 });
        }
        5 => {
            return Some(49);
        }
        6 => {
            return Some(7);
        }
        7 => {
            l.i = 0_i64;
            return Some(8);
        }
        8 => {
            return Some(if ((l.v6.wrapping_add(l.i)) != 46_i64) { 9 } else { 13 });
        }
        9 => {
            return Some(if (l.v5 == 0_i64) { 10 } else { 12 });
        }
        10 => {
            return Some(49);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(8);
        }
        13 => {
            return Some(44);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v8 = ((((l.v6.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v6)) as u64);
            return Some(if ((l.v8 as i64) != 0_i64) { 16 } else { 27 });
        }
        16 => {
            l.i = 0_i64;
            return Some(17);
        }
        17 => {
            return Some(if (l.i != (l.v8 as i64)) { 18 } else { 23 });
        }
        18 => {
            return Some(if ((l.v6.wrapping_add(l.i)) == 46_i64) { 20 } else { 22 });
        }
        19 => {
            l.i = (l.i as i64).wrapping_add(1_i64) as i64;
            return Some(17);
        }
        20 => {
            return Some(44);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(17);
        }
        23 => {
            l.v9 = ((l.v5.wrapping_sub(16_i64)) as u64);
            return Some(if ((l.v8 as i64) > (l.v5.wrapping_sub(16_i64))) { 24 } else { 26 });
        }
        24 => {
            return Some(34);
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(28);
        }
        27 => {
            l.v9 = ((l.v5.wrapping_sub(16_i64)) as u64);
            l.v8 = (0_i64 as u64);
            return Some(28);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(if (((((l.a1.wrapping_add((l.v3.wrapping_add((8_i64.wrapping_add((l.v8 as i64))))))) ^ 3327647950551526958_i64) | (72340172838076672_i64.wrapping_sub(((l.a1.wrapping_add((l.v3.wrapping_add((8_i64.wrapping_add((l.v8 as i64))))))) ^ 3327647950551526958_i64)))) & (((l.a1.wrapping_add((l.v3.wrapping_add((l.v8 as i64))))) | (72340172838076672_i64.wrapping_sub(((l.a1.wrapping_add((l.v3.wrapping_add((l.v8 as i64))))) ^ 3327647950551526958_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 30 } else { 32 });
        }
        30 => {
            return Some(33);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v8 = ((l.v8 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v8 as i64) <= (l.v9 as i64)) { 29 } else { 33 });
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(if (l.v5 == (l.v8 as i64)) { 35 } else { 37 });
        }
        35 => {
            return Some(49);
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.v10 = (l.v6.wrapping_add((l.v8 as i64)));
            l.v11 = 0_i64;
            return Some(38);
        }
        38 => {
            return Some(if ((l.v10.wrapping_add(l.v11)) != 46_i64) { 39 } else { 43 });
        }
        39 => {
            return Some(if (((l.a2 as i64).wrapping_sub(((l.v8 as i64).wrapping_sub(l.v3)))) == 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/4 | addr=0xf63700 | source=crates/kr-sim/src/world/render_desc.rs:393 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f63700_part1(l: &mut LocalsF63700, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(49);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(38);
        }
        43 => {
            l.i = ((l.v8 as i64).wrapping_add(l.v11));
            return Some(44);
        }
        44 => {
            l.v12 = ((l.i.wrapping_add((l.v3.wrapping_add(1_i64)))) as u64);
            l.v13 = ((l.v3.wrapping_add(l.i)) as u64);
            return Some(if ((l.v13 as i64) < (l.a2 as i64)) { 45 } else { 47 });
        }
        45 => {
            return Some(55);
        }
        46 => {
            return Some(47);
        }
        47 => {
            l.v3 = (l.v12 as i64);
            return Some(if ((l.v12 as i64) > (l.a2 as i64)) { 48 } else { 54 });
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(if ((l.a2 as i64) == 0_i64) { 50 } else { 52 });
        }
        50 => {
            l._ret = (0_i64 as i8);
            return None;
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(61);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(2);
        }
        55 => {
            l.v14 = ((l.a1.wrapping_add((l.v13 as i64))) as u8);
            return Some(if ((l.v12 as i64) > (l.a2 as i64)) { 56 } else { 58 });
        }
        56 => {
            return Some(59);
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v3 = (l.v12 as i64);
            return Some(if ((l.v14 as i64) != 46_i64) { 1 } else { 59 });
        }
        59 => {
            return Some(if ((l.v14 as i64) != 46_i64) { 60 } else { 78 });
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v15 = (l.a1.wrapping_add((l.a2 as i64)));
            return Some(62);
        }
        62 => {
            return Some(if (l.a1 != l.v15) { 63 } else { 76 });
        }
        63 => {
            l.v16 = (l.a1 as i32);
            return Some(if (((l.v16 as i64) & 128_i64) == 0_i64) { 64 } else { 65 });
        }
        64 => {
            l.a1 = (l.a1 as i64).wrapping_add(1_i64) as i64;
            return Some(72);
        }
        65 => {
            l.v17 = (((l.v16 as i64) & 31_i64) as i32);
            l.v18 = (((l.a1.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v16 as i64) <= 223_i64) { 66 } else { 67 });
        }
        66 => {
            l.a1 = (l.a1 as i64).wrapping_add(2_i64);
            l.v16 = (((l.v18 as i64) | ((l.v17 as i64).wrapping_shl((6_i64 as u32)))) as i32);
            return Some(71);
        }
        67 => {
            l.v19 = ((((l.v18 as i64).wrapping_shl((6_i64 as u32))) | ((l.a1.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v16 as i64) < 240_i64) { 68 } else { 69 });
        }
        68 => {
            l.a1 = (l.a1 as i64).wrapping_add(3_i64);
            l.v16 = ((((l.v17 as i64).wrapping_shl((12_i64 as u32))) | (l.v19 as i64)) as i32);
            return Some(70);
        }
        69 => {
            l.v20 = ((l.a1.wrapping_add(3_i64)) as u8);
            l.a1 = (l.a1 as i64).wrapping_add(4_i64);
            l.v16 = (((((l.v17 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v19 as i64).wrapping_shl((6_i64 as u32))) | ((l.v20 as i64) & 63_i64))) as i32);
            return Some(70);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(if (((l.v16 as i64).wrapping_sub(58_i64)) <= 4294967285_i64) { 73 } else { 75 });
        }
        73 => {
            l._ret = (0_i64 as i8);
            return None;
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(62);
        }
        76 => {
            l._ret = (1_i64 as i8);
            return None;
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v21 = l.a1;
            return Some(79);
        }
        79 => {
            return Some(if (l.v21 != (l.a1.wrapping_add((l.v13 as i64)))) { 80 } else { 93 });
        }
        _ => None,
    }
}

// split-helper 3/4 | addr=0xf63700 | source=crates/kr-sim/src/world/render_desc.rs:393 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f63700_part2(l: &mut LocalsF63700, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v23 = (l.v21 as i32);
            return Some(if (((l.v23 as i64) & 128_i64) == 0_i64) { 81 } else { 82 });
        }
        81 => {
            l.v21 = (l.v21 as i64).wrapping_add(1_i64) as i64;
            return Some(89);
        }
        82 => {
            l.v24 = (((l.v23 as i64) & 31_i64) as i32);
            l.v25 = (((l.v21.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v23 as i64) <= 223_i64) { 83 } else { 84 });
        }
        83 => {
            l.v21 = (l.v21 as i64).wrapping_add(2_i64);
            l.v23 = (((l.v25 as i64) | ((l.v24 as i64).wrapping_shl((6_i64 as u32)))) as i32);
            return Some(88);
        }
        84 => {
            l.v26 = ((((l.v25 as i64).wrapping_shl((6_i64 as u32))) | ((l.v21.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v23 as i64) < 240_i64) { 85 } else { 86 });
        }
        85 => {
            l.v21 = (l.v21 as i64).wrapping_add(3_i64);
            l.v23 = ((((l.v24 as i64).wrapping_shl((12_i64 as u32))) | (l.v26 as i64)) as i32);
            return Some(87);
        }
        86 => {
            l.v27 = ((l.v21.wrapping_add(3_i64)) as u8);
            l.v21 = (l.v21 as i64).wrapping_add(4_i64);
            l.v23 = (((((l.v24 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v26 as i64).wrapping_shl((6_i64 as u32))) | ((l.v27 as i64) & 63_i64))) as i32);
            return Some(87);
        }
        87 => {
            return Some(88);
        }
        88 => {
            return Some(89);
        }
        89 => {
            l.v4 = ((l.v23 as i64).wrapping_sub(58_i64));
            l.result = (0_i64 as i8);
            return Some(if (l.v4 < 4294967286_i64) { 90 } else { 92 });
        }
        90 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(79);
        }
        93 => {
            l.v28 = (((l.v13 as i64).wrapping_add(1_i64)) as u64);
            return Some(if ((l.v28 as i64) != 0_i64) { 94 } else { 104 });
        }
        94 => {
            return Some(if ((l.v28 as i64) >= (l.a2 as i64)) { 95 } else { 99 });
        }
        95 => {
            return Some(if ((l.v28 as i64) != (l.a2 as i64)) { 96 } else { 98 });
        }
        96 => {
            return Some(97);
        }
        97 => {
            let _ = sub_1726a0(&[l.a1, (l.a2 as i64), (l.v28 as i64), (l.a2 as i64), 0_i64, l.v4, l.v36]);
            return Some(98);
        }
        98 => {
            return Some(103);
        }
        99 => {
            return Some(if ((l.a1.wrapping_add((l.v28 as i64))) < -64_i64) { 100 } else { 102 });
        }
        100 => {
            return Some(97);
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
            return Some(if ((l.a2 as i64) == (l.v28 as i64)) { 105 } else { 107 });
        }
        105 => {
            l._ret = (0_i64 as i8);
            return None;
        }
        106 => {
            return Some(107);
        }
        107 => {
            l.v29 = (l.a1.wrapping_add((l.v28 as i64)));
            l.v30 = (l.a1.wrapping_add((l.a2 as i64)));
            return Some(108);
        }
        108 => {
            return Some(if (l.v29 != l.v30) { 109 } else { 122 });
        }
        109 => {
            l.v31 = (l.v29 as i32);
            return Some(if (((l.v31 as i64) & 128_i64) == 0_i64) { 110 } else { 111 });
        }
        110 => {
            l.v29 = (l.v29 as i64).wrapping_add(1_i64) as i64;
            return Some(118);
        }
        111 => {
            l.v32 = (((l.v31 as i64) & 31_i64) as i32);
            l.v33 = (((l.v29.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v31 as i64) <= 223_i64) { 112 } else { 113 });
        }
        112 => {
            l.v29 = (l.v29 as i64).wrapping_add(2_i64);
            l.v31 = (((l.v33 as i64) | ((l.v32 as i64).wrapping_shl((6_i64 as u32)))) as i32);
            return Some(117);
        }
        113 => {
            l.v34 = ((((l.v33 as i64).wrapping_shl((6_i64 as u32))) | ((l.v29.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v31 as i64) < 240_i64) { 114 } else { 115 });
        }
        114 => {
            l.v29 = (l.v29 as i64).wrapping_add(3_i64);
            l.v31 = ((((l.v32 as i64).wrapping_shl((12_i64 as u32))) | (l.v34 as i64)) as i32);
            return Some(116);
        }
        115 => {
            l.v35 = ((l.v29.wrapping_add(3_i64)) as u8);
            l.v29 = (l.v29 as i64).wrapping_add(4_i64);
            l.v31 = (((((l.v32 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v34 as i64).wrapping_shl((6_i64 as u32))) | ((l.v35 as i64) & 63_i64))) as i32);
            return Some(116);
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.result = (0_i64 as i8);
            return Some(if (((l.v31 as i64).wrapping_sub(58_i64)) < 4294967286_i64) { 119 } else { 121 });
        }
        119 => {
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        _ => None,
    }
}

// split-helper 4/4 | addr=0xf63700 | source=crates/kr-sim/src/world/render_desc.rs:393 | blocks=120..124
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f63700_part3(l: &mut LocalsF63700, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            return Some(108);
        }
        122 => {
            l._ret = (1_i64 as i8);
            return None;
        }
        123 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xf63700 | size=861B | source=crates/kr-sim/src/world/render_desc.rs:393
// attributed_module=kr_sim::world::render_desc | attr_crate=kr-sim | attr_source=crates/kr-sim/src/world/render_desc.rs:393 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f63700(mut a1: i64, mut a2: u64) -> i8 {
    let mut l = LocalsF63700 {
        a1,
        a2,
        i: 0_i64,
        result: 0_i8,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_u64,
        v13: 0_u64,
        v14: 0_u8,
        v15: 0_i64,
        v16: 0_i32,
        v17: 0_i32,
        v18: 0_i32,
        v19: 0_i32,
        v2: 0_i64,
        v20: 0_u8,
        v21: 0_i64,
        v23: 0_i32,
        v24: 0_i32,
        v25: 0_i32,
        v26: 0_i32,
        v27: 0_u8,
        v28: 0_u64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i32,
        v32: 0_i32,
        v33: 0_i32,
        v34: 0_i32,
        v35: 0_u8,
        v36: 0_i64,
        v4: 0_i64,
        v5: 0_i64,
        v6: 0_i64,
        v8: 0_u64,
        v9: 0_u64,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_f63700_part0(&mut l, _pc),
            1 => sub_f63700_part1(&mut l, _pc),
            2 => sub_f63700_part2(&mut l, _pc),
            3 => sub_f63700_part3(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xf60ac0 | source=crates/kr-sim/src/world/render_desc.rs:420 | blocks=507 | chunks=13
#[allow(dead_code)]
struct LocalsF60AC0 {
    a10: f64,
    a2: u64,
    a3: f64,
    a4: f64,
    a5: f64,
    a6: f64,
    a7: f64,
    a8: f64,
    a9: f64,
    dest: i64,
    desta: f64,
    destb: f64,
    destc: i64,
    i: i64,
    j: i64,
    ptr: i64,
    ptra: f64,
    ptrb: f64,
    s1: i64,
    s2: i64,
    v100: i64,
    v101: u64,
    v102: i8,
    v103: u64,
    v104: i8,
    v105: u64,
    v107: u64,
    v108: i64,
    v109: i64,
    v110: i32,
    v111: i64,
    v112: u32,
    v113: u32,
    v114: i64,
    v115: u32,
    v116: i64,
    v117: i32,
    v118: u32,
    v119: i64,
    v12: i32,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: i32,
    v126: i32,
    v127: i32,
    v128: i32,
    v129: u8,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: i32,
    v135: i32,
    v136: i32,
    v137: i32,
    v138: u8,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: i64,
    v142: i32,
    v143: i32,
    v144: i32,
    v145: i32,
    v146: u8,
    v147: i64,
    v148: u64,
    v149: f64,
    v15: i64,
    v150: i8,
    v151: i8,
    v152: i128,
    v153: i8,
    v154: i128,
    v16: i32,
    v163: i8,
    v164: f64,
    v165: i64,
    v166: i64,
    v167: f64,
    v168: f64,
    v17: i32,
    v170: i128,
    v171: i128,
    v172: i128,
    v173: i64,
    v174: f64,
    v175: i64,
    v176: i64,
    v177: i64,
    v178: i128,
    v179: i128,
    v18: i64,
    v180: i128,
    v181: i128,
    v182: i64,
    v19: u64,
    v20: i64,
    v21: i64,
    v22: i64,
    v24: u64,
    v25: u64,
    v26: i64,
    v27: i64,
    v28: u64,
    v29: u64,
    v30: i8,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v40: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: bool,
    v46: bool,
    v47: u32,
    v48: i32,
    v49: i32,
    v50: i32,
    v51: i8,
    v52: f64,
    v53: f64,
    v54: f64,
    v55: f64,
    v56: f64,
    v57: f64,
    v58: f64,
    v59: f64,
    v60: i64,
    v61: u32,
    v62: i64,
    v63: i64,
    v64: f64,
    v65: f64,
    v66: f64,
    v67: f64,
    v68: f64,
    v69: f64,
    v70: f64,
    v71: f64,
    v72: i64,
    v73: i64,
    v75: u32,
    v76: u32,
    v77: i8,
    v78: u32,
    v79: u32,
    v80: u32,
    v81: u32,
    v82: u32,
    v83: u32,
    v84: u32,
    v85: u32,
    v86: u32,
    v87: u32,
    v88: u32,
    v89: i32,
    v90: i32,
    v91: i32,
    v92: i8,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i8,
    v97: u32,
    v98: i8,
    v99: u32,
    _ret: i64,
}

// split-helper 1/13 | addr=0xf60ac0 | source=crates/kr-sim/src/world/render_desc.rs:420 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f60ac0_part0(l: &mut LocalsF60AC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // _BOOL8 v74;
            // _BOOL8 v106;
            return Some(if ((l.a2 as i64) < 4_i64) { 1 } else { 31 });
        }
        1 => {
            return Some(if ((l.a2 as i64) == 0_i64) { 2 } else { 4 });
        }
        2 => {
            l._ret = 0_i64;
            return None;
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(if ((l.a2 as i64) != 3_i64) { 5 } else { 7 });
        }
        5 => {
            return Some(263);
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v15 = 0_i64;
            l.v16 = (bcmp(&[0_i64, l.s2, 3_i64]) as i32);
            return Some(if (((l.a2 as i64) == 3_i64) || ((l.v16 as i64) != 0_i64)) { 9 } else { 16 });
        }
        9 => {
            return Some(if ((l.a2 as i64) < 4_i64) { 10 } else { 15 });
        }
        10 => {
            return Some(if (l.s2 != 35_i64) { 11 } else { 13 });
        }
        11 => {
            return Some(265);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(355);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(20);
        }
        16 => {
            return Some(if ((l.s2.wrapping_add(3_i64)) == 40_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(29);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v17 = (0_i64 as i32);
            return Some(if ((l.a2 as i64) != 4_i64) { 21 } else { 25 });
        }
        21 => {
            l.v17 = ((((((l.v17 as i64) >> 8) << 8) | (((if (l.s2 != 1634497384_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as i32);
            return Some(if (((l.v17 as i64) == 0_i64) && ((l.s2.wrapping_add(4_i64)) == 40_i64)) { 22 } else { 24 });
        }
        22 => {
            l.v13 = 4_i64;
            l.v14 = 0_i64;
            return Some(38);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v15 = 0_i64;
            return Some(if ((bcmp(&[0_i64, l.s2, 3_i64]) != 0_i64) || ((l.s2.wrapping_add(3_i64)) != 40_i64)) { 26 } else { 28 });
        }
        26 => {
            return Some(263);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v165 = l.v15;
            l.v13 = 3_i64;
            l.v163 = (1_i64 as i8);
            return Some(39);
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v12 = (0_i64 as i32);
            return Some(if ((l.a2 as i64) == 4_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(8);
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v12 = ((((((l.v12 as i64) >> 8) << 8) | (((if (l.s2 != 1633838962_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as i32);
            return Some(if (((l.v12 as i64) != 0_i64) || ((l.s2.wrapping_add(4_i64)) != 40_i64)) { 35 } else { 37 });
        }
        35 => {
            return Some(8);
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.v13 = 4_i64;
            l.v14 = 0_i64;
            return Some(38);
        }
        38 => {
            l.v165 = l.v14;
            l.v163 = (0_i64 as i8);
            return Some(39);
        }
        39 => {
            l.v18 = (l.s2.wrapping_add((l.v13.wrapping_add(1_i64))));
            l.dest = (l.s2.wrapping_add((l.v13.wrapping_add(9_i64))));
            l.v19 = (((l.a2 as i64).wrapping_add((!l.v13))) as u64);
            l.v20 = 0_i64;
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/13 | addr=0xf60ac0 | source=crates/kr-sim/src/world/render_desc.rs:420 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f60ac0_part1(l: &mut LocalsF60AC0, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(if true { 42 } else { 90 });
        }
        42 => {
            l.v21 = ((l.v19 as i64).wrapping_sub(l.v20));
            l.v22 = (l.v18.wrapping_add(l.v20));
            return Some(if (((l.v19 as i64).wrapping_sub(l.v20)) <= 15_i64) { 43 } else { 54 });
        }
        43 => {
            return Some(if ((l.v19 as i64) == l.v20) { 44 } else { 46 });
        }
        44 => {
            return Some(259);
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.i = 0_i64;
            return Some(47);
        }
        47 => {
            return Some(if ((l.v22.wrapping_add(l.i)) != 41_i64) { 48 } else { 52 });
        }
        48 => {
            return Some(if (l.v21 == 0_i64) { 49 } else { 51 });
        }
        49 => {
            return Some(259);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(47);
        }
        52 => {
            return Some(83);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v24 = ((((l.v22.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v22)) as u64);
            return Some(if ((l.v24 as i64) != 0_i64) { 55 } else { 66 });
        }
        55 => {
            l.i = 0_i64;
            return Some(56);
        }
        56 => {
            return Some(if (l.i != (l.v24 as i64)) { 57 } else { 62 });
        }
        57 => {
            return Some(if ((l.v22.wrapping_add(l.i)) == 41_i64) { 59 } else { 61 });
        }
        58 => {
            l.i = (l.i as i64).wrapping_add(1_i64) as i64;
            return Some(56);
        }
        59 => {
            return Some(83);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(56);
        }
        62 => {
            l.ptr = l.v18;
            l.v25 = ((l.v21.wrapping_sub(16_i64)) as u64);
            return Some(if ((l.v24 as i64) > (l.v21.wrapping_sub(16_i64))) { 63 } else { 65 });
        }
        63 => {
            return Some(73);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(67);
        }
        66 => {
            l.ptr = l.v18;
            l.v25 = ((l.v21.wrapping_sub(16_i64)) as u64);
            l.v24 = (0_i64 as u64);
            return Some(67);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(if (((((l.dest.wrapping_add((l.v20.wrapping_add((l.v24 as i64))))) ^ 2965947086361143593_i64) | (72340172838076672_i64.wrapping_sub(((l.dest.wrapping_add((l.v20.wrapping_add((l.v24 as i64))))) ^ 2965947086361143593_i64)))) & (((l.dest.wrapping_add(((l.v20.wrapping_sub(8_i64)).wrapping_add((l.v24 as i64))))) | (72340172838076672_i64.wrapping_sub(((l.dest.wrapping_add(((l.v20.wrapping_sub(8_i64)).wrapping_add((l.v24 as i64))))) ^ 2965947086361143593_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 69 } else { 71 });
        }
        69 => {
            return Some(72);
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v24 = ((l.v24 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v24 as i64) <= (l.v25 as i64)) { 68 } else { 72 });
        }
        72 => {
            return Some(73);
        }
        73 => {
            l.v18 = l.ptr;
            return Some(if (l.v21 == (l.v24 as i64)) { 74 } else { 76 });
        }
        74 => {
            return Some(259);
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v26 = (l.v22.wrapping_add((l.v24 as i64)));
            l.v27 = 0_i64;
            return Some(77);
        }
        77 => {
            return Some(if ((l.v26.wrapping_add(l.v27)) != 41_i64) { 78 } else { 82 });
        }
        78 => {
            return Some(if (((l.v19 as i64).wrapping_sub(((l.v24 as i64).wrapping_sub(l.v20)))) == 0_i64) { 79 } else { 81 });
        }
        79 => {
            return Some(259);
        }
        _ => None,
    }
}

// split-helper 3/13 | addr=0xf60ac0 | source=crates/kr-sim/src/world/render_desc.rs:420 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f60ac0_part2(l: &mut LocalsF60AC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c9350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f631b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f63700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(77);
        }
        82 => {
            l.i = ((l.v24 as i64).wrapping_add(l.v27));
            return Some(83);
        }
        83 => {
            l.v28 = ((l.v20.wrapping_add((l.i.wrapping_add(1_i64)))) as u64);
            l.v29 = ((l.v20.wrapping_add(l.i)) as u64);
            return Some(if ((l.v29 as i64) < (l.v19 as i64)) { 84 } else { 86 });
        }
        84 => {
            return Some(90);
        }
        85 => {
            return Some(86);
        }
        86 => {
            l.v20 = (l.v28 as i64);
            return Some(if ((l.v28 as i64) > (l.v19 as i64)) { 87 } else { 89 });
        }
        87 => {
            return Some(259);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(41);
        }
        90 => {
            l.v30 = ((l.v18.wrapping_add((l.v29 as i64))) as i8);
            return Some(if ((l.v28 as i64) > (l.v19 as i64)) { 91 } else { 93 });
        }
        91 => {
            return Some(94);
        }
        92 => {
            return Some(93);
        }
        93 => {
            l.v20 = (l.v28 as i64);
            return Some(if ((l.v30 as i64) != 41_i64) { 40 } else { 94 });
        }
        94 => {
            return Some(if ((l.v30 as i64) == 41_i64) { 95 } else { 258 });
        }
        95 => {
            let _ = (((l.v178 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v178 as i64).wrapping_add(1_i64)), (l.v29 as i64));
            let _ = ((l.v179 as i64), l.v18);
            let _ = (((l.v179 as i64).wrapping_add(1_i64)), (l.v29 as i64));
            let _ = (((l.v180 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v180 as i64).wrapping_add(1_i64)), (l.v29 as i64));
            let _ = ((l.v181 as i64), 188978561068_i64);
            let _ = (BYTE8(&[(l.v181 as i64)]), 1_i64);
            l.v182 = (((((l.v182 as i64) >> 16) << 16) | ((1_i64 as u16) as i64)));
            l.v31 = sub_f631b0(&[(l.v178 as i64), -9187201950435737472_i64, l.v18, 72340172838076672_i64]);
            return Some(if (l.v31 == 0_i64) { 96 } else { 98 });
        }
        96 => {
            l._ret = 0_i64;
            return None;
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v33 = l.v31;
            l.v34 = l.v32;
            l.v35 = malloc(&[64_i64]);
            return Some(if (l.v35 != 0_i64) { 99 } else { 256 });
        }
        99 => {
            l.v39 = l.v35;
            let _ = (l.v35, l.v33);
            let _ = ((l.v35.wrapping_add(1_i64)), l.v34);
            l.v175 = 4_i64;
            l.v176 = l.v35;
            l.v177 = 1_i64;
            l.v173 = l.v182;
            l.v172 = ((l.v181 as i64) as i128);
            l.v171 = (_mm_loadu_si128(&[(l.v180 as i64)]) as i128);
            l.v170 = ((l.v179 as i64) as i128);
            let _ = (l.s1, _mm_loadu_si128(&[(l.v178 as i64)]));
            l.v40 = 1_i64;
            l.j = 24_i64;
            return Some(100);
        }
        100 => {
            return Some(if true { 101 } else { 108 });
        }
        101 => {
            l.v62 = sub_f631b0(&[l.s1, l.v38, l.v36, l.v37]);
            return Some(if (l.v62 == 0_i64) { 103 } else { 105 });
        }
        102 => {
            l.j = (l.j as i64).wrapping_add(16_i64);
            return Some(100);
        }
        103 => {
            return Some(108);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(if (l.v40 == l.v175) { 106 } else { 107 });
        }
        106 => {
            l.v72 = l.v36;
            l.v73 = l.v62;
            let _ = sub_1c9350(&[l.v175, l.v40, 1_i64, 8_i64, 16_i64, (l.v64 as i64), (l.v65 as i64), (l.v66 as i64), (l.v67 as i64), (l.v68 as i64), (l.v69 as i64), (l.v70 as i64), (l.v71 as i64)]);
            l.v36 = l.v72;
            l.v62 = l.v73;
            l.v39 = l.v176;
            return Some(107);
        }
        107 => {
            let _ = ((l.v39.wrapping_add((l.j.wrapping_sub(8_i64)))), l.v62);
            let _ = ((l.v39.wrapping_add(l.j)), l.v36);
            l.v177 = 0_i64;
            return Some(100);
        }
        108 => {
            l.v114 = l.v175;
            l.v60 = l.v176;
            l.v61 = (0_i64 as u32);
            return Some(if (((l.v40.wrapping_sub(5_i64)) < -2_i64) || ((l.v40 == 4_i64) && (sub_f63700(&[(l.v176.wrapping_add(6_i64)), (l.v176.wrapping_add(7_i64))]) == 0_i64))) { 109 } else { 111 });
        }
        109 => {
            return Some(236);
        }
        110 => {
            return Some(111);
        }
        111 => {
            return Some(if ((l.v163 as i64) != 0_i64) { 112 } else { 177 });
        }
        112 => {
            return Some(if (bcmp(&[l.v165, 0_i64, 3_i64]) != 0_i64) { 113 } else { 176 });
        }
        113 => {
            return Some(114);
        }
        114 => {
            l.v119 = (l.v60.wrapping_add(3_i64));
            l.v120 = -1_i64;
            return Some(if ((l.v119 != 0_i64) && ((l.v119.wrapping_add((({ l.v121 = (l.v60.wrapping_add(2_i64)); (l.v121 as i64) }).wrapping_sub(1_i64)))) == 37_i64)) { 115 } else { 144 });
        }
        115 => {
            l.v122 = (l.v119.wrapping_sub(1_i64));
            return Some(if (l.v122 < 0_i64) { 116 } else { 118 });
        }
        116 => {
            return Some(129);
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(if (l.v122 != 0_i64) { 119 } else { 139 });
        }
        119 => {
            l.dest = sub_308640(&[l.v122, 1_i64]);
            return Some(if (l.dest == 0_i64) { 120 } else { 122 });
        }
        _ => None,
    }
}

// split-helper 4/13 | addr=0xf60ac0 | source=crates/kr-sim/src/world/render_desc.rs:420 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f60ac0_part3(l: &mut LocalsF60AC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_35b2c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f63700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            let _ = sub_16c973(&[1_i64, l.v122]);
            return Some(137);
        }
        121 => {
            return Some(122);
        }
        122 => {
            let _ = memcpy(&[l.dest, l.v121, l.v122]);
            l.v121 = (l.v60.wrapping_add(5_i64));
            return Some(if (l.v121 == 0_i64) { 123 } else { 125 });
        }
        123 => {
            return Some(149);
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(126);
        }
        126 => {
            l.v130 = (l.v60.wrapping_add(4_i64));
            return Some(if ((l.v121.wrapping_add((l.v130.wrapping_sub(1_i64)))) == 37_i64) { 127 } else { 138 });
        }
        127 => {
            return Some(if (((l.v121.wrapping_neg()).wrapping_neg()) < 0_i64) { 128 } else { 130 });
        }
        128 => {
            return Some(129);
        }
        129 => {
            let _ = sub_16c9a0(&[l.v63, l.v38, l.v36]);
            return Some(130);
        }
        130 => {
            return Some(if (l.v121 == 0_i64) { 131 } else { 133 });
        }
        131 => {
            l.ptr = (0_i64.wrapping_add(1_i64));
            l.v120 = 0_i64;
            l.v121 = 0_i64;
            return Some(149);
        }
        132 => {
            return Some(133);
        }
        133 => {
            l.ptr = sub_308640(&[l.v121, 1_i64]);
            return Some(if (l.ptr != 0_i64) { 134 } else { 136 });
        }
        134 => {
            let _ = memcpy(&[l.ptr, l.v130, l.v121]);
            l.v120 = l.v121;
            return Some(149);
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(137);
        }
        137 => {
            let _ = sub_16c973(&[1_i64, l.v121]);
            let _ = sub_172658(&[1_i64, l.v122, 0_i64]);
            return Some(138);
        }
        138 => {
            return Some(143);
        }
        139 => {
            l.dest = (0_i64.wrapping_add(1_i64));
            l.v122 = 0_i64;
            l.v121 = (l.v60.wrapping_add(5_i64));
            return Some(if (l.v121 != 0_i64) { 140 } else { 142 });
        }
        140 => {
            return Some(126);
        }
        141 => {
            return Some(142);
        }
        142 => {
            return Some(143);
        }
        143 => {
            return Some(148);
        }
        144 => {
            l.v122 = -1_i64;
            l.v121 = (l.v60.wrapping_add(5_i64));
            return Some(if (l.v121 != 0_i64) { 145 } else { 147 });
        }
        145 => {
            return Some(126);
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
            l.v150 = (sub_f63700(&[l.v60, (l.v60.wrapping_add(1_i64))]) as i8);
            return Some(if ((l.v120 == -1_i64) || ((l.v122 == -1_i64) || ((l.v150 as i64) == 0_i64))) { 150 } else { 154 });
        }
        150 => {
            return Some(if (l.v122 <= 0_i64) { 151 } else { 153 });
        }
        151 => {
            return Some(169);
        }
        152 => {
            return Some(153);
        }
        153 => {
            return Some(174);
        }
        154 => {
            return Some(if ((sub_f63700(&[l.dest, l.v122]) != 0_i64) && (sub_f63700(&[l.ptr, l.v121]) != 0_i64)) { 155 } else { 167 });
        }
        155 => {
            let _ = sub_35b2c0(&[l.s1]);
            let _ = (l.v166, l.s1);
            l.v151 = ((l.s1.wrapping_add(0_i64)) as i8);
            let _ = sub_35b2c0(&[l.s1]);
            l.v152 = (_mm_div_pd(&[_mm_shuffle_pd(&[l.v166, (l.s1.wrapping_add(1_i64)), 1_i64]), 0_i64]) as i128);
            l.v167 = (((0.0_f64).to_bits() as i64) as f64);
            l.v164 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v151 as i64) == 0_i64) { 156 } else { 157 });
        }
        156 => {
            l.v164 = (((l.v152 as i64).wrapping_add(0_i64)) as f64);
            return Some(157);
        }
        157 => {
            l.v174 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((((l.s1.wrapping_add(0_i64)) as u8) as i64) == 0_i64) { 158 } else { 159 });
        }
        158 => {
            l.v174 = ((_mm_unpackhi_pd(&[(l.v152 as i64), (l.v152 as i64)]).wrapping_add(0_i64)) as f64);
            return Some(159);
        }
        159 => {
            let _ = sub_35b2c0(&[l.s1]);
            return Some(if ((((l.s1.wrapping_add(0_i64)) as u8) as i64) == 0_i64) { 160 } else { 161 });
        }
        _ => None,
    }
}

// split-helper 5/13 | addr=0xf60ac0 | source=crates/kr-sim/src/world/render_desc.rs:420 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f60ac0_part4(l: &mut LocalsF60AC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f63a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f63d40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v167 = (({ let _d = ((100.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.s1.wrapping_add(1_i64)).wrapping_div(_d) } }) as f64);
            return Some(161);
        }
        161 => {
            let _ = sub_f63a60(&[l.s1, (l.v164 as i64), (l.v174 as i64), (l.v167 as i64)]);
            let _ = sub_f63d40(&[l.s1, (l.s1.wrapping_add(1_i64)), (l.v170 as i64)]);
            return Some(if (l.v120 != 0_i64) { 162 } else { 163 });
        }
        162 => {
            let _ = free(&[l.ptr]);
            return Some(163);
        }
        163 => {
            l.v61 = (1_i64 as u32);
            return Some(if (l.v122 != 0_i64) { 164 } else { 165 });
        }
        164 => {
            let _ = free(&[l.dest]);
            return Some(165);
        }
        165 => {
            return Some(236);
        }
        166 => {
            return Some(167);
        }
        167 => {
            return Some(if (l.v122 == 0_i64) { 168 } else { 173 });
        }
        168 => {
            return Some(169);
        }
        169 => {
            l.v61 = (0_i64 as u32);
            return Some(if (l.v120 > 0_i64) { 170 } else { 171 });
        }
        170 => {
            let _ = free(&[l.ptr]);
            return Some(171);
        }
        171 => {
            return Some(236);
        }
        172 => {
            return Some(173);
        }
        173 => {
            return Some(174);
        }
        174 => {
            let _ = free(&[l.dest]);
            return Some(169);
        }
        175 => {
            return Some(176);
        }
        176 => {
            return Some(181);
        }
        177 => {
            return Some(if (l.v165 != 1633838962_i64) { 178 } else { 180 });
        }
        178 => {
            return Some(114);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(181);
        }
        181 => {
            l.v123 = (l.v60.wrapping_add(1_i64));
            return Some(if (l.v123 != 0_i64) { 182 } else { 244 });
        }
        182 => {
            l.v124 = l.v60;
            return Some(183);
        }
        183 => {
            return Some(if (l.v124 != (l.v123.wrapping_add(l.v60))) { 184 } else { 197 });
        }
        184 => {
            l.v125 = (l.v124 as i32);
            return Some(if (((l.v125 as i64) & 128_i64) == 0_i64) { 185 } else { 186 });
        }
        185 => {
            l.v124 = (l.v124 as i64).wrapping_add(1_i64) as i64;
            return Some(193);
        }
        186 => {
            l.v126 = (((l.v125 as i64) & 31_i64) as i32);
            l.v127 = (((l.v124.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v125 as i64) <= 223_i64) { 187 } else { 188 });
        }
        187 => {
            l.v124 = (l.v124 as i64).wrapping_add(2_i64);
            l.v125 = (((l.v127 as i64) | ((l.v126 as i64).wrapping_shl((6_i64 as u32)))) as i32);
            return Some(192);
        }
        188 => {
            l.v128 = ((((l.v127 as i64).wrapping_shl((6_i64 as u32))) | ((l.v124.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v125 as i64) < 240_i64) { 189 } else { 190 });
        }
        189 => {
            l.v124 = (l.v124 as i64).wrapping_add(3_i64);
            l.v125 = ((((l.v126 as i64).wrapping_shl((12_i64 as u32))) | (l.v128 as i64)) as i32);
            return Some(191);
        }
        190 => {
            l.v129 = ((l.v124.wrapping_add(3_i64)) as u8);
            l.v124 = (l.v124 as i64).wrapping_add(4_i64);
            l.v125 = (((((l.v126 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v128 as i64).wrapping_shl((6_i64 as u32))) | ((l.v129 as i64) & 63_i64))) as i32);
            return Some(191);
        }
        191 => {
            return Some(192);
        }
        192 => {
            return Some(193);
        }
        193 => {
            return Some(if (((l.v125 as i64).wrapping_sub(58_i64)) <= 4294967285_i64) { 194 } else { 196 });
        }
        194 => {
            return Some(245);
        }
        195 => {
            return Some(196);
        }
        196 => {
            return Some(183);
        }
        197 => {
            l.v131 = (l.v60.wrapping_add(3_i64));
            return Some(if (l.v131 != 0_i64) { 198 } else { 243 });
        }
        198 => {
            l.v132 = (l.v60.wrapping_add(2_i64));
            l.v133 = (l.v131.wrapping_add(l.v132));
            return Some(199);
        }
        199 => {
            return Some(if (l.v132 != l.v133) { 200 } else { 213 });
        }
        _ => None,
    }
}

// split-helper 6/13 | addr=0xf60ac0 | source=crates/kr-sim/src/world/render_desc.rs:420 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f60ac0_part5(l: &mut LocalsF60AC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_min_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_35b2c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f63d40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v134 = (l.v132 as i32);
            return Some(if (((l.v134 as i64) & 128_i64) == 0_i64) { 201 } else { 202 });
        }
        201 => {
            l.v132 = (l.v132 as i64).wrapping_add(1_i64) as i64;
            return Some(209);
        }
        202 => {
            l.v135 = (((l.v134 as i64) & 31_i64) as i32);
            l.v136 = (((l.v132.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v134 as i64) < 224_i64) { 203 } else { 204 });
        }
        203 => {
            l.v132 = (l.v132 as i64).wrapping_add(2_i64);
            l.v134 = (((l.v136 as i64) | ((l.v135 as i64).wrapping_shl((6_i64 as u32)))) as i32);
            return Some(208);
        }
        204 => {
            l.v137 = ((((l.v136 as i64).wrapping_shl((6_i64 as u32))) | ((l.v132.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v134 as i64) < 240_i64) { 205 } else { 206 });
        }
        205 => {
            l.v132 = (l.v132 as i64).wrapping_add(3_i64);
            l.v134 = ((((l.v135 as i64).wrapping_shl((12_i64 as u32))) | (l.v137 as i64)) as i32);
            return Some(207);
        }
        206 => {
            l.v138 = ((l.v132.wrapping_add(3_i64)) as u8);
            l.v132 = (l.v132 as i64).wrapping_add(4_i64);
            l.v134 = (((((l.v135 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v137 as i64).wrapping_shl((6_i64 as u32))) | ((l.v138 as i64) & 63_i64))) as i32);
            return Some(207);
        }
        207 => {
            return Some(208);
        }
        208 => {
            return Some(209);
        }
        209 => {
            return Some(if (((l.v134 as i64).wrapping_sub(58_i64)) < 4294967286_i64) { 210 } else { 212 });
        }
        210 => {
            return Some(245);
        }
        211 => {
            return Some(212);
        }
        212 => {
            return Some(199);
        }
        213 => {
            l.v139 = (l.v60.wrapping_add(5_i64));
            return Some(if (l.v139 != 0_i64) { 214 } else { 242 });
        }
        214 => {
            l.v140 = (l.v60.wrapping_add(4_i64));
            l.v141 = (l.v139.wrapping_add(l.v140));
            return Some(215);
        }
        215 => {
            return Some(if (l.v140 != l.v141) { 216 } else { 229 });
        }
        216 => {
            l.v142 = (l.v140 as i32);
            return Some(if (((l.v142 as i64) & 128_i64) == 0_i64) { 217 } else { 218 });
        }
        217 => {
            l.v140 = (l.v140 as i64).wrapping_add(1_i64) as i64;
            return Some(225);
        }
        218 => {
            l.v143 = (((l.v142 as i64) & 31_i64) as i32);
            l.v144 = (((l.v140.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v142 as i64) < 224_i64) { 219 } else { 220 });
        }
        219 => {
            l.v140 = (l.v140 as i64).wrapping_add(2_i64);
            l.v142 = (((l.v144 as i64) | ((l.v143 as i64).wrapping_shl((6_i64 as u32)))) as i32);
            return Some(224);
        }
        220 => {
            l.v145 = ((((l.v144 as i64).wrapping_shl((6_i64 as u32))) | ((l.v140.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v142 as i64) < 240_i64) { 221 } else { 222 });
        }
        221 => {
            l.v140 = (l.v140 as i64).wrapping_add(3_i64);
            l.v142 = ((((l.v143 as i64).wrapping_shl((12_i64 as u32))) | (l.v145 as i64)) as i32);
            return Some(223);
        }
        222 => {
            l.v146 = ((l.v140.wrapping_add(3_i64)) as u8);
            l.v140 = (l.v140 as i64).wrapping_add(4_i64);
            l.v142 = (((((l.v143 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v145 as i64).wrapping_shl((6_i64 as u32))) | ((l.v146 as i64) & 63_i64))) as i32);
            return Some(223);
        }
        223 => {
            return Some(224);
        }
        224 => {
            return Some(225);
        }
        225 => {
            return Some(if (((l.v142 as i64).wrapping_sub(58_i64)) < 4294967286_i64) { 226 } else { 228 });
        }
        226 => {
            return Some(245);
        }
        227 => {
            return Some(228);
        }
        228 => {
            return Some(215);
        }
        229 => {
            let _ = sub_35b2c0(&[l.s1]);
            l.v153 = ((l.s1.wrapping_add(0_i64)) as i8);
            let _ = (l.destc, l.s1);
            let _ = sub_35b2c0(&[l.s1]);
            l.v154 = (_mm_div_pd(&[_mm_min_pd(&[_mm_shuffle_pd(&[l.destc, (l.s1.wrapping_add(1_i64)), 1_i64]), 0_i64]), 0_i64]) as i128);
            l.destb = (((1.0_f64).to_bits() as i64) as f64);
            l.ptrb = (((1.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v153 as i64) == 0_i64) { 230 } else { 231 });
        }
        230 => {
            l.ptrb = (((l.v154 as i64).wrapping_add(0_i64)) as f64);
            return Some(231);
        }
        231 => {
            l.v168 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(if ((((l.s1.wrapping_add(0_i64)) as u8) as i64) == 0_i64) { 232 } else { 233 });
        }
        232 => {
            l.v168 = ((_mm_unpackhi_pd(&[(l.v154 as i64), (l.v154 as i64)]).wrapping_add(0_i64)) as f64);
            return Some(233);
        }
        233 => {
            let _ = sub_35b2c0(&[l.s1]);
            return Some(if ((((l.s1.wrapping_add(0_i64)) as u8) as i64) == 0_i64) { 234 } else { 235 });
        }
        234 => {
            l.destb = (({ let _d = ((255.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { fmin(&[(l.s1.wrapping_add(1_i64)), ((255.0_f64).to_bits() as i64)]).wrapping_div(_d) } }) as f64);
            return Some(235);
        }
        235 => {
            let _ = sub_f63d40(&[(l.ptrb as i64), (l.v168 as i64), (l.destb as i64)]);
            l.v61 = (1_i64 as u32);
            return Some(236);
        }
        236 => {
            return Some(if (l.v114 == 0_i64) { 237 } else { 239 });
        }
        237 => {
            l._ret = (l.v61 as i64);
            return None;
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

// split-helper 7/13 | addr=0xf60ac0 | source=crates/kr-sim/src/world/render_desc.rs:420 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f60ac0_part6(l: &mut LocalsF60AC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_30bae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f63d40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f63dd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f63f50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f64040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f640b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            let _ = free(&[l.v60]);
            l._ret = (l.v61 as i64);
            return None;
        }
        241 => {
            return Some(242);
        }
        242 => {
            return Some(243);
        }
        243 => {
            return Some(244);
        }
        244 => {
            return Some(245);
        }
        245 => {
            let _ = sub_f63dd0(&[l.s1, l.v60, (l.v60.wrapping_add(6_i64))]);
            l.v147 = (l.s1.wrapping_add(1_i64));
            l.v148 = ((l.v170 as i64) as u64);
            let _ = (((l.v178 as i64).wrapping_add(0_i64)), (l.s1.wrapping_add(1_i64)));
            let _ = (((l.v178 as i64).wrapping_add(1_i64)), ((l.s1.wrapping_add(1_i64)).wrapping_add((24_i64.wrapping_mul((l.v170 as i64))))));
            return Some(if (sub_f63f50(&[(l.v178 as i64)]) == 0_i64) { 246 } else { 248 });
        }
        246 => {
            let _ = sub_f64040(&[l.s1]);
            l.v61 = (0_i64 as u32);
            return Some(236);
        }
        247 => {
            return Some(248);
        }
        248 => {
            return Some(if ((l.v148 as i64) != 0_i64) { 249 } else { 255 });
        }
        249 => {
            l.desta = (sub_f640b0(&[l.v147]) as f64);
            return Some(if ((l.v148 as i64) == 1_i64) { 250 } else { 251 });
        }
        250 => {
            let _ = sub_172658(&[1_i64, 1_i64, 0_i64]);
            return Some(251);
        }
        251 => {
            l.ptra = (sub_f640b0(&[(l.v147.wrapping_add(24_i64))]) as f64);
            return Some(if ((l.v148 as i64) <= 2_i64) { 252 } else { 253 });
        }
        252 => {
            let _ = sub_172658(&[2_i64, 2_i64, 0_i64]);
            return Some(253);
        }
        253 => {
            l.v149 = (sub_f640b0(&[(l.v147.wrapping_add(48_i64))]) as f64);
            let _ = sub_f63d40(&[(l.desta as i64), (l.ptra as i64), (l.v149 as i64)]);
            let _ = sub_f64040(&[l.s1]);
            l.v61 = (1_i64 as u32);
            return Some(236);
        }
        254 => {
            return Some(255);
        }
        255 => {
            return Some(257);
        }
        256 => {
            let _ = sub_16c973(&[8_i64, 64_i64]);
            return Some(257);
        }
        257 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(258);
        }
        258 => {
            return Some(259);
        }
        259 => {
            return Some(if ((l.a2 as i64) == 0_i64) { 260 } else { 262 });
        }
        260 => {
            l._ret = 0_i64;
            return None;
        }
        261 => {
            return Some(262);
        }
        262 => {
            return Some(263);
        }
        263 => {
            return Some(if ((l.s2 != 35_i64) || ((l.a2 as i64) == 1_i64)) { 264 } else { 354 });
        }
        264 => {
            return Some(265);
        }
        265 => {
            let _ = sub_30bae0(&[l.s1, l.s2, (l.a2 as i64), (l.a3 as i64)]);
            l.v60 = (l.s1.wrapping_add(1_i64));
            l.v61 = (0_i64 as u32);
            return Some(match (l.v170 as i64) {
                3_i64 => 267, /* unrecovered variant at 0xf60ac0 */
                4_i64 => 272, /* unrecovered variant at 0xf60ac0 */
                5_i64 => 277, /* unrecovered variant at 0xf60ac0 */
                6_i64 => 282, /* unrecovered variant at 0xf60ac0 */
                7_i64 => 287, /* unrecovered variant at 0xf60ac0 */
                8_i64 => 292, /* unrecovered variant at 0xf60ac0 */
                9_i64 => 297, /* unrecovered variant at 0xf60ac0 */
                10_i64 => 302, /* unrecovered variant at 0xf60ac0 */
                11_i64 => 307, /* unrecovered variant at 0xf60ac0 */
                12_i64 => 312, /* unrecovered variant at 0xf60ac0 */
                13_i64 => 317, /* unrecovered variant at 0xf60ac0 */
                14_i64 => 322, /* unrecovered variant at 0xf60ac0 */
                15_i64 => 327, /* unrecovered variant at 0xf60ac0 */
                16_i64 => 332, /* unrecovered variant at 0xf60ac0 */
                17_i64 => 337, /* unrecovered variant at 0xf60ac0 */
                20_i64 => 342, /* unrecovered variant at 0xf60ac0 */
                _ => 347, /* unrecovered default arm at 0xf60ac0 */
            });
        }
        266 => {
            return Some(267);
        }
        267 => {
            return Some(if ((bcmp(&[(l.s1.wrapping_add(1_i64)), 0_i64, 3_i64]) == 0_i64) || (bcmp(&[l.v60, 0_i64, 3_i64]) == 0_i64)) { 268 } else { 270 });
        }
        268 => {
            return Some(344);
        }
        269 => {
            return Some(270);
        }
        270 => {
            return Some(349);
        }
        271 => {
            return Some(272);
        }
        272 => {
            return Some(if (((l.s1.wrapping_add(1_i64)) == 1635086689_i64) || (((l.s1.wrapping_add(1_i64)) == 1702194274_i64) || (((l.s1.wrapping_add(1_i64)) == 1851881827_i64) || (((l.s1.wrapping_add(1_i64)) == 1684828007_i64) || (((l.s1.wrapping_add(1_i64)) == 2036429415_i64) || (((l.s1.wrapping_add(1_i64)) == 2036691559_i64) || (((l.s1.wrapping_add(1_i64)) == 1701669228_i64) || (((l.s1.wrapping_add(1_i64)) == 2037801326_i64) || (((l.s1.wrapping_add(1_i64)) == 1970431344_i64) || (((l.s1.wrapping_add(1_i64)) == 1802398064_i64) || (((l.s1.wrapping_add(1_i64)) == 1836412016_i64) || (((l.s1.wrapping_add(1_i64)) == 2003791475_i64) || ((l.s1.wrapping_add(1_i64)) == 1818322292_i64))))))))))))) { 273 } else { 275 });
        }
        273 => {
            return Some(344);
        }
        274 => {
            return Some(275);
        }
        275 => {
            return Some(349);
        }
        276 => {
            return Some(277);
        }
        277 => {
            return Some(if ((bcmp(&[(l.s1.wrapping_add(1_i64)), 0_i64, 5_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 5_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 5_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 5_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 5_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 5_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 5_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 5_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 5_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 5_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 5_i64]) == 0_i64) || (bcmp(&[l.v60, 0_i64, 5_i64]) == 0_i64)))))))))))) { 278 } else { 280 });
        }
        278 => {
            return Some(344);
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/13 | addr=0xf60ac0 | source=crates/kr-sim/src/world/render_desc.rs:420 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f60ac0_part7(l: &mut LocalsF60AC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            l.v61 = (0_i64 as u32);
            return Some(349);
        }
        281 => {
            return Some(282);
        }
        282 => {
            return Some(if ((bcmp(&[(l.s1.wrapping_add(1_i64)), 0_i64, 6_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 6_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 6_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 6_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 6_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 6_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 6_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 6_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 6_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 6_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 6_i64]) == 0_i64) || (bcmp(&[l.v60, 0_i64, 6_i64]) == 0_i64)))))))))))) { 283 } else { 285 });
        }
        283 => {
            return Some(344);
        }
        284 => {
            return Some(285);
        }
        285 => {
            return Some(349);
        }
        286 => {
            return Some(287);
        }
        287 => {
            return Some(if ((bcmp(&[(l.s1.wrapping_add(1_i64)), 0_i64, 7_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 7_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 7_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 7_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 7_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 7_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 7_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 7_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 7_i64]) == 0_i64) || (bcmp(&[l.v60, 0_i64, 7_i64]) == 0_i64)))))))))) { 288 } else { 290 });
        }
        288 => {
            return Some(344);
        }
        289 => {
            return Some(290);
        }
        290 => {
            return Some(349);
        }
        291 => {
            return Some(292);
        }
        292 => {
            return Some(if (((l.s1.wrapping_add(1_i64)) == 7740677804038188899_i64) || (((l.s1.wrapping_add(1_i64)) == 7310868740071121252_i64) || (((l.s1.wrapping_add(1_i64)) == 7953771884824387940_i64) || (((l.s1.wrapping_add(1_i64)) == 8746397739840069988_i64) || (((l.s1.wrapping_add(1_i64)) == 8747523639746912612_i64) || (((l.s1.wrapping_add(1_i64)) == 7741240741139408228_i64) || (((l.s1.wrapping_add(1_i64)) == 8603393135716757352_i64) || (((l.s1.wrapping_add(1_i64)) == 8243105118282998124_i64) || (((l.s1.wrapping_add(1_i64)) == 7956017078843174765_i64) || (((l.s1.wrapping_add(1_i64)) == 7954875858854962547_i64) || ((l.s1.wrapping_add(1_i64)) == 7812730952867734899_i64))))))))))) { 293 } else { 295 });
        }
        293 => {
            return Some(344);
        }
        294 => {
            return Some(295);
        }
        295 => {
            return Some(349);
        }
        296 => {
            return Some(297);
        }
        297 => {
            return Some(if ((bcmp(&[(l.s1.wrapping_add(1_i64)), 0_i64, 9_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 9_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 9_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 9_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 9_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 9_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 9_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 9_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 9_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 9_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 9_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 9_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 9_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 9_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 9_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 9_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 9_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 9_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 9_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 9_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 9_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 9_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 9_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 9_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 9_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 9_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 9_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 9_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 9_i64]) == 0_i64) || (bcmp(&[l.v60, 0_i64, 9_i64]) == 0_i64)))))))))))))))))))))))))))))) { 298 } else { 300 });
        }
        298 => {
            return Some(344);
        }
        299 => {
            return Some(300);
        }
        300 => {
            return Some(349);
        }
        301 => {
            return Some(302);
        }
        302 => {
            return Some(if ((bcmp(&[(l.s1.wrapping_add(1_i64)), 0_i64, 10_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 10_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 10_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 10_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 10_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 10_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 10_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 10_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 10_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 10_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 10_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 10_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 10_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 10_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 10_i64]) == 0_i64) || (bcmp(&[l.v60, 0_i64, 10_i64]) == 0_i64)))))))))))))))) { 303 } else { 305 });
        }
        303 => {
            return Some(344);
        }
        304 => {
            return Some(305);
        }
        305 => {
            return Some(349);
        }
        306 => {
            return Some(307);
        }
        307 => {
            return Some(if ((bcmp(&[(l.s1.wrapping_add(1_i64)), 0_i64, 11_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 11_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 11_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 11_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 11_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 11_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 11_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 11_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 11_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 11_i64]) == 0_i64) || (bcmp(&[l.v60, 0_i64, 11_i64]) == 0_i64))))))))))) { 308 } else { 310 });
        }
        308 => {
            return Some(344);
        }
        309 => {
            return Some(310);
        }
        310 => {
            return Some(349);
        }
        311 => {
            return Some(312);
        }
        312 => {
            return Some(if ((bcmp(&[(l.s1.wrapping_add(1_i64)), 0_i64, 12_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 12_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 12_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 12_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 12_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 12_i64]) == 0_i64) || (bcmp(&[l.v60, 0_i64, 12_i64]) == 0_i64))))))) { 313 } else { 315 });
        }
        313 => {
            return Some(344);
        }
        314 => {
            return Some(315);
        }
        315 => {
            return Some(349);
        }
        316 => {
            return Some(317);
        }
        317 => {
            return Some(if ((bcmp(&[(l.s1.wrapping_add(1_i64)), 0_i64, 13_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 13_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 13_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 13_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 13_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 13_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 13_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 13_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 13_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 13_i64]) == 0_i64) || (bcmp(&[l.v60, 0_i64, 13_i64]) == 0_i64))))))))))) { 318 } else { 320 });
        }
        318 => {
            return Some(344);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/13 | addr=0xf60ac0 | source=crates/kr-sim/src/world/render_desc.rs:420 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f60ac0_part8(l: &mut LocalsF60AC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(349);
        }
        321 => {
            return Some(322);
        }
        322 => {
            return Some(if ((bcmp(&[(l.s1.wrapping_add(1_i64)), 0_i64, 14_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 14_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 14_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 14_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 14_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 14_i64]) == 0_i64) || (bcmp(&[l.v60, 0_i64, 14_i64]) == 0_i64))))))) { 323 } else { 325 });
        }
        323 => {
            return Some(344);
        }
        324 => {
            return Some(325);
        }
        325 => {
            return Some(349);
        }
        326 => {
            return Some(327);
        }
        327 => {
            return Some(if ((bcmp(&[(l.s1.wrapping_add(1_i64)), 0_i64, 15_i64]) == 0_i64) || ((bcmp(&[l.v60, 0_i64, 15_i64]) == 0_i64) || (bcmp(&[l.v60, 0_i64, 15_i64]) == 0_i64))) { 328 } else { 330 });
        }
        328 => {
            return Some(344);
        }
        329 => {
            return Some(330);
        }
        330 => {
            return Some(349);
        }
        331 => {
            return Some(332);
        }
        332 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_loadu_si128(&[(l.s1.wrapping_add(1_i64))]), 0_i64])]) == 65535_i64) { 333 } else { 335 });
        }
        333 => {
            return Some(344);
        }
        334 => {
            return Some(335);
        }
        335 => {
            return Some(349);
        }
        336 => {
            return Some(337);
        }
        337 => {
            return Some(if (bcmp(&[(l.s1.wrapping_add(1_i64)), 0_i64, 17_i64]) == 0_i64) { 338 } else { 340 });
        }
        338 => {
            return Some(344);
        }
        339 => {
            return Some(340);
        }
        340 => {
            return Some(349);
        }
        341 => {
            return Some(342);
        }
        342 => {
            return Some(if (bcmp(&[(l.s1.wrapping_add(1_i64)), 0_i64, 20_i64]) == 0_i64) { 343 } else { 345 });
        }
        343 => {
            return Some(344);
        }
        344 => {
            l.v61 = (1_i64 as u32);
            return Some(345);
        }
        345 => {
            return Some(349);
        }
        346 => {
            return Some(347);
        }
        347 => {
            return Some(349);
        }
        348 => {
            return Some(349);
        }
        349 => {
            return Some(if ((l.s1.wrapping_add(0_i64)) == 0_i64) { 350 } else { 352 });
        }
        350 => {
            l._ret = (l.v61 as i64);
            return None;
        }
        351 => {
            return Some(352);
        }
        352 => {
            return Some(240);
        }
        353 => {
            return Some(354);
        }
        354 => {
            return Some(355);
        }
        355 => {
            l.v42 = (l.s2.wrapping_add(1_i64));
            l.v43 = (l.s2.wrapping_add((l.a2 as i64)));
            l.v44 = (l.s2.wrapping_add(1_i64));
            return Some(356);
        }
        356 => {
            return Some(if (l.v44 != l.v43) { 357 } else { 377 });
        }
        357 => {
            l.v47 = (l.v44 as u32);
            return Some(if (((l.v47 as i64) & 128_i64) == 0_i64) { 358 } else { 359 });
        }
        358 => {
            l.v44 = (l.v44 as i64).wrapping_add(1_i64) as i64;
            return Some(366);
        }
        359 => {
            l.v48 = (((l.v47 as i64) & 31_i64) as i32);
            l.v49 = (((l.v44.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v47 as i64) <= 223_i64) { 360 } else { 361 });
        }
        _ => None,
    }
}

// split-helper 10/13 | addr=0xf60ac0 | source=crates/kr-sim/src/world/render_desc.rs:420 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f60ac0_part9(l: &mut LocalsF60AC0, pc: usize) -> Option<usize> {
    match pc {
        360 => {
            l.v44 = (l.v44 as i64).wrapping_add(2_i64);
            l.v47 = (((l.v49 as i64) | ((l.v48 as i64).wrapping_shl((6_i64 as u32)))) as u32);
            return Some(365);
        }
        361 => {
            l.v50 = ((((l.v49 as i64).wrapping_shl((6_i64 as u32))) | ((l.v44.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v47 as i64) < 240_i64) { 362 } else { 363 });
        }
        362 => {
            l.v44 = (l.v44 as i64).wrapping_add(3_i64);
            l.v47 = ((((l.v48 as i64).wrapping_shl((12_i64 as u32))) | (l.v50 as i64)) as u32);
            return Some(364);
        }
        363 => {
            l.v51 = ((l.v44.wrapping_add(3_i64)) as i8);
            l.v44 = (l.v44 as i64).wrapping_add(4_i64);
            l.v47 = (((((l.v48 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v50 as i64).wrapping_shl((6_i64 as u32))) | ((l.v51 as i64) & 63_i64))) as u32);
            return Some(364);
        }
        364 => {
            return Some(365);
        }
        365 => {
            return Some(366);
        }
        366 => {
            l.v45 = ((if ((l.v47 as i64) >= 103_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v46 = ((if (((l.v47 as i64).wrapping_sub(58_i64)) < 4294967286_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v47 as i64) >= 65_i64) { 367 } else { 368 });
        }
        367 => {
            l.v46 = ((if ((l.v47 as i64) >= 71_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(368);
        }
        368 => {
            return Some(if ((l.v47 as i64) < 97_i64) { 369 } else { 370 });
        }
        369 => {
            l.v45 = ((l.v46 as i64) != 0_i64);
            return Some(370);
        }
        370 => {
            return Some(if ((l.v45 as i64) != 0_i64) { 371 } else { 376 });
        }
        371 => {
            return Some(if ((l.a2 as i64) != 0_i64) { 372 } else { 374 });
        }
        372 => {
            return Some(265);
        }
        373 => {
            return Some(374);
        }
        374 => {
            l._ret = 0_i64;
            return None;
        }
        375 => {
            return Some(376);
        }
        376 => {
            return Some(356);
        }
        377 => {
            return Some(if ((l.a2 as i64) == 0_i64) { 378 } else { 380 });
        }
        378 => {
            l._ret = 0_i64;
            return None;
        }
        379 => {
            return Some(380);
        }
        380 => {
            return Some(if ((l.a2 as i64) == 7_i64) { 381 } else { 411 });
        }
        381 => {
            let _ = (0_i64, (if (l.v42 == 43_i64) { 1_i64 } else { 0_i64 }));
            l.v75 = ((l.v42.wrapping_add(0_i64)) as u32);
            l.v76 = (((l.v75 as i64).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v75 as i64) >= 58_i64) { 382 } else { 383 });
        }
        382 => {
            l.v76 = (((((l.v75 as i64).wrapping_sub(65_i64)) & 4294967263_i64).wrapping_add(10_i64)) as u32);
            return Some(383);
        }
        383 => {
            l.v77 = (1_i64 as i8);
            return Some(if ((l.v76 as i64) < 16_i64) { 384 } else { 409 });
        }
        384 => {
            l.v78 = ((l.v42.wrapping_add((0_i64.wrapping_add(1_i64)))) as u32);
            l.v79 = (((l.v78 as i64).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v78 as i64) >= 58_i64) { 385 } else { 386 });
        }
        385 => {
            l.v79 = (((((l.v78 as i64).wrapping_sub(65_i64)) & 4294967263_i64).wrapping_add(10_i64)) as u32);
            return Some(386);
        }
        386 => {
            return Some(if ((l.v79 as i64) <= 15_i64) { 387 } else { 408 });
        }
        387 => {
            l.v80 = ((l.v42.wrapping_add((0_i64.wrapping_add(2_i64)))) as u32);
            l.v81 = (((l.v80 as i64).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v80 as i64) >= 58_i64) { 388 } else { 389 });
        }
        388 => {
            l.v81 = (((((l.v80 as i64).wrapping_sub(65_i64)) & 4294967263_i64).wrapping_add(10_i64)) as u32);
            return Some(389);
        }
        389 => {
            return Some(if ((l.v81 as i64) <= 15_i64) { 390 } else { 407 });
        }
        390 => {
            l.v82 = ((l.v42.wrapping_add((0_i64.wrapping_add(3_i64)))) as u32);
            l.v83 = (((l.v82 as i64).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v82 as i64) >= 58_i64) { 391 } else { 392 });
        }
        391 => {
            l.v83 = (((((l.v82 as i64).wrapping_sub(65_i64)) & 4294967263_i64).wrapping_add(10_i64)) as u32);
            return Some(392);
        }
        392 => {
            return Some(if ((l.v83 as i64) <= 15_i64) { 393 } else { 406 });
        }
        393 => {
            l.v84 = ((l.v42.wrapping_add((0_i64.wrapping_add(4_i64)))) as u32);
            l.v85 = (((l.v84 as i64).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v84 as i64) >= 58_i64) { 394 } else { 395 });
        }
        394 => {
            l.v85 = (((((l.v84 as i64).wrapping_sub(65_i64)) & 4294967263_i64).wrapping_add(10_i64)) as u32);
            return Some(395);
        }
        395 => {
            return Some(if ((l.v85 as i64) <= 15_i64) { 396 } else { 405 });
        }
        396 => {
            return Some(if (l.v42 == 43_i64) { 397 } else { 399 });
        }
        397 => {
            return Some(403);
        }
        398 => {
            return Some(399);
        }
        399 => {
            l.v86 = ((l.v42.wrapping_add((0_i64.wrapping_add(5_i64)))) as u32);
            l.v87 = (((l.v86 as i64).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v86 as i64) >= 58_i64) { 400 } else { 401 });
        }
        _ => None,
    }
}

// split-helper 11/13 | addr=0xf60ac0 | source=crates/kr-sim/src/world/render_desc.rs:420 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f60ac0_part10(l: &mut LocalsF60AC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1c9350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            l.v87 = (((((l.v86 as i64).wrapping_sub(65_i64)) & 4294967263_i64).wrapping_add(10_i64)) as u32);
            return Some(401);
        }
        401 => {
            return Some(if ((l.v87 as i64) <= 15_i64) { 402 } else { 404 });
        }
        402 => {
            return Some(403);
        }
        403 => {
            l.v77 = (0_i64 as i8);
            return Some(404);
        }
        404 => {
            return Some(405);
        }
        405 => {
            return Some(406);
        }
        406 => {
            return Some(407);
        }
        407 => {
            return Some(408);
        }
        408 => {
            return Some(409);
        }
        409 => {
            l._ret = (if (((l.v77 as i64) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 });
            return None;
        }
        410 => {
            return Some(411);
        }
        411 => {
            return Some(if ((l.a2 as i64) != 4_i64) { 412 } else { 414 });
        }
        412 => {
            return Some(265);
        }
        413 => {
            return Some(414);
        }
        414 => {
            let _ = ((l.s1.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.s1.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v170 as i64), 0_i64);
            let _ = sub_1c9350(&[l.s1, 0_i64, 2_i64, 1_i64, 1_i64, (l.a3 as i64), (l.a4 as i64), (l.a5 as i64), (l.a6 as i64), (l.a7 as i64), (l.a8 as i64), (l.a9 as i64), (l.a10 as i64)]);
            return Some(415);
        }
        415 => {
            return Some(if (2_i64 != 0_i64) { 416 } else { 505 });
        }
        416 => {
            l.v88 = (l.v42 as u32);
            return Some(if (((l.v88 as i64) & 128_i64) != 0_i64) { 417 } else { 424 });
        }
        417 => {
            l.v89 = (((l.v88 as i64) & 31_i64) as i32);
            l.v90 = (((l.v42.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v88 as i64) <= 223_i64) { 418 } else { 419 });
        }
        418 => {
            l.v42 = (l.v42 as i64).wrapping_add(2_i64);
            l.v88 = (((l.v90 as i64) | ((l.v89 as i64).wrapping_shl((6_i64 as u32)))) as u32);
            return Some(423);
        }
        419 => {
            l.v91 = ((((l.v90 as i64).wrapping_shl((6_i64 as u32))) | ((l.v42.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v88 as i64) < 240_i64) { 420 } else { 421 });
        }
        420 => {
            l.v42 = (l.v42 as i64).wrapping_add(3_i64);
            l.v88 = ((((l.v89 as i64).wrapping_shl((12_i64 as u32))) | (l.v91 as i64)) as u32);
            return Some(422);
        }
        421 => {
            l.v92 = ((l.v42.wrapping_add(3_i64)) as i8);
            l.v42 = (l.v42 as i64).wrapping_add(4_i64);
            l.v88 = (((((l.v89 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v91 as i64).wrapping_shl((6_i64 as u32))) | ((l.v92 as i64) & 63_i64))) as u32);
            return Some(422);
        }
        422 => {
            return Some(423);
        }
        423 => {
            return Some(425);
        }
        424 => {
            l.v42 = (l.v42 as i64).wrapping_add(1_i64) as i64;
            return Some(425);
        }
        425 => {
            l.v93 = (0_i64.wrapping_add(1_i64));
            return Some(if ((l.v88 as i64) >= 128_i64) { 426 } else { 429 });
        }
        426 => {
            l.v93 = (0_i64.wrapping_add(2_i64));
            return Some(if ((l.v88 as i64) >= 2048_i64) { 427 } else { 428 });
        }
        427 => {
            l.v93 = (4_i64.wrapping_sub((if ((l.v88 as i64) < 0_i64) { 1_i64 } else { 0_i64 })));
            return Some(428);
        }
        428 => {
            return Some(429);
        }
        429 => {
            l.v94 = (l.v170 as i64);
            return Some(if (l.v93 > ((l.s1.wrapping_add(0_i64)).wrapping_sub((l.v170 as i64)))) { 430 } else { 431 });
        }
        430 => {
            let _ = sub_1c9350(&[l.s1, (l.v170 as i64), l.v93, 1_i64, 1_i64, (l.v52 as i64), (l.v53 as i64), (l.v54 as i64), (l.v55 as i64), (l.v56 as i64), (l.v57 as i64), (l.v58 as i64), (l.v59 as i64)]);
            return Some(431);
        }
        431 => {
            l.v95 = (l.s1.wrapping_add(1_i64));
            return Some(if ((l.v88 as i64) >= 128_i64) { 432 } else { 439 });
        }
        432 => {
            l.v96 = ((((l.v88 as i64) & 63_i64) | 128_i64) as i8);
            l.v97 = (((l.v88 as i64).wrapping_shr((6_i64 as u32))) as u32);
            return Some(if ((l.v88 as i64) >= 2048_i64) { 433 } else { 437 });
        }
        433 => {
            l.v98 = ((((l.v97 as i64) & 63_i64) | 128_i64) as i8);
            l.v99 = (((l.v88 as i64).wrapping_shr((12_i64 as u32))) as u32);
            return Some(if ((l.v88 as i64) > 65535_i64) { 434 } else { 435 });
        }
        434 => {
            let _ = (((l.s1.wrapping_add(1_i64)).wrapping_add(l.v94)), (((l.v88 as i64).wrapping_shr((18_i64 as u32))) | 240_i64));
            let _ = ((l.v95.wrapping_add((l.v94.wrapping_add(1_i64)))), (((l.v99 as i64) & 63_i64) | 128_i64));
            let _ = ((l.v95.wrapping_add((l.v94.wrapping_add(2_i64)))), (l.v98 as i64));
            let _ = ((l.v95.wrapping_add((l.v94.wrapping_add(3_i64)))), (l.v96 as i64));
            return Some(436);
        }
        435 => {
            let _ = (((l.s1.wrapping_add(1_i64)).wrapping_add(l.v94)), ((l.v99 as i64) | 224_i64));
            let _ = ((l.v95.wrapping_add((l.v94.wrapping_add(1_i64)))), (l.v98 as i64));
            let _ = ((l.v95.wrapping_add((l.v94.wrapping_add(2_i64)))), (l.v96 as i64));
            return Some(436);
        }
        436 => {
            return Some(438);
        }
        437 => {
            let _ = (((l.s1.wrapping_add(1_i64)).wrapping_add(l.v94)), ((l.v97 as i64) | 192_i64));
            let _ = ((l.v95.wrapping_add((l.v94.wrapping_add(1_i64)))), (l.v96 as i64));
            return Some(438);
        }
        438 => {
            return Some(440);
        }
        439 => {
            let _ = (((l.s1.wrapping_add(1_i64)).wrapping_add(l.v94)), (l.v88 as i64));
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/13 | addr=0xf60ac0 | source=crates/kr-sim/src/world/render_desc.rs:420 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f60ac0_part11(l: &mut LocalsF60AC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1c9350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            l.v100 = (l.v93.wrapping_add(l.v94));
            let _ = ((l.v170 as i64), l.v100);
            l.v101 = (1_i64 as u64);
            return Some(if ((l.v88 as i64) >= 128_i64) { 441 } else { 444 });
        }
        441 => {
            l.v101 = (2_i64 as u64);
            return Some(if ((l.v88 as i64) >= 2048_i64) { 442 } else { 443 });
        }
        442 => {
            l.v101 = ((4_i64.wrapping_sub((if ((l.v88 as i64) < 0_i64) { 1_i64 } else { 0_i64 }))) as u64);
            return Some(443);
        }
        443 => {
            return Some(444);
        }
        444 => {
            return Some(if ((l.v101 as i64) > ((l.s1.wrapping_add(0_i64)).wrapping_sub(l.v100))) { 445 } else { 449 });
        }
        445 => {
            let _ = sub_1c9350(&[l.s1, l.v100, (l.v101 as i64), 1_i64, 1_i64, (l.v52 as i64), (l.v53 as i64), (l.v54 as i64), (l.v55 as i64), (l.v56 as i64), (l.v57 as i64), (l.v58 as i64), (l.v59 as i64)]);
            l.v95 = (l.s1.wrapping_add(1_i64));
            return Some(if ((l.v88 as i64) >= 128_i64) { 446 } else { 448 });
        }
        446 => {
            return Some(451);
        }
        447 => {
            return Some(448);
        }
        448 => {
            return Some(503);
        }
        449 => {
            return Some(if ((l.v88 as i64) >= 128_i64) { 450 } else { 502 });
        }
        450 => {
            return Some(451);
        }
        451 => {
            l.v102 = ((((l.v88 as i64) & 63_i64) | 128_i64) as i8);
            l.v103 = (((l.v88 as i64).wrapping_shr((6_i64 as u32))) as u64);
            return Some(if ((l.v88 as i64) >= 2048_i64) { 452 } else { 456 });
        }
        452 => {
            l.v104 = ((((l.v103 as i64) & 63_i64) | 128_i64) as i8);
            l.v105 = (((l.v88 as i64).wrapping_shr((12_i64 as u32))) as u64);
            return Some(if ((l.v88 as i64) >= 0_i64) { 453 } else { 454 });
        }
        453 => {
            let _ = ((l.v100.wrapping_add(l.v95)), (((l.v88 as i64).wrapping_shr((18_i64 as u32))) | 240_i64));
            let _ = ((l.v100.wrapping_add((l.v95.wrapping_add(1_i64)))), (((l.v105 as i64) & 63_i64) | 128_i64));
            let _ = ((l.v100.wrapping_add((l.v95.wrapping_add(2_i64)))), (l.v104 as i64));
            let _ = ((l.v100.wrapping_add((l.v95.wrapping_add(3_i64)))), (l.v102 as i64));
            return Some(455);
        }
        454 => {
            let _ = ((l.v100.wrapping_add(l.v95)), ((l.v105 as i64) | 224_i64));
            let _ = ((l.v100.wrapping_add((l.v95.wrapping_add(1_i64)))), (l.v104 as i64));
            let _ = ((l.v100.wrapping_add((l.v95.wrapping_add(2_i64)))), (l.v102 as i64));
            return Some(455);
        }
        455 => {
            return Some(457);
        }
        456 => {
            let _ = ((l.v100.wrapping_add(l.v95)), ((l.v103 as i64) | 192_i64));
            let _ = ((l.v100.wrapping_add((l.v95.wrapping_add(1_i64)))), (l.v102 as i64));
            return Some(457);
        }
        457 => {
            return Some(458);
        }
        458 => {
            let _ = ((l.v170 as i64), (l.v100.wrapping_add((l.v101 as i64))));
            return Some(if (l.v42 != l.v43) { 459 } else { 461 });
        }
        459 => {
            return Some(415);
        }
        460 => {
            return Some(461);
        }
        461 => {
            let _ = (0_i64, (if (l.v95 == 43_i64) { 1_i64 } else { 0_i64 }));
            l.v107 = ((l.v100.wrapping_add(((l.v101 as i64).wrapping_sub(0_i64)))) as u64);
            l.v108 = (l.v95.wrapping_add(0_i64));
            l.v109 = ((l.v100.wrapping_add(((l.v101 as i64).wrapping_sub((if (l.v95 == 43_i64) { 1_i64 } else { 0_i64 }))))).wrapping_neg());
            return Some(if ((l.v107 as i64) >= 9_i64) { 462 } else { 484 });
        }
        462 => {
            l.v115 = (0_i64 as u32);
            l.v116 = 0_i64;
            return Some(463);
        }
        463 => {
            return Some(if true { 464 } else { 480 });
        }
        464 => {
            l.v117 = ((l.v108.wrapping_add(l.v116)) as i32);
            l.v118 = (((l.v117 as i64).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v115 as i64) > 268435455_i64) { 465 } else { 467 });
        }
        465 => {
            return Some(480);
        }
        466 => {
            return Some(467);
        }
        467 => {
            return Some(if ((l.v117 as i64) >= 58_i64) { 468 } else { 469 });
        }
        468 => {
            l.v118 = (((((l.v117 as i64).wrapping_sub(65_i64)) & 4294967263_i64).wrapping_add(10_i64)) as u32);
            return Some(469);
        }
        469 => {
            return Some(if ((l.v118 as i64) >= 16_i64) { 470 } else { 472 });
        }
        470 => {
            return Some(496);
        }
        471 => {
            return Some(472);
        }
        472 => {
            l.v116 = (l.v116 as i64).wrapping_add(1_i64) as i64;
            l.v115 = (((16_i64.wrapping_mul((l.v115 as i64))) | (l.v118 as i64)) as u32);
            return Some(if ((l.v116.wrapping_add(l.v109)) == 0_i64) { 473 } else { 479 });
        }
        473 => {
            return Some(474);
        }
        474 => {
            l.v77 = (0_i64 as i8);
            return Some(if ((l.s1.wrapping_add(0_i64)) != 0_i64) { 475 } else { 477 });
        }
        475 => {
            return Some(498);
        }
        476 => {
            return Some(477);
        }
        477 => {
            l._ret = (if (((l.v77 as i64) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 });
            return None;
        }
        478 => {
            return Some(479);
        }
        479 => {
            return Some(463);
        }
        _ => None,
    }
}

// split-helper 13/13 | addr=0xf60ac0 | source=crates/kr-sim/src/world/render_desc.rs:420 | blocks=480..507
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f60ac0_part12(l: &mut LocalsF60AC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            l.v77 = (1_i64 as i8);
            return Some(if ((l.s1.wrapping_add(0_i64)) != 0_i64) { 481 } else { 483 });
        }
        481 => {
            return Some(498);
        }
        482 => {
            return Some(483);
        }
        483 => {
            return Some(500);
        }
        484 => {
            l.v110 = (0_i64 as i32);
            l.v111 = 0_i64;
            return Some(485);
        }
        485 => {
            return Some(if true { 486 } else { 495 });
        }
        486 => {
            l.v112 = ((l.v108.wrapping_add(l.v111)) as u32);
            l.v113 = (((l.v112 as i64).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v112 as i64) >= 58_i64) { 487 } else { 488 });
        }
        487 => {
            l.v113 = (((((l.v112 as i64).wrapping_sub(65_i64)) & 4294967263_i64).wrapping_add(10_i64)) as u32);
            return Some(488);
        }
        488 => {
            return Some(if ((l.v113 as i64) > 15_i64) { 489 } else { 491 });
        }
        489 => {
            return Some(495);
        }
        490 => {
            return Some(491);
        }
        491 => {
            l.v110 = (((l.v113 as i64) | (16_i64.wrapping_mul((l.v110 as i64)))) as i32);
            return Some(if ((0_i64.wrapping_add(l.v109)) == 0_i64) { 492 } else { 494 });
        }
        492 => {
            return Some(474);
        }
        493 => {
            return Some(494);
        }
        494 => {
            return Some(485);
        }
        495 => {
            return Some(496);
        }
        496 => {
            l.v77 = (1_i64 as i8);
            return Some(if ((l.s1.wrapping_add(0_i64)) != 0_i64) { 497 } else { 499 });
        }
        497 => {
            return Some(498);
        }
        498 => {
            let _ = free(&[l.v95]);
            return Some(499);
        }
        499 => {
            return Some(500);
        }
        500 => {
            l._ret = (if (((l.v77 as i64) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 });
            return None;
        }
        501 => {
            return Some(502);
        }
        502 => {
            return Some(503);
        }
        503 => {
            return Some(505);
        }
        504 => {
            return Some(415);
        }
        505 => {
            let _ = ((l.v100.wrapping_add(l.v95)), (l.v88 as i64));
            return Some(458);
        }
        506 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xf60ac0 | size=9968B | source=crates/kr-sim/src/world/render_desc.rs:420
// attributed_module=kr_sim::world::render_desc | attr_crate=kr-sim | attr_source=crates/kr-sim/src/world/render_desc.rs:415 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f60ac0(mut s2: i64, mut a2: u64, mut a3: f64, mut a4: f64, mut a5: f64, mut a6: f64, mut a7: f64, mut a8: f64, mut a9: f64, mut a10: f64) -> i64 {
    let mut l = LocalsF60AC0 {
        a10,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        a9,
        dest: 0_i64,
        desta: 0.0_f64,
        destb: 0.0_f64,
        destc: 0_i64,
        i: 0_i64,
        j: 0_i64,
        ptr: 0_i64,
        ptra: 0.0_f64,
        ptrb: 0.0_f64,
        s1: 0_i64,
        s2,
        v100: 0_i64,
        v101: 0_u64,
        v102: 0_i8,
        v103: 0_u64,
        v104: 0_i8,
        v105: 0_u64,
        v107: 0_u64,
        v108: 0_i64,
        v109: 0_i64,
        v110: 0_i32,
        v111: 0_i64,
        v112: 0_u32,
        v113: 0_u32,
        v114: 0_i64,
        v115: 0_u32,
        v116: 0_i64,
        v117: 0_i32,
        v118: 0_u32,
        v119: 0_i64,
        v12: 0_i32,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i32,
        v126: 0_i32,
        v127: 0_i32,
        v128: 0_i32,
        v129: 0_u8,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i32,
        v135: 0_i32,
        v136: 0_i32,
        v137: 0_i32,
        v138: 0_u8,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i32,
        v143: 0_i32,
        v144: 0_i32,
        v145: 0_i32,
        v146: 0_u8,
        v147: 0_i64,
        v148: 0_u64,
        v149: 0.0_f64,
        v15: 0_i64,
        v150: 0_i8,
        v151: 0_i8,
        v152: 0_i128,
        v153: 0_i8,
        v154: 0_i128,
        v16: 0_i32,
        v163: 0_i8,
        v164: 0.0_f64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0.0_f64,
        v168: 0.0_f64,
        v17: 0_i32,
        v170: 0_i128,
        v171: 0_i128,
        v172: 0_i128,
        v173: 0_i64,
        v174: 0.0_f64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i128,
        v179: 0_i128,
        v18: 0_i64,
        v180: 0_i128,
        v181: 0_i128,
        v182: 0_i64,
        v19: 0_u64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v24: 0_u64,
        v25: 0_u64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_u64,
        v29: 0_u64,
        v30: 0_i8,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: false,
        v46: false,
        v47: 0_u32,
        v48: 0_i32,
        v49: 0_i32,
        v50: 0_i32,
        v51: 0_i8,
        v52: 0.0_f64,
        v53: 0.0_f64,
        v54: 0.0_f64,
        v55: 0.0_f64,
        v56: 0.0_f64,
        v57: 0.0_f64,
        v58: 0.0_f64,
        v59: 0.0_f64,
        v60: 0_i64,
        v61: 0_u32,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0.0_f64,
        v65: 0.0_f64,
        v66: 0.0_f64,
        v67: 0.0_f64,
        v68: 0.0_f64,
        v69: 0.0_f64,
        v70: 0.0_f64,
        v71: 0.0_f64,
        v72: 0_i64,
        v73: 0_i64,
        v75: 0_u32,
        v76: 0_u32,
        v77: 0_i8,
        v78: 0_u32,
        v79: 0_u32,
        v80: 0_u32,
        v81: 0_u32,
        v82: 0_u32,
        v83: 0_u32,
        v84: 0_u32,
        v85: 0_u32,
        v86: 0_u32,
        v87: 0_u32,
        v88: 0_u32,
        v89: 0_i32,
        v90: 0_i32,
        v91: 0_i32,
        v92: 0_i8,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i8,
        v97: 0_u32,
        v98: 0_i8,
        v99: 0_u32,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_f60ac0_part0(&mut l, _pc),
            1 => sub_f60ac0_part1(&mut l, _pc),
            2 => sub_f60ac0_part2(&mut l, _pc),
            3 => sub_f60ac0_part3(&mut l, _pc),
            4 => sub_f60ac0_part4(&mut l, _pc),
            5 => sub_f60ac0_part5(&mut l, _pc),
            6 => sub_f60ac0_part6(&mut l, _pc),
            7 => sub_f60ac0_part7(&mut l, _pc),
            8 => sub_f60ac0_part8(&mut l, _pc),
            9 => sub_f60ac0_part9(&mut l, _pc),
            10 => sub_f60ac0_part10(&mut l, _pc),
            11 => sub_f60ac0_part11(&mut l, _pc),
            12 => sub_f60ac0_part12(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xf631b0 | source=crates/kr-sim/src/world/render_desc.rs:? | blocks=181 | chunks=5
#[allow(dead_code)]
struct LocalsF631B0 {
    a1: i64,
    i: i64,
    si128: i128,
    v11: u64,
    v12: u64,
    v14: u64,
    v15: u64,
    v16: i128,
    v17: i128,
    v18: u64,
    v19: i64,
    v2: u64,
    v20: u64,
    v21: u64,
    v22: i32,
    v23: i32,
    v24: u64,
    v25: u64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: u64,
    v30: i64,
    v31: i64,
    v32: u32,
    v33: i32,
    v34: i32,
    v35: i32,
    v36: u32,
    v37: i8,
    v38: i64,
    v39: u32,
    v4: u64,
    v40: i8,
    v41: i8,
    v42: i32,
    v43: i32,
    v44: u32,
    v45: i8,
    v46: u64,
    v47: i64,
    v48: u64,
    v49: i64,
    v5: u64,
    v50: i64,
    v6: i64,
    v7: u64,
    v8: u8,
    v9: i128,
    _ret: i64,
}

// split-helper 1/5 | addr=0xf631b0 | source=crates/kr-sim/src/world/render_desc.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f631b0_part0(l: &mut LocalsF631B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            return Some(if ((l.a1.wrapping_add(65_i64)) != 0_i64) { 1 } else { 3 });
        }
        1 => {
            l._ret = 0_i64;
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v2 = ((l.a1.wrapping_add(2_i64)) as u64);
            l.v3 = ((l.a1.wrapping_add(3_i64)) as u64);
            l.v4 = ((l.a1.wrapping_add(5_i64)) as u64);
            l.v5 = ((l.a1.wrapping_add(4_i64)) as u64);
            return Some(if (((l.v4 as i64) > (l.v3 as i64)) || ((l.v4 as i64) < (l.v5 as i64))) { 4 } else { 6 });
        }
        4 => {
            return Some(58);
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v6 = (l.a1.wrapping_add(6_i64));
            l.v7 = ((l.a1.wrapping_add(56_i64)) as u64);
            l.v8 = ((l.a1.wrapping_add(((l.v7 as i64).wrapping_add(47_i64)))) as u8);
            l.v9 = (_mm_shuffle_epi32(&[(72340172838076673_i64.wrapping_mul((l.v8 as i64))), 68_i64]) as i128);
            l.si128 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(7);
        }
        7 => {
            return Some(if true { 8 } else { 30 });
        }
        8 => {
            l.v11 = (((l.v4 as i64).wrapping_sub((l.v5 as i64))) as u64);
            l.v12 = (((l.v2 as i64).wrapping_add((l.v5 as i64))) as u64);
            return Some(if (((l.v4 as i64).wrapping_sub((l.v5 as i64))) > 15_i64) { 9 } else { 11 });
        }
        9 => {
            return Some(30);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(if ((l.v4 as i64) == (l.v5 as i64)) { 12 } else { 14 });
        }
        12 => {
            return Some(57);
        }
        13 => {
            return Some(14);
        }
        14 => {
            l.i = 0_i64;
            return Some(15);
        }
        15 => {
            return Some(if (((l.v12 as i64).wrapping_add(l.i)) != (l.v8 as i64)) { 16 } else { 20 });
        }
        16 => {
            return Some(if ((l.v11 as i64) == 0_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(57);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(15);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v5 = ((l.v5 as i64).wrapping_add((l.i.wrapping_add(1_i64))) as u64);
            let _ = ((l.a1.wrapping_add(4_i64)), (l.v5 as i64));
            l.v20 = (((l.v5 as i64).wrapping_sub((l.v7 as i64))) as u64);
            return Some(if (((l.v5 as i64) >= (l.v7 as i64)) && ((l.v5 as i64) <= (l.v3 as i64))) { 22 } else { 26 });
        }
        22 => {
            l.v49 = l.a1;
            l.v48 = ((l.v2 as i64) as u64);
            l.v47 = l.v6;
            l.v46 = ((l.v7 as i64) as u64);
            l.v21 = ((l.v3 as i64) as u64);
            l.v50 = (l.v9 as i64);
            l.v22 = (bcmp(&[((l.v2 as i64).wrapping_add((l.v20 as i64))), l.v6, (l.v7 as i64)]) as i32);
            l.si128 = (_mm_load_si128(&[0_i64]) as i128);
            l.v9 = (_mm_load_si128(&[l.v50]) as i128);
            l.v3 = ((l.v21 as i64) as u64);
            l.v7 = ((l.v46 as i64) as u64);
            l.v6 = l.v47;
            l.a1 = l.v49;
            l.v23 = ((l.v22 as i64) as i32);
            l.v2 = ((l.v48 as i64) as u64);
            return Some(if ((l.v23 as i64) == 0_i64) { 23 } else { 25 });
        }
        23 => {
            l.v24 = (l.v49 as u64);
            l.v25 = (((l.v20 as i64).wrapping_sub(l.v49)) as u64);
            let _ = (l.v49, (l.v5 as i64));
            return Some(62);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(if ((l.v4 as i64) < (l.v5 as i64)) { 27 } else { 29 });
        }
        27 => {
            return Some(58);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(7);
        }
        30 => {
            l.v14 = (((((l.v12 as i64).wrapping_add(7_i64)) & -8_i64).wrapping_sub((l.v12 as i64))) as u64);
            return Some(if ((l.v14 as i64) == 0_i64) { 31 } else { 33 });
        }
        31 => {
            l.v15 = (((l.v11 as i64).wrapping_sub(16_i64)) as u64);
            l.v14 = (0_i64 as u64);
            return Some(43);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.i = 0_i64;
            return Some(34);
        }
        34 => {
            return Some(if (l.i != (l.v14 as i64)) { 35 } else { 40 });
        }
        35 => {
            return Some(if (((l.v12 as i64).wrapping_add(l.i)) == (l.v8 as i64)) { 37 } else { 39 });
        }
        36 => {
            l.i = (l.i as i64).wrapping_add(1_i64) as i64;
            return Some(34);
        }
        37 => {
            return Some(21);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(34);
        }
        _ => None,
    }
}

// split-helper 2/5 | addr=0xf631b0 | source=crates/kr-sim/src/world/render_desc.rs:? | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f631b0_part1(l: &mut LocalsF631B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_xor_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v15 = (((l.v11 as i64).wrapping_sub(16_i64)) as u64);
            return Some(41);
        }
        41 => {
            return Some(if ((l.v14 as i64) <= (l.v15 as i64)) { 42 } else { 47 });
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v16 = (_mm_xor_si128(&[_mm_loadu_si128(&[((l.v12 as i64).wrapping_add((l.v14 as i64)))]), (l.v9 as i64)]) as i128);
            l.v17 = (_mm_or_si128(&[_mm_sub_epi64(&[(l.si128 as i64), (l.v16 as i64)]), (l.v16 as i64)]) as i128);
            return Some(if ((((l.v17 as i64).wrapping_add(0_i64)) & (-9187201950435737472_i64 & (_mm_shuffle_epi32(&[(l.v17 as i64), 238_i64]).wrapping_add(0_i64)))) != -9187201950435737472_i64) { 44 } else { 46 });
        }
        44 => {
            return Some(47);
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v14 = ((l.v14 as i64).wrapping_add(16_i64) as u64);
            return Some(41);
        }
        47 => {
            return Some(if ((l.v11 as i64) != (l.v14 as i64)) { 48 } else { 56 });
        }
        48 => {
            l.v18 = (((l.v14 as i64).wrapping_add((l.v12 as i64))) as u64);
            l.v19 = 0_i64;
            return Some(49);
        }
        49 => {
            return Some(if (((l.v18 as i64).wrapping_add(l.v19)) != (l.v8 as i64)) { 50 } else { 54 });
        }
        50 => {
            return Some(if (((l.v4 as i64).wrapping_sub(((l.v14 as i64).wrapping_sub((l.v5 as i64))))) == 0_i64) { 51 } else { 53 });
        }
        51 => {
            return Some(57);
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(49);
        }
        54 => {
            l.i = ((l.v14 as i64).wrapping_add(l.v19));
            return Some(21);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(57);
        }
        57 => {
            let _ = ((l.a1.wrapping_add(4_i64)), (l.v4 as i64));
            return Some(58);
        }
        58 => {
            let _ = ((l.a1.wrapping_add(65_i64)), 1_i64);
            l.v24 = (l.a1 as u64);
            l.v25 = (((l.a1.wrapping_add(1_i64)).wrapping_sub(l.a1)) as u64);
            return Some(if (((l.a1.wrapping_add(64_i64)) | (if ((l.a1.wrapping_add(1_i64)) != l.a1) { 1_i64 } else { 0_i64 })) != 1_i64) { 59 } else { 61 });
        }
        59 => {
            l._ret = 0_i64;
            return None;
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v26 = ((l.v24 as i64).wrapping_add((l.v2 as i64)));
            l.v27 = (l.v26.wrapping_add((l.v25 as i64)));
            return Some(if ((l.v25 as i64) != 0_i64) { 63 } else { 119 });
        }
        63 => {
            l.v28 = 0_i64;
            l.v29 = l.v26;
            return Some(64);
        }
        64 => {
            return Some(if true { 65 } else { 118 });
        }
        65 => {
            l.v30 = l.v29;
            l.v31 = l.v28;
            l.v32 = (l.v29 as u32);
            return Some(if (((l.v32 as i64) & 128_i64) != 0_i64) { 66 } else { 73 });
        }
        66 => {
            l.v33 = (((l.v32 as i64) & 31_i64) as i32);
            l.v34 = (((l.v29.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v32 as i64) <= 223_i64) { 67 } else { 68 });
        }
        67 => {
            l.v29 = (l.v29 as i64).wrapping_add(2_i64);
            l.v32 = (((l.v34 as i64) | ((l.v33 as i64).wrapping_shl((6_i64 as u32)))) as u32);
            return Some(72);
        }
        68 => {
            l.v35 = ((((l.v34 as i64).wrapping_shl((6_i64 as u32))) | ((l.v29.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v32 as i64) < 240_i64) { 69 } else { 70 });
        }
        69 => {
            l.v29 = (l.v29 as i64).wrapping_add(3_i64);
            l.v32 = ((((l.v33 as i64).wrapping_shl((12_i64 as u32))) | (l.v35 as i64)) as u32);
            return Some(71);
        }
        70 => {
            l.v29 = (l.v29 as i64).wrapping_add(4_i64);
            l.v32 = (((((l.v32 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v35 as i64).wrapping_shl((6_i64 as u32))) | ((l.v30.wrapping_add(3_i64)) & 63_i64))) as u32);
            return Some(71);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(74);
        }
        73 => {
            l.v29 = (l.v29 as i64).wrapping_add(1_i64) as i64;
            return Some(74);
        }
        74 => {
            l.v28 = (l.v31.wrapping_add((l.v29.wrapping_sub(l.v30))));
            return Some(if ((((l.v32 as i64).wrapping_sub(9_i64)) >= 5_i64) && ((l.v32 as i64) != 32_i64)) { 75 } else { 113 });
        }
        75 => {
            return Some(if ((l.v32 as i64) < 133_i64) { 76 } else { 78 });
        }
        76 => {
            return Some(120);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v36 = (((l.v32 as i64).wrapping_shr((8_i64 as u32))) as u32);
            return Some(if (((l.v32 as i64).wrapping_shr((8_i64 as u32))) > 31_i64) { 79 } else { 99 });
        }
        79 => {
            return Some(if ((l.v36 as i64) == 32_i64) { 80 } else { 87 });
        }
        _ => None,
    }
}

// split-helper 3/5 | addr=0xf631b0 | source=crates/kr-sim/src/world/render_desc.rs:? | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f631b0_part2(l: &mut LocalsF631B0, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            l.v37 = (((0_i64.wrapping_add((l.v32 as i64))).wrapping_shr((1_i64 as u32))) as i8);
            return Some(if ((l.v32 as i64) != 65279_i64) { 81 } else { 86 });
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(if (((l.v37 as i64) & 1_i64) == 0_i64) { 83 } else { 85 });
        }
        83 => {
            return Some(120);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(86);
        }
        86 => {
            return Some(98);
        }
        87 => {
            return Some(if ((l.v36 as i64) != 48_i64) { 88 } else { 94 });
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(if ((l.v32 as i64) != 65279_i64) { 90 } else { 92 });
        }
        90 => {
            return Some(120);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(114);
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v37 = ((if ((l.v32 as i64) == 12288_i64) { 1_i64 } else { 0_i64 }) as i8);
            return Some(if ((l.v32 as i64) != 65279_i64) { 95 } else { 97 });
        }
        95 => {
            return Some(82);
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(112);
        }
        99 => {
            return Some(if ((l.v36 as i64) != 0_i64) { 100 } else { 107 });
        }
        100 => {
            return Some(if ((l.v36 as i64) != 22_i64) { 101 } else { 103 });
        }
        101 => {
            return Some(89);
        }
        102 => {
            return Some(103);
        }
        103 => {
            l.v37 = ((if ((l.v32 as i64) == 5760_i64) { 1_i64 } else { 0_i64 }) as i8);
            return Some(if ((l.v32 as i64) != 65279_i64) { 104 } else { 106 });
        }
        104 => {
            return Some(82);
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(111);
        }
        107 => {
            l.v37 = ((0_i64.wrapping_add((l.v32 as i64))) as i8);
            return Some(if ((l.v32 as i64) != 65279_i64) { 108 } else { 110 });
        }
        108 => {
            return Some(82);
        }
        109 => {
            return Some(110);
        }
        110 => {
            return Some(111);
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
            return Some(if (l.v29 == l.v27) { 115 } else { 117 });
        }
        115 => {
            l.v31 = 0_i64;
            l._ret = (l.v26.wrapping_add(l.v31));
            return None;
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(64);
        }
        118 => {
            return Some(119);
        }
        119 => {
            l.v29 = l.v26;
            l.v31 = 0_i64;
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/5 | addr=0xf631b0 | source=crates/kr-sim/src/world/render_desc.rs:? | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f631b0_part3(l: &mut LocalsF631B0, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            return Some(if (l.v29 != l.v27) { 122 } else { 179 });
        }
        122 => {
            l.v38 = l.v27;
            l.v39 = ((l.v27.wrapping_sub(1_i64)) as u32);
            return Some(if (((l.v39 as i64) & 2147483648_i64) != 0_i64) { 123 } else { 133 });
        }
        123 => {
            l.v40 = ((l.v27.wrapping_sub(2_i64)) as i8);
            return Some(if ((l.v40 as i64) >= -64_i64) { 124 } else { 125 });
        }
        124 => {
            l.v27 = (l.v27 as i64).wrapping_sub(2_i64);
            l.v43 = (((l.v40 as i64) & 31_i64) as i32);
            return Some(129);
        }
        125 => {
            l.v41 = ((l.v27.wrapping_sub(3_i64)) as i8);
            return Some(if ((l.v41 as i64) >= -64_i64) { 126 } else { 127 });
        }
        126 => {
            l.v27 = (l.v27 as i64).wrapping_sub(3_i64);
            l.v42 = (((l.v41 as i64) & 15_i64) as i32);
            return Some(128);
        }
        127 => {
            l.v27 = (l.v27 as i64).wrapping_sub(4_i64);
            l.v42 = (((((l.v38.wrapping_sub(4_i64)) & 7_i64).wrapping_shl((6_i64 as u32))) | ((l.v41 as i64) & 63_i64)) as i32);
            return Some(128);
        }
        128 => {
            l.v43 = ((((l.v42 as i64).wrapping_shl((6_i64 as u32))) | ((l.v40 as i64) & 63_i64)) as i32);
            return Some(129);
        }
        129 => {
            l.v39 = ((((l.v43 as i64).wrapping_shl((6_i64 as u32))) | ((l.v39 as i64) & 63_i64)) as u32);
            return Some(if (((l.v39 as i64).wrapping_sub(9_i64)) < 5_i64) { 130 } else { 132 });
        }
        130 => {
            return Some(121);
        }
        131 => {
            return Some(132);
        }
        132 => {
            return Some(137);
        }
        133 => {
            l.v27 = (l.v27 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (((l.v39 as i64).wrapping_sub(9_i64)) < 5_i64) { 134 } else { 136 });
        }
        134 => {
            return Some(121);
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(137);
        }
        137 => {
            return Some(if ((l.v39 as i64) == 32_i64) { 138 } else { 140 });
        }
        138 => {
            return Some(121);
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(if ((l.v39 as i64) < 133_i64) { 141 } else { 143 });
        }
        141 => {
            l._ret = (l.v26.wrapping_add(l.v31));
            return None;
        }
        142 => {
            return Some(143);
        }
        143 => {
            l.v44 = (((l.v39 as i64).wrapping_shr((8_i64 as u32))) as u32);
            return Some(if (((l.v39 as i64).wrapping_shr((8_i64 as u32))) > 31_i64) { 144 } else { 161 });
        }
        144 => {
            return Some(if ((l.v44 as i64) == 32_i64) { 145 } else { 150 });
        }
        145 => {
            l.v45 = (((0_i64.wrapping_add((l.v39 as i64))).wrapping_shr((1_i64 as u32))) as i8);
            return Some(if ((l.v39 as i64) == 65279_i64) { 146 } else { 148 });
        }
        146 => {
            return Some(121);
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(166);
        }
        149 => {
            return Some(150);
        }
        150 => {
            return Some(if ((l.v44 as i64) != 48_i64) { 151 } else { 157 });
        }
        151 => {
            return Some(152);
        }
        152 => {
            return Some(if ((l.v39 as i64) != 65279_i64) { 153 } else { 155 });
        }
        153 => {
            l._ret = (l.v26.wrapping_add(l.v31));
            return None;
        }
        154 => {
            return Some(155);
        }
        155 => {
            return Some(121);
        }
        156 => {
            return Some(157);
        }
        157 => {
            l.v45 = ((if ((l.v39 as i64) == 12288_i64) { 1_i64 } else { 0_i64 }) as i8);
            return Some(if ((l.v39 as i64) != 65279_i64) { 158 } else { 160 });
        }
        158 => {
            return Some(166);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/5 | addr=0xf631b0 | source=crates/kr-sim/src/world/render_desc.rs:? | blocks=160..181
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f631b0_part4(l: &mut LocalsF631B0, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(178);
        }
        161 => {
            return Some(if ((l.v44 as i64) == 0_i64) { 162 } else { 171 });
        }
        162 => {
            l.v45 = ((0_i64.wrapping_add((l.v39 as i64))) as i8);
            return Some(if ((l.v39 as i64) == 65279_i64) { 163 } else { 165 });
        }
        163 => {
            return Some(121);
        }
        164 => {
            return Some(165);
        }
        165 => {
            return Some(166);
        }
        166 => {
            return Some(if (((l.v45 as i64) & 1_i64) == 0_i64) { 167 } else { 169 });
        }
        167 => {
            l._ret = (l.v26.wrapping_add(l.v31));
            return None;
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(121);
        }
        170 => {
            return Some(171);
        }
        171 => {
            return Some(if ((l.v44 as i64) != 22_i64) { 172 } else { 174 });
        }
        172 => {
            return Some(152);
        }
        173 => {
            return Some(174);
        }
        174 => {
            l.v45 = ((if ((l.v39 as i64) == 5760_i64) { 1_i64 } else { 0_i64 }) as i8);
            return Some(if ((l.v39 as i64) != 65279_i64) { 175 } else { 177 });
        }
        175 => {
            return Some(166);
        }
        176 => {
            return Some(177);
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(121);
        }
        179 => {
            l._ret = (l.v26.wrapping_add(l.v31));
            return None;
        }
        180 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xf631b0 | size=1353B | source=crates/kr-sim/src/world/render_desc.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f631b0(mut a1: i64) -> i64 {
    let mut l = LocalsF631B0 {
        a1,
        i: 0_i64,
        si128: 0_i128,
        v11: 0_u64,
        v12: 0_u64,
        v14: 0_u64,
        v15: 0_u64,
        v16: 0_i128,
        v17: 0_i128,
        v18: 0_u64,
        v19: 0_i64,
        v2: 0_u64,
        v20: 0_u64,
        v21: 0_u64,
        v22: 0_i32,
        v23: 0_i32,
        v24: 0_u64,
        v25: 0_u64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_u64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_u32,
        v33: 0_i32,
        v34: 0_i32,
        v35: 0_i32,
        v36: 0_u32,
        v37: 0_i8,
        v38: 0_i64,
        v39: 0_u32,
        v4: 0_u64,
        v40: 0_i8,
        v41: 0_i8,
        v42: 0_i32,
        v43: 0_i32,
        v44: 0_u32,
        v45: 0_i8,
        v46: 0_u64,
        v47: 0_i64,
        v48: 0_u64,
        v49: 0_i64,
        v5: 0_u64,
        v50: 0_i64,
        v6: 0_i64,
        v7: 0_u64,
        v8: 0_u8,
        v9: 0_i128,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_f631b0_part0(&mut l, _pc),
            1 => sub_f631b0_part1(&mut l, _pc),
            2 => sub_f631b0_part2(&mut l, _pc),
            3 => sub_f631b0_part3(&mut l, _pc),
            4 => sub_f631b0_part4(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
