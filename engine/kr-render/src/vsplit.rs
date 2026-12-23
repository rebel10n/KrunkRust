// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-render/src/vsplit.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0xcc0330 | source=crates/kr-render/src/vsplit.rs:114 | blocks=74 | chunks=2
#[allow(dead_code)]
struct LocalsCC0330 {
    a1: i64,
    a2: i64,
    a3: u64,
    a4: i64,
    a5: i64,
    mem: Vec<u8>,
    mem2: Vec<u8>,
    mem3: Vec<u8>,
    result: i64,
    size: i64,
    size2: i64,
    size3: i64,
    v1: i64,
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
    v23: i128,
    v24: i64,
    v25: i64,
    v26: i64,
    v3: i64,
    v4: i64,
    v5: i64,
    v6: i64,
    v7: i64,
    v8: i64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/2 | addr=0xcc0330 | source=crates/kr-render/src/vsplit.rs:114 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc0330_part0(l: &mut LocalsCC0330, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v1 = l.a1;
            l.v2 = (0_i64.wrapping_add((l.a3 as i64)));
            return Some(if (l.v2 < 192153584101141163_i64) { 1 } else { 7 });
        }
        1 => {
            l.v3 = l.v1;
            l.v4 = l.v1;
            return Some(if (l.v2 == 0_i64) { 2 } else { 4 });
        }
        2 => {
            return Some(37);
        }
        3 => {
            return Some(6);
        }
        4 => {
            return Some(47);
        }
        5 => {
            return Some(6);
        }
        6 => {
            return Some(9);
        }
        7 => {
            panic!("capacity overflow");
            l.v3 = l.v1;
            return Some(47);
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(10);
        }
        10 => {
            panic!("index out of bounds");
            l.v9 = l.v8;
            return Some(11);
        }
        11 => {
            panic!("index out of bounds");
            l.v11 = l.v10;
            return Some(12);
        }
        12 => {
            panic!("index out of bounds");
            l.v13 = l.v12;
            return Some(13);
        }
        13 => {
            l.v1 = l.v13;
            panic!("index out of bounds");
            l.v14 = l.v13;
            return Some(14);
        }
        14 => {
            panic!("index out of bounds");
            return Some(15);
        }
        15 => {
            panic!("allocation failed");
            l.v16 = l.v15;
            l.v17 = l.a2;
            return Some(70);
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v20 = (l.v19.wrapping_add(1_i64));
            l.v22 = l.v21;
            l.v19 = l.v20;
            return Some(62);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(21);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return None;
        }
        22 => {
            // lab_generated_1:
            l.v5 = 0_i64;
            return Some(10);
        }
        23 => {
            l.v9 = 0_i64;
            l.v11 = 0_i64;
            l.v14 = 0_i64;
            return Some(24);
        }
        24 => {
            return Some(if true { 25 } else { 27 });
        }
        25 => {
            l.v5 = 0_i64;
            return Some(10);
        }
        26 => {
            l.v9 = 0_i64;
            l.v11 = 0_i64;
            l.v14 = 0_i64;
            return Some(24);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(if true { 29 } else { 35 });
        }
        29 => {
            l.v5 = 0_i64;
            return Some(10);
        }
        30 => {
            l.v9 = 0_i64;
            l.v11 = 0_i64;
            l.v14 = 0_i64;
            return Some(31);
        }
        31 => {
            return Some(if true { 32 } else { 34 });
        }
        32 => {
            l.v5 = 0_i64;
            return Some(10);
        }
        33 => {
            l.v9 = 0_i64;
            l.v11 = 0_i64;
            l.v14 = 0_i64;
            return Some(31);
        }
        34 => {
            return Some(28);
        }
        35 => {
            return Some(17);
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.v15 = l.v25;
            return Some(if ((l.a3 as i64) == 0_i64) { 38 } else { 40 });
        }
        38 => {
            return Some(53);
        }
        39 => {
            return Some(46);
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0xcc0330 | source=crates/kr-render/src/vsplit.rs:114 | blocks=40..74
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc0330_part1(l: &mut LocalsCC0330, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            l.size = 0_i64;
            l.mem = vec![0u8; (l.size as usize).min(65536)];
            l.v16 = l.size;
            l.v17 = 4_i64;
            return Some(if l.mem.is_empty() { 41 } else { 43 });
        }
        41 => {
            return Some(70);
        }
        42 => {
            return Some(45);
        }
        43 => {
            l.v15 = l.size;
            return Some(53);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(47);
        }
        47 => {
            l.size2 = 0_i64;
            l.mem2 = vec![0u8; (l.size2 as usize).min(65536)];
            l.v16 = l.size2;
            l.v17 = 4_i64;
            return Some(if l.mem2.is_empty() { 48 } else { 50 });
        }
        48 => {
            return Some(70);
        }
        49 => {
            return Some(52);
        }
        50 => {
            l.v4 = l.v3;
            l.v25 = l.size2;
            return Some(37);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.size3 = 0_i64;
            l.mem3 = vec![0u8; (l.size3 as usize).min(65536)];
            return Some(if l.mem3.is_empty() { 54 } else { 56 });
        }
        54 => {
            panic!("allocation failed");
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v6 = (l.mem3.len() as i64);
            l.v26 = (l.a5.wrapping_add(1_i64));
            l.v23 = (l.v26 as i128);
            l.v18 = 0_i64;
            return Some(if (l.a5 == 0_i64) { 57 } else { 59 });
        }
        57 => {
            return Some(72);
        }
        58 => {
            return Some(69);
        }
        59 => {
            // __asm_movss(0x3f800000);
            l.v22 = l.v26;
            l.v19 = 0_i64;
            return Some(60);
        }
        60 => {
            return Some(if true { 61 } else { 67 });
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v21 = l.v22;
            return Some(if (l.v19 == l.v22) { 63 } else { 64 });
        }
        63 => {
            // function_178920((int64_t *)&v23);
            // __asm_movss(0x3f800000);
            l.v21 = (l.v23 as i64);
            return Some(64);
        }
        64 => {
            // *(int32_t *)(4 * v19 + v6) = 0;
            l.v24 = 0_i64;
            l.v1 = l.v24;
            return Some(67);
        }
        65 => {
            return Some(19);
        }
        66 => {
            return Some(60);
        }
        67 => {
            // function_172550(v24, 0, a3, &g547);
            l.v5 = l.v1;
            return Some(10);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(70);
        }
        70 => {
            panic!("allocation failed");
            panic!("allocation failed");
        }
        71 => {
            return Some(72);
        }
        72 => {
            // *(int32_t *)(4 * v18 + v6) = 0;
            l.result = (l.v18.wrapping_add(1_i64));
            // field: Material::emissive ([f32; 4] @ +16) | *(int64_t *)(v4 + 16) = 0;
            // __asm_movups_94(*(int128_t *)&v1, __asm_movups((int128_t)v2));
            // *(int64_t *)(v4 + 40) = 0;
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | __asm_movups_94(*(int128_t *)(v4 + 24), __asm_movups(0));
            // field: SceneSlot::generations (Vec<u32> @ +48) | __asm_movups_94(*(int128_t *)(v4 + 48), __asm_movups(0));
            // field: Material::specular ([f32; 4] @ +64) | *(int64_t *)(v4 + 64) = result;
            l._ret = l.result;
            return None;
        }
        73 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xcc0330 | size=3060B | source=crates/kr-render/src/vsplit.rs:114
// attributed_module=kr_render::vsplit | attr_crate=kr-render | attr_source=crates/kr-render/src/vsplit.rs:88 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_cc0330(a1: i64, a2: i64, a3: u64, a4: i64, a5: i64) -> i64 {
    let mut l = LocalsCC0330 {
        a1,
        a2,
        a3,
        a4,
        a5,
        mem: Vec::new(),
        mem2: Vec::new(),
        mem3: Vec::new(),
        result: 0_i64,
        size: 0_i64,
        size2: 0_i64,
        size3: 0_i64,
        v1: 0_i64,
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
        v23: 0_i128,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v3: 0_i64,
        v4: 0_i64,
        v5: 0_i64,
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
            0 => sub_cc0330_part0(&mut l, _pc),
            1 => sub_cc0330_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
