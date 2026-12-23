// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-ui/src/text.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x12a2140 | source=crates/kr-ui/src/text.rs:192 | blocks=67 | chunks=2
#[allow(dead_code)]
struct Locals12A2140 {
    a1: i64,
    a2: i64,
    result: i64,
    v1: i128,
    v10: i64,
    v11: u32,
    v12: i128,
    v13: i128,
    v14: i64,
    v15: i64,
    v16: i128,
    v17: i32,
    v18: i64,
    v19: i64,
    v2: i128,
    v20: i64,
    v21: u64,
    v22: i64,
    v3: i8,
    v4: i64,
    v5: i64,
    v6: u64,
    v7: i64,
    v8: i64,
    v9: i128,
    _ret: i64,
}

// split-helper 1/2 | addr=0x12a2140 | source=crates/kr-ui/src/text.rs:192 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12a2140_part0(l: &mut Locals12A2140, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v2 = ((l.v1 as i64) as i128);
            l.v3 = (0_i64 as i8);
            l.v4 = 0_i64;
            l.result = l.v4;
            return Some(if ((l.v3 as i64) != 1_i64) { 1 } else { 5 });
        }
        1 => {
            l.result = 0_i64;
            return Some(if (l.result == 0_i64) { 2 } else { 4 });
        }
        2 => {
            // function_225610(&g90, a2);
            l._ret = 0_i64;
            return None;
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v5 = l.result;
            l.v6 = (0_i64 as u64);
            return Some(if ((l.v6 as i64) >= 9223372036854775807_i64) { 6 } else { 8 });
        }
        6 => {
            l._ret = 0_i64;
            return None;
        }
        7 => {
            return Some(8);
        }
        8 => {
            // *v5 = v6 + 1;
            return Some(if (l.a2 == 0_i64) { 9 } else { 12 });
        }
        9 => {
            // __asm_movd(0x3f000000);
            return Some(10);
        }
        10 => {
            // *v5 = v6;
            l._ret = l.result;
            return None;
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v7 = 0_i64;
            l.v8 = 0_i64;
            l.v9 = (0_i64 as i128);
            l.v10 = l.a1;
            l.v11 = (0_i64 as u32);
            // v10 += 4;
            l.v12 = (0_i64 as i128);
            l.v13 = (0_i64 as i128);
            l.v14 = 0_i64;
            l.v15 = 0_i64;
            l.v16 = (0_i64 as i128);
            l.v17 = (0_i64 as i32);
            return Some(if ((l.v17 as i64) != 0_i64) { 13 } else { 23 });
        }
        13 => {
            l.v18 = (l.v17 as i64);
            l.v19 = 0_i64;
            return Some(if (0_i64 == (l.v11 as i64)) { 14 } else { 16 });
        }
        14 => {
            // __asm_movss(*(int32_t *)(v7 - 4 - v19));
            return Some(10);
        }
        15 => {
            return Some(16);
        }
        16 => {
            l.v20 = (l.v18.wrapping_add(4294967295_i64));
            l.v21 = (0_i64 as u64);
            l.v18 = 0_i64;
            return Some(17);
        }
        17 => {
            return Some(if ((l.v21 as i64) != 0_i64) { 18 } else { 22 });
        }
        18 => {
            l.v19 = 0_i64;
            return Some(if (0_i64 == (l.v11 as i64)) { 19 } else { 21 });
        }
        19 => {
            // __asm_movss(*(int32_t *)(v7 - 4 - v19));
            return Some(10);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v20 = (l.v18.wrapping_add(4294967295_i64));
            l.v21 = (0_i64 as u64);
            l.v18 = 0_i64;
            return Some(17);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(if (0_i64 == 0_i64) { 25 } else { 37 });
        }
        25 => {
            l.v22 = (l.v14.wrapping_add(16_i64));
            l.v14 = l.v22;
            l.v15 = 0_i64;
            l.v16 = (0_i64 as i128);
            l.v17 = (0_i64 as i32);
            return Some(if ((l.v17 as i64) != 0_i64) { 26 } else { 36 });
        }
        26 => {
            l.v18 = (l.v17 as i64);
            l.v19 = 0_i64;
            return Some(if (0_i64 == (l.v11 as i64)) { 27 } else { 29 });
        }
        27 => {
            // __asm_movss(*(int32_t *)(v7 - 4 - v19));
            return Some(10);
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v20 = (l.v18.wrapping_add(4294967295_i64));
            l.v21 = (0_i64 as u64);
            l.v18 = 0_i64;
            return Some(30);
        }
        30 => {
            return Some(if ((l.v21 as i64) != 0_i64) { 31 } else { 35 });
        }
        31 => {
            l.v19 = 0_i64;
            return Some(if (0_i64 == (l.v11 as i64)) { 32 } else { 34 });
        }
        32 => {
            // __asm_movss(*(int32_t *)(v7 - 4 - v19));
            return Some(10);
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v20 = (l.v18.wrapping_add(4294967295_i64));
            l.v21 = (0_i64 as u64);
            l.v18 = 0_i64;
            return Some(30);
        }
        35 => {
            return Some(36);
        }
        36 => {
            return Some(24);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(if (l.v10 != 0_i64) { 39 } else { 65 });
        }
        39 => {
            l.v11 = (0_i64 as u32);
            // v10 += 4;
            l.v12 = (0_i64 as i128);
            l.v13 = (0_i64 as i128);
            l.v14 = 0_i64;
            l.v15 = 0_i64;
            l.v16 = (0_i64 as i128);
            l.v17 = (0_i64 as i32);
            return Some(if ((l.v17 as i64) != 0_i64) { 40 } else { 50 });
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0x12a2140 | source=crates/kr-ui/src/text.rs:192 | blocks=40..67
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12a2140_part1(l: &mut Locals12A2140, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            l.v18 = (l.v17 as i64);
            l.v19 = 0_i64;
            return Some(if (0_i64 == (l.v11 as i64)) { 41 } else { 43 });
        }
        41 => {
            // __asm_movss(*(int32_t *)(v7 - 4 - v19));
            return Some(10);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v20 = (l.v18.wrapping_add(4294967295_i64));
            l.v21 = (0_i64 as u64);
            l.v18 = 0_i64;
            return Some(44);
        }
        44 => {
            return Some(if ((l.v21 as i64) != 0_i64) { 45 } else { 49 });
        }
        45 => {
            l.v19 = 0_i64;
            return Some(if (0_i64 == (l.v11 as i64)) { 46 } else { 48 });
        }
        46 => {
            // __asm_movss(*(int32_t *)(v7 - 4 - v19));
            return Some(10);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v20 = (l.v18.wrapping_add(4294967295_i64));
            l.v21 = (0_i64 as u64);
            l.v18 = 0_i64;
            return Some(44);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(if (0_i64 == 0_i64) { 52 } else { 64 });
        }
        52 => {
            l.v22 = (l.v14.wrapping_add(16_i64));
            l.v14 = l.v22;
            l.v15 = 0_i64;
            l.v16 = (0_i64 as i128);
            l.v17 = (0_i64 as i32);
            return Some(if ((l.v17 as i64) != 0_i64) { 53 } else { 63 });
        }
        53 => {
            l.v18 = (l.v17 as i64);
            l.v19 = 0_i64;
            return Some(if (0_i64 == (l.v11 as i64)) { 54 } else { 56 });
        }
        54 => {
            // __asm_movss(*(int32_t *)(v7 - 4 - v19));
            return Some(10);
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v20 = (l.v18.wrapping_add(4294967295_i64));
            l.v21 = (0_i64 as u64);
            l.v18 = 0_i64;
            return Some(57);
        }
        57 => {
            return Some(if ((l.v21 as i64) != 0_i64) { 58 } else { 62 });
        }
        58 => {
            l.v19 = 0_i64;
            return Some(if (0_i64 == (l.v11 as i64)) { 59 } else { 61 });
        }
        59 => {
            // __asm_movss(*(int32_t *)(v7 - 4 - v19));
            return Some(10);
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v20 = (l.v18.wrapping_add(4294967295_i64));
            l.v21 = (0_i64 as u64);
            l.v18 = 0_i64;
            return Some(57);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(51);
        }
        64 => {
            return Some(38);
        }
        65 => {
            // __asm_movd(0x3f000000);
            // *v5 = v6;
            l._ret = l.result;
            return None;
        }
        66 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x12a2140 | size=419B | source=crates/kr-ui/src/text.rs:192
// attributed_module=kr_ui::text | attr_crate=kr-ui | attr_source=crates/kr-ui/src/text.rs:192 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_12a2140(a1: i64, a2: i64) -> i64 {
    let mut l = Locals12A2140 {
        a1,
        a2,
        result: 0_i64,
        v1: 0_i128,
        v10: 0_i64,
        v11: 0_u32,
        v12: 0_i128,
        v13: 0_i128,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i128,
        v17: 0_i32,
        v18: 0_i64,
        v19: 0_i64,
        v2: 0_i128,
        v20: 0_i64,
        v21: 0_u64,
        v22: 0_i64,
        v3: 0_i8,
        v4: 0_i64,
        v5: 0_i64,
        v6: 0_u64,
        v7: 0_i64,
        v8: 0_i64,
        v9: 0_i128,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_12a2140_part0(&mut l, _pc),
            1 => sub_12a2140_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=retdec-exact | addr=0x12fb700 | size=844B | source=crates/kr-ui/src/text.rs:396
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_12fb700(a1: i64, a2: i64, a3: u64) -> i64 {
    let mut mem: i64 = 0_i64;
    let mut mem2: Vec<u8> = Vec::new();
    let mut result: i64 = 0_i64;
    let mut size: i32 = 0_i32;
    let mut size2: i64 = 0_i64;
    let mut v1: i128 = 0_i128;
    let mut v10: i32 = 0_i32;
    let mut v11: i64 = 0_i64;
    let mut v12: i8 = 0_i8;
    let mut v13: u64 = 0_u64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
    let mut v18: i128 = 0_i128;
    let mut v19: i64 = 0_i64;
    let mut v2: i128 = 0_i128;
    let mut v20: i64 = 0_i64;
    let mut v21: i128 = 0_i128;
    let mut v22: i32 = 0_i32;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: u64 = 0_u64;
    let mut v27: u64 = 0_u64;
    let mut v3: i64 = 0_i64;
    let mut v4: u64 = 0_u64;
    let mut v5: u64 = 0_u64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Lab12fba1a,
        Lab12fba27,
        Lab12fb828,
        Lab12fb95f,
        Lab12fb974,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                v2 = ((v1 as i64) as i128);
                v3 = (a1.wrapping_add(16_i64));
                v4 = (0_i64 as u64);
                if ((v4 as i64) >= 9223372036854775807_i64) {
                    // function_172700(&g107, a2);
                    { _block = CfgBlock::Lab12fba1a; continue; }
                } else {
                    // *v3 = v4 + 1;
                    if ((a3 as i64) < 17_i64) {
                        if ((a3 as i64) < 8_i64) {
                            { _block = CfgBlock::Lab12fb828; continue; }
                        } else {
                            { _block = CfgBlock::Lab12fb828; continue; }
                        }
                    } else {
                        v5 = (((a3 as i64).wrapping_sub(17_i64)) as u64);
                        if ((v5 as i64) < 16_i64) {
                            { _block = CfgBlock::Lab12fb828; continue; }
                        } else {
                            v6 = 0_i64;
                            while (v6 != 2_i64) {
                                // v6 -= 2;
                            }
                            if (0_i64 == 0_i64) {
                                { _block = CfgBlock::Lab12fb828; continue; }
                            } else {
                                { _block = CfgBlock::Lab12fb828; continue; }
                            }
                        }
                    }
                }
                _block = CfgBlock::Lab12fba1a;
                continue;
            }
            CfgBlock::Lab12fba1a => {
                panic!("allocation failed");
                v9 = v8;
                { _block = CfgBlock::Lab12fba27; continue; }
                _block = CfgBlock::Lab12fba27;
                continue;
            }
            CfgBlock::Lab12fba27 => {
                // function_1724b0(&g86, 35, (char (**)[72])&g90, v9);
                panic!("allocation failed");
                _block = CfgBlock::Lab12fb828;
                continue;
            }
            CfgBlock::Lab12fb828 => {
                if (0_i64 != 0_i64) {
                    v13 = (0_i64 as u64);
                    v14 = 0_i64;
                    v15 = 0_i64;
                    v16 = (0_i64 as i128);
                    v17 = (0_i64 as i128);
                    v18 = (0_i64 as i128);
                    v19 = 0_i64;
                    v20 = 0_i64;
                    v21 = (0_i64 as i128);
                    v22 = (0_i64 as i32);
                    if ((v22 as i64) != 0_i64) {
                        v23 = (v22 as i64);
                        v24 = 0_i64;
                        if (0_i64 == 0_i64) {
                            if (0_i64 == (a3 as i64)) {
                                v27 = (0_i64 as u64);
                                if ((v27 as i64) == 0_i64) {
                                    { _block = CfgBlock::Lab12fb95f; continue; }
                                } else {
                                    size = ((v27 as i64) as i32);
                                    mem = 0_i64;
                                    v8 = (a3 as i64);
                                    v7 = (v27 as i64);
                                    if (mem == 0_i64) {
                                        { _block = CfgBlock::Lab12fba1a; continue; }
                                    } else {
                                        // memcpy: memcpy(mem, (int64_t *)*(int64_t *)(v24 - 16), size);
                                        // *v3 = v4;
                                        v9 = (a3 as i64);
                                        if ((v27 as i64) > 9223372036854775784_i64) {
                                            { _block = CfgBlock::Lab12fba27; continue; }
                                        } else {
                                            size2 = 0_i64;
                                            v12 = (0_i64 as i8);
                                            v10 = ((size as i64) as i32);
                                            v11 = mem;
                                            { _block = CfgBlock::Lab12fb974; continue; }
                                        }
                                    }
                                }
                            }
                        }
                        v25 = (v23.wrapping_add(4294967295_i64));
                        v26 = (0_i64 as u64);
                        v23 = 0_i64;
                        while ((v26 as i64) != 0_i64) {
                            v24 = 0_i64;
                            if (0_i64 == 0_i64) {
                                if (0_i64 == (a3 as i64)) {
                                    v27 = (0_i64 as u64);
                                    if ((v27 as i64) == 0_i64) {
                                        { _block = CfgBlock::Lab12fb95f; continue; }
                                    } else {
                                        size = ((v27 as i64) as i32);
                                        mem = 0_i64;
                                        v8 = (a3 as i64);
                                        v7 = (v27 as i64);
                                        if (mem == 0_i64) {
                                            { _block = CfgBlock::Lab12fba1a; continue; }
                                        } else {
                                            // memcpy: memcpy(mem, (int64_t *)*(int64_t *)(v24 - 16), size);
                                            // *v3 = v4;
                                            v9 = (a3 as i64);
                                            if ((v27 as i64) > 9223372036854775784_i64) {
                                                { _block = CfgBlock::Lab12fba27; continue; }
                                            } else {
                                                size2 = 0_i64;
                                                v12 = (0_i64 as i8);
                                                v10 = ((size as i64) as i32);
                                                v11 = mem;
                                                { _block = CfgBlock::Lab12fb974; continue; }
                                            }
                                        }
                                    }
                                }
                            }
                            v25 = (v23.wrapping_add(4294967295_i64));
                            v26 = (0_i64 as u64);
                            v23 = 0_i64;
                        }
                    }
                    while (0_i64 == 0_i64) {
                        // v19 += 16;
                        v20 = 0_i64;
                        v21 = (0_i64 as i128);
                        v22 = (0_i64 as i32);
                        if ((v22 as i64) != 0_i64) {
                            v23 = (v22 as i64);
                            v24 = 0_i64;
                            if (0_i64 == 0_i64) {
                                if (0_i64 == (a3 as i64)) {
                                    v27 = (0_i64 as u64);
                                    if ((v27 as i64) == 0_i64) {
                                        { _block = CfgBlock::Lab12fb95f; continue; }
                                    } else {
                                        size = ((v27 as i64) as i32);
                                        mem = 0_i64;
                                        v8 = (a3 as i64);
                                        v7 = (v27 as i64);
                                        if (mem == 0_i64) {
                                            { _block = CfgBlock::Lab12fba1a; continue; }
                                        } else {
                                            // memcpy: memcpy(mem, (int64_t *)*(int64_t *)(v24 - 16), size);
                                            // *v3 = v4;
                                            v9 = (a3 as i64);
                                            if ((v27 as i64) > 9223372036854775784_i64) {
                                                { _block = CfgBlock::Lab12fba27; continue; }
                                            } else {
                                                size2 = 0_i64;
                                                v12 = (0_i64 as i8);
                                                v10 = ((size as i64) as i32);
                                                v11 = mem;
                                                { _block = CfgBlock::Lab12fb974; continue; }
                                            }
                                        }
                                    }
                                }
                            }
                            v25 = (v23.wrapping_add(4294967295_i64));
                            v26 = (0_i64 as u64);
                            v23 = 0_i64;
                            while ((v26 as i64) != 0_i64) {
                                v24 = 0_i64;
                                if (0_i64 == 0_i64) {
                                    if (0_i64 == (a3 as i64)) {
                                        v27 = (0_i64 as u64);
                                        if ((v27 as i64) == 0_i64) {
                                            { _block = CfgBlock::Lab12fb95f; continue; }
                                        } else {
                                            size = ((v27 as i64) as i32);
                                            mem = 0_i64;
                                            v8 = (a3 as i64);
                                            v7 = (v27 as i64);
                                            if (mem == 0_i64) {
                                                { _block = CfgBlock::Lab12fba1a; continue; }
                                            } else {
                                                // memcpy: memcpy(mem, (int64_t *)*(int64_t *)(v24 - 16), size);
                                                // *v3 = v4;
                                                v9 = (a3 as i64);
                                                if ((v27 as i64) > 9223372036854775784_i64) {
                                                    { _block = CfgBlock::Lab12fba27; continue; }
                                                } else {
                                                    size2 = 0_i64;
                                                    v12 = (0_i64 as i8);
                                                    v10 = ((size as i64) as i32);
                                                    v11 = mem;
                                                    { _block = CfgBlock::Lab12fb974; continue; }
                                                }
                                            }
                                        }
                                    }
                                }
                                v25 = (v23.wrapping_add(4294967295_i64));
                                v26 = (0_i64 as u64);
                                v23 = 0_i64;
                            }
                        }
                    }
                }
                { _block = CfgBlock::Lab12fb95f; continue; }
                _block = CfgBlock::Lab12fb95f;
                continue;
            }
            CfgBlock::Lab12fb95f => {
                // *v3 = v4;
                size2 = 16_i64;
                v12 = (1_i64 as i8);
                v10 = (0_i64 as i32);
                v11 = 1_i64;
                { _block = CfgBlock::Lab12fb974; continue; }
                _block = CfgBlock::Lab12fb974;
                continue;
            }
            CfgBlock::Lab12fb974 => {
                mem2 = vec![0u8; (size2 as usize).min(65536)];
                if mem2.is_empty() {
                    panic!("allocation failed");
                }
                result = (mem2.len() as i64);
                // *mem2 = 1;
                // *(int64_t *)(result + 8) = 1;
                // memcpy: memcpy((int64_t *)(result + 16), v11, v10);
                if ((v12 as i64) != 0_i64) {
                    return result;
                }
                // free(v11);
                return result;
                break;
            }
        }
    }
    0_i64
}

// evidence=native-exact | addr=0x10c9e80 | size=21138B | source=crates/kr-ui/src/text.rs:412 | panic_locs=10
// attributed_module=kr_ui::text | attr_crate=kr-ui | attr_source=crates/kr-ui/src/text.rs:1422 | confidence=high
pub fn sub_10c9e80() {
    todo!()
}

// evidence=native-exact | addr=0x10d2e50 | size=1985B | source=crates/kr-ui/src/text.rs:412 | panic_locs=1
pub fn sub_10d2e50() {
    todo!()
}

// evidence=native-exact | addr=0x10d3620 | size=672B | source=crates/kr-ui/src/text.rs:412 | panic_locs=1
pub fn sub_10d3620() {
    todo!()
}

// evidence=native-exact | addr=0x10d7370 | size=666B | source=crates/kr-ui/src/text.rs:412 | panic_locs=1
pub fn sub_10d7370() {
    todo!()
}

// split-locals | addr=0x1277d60 | source=crates/kr-ui/src/text.rs:412 | blocks=186 | chunks=5
#[allow(dead_code)]
struct Locals1277D60 {
    a1: i64,
    a2: i64,
    result: i64,
    v1: i128,
    v10: i32,
    v11: i64,
    v12: i128,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v2: i128,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i128,
    v25: i64,
    v26: i128,
    v27: i128,
    v28: i64,
    v29: i64,
    v3: i128,
    v30: i64,
    v31: u64,
    v32: i64,
    v33: i128,
    v34: i64,
    v35: i128,
    v36: i64,
    v37: i128,
    v38: i64,
    v39: i128,
    v4: i64,
    v40: i128,
    v41: i128,
    v42: i128,
    v43: i128,
    v44: i128,
    v45: i128,
    v46: i64,
    v47: i128,
    v48: i128,
    v49: i128,
    v5: i128,
    v50: i128,
    v51: i128,
    v52: i128,
    v53: i128,
    v54: i128,
    v55: i128,
    v56: i128,
    v57: i128,
    v58: i128,
    v6: i64,
    v7: i64,
    v8: i64,
    v9: i128,
    _ret: i64,
}

// split-helper 1/5 | addr=0x1277d60 | source=crates/kr-ui/src/text.rs:412 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1277d60_part0(l: &mut Locals1277D60, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v2 = ((l.v1 as i64) as i128);
            return Some(if (0_i64 != 0_i64) { 1 } else { 3 });
        }
        1 => {
            l._ret = 0_i64;
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v3 = (0_i64 as i128);
            return Some(if (0_i64 != 0_i64) { 4 } else { 6 });
        }
        4 => {
            // __asm_ucomiss(__asm_movss(*(int32_t *)(*(int64_t *)(a1 + 304) + 20)), v3);
            l._ret = 0_i64;
            return None;
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v4 = (l.a2.wrapping_add(16_i64));
            return Some(if (0_i64 != 0_i64) { 7 } else { 9 });
        }
        7 => {
            l._ret = 0_i64;
            return None;
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v5 = (0_i64 as i128);
            // *v4 = -1;
            l.v6 = 0_i64;
            return Some(if (l.v6 == 0_i64) { 10 } else { 11 });
        }
        10 => {
            // __asm_xorps(v3, v3);
            l.result = 1_i64;
            l.v7 = 0_i64;
            return Some(184);
        }
        11 => {
            l.v8 = 0_i64;
            l.v9 = (0_i64 as i128);
            l.v10 = (0_i64 as i32);
            l.v11 = 0_i64;
            l.v12 = (0_i64 as i128);
            l.v13 = 0_i64;
            l.v14 = 0_i64;
            return Some(if (l.v14 == 0_i64) { 12 } else { 13 });
        }
        12 => {
            l.v49 = (0_i64 as i128);
            return Some(95);
        }
        13 => {
            l.v25 = 0_i64;
            l.v26 = (0_i64 as i128);
            l.v27 = (0_i64 as i128);
            l.v22 = l.v25;
            l.v23 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 14 } else { 16 });
        }
        14 => {
            return Some(183);
        }
        15 => {
            return Some(16);
        }
        16 => {
            l.v55 = ((l.v26 as i64) as i128);
            l.v28 = 0_i64;
            return Some(if (l.v28 == 0_i64) { 17 } else { 18 });
        }
        17 => {
            l.v47 = (0_i64 as i128);
            return Some(52);
        }
        18 => {
            l.v29 = 0_i64;
            l.v33 = ((l.v55 as i64) as i128);
            l.v32 = l.v29;
            return Some(19);
        }
        19 => {
            return Some(if true { 20 } else { 51 });
        }
        20 => {
            l.v19 = l.v32;
            l.v56 = ((l.v33 as i64) as i128);
            l.v31 = (0_i64 as u64);
            return Some(if ((l.v31 as i64) == 0_i64) { 21 } else { 22 });
        }
        21 => {
            l.v48 = (0_i64 as i128);
            return Some(47);
        }
        22 => {
            l.v44 = ((l.v56 as i64) as i128);
            l.v15 = 0_i64;
            return Some(23);
        }
        23 => {
            return Some(if true { 24 } else { 46 });
        }
        24 => {
            l.v16 = l.v15;
            l.v57 = ((l.v44 as i64) as i128);
            l.v34 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 25 } else { 29 });
        }
        25 => {
            l.v35 = (0_i64 as i128);
            l.v36 = (l.v16.wrapping_add(1_i64));
            l.v50 = ((l.v35 as i64) as i128);
            l.v52 = ((l.v35 as i64) as i128);
            l.v17 = l.v36;
            return Some(if (l.v36 >= (l.v31 as i64)) { 26 } else { 28 });
        }
        26 => {
            return Some(46);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(33);
        }
        29 => {
            l.v37 = (0_i64 as i128);
            l.v38 = (l.v16.wrapping_add(1_i64));
            l.v50 = ((l.v37 as i64) as i128);
            l.v52 = ((l.v37 as i64) as i128);
            l.v17 = l.v38;
            return Some(if (l.v38 >= (l.v31 as i64)) { 30 } else { 32 });
        }
        30 => {
            return Some(46);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v45 = ((l.v52 as i64) as i128);
            l.v20 = (l.v34.wrapping_add(144_i64));
            l.v46 = l.v17;
            l.v18 = l.v46;
            l.v21 = l.v20;
            l.v53 = ((l.v45 as i64) as i128);
            return Some(34);
        }
        34 => {
            return Some(if (0_i64 == 1_i64) { 35 } else { 42 });
        }
        35 => {
            return Some(if (0_i64 == 0_i64) { 36 } else { 37 });
        }
        36 => {
            l.v24 = (0_i64 as i128);
            return Some(38);
        }
        37 => {
            l.v24 = (0_i64 as i128);
            return Some(38);
        }
        38 => {
            l.v45 = (0_i64 as i128);
            l.v46 = (l.v18.wrapping_add(1_i64));
            l.v50 = ((l.v45 as i64) as i128);
            l.v20 = (l.v21.wrapping_add(96_i64));
            return Some(if ((l.v31 as i64) == l.v46) { 39 } else { 41 });
        }
        39 => {
            return None;
        }
        _ => None,
    }
}

// split-helper 2/5 | addr=0x1277d60 | source=crates/kr-ui/src/text.rs:412 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1277d60_part1(l: &mut Locals1277D60, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v18 = l.v46;
            l.v21 = l.v20;
            l.v53 = ((l.v45 as i64) as i128);
            return Some(34);
        }
        42 => {
            l.v41 = (0_i64 as i128);
            l.v42 = (0_i64 as i128);
            l.v43 = (0_i64 as i128);
            l.v44 = (0_i64 as i128);
            l.v48 = ((l.v43 as i64) as i128);
            l.v15 = l.v18;
            return Some(if (l.v18 >= (l.v31 as i64)) { 43 } else { 45 });
        }
        43 => {
            return None;
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(23);
        }
        46 => {
            l.v51 = ((l.v50 as i64) as i128);
            l.v39 = (0_i64 as i128);
            l.v40 = (0_i64 as i128);
            l.v48 = (0_i64 as i128);
            return Some(47);
        }
        47 => {
            l.v32 = (l.v19.wrapping_add(32_i64));
            l.v33 = (0_i64 as i128);
            l.v47 = ((l.v48 as i64) as i128);
            return Some(if (l.v32 == 0_i64) { 48 } else { 50 });
        }
        48 => {
            return Some(51);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(19);
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v30 = (l.v22.wrapping_add(56_i64));
            l.v54 = (0_i64 as i128);
            l.v49 = ((l.v47 as i64) as i128);
            return Some(53);
        }
        53 => {
            return Some(if (l.v30 != 0_i64) { 54 } else { 94 });
        }
        54 => {
            l.v22 = l.v30;
            l.v23 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 55 } else { 57 });
        }
        55 => {
            return Some(183);
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v55 = ((l.v54 as i64) as i128);
            l.v28 = 0_i64;
            return Some(if (l.v28 == 0_i64) { 58 } else { 59 });
        }
        58 => {
            l.v47 = (0_i64 as i128);
            return Some(93);
        }
        59 => {
            l.v29 = 0_i64;
            l.v33 = ((l.v55 as i64) as i128);
            l.v32 = l.v29;
            return Some(60);
        }
        60 => {
            return Some(if true { 61 } else { 92 });
        }
        61 => {
            l.v19 = l.v32;
            l.v56 = ((l.v33 as i64) as i128);
            l.v31 = (0_i64 as u64);
            return Some(if ((l.v31 as i64) == 0_i64) { 62 } else { 63 });
        }
        62 => {
            l.v48 = (0_i64 as i128);
            return Some(88);
        }
        63 => {
            l.v44 = ((l.v56 as i64) as i128);
            l.v15 = 0_i64;
            return Some(64);
        }
        64 => {
            return Some(if true { 65 } else { 87 });
        }
        65 => {
            l.v16 = l.v15;
            l.v57 = ((l.v44 as i64) as i128);
            l.v34 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 66 } else { 70 });
        }
        66 => {
            l.v35 = (0_i64 as i128);
            l.v36 = (l.v16.wrapping_add(1_i64));
            l.v50 = ((l.v35 as i64) as i128);
            l.v52 = ((l.v35 as i64) as i128);
            l.v17 = l.v36;
            return Some(if (l.v36 >= (l.v31 as i64)) { 67 } else { 69 });
        }
        67 => {
            return Some(87);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(74);
        }
        70 => {
            l.v37 = (0_i64 as i128);
            l.v38 = (l.v16.wrapping_add(1_i64));
            l.v50 = ((l.v37 as i64) as i128);
            l.v52 = ((l.v37 as i64) as i128);
            l.v17 = l.v38;
            return Some(if (l.v38 >= (l.v31 as i64)) { 71 } else { 73 });
        }
        71 => {
            return Some(87);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v45 = ((l.v52 as i64) as i128);
            l.v20 = (l.v34.wrapping_add(144_i64));
            l.v46 = l.v17;
            l.v18 = l.v46;
            l.v21 = l.v20;
            l.v53 = ((l.v45 as i64) as i128);
            return Some(75);
        }
        75 => {
            return Some(if (0_i64 == 1_i64) { 76 } else { 83 });
        }
        76 => {
            return Some(if (0_i64 == 0_i64) { 77 } else { 78 });
        }
        77 => {
            l.v24 = (0_i64 as i128);
            return Some(79);
        }
        78 => {
            l.v24 = (0_i64 as i128);
            return Some(79);
        }
        79 => {
            l.v45 = (0_i64 as i128);
            l.v46 = (l.v18.wrapping_add(1_i64));
            l.v50 = ((l.v45 as i64) as i128);
            l.v20 = (l.v21.wrapping_add(96_i64));
            return Some(if ((l.v31 as i64) == l.v46) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/5 | addr=0x1277d60 | source=crates/kr-ui/src/text.rs:412 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1277d60_part2(l: &mut Locals1277D60, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return None;
        }
        81 => {
            return Some(82);
        }
        82 => {
            l.v18 = l.v46;
            l.v21 = l.v20;
            l.v53 = ((l.v45 as i64) as i128);
            return Some(75);
        }
        83 => {
            l.v41 = (0_i64 as i128);
            l.v42 = (0_i64 as i128);
            l.v43 = (0_i64 as i128);
            l.v44 = (0_i64 as i128);
            l.v48 = ((l.v43 as i64) as i128);
            l.v15 = l.v18;
            return Some(if (l.v18 >= (l.v31 as i64)) { 84 } else { 86 });
        }
        84 => {
            return None;
        }
        85 => {
            return Some(86);
        }
        86 => {
            return Some(64);
        }
        87 => {
            l.v51 = ((l.v50 as i64) as i128);
            l.v39 = (0_i64 as i128);
            l.v40 = (0_i64 as i128);
            l.v48 = (0_i64 as i128);
            return Some(88);
        }
        88 => {
            l.v32 = (l.v19.wrapping_add(32_i64));
            l.v33 = (0_i64 as i128);
            l.v47 = ((l.v48 as i64) as i128);
            return Some(if (l.v32 == 0_i64) { 89 } else { 91 });
        }
        89 => {
            return Some(92);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(60);
        }
        92 => {
            return Some(93);
        }
        93 => {
            l.v30 = (l.v22.wrapping_add(56_i64));
            l.v54 = (0_i64 as i128);
            l.v49 = ((l.v47 as i64) as i128);
            return Some(53);
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v58 = ((l.v49 as i64) as i128);
            // v11++;
            l.v23 = 1_i64;
            return Some(96);
        }
        96 => {
            return Some(if (l.v11 != l.v6) { 97 } else { 182 });
        }
        97 => {
            l.v12 = (0_i64 as i128);
            l.v13 = 0_i64;
            l.v14 = 0_i64;
            return Some(if (l.v14 == 0_i64) { 98 } else { 99 });
        }
        98 => {
            l.v49 = (0_i64 as i128);
            return Some(181);
        }
        99 => {
            l.v25 = 0_i64;
            l.v26 = (0_i64 as i128);
            l.v27 = (0_i64 as i128);
            l.v22 = l.v25;
            l.v23 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 100 } else { 102 });
        }
        100 => {
            return Some(183);
        }
        101 => {
            return Some(102);
        }
        102 => {
            l.v55 = ((l.v26 as i64) as i128);
            l.v28 = 0_i64;
            return Some(if (l.v28 == 0_i64) { 103 } else { 104 });
        }
        103 => {
            l.v47 = (0_i64 as i128);
            return Some(138);
        }
        104 => {
            l.v29 = 0_i64;
            l.v33 = ((l.v55 as i64) as i128);
            l.v32 = l.v29;
            return Some(105);
        }
        105 => {
            return Some(if true { 106 } else { 137 });
        }
        106 => {
            l.v19 = l.v32;
            l.v56 = ((l.v33 as i64) as i128);
            l.v31 = (0_i64 as u64);
            return Some(if ((l.v31 as i64) == 0_i64) { 107 } else { 108 });
        }
        107 => {
            l.v48 = (0_i64 as i128);
            return Some(133);
        }
        108 => {
            l.v44 = ((l.v56 as i64) as i128);
            l.v15 = 0_i64;
            return Some(109);
        }
        109 => {
            return Some(if true { 110 } else { 132 });
        }
        110 => {
            l.v16 = l.v15;
            l.v57 = ((l.v44 as i64) as i128);
            l.v34 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 111 } else { 115 });
        }
        111 => {
            l.v35 = (0_i64 as i128);
            l.v36 = (l.v16.wrapping_add(1_i64));
            l.v50 = ((l.v35 as i64) as i128);
            l.v52 = ((l.v35 as i64) as i128);
            l.v17 = l.v36;
            return Some(if (l.v36 >= (l.v31 as i64)) { 112 } else { 114 });
        }
        112 => {
            return Some(132);
        }
        113 => {
            return Some(114);
        }
        114 => {
            return Some(119);
        }
        115 => {
            l.v37 = (0_i64 as i128);
            l.v38 = (l.v16.wrapping_add(1_i64));
            l.v50 = ((l.v37 as i64) as i128);
            l.v52 = ((l.v37 as i64) as i128);
            l.v17 = l.v38;
            return Some(if (l.v38 >= (l.v31 as i64)) { 116 } else { 118 });
        }
        116 => {
            return Some(132);
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(119);
        }
        119 => {
            l.v45 = ((l.v52 as i64) as i128);
            l.v20 = (l.v34.wrapping_add(144_i64));
            l.v46 = l.v17;
            l.v18 = l.v46;
            l.v21 = l.v20;
            l.v53 = ((l.v45 as i64) as i128);
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/5 | addr=0x1277d60 | source=crates/kr-ui/src/text.rs:412 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1277d60_part3(l: &mut Locals1277D60, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(if (0_i64 == 1_i64) { 121 } else { 128 });
        }
        121 => {
            return Some(if (0_i64 == 0_i64) { 122 } else { 123 });
        }
        122 => {
            l.v24 = (0_i64 as i128);
            return Some(124);
        }
        123 => {
            l.v24 = (0_i64 as i128);
            return Some(124);
        }
        124 => {
            l.v45 = (0_i64 as i128);
            l.v46 = (l.v18.wrapping_add(1_i64));
            l.v50 = ((l.v45 as i64) as i128);
            l.v20 = (l.v21.wrapping_add(96_i64));
            return Some(if ((l.v31 as i64) == l.v46) { 125 } else { 127 });
        }
        125 => {
            return None;
        }
        126 => {
            return Some(127);
        }
        127 => {
            l.v18 = l.v46;
            l.v21 = l.v20;
            l.v53 = ((l.v45 as i64) as i128);
            return Some(120);
        }
        128 => {
            l.v41 = (0_i64 as i128);
            l.v42 = (0_i64 as i128);
            l.v43 = (0_i64 as i128);
            l.v44 = (0_i64 as i128);
            l.v48 = ((l.v43 as i64) as i128);
            l.v15 = l.v18;
            return Some(if (l.v18 >= (l.v31 as i64)) { 129 } else { 131 });
        }
        129 => {
            return None;
        }
        130 => {
            return Some(131);
        }
        131 => {
            return Some(109);
        }
        132 => {
            l.v51 = ((l.v50 as i64) as i128);
            l.v39 = (0_i64 as i128);
            l.v40 = (0_i64 as i128);
            l.v48 = (0_i64 as i128);
            return Some(133);
        }
        133 => {
            l.v32 = (l.v19.wrapping_add(32_i64));
            l.v33 = (0_i64 as i128);
            l.v47 = ((l.v48 as i64) as i128);
            return Some(if (l.v32 == 0_i64) { 134 } else { 136 });
        }
        134 => {
            return Some(137);
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(105);
        }
        137 => {
            return Some(138);
        }
        138 => {
            l.v30 = (l.v22.wrapping_add(56_i64));
            l.v54 = (0_i64 as i128);
            l.v49 = ((l.v47 as i64) as i128);
            return Some(139);
        }
        139 => {
            return Some(if (l.v30 != 0_i64) { 140 } else { 180 });
        }
        140 => {
            l.v22 = l.v30;
            l.v23 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 141 } else { 143 });
        }
        141 => {
            return Some(183);
        }
        142 => {
            return Some(143);
        }
        143 => {
            l.v55 = ((l.v54 as i64) as i128);
            l.v28 = 0_i64;
            return Some(if (l.v28 == 0_i64) { 144 } else { 145 });
        }
        144 => {
            l.v47 = (0_i64 as i128);
            return Some(179);
        }
        145 => {
            l.v29 = 0_i64;
            l.v33 = ((l.v55 as i64) as i128);
            l.v32 = l.v29;
            return Some(146);
        }
        146 => {
            return Some(if true { 147 } else { 178 });
        }
        147 => {
            l.v19 = l.v32;
            l.v56 = ((l.v33 as i64) as i128);
            l.v31 = (0_i64 as u64);
            return Some(if ((l.v31 as i64) == 0_i64) { 148 } else { 149 });
        }
        148 => {
            l.v48 = (0_i64 as i128);
            return Some(174);
        }
        149 => {
            l.v44 = ((l.v56 as i64) as i128);
            l.v15 = 0_i64;
            return Some(150);
        }
        150 => {
            return Some(if true { 151 } else { 173 });
        }
        151 => {
            l.v16 = l.v15;
            l.v57 = ((l.v44 as i64) as i128);
            l.v34 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 152 } else { 156 });
        }
        152 => {
            l.v35 = (0_i64 as i128);
            l.v36 = (l.v16.wrapping_add(1_i64));
            l.v50 = ((l.v35 as i64) as i128);
            l.v52 = ((l.v35 as i64) as i128);
            l.v17 = l.v36;
            return Some(if (l.v36 >= (l.v31 as i64)) { 153 } else { 155 });
        }
        153 => {
            return Some(173);
        }
        154 => {
            return Some(155);
        }
        155 => {
            return Some(160);
        }
        156 => {
            l.v37 = (0_i64 as i128);
            l.v38 = (l.v16.wrapping_add(1_i64));
            l.v50 = ((l.v37 as i64) as i128);
            l.v52 = ((l.v37 as i64) as i128);
            l.v17 = l.v38;
            return Some(if (l.v38 >= (l.v31 as i64)) { 157 } else { 159 });
        }
        157 => {
            return Some(173);
        }
        158 => {
            return Some(159);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/5 | addr=0x1277d60 | source=crates/kr-ui/src/text.rs:412 | blocks=160..186
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1277d60_part4(l: &mut Locals1277D60, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            l.v45 = ((l.v52 as i64) as i128);
            l.v20 = (l.v34.wrapping_add(144_i64));
            l.v46 = l.v17;
            l.v18 = l.v46;
            l.v21 = l.v20;
            l.v53 = ((l.v45 as i64) as i128);
            return Some(161);
        }
        161 => {
            return Some(if (0_i64 == 1_i64) { 162 } else { 169 });
        }
        162 => {
            return Some(if (0_i64 == 0_i64) { 163 } else { 164 });
        }
        163 => {
            l.v24 = (0_i64 as i128);
            return Some(165);
        }
        164 => {
            l.v24 = (0_i64 as i128);
            return Some(165);
        }
        165 => {
            l.v45 = (0_i64 as i128);
            l.v46 = (l.v18.wrapping_add(1_i64));
            l.v50 = ((l.v45 as i64) as i128);
            l.v20 = (l.v21.wrapping_add(96_i64));
            return Some(if ((l.v31 as i64) == l.v46) { 166 } else { 168 });
        }
        166 => {
            return None;
        }
        167 => {
            return Some(168);
        }
        168 => {
            l.v18 = l.v46;
            l.v21 = l.v20;
            l.v53 = ((l.v45 as i64) as i128);
            return Some(161);
        }
        169 => {
            l.v41 = (0_i64 as i128);
            l.v42 = (0_i64 as i128);
            l.v43 = (0_i64 as i128);
            l.v44 = (0_i64 as i128);
            l.v48 = ((l.v43 as i64) as i128);
            l.v15 = l.v18;
            return Some(if (l.v18 >= (l.v31 as i64)) { 170 } else { 172 });
        }
        170 => {
            return None;
        }
        171 => {
            return Some(172);
        }
        172 => {
            return Some(150);
        }
        173 => {
            l.v51 = ((l.v50 as i64) as i128);
            l.v39 = (0_i64 as i128);
            l.v40 = (0_i64 as i128);
            l.v48 = (0_i64 as i128);
            return Some(174);
        }
        174 => {
            l.v32 = (l.v19.wrapping_add(32_i64));
            l.v33 = (0_i64 as i128);
            l.v47 = ((l.v48 as i64) as i128);
            return Some(if (l.v32 == 0_i64) { 175 } else { 177 });
        }
        175 => {
            return Some(178);
        }
        176 => {
            return Some(177);
        }
        177 => {
            return Some(146);
        }
        178 => {
            return Some(179);
        }
        179 => {
            l.v30 = (l.v22.wrapping_add(56_i64));
            l.v54 = (0_i64 as i128);
            l.v49 = ((l.v47 as i64) as i128);
            return Some(139);
        }
        180 => {
            return Some(181);
        }
        181 => {
            l.v58 = ((l.v49 as i64) as i128);
            // v11++;
            l.v23 = 1_i64;
            return Some(96);
        }
        182 => {
            return Some(183);
        }
        183 => {
            l.result = l.v23;
            l.v7 = 0_i64;
            return Some(184);
        }
        184 => {
            // *v4 = v7;
            l._ret = l.result;
            return None;
        }
        185 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x1277d60 | size=685B | source=crates/kr-ui/src/text.rs:412
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_1277d60(a1: i64, a2: i64) -> i64 {
    let mut l = Locals1277D60 {
        a1,
        a2,
        result: 0_i64,
        v1: 0_i128,
        v10: 0_i32,
        v11: 0_i64,
        v12: 0_i128,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v2: 0_i128,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i128,
        v25: 0_i64,
        v26: 0_i128,
        v27: 0_i128,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i128,
        v30: 0_i64,
        v31: 0_u64,
        v32: 0_i64,
        v33: 0_i128,
        v34: 0_i64,
        v35: 0_i128,
        v36: 0_i64,
        v37: 0_i128,
        v38: 0_i64,
        v39: 0_i128,
        v4: 0_i64,
        v40: 0_i128,
        v41: 0_i128,
        v42: 0_i128,
        v43: 0_i128,
        v44: 0_i128,
        v45: 0_i128,
        v46: 0_i64,
        v47: 0_i128,
        v48: 0_i128,
        v49: 0_i128,
        v5: 0_i128,
        v50: 0_i128,
        v51: 0_i128,
        v52: 0_i128,
        v53: 0_i128,
        v54: 0_i128,
        v55: 0_i128,
        v56: 0_i128,
        v57: 0_i128,
        v58: 0_i128,
        v6: 0_i64,
        v7: 0_i64,
        v8: 0_i64,
        v9: 0_i128,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_1277d60_part0(&mut l, _pc),
            1 => sub_1277d60_part1(&mut l, _pc),
            2 => sub_1277d60_part2(&mut l, _pc),
            3 => sub_1277d60_part3(&mut l, _pc),
            4 => sub_1277d60_part4(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x1278010 | source=crates/kr-ui/src/text.rs:412 | blocks=140 | chunks=4
#[allow(dead_code)]
struct Locals1278010 {
    a1: i64,
    a2: i64,
    result: i64,
    v1: i128,
    v10: i128,
    v11: i64,
    v12: u64,
    v13: i64,
    v14: i128,
    v15: i128,
    v16: i128,
    v17: i128,
    v18: i128,
    v19: i128,
    v2: i128,
    v20: i128,
    v21: i64,
    v22: i128,
    v23: i32,
    v24: i64,
    v25: i128,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: i128,
    v30: i64,
    v31: i128,
    v32: i128,
    v33: i64,
    v34: i64,
    v35: i128,
    v36: i128,
    v37: i128,
    v38: i128,
    v39: i128,
    v4: i64,
    v40: i128,
    v41: i128,
    v42: i128,
    v43: i128,
    v44: i64,
    v45: i64,
    v46: i128,
    v47: i128,
    v48: i128,
    v49: i128,
    v5: i128,
    v50: i64,
    v51: i64,
    v52: i128,
    v53: i128,
    v6: i64,
    v7: i64,
    v8: i64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/4 | addr=0x1278010 | source=crates/kr-ui/src/text.rs:412 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1278010_part0(l: &mut Locals1278010, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v2 = ((l.v1 as i64) as i128);
            return Some(if (0_i64 != 0_i64) { 1 } else { 3 });
        }
        1 => {
            l._ret = 0_i64;
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v3 = (0_i64 as i128);
            return Some(if (0_i64 != 0_i64) { 4 } else { 6 });
        }
        4 => {
            // __asm_ucomiss(__asm_movss(*(int32_t *)(*(int64_t *)(a1 + 304) + 20)), v3);
            l._ret = 0_i64;
            return None;
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v4 = (l.a2.wrapping_add(16_i64));
            return Some(if (0_i64 != 0_i64) { 7 } else { 9 });
        }
        7 => {
            l._ret = 0_i64;
            return None;
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v5 = (0_i64 as i128);
            // *v4 = -1;
            l.v6 = 0_i64;
            return Some(if (l.v6 == 0_i64) { 10 } else { 11 });
        }
        10 => {
            // __asm_xorps(v3, v3);
            l.result = 1_i64;
            l.v9 = 0_i64;
            return Some(122);
        }
        11 => {
            l.v21 = 0_i64;
            l.v22 = (0_i64 as i128);
            l.v23 = (0_i64 as i32);
            l.v24 = 0_i64;
            l.v25 = (0_i64 as i128);
            l.v26 = 0_i64;
            l.v27 = 0_i64;
            return Some(if (l.v27 == 0_i64) { 12 } else { 13 });
        }
        12 => {
            l.v38 = (0_i64 as i128);
            return Some(64);
        }
        13 => {
            l.v30 = 0_i64;
            l.v31 = (0_i64 as i128);
            l.v10 = (0_i64 as i128);
            l.v32 = (0_i64 as i128);
            l.v37 = ((l.v31 as i64) as i128);
            l.v34 = l.v30;
            return Some(14);
        }
        14 => {
            return Some(if true { 15 } else { 63 });
        }
        15 => {
            l.v29 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 16 } else { 18 });
        }
        16 => {
            return Some(121);
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v33 = 0_i64;
            return Some(19);
        }
        19 => {
            return Some(if true { 20 } else { 59 });
        }
        20 => {
            l.v15 = ((l.v37 as i64) as i128);
            l.v28 = l.v33;
            return Some(if (l.v28 == 0_i64) { 21 } else { 23 });
        }
        21 => {
            return None;
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v11 = (l.v28.wrapping_add(32_i64));
            return Some(24);
        }
        24 => {
            return Some(if (0_i64 != 0_i64) { 25 } else { 29 });
        }
        25 => {
            l.v28 = l.v11;
            return Some(if (l.v28 == 0_i64) { 26 } else { 28 });
        }
        26 => {
            return None;
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v11 = (l.v28.wrapping_add(32_i64));
            return Some(24);
        }
        29 => {
            l.v12 = (0_i64 as u64);
            l.v20 = (0_i64 as i128);
            return Some(if ((l.v12 as i64) == 0_i64) { 30 } else { 32 });
        }
        30 => {
            return Some(133);
        }
        31 => {
            return Some(58);
        }
        32 => {
            l.v13 = 0_i64;
            return Some(if ((l.v12 as i64) != 1_i64) { 33 } else { 55 });
        }
        33 => {
            l.v18 = (0_i64 as i128);
            l.v7 = 0_i64;
            return Some(34);
        }
        34 => {
            return Some(if true { 35 } else { 49 });
        }
        35 => {
            l.v8 = (l.v13.wrapping_add(156_i64));
            return Some(if (0_i64 != 0_i64) { 36 } else { 42 });
        }
        36 => {
            l.v35 = (0_i64 as i128);
            l.v16 = ((l.v35 as i64) as i128);
            l.v17 = ((l.v35 as i64) as i128);
            return Some(if (0_i64 == 0_i64) { 37 } else { 39 });
        }
        37 => {
            return Some(124);
        }
        38 => {
            return Some(41);
        }
        39 => {
            return Some(126);
        }
        _ => None,
    }
}

// split-helper 2/4 | addr=0x1278010 | source=crates/kr-ui/src/text.rs:412 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1278010_part1(l: &mut Locals1278010, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(48);
        }
        42 => {
            l.v36 = (0_i64 as i128);
            l.v16 = ((l.v36 as i64) as i128);
            l.v17 = ((l.v36 as i64) as i128);
            return Some(if (0_i64 == 0_i64) { 43 } else { 45 });
        }
        43 => {
            return Some(124);
        }
        44 => {
            return Some(47);
        }
        45 => {
            return Some(126);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(34);
        }
        49 => {
            l.v19 = ((l.v14 as i64) as i128);
            l.v20 = ((l.v14 as i64) as i128);
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v12 as i64).wrapping_rem(_d) } }) == 0_i64) { 50 } else { 52 });
        }
        50 => {
            return Some(133);
        }
        51 => {
            return Some(54);
        }
        52 => {
            return Some(135);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(57);
        }
        55 => {
            l.v19 = (0_i64 as i128);
            return Some(135);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(19);
        }
        59 => {
            // v34 += 56;
            l.v37 = ((l.v15 as i64) as i128);
            l.v38 = ((l.v15 as i64) as i128);
            return Some(if (l.v34 == 0_i64) { 60 } else { 62 });
        }
        60 => {
            return Some(63);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(14);
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v39 = ((l.v38 as i64) as i128);
            // v24++;
            l.v29 = 1_i64;
            return Some(65);
        }
        65 => {
            return Some(if (l.v24 != l.v6) { 66 } else { 120 });
        }
        66 => {
            l.v25 = (0_i64 as i128);
            l.v26 = 0_i64;
            l.v27 = 0_i64;
            return Some(if (l.v27 == 0_i64) { 67 } else { 68 });
        }
        67 => {
            l.v38 = (0_i64 as i128);
            return Some(119);
        }
        68 => {
            l.v30 = 0_i64;
            l.v31 = (0_i64 as i128);
            l.v10 = (0_i64 as i128);
            l.v32 = (0_i64 as i128);
            l.v37 = ((l.v31 as i64) as i128);
            l.v34 = l.v30;
            return Some(69);
        }
        69 => {
            return Some(if true { 70 } else { 118 });
        }
        70 => {
            l.v29 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 71 } else { 73 });
        }
        71 => {
            return Some(121);
        }
        72 => {
            return Some(73);
        }
        73 => {
            l.v33 = 0_i64;
            return Some(74);
        }
        74 => {
            return Some(if true { 75 } else { 114 });
        }
        75 => {
            l.v15 = ((l.v37 as i64) as i128);
            l.v28 = l.v33;
            return Some(if (l.v28 == 0_i64) { 76 } else { 78 });
        }
        76 => {
            return None;
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v11 = (l.v28.wrapping_add(32_i64));
            return Some(79);
        }
        79 => {
            return Some(if (0_i64 != 0_i64) { 80 } else { 84 });
        }
        _ => None,
    }
}

// split-helper 3/4 | addr=0x1278010 | source=crates/kr-ui/src/text.rs:412 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1278010_part2(l: &mut Locals1278010, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            l.v28 = l.v11;
            return Some(if (l.v28 == 0_i64) { 81 } else { 83 });
        }
        81 => {
            return None;
        }
        82 => {
            return Some(83);
        }
        83 => {
            l.v11 = (l.v28.wrapping_add(32_i64));
            return Some(79);
        }
        84 => {
            l.v12 = (0_i64 as u64);
            l.v20 = (0_i64 as i128);
            return Some(if ((l.v12 as i64) == 0_i64) { 85 } else { 87 });
        }
        85 => {
            return Some(133);
        }
        86 => {
            return Some(113);
        }
        87 => {
            l.v13 = 0_i64;
            return Some(if ((l.v12 as i64) != 1_i64) { 88 } else { 110 });
        }
        88 => {
            l.v18 = (0_i64 as i128);
            l.v7 = 0_i64;
            return Some(89);
        }
        89 => {
            return Some(if true { 90 } else { 104 });
        }
        90 => {
            l.v8 = (l.v13.wrapping_add(156_i64));
            return Some(if (0_i64 != 0_i64) { 91 } else { 97 });
        }
        91 => {
            l.v35 = (0_i64 as i128);
            l.v16 = ((l.v35 as i64) as i128);
            l.v17 = ((l.v35 as i64) as i128);
            return Some(if (0_i64 == 0_i64) { 92 } else { 94 });
        }
        92 => {
            return Some(124);
        }
        93 => {
            return Some(96);
        }
        94 => {
            return Some(126);
        }
        95 => {
            return Some(96);
        }
        96 => {
            return Some(103);
        }
        97 => {
            l.v36 = (0_i64 as i128);
            l.v16 = ((l.v36 as i64) as i128);
            l.v17 = ((l.v36 as i64) as i128);
            return Some(if (0_i64 == 0_i64) { 98 } else { 100 });
        }
        98 => {
            return Some(124);
        }
        99 => {
            return Some(102);
        }
        100 => {
            return Some(126);
        }
        101 => {
            return Some(102);
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(89);
        }
        104 => {
            l.v19 = ((l.v14 as i64) as i128);
            l.v20 = ((l.v14 as i64) as i128);
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v12 as i64).wrapping_rem(_d) } }) == 0_i64) { 105 } else { 107 });
        }
        105 => {
            return Some(133);
        }
        106 => {
            return Some(109);
        }
        107 => {
            return Some(135);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(112);
        }
        110 => {
            l.v19 = (0_i64 as i128);
            return Some(135);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(74);
        }
        114 => {
            // v34 += 56;
            l.v37 = ((l.v15 as i64) as i128);
            l.v38 = ((l.v15 as i64) as i128);
            return Some(if (l.v34 == 0_i64) { 115 } else { 117 });
        }
        115 => {
            return Some(118);
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(69);
        }
        118 => {
            return Some(119);
        }
        119 => {
            l.v39 = ((l.v38 as i64) as i128);
            // v24++;
            l.v29 = 1_i64;
            return Some(65);
        }
        _ => None,
    }
}

// split-helper 4/4 | addr=0x1278010 | source=crates/kr-ui/src/text.rs:412 | blocks=120..140
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1278010_part3(l: &mut Locals1278010, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            l.result = l.v29;
            l.v9 = 0_i64;
            return Some(122);
        }
        122 => {
            // *v4 = v9;
            l._ret = l.result;
            return None;
        }
        123 => {
            return Some(124);
        }
        124 => {
            l.v40 = ((l.v16 as i64) as i128);
            l.v41 = (0_i64 as i128);
            return Some(128);
        }
        125 => {
            return Some(126);
        }
        126 => {
            l.v40 = ((l.v17 as i64) as i128);
            l.v41 = (0_i64 as i128);
            return Some(128);
        }
        127 => {
            return Some(128);
        }
        128 => {
            l.v42 = (0_i64 as i128);
            l.v43 = (0_i64 as i128);
            l.v14 = (0_i64 as i128);
            l.v44 = (l.v7.wrapping_add(2_i64));
            l.v18 = ((l.v14 as i64) as i128);
            l.v45 = (l.v8.wrapping_add(192_i64));
            l.v7 = l.v44;
            return Some(if (0_i64 == l.v44) { 129 } else { 131 });
        }
        129 => {
            return None;
        }
        130 => {
            return Some(131);
        }
        131 => {
            return None;
        }
        132 => {
            return Some(133);
        }
        133 => {
            l.v46 = ((l.v20 as i64) as i128);
            l.v47 = (0_i64 as i128);
            l.v48 = (0_i64 as i128);
            l.v49 = (0_i64 as i128);
            l.v50 = l.v11;
            return None;
        }
        134 => {
            return Some(135);
        }
        135 => {
            l.v51 = l.v13;
            return Some(if (0_i64 != 0_i64) { 136 } else { 137 });
        }
        136 => {
            l.v52 = (0_i64 as i128);
            return Some(138);
        }
        137 => {
            l.v52 = (0_i64 as i128);
            return Some(138);
        }
        138 => {
            l.v53 = (0_i64 as i128);
            l.v20 = (0_i64 as i128);
            return Some(133);
        }
        139 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x1278010 | size=660B | source=crates/kr-ui/src/text.rs:412
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_1278010(a1: i64, a2: i64) -> i64 {
    let mut l = Locals1278010 {
        a1,
        a2,
        result: 0_i64,
        v1: 0_i128,
        v10: 0_i128,
        v11: 0_i64,
        v12: 0_u64,
        v13: 0_i64,
        v14: 0_i128,
        v15: 0_i128,
        v16: 0_i128,
        v17: 0_i128,
        v18: 0_i128,
        v19: 0_i128,
        v2: 0_i128,
        v20: 0_i128,
        v21: 0_i64,
        v22: 0_i128,
        v23: 0_i32,
        v24: 0_i64,
        v25: 0_i128,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i128,
        v30: 0_i64,
        v31: 0_i128,
        v32: 0_i128,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i128,
        v36: 0_i128,
        v37: 0_i128,
        v38: 0_i128,
        v39: 0_i128,
        v4: 0_i64,
        v40: 0_i128,
        v41: 0_i128,
        v42: 0_i128,
        v43: 0_i128,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i128,
        v47: 0_i128,
        v48: 0_i128,
        v49: 0_i128,
        v5: 0_i128,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i128,
        v53: 0_i128,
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
            0 => sub_1278010_part0(&mut l, _pc),
            1 => sub_1278010_part1(&mut l, _pc),
            2 => sub_1278010_part2(&mut l, _pc),
            3 => sub_1278010_part3(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x1278910 | source=crates/kr-ui/src/text.rs:412 | blocks=223 | chunks=6
#[allow(dead_code)]
struct Locals1278910 {
    a1: i64,
    a2: i64,
    a4: i64,
    a5: u64,
    data: i64,
    data2: i64,
    n: u64,
    result: i64,
    result2: i64,
    v1: i128,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i128,
    v104: i128,
    v105: i128,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: i128,
    v112: i128,
    v113: i128,
    v114: i32,
    v115: i32,
    v116: i128,
    v117: i128,
    v118: i64,
    v119: i32,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i32,
    v134: i32,
    v135: i32,
    v136: i64,
    v137: i64,
    v138: i64,
    v139: i64,
    v14: u64,
    v140: i64,
    v141: u32,
    v142: u64,
    v143: i16,
    v144: i64,
    v145: i8,
    v146: i16,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: i32,
    v151: i64,
    v152: i64,
    v153: i128,
    v154: i64,
    v155: i8,
    v156: i64,
    v157: i8,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: i64,
    v161: i128,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: i64,
    v166: i64,
    v167: i64,
    v168: i64,
    v169: i128,
    v17: i64,
    v170: i128,
    v171: i32,
    v172: u32,
    v173: i64,
    v174: i64,
    v175: i32,
    v176: i64,
    v177: i64,
    v178: i64,
    v179: i32,
    v18: u64,
    v180: i64,
    v181: i64,
    v182: u64,
    v183: i64,
    v184: i64,
    v185: i128,
    v186: i128,
    v187: i128,
    v188: i64,
    v189: i64,
    v19: i128,
    v190: i64,
    v191: i64,
    v192: i128,
    v193: i128,
    v194: i128,
    v195: i32,
    v196: i64,
    v197: i128,
    v198: i128,
    v199: i64,
    v2: i128,
    v20: i128,
    v200: i64,
    v21: i128,
    v22: i128,
    v23: i128,
    v24: i128,
    v25: i128,
    v26: i128,
    v27: i128,
    v28: i64,
    v29: i64,
    v3: i32,
    v30: i128,
    v31: i128,
    v32: i128,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: i32,
    v40: i64,
    v41: i32,
    v42: i128,
    v43: i128,
    v44: i128,
    v45: i128,
    v46: i128,
    v47: i128,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i128,
    v51: i128,
    v52: i128,
    v53: i32,
    v54: i128,
    v55: i32,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: u64,
    v6: i64,
    v60: i128,
    v61: i128,
    v62: i128,
    v63: i128,
    v64: i128,
    v65: i128,
    v66: i64,
    v67: i128,
    v68: i128,
    v69: i128,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i128,
    v77: i64,
    v78: i128,
    v79: i128,
    v8: i64,
    v80: i128,
    v81: i128,
    v82: i128,
    v83: i128,
    v84: i128,
    v85: i128,
    v86: i64,
    v87: i128,
    v88: i128,
    v89: i128,
    v9: i64,
    v90: i32,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i128,
    v97: i128,
    v98: i128,
    v99: i64,
    _ret: i64,
}

// split-helper 1/6 | addr=0x1278910 | source=crates/kr-ui/src/text.rs:412 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1278910_part0(l: &mut Locals1278910, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v2 = ((l.v1 as i64) as i128);
            l.v4 = ((l.v3 as i64) as i32);
            l.v5 = 0_i64;
            l.v6 = (l.a2.wrapping_add(1_i64));
            l.v7 = l.a2;
            // *v7 = v6;
            return Some(if (l.v6 < 1_i64) { 1 } else { 3 });
        }
        1 => {
            l._ret = l.result;
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v8 = l.a2;
            l.v9 = 0_i64;
            l.v10 = l.a2;
            return Some(if (0_i64 == 0_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(75);
        }
        5 => {
            return Some(35);
        }
        6 => {
            l.data = (l.a2.wrapping_add(16_i64));
            return Some(if ((l.n as i64) < 17_i64) { 7 } else { 21 });
        }
        7 => {
            return Some(if ((l.n as i64) < 8_i64) { 8 } else { 18 });
        }
        8 => {
            return Some(if ((l.n as i64) < 4_i64) { 9 } else { 15 });
        }
        9 => {
            l.v11 = 1376283091369227076_i64;
            return Some(if ((l.n as i64) == 0_i64) { 10 } else { 12 });
        }
        10 => {
            return Some(181);
        }
        11 => {
            return Some(14);
        }
        12 => {
            // unsigned char v12 = *(char *)(n / 2 + data);
            // unsigned char v13 = *(char *)(n + a2 + 15);
            l.v11 = 0_i64;
            return Some(181);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(17);
        }
        15 => {
            l.v11 = 0_i64;
            return Some(181);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(20);
        }
        18 => {
            l.v11 = 0_i64;
            return Some(181);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(34);
        }
        21 => {
            l.v14 = (((l.n as i64).wrapping_sub(17_i64)) as u64);
            return Some(if ((l.v14 as i64) < 16_i64) { 22 } else { 24 });
        }
        22 => {
            l.v11 = 0_i64;
            return Some(181);
        }
        23 => {
            return Some(33);
        }
        24 => {
            l.v15 = 0_i64;
            return Some(25);
        }
        25 => {
            return Some(if (l.v15 != 2_i64) { 26 } else { 27 });
        }
        26 => {
            // v15 -= 2;
            return Some(25);
        }
        27 => {
            return Some(if (0_i64 != 0_i64) { 28 } else { 30 });
        }
        28 => {
            l.v11 = 0_i64;
            return Some(181);
        }
        29 => {
            return Some(32);
        }
        30 => {
            l.v11 = 0_i64;
            return Some(181);
        }
        31 => {
            return Some(32);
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
            l.v17 = (l.v16.wrapping_add(4294967295_i64));
            l.v18 = (0_i64 as u64);
            l.v20 = ((l.v19 as i64) as i128);
            l.v22 = ((l.v21 as i64) as i128);
            l.v24 = ((l.v23 as i64) as i128);
            l.v16 = 0_i64;
            l.v25 = ((l.v19 as i64) as i128);
            l.v26 = ((l.v21 as i64) as i128);
            l.v27 = ((l.v23 as i64) as i128);
            l.v29 = l.v28;
            return Some(if ((l.v18 as i64) == 0_i64) { 37 } else { 39 });
        }
        37 => {
            return Some(203);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(187);
        }
        _ => None,
    }
}

// split-helper 2/6 | addr=0x1278910 | source=crates/kr-ui/src/text.rs:412 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1278910_part1(l: &mut Locals1278910, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v49 = l.v48;
            l.v50 = ((l.v47 as i64) as i128);
            l.v51 = ((l.v46 as i64) as i128);
            l.v52 = ((l.v45 as i64) as i128);
            l.v19 = ((l.v52 as i64) as i128);
            l.v21 = ((l.v51 as i64) as i128);
            l.v23 = ((l.v50 as i64) as i128);
            l.v28 = l.v49;
            return Some(if (0_i64 == l.v9) { 42 } else { 50 });
        }
        42 => {
            l.v19 = ((l.v52 as i64) as i128);
            l.v21 = ((l.v51 as i64) as i128);
            l.v23 = ((l.v50 as i64) as i128);
            l.v28 = l.v49;
            return Some(if (0_i64 == (l.a5 as i64)) { 43 } else { 49 });
        }
        43 => {
            l.v53 = (0_i64 as i32);
            l.v54 = (0_i64 as i128);
            l.v55 = (0_i64 as i32);
            l.v56 = (l.v49.wrapping_sub(1_i64));
            // *v7 = v56;
            return Some(if (l.v56 == 0_i64) { 44 } else { 46 });
        }
        44 => {
            return Some(221);
        }
        45 => {
            return Some(48);
        }
        46 => {
            return Some(175);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(36);
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v58 = (l.v57.wrapping_add(4294967295_i64));
            l.v59 = (0_i64 as u64);
            l.v61 = ((l.v60 as i64) as i128);
            l.v63 = ((l.v62 as i64) as i128);
            l.v65 = ((l.v64 as i64) as i128);
            l.v66 = 0_i64;
            l.v67 = ((l.v60 as i64) as i128);
            l.v68 = ((l.v62 as i64) as i128);
            l.v69 = ((l.v64 as i64) as i128);
            return Some(if ((l.v59 as i64) == 0_i64) { 53 } else { 55 });
        }
        53 => {
            return Some(161);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(145);
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v87 = ((l.v85 as i64) as i128);
            l.v88 = ((l.v84 as i64) as i128);
            l.v89 = ((l.v83 as i64) as i128);
            l.v60 = ((l.v89 as i64) as i128);
            l.v62 = ((l.v88 as i64) as i128);
            l.v64 = ((l.v87 as i64) as i128);
            return Some(if (0_i64 == l.v9) { 58 } else { 66 });
        }
        58 => {
            l.v60 = ((l.v89 as i64) as i128);
            l.v62 = ((l.v88 as i64) as i128);
            l.v64 = ((l.v87 as i64) as i128);
            return Some(if (0_i64 == (l.a5 as i64)) { 59 } else { 65 });
        }
        59 => {
            l.v91 = l.v86;
            l.v92 = 0_i64;
            // *(int32_t *)(v70 - 8) = (int32_t)v92;
            l.v93 = (l.v91.wrapping_sub(1_i64));
            // *v7 = v93;
            return Some(if (l.v93 != 0_i64) { 60 } else { 62 });
        }
        60 => {
            return Some(175);
        }
        61 => {
            return Some(64);
        }
        62 => {
            return Some(221);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(52);
        }
        67 => {
            return Some(68);
        }
        68 => {
            l.v95 = l.v94;
            l.v98 = (0_i64 as i128);
            l.v99 = l.v95;
            l.v100 = 1_i64;
            return Some(if (0_i64 != 0_i64) { 69 } else { 71 });
        }
        69 => {
            return Some(172);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(73);
        }
        72 => {
            return Some(73);
        }
        73 => {
            l.v102 = (l.v101.wrapping_add(16_i64));
            l.v104 = ((l.v103 as i64) as i128);
            l.v105 = ((l.v96 as i64) as i128);
            l.v106 = l.v100;
            l.v107 = (l.v102.wrapping_add(l.v72));
            l.v108 = l.v99;
            l.v101 = l.v102;
            return Some(141);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v117 = ((l.v116 as i64) as i128);
            l.v118 = (l.v10.wrapping_sub(1_i64));
            // *v7 = v118;
            return Some(if (l.v118 == 0_i64) { 76 } else { 77 });
        }
        76 => {
            // function_15ef448(&v8);
            return Some(77);
        }
        77 => {
            l.v119 = (l.v5 as i32);
            l.v120 = 0_i64;
            l.v121 = 0_i64;
            l.v122 = 0_i64;
            l.v123 = 0_i64;
            l.v124 = (l.v123.wrapping_add(16_i64));
            return Some(if (0_i64 != 0_i64) { 78 } else { 80 });
        }
        78 => {
            // function_1726d0(&g27);
            l.v135 = ((l.v119 as i64) as i32);
            l.v128 = 0_i64;
            l.v125 = 2611923443488327891_i64;
            return Some(107);
        }
        79 => {
            return Some(106);
        }
        _ => None,
    }
}

// split-helper 3/6 | addr=0x1278910 | source=crates/kr-ui/src/text.rs:412 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1278910_part2(l: &mut Locals1278910, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            // *v124 = -1;
            l.v138 = 0_i64;
            l.v134 = ((l.v119 as i64) as i32);
            l.v127 = l.v138;
            l.v131 = 0_i64;
            return Some(if (l.v138 == 0_i64) { 81 } else { 83 });
        }
        81 => {
            return Some(109);
        }
        82 => {
            return Some(105);
        }
        83 => {
            l.v139 = 0_i64;
            l.v136 = 0_i64;
            l.v134 = ((l.v119 as i64) as i32);
            l.v127 = 0_i64;
            l.v131 = l.v139;
            return Some(if (l.v136 == 0_i64) { 84 } else { 86 });
        }
        84 => {
            return Some(109);
        }
        85 => {
            return Some(104);
        }
        86 => {
            l.v137 = 0_i64;
            l.v132 = l.v137;
            // function_185c230(&v8, &v132);
            l.v140 = l.v8;
            l.v141 = (0_i64 as u32);
            l.v142 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.a5 as i64).wrapping_rem(_d) } }) as u64);
            l.v143 = ((l.v141 as i64) as i16);
            l.v144 = 0_i64;
            l.v129 = (l.v141 as i64);
            return Some(if (0_i64 != 1_i64) { 87 } else { 101 });
        }
        87 => {
            l.v133 = ((l.v119 as i64) as i32);
            l.v126 = l.v144;
            l.v130 = (l.n as i64);
            return Some(if ((l.v145 as i64) != 1_i64) { 88 } else { 90 });
        }
        88 => {
            return Some(217);
        }
        89 => {
            return Some(100);
        }
        90 => {
            l.v146 = (l.v120 as i16);
            l.v147 = 0_i64;
            l.v133 = ((l.v119 as i64) as i32);
            l.v126 = l.v147;
            l.v130 = (l.n as i64);
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { l.v147.wrapping_rem(_d) } }) == 0_i64) { 91 } else { 93 });
        }
        91 => {
            return Some(217);
        }
        92 => {
            return Some(99);
        }
        93 => {
            l.v129 = 0_i64;
            l.v133 = ((l.v119 as i64) as i32);
            l.v126 = l.v147;
            l.v130 = (l.n as i64);
            return Some(if ((l.v146 as i64) != 0_i64) { 94 } else { 96 });
        }
        94 => {
            return Some(177);
        }
        95 => {
            return Some(98);
        }
        96 => {
            return Some(217);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(100);
        }
        100 => {
            return Some(103);
        }
        101 => {
            return Some(177);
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
            return Some(106);
        }
        106 => {
            return Some(107);
        }
        107 => {
            l.v148 = (l.a1.wrapping_add(816_i64));
            // function_1d5600(v148, a1 + (int64_t)"/lib64/ld-linux-x86-64.so.2");
            l.v149 = l.v148;
            l.v150 = ((l.v135 as i64) as i32);
            l.v151 = l.v128;
            l.v152 = l.v125;
            return Some(138);
        }
        108 => {
            return Some(109);
        }
        109 => {
            // *v124 = *v124 + 1;
            l.v178 = (l.v131.wrapping_add(1_i64));
            // *v7 = v178;
            l.result = l.v127;
            return Some(if (l.v178 < 1_i64) { 110 } else { 112 });
        }
        110 => {
            l._ret = l.result;
            return None;
        }
        111 => {
            return Some(112);
        }
        112 => {
            l.v179 = ((l.v134 as i64) as i32);
            l.v8 = l.a2;
            return Some(if ((l.n as i64) < 17_i64) { 113 } else { 124 });
        }
        113 => {
            l.v181 = (l.a2.wrapping_add(16_i64));
            return Some(if ((l.n as i64) < 8_i64) { 114 } else { 121 });
        }
        114 => {
            return Some(if ((l.n as i64) < 4_i64) { 115 } else { 118 });
        }
        115 => {
            l.v180 = 2611923443488327891_i64;
            return Some(if ((l.n as i64) != 0_i64) { 116 } else { 117 });
        }
        116 => {
            l.v180 = 0_i64;
            return Some(117);
        }
        117 => {
            return Some(119);
        }
        118 => {
            l.v180 = 0_i64;
            return Some(119);
        }
        119 => {
            return Some(209);
        }
        _ => None,
    }
}

// split-helper 4/6 | addr=0x1278910 | source=crates/kr-ui/src/text.rs:412 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1278910_part3(l: &mut Locals1278910, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(123);
        }
        121 => {
            l.v180 = 0_i64;
            return Some(209);
        }
        122 => {
            return Some(123);
        }
        123 => {
            return Some(137);
        }
        124 => {
            l.v182 = (((l.n as i64).wrapping_sub(17_i64)) as u64);
            return Some(if ((l.v182 as i64) < 16_i64) { 125 } else { 127 });
        }
        125 => {
            return Some(215);
        }
        126 => {
            return Some(136);
        }
        127 => {
            l.v183 = 0_i64;
            return Some(128);
        }
        128 => {
            return Some(if (l.v183 != 2_i64) { 129 } else { 130 });
        }
        129 => {
            // v183 -= 2;
            return Some(128);
        }
        130 => {
            return Some(if (0_i64 == 0_i64) { 131 } else { 133 });
        }
        131 => {
            return Some(215);
        }
        132 => {
            return Some(135);
        }
        133 => {
            return Some(215);
        }
        134 => {
            return Some(135);
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(137);
        }
        137 => {
            return Some(138);
        }
        138 => {
            l.v90 = ((l.v150 as i64) as i32);
            l.v71 = 0_i64;
            l.v73 = 0_i64;
            l.v153 = (0_i64 as i128);
            l.v104 = (0_i64 as i128);
            l.v105 = (0_i64 as i128);
            l.v106 = 0_i64;
            l.v107 = l.v151;
            l.v108 = l.v152;
            l.v101 = 0_i64;
            return Some(139);
        }
        139 => {
            return Some(if true { 140 } else { 171 });
        }
        140 => {
            return Some(141);
        }
        141 => {
            l.v109 = l.v108;
            l.v110 = l.v106;
            l.v111 = ((l.v105 as i64) as i128);
            l.v112 = ((l.v104 as i64) as i128);
            l.v72 = 0_i64;
            l.v113 = (0_i64 as i128);
            l.v114 = (0_i64 as i32);
            l.v67 = ((l.v112 as i64) as i128);
            l.v68 = ((l.v111 as i64) as i128);
            l.v69 = ((l.v113 as i64) as i128);
            return Some(if ((l.v114 as i64) != 0_i64) { 142 } else { 160 });
        }
        142 => {
            l.v61 = ((l.v112 as i64) as i128);
            l.v63 = ((l.v111 as i64) as i128);
            l.v65 = ((l.v113 as i64) as i128);
            l.v66 = (l.v114 as i64);
            return Some(143);
        }
        143 => {
            return Some(if true { 144 } else { 159 });
        }
        144 => {
            return Some(145);
        }
        145 => {
            l.v57 = l.v66;
            l.v70 = 0_i64;
            l.v74 = 0_i64;
            l.v75 = 0_i64;
            return Some(if (0_i64 == (l.n as i64)) { 146 } else { 152 });
        }
        146 => {
            l.v77 = 0_i64;
            l.v79 = (0_i64 as i128);
            l.v81 = (0_i64 as i128);
            l.v82 = (0_i64 as i128);
            l.v83 = ((l.v82 as i64) as i128);
            l.v84 = ((l.v81 as i64) as i128);
            l.v85 = ((l.v79 as i64) as i128);
            l.v86 = (l.v74.wrapping_add(16_i64));
            l.v60 = ((l.v82 as i64) as i128);
            l.v62 = ((l.v81 as i64) as i128);
            l.v64 = ((l.v79 as i64) as i128);
            return Some(if (l.v75 != 0_i64) { 147 } else { 149 });
        }
        147 => {
            return Some(52);
        }
        148 => {
            return Some(151);
        }
        149 => {
            return Some(57);
        }
        150 => {
            return Some(151);
        }
        151 => {
            return Some(158);
        }
        152 => {
            l.v83 = ((l.v61 as i64) as i128);
            l.v84 = ((l.v63 as i64) as i128);
            l.v85 = ((l.v65 as i64) as i128);
            l.v60 = ((l.v61 as i64) as i128);
            l.v62 = ((l.v63 as i64) as i128);
            l.v64 = ((l.v65 as i64) as i128);
            return Some(if (l.v74 == 0_i64) { 153 } else { 155 });
        }
        153 => {
            return Some(57);
        }
        154 => {
            return Some(157);
        }
        155 => {
            return Some(52);
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(158);
        }
        158 => {
            return Some(143);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/6 | addr=0x1278910 | source=crates/kr-ui/src/text.rs:412 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1278910_part4(l: &mut Locals1278910, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            l.v97 = ((l.v69 as i64) as i128);
            l.v96 = ((l.v68 as i64) as i128);
            l.v103 = ((l.v67 as i64) as i128);
            l.v94 = l.v109;
            return Some(if (l.v110 == 1_i64) { 162 } else { 164 });
        }
        162 => {
            return Some(68);
        }
        163 => {
            return Some(170);
        }
        164 => {
            l.v115 = (0_i64 as i32);
            l.v99 = l.v109;
            l.v100 = 0_i64;
            return Some(if ((l.v115 as i64) == 0_i64) { 165 } else { 167 });
        }
        165 => {
            return Some(73);
        }
        166 => {
            return Some(169);
        }
        167 => {
            l.v94 = 0_i64;
            return Some(68);
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(170);
        }
        170 => {
            return Some(139);
        }
        171 => {
            return Some(172);
        }
        172 => {
            l.v154 = (l.v95.wrapping_add(l.v71));
            l.v155 = (0_i64 as i8);
            l.v156 = l.v154;
            l.v157 = ((l.v155 as i64) as i8);
            l.v158 = l.v95;
            return Some(if ((l.v155 as i64) >= 0_i64) { 173 } else { 174 });
        }
        173 => {
            l.v159 = 0_i64;
            l.v160 = (l.v71.wrapping_add(l.v159));
            l.v156 = l.v160;
            l.v157 = (0_i64 as i8);
            l.v158 = l.v159;
            return Some(174);
        }
        174 => {
            // *v156 = 0;
            // *(char *)(v71 + 16 + (v158 - 16 & v73)) = 0;
            l.v161 = (0_i64 as i128);
            l.v162 = (l.a1.wrapping_add(832_i64));
            // *v162 = (int128_t)__asm_movdqu_103(__asm_psubq(__asm_movdqu(*v162), v161));
            l.v163 = 0_i64;
            l.result2 = (l.v71.wrapping_sub(l.v163));
            // *(int64_t *)(result2 - 16) = v120;
            // __asm_movups_95(*(int128_t *)(result2 - 32), __asm_movups((int128_t)v8));
            l.v164 = 0_i64;
            // *(int32_t *)(v71 - 8 - v163) = (int32_t)v164;
            return Some(175);
        }
        175 => {
            // __asm_movss(v90);
            l._ret = l.result2;
            return None;
        }
        176 => {
            return Some(177);
        }
        177 => {
            l.v165 = l.v129;
            // function_185a780(&v8, &v132);
            l.v166 = 0_i64;
            // function_185a780(&v167, &v132);
            l.v8 = l.v137;
            l.v169 = (0_i64 as i128);
            // __asm_movsd_101(v169);
            // function_185d700(&v8, v165);
            l.v170 = (0_i64 as i128);
            l.v171 = (0_i64 as i32);
            l.v172 = (((l.v171 as i64).wrapping_sub(1_i64)) as u32);
            l.v173 = 0_i64;
            l.v133 = ((l.v119 as i64) as i32);
            l.v126 = l.v173;
            l.v130 = l.v165;
            return Some(if (0_i64 != ({ let _d = 0_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } })) { 178 } else { 179 });
        }
        178 => {
            l.v133 = (0_i64 as i32);
            l.v126 = l.v173;
            l.v130 = l.v165;
            return Some(179);
        }
        179 => {
            return Some(217);
        }
        180 => {
            return Some(181);
        }
        181 => {
            l.v34 = 0_i64;
            l.v36 = 0_i64;
            l.v185 = (0_i64 as i128);
            l.v186 = (0_i64 as i128);
            l.v187 = (0_i64 as i128);
            l.v188 = 0_i64;
            l.v189 = 0_i64;
            l.v190 = l.v11;
            return Some(182);
        }
        182 => {
            return Some(if true { 183 } else { 207 });
        }
        183 => {
            l.v191 = l.v189;
            l.v192 = ((l.v187 as i64) as i128);
            l.v193 = ((l.v186 as i64) as i128);
            l.v35 = 0_i64;
            l.v194 = (0_i64 as i128);
            l.v195 = (0_i64 as i32);
            l.v25 = ((l.v193 as i64) as i128);
            l.v26 = ((l.v192 as i64) as i128);
            l.v27 = ((l.v194 as i64) as i128);
            l.v29 = l.v190;
            return Some(if ((l.v195 as i64) != 0_i64) { 184 } else { 202 });
        }
        184 => {
            l.v20 = ((l.v193 as i64) as i128);
            l.v22 = ((l.v192 as i64) as i128);
            l.v24 = ((l.v194 as i64) as i128);
            l.v16 = (l.v195 as i64);
            return Some(185);
        }
        185 => {
            return Some(if true { 186 } else { 201 });
        }
        186 => {
            return Some(187);
        }
        187 => {
            l.v30 = ((l.v24 as i64) as i128);
            l.v31 = ((l.v22 as i64) as i128);
            l.v32 = ((l.v20 as i64) as i128);
            l.v33 = 0_i64;
            l.v37 = 0_i64;
            l.v38 = 0_i64;
            return Some(if (0_i64 == (l.n as i64)) { 188 } else { 194 });
        }
        188 => {
            l.data2 = (l.v37.wrapping_add(16_i64));
            l.v39 = 0_i64;
            l.v40 = 0_i64;
            l.v41 = (0_i64 as i32);
            l.v42 = (0_i64 as i128);
            l.v43 = (0_i64 as i128);
            l.v44 = (0_i64 as i128);
            l.v45 = ((l.v44 as i64) as i128);
            l.v46 = ((l.v43 as i64) as i128);
            l.v47 = ((l.v42 as i64) as i128);
            l.v48 = l.data2;
            l.v19 = ((l.v44 as i64) as i128);
            l.v21 = ((l.v43 as i64) as i128);
            l.v23 = ((l.v42 as i64) as i128);
            l.v28 = l.data2;
            return Some(if ((l.v41 as i64) != 0_i64) { 189 } else { 191 });
        }
        189 => {
            return Some(36);
        }
        190 => {
            return Some(193);
        }
        191 => {
            return Some(41);
        }
        192 => {
            return Some(193);
        }
        193 => {
            return Some(200);
        }
        194 => {
            l.v45 = ((l.v32 as i64) as i128);
            l.v46 = ((l.v31 as i64) as i128);
            l.v47 = ((l.v30 as i64) as i128);
            l.v48 = l.a2;
            l.v19 = ((l.v32 as i64) as i128);
            l.v21 = ((l.v31 as i64) as i128);
            l.v23 = ((l.v30 as i64) as i128);
            l.v28 = l.v37;
            return Some(if (l.v37 == 0_i64) { 195 } else { 197 });
        }
        195 => {
            return Some(41);
        }
        196 => {
            return Some(199);
        }
        197 => {
            return Some(36);
        }
        198 => {
            return Some(199);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/6 | addr=0x1278910 | source=crates/kr-ui/src/text.rs:412 | blocks=200..223
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1278910_part5(l: &mut Locals1278910, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            return Some(185);
        }
        201 => {
            return Some(202);
        }
        202 => {
            return Some(203);
        }
        203 => {
            l.v196 = l.v29;
            l.v197 = ((l.v26 as i64) as i128);
            l.v198 = (0_i64 as i128);
            l.v116 = ((l.v197 as i64) as i128);
            l.v10 = l.v196;
            return Some(if (0_i64 != 0_i64) { 204 } else { 206 });
        }
        204 => {
            return Some(207);
        }
        205 => {
            return Some(206);
        }
        206 => {
            l.v199 = (l.v191.wrapping_add(16_i64));
            l.v186 = ((l.v25 as i64) as i128);
            l.v187 = ((l.v197 as i64) as i128);
            l.v188 = (l.v199.wrapping_add(l.v35));
            l.v189 = l.v199;
            l.v190 = l.v196;
            return Some(182);
        }
        207 => {
            return Some(75);
        }
        208 => {
            return Some(209);
        }
        209 => {
            l.v200 = l.v180;
            l.v135 = ((l.v179 as i64) as i32);
            l.v128 = 0_i64;
            l.v125 = l.v200;
            return Some(if (0_i64 == 0_i64) { 210 } else { 212 });
        }
        210 => {
            return Some(107);
        }
        211 => {
            return Some(214);
        }
        212 => {
            l.v149 = (l.a1.wrapping_add(816_i64));
            l.v150 = ((l.v179 as i64) as i32);
            l.v151 = 0_i64;
            l.v152 = l.v200;
            return Some(138);
        }
        213 => {
            return Some(214);
        }
        214 => {
            return Some(215);
        }
        215 => {
            l.v180 = 0_i64;
            return Some(209);
        }
        216 => {
            return Some(217);
        }
        217 => {
            l.v174 = l.v130;
            l.v175 = ((l.v133 as i64) as i32);
            l.v176 = l.v136;
            l.v177 = 0_i64;
            // *v176 = v177;
            l.v134 = ((l.v175 as i64) as i32);
            l.v127 = l.v126;
            l.v131 = l.v174;
            return Some(if (l.v177 == 0_i64) { 218 } else { 219 });
        }
        218 => {
            l.v134 = ((l.v175 as i64) as i32);
            l.v127 = 0_i64;
            l.v131 = l.v174;
            return Some(219);
        }
        219 => {
            return Some(109);
        }
        220 => {
            return Some(221);
        }
        221 => {
            l.v184 = 0_i64;
            return Some(175);
        }
        222 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x1278910 | size=2630B | source=crates/kr-ui/src/text.rs:412
// attributed_module=kr_ui::text | attr_crate=kr-ui | attr_source=crates/kr-ui/src/text.rs:412 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_1278910(a1: i64, a2: i64, n: u64, a4: i64, a5: u64) -> i64 {
    let mut l = Locals1278910 {
        a1,
        a2,
        a4,
        a5,
        data: 0_i64,
        data2: 0_i64,
        n,
        result: 0_i64,
        result2: 0_i64,
        v1: 0_i128,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i128,
        v104: 0_i128,
        v105: 0_i128,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i128,
        v112: 0_i128,
        v113: 0_i128,
        v114: 0_i32,
        v115: 0_i32,
        v116: 0_i128,
        v117: 0_i128,
        v118: 0_i64,
        v119: 0_i32,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i32,
        v134: 0_i32,
        v135: 0_i32,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_u64,
        v140: 0_i64,
        v141: 0_u32,
        v142: 0_u64,
        v143: 0_i16,
        v144: 0_i64,
        v145: 0_i8,
        v146: 0_i16,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i32,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i128,
        v154: 0_i64,
        v155: 0_i8,
        v156: 0_i64,
        v157: 0_i8,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i128,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i128,
        v17: 0_i64,
        v170: 0_i128,
        v171: 0_i32,
        v172: 0_u32,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i32,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_i32,
        v18: 0_u64,
        v180: 0_i64,
        v181: 0_i64,
        v182: 0_u64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i128,
        v186: 0_i128,
        v187: 0_i128,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0_i128,
        v190: 0_i64,
        v191: 0_i64,
        v192: 0_i128,
        v193: 0_i128,
        v194: 0_i128,
        v195: 0_i32,
        v196: 0_i64,
        v197: 0_i128,
        v198: 0_i128,
        v199: 0_i64,
        v2: 0_i128,
        v20: 0_i128,
        v200: 0_i64,
        v21: 0_i128,
        v22: 0_i128,
        v23: 0_i128,
        v24: 0_i128,
        v25: 0_i128,
        v26: 0_i128,
        v27: 0_i128,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i32,
        v30: 0_i128,
        v31: 0_i128,
        v32: 0_i128,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i32,
        v40: 0_i64,
        v41: 0_i32,
        v42: 0_i128,
        v43: 0_i128,
        v44: 0_i128,
        v45: 0_i128,
        v46: 0_i128,
        v47: 0_i128,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i128,
        v51: 0_i128,
        v52: 0_i128,
        v53: 0_i32,
        v54: 0_i128,
        v55: 0_i32,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_u64,
        v6: 0_i64,
        v60: 0_i128,
        v61: 0_i128,
        v62: 0_i128,
        v63: 0_i128,
        v64: 0_i128,
        v65: 0_i128,
        v66: 0_i64,
        v67: 0_i128,
        v68: 0_i128,
        v69: 0_i128,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i128,
        v77: 0_i64,
        v78: 0_i128,
        v79: 0_i128,
        v8: 0_i64,
        v80: 0_i128,
        v81: 0_i128,
        v82: 0_i128,
        v83: 0_i128,
        v84: 0_i128,
        v85: 0_i128,
        v86: 0_i64,
        v87: 0_i128,
        v88: 0_i128,
        v89: 0_i128,
        v9: 0_i64,
        v90: 0_i32,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i128,
        v97: 0_i128,
        v98: 0_i128,
        v99: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_1278910_part0(&mut l, _pc),
            1 => sub_1278910_part1(&mut l, _pc),
            2 => sub_1278910_part2(&mut l, _pc),
            3 => sub_1278910_part3(&mut l, _pc),
            4 => sub_1278910_part4(&mut l, _pc),
            5 => sub_1278910_part5(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=native-exact | addr=0x1289aa0 | size=1594B | source=crates/kr-ui/src/text.rs:412 | panic_locs=1
// attributed_module=kr_ui::text | attr_crate=kr-ui | attr_source=crates/kr-ui/src/text.rs:412 | confidence=high
pub fn sub_1289aa0() {
    todo!()
}

// evidence=native-exact | addr=0x128ecc0 | size=5736B | source=crates/kr-ui/src/text.rs:412 | panic_locs=2
// attributed_module=kr_ui::text | attr_crate=kr-ui | attr_source=crates/kr-ui/src/text.rs:502 | confidence=high
pub fn sub_128ecc0() {
    todo!()
}

// evidence=native-exact | addr=0x1293c60 | size=3231B | source=crates/kr-ui/src/text.rs:412 | panic_locs=1
pub fn sub_1293c60() {
    todo!()
}

// evidence=retdec-exact | addr=0xbd3ac0 | size=512B | source=crates/kr-ui/src/text.rs:412
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_bd3ac0(a1: i64, a2: i64, a3: i64, a4: i64) -> i64 {
    let mut dest_mem: i64 = 0_i64;
    let mut result: i64 = 0_i64;
    let mut result2: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i128 = 0_i128;
    let mut v4: i128 = 0_i128;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    v1 = (a2.wrapping_add(520_i64));
    v2 = 0_i64;
    if (0_i64 != 0_i64) {
        return 0_i64;
    }
    v4 = (0_i64 as i128);
    // *v2 = -1;
    // __asm_movaps(v4);
    // __asm_mulss(v4, 0x3f99999a);
    // function_393440(&v5);
    // *v2 = *v2 + 1;
    v6 = (a2.wrapping_add(560_i64));
    result = 0_i64;
    v7 = result;
    v8 = 0_i64;
    // *v7 = v8;
    if (v8 < 1_i64) {
        return result;
    }
    v9 = 0_i64;
    v10 = v9;
    v11 = 0_i64;
    // function_393610(&v5, a3, a4, &v11, 255);
    v12 = 0_i64;
    v13 = (v12.wrapping_add(16_i64));
    if (0_i64 != 0_i64) {
        return 0_i64;
    }
    // *v13 = -1;
    // function_391c20(&v5, v12 + 24);
    // *v13 = *v13 + 1;
    dest_mem = 0_i64;
    v14 = v9;
    v15 = 0_i64;
    // *v14 = v15;
    result2 = dest_mem;
    if (v15 == 0_i64) {
        result2 = 0_i64;
    }
    return result2;
    0_i64
}

// evidence=native-exact | addr=0x1294900 | size=1494B | source=crates/kr-ui/src/text.rs:431 | panic_locs=1
// attributed_module=kr_ui::text | attr_crate=kr-ui | attr_source=crates/kr-ui/src/text.rs:431 | confidence=high
pub fn sub_1294900() {
    todo!()
}

// evidence=native-exact | addr=0x128e730 | size=1424B | source=crates/kr-ui/src/text.rs:436 | panic_locs=2
// attributed_module=kr_ui::text | attr_crate=kr-ui | attr_source=crates/kr-ui/src/text.rs:436 | confidence=high
pub fn sub_128e730() {
    todo!()
}

// split-locals | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=1186 | chunks=30
#[allow(dead_code)]
struct Locals12FF720 {
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: i64,
    data: i64,
    data2: i64,
    data3: i64,
    data4: i64,
    data5: i64,
    fd: i32,
    fd2: i32,
    fd3: i32,
    fd4: i32,
    mem: i64,
    mem10: Vec<u8>,
    mem11: i64,
    mem12: Vec<u8>,
    mem13: Vec<u8>,
    mem14: i64,
    mem15: i64,
    mem16: Vec<u8>,
    mem17: Vec<u8>,
    mem2: Vec<u8>,
    mem3: Vec<u8>,
    mem4: Vec<u8>,
    mem5: Vec<u8>,
    mem6: Vec<u8>,
    mem7: Vec<u8>,
    mem8: i64,
    mem9: Vec<u8>,
    n: i32,
    n2: i64,
    result2: i64,
    size: i64,
    size10: i32,
    size11: i32,
    size12: i32,
    size13: i32,
    size14: i32,
    size15: i32,
    size2: i32,
    size3: i32,
    size4: i32,
    size5: i64,
    size6: i64,
    size7: i64,
    size8: i32,
    size9: i32,
    v1: i128,
    v10: i64,
    v100: i128,
    v1000: i64,
    v1001: i64,
    v1002: i64,
    v1003: i128,
    v1004: i128,
    v1005: i128,
    v1006: i128,
    v1007: i128,
    v1008: i128,
    v1009: i64,
    v101: i128,
    v1010: i128,
    v1011: i64,
    v1012: i64,
    v1013: i128,
    v1014: i128,
    v1015: i32,
    v1016: i64,
    v1017: i64,
    v1018: i128,
    v1019: i64,
    v102: i64,
    v1020: u64,
    v1021: i64,
    v1022: i64,
    v1023: i64,
    v1024: i64,
    v1025: i64,
    v1026: i64,
    v1027: i64,
    v1028: i64,
    v1029: i64,
    v103: i64,
    v1030: i64,
    v1031: i64,
    v1032: i64,
    v1033: i64,
    v1034: i64,
    v1035: i64,
    v1036: i64,
    v1037: u64,
    v1038: i64,
    v1039: i64,
    v104: u64,
    v1040: i64,
    v1041: i64,
    v1042: i64,
    v1043: i64,
    v1044: i64,
    v1045: i64,
    v1046: i64,
    v1047: i32,
    v1048: i128,
    v1049: i32,
    v105: i64,
    v1050: i64,
    v1051: i64,
    v1052: i64,
    v1053: i64,
    v1054: i64,
    v1055: i32,
    v1056: i64,
    v1057: i64,
    v1058: i64,
    v1059: i64,
    v106: i64,
    v1060: i64,
    v1061: i64,
    v1062: i64,
    v1063: i64,
    v1064: i64,
    v1065: i64,
    v1066: i64,
    v1067: i64,
    v1068: i64,
    v1069: i64,
    v107: i64,
    v1070: i64,
    v1071: i64,
    v1072: i64,
    v1073: u64,
    v1074: i64,
    v1075: i64,
    v1076: i64,
    v1077: i64,
    v1078: i64,
    v1079: i64,
    v108: i64,
    v1080: i64,
    v1081: i64,
    v1082: u64,
    v1083: i64,
    v1084: i64,
    v1085: i64,
    v1086: i64,
    v1087: i64,
    v1088: i64,
    v1089: i64,
    v109: i64,
    v1090: i64,
    v1091: i64,
    v1092: i64,
    v1093: i64,
    v1094: i64,
    v1095: i64,
    v1096: i64,
    v1097: i64,
    v1098: i64,
    v1099: i64,
    v11: i64,
    v110: u32,
    v1100: i64,
    v1101: i64,
    v1102: i64,
    v1103: i64,
    v1104: i64,
    v1105: i64,
    v1106: i64,
    v1107: i64,
    v1108: i64,
    v1109: i64,
    v111: i128,
    v1110: i64,
    v1111: i64,
    v1112: i64,
    v1113: i128,
    v1114: i32,
    v1115: i64,
    v1116: u64,
    v1117: u32,
    v1118: u64,
    v1119: i64,
    v112: i128,
    v1120: i64,
    v1121: i64,
    v1122: i64,
    v1123: i32,
    v1124: i64,
    v1125: i64,
    v1126: i64,
    v1127: i64,
    v1128: i64,
    v1129: i64,
    v113: i128,
    v1130: i128,
    v1131: i64,
    v1132: i64,
    v1133: i64,
    v1134: i64,
    v1135: i64,
    v1136: i64,
    v1137: i128,
    v1138: i64,
    v1139: i64,
    v114: i128,
    v1140: i64,
    v1141: i64,
    v1142: i128,
    v1143: i128,
    v1144: i128,
    v1145: i32,
    v1146: i64,
    v1147: i64,
    v1148: i64,
    v1149: i64,
    v115: i128,
    v1150: i64,
    v1151: i64,
    v1152: i64,
    v1153: i64,
    v1154: i64,
    v1155: i64,
    v1156: i64,
    v1157: i64,
    v1158: i64,
    v1159: i64,
    v116: i128,
    v1160: i64,
    v1161: i64,
    v1162: i64,
    v1163: i128,
    v1164: i64,
    v1165: i64,
    v1166: i64,
    v1167: i64,
    v1168: i64,
    v1169: i64,
    v117: i128,
    v1170: i64,
    v1171: i64,
    v1172: i64,
    v1173: i64,
    v1174: i64,
    v1175: i64,
    v1176: i64,
    v1177: i32,
    v1178: i64,
    v1179: i64,
    v118: i128,
    v1180: i64,
    v1181: i64,
    v1182: i64,
    v1183: u32,
    v1184: i64,
    v1185: i64,
    v1186: i32,
    v1187: i64,
    v1188: i64,
    v1189: i64,
    v119: i64,
    v1190: i64,
    v1191: u64,
    v1192: i64,
    v1193: i64,
    v1194: i64,
    v1195: i64,
    v1196: i64,
    v1197: i64,
    v1198: i64,
    v1199: i64,
    v12: i64,
    v120: i64,
    v1200: i32,
    v1201: i64,
    v1202: i64,
    v1203: i64,
    v1204: i64,
    v1205: i64,
    v1206: i64,
    v1207: u64,
    v1208: i64,
    v1209: i64,
    v121: i64,
    v1210: i64,
    v1211: i64,
    v1212: i64,
    v1213: i64,
    v1214: i64,
    v1215: i64,
    v1216: i64,
    v1217: i64,
    v1218: i64,
    v1219: u64,
    v122: i64,
    v123: u32,
    v124: i64,
    v125: i64,
    v126: i128,
    v127: i128,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: i64,
    v137: i32,
    v138: i32,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: i128,
    v142: i128,
    v143: i128,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: i16,
    v151: i16,
    v152: i64,
    v153: i64,
    v154: i128,
    v155: i128,
    v156: i128,
    v157: i128,
    v158: i128,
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
    v168: i128,
    v169: i128,
    v17: i64,
    v170: i128,
    v171: i64,
    v172: i128,
    v173: i64,
    v174: i128,
    v175: i32,
    v176: i64,
    v177: i16,
    v178: i64,
    v179: i128,
    v18: i64,
    v180: i128,
    v181: i128,
    v182: i128,
    v183: i64,
    v184: i128,
    v185: i128,
    v186: i64,
    v187: i128,
    v188: i128,
    v189: i64,
    v19: i64,
    v190: i128,
    v191: i64,
    v192: i64,
    v193: i64,
    v194: i64,
    v195: i64,
    v196: i64,
    v197: i64,
    v198: i64,
    v199: i64,
    v2: i128,
    v20: i64,
    v200: i64,
    v201: i64,
    v202: i128,
    v203: i128,
    v204: i64,
    v205: i64,
    v206: i64,
    v207: i64,
    v208: i64,
    v209: i64,
    v21: i64,
    v210: i64,
    v211: i64,
    v212: u64,
    v213: i128,
    v214: i128,
    v215: i128,
    v216: i128,
    v217: i128,
    v218: i64,
    v219: i64,
    v22: i64,
    v220: i64,
    v221: i32,
    v222: i128,
    v223: i128,
    v224: i128,
    v225: i128,
    v226: i128,
    v227: i128,
    v228: i64,
    v229: i64,
    v23: i64,
    v230: i64,
    v231: i64,
    v232: i64,
    v233: i64,
    v234: i64,
    v235: i32,
    v236: i64,
    v237: i16,
    v238: i16,
    v239: i64,
    v24: i64,
    v240: i64,
    v241: i32,
    v242: i32,
    v243: i64,
    v244: i64,
    v245: i64,
    v246: i64,
    v247: i64,
    v248: i64,
    v249: i64,
    v25: i16,
    v250: i128,
    v251: i128,
    v252: i128,
    v253: i128,
    v254: i128,
    v255: i128,
    v256: i64,
    v257: i64,
    v258: i64,
    v259: i64,
    v26: i64,
    v260: i64,
    v261: i64,
    v262: i64,
    v263: i64,
    v264: i64,
    v265: i64,
    v266: i32,
    v267: i16,
    v268: i64,
    v269: i32,
    v27: i64,
    v270: i64,
    v271: i64,
    v272: i64,
    v273: i64,
    v274: i128,
    v275: i128,
    v276: i128,
    v277: i64,
    v278: i64,
    v279: i64,
    v28: i64,
    v280: i64,
    v281: i64,
    v282: i64,
    v283: i64,
    v284: i64,
    v285: i64,
    v286: i8,
    v287: i64,
    v288: i128,
    v289: i128,
    v29: i64,
    v290: i128,
    v291: i64,
    v292: i64,
    v293: i64,
    v294: i16,
    v295: i64,
    v296: i32,
    v297: i64,
    v298: i64,
    v299: i128,
    v3: i64,
    v30: i64,
    v300: i128,
    v301: i128,
    v302: i128,
    v303: i64,
    v304: i64,
    v305: i64,
    v306: i32,
    v307: i64,
    v308: i64,
    v309: i64,
    v31: i64,
    v310: i64,
    v311: i64,
    v312: i64,
    v313: i64,
    v314: i128,
    v315: i128,
    v316: i32,
    v317: i32,
    v318: i64,
    v319: i64,
    v32: i64,
    v320: i64,
    v321: i32,
    v322: i64,
    v323: i64,
    v324: i16,
    v325: i16,
    v326: i64,
    v327: i64,
    v328: i16,
    v329: i64,
    v33: i64,
    v330: i32,
    v331: i64,
    v332: i64,
    v333: i64,
    v334: i32,
    v335: i128,
    v336: i64,
    v337: i64,
    v338: i64,
    v339: i64,
    v34: i64,
    v340: i64,
    v341: i64,
    v342: i64,
    v343: i64,
    v344: i64,
    v345: i64,
    v346: i64,
    v347: i64,
    v348: i16,
    v349: i64,
    v35: i64,
    v350: i64,
    v351: i64,
    v352: i32,
    v353: i128,
    v354: i128,
    v355: i128,
    v356: i128,
    v357: i128,
    v358: i128,
    v359: i64,
    v36: i32,
    v360: i64,
    v361: i64,
    v362: i64,
    v363: i64,
    v364: i64,
    v365: i64,
    v366: i64,
    v367: i64,
    v368: i64,
    v369: i64,
    v37: i32,
    v370: i64,
    v371: i64,
    v372: i16,
    v373: i16,
    v374: i64,
    v375: i64,
    v376: i32,
    v377: i32,
    v378: i64,
    v379: i64,
    v38: i32,
    v380: i64,
    v381: i64,
    v382: i32,
    v383: i32,
    v384: i128,
    v385: i128,
    v386: i128,
    v387: i128,
    v388: i128,
    v389: i128,
    v39: i64,
    v390: i128,
    v391: i128,
    v392: i64,
    v393: i64,
    v394: i64,
    v395: i64,
    v396: i64,
    v397: i64,
    v398: i64,
    v399: i64,
    v4: i64,
    v40: i128,
    v400: i64,
    v401: i64,
    v402: i64,
    v403: i16,
    v404: i64,
    v405: i64,
    v406: i64,
    v407: i32,
    v408: i128,
    v409: i128,
    v41: i64,
    v410: i128,
    v411: i128,
    v412: i64,
    v413: i64,
    v414: i64,
    v415: i64,
    v416: i64,
    v417: i64,
    v418: i64,
    v419: i16,
    v42: i64,
    v420: i64,
    v421: i64,
    v422: i64,
    v423: i32,
    v424: i128,
    v425: i128,
    v426: i128,
    v427: i128,
    v428: i64,
    v429: i64,
    v43: i64,
    v430: i64,
    v431: i64,
    v432: i64,
    v433: i64,
    v434: i64,
    v435: i64,
    v436: i64,
    v437: i128,
    v438: i128,
    v439: i128,
    v44: i64,
    v440: i128,
    v441: i32,
    v442: i64,
    v443: i64,
    v444: i64,
    v445: i16,
    v446: i64,
    v447: i64,
    v448: i64,
    v449: i64,
    v45: i128,
    v450: i64,
    v451: i64,
    v452: i64,
    v453: i64,
    v454: i64,
    v455: i64,
    v456: i128,
    v457: i128,
    v458: i128,
    v459: i64,
    v46: i128,
    v460: i64,
    v461: i64,
    v462: i64,
    v463: i64,
    v464: i64,
    v465: i64,
    v466: i64,
    v467: i64,
    v468: i64,
    v469: i64,
    v47: i128,
    v470: i64,
    v471: i64,
    v472: i64,
    v473: i64,
    v474: i64,
    v475: i64,
    v476: i128,
    v477: i32,
    v478: i64,
    v479: i64,
    v48: i128,
    v480: u64,
    v481: i64,
    v482: i128,
    v483: i128,
    v484: i128,
    v485: i64,
    v486: i64,
    v487: i128,
    v488: i64,
    v489: i64,
    v49: i64,
    v490: i64,
    v491: i32,
    v492: i128,
    v493: i128,
    v494: i128,
    v495: i64,
    v496: i64,
    v497: i64,
    v498: i64,
    v499: u64,
    v5: u64,
    v50: i64,
    v500: i64,
    v501: i64,
    v502: i64,
    v503: i64,
    v504: i64,
    v505: i64,
    v506: i64,
    v507: i64,
    v508: i64,
    v509: i64,
    v51: u64,
    v510: i64,
    v511: i64,
    v512: i64,
    v513: i64,
    v514: i64,
    v515: i64,
    v516: i64,
    v517: u64,
    v518: i64,
    v519: i64,
    v52: i64,
    v520: i64,
    v521: i64,
    v522: i64,
    v523: i64,
    v524: i64,
    v525: i64,
    v526: i64,
    v527: i64,
    v528: i64,
    v529: i64,
    v53: i128,
    v530: i64,
    v531: i64,
    v532: i64,
    v533: i64,
    v534: i64,
    v535: i64,
    v536: u64,
    v537: i64,
    v538: i16,
    v539: i32,
    v54: i128,
    v540: i128,
    v541: i128,
    v542: i128,
    v543: i128,
    v544: i64,
    v545: i64,
    v546: i64,
    v547: i64,
    v548: i64,
    v549: i64,
    v55: i128,
    v550: i64,
    v551: i64,
    v552: i64,
    v553: i64,
    v554: i64,
    v555: i64,
    v556: i64,
    v557: i64,
    v558: i64,
    v559: i64,
    v56: i64,
    v560: i64,
    v561: i64,
    v562: i32,
    v563: i32,
    v564: i64,
    v565: i64,
    v566: i64,
    v567: i64,
    v568: i64,
    v569: i64,
    v57: i64,
    v570: i128,
    v571: i64,
    v572: i128,
    v573: u64,
    v574: i64,
    v575: i128,
    v576: i128,
    v577: i128,
    v578: i64,
    v579: i64,
    v58: i64,
    v580: i64,
    v581: i64,
    v582: i64,
    v583: i64,
    v584: i64,
    v585: i128,
    v586: i128,
    v587: i128,
    v588: i64,
    v589: i64,
    v59: i64,
    v590: i64,
    v591: i64,
    v592: i128,
    v593: i128,
    v594: i128,
    v595: i64,
    v596: u64,
    v597: u32,
    v598: u64,
    v599: i128,
    v6: i64,
    v60: i128,
    v600: i128,
    v601: i128,
    v602: i64,
    v603: i64,
    v604: i32,
    v605: i128,
    v606: i128,
    v607: i128,
    v608: i128,
    v609: i128,
    v61: i32,
    v610: i64,
    v611: i128,
    v612: i128,
    v613: i128,
    v614: i128,
    v615: i32,
    v616: i128,
    v617: i64,
    v618: i64,
    v619: i64,
    v62: i64,
    v620: i64,
    v621: i64,
    v622: i64,
    v623: u64,
    v624: i64,
    v625: i64,
    v626: i64,
    v627: i64,
    v628: i64,
    v629: i32,
    v63: i64,
    v630: i64,
    v631: i64,
    v632: u64,
    v633: i64,
    v634: i64,
    v635: i64,
    v636: i64,
    v637: i64,
    v638: i64,
    v639: i64,
    v64: i64,
    v640: i64,
    v641: i64,
    v642: i64,
    v643: i64,
    v644: i64,
    v645: i64,
    v646: i64,
    v647: i64,
    v648: i64,
    v649: i128,
    v65: i64,
    v650: i128,
    v651: i128,
    v652: i64,
    v653: i64,
    v654: i32,
    v655: i128,
    v656: i64,
    v657: i64,
    v658: i64,
    v659: u32,
    v66: i64,
    v660: i64,
    v661: u32,
    v662: i64,
    v663: u64,
    v664: i128,
    v665: i128,
    v666: i64,
    v667: i64,
    v668: i64,
    v669: i64,
    v67: i64,
    v670: i128,
    v671: i128,
    v672: i32,
    v673: i64,
    v674: i64,
    v675: i64,
    v676: i128,
    v677: i32,
    v678: i64,
    v679: i64,
    v68: i64,
    v680: i64,
    v681: i64,
    v682: i64,
    v683: i128,
    v684: i128,
    v685: i64,
    v686: i64,
    v687: i64,
    v688: i64,
    v689: i128,
    v69: i16,
    v690: i128,
    v691: i128,
    v692: i128,
    v693: i128,
    v694: i128,
    v695: i64,
    v696: i64,
    v697: i128,
    v698: i128,
    v699: i64,
    v7: i64,
    v70: i16,
    v700: i64,
    v701: i64,
    v702: i64,
    v703: i128,
    v704: i128,
    v705: i64,
    v706: i64,
    v707: i64,
    v708: u32,
    v709: u32,
    v71: i64,
    v710: i64,
    v711: u64,
    v712: i128,
    v713: i128,
    v714: i64,
    v715: i64,
    v716: i64,
    v717: i64,
    v718: i128,
    v719: i128,
    v72: i64,
    v720: i32,
    v721: i64,
    v722: i64,
    v723: i128,
    v724: i128,
    v725: i64,
    v726: i64,
    v727: i64,
    v728: i64,
    v729: i64,
    v73: i128,
    v730: i64,
    v731: i64,
    v732: i64,
    v733: i64,
    v734: i64,
    v735: i128,
    v736: i128,
    v737: i64,
    v738: i64,
    v739: i64,
    v74: i128,
    v740: i128,
    v741: i128,
    v742: i32,
    v743: i16,
    v744: i64,
    v745: i32,
    v746: i64,
    v747: i64,
    v748: i32,
    v749: i128,
    v75: i128,
    v750: i128,
    v751: i64,
    v752: i64,
    v753: i64,
    v754: i32,
    v755: i64,
    v756: i64,
    v757: i32,
    v758: i64,
    v759: i128,
    v76: i64,
    v760: i64,
    v761: i64,
    v762: i64,
    v763: i64,
    v764: i64,
    v765: i64,
    v766: i64,
    v767: i64,
    v768: i128,
    v769: i128,
    v77: i64,
    v770: i128,
    v771: i128,
    v772: i128,
    v773: i128,
    v774: i128,
    v775: i64,
    v776: u64,
    v777: i64,
    v778: i64,
    v779: i64,
    v78: i64,
    v780: i64,
    v781: i64,
    v782: i64,
    v783: i16,
    v784: i16,
    v785: i64,
    v786: i64,
    v787: i64,
    v788: i64,
    v789: i64,
    v79: i64,
    v790: i64,
    v791: i32,
    v792: i32,
    v793: i128,
    v794: i128,
    v795: i128,
    v796: i128,
    v797: i128,
    v798: i128,
    v799: i64,
    v8: i64,
    v80: i64,
    v800: i64,
    v801: i64,
    v802: i64,
    v803: i64,
    v804: i64,
    v805: i64,
    v806: i64,
    v807: i128,
    v808: i64,
    v809: i64,
    v81: i64,
    v810: i64,
    v811: i64,
    v812: i16,
    v813: i64,
    v814: i64,
    v815: i64,
    v816: i32,
    v817: i128,
    v818: i128,
    v819: i128,
    v82: u64,
    v820: i64,
    v821: i64,
    v822: i64,
    v823: i64,
    v824: i128,
    v825: i64,
    v826: i128,
    v827: i64,
    v828: i128,
    v829: i128,
    v83: u64,
    v830: i128,
    v831: i128,
    v832: i64,
    v833: i64,
    v834: i64,
    v835: u64,
    v836: i64,
    v837: i64,
    v838: i128,
    v839: i128,
    v84: i64,
    v840: i64,
    v841: i64,
    v842: u64,
    v843: i128,
    v844: i64,
    v845: i8,
    v846: i64,
    v847: i64,
    v848: i8,
    v849: i8,
    v85: i64,
    v850: i128,
    v851: i128,
    v852: u64,
    v853: i64,
    v854: i64,
    v855: i32,
    v856: i64,
    v857: i64,
    v858: i64,
    v859: i64,
    v86: i64,
    v860: i64,
    v861: i16,
    v862: i64,
    v863: i128,
    v864: i128,
    v865: i128,
    v866: i128,
    v867: i64,
    v868: i64,
    v869: i64,
    v87: i64,
    v870: i128,
    v871: i128,
    v872: i32,
    v873: i64,
    v874: i64,
    v875: i64,
    v876: i16,
    v877: i64,
    v878: i64,
    v879: i64,
    v88: i64,
    v880: i64,
    v881: i64,
    v882: i64,
    v883: i64,
    v884: u32,
    v885: i64,
    v886: i128,
    v887: i64,
    v888: i64,
    v889: i64,
    v89: i64,
    v890: i32,
    v891: i64,
    v892: i64,
    v893: i64,
    v894: i64,
    v895: i64,
    v896: i64,
    v897: i64,
    v898: i64,
    v899: i64,
    v9: i64,
    v90: u64,
    v900: i64,
    v901: i64,
    v902: i64,
    v903: i64,
    v904: i64,
    v905: i64,
    v906: i64,
    v907: i64,
    v908: i128,
    v909: i64,
    v91: i128,
    v910: i64,
    v911: i128,
    v912: i128,
    v913: i64,
    v914: i128,
    v915: i128,
    v916: i128,
    v917: i64,
    v918: i64,
    v919: i128,
    v92: i128,
    v920: i128,
    v921: i128,
    v922: i64,
    v923: i64,
    v924: i128,
    v925: i128,
    v926: i64,
    v927: i64,
    v928: i64,
    v929: i64,
    v93: i128,
    v930: i64,
    v931: i64,
    v932: i64,
    v933: i64,
    v934: i64,
    v935: u64,
    v936: i64,
    v937: i64,
    v938: i64,
    v939: i64,
    v94: i64,
    v940: i64,
    v941: i64,
    v942: i16,
    v943: i64,
    v944: i64,
    v945: i64,
    v946: i64,
    v947: i64,
    v948: i64,
    v949: i64,
    v95: i128,
    v950: i128,
    v951: i64,
    v952: i64,
    v953: i64,
    v954: i128,
    v955: i64,
    v956: i64,
    v957: i64,
    v958: i64,
    v959: i128,
    v96: i64,
    v960: i64,
    v961: i64,
    v962: i64,
    v963: u32,
    v964: u64,
    v965: i64,
    v966: i64,
    v967: i64,
    v968: i64,
    v969: i128,
    v97: i64,
    v970: i64,
    v971: i64,
    v972: i64,
    v973: i64,
    v974: i64,
    v975: i64,
    v976: i64,
    v977: i64,
    v978: i64,
    v979: u32,
    v98: i128,
    v980: i64,
    v981: i64,
    v982: i64,
    v983: i128,
    v984: i64,
    v985: i64,
    v986: i64,
    v987: i64,
    v988: i64,
    v989: u32,
    v99: i128,
    v990: i64,
    v991: u32,
    v992: i128,
    v993: i128,
    v994: i128,
    v995: i64,
    v996: u64,
    v997: i128,
    v998: i64,
    v999: i64,
    _ret: i64,
}

// split-helper 1/30 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12ff720_part0(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v2 = ((l.v1 as i64) as i128);
            l.v3 = 0_i64;
            l.v4 = (l.v3.wrapping_add(16_i64));
            l.v5 = (0_i64 as u64);
            return Some(if ((l.v5 as i64) >= 9223372036854775807_i64) { 1 } else { 3 });
        }
        1 => {
            // function_172700(&g108, 0x7fffffffffffffff);
            l.v20 = 9223372036854775807_i64;
            return Some(231);
        }
        2 => {
            return Some(82);
        }
        3 => {
            l.v49 = ((l.v5 as i64).wrapping_add(1_i64));
            // *v4 = v49;
            l.v38 = (l.v3 as i32);
            l.v6 = l.v4;
            l.v32 = l.a3;
            l.v35 = l.a4;
            l.v37 = ((l.v38 as i64) as i32);
            l.v14 = (l.v5 as i64);
            l.v22 = l.v49;
            l.v19 = -9223372036854775808_i64;
            l.v10 = l.v3;
            return Some(if (0_i64 == 0_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(233);
        }
        5 => {
            return Some(81);
        }
        6 => {
            l.v28 = 0_i64;
            l.v50 = 0_i64;
            // function_109d230(a3, a4, (int64_t *)&v28);
            l.v51 = (l.v28 as u64);
            l.v52 = 0_i64;
            l.v53 = (0_i64 as i128);
            l.v54 = (0_i64 as i128);
            l.v55 = (0_i64 as i128);
            l.v39 = l.a4;
            l.v56 = 0_i64;
            l.v57 = 0_i64;
            l.v58 = 0_i64;
            l.v59 = 0_i64;
            l.v60 = (0_i64 as i128);
            l.v40 = (0_i64 as i128);
            l.v61 = (0_i64 as i32);
            l.v62 = l.v58;
            l.v64 = l.v63;
            l.v66 = l.v65;
            l.v68 = l.v67;
            l.v70 = ((l.v69 as i64) as i16);
            l.v72 = l.v71;
            l.v73 = ((l.v54 as i64) as i128);
            l.v74 = ((l.v55 as i64) as i128);
            l.v75 = ((l.v60 as i64) as i128);
            l.v77 = l.v76;
            l.v78 = l.a4;
            l.v79 = l.a3;
            return Some(if ((l.v61 as i64) != 0_i64) { 7 } else { 41 });
        }
        7 => {
            l.v82 = (0_i64 as u64);
            l.v83 = (0_i64 as u64);
            l.v41 = (l.v83 as i64);
            l.v84 = 0_i64;
            l.v95 = ((l.v60 as i64) as i128);
            l.v80 = (l.v61 as i64);
            l.v46 = ((l.v55 as i64) as i128);
            l.v85 = 0_i64;
            l.v86 = (l.v85.wrapping_add(l.v52));
            l.v87 = 0_i64;
            l.v42 = 0_i64;
            l.v24 = l.a3;
            l.v28 = l.v87;
            l.v88 = 0_i64;
            return Some(if (l.v88 != 0_i64) { 8 } else { 22 });
        }
        8 => {
            l.v43 = 0_i64;
            return Some(if (l.v43 == 0_i64) { 9 } else { 11 });
        }
        9 => {
            l.v94 = 0_i64;
            // *v94 = *v94 - 1;
            // *(int64_t *)result2 = 0;
            // *(int64_t *)(result2 + 8) = 8;
            // *(int64_t *)(result2 + 16) = 0;
            l._ret = 0_i64;
            return None;
        }
        10 => {
            return Some(21);
        }
        11 => {
            l.size = 0_i64;
            l.mem = 0_i64;
            l.v29 = l.v41;
            l.v33 = l.size;
            l.v9 = l.v43;
            return Some(if (l.mem == 0_i64) { 12 } else { 14 });
        }
        12 => {
            return Some(557);
        }
        13 => {
            return Some(20);
        }
        14 => {
            l.v48 = ((l.v95 as i64) as i128);
            l.v44 = l.mem;
            l.v12 = 0_i64;
            l.v15 = 0_i64;
            l.v16 = 0_i64;
            l.v8 = l.v86;
            l.v11 = l.v80;
            return Some(if (l.size == 0_i64) { 15 } else { 17 });
        }
        15 => {
            return Some(621);
        }
        16 => {
            return Some(19);
        }
        17 => {
            return Some(623);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v89 = (l.v80.wrapping_add(4294967295_i64));
            l.v90 = (0_i64 as u64);
            l.v91 = (0_i64 as i128);
            l.v92 = (0_i64 as i128);
            l.v93 = (0_i64 as i128);
            l.v81 = l.v84;
            l.v95 = ((l.v93 as i64) as i128);
            l.v62 = l.v84;
            l.v64 = l.v39;
            l.v66 = l.v42;
            l.v68 = -1_i64;
            l.v70 = (513_i64 as i16);
            l.v72 = l.v41;
            l.v73 = ((l.v91 as i64) as i128);
            l.v74 = ((l.v92 as i64) as i128);
            l.v75 = ((l.v93 as i64) as i128);
            l.v77 = l.v85;
            l.v78 = l.v50;
            l.v79 = l.v56;
            return Some(23);
        }
        23 => {
            return Some(if ((l.v90 as i64) != 0_i64) { 24 } else { 40 });
        }
        24 => {
            l.v80 = 0_i64;
            l.v46 = ((l.v92 as i64) as i128);
            l.v85 = 0_i64;
            l.v86 = (l.v85.wrapping_add(l.v52));
            l.v87 = 0_i64;
            l.v42 = 0_i64;
            l.v24 = l.a3;
            l.v28 = l.v87;
            l.v88 = 0_i64;
            return Some(if (l.v88 != 0_i64) { 25 } else { 39 });
        }
        25 => {
            l.v43 = 0_i64;
            return Some(if (l.v43 == 0_i64) { 26 } else { 28 });
        }
        26 => {
            l.v94 = 0_i64;
            // *v94 = *v94 - 1;
            // *(int64_t *)result2 = 0;
            // *(int64_t *)(result2 + 8) = 8;
            // *(int64_t *)(result2 + 16) = 0;
            l._ret = 0_i64;
            return None;
        }
        27 => {
            return Some(38);
        }
        28 => {
            l.size = 0_i64;
            l.mem = 0_i64;
            l.v29 = l.v41;
            l.v33 = l.size;
            l.v9 = l.v43;
            return Some(if (l.mem == 0_i64) { 29 } else { 31 });
        }
        29 => {
            return Some(557);
        }
        30 => {
            return Some(37);
        }
        31 => {
            l.v48 = ((l.v95 as i64) as i128);
            l.v44 = l.mem;
            l.v12 = 0_i64;
            l.v15 = 0_i64;
            l.v16 = 0_i64;
            l.v8 = l.v86;
            l.v11 = l.v80;
            return Some(if (l.size == 0_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(621);
        }
        33 => {
            return Some(36);
        }
        34 => {
            return Some(623);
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
            l.v89 = (l.v80.wrapping_add(4294967295_i64));
            l.v90 = (0_i64 as u64);
            l.v91 = (0_i64 as i128);
            l.v92 = (0_i64 as i128);
            l.v93 = (0_i64 as i128);
            l.v81 = l.v84;
            l.v95 = ((l.v93 as i64) as i128);
            l.v62 = l.v84;
            l.v64 = l.v39;
            l.v66 = l.v42;
            l.v68 = -1_i64;
            l.v70 = (513_i64 as i16);
            l.v72 = l.v41;
            l.v73 = ((l.v91 as i64) as i128);
            l.v74 = ((l.v92 as i64) as i128);
            l.v75 = ((l.v93 as i64) as i128);
            l.v77 = l.v85;
            l.v78 = l.v50;
            l.v79 = l.v56;
            return Some(23);
        }
        _ => None,
    }
}

// split-helper 2/30 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12ff720_part1(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v96 = l.v79;
            l.v97 = l.v78;
            l.v98 = ((l.v74 as i64) as i128);
            l.v99 = (0_i64 as i128);
            l.v23 = l.v64;
            l.v27 = l.v66;
            l.v26 = l.v68;
            l.v25 = ((l.v70 as i64) as i16);
            l.v30 = l.v72;
            l.v31 = l.a3;
            l.v34 = l.a4;
            l.v36 = ((l.v38 as i64) as i32);
            l.v45 = ((l.v40 as i64) as i128);
            l.v47 = ((l.v98 as i64) as i128);
            l.v17 = l.v77;
            l.v21 = l.v97;
            l.v18 = l.v96;
            l.v7 = l.v52;
            l.v13 = l.v59;
            return Some(42);
        }
        42 => {
            return Some(if (0_i64 == 0_i64) { 43 } else { 79 });
        }
        43 => {
            // v57 += 16;
            l.v100 = ((l.v98 as i64) as i128);
            l.v101 = ((l.v73 as i64) as i128);
            l.v58 = l.v62;
            l.v59 = 0_i64;
            l.v60 = (0_i64 as i128);
            l.v40 = (0_i64 as i128);
            l.v61 = (0_i64 as i32);
            l.v62 = l.v58;
            l.v73 = ((l.v101 as i64) as i128);
            l.v74 = ((l.v100 as i64) as i128);
            l.v75 = ((l.v60 as i64) as i128);
            l.v78 = l.v97;
            l.v79 = l.v96;
            return Some(if ((l.v61 as i64) != 0_i64) { 44 } else { 78 });
        }
        44 => {
            l.v82 = (0_i64 as u64);
            l.v83 = (0_i64 as u64);
            l.v41 = (l.v83 as i64);
            l.v84 = 0_i64;
            l.v95 = ((l.v60 as i64) as i128);
            l.v80 = (l.v61 as i64);
            l.v46 = ((l.v100 as i64) as i128);
            l.v85 = 0_i64;
            l.v86 = (l.v85.wrapping_add(l.v52));
            l.v87 = 0_i64;
            l.v42 = 0_i64;
            l.v24 = l.a3;
            l.v28 = l.v87;
            l.v88 = 0_i64;
            return Some(if (l.v88 != 0_i64) { 45 } else { 59 });
        }
        45 => {
            l.v43 = 0_i64;
            return Some(if (l.v43 == 0_i64) { 46 } else { 48 });
        }
        46 => {
            l.v94 = 0_i64;
            // *v94 = *v94 - 1;
            // *(int64_t *)result2 = 0;
            // *(int64_t *)(result2 + 8) = 8;
            // *(int64_t *)(result2 + 16) = 0;
            l._ret = 0_i64;
            return None;
        }
        47 => {
            return Some(58);
        }
        48 => {
            l.size = 0_i64;
            l.mem = 0_i64;
            l.v29 = l.v41;
            l.v33 = l.size;
            l.v9 = l.v43;
            return Some(if (l.mem == 0_i64) { 49 } else { 51 });
        }
        49 => {
            return Some(557);
        }
        50 => {
            return Some(57);
        }
        51 => {
            l.v48 = ((l.v95 as i64) as i128);
            l.v44 = l.mem;
            l.v12 = 0_i64;
            l.v15 = 0_i64;
            l.v16 = 0_i64;
            l.v8 = l.v86;
            l.v11 = l.v80;
            return Some(if (l.size == 0_i64) { 52 } else { 54 });
        }
        52 => {
            return Some(621);
        }
        53 => {
            return Some(56);
        }
        54 => {
            return Some(623);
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
            return Some(59);
        }
        59 => {
            l.v89 = (l.v80.wrapping_add(4294967295_i64));
            l.v90 = (0_i64 as u64);
            l.v91 = (0_i64 as i128);
            l.v92 = (0_i64 as i128);
            l.v93 = (0_i64 as i128);
            l.v81 = l.v84;
            l.v95 = ((l.v93 as i64) as i128);
            l.v62 = l.v84;
            l.v64 = l.v39;
            l.v66 = l.v42;
            l.v68 = -1_i64;
            l.v70 = (513_i64 as i16);
            l.v72 = l.v41;
            l.v73 = ((l.v91 as i64) as i128);
            l.v74 = ((l.v92 as i64) as i128);
            l.v75 = ((l.v93 as i64) as i128);
            l.v77 = l.v85;
            l.v78 = l.v50;
            l.v79 = l.v56;
            return Some(60);
        }
        60 => {
            return Some(if ((l.v90 as i64) != 0_i64) { 61 } else { 77 });
        }
        61 => {
            l.v80 = 0_i64;
            l.v46 = ((l.v92 as i64) as i128);
            l.v85 = 0_i64;
            l.v86 = (l.v85.wrapping_add(l.v52));
            l.v87 = 0_i64;
            l.v42 = 0_i64;
            l.v24 = l.a3;
            l.v28 = l.v87;
            l.v88 = 0_i64;
            return Some(if (l.v88 != 0_i64) { 62 } else { 76 });
        }
        62 => {
            l.v43 = 0_i64;
            return Some(if (l.v43 == 0_i64) { 63 } else { 65 });
        }
        63 => {
            l.v94 = 0_i64;
            // *v94 = *v94 - 1;
            // *(int64_t *)result2 = 0;
            // *(int64_t *)(result2 + 8) = 8;
            // *(int64_t *)(result2 + 16) = 0;
            l._ret = 0_i64;
            return None;
        }
        64 => {
            return Some(75);
        }
        65 => {
            l.size = 0_i64;
            l.mem = 0_i64;
            l.v29 = l.v41;
            l.v33 = l.size;
            l.v9 = l.v43;
            return Some(if (l.mem == 0_i64) { 66 } else { 68 });
        }
        66 => {
            return Some(557);
        }
        67 => {
            return Some(74);
        }
        68 => {
            l.v48 = ((l.v95 as i64) as i128);
            l.v44 = l.mem;
            l.v12 = 0_i64;
            l.v15 = 0_i64;
            l.v16 = 0_i64;
            l.v8 = l.v86;
            l.v11 = l.v80;
            return Some(if (l.size == 0_i64) { 69 } else { 71 });
        }
        69 => {
            return Some(621);
        }
        70 => {
            return Some(73);
        }
        71 => {
            return Some(623);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(74);
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v89 = (l.v80.wrapping_add(4294967295_i64));
            l.v90 = (0_i64 as u64);
            l.v91 = (0_i64 as i128);
            l.v92 = (0_i64 as i128);
            l.v93 = (0_i64 as i128);
            l.v81 = l.v84;
            l.v95 = ((l.v93 as i64) as i128);
            l.v62 = l.v84;
            l.v64 = l.v39;
            l.v66 = l.v42;
            l.v68 = -1_i64;
            l.v70 = (513_i64 as i16);
            l.v72 = l.v41;
            l.v73 = ((l.v91 as i64) as i128);
            l.v74 = ((l.v92 as i64) as i128);
            l.v75 = ((l.v93 as i64) as i128);
            l.v77 = l.v85;
            l.v78 = l.v50;
            l.v79 = l.v56;
            return Some(60);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v96 = l.v79;
            l.v97 = l.v78;
            l.v98 = ((l.v74 as i64) as i128);
            l.v99 = (0_i64 as i128);
            l.v23 = l.v64;
            l.v27 = l.v66;
            l.v26 = l.v68;
            l.v25 = ((l.v70 as i64) as i16);
            l.v30 = l.v72;
            l.v31 = l.a3;
            l.v34 = l.a4;
            l.v36 = ((l.v38 as i64) as i32);
            l.v45 = ((l.v40 as i64) as i128);
            l.v47 = ((l.v98 as i64) as i128);
            l.v17 = l.v77;
            l.v21 = l.v97;
            l.v18 = l.v96;
            l.v7 = l.v52;
            l.v13 = l.v59;
            return Some(42);
        }
        79 => {
            return Some(245);
        }
        _ => None,
    }
}

// split-helper 3/30 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12ff720_part2(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(83);
        }
        83 => {
            l.v103 = (l.v102.wrapping_add(4294967295_i64));
            l.v104 = (0_i64 as u64);
            l.v105 = 0_i64;
            return Some(if ((l.v104 as i64) == 0_i64) { 84 } else { 86 });
        }
        84 => {
            return Some(282);
        }
        85 => {
            return Some(86);
        }
        86 => {
            return Some(270);
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.v125 = l.v124;
            l.v127 = (0_i64 as i128);
            l.v128 = l.v125;
            l.v129 = 1_i64;
            return Some(if (0_i64 != 0_i64) { 89 } else { 91 });
        }
        89 => {
            return Some(294);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(93);
        }
        92 => {
            return Some(93);
        }
        93 => {
            l.v131 = (l.v130.wrapping_add(16_i64));
            l.v132 = (l.v131.wrapping_add(l.v108));
            l.v133 = l.v128;
            l.v134 = l.v129;
            l.v135 = l.v131;
            return Some(266);
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v140 = l.v139;
            l.v143 = (0_i64 as i128);
            l.v144 = l.v140;
            l.v145 = 1_i64;
            return Some(if (0_i64 != 0_i64) { 96 } else { 98 });
        }
        96 => {
            return Some(396);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(100);
        }
        99 => {
            return Some(100);
        }
        100 => {
            l.v147 = (l.v146.wrapping_add(16_i64));
            l.v149 = l.v148;
            l.v151 = ((l.v150 as i64) as i16);
            l.v153 = l.v152;
            l.v155 = ((l.v154 as i64) as i128);
            l.v157 = ((l.v156 as i64) as i128);
            l.v158 = ((l.v141 as i64) as i128);
            l.v159 = l.v145;
            l.v160 = l.v144;
            l.v161 = l.v147;
            l.v163 = (l.v162.wrapping_add(l.v147));
            l.v165 = l.v164;
            return Some(366);
        }
        101 => {
            return Some(102);
        }
        102 => {
            l.v223 = ((l.v222 as i64) as i128);
            l.v225 = ((l.v224 as i64) as i128);
            l.v227 = ((l.v226 as i64) as i128);
            l.v229 = l.v228;
            l.v231 = l.v230;
            return Some(if (l.v233 != 0_i64) { 103 } else { 104 });
        }
        103 => {
            // free((int64_t *)v232);
            return Some(104);
        }
        104 => {
            l.v234 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 105 } else { 107 });
        }
        105 => {
            return Some(561);
        }
        106 => {
            return Some(113);
        }
        107 => {
            l.v235 = (0_i64 as i32);
            l.v236 = (l.v235 as i64);
            // g184 = v236;
            l.v234 = l.v236;
            return Some(if ((l.v235 as i64) == 0_i64) { 108 } else { 110 });
        }
        108 => {
            return Some(474);
        }
        109 => {
            return Some(112);
        }
        110 => {
            return Some(561);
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
            // function_220352("SlotMap is fullfontdb", 15, &g91);
            l.v238 = ((l.v237 as i64) as i16);
            l.v240 = l.v239;
            l.v242 = ((l.v241 as i64) as i32);
            l.v244 = l.v243;
            l.v246 = l.v245;
            l.v248 = l.v247;
            l.v249 = l.v233;
            l.v251 = ((l.v250 as i64) as i128);
            l.v253 = ((l.v252 as i64) as i128);
            l.v255 = ((l.v254 as i64) as i128);
            l.v257 = l.v256;
            l.v258 = 15_i64;
            l.v259 = 0_i64;
            l.v261 = l.v260;
            l.v263 = l.v262;
            l.v265 = l.v264;
            return Some(412);
        }
        115 => {
            return Some(116);
        }
        116 => {
            l.v1218 = (l.v721.wrapping_add(4294967295_i64));
            l.v1219 = (0_i64 as u64);
            l.v721 = 0_i64;
            return Some(if ((l.v1219 as i64) == 0_i64) { 117 } else { 119 });
        }
        117 => {
            return Some(158);
        }
        118 => {
            return Some(119);
        }
        119 => {
            return Some(146);
        }
        _ => None,
    }
}

// split-helper 4/30 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12ff720_part3(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            panic!("allocation failed");
            l.v23 = l.v342;
            l.v27 = l.v344;
            l.v26 = l.v346;
            l.v25 = ((l.v348 as i64) as i16);
            l.v30 = l.v349;
            l.v31 = l.v350;
            l.v34 = l.v351;
            l.v36 = ((l.v352 as i64) as i32);
            l.v45 = ((l.v353 as i64) as i128);
            l.v47 = ((l.v355 as i64) as i128);
            l.v866 = ((l.v357 as i64) as i128);
            l.v17 = l.v359;
            l.v21 = l.v362;
            l.v18 = 1_i64;
            l.v7 = l.v360;
            l.v13 = l.v363;
            return Some(245);
        }
        122 => {
            return Some(123);
        }
        123 => {
            l.v28 = 0_i64;
            return Some(124);
        }
        124 => {
            return Some(if true { 125 } else { 201 });
        }
        125 => {
            return Some(126);
        }
        126 => {
            return Some(if true { 127 } else { 192 });
        }
        127 => {
            l.v692 = ((l.v691 as i64) as i128);
            l.v694 = ((l.v693 as i64) as i128);
            l.v696 = l.v695;
            l.v697 = ((l.v694 as i64) as i128);
            l.v698 = ((l.v692 as i64) as i128);
            l.v699 = l.v695;
            return Some(if (l.v643 != 0_i64) { 128 } else { 164 });
        }
        128 => {
            return Some(129);
        }
        129 => {
            return Some(if true { 130 } else { 163 });
        }
        130 => {
            return Some(131);
        }
        131 => {
            l.v705 = l.v699;
            l.v706 = l.v705;
            l.v683 = ((l.v697 as i64) as i128);
            l.v684 = ((l.v698 as i64) as i128);
            return Some(if (l.v706 == l.v702) { 132 } else { 134 });
        }
        132 => {
            return Some(202);
        }
        133 => {
            return Some(134);
        }
        134 => {
            l.v707 = (l.v706.wrapping_add(120_i64));
            l.v705 = l.v707;
            return Some(135);
        }
        135 => {
            return Some(if (0_i64 == 0_i64) { 136 } else { 140 });
        }
        136 => {
            l.v706 = l.v705;
            l.v683 = ((l.v697 as i64) as i128);
            l.v684 = ((l.v698 as i64) as i128);
            return Some(if (l.v706 == l.v702) { 137 } else { 139 });
        }
        137 => {
            return Some(202);
        }
        138 => {
            return Some(139);
        }
        139 => {
            l.v707 = (l.v706.wrapping_add(120_i64));
            l.v705 = l.v707;
            return Some(135);
        }
        140 => {
            l.v708 = (0_i64 as u32);
            l.v709 = (0_i64 as u32);
            l.v710 = 0_i64;
            l.v711 = (0_i64 as u64);
            l.v712 = (0_i64 as i128);
            l.v713 = (0_i64 as i128);
            l.v714 = 0_i64;
            l.v715 = 0_i64;
            return Some(141);
        }
        141 => {
            return Some(if true { 142 } else { 162 });
        }
        142 => {
            l.v716 = l.v715;
            l.v717 = 0_i64;
            l.v718 = (0_i64 as i128);
            l.v719 = (0_i64 as i128);
            l.v720 = (0_i64 as i32);
            return Some(if ((l.v720 as i64) != 0_i64) { 143 } else { 157 });
        }
        143 => {
            l.v721 = (l.v720 as i64);
            return Some(144);
        }
        144 => {
            return Some(if true { 145 } else { 156 });
        }
        145 => {
            return Some(146);
        }
        146 => {
            l.v722 = 0_i64;
            return Some(if (0_i64 != (l.v709 as i64)) { 147 } else { 149 });
        }
        147 => {
            return Some(116);
        }
        148 => {
            return Some(155);
        }
        149 => {
            return Some(if (0_i64 == (l.v708 as i64)) { 150 } else { 152 });
        }
        150 => {
            return Some(131);
        }
        151 => {
            return Some(154);
        }
        152 => {
            return Some(116);
        }
        153 => {
            return Some(154);
        }
        154 => {
            return Some(155);
        }
        155 => {
            return Some(144);
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(158);
        }
        158 => {
            l.v723 = (0_i64 as i128);
            l.v724 = (0_i64 as i128);
            l.v703 = ((l.v713 as i64) as i128);
            l.v704 = ((l.v723 as i64) as i128);
            l.v700 = l.v706;
            l.v701 = l.v707;
            return Some(if (0_i64 != 0_i64) { 159 } else { 161 });
        }
        159 => {
            return Some(175);
        }
        _ => None,
    }
}

// split-helper 5/30 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12ff720_part4(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            l.v715 = (l.v716.wrapping_add(16_i64));
            l.v714 = (l.v715.wrapping_add(l.v717));
            return Some(141);
        }
        162 => {
            return Some(129);
        }
        163 => {
            return Some(174);
        }
        164 => {
            l.v725 = l.v696;
            l.v683 = ((l.v694 as i64) as i128);
            l.v684 = ((l.v692 as i64) as i128);
            return Some(if (l.v725 == l.v702) { 165 } else { 167 });
        }
        165 => {
            return Some(202);
        }
        166 => {
            return Some(167);
        }
        167 => {
            l.v726 = (l.v725.wrapping_add(120_i64));
            l.v696 = l.v726;
            l.v703 = ((l.v694 as i64) as i128);
            l.v704 = ((l.v692 as i64) as i128);
            l.v700 = l.v725;
            l.v701 = l.v726;
            return Some(168);
        }
        168 => {
            return Some(if (0_i64 == 0_i64) { 169 } else { 173 });
        }
        169 => {
            l.v725 = l.v696;
            l.v683 = ((l.v694 as i64) as i128);
            l.v684 = ((l.v692 as i64) as i128);
            return Some(if (l.v725 == l.v702) { 170 } else { 172 });
        }
        170 => {
            return Some(202);
        }
        171 => {
            return Some(172);
        }
        172 => {
            l.v726 = (l.v725.wrapping_add(120_i64));
            l.v696 = l.v726;
            l.v703 = ((l.v694 as i64) as i128);
            l.v704 = ((l.v692 as i64) as i128);
            l.v700 = l.v725;
            l.v701 = l.v726;
            return Some(168);
        }
        173 => {
            return Some(174);
        }
        174 => {
            return Some(175);
        }
        175 => {
            l.v686 = l.v701;
            l.v727 = l.v700;
            l.v690 = ((l.v704 as i64) as i128);
            l.v689 = ((l.v703 as i64) as i128);
            return Some(if (0_i64 != 0_i64) { 176 } else { 191 });
        }
        176 => {
            l.v728 = 0_i64;
            l.v687 = 0_i64;
            l.v688 = 0_i64;
            l.v685 = l.v264;
            return Some(if (l.v678 == 0_i64) { 177 } else { 179 });
        }
        177 => {
            return Some(192);
        }
        178 => {
            return Some(179);
        }
        179 => {
            l.data = l.v687;
            l.n = (l.v688 as i32);
            l.v729 = 0_i64;
            return Some(180);
        }
        180 => {
            return Some(if true { 181 } else { 190 });
        }
        181 => {
            l.v730 = l.v729;
            l.v729 = (l.v730.wrapping_add(24_i64));
            return Some(if (0_i64 == l.v688) { 182 } else { 186 });
        }
        182 => {
            return Some(if (0_i64 == 0_i64) { 183 } else { 185 });
        }
        183 => {
            return Some(190);
        }
        184 => {
            return Some(185);
        }
        185 => {
            return Some(186);
        }
        186 => {
            l.v685 = l.v679;
            return Some(if (l.v679 == l.v729) { 187 } else { 189 });
        }
        187 => {
            return Some(193);
        }
        188 => {
            return Some(189);
        }
        189 => {
            return Some(180);
        }
        190 => {
            return Some(191);
        }
        191 => {
            l.v693 = ((l.v689 as i64) as i128);
            l.v691 = ((l.v690 as i64) as i128);
            l.v695 = l.v686;
            return Some(126);
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.v731 = 1_i64;
            return Some(if (l.v688 != 0_i64) { 194 } else { 198 });
        }
        194 => {
            l.size10 = (l.v688 as i32);
            l.mem10 = vec![0u8; ((l.size10 as i64) as usize).min(65536)];
            l.v342 = l.v231;
            l.v344 = 8_i64;
            l.v346 = l.v680;
            l.v348 = ((l.v237 as i64) as i16);
            l.v349 = l.v681;
            l.v350 = l.v247;
            l.v351 = l.v233;
            l.v352 = ((l.v491 as i64) as i32);
            l.v353 = ((l.v689 as i64) as i128);
            l.v355 = ((l.v690 as i64) as i128);
            l.v357 = ((l.v254 as i64) as i128);
            l.v359 = l.v686;
            l.v360 = 8_i64;
            l.v362 = l.v688;
            l.v363 = l.v685;
            return Some(if l.mem10.is_empty() { 195 } else { 197 });
        }
        195 => {
            return Some(121);
        }
        196 => {
            return Some(197);
        }
        197 => {
            // memcpy: memcpy(mem10, (int64_t *)v687, size10);
            l.v731 = (l.mem10.len() as i64);
            return Some(198);
        }
        198 => {
            return Some(if (l.v682 == l.v28) { 199 } else { 200 });
        }
        199 => {
            // function_224400(v589);
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/30 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12ff720_part5(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            l.v732 = 0_i64;
            // *(int64_t *)(v732 + 8) = v688;
            // *(int64_t *)(v732 + 16) = 0x100000000 * v731 >> 32;
            // *(int64_t *)(v732 + 24) = v688;
            l.v733 = (l.v678.wrapping_add(1_i64));
            l.v734 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { l.v733.wrapping_rem(_d) } });
            l.v735 = ((l.v689 as i64) as i128);
            l.v736 = ((l.v690 as i64) as i128);
            l.v737 = l.v686;
            l.v738 = (l.v679.wrapping_add(24_i64));
            l.v739 = l.v733;
            return Some(124);
        }
        201 => {
            return Some(202);
        }
        202 => {
            l.v740 = ((l.v684 as i64) as i128);
            l.v741 = ((l.v683 as i64) as i128);
            l.v742 = (l.v28 as i32);
            l.v343 = l.v231;
            l.v345 = 8_i64;
            l.v347 = l.v680;
            l.v743 = ((l.v237 as i64) as i16);
            l.v744 = l.v681;
            l.v745 = ((l.v742 as i64) as i32);
            l.v746 = l.v682;
            l.v340 = l.v247;
            l.v747 = l.v233;
            l.v748 = ((l.v491 as i64) as i32);
            l.v354 = ((l.v741 as i64) as i128);
            l.v356 = ((l.v740 as i64) as i128);
            l.v750 = ((l.v749 as i64) as i128);
            l.v358 = ((l.v254 as i64) as i128);
            l.v751 = l.v679;
            l.v361 = 8_i64;
            l.v752 = l.v678;
            l.v753 = l.v264;
            return Some(if ((l.v754 as i64) == 0_i64) { 203 } else { 205 });
        }
        203 => {
            return Some(420);
        }
        204 => {
            return Some(211);
        }
        205 => {
            l.v756 = 0_i64;
            l.v452 = l.v231;
            l.v453 = 8_i64;
            l.v454 = l.v680;
            l.v325 = ((l.v237 as i64) as i16);
            l.v323 = l.v681;
            l.v757 = ((l.v742 as i64) as i32);
            l.v758 = l.v682;
            l.v455 = l.v247;
            l.v319 = l.v233;
            l.v317 = ((l.v491 as i64) as i32);
            l.v456 = ((l.v741 as i64) as i128);
            l.v457 = ((l.v740 as i64) as i128);
            l.v315 = ((l.v749 as i64) as i128);
            l.v458 = ((l.v254 as i64) as i128);
            l.v459 = l.v756;
            l.v313 = l.v679;
            l.v460 = 8_i64;
            l.v461 = l.v473;
            l.v309 = l.v264;
            l.v343 = l.v231;
            l.v345 = 8_i64;
            l.v347 = l.v680;
            l.v743 = ((l.v237 as i64) as i16);
            l.v744 = l.v681;
            l.v745 = ((l.v742 as i64) as i32);
            l.v746 = l.v682;
            l.v340 = l.v247;
            l.v747 = l.v233;
            l.v748 = ((l.v491 as i64) as i32);
            l.v354 = ((l.v741 as i64) as i128);
            l.v356 = ((l.v740 as i64) as i128);
            l.v750 = ((l.v749 as i64) as i128);
            l.v358 = ((l.v254 as i64) as i128);
            l.v751 = l.v679;
            l.v361 = 8_i64;
            l.v752 = l.v473;
            l.v753 = l.v264;
            return Some(if ((l.v756.wrapping_add(l.v634)) != -33_i64) { 206 } else { 208 });
        }
        206 => {
            return Some(402);
        }
        207 => {
            return Some(210);
        }
        208 => {
            return Some(420);
        }
        209 => {
            return Some(210);
        }
        210 => {
            return Some(211);
        }
        211 => {
            return Some(212);
        }
        212 => {
            l.v759 = ((l.v651 as i64) as i128);
            return Some(if (l.v652 == 0_i64) { 213 } else { 215 });
        }
        213 => {
            return Some(123);
        }
        214 => {
            return Some(225);
        }
        215 => {
            l.mem11 = 0_i64;
            l.v495 = l.v473;
            return Some(if (l.mem11 == 0_i64) { 216 } else { 218 });
        }
        216 => {
            return Some(442);
        }
        217 => {
            return Some(224);
        }
        218 => {
            l.v766 = l.mem11;
            // *(int32_t *)mem11 = (int32_t)v652;
            l.v767 = (l.v766.wrapping_add(4_i64));
            // *(int32_t *)v767 = v654;
            l.v28 = 4_i64;
            l.v774 = (0_i64 as i128);
            l.v764 = 1_i64;
            l.v768 = ((l.v649 as i64) as i128);
            l.v770 = ((l.v650 as i64) as i128);
            l.v772 = ((l.v774 as i64) as i128);
            l.v762 = 1_i64;
            l.v760 = l.v653;
            l.v765 = 1_i64;
            l.v769 = ((l.v649 as i64) as i128);
            l.v771 = ((l.v650 as i64) as i128);
            l.v773 = ((l.v774 as i64) as i128);
            l.v763 = 1_i64;
            l.v761 = l.v653;
            return Some(if (l.v643 != 0_i64) { 219 } else { 221 });
        }
        219 => {
            return Some(697);
        }
        220 => {
            return Some(223);
        }
        221 => {
            return Some(703);
        }
        222 => {
            return Some(223);
        }
        223 => {
            return Some(224);
        }
        224 => {
            return Some(225);
        }
        225 => {
            return Some(226);
        }
        226 => {
            l.v775 = (l.v674.wrapping_add(4294967295_i64));
            l.v776 = (0_i64 as u64);
            l.v673 = 0_i64;
            return Some(if ((l.v776 as i64) == 0_i64) { 227 } else { 229 });
        }
        227 => {
            return Some(613);
        }
        228 => {
            return Some(229);
        }
        229 => {
            return Some(601);
        }
        230 => {
            return Some(231);
        }
        231 => {
            // function_1726d0(&g109);
            l.v778 = l.v777;
            l.v780 = l.v779;
            l.v782 = l.v781;
            l.v784 = ((l.v783 as i64) as i16);
            l.v786 = l.v785;
            l.v788 = l.v787;
            l.v790 = l.v789;
            l.v792 = ((l.v791 as i64) as i32);
            l.v794 = ((l.v793 as i64) as i128);
            l.v796 = ((l.v795 as i64) as i128);
            l.v798 = ((l.v797 as i64) as i128);
            l.v800 = l.v799;
            l.v801 = l.v20;
            l.v803 = l.v802;
            l.v805 = l.v804;
            return Some(243);
        }
        232 => {
            return Some(233);
        }
        233 => {
            l.v870 = ((l.v865 as i64) as i128);
            l.v871 = ((l.v864 as i64) as i128);
            l.v872 = ((l.v37 as i64) as i32);
            l.v873 = l.v35;
            l.v874 = l.v32;
            l.v875 = l.v862;
            l.v876 = ((l.v861 as i64) as i16);
            l.v877 = l.v859;
            l.v878 = l.v858;
            l.v879 = l.v6;
            // *v879 = v14;
            l.v777 = l.v878;
            l.v779 = l.v877;
            l.v781 = l.v860;
            l.v783 = ((l.v876 as i64) as i16);
            l.v785 = l.v875;
            l.v787 = l.v874;
            l.v789 = l.v873;
            l.v791 = ((l.v872 as i64) as i32);
            l.v793 = ((l.v863 as i64) as i128);
            l.v795 = ((l.v871 as i64) as i128);
            l.v797 = ((l.v870 as i64) as i128);
            l.v799 = l.v867;
            l.v20 = l.v22;
            l.v802 = l.v868;
            l.v804 = l.v869;
            return Some(if (l.v14 != 0_i64) { 234 } else { 236 });
        }
        234 => {
            return Some(231);
        }
        235 => {
            return Some(242);
        }
        236 => {
            // *v879 = -1;
            l.v880 = 0_i64;
            l.v881 = 0_i64;
            l.v882 = 0_i64;
            l.v883 = 0_i64;
            l.v884 = (0_i64 as u32);
            l.v885 = 0_i64;
            l.v886 = (0_i64 as i128);
            l.v28 = 0_i64;
            l.v778 = l.v878;
            l.v780 = l.v877;
            l.v782 = l.v885;
            l.v784 = ((l.v876 as i64) as i16);
            l.v786 = l.v875;
            l.v788 = l.v874;
            l.v790 = l.v873;
            l.v792 = ((l.v872 as i64) as i32);
            l.v794 = ((l.v886 as i64) as i128);
            l.v796 = ((l.v871 as i64) as i128);
            l.v798 = ((l.v870 as i64) as i128);
            l.v800 = l.v880;
            l.v801 = (l.v884 as i64);
            l.v803 = l.v883;
            l.v805 = l.v882;
            return Some(if ((l.v884 as i64) != 0_i64) { 237 } else { 239 });
        }
        237 => {
            return Some(243);
        }
        238 => {
            return Some(241);
        }
        239 => {
            l.v808 = 0_i64;
            l.v809 = l.v878;
            l.v810 = l.v877;
            l.v811 = l.v885;
            l.v812 = ((l.v876 as i64) as i16);
            l.v813 = l.v875;
            l.v814 = l.v874;
            l.v815 = l.v873;
            l.v816 = ((l.v872 as i64) as i32);
            l.v817 = ((l.v886 as i64) as i128);
            l.v818 = ((l.v871 as i64) as i128);
            l.v819 = ((l.v870 as i64) as i128);
            l.v820 = l.v880;
            l.v821 = l.v19;
            l.v822 = l.v883;
            l.v823 = l.v882;
            return Some(247);
        }
        _ => None,
    }
}

// split-helper 7/30 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12ff720_part6(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            return Some(242);
        }
        242 => {
            return Some(243);
        }
        243 => {
            l.v806 = 0_i64;
            // function_1ccd50((int64_t *)&v28, v801, (int64_t *)&v807);
            l.v808 = l.v806;
            l.v809 = l.v778;
            l.v810 = l.v780;
            l.v811 = l.v782;
            l.v812 = ((l.v784 as i64) as i16);
            l.v813 = l.v786;
            l.v814 = l.v788;
            l.v815 = l.v790;
            l.v816 = ((l.v792 as i64) as i32);
            l.v817 = ((l.v794 as i64) as i128);
            l.v818 = ((l.v796 as i64) as i128);
            l.v819 = ((l.v798 as i64) as i128);
            l.v820 = l.v800;
            l.v821 = l.v806;
            l.v822 = l.v803;
            l.v823 = l.v805;
            return Some(247);
        }
        244 => {
            return Some(245);
        }
        245 => {
            l.v856 = (l.v36 as i64);
            l.v857 = (l.v856.wrapping_add(16_i64));
            l.v6 = l.v857;
            l.v858 = l.v23;
            l.v859 = l.v27;
            l.v860 = l.v26;
            l.v861 = ((l.v25 as i64) as i16);
            l.v862 = l.v30;
            l.v32 = l.v31;
            l.v35 = l.v34;
            l.v37 = ((l.v36 as i64) as i32);
            l.v863 = ((l.v45 as i64) as i128);
            l.v864 = ((l.v47 as i64) as i128);
            l.v865 = ((l.v866 as i64) as i128);
            l.v14 = 0_i64;
            l.v867 = l.v17;
            l.v22 = l.v21;
            l.v19 = l.v18;
            l.v868 = l.v7;
            l.v10 = l.v856;
            l.v869 = l.v13;
            return Some(233);
        }
        246 => {
            return Some(247);
        }
        247 => {
            l.v824 = ((l.v819 as i64) as i128);
            l.v491 = ((l.v816 as i64) as i32);
            l.v233 = l.v815;
            l.v247 = l.v814;
            l.v472 = l.v813;
            l.v237 = ((l.v812 as i64) as i16);
            l.v109 = l.v810;
            l.v489 = l.v809;
            l.v825 = l.v808;
            l.v589 = 0_i64;
            l.v826 = (0_i64 as i128);
            l.v827 = l.v811;
            l.v828 = ((l.v817 as i64) as i128);
            l.v829 = ((l.v818 as i64) as i128);
            l.v830 = (0_i64 as i128);
            l.v831 = ((l.v826 as i64) as i128);
            l.v832 = l.v821;
            l.v833 = (l.v822.wrapping_add(l.v820));
            return Some(248);
        }
        248 => {
            return Some(if true { 249 } else { 297 });
        }
        249 => {
            l.v490 = l.v827;
            l.v573 = (l.v490 as u64);
            l.v111 = ((l.v828 as i64) as i128);
            l.v113 = ((l.v829 as i64) as i128);
            l.v115 = ((l.v830 as i64) as i128);
            l.v117 = ((l.v831 as i64) as i128);
            l.v119 = l.v832;
            l.v121 = l.v833;
            return Some(250);
        }
        250 => {
            return Some(if true { 251 } else { 293 });
        }
        251 => {
            return Some(252);
        }
        252 => {
            l.v836 = l.v119;
            l.v254 = ((l.v117 as i64) as i128);
            l.v494 = ((l.v115 as i64) as i128);
            l.v493 = ((l.v113 as i64) as i128);
            l.v492 = ((l.v111 as i64) as i128);
            l.v837 = l.v121;
            return Some(if (l.v837 == (l.v823.wrapping_add(l.v820))) { 253 } else { 255 });
        }
        253 => {
            return Some(298);
        }
        254 => {
            return Some(255);
        }
        255 => {
            l.v122 = (l.v837.wrapping_add(120_i64));
            return Some(256);
        }
        256 => {
            return Some(if (0_i64 == 0_i64) { 257 } else { 261 });
        }
        257 => {
            l.v837 = l.v122;
            return Some(if (l.v837 == (l.v823.wrapping_add(l.v820))) { 258 } else { 260 });
        }
        258 => {
            return Some(298);
        }
        259 => {
            return Some(260);
        }
        260 => {
            l.v122 = (l.v837.wrapping_add(120_i64));
            return Some(256);
        }
        261 => {
            l.v123 = (0_i64 as u32);
            l.v110 = (0_i64 as u32);
            l.v838 = ((l.v494 as i64) as i128);
            l.v839 = ((l.v254 as i64) as i128);
            l.v840 = l.v836;
            return Some(if (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v573 as i64).wrapping_rem(_d) } }) == 0_i64) { 262 } else { 263 });
        }
        262 => {
            // function_1ccd50(v589, 1, (int64_t *)&v807);
            l.v839 = (0_i64 as i128);
            l.v838 = (0_i64 as i128);
            l.v840 = l.v825;
            return Some(263);
        }
        263 => {
            l.v118 = ((l.v839 as i64) as i128);
            l.v116 = ((l.v838 as i64) as i128);
            l.v841 = 0_i64;
            l.v842 = (0_i64 as u64);
            l.v834 = l.v28;
            l.v107 = l.v834;
            l.v835 = (0_i64 as u64);
            l.v843 = (0_i64 as i128);
            l.v112 = (0_i64 as i128);
            l.v132 = 0_i64;
            l.v133 = l.v840;
            l.v134 = 0_i64;
            l.v135 = 0_i64;
            return Some(264);
        }
        264 => {
            return Some(if true { 265 } else { 292 });
        }
        265 => {
            return Some(266);
        }
        266 => {
            l.v130 = l.v135;
            l.v136 = l.v134;
            l.v120 = l.v133;
            l.v108 = 0_i64;
            l.v126 = (0_i64 as i128);
            l.v114 = (0_i64 as i128);
            l.v137 = (0_i64 as i32);
            return Some(if ((l.v137 as i64) != 0_i64) { 267 } else { 281 });
        }
        267 => {
            l.v105 = (l.v137 as i64);
            return Some(268);
        }
        268 => {
            return Some(if true { 269 } else { 280 });
        }
        269 => {
            return Some(270);
        }
        270 => {
            l.v102 = l.v105;
            l.v106 = 0_i64;
            return Some(if (0_i64 != (l.v110 as i64)) { 271 } else { 273 });
        }
        271 => {
            return Some(83);
        }
        272 => {
            return Some(279);
        }
        273 => {
            l.v111 = ((l.v112 as i64) as i128);
            l.v113 = ((l.v114 as i64) as i128);
            l.v115 = ((l.v116 as i64) as i128);
            l.v117 = ((l.v118 as i64) as i128);
            l.v119 = l.v120;
            l.v121 = l.v122;
            return Some(if (0_i64 == (l.v123 as i64)) { 274 } else { 276 });
        }
        274 => {
            return Some(252);
        }
        275 => {
            return Some(278);
        }
        276 => {
            return Some(83);
        }
        277 => {
            return Some(278);
        }
        278 => {
            return Some(279);
        }
        279 => {
            return Some(268);
        }
        _ => None,
    }
}

// split-helper 8/30 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12ff720_part7(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            return Some(282);
        }
        282 => {
            l.v124 = l.v120;
            return Some(if (l.v136 == 1_i64) { 283 } else { 285 });
        }
        283 => {
            return Some(88);
        }
        284 => {
            return Some(291);
        }
        285 => {
            l.v138 = (0_i64 as i32);
            l.v128 = 0_i64;
            l.v129 = 0_i64;
            return Some(if ((l.v138 as i64) == 0_i64) { 286 } else { 288 });
        }
        286 => {
            return Some(93);
        }
        287 => {
            return Some(290);
        }
        288 => {
            l.v124 = 0_i64;
            return Some(88);
        }
        289 => {
            return Some(290);
        }
        290 => {
            return Some(291);
        }
        291 => {
            return Some(264);
        }
        292 => {
            return Some(250);
        }
        293 => {
            return Some(294);
        }
        294 => {
            l.v844 = (l.v125.wrapping_add(l.v107));
            l.v845 = (0_i64 as i8);
            l.v846 = l.v844;
            l.v847 = l.v125;
            l.v848 = ((l.v845 as i64) as i8);
            return Some(if ((l.v845 as i64) >= 0_i64) { 295 } else { 296 });
        }
        295 => {
            l.v847 = 0_i64;
            l.v846 = (l.v847.wrapping_add(l.v107));
            l.v848 = (0_i64 as i8);
            return Some(296);
        }
        296 => {
            l.v849 = ((l.v835 as i64) as i8);
            // *v846 = v849;
            // *(char *)(v107 + 16 + (v847 - 16 & v109)) = v849;
            l.v850 = (0_i64 as i128);
            l.v851 = (0_i64 as i128);
            l.v852 = (0_i64 as u64);
            l.v853 = 0_i64;
            // *(int32_t *)(v107 - 8 - v853) = v123;
            // *(int32_t *)(v107 - 4 - v853) = v110;
            l.v827 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v852 as i64).wrapping_rem(_d) } });
            l.v828 = ((l.v851 as i64) as i128);
            l.v829 = ((l.v114 as i64) as i128);
            l.v830 = ((l.v116 as i64) as i128);
            l.v831 = ((l.v118 as i64) as i128);
            l.v832 = (l.v853.wrapping_neg());
            l.v833 = l.v122;
            return Some(248);
        }
        297 => {
            return Some(298);
        }
        298 => {
            l.v473 = l.v28;
            l.v264 = (l.v491 as i64);
            l.v854 = (l.v264.wrapping_add(912_i64));
            // function_383d30(v854);
            l.v28 = 1881195675648_i64;
            // function_18406f0(&v24, v589, v247, v233);
            return Some(if (l.v24 != 1_i64) { 299 } else { 317 });
        }
        299 => {
            l.v474 = (l.fd2 as i64);
            l.v400 = l.v489;
            l.v401 = 1_i64;
            l.v402 = l.v490;
            l.v403 = ((l.v237 as i64) as i16);
            l.v404 = l.v472;
            l.v405 = l.v247;
            l.v406 = l.v233;
            l.v407 = ((l.v491 as i64) as i32);
            l.v408 = ((l.v492 as i64) as i128);
            l.v409 = ((l.v493 as i64) as i128);
            l.v410 = ((l.v494 as i64) as i128);
            l.v411 = ((l.v254 as i64) as i128);
            l.v413 = l.v109;
            l.v414 = l.v247;
            l.v415 = l.v473;
            return Some(if (0_i64 != 0_i64) { 300 } else { 302 });
        }
        300 => {
            return Some(320);
        }
        301 => {
            return Some(316);
        }
        302 => {
            return Some(if (l.v247 >= 0_i64) { 303 } else { 313 });
        }
        303 => {
            return Some(if (0_i64 != 0_i64) { 304 } else { 306 });
        }
        304 => {
            return Some(342);
        }
        305 => {
            return Some(312);
        }
        306 => {
            l.v855 = (0_i64 as i32);
            // g184 = v855;
            l.v496 = l.v473;
            return Some(if ((l.v855 as i64) == 0_i64) { 307 } else { 309 });
        }
        307 => {
            return Some(410);
        }
        308 => {
            return Some(311);
        }
        309 => {
            return Some(342);
        }
        310 => {
            return Some(311);
        }
        311 => {
            return Some(312);
        }
        312 => {
            return Some(315);
        }
        313 => {
            l.v400 = l.v489;
            l.v401 = 1_i64;
            l.v402 = l.v490;
            l.v403 = ((l.v237 as i64) as i16);
            l.v404 = l.v472;
            l.v405 = l.v247;
            l.v406 = l.v233;
            l.v407 = ((l.v491 as i64) as i32);
            l.v408 = ((l.v492 as i64) as i128);
            l.v409 = ((l.v493 as i64) as i128);
            l.v410 = ((l.v494 as i64) as i128);
            l.v411 = ((l.v254 as i64) as i128);
            l.v413 = l.v109;
            l.v414 = 0_i64;
            l.v415 = l.v473;
            return Some(320);
        }
        314 => {
            return Some(315);
        }
        315 => {
            return Some(316);
        }
        316 => {
            return Some(319);
        }
        317 => {
            l.v416 = l.v489;
            l.v417 = 1_i64;
            l.v418 = l.v490;
            l.v419 = ((l.v237 as i64) as i16);
            l.v420 = l.v472;
            l.v421 = l.v247;
            l.v422 = l.v233;
            l.v423 = ((l.v491 as i64) as i32);
            l.v424 = ((l.v492 as i64) as i128);
            l.v425 = ((l.v493 as i64) as i128);
            l.v426 = ((l.v494 as i64) as i128);
            l.v427 = ((l.v254 as i64) as i128);
            l.v429 = l.v109;
            l.v430 = l.v489;
            l.v431 = l.v473;
            l.v432 = l.v264;
            return Some(322);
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

// split-helper 9/30 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12ff720_part8(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            // close(fd);
            l.v416 = l.v400;
            l.v417 = l.v401;
            l.v418 = l.v402;
            l.v419 = ((l.v403 as i64) as i16);
            l.v420 = l.v404;
            l.v421 = l.v405;
            l.v422 = l.v406;
            l.v423 = ((l.v407 as i64) as i32);
            l.v424 = ((l.v408 as i64) as i128);
            l.v425 = ((l.v409 as i64) as i128);
            l.v426 = ((l.v410 as i64) as i128);
            l.v427 = ((l.v411 as i64) as i128);
            l.v428 = l.v412;
            l.v429 = l.v413;
            l.v430 = l.v414;
            l.v431 = l.v415;
            l.v432 = (l.v407 as i64);
            return Some(322);
        }
        321 => {
            return Some(322);
        }
        322 => {
            l.v433 = l.v432;
            l.v434 = l.v430;
            l.v435 = l.v429;
            l.v436 = l.v428;
            l.v437 = ((l.v427 as i64) as i128);
            l.v438 = ((l.v426 as i64) as i128);
            l.v439 = ((l.v425 as i64) as i128);
            l.v440 = ((l.v424 as i64) as i128);
            l.v441 = ((l.v423 as i64) as i32);
            l.v442 = l.v422;
            l.v443 = l.v421;
            l.v444 = l.v420;
            l.v445 = ((l.v419 as i64) as i16);
            l.v446 = l.v418;
            l.v447 = l.v417;
            l.v448 = l.v416;
            l.v449 = 0_i64;
            return Some(if (l.v435 == 0_i64) { 323 } else { 325 });
        }
        323 => {
            return Some(332);
        }
        324 => {
            return Some(331);
        }
        325 => {
            l.v450 = 0_i64;
            l.v451 = (l.v450.wrapping_add(l.v435));
            l.v452 = l.v448;
            l.v453 = l.v447;
            l.v454 = l.v446;
            l.v325 = ((l.v445 as i64) as i16);
            l.v323 = l.v444;
            l.v455 = l.v443;
            l.v319 = l.v442;
            l.v317 = ((l.v441 as i64) as i32);
            l.v456 = ((l.v440 as i64) as i128);
            l.v457 = ((l.v439 as i64) as i128);
            l.v315 = ((l.v438 as i64) as i128);
            l.v458 = ((l.v437 as i64) as i128);
            l.v459 = l.v450;
            l.v313 = l.v451;
            l.v460 = l.v434;
            l.v461 = l.v431;
            l.v309 = l.v433;
            l.v449 = -33_i64;
            return Some(if (l.v451 == -33_i64) { 326 } else { 328 });
        }
        326 => {
            return Some(332);
        }
        327 => {
            return Some(330);
        }
        328 => {
            return Some(402);
        }
        329 => {
            return Some(330);
        }
        330 => {
            return Some(331);
        }
        331 => {
            return Some(332);
        }
        332 => {
            l.v462 = l.v449;
            l.v328 = ((l.v445 as i64) as i16);
            l.v329 = l.v444;
            l.v330 = (0_i64 as i32);
            l.v331 = 0_i64;
            l.v332 = 8_i64;
            l.v333 = 0_i64;
            l.v334 = ((l.v441 as i64) as i32);
            l.v335 = ((l.v438 as i64) as i128);
            l.v336 = 1_i64;
            l.v337 = l.v462;
            l.v338 = l.v433;
            return Some(if (l.v442 == 0_i64) { 333 } else { 335 });
        }
        333 => {
            return Some(360);
        }
        334 => {
            return Some(341);
        }
        335 => {
            l.size3 = (l.v442 as i32);
            l.mem3 = vec![0u8; ((l.size3 as i64) as usize).min(65536)];
            l.v342 = l.v448;
            l.v344 = l.v447;
            l.v346 = l.v446;
            l.v348 = ((l.v445 as i64) as i16);
            l.v349 = l.v444;
            l.v350 = l.v443;
            l.v351 = l.v442;
            l.v352 = ((l.v441 as i64) as i32);
            l.v353 = ((l.v440 as i64) as i128);
            l.v355 = ((l.v439 as i64) as i128);
            l.v357 = ((l.v437 as i64) as i128);
            l.v359 = l.v436;
            l.v360 = l.v434;
            l.v362 = l.v442;
            l.v363 = l.v433;
            return Some(if l.mem3.is_empty() { 336 } else { 338 });
        }
        336 => {
            return Some(121);
        }
        337 => {
            return Some(340);
        }
        338 => {
            // memcpy: memcpy(mem3, (int64_t *)v443, size3);
            l.v328 = ((l.v445 as i64) as i16);
            l.v329 = l.v444;
            l.v330 = (0_i64 as i32);
            l.v331 = 0_i64;
            l.v332 = 8_i64;
            l.v333 = l.v442;
            l.v334 = ((l.v441 as i64) as i32);
            l.v335 = ((l.v438 as i64) as i128);
            l.v336 = (l.mem3.len() as i64);
            l.v337 = l.v462;
            l.v338 = l.v433;
            return Some(360);
        }
        339 => {
            return Some(340);
        }
        340 => {
            return Some(341);
        }
        341 => {
            return Some(342);
        }
        342 => {
            l.v463 = 0_i64;
            l.v464 = 0_i64;
            return Some(if (l.v464 == -1_i64) { 343 } else { 345 });
        }
        343 => {
            return Some(404);
        }
        344 => {
            return Some(359);
        }
        345 => {
            return Some(if (l.v233 >= 0_i64) { 346 } else { 356 });
        }
        346 => {
            l.v466 = 1_i64;
            return Some(if (l.v233 == 0_i64) { 347 } else { 349 });
        }
        347 => {
            return Some(460);
        }
        348 => {
            return Some(355);
        }
        349 => {
            l.size4 = (l.v233 as i32);
            l.mem4 = vec![0u8; ((l.size4 as i64) as usize).min(65536)];
            l.v470 = l.v472;
            l.v471 = l.v233;
            l.v469 = l.v233;
            l.v465 = l.v473;
            l.v467 = l.v474;
            l.v468 = l.v264;
            return Some(if l.mem4.is_empty() { 350 } else { 352 });
        }
        350 => {
            return Some(547);
        }
        351 => {
            return Some(354);
        }
        352 => {
            // memcpy: memcpy(mem4, (int64_t *)v247, size4);
            l.v466 = (l.mem4.len() as i64);
            return Some(460);
        }
        353 => {
            return Some(354);
        }
        354 => {
            return Some(355);
        }
        355 => {
            return Some(358);
        }
        356 => {
            panic!("capacity overflow");
            return Some(404);
        }
        357 => {
            return Some(358);
        }
        358 => {
            return Some(359);
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/30 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12ff720_part9(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    match pc {
        360 => {
            l.v475 = l.v338;
            l.v196 = l.v336;
            l.v476 = ((l.v335 as i64) as i128);
            l.v210 = l.v333;
            l.v209 = l.v332;
            l.v208 = l.v331;
            l.v477 = ((l.v330 as i64) as i32);
            l.v28 = 0_i64;
            // function_109d230(v196, v210, (int64_t *)&v28);
            return Some(if (0_i64 == 0_i64) { 361 } else { 362 });
        }
        361 => {
            l.v479 = 0_i64;
            // function_1cd190(v479, v475 + (int64_t)&g194);
            l.v478 = l.v479;
            return Some(363);
        }
        362 => {
            l.v478 = 0_i64;
            return Some(363);
        }
        363 => {
            l.v480 = (l.v28 as u64);
            l.v173 = 0_i64;
            l.v481 = 0_i64;
            l.v482 = (0_i64 as i128);
            l.v483 = (0_i64 as i128);
            l.v484 = (0_i64 as i128);
            l.v485 = 0_i64;
            l.v486 = 0_i64;
            l.v214 = (0_i64 as i128);
            l.v487 = (0_i64 as i128);
            l.v219 = l.v173;
            l.v220 = (l.v334 as i64);
            l.v193 = 0_i64;
            l.v149 = 0_i64;
            l.v151 = ((l.v328 as i64) as i16);
            l.v153 = l.v329;
            l.v155 = ((l.v483 as i64) as i128);
            l.v157 = ((l.v487 as i64) as i128);
            l.v158 = ((l.v484 as i64) as i128);
            l.v159 = 0_i64;
            l.v160 = l.v337;
            l.v161 = 0_i64;
            l.v163 = 0_i64;
            l.v165 = l.v475;
            return Some(364);
        }
        364 => {
            return Some(if true { 365 } else { 395 });
        }
        365 => {
            return Some(366);
        }
        366 => {
            l.v146 = l.v161;
            l.v166 = l.v160;
            l.v167 = l.v159;
            l.v168 = ((l.v158 as i64) as i128);
            l.v169 = ((l.v157 as i64) as i128);
            l.v170 = ((l.v155 as i64) as i128);
            l.v171 = l.v149;
            l.v162 = 0_i64;
            l.v172 = (0_i64 as i128);
            l.v174 = (0_i64 as i128);
            l.v175 = (0_i64 as i32);
            l.v176 = l.v171;
            l.v177 = ((l.v151 as i64) as i16);
            l.v178 = l.v153;
            l.v179 = ((l.v170 as i64) as i128);
            l.v180 = ((l.v169 as i64) as i128);
            l.v181 = ((l.v168 as i64) as i128);
            l.v182 = ((l.v172 as i64) as i128);
            l.v183 = l.v165;
            return Some(if ((l.v175 as i64) != 0_i64) { 367 } else { 385 });
        }
        367 => {
            l.v184 = (0_i64 as i128);
            l.v185 = (0_i64 as i128);
            l.v186 = 0_i64;
            l.v187 = ((l.v169 as i64) as i128);
            l.v188 = ((l.v172 as i64) as i128);
            l.v189 = (l.v175 as i64);
            l.v190 = ((l.v168 as i64) as i128);
            l.v191 = 0_i64;
            l.v192 = 0_i64;
            l.v194 = 0_i64;
            l.v195 = 0_i64;
            l.v24 = l.v196;
            l.v28 = l.v194;
            l.v197 = 0_i64;
            return Some(if (l.v197 != 0_i64) { 368 } else { 374 });
        }
        368 => {
            l.v202 = ((l.v188 as i64) as i128);
            l.v203 = ((l.v187 as i64) as i128);
            l.v198 = 0_i64;
            l.v199 = (l.v198.wrapping_sub(24_i64));
            l.v204 = 0_i64;
            l.v200 = (l.v198.wrapping_sub(16_i64));
            l.v205 = 0_i64;
            l.v201 = (l.v198.wrapping_sub(8_i64));
            l.v206 = 0_i64;
            l.v207 = l.v208;
            // *v199 = v207;
            // *v200 = v209;
            // *v201 = v207;
            return Some(if (l.v210 == 0_i64) { 369 } else { 371 });
        }
        369 => {
            return Some(643);
        }
        370 => {
            return Some(373);
        }
        371 => {
            // free((int64_t *)v196);
            return Some(643);
        }
        372 => {
            return Some(373);
        }
        373 => {
            return Some(374);
        }
        374 => {
            l.v211 = (l.v189.wrapping_add(4294967295_i64));
            l.v212 = (0_i64 as u64);
            l.v213 = (0_i64 as i128);
            l.v215 = (0_i64 as i128);
            l.v216 = (0_i64 as i128);
            l.v217 = (0_i64 as i128);
            l.v218 = l.v186;
            l.v187 = ((l.v213 as i64) as i128);
            l.v188 = ((l.v217 as i64) as i128);
            l.v176 = l.v186;
            l.v177 = (513_i64 as i16);
            l.v178 = l.v219;
            l.v179 = ((l.v215 as i64) as i128);
            l.v180 = ((l.v213 as i64) as i128);
            l.v181 = ((l.v216 as i64) as i128);
            l.v182 = ((l.v217 as i64) as i128);
            l.v183 = l.v220;
            return Some(375);
        }
        375 => {
            return Some(if ((l.v212 as i64) != 0_i64) { 376 } else { 384 });
        }
        376 => {
            l.v189 = 0_i64;
            l.v190 = ((l.v216 as i64) as i128);
            l.v191 = 0_i64;
            l.v192 = 0_i64;
            l.v194 = 0_i64;
            l.v195 = 0_i64;
            l.v24 = l.v196;
            l.v28 = l.v194;
            l.v197 = 0_i64;
            return Some(if (l.v197 != 0_i64) { 377 } else { 383 });
        }
        377 => {
            l.v202 = ((l.v188 as i64) as i128);
            l.v203 = ((l.v187 as i64) as i128);
            l.v198 = 0_i64;
            l.v199 = (l.v198.wrapping_sub(24_i64));
            l.v204 = 0_i64;
            l.v200 = (l.v198.wrapping_sub(16_i64));
            l.v205 = 0_i64;
            l.v201 = (l.v198.wrapping_sub(8_i64));
            l.v206 = 0_i64;
            l.v207 = l.v208;
            // *v199 = v207;
            // *v200 = v209;
            // *v201 = v207;
            return Some(if (l.v210 == 0_i64) { 378 } else { 380 });
        }
        378 => {
            return Some(643);
        }
        379 => {
            return Some(382);
        }
        380 => {
            // free((int64_t *)v196);
            return Some(643);
        }
        381 => {
            return Some(382);
        }
        382 => {
            return Some(383);
        }
        383 => {
            l.v211 = (l.v189.wrapping_add(4294967295_i64));
            l.v212 = (0_i64 as u64);
            l.v213 = (0_i64 as i128);
            l.v215 = (0_i64 as i128);
            l.v216 = (0_i64 as i128);
            l.v217 = (0_i64 as i128);
            l.v218 = l.v186;
            l.v187 = ((l.v213 as i64) as i128);
            l.v188 = ((l.v217 as i64) as i128);
            l.v176 = l.v186;
            l.v177 = (513_i64 as i16);
            l.v178 = l.v219;
            l.v179 = ((l.v215 as i64) as i128);
            l.v180 = ((l.v213 as i64) as i128);
            l.v181 = ((l.v216 as i64) as i128);
            l.v182 = ((l.v217 as i64) as i128);
            l.v183 = l.v220;
            return Some(375);
        }
        384 => {
            return Some(385);
        }
        385 => {
            l.v164 = l.v183;
            l.v142 = ((l.v182 as i64) as i128);
            l.v141 = ((l.v181 as i64) as i128);
            l.v156 = ((l.v180 as i64) as i128);
            l.v154 = ((l.v179 as i64) as i128);
            l.v152 = l.v178;
            l.v150 = ((l.v177 as i64) as i16);
            l.v148 = l.v176;
            l.v139 = l.v166;
            return Some(if (l.v167 == 1_i64) { 386 } else { 388 });
        }
        386 => {
            return Some(95);
        }
        387 => {
            return Some(394);
        }
        388 => {
            l.v221 = (0_i64 as i32);
            l.v144 = l.v166;
            l.v145 = 0_i64;
            return Some(if ((l.v221 as i64) == 0_i64) { 389 } else { 391 });
        }
        389 => {
            return Some(100);
        }
        390 => {
            return Some(393);
        }
        391 => {
            l.v139 = 0_i64;
            return Some(95);
        }
        392 => {
            return Some(393);
        }
        393 => {
            return Some(394);
        }
        394 => {
            return Some(364);
        }
        395 => {
            return Some(396);
        }
        396 => {
            l.v267 = ((l.v150 as i64) as i16);
            l.v268 = l.v152;
            l.v269 = ((l.v477 as i64) as i32);
            l.v270 = 8_i64;
            l.v271 = l.v208;
            l.v272 = l.v209;
            l.v273 = l.v210;
            l.v274 = ((l.v156 as i64) as i128);
            l.v275 = ((l.v141 as i64) as i128);
            l.v276 = ((l.v143 as i64) as i128);
            l.v277 = l.v140;
            l.v278 = l.v196;
            l.v279 = l.v481;
            l.v280 = l.v485;
            l.v281 = l.v486;
            l.v282 = l.v164;
            l.v238 = ((l.v150 as i64) as i16);
            l.v240 = l.v152;
            l.v242 = ((l.v477 as i64) as i32);
            l.v244 = 8_i64;
            l.v246 = l.v208;
            l.v248 = l.v209;
            l.v249 = l.v210;
            l.v251 = ((l.v156 as i64) as i128);
            l.v253 = ((l.v141 as i64) as i128);
            l.v255 = ((l.v143 as i64) as i128);
            l.v257 = l.v173;
            l.v258 = l.v196;
            l.v259 = l.v481;
            l.v261 = l.v485;
            l.v263 = l.v486;
            l.v265 = l.v164;
            return Some(if (0_i64 >= 0_i64) { 397 } else { 399 });
        }
        397 => {
            return Some(412);
        }
        398 => {
            return Some(401);
        }
        399 => {
            return Some(414);
        }
        _ => None,
    }
}

// split-helper 11/30 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12ff720_part10(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    match pc {
        400 => {
            return Some(401);
        }
        401 => {
            return Some(402);
        }
        402 => {
            l.v311 = (l.v461.wrapping_sub((l.v459.wrapping_sub(16_i64))));
            // free((int64_t *)v311);
            l.v343 = l.v452;
            l.v345 = l.v453;
            l.v347 = l.v454;
            l.v340 = l.v455;
            l.v354 = ((l.v456 as i64) as i128);
            l.v356 = ((l.v457 as i64) as i128);
            l.v358 = ((l.v458 as i64) as i128);
            l.v361 = l.v460;
            return Some(420);
        }
        403 => {
            return Some(404);
        }
        404 => {
            l.v488 = 0_i64;
            l.v366 = l.v489;
            l.v368 = 1_i64;
            l.v370 = l.v490;
            l.v372 = ((l.v237 as i64) as i16);
            l.v374 = l.v472;
            l.v378 = l.v247;
            l.v380 = l.v233;
            l.v382 = ((l.v491 as i64) as i32);
            l.v384 = ((l.v492 as i64) as i128);
            l.v386 = ((l.v493 as i64) as i128);
            l.v388 = ((l.v494 as i64) as i128);
            l.v390 = ((l.v254 as i64) as i128);
            l.v394 = l.v109;
            l.v396 = l.v488;
            l.v398 = l.v473;
            l.v367 = l.v489;
            l.v369 = 1_i64;
            l.v371 = l.v490;
            l.v373 = ((l.v237 as i64) as i16);
            l.v375 = l.v472;
            l.v379 = l.v247;
            l.v381 = l.v233;
            l.v383 = ((l.v491 as i64) as i32);
            l.v385 = ((l.v492 as i64) as i128);
            l.v387 = ((l.v493 as i64) as i128);
            l.v389 = ((l.v494 as i64) as i128);
            l.v391 = ((l.v254 as i64) as i128);
            l.v365 = 0_i64;
            l.v395 = l.v109;
            l.v397 = l.v488;
            l.v399 = l.v473;
            return Some(if (0_i64 != 0_i64) { 405 } else { 407 });
        }
        405 => {
            return Some(438);
        }
        406 => {
            return Some(409);
        }
        407 => {
            return Some(440);
        }
        408 => {
            return Some(409);
        }
        409 => {
            return Some(410);
        }
        410 => {
            // function_172890(&g161);
            l.v495 = l.v496;
            return Some(442);
        }
        411 => {
            return Some(412);
        }
        412 => {
            l.v266 = (0_i64 as i32);
            l.v267 = ((l.v238 as i64) as i16);
            l.v268 = l.v240;
            l.v269 = ((l.v242 as i64) as i32);
            l.v270 = l.v244;
            l.v271 = l.v246;
            l.v272 = l.v248;
            l.v273 = l.v249;
            l.v274 = ((l.v251 as i64) as i128);
            l.v275 = ((l.v253 as i64) as i128);
            l.v276 = ((l.v255 as i64) as i128);
            l.v277 = 0_i64;
            l.v278 = l.v258;
            l.v279 = l.v259;
            l.v280 = l.v261;
            l.v281 = l.v263;
            l.v282 = l.v265;
            return Some(414);
        }
        413 => {
            return Some(414);
        }
        414 => {
            l.v283 = 0_i64;
            l.v284 = (l.v283.wrapping_add(l.v277));
            l.v285 = 0_i64;
            l.v286 = (l.v279 as i8);
            // *v284 = v286;
            // *(char *)(v283 + 16 + (v285 & v277 - 16)) = v286;
            l.v287 = 0_i64;
            l.v288 = (0_i64 as i128);
            l.v289 = (0_i64 as i128);
            l.v290 = (0_i64 as i128);
            // *v287 = (int128_t)__asm_movdqu_94(v290);
            l.v291 = 0_i64;
            // *(int64_t *)(v291 - 48) = v273;
            // *(int64_t *)(v291 - 40) = v278;
            // *(int64_t *)(v291 - 32) = v273;
            l.v292 = l.v271;
            // *(int64_t *)(v291 - 24) = v292;
            // *(int64_t *)(v291 - 16) = v272;
            // *(int64_t *)(v291 - 8) = v292;
            l.v293 = (l.v282.wrapping_add(16_i64));
            // *v293 = *v293 + 1;
            l.v294 = ((l.v267 as i64) as i16);
            l.v295 = l.v268;
            l.v296 = ((l.v269 as i64) as i32);
            l.v297 = l.v270;
            l.v298 = l.v273;
            l.v299 = ((l.v290 as i64) as i128);
            l.v300 = ((l.v289 as i64) as i128);
            l.v301 = ((l.v275 as i64) as i128);
            l.v302 = ((l.v276 as i64) as i128);
            l.v303 = l.v280;
            l.v304 = l.v292;
            l.v305 = l.v281;
            l.v306 = ((l.v269 as i64) as i32);
            l.v307 = l.v270;
            return Some(if (l.v271 != 0_i64) { 415 } else { 417 });
        }
        415 => {
            return Some(444);
        }
        416 => {
            return Some(419);
        }
        417 => {
            return Some(454);
        }
        418 => {
            return Some(419);
        }
        419 => {
            return Some(420);
        }
        420 => {
            l.v308 = l.v309;
            l.v310 = l.v311;
            l.v312 = l.v313;
            l.v314 = ((l.v315 as i64) as i128);
            l.v316 = ((l.v317 as i64) as i32);
            l.v318 = l.v319;
            l.v320 = 0_i64;
            l.v321 = (0_i64 as i32);
            l.v322 = l.v323;
            l.v324 = ((l.v325 as i64) as i16);
            return Some(if (l.v318 == 0_i64) { 421 } else { 427 });
        }
        421 => {
            l.v327 = 1_i64;
            l.v326 = l.v320;
            l.v328 = ((l.v324 as i64) as i16);
            l.v329 = l.v322;
            l.v330 = ((l.v321 as i64) as i32);
            l.v331 = 0_i64;
            l.v332 = 8_i64;
            l.v333 = 0_i64;
            l.v334 = ((l.v316 as i64) as i32);
            l.v335 = ((l.v314 as i64) as i128);
            l.v336 = 1_i64;
            l.v337 = l.v312;
            l.v338 = l.v308;
            return Some(if (l.v320 != 0_i64) { 422 } else { 424 });
        }
        422 => {
            return Some(497);
        }
        423 => {
            return Some(426);
        }
        424 => {
            return Some(360);
        }
        425 => {
            return Some(426);
        }
        426 => {
            return Some(437);
        }
        427 => {
            l.v339 = l.v340;
            l.size2 = (l.v318 as i32);
            l.mem2 = vec![0u8; ((l.size2 as i64) as usize).min(65536)];
            l.v341 = l.v320;
            l.v342 = l.v343;
            l.v344 = l.v345;
            l.v346 = l.v347;
            l.v348 = ((l.v324 as i64) as i16);
            l.v349 = l.v322;
            l.v350 = l.v339;
            l.v351 = l.v318;
            l.v352 = ((l.v316 as i64) as i32);
            l.v353 = ((l.v354 as i64) as i128);
            l.v355 = ((l.v356 as i64) as i128);
            l.v357 = ((l.v358 as i64) as i128);
            l.v359 = l.v341;
            l.v360 = l.v361;
            l.v362 = l.v318;
            l.v363 = l.v308;
            return Some(if l.mem2.is_empty() { 428 } else { 430 });
        }
        428 => {
            return Some(121);
        }
        429 => {
            return Some(436);
        }
        430 => {
            l.v364 = (l.mem2.len() as i64);
            // memcpy: memcpy(mem2, (int64_t *)v339, size2);
            l.v327 = l.v364;
            l.v326 = l.v341;
            l.v328 = ((l.v324 as i64) as i16);
            l.v329 = l.v322;
            l.v330 = ((l.v321 as i64) as i32);
            l.v331 = 0_i64;
            l.v332 = 8_i64;
            l.v333 = l.v318;
            l.v334 = ((l.v316 as i64) as i32);
            l.v335 = ((l.v314 as i64) as i128);
            l.v336 = l.v364;
            l.v337 = l.v312;
            l.v338 = l.v308;
            return Some(if (l.v320 == 0_i64) { 431 } else { 433 });
        }
        431 => {
            return Some(360);
        }
        432 => {
            return Some(435);
        }
        433 => {
            return Some(497);
        }
        434 => {
            return Some(435);
        }
        435 => {
            return Some(436);
        }
        436 => {
            return Some(437);
        }
        437 => {
            return Some(438);
        }
        438 => {
            // g183 = v365;
            l.v366 = l.v367;
            l.v368 = l.v369;
            l.v370 = l.v371;
            l.v372 = ((l.v373 as i64) as i16);
            l.v374 = l.v375;
            l.v377 = ((l.v376 as i64) as i32);
            l.v378 = l.v379;
            l.v380 = l.v381;
            l.v382 = ((l.v383 as i64) as i32);
            l.v384 = ((l.v385 as i64) as i128);
            l.v386 = ((l.v387 as i64) as i128);
            l.v388 = ((l.v389 as i64) as i128);
            l.v390 = ((l.v391 as i64) as i128);
            l.v393 = l.v392;
            l.v394 = l.v395;
            l.v396 = l.v397;
            l.v398 = l.v399;
            return Some(440);
        }
        439 => {
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/30 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12ff720_part11(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    match pc {
        440 => {
            l.v400 = l.v366;
            l.v401 = l.v368;
            l.v402 = l.v370;
            l.v403 = ((l.v372 as i64) as i16);
            l.v404 = l.v374;
            l.v405 = l.v378;
            l.v406 = l.v380;
            l.v407 = ((l.v382 as i64) as i32);
            l.v408 = ((l.v384 as i64) as i128);
            l.v409 = ((l.v386 as i64) as i128);
            l.v410 = ((l.v388 as i64) as i128);
            l.v411 = ((l.v390 as i64) as i128);
            l.v412 = l.v393;
            l.v413 = l.v394;
            l.v414 = 0_i64;
            l.v415 = l.v398;
            l.fd = ((l.v377 as i64) as i32);
            return Some(320);
        }
        441 => {
            return Some(442);
        }
        442 => {
            panic!("allocation failed");
            return Some(474);
        }
        443 => {
            return Some(444);
        }
        444 => {
            l.v503 = l.v304;
            l.v543 = ((l.v302 as i64) as i128);
            l.v542 = ((l.v301 as i64) as i128);
            l.v541 = ((l.v300 as i64) as i128);
            l.v540 = ((l.v299 as i64) as i128);
            l.v507 = l.v298;
            l.v511 = l.v297;
            l.v539 = ((l.v296 as i64) as i32);
            l.v505 = l.v295;
            l.v538 = ((l.v294 as i64) as i16);
            l.v523 = (l.v511.wrapping_add(16_i64));
            l.v518 = l.v523;
            l.v499 = (0_i64 as u64);
            l.v527 = l.v303;
            l.v498 = 1_i64;
            return Some(if ((l.v499 as i64) == 0_i64) { 445 } else { 447 });
        }
        445 => {
            return Some(476);
        }
        446 => {
            return Some(453);
        }
        447 => {
            l.v888 = 0_i64;
            l.size11 = ((l.v499 as i64) as i32);
            l.mem12 = vec![0u8; ((l.size11 as i64) as usize).min(65536)];
            l.v470 = l.v505;
            l.v471 = l.v507;
            l.v469 = (l.v499 as i64);
            l.v465 = l.v503;
            l.v467 = l.v305;
            l.v468 = l.v511;
            return Some(if l.mem12.is_empty() { 448 } else { 450 });
        }
        448 => {
            return Some(547);
        }
        449 => {
            return Some(452);
        }
        450 => {
            // memcpy: memcpy(mem12, (int64_t *)v888, size11);
            l.v527 = l.v888;
            l.v498 = (l.mem12.len() as i64);
            return Some(476);
        }
        451 => {
            return Some(452);
        }
        452 => {
            return Some(453);
        }
        453 => {
            return Some(454);
        }
        454 => {
            // *(int64_t *)result2 = 0;
            // *(int64_t *)(result2 + 8) = 8;
            // *(int64_t *)(result2 + 16) = 0;
            l.v889 = l.v307;
            return Some(if ((l.v306 as i64) == 0_i64) { 455 } else { 457 });
        }
        455 => {
            l._ret = l.result2;
            return None;
        }
        456 => {
            return Some(457);
        }
        457 => {
            return Some(458);
        }
        458 => {
            // free((int64_t *)v889);
            l._ret = 0_i64;
            return None;
        }
        459 => {
            return Some(460);
        }
        460 => {
            l.v232 = l.v466;
            return Some(if (l.v247 < 4_i64) { 461 } else { 463 });
        }
        461 => {
            return Some(521);
        }
        462 => {
            return Some(473);
        }
        463 => {
            l.v563 = (1_i64 as i32);
            return Some(if (0_i64 != 1717793908_i64) { 464 } else { 466 });
        }
        464 => {
            return Some(521);
        }
        465 => {
            return Some(472);
        }
        466 => {
            l.v890 = (0_i64 as i32);
            l.v230 = l.v489;
            l.v228 = l.v472;
            l.v226 = ((l.v492 as i64) as i128);
            l.v224 = ((l.v493 as i64) as i128);
            l.v222 = ((l.v494 as i64) as i128);
            return Some(if ((l.v890 as i64) == 0_i64) { 467 } else { 469 });
        }
        467 => {
            return Some(102);
        }
        468 => {
            return Some(471);
        }
        469 => {
            l.v563 = (0_i64 as i32);
            return Some(521);
        }
        470 => {
            return Some(471);
        }
        471 => {
            return Some(472);
        }
        472 => {
            return Some(473);
        }
        473 => {
            return Some(474);
        }
        474 => {
            // function_172890(&g159);
            panic!("allocation failed");
            l._ret = 0_i64;
            return None;
        }
        475 => {
            return Some(476);
        }
        476 => {
            l.v497 = l.v498;
            l.v28 = (l.v499 as i64);
            l.v500 = 0_i64;
            l.v24 = l.v500;
            l.v501 = l.v500;
            l.v502 = 0_i64;
            // *v501 = v502;
            return Some(if (l.v502 == 0_i64) { 477 } else { 478 });
        }
        477 => {
            // function_15ef448(&v24);
            return Some(478);
        }
        478 => {
            l.size5 = 0_i64;
            l.mem5 = vec![0u8; (l.size5 as usize).min(65536)];
            l.v504 = l.v505;
            l.v506 = l.v507;
            l.v508 = l.v503;
            l.v509 = l.size5;
            l.v510 = l.v511;
            return Some(if l.mem5.is_empty() { 479 } else { 481 });
        }
        479 => {
            return Some(549);
        }
        _ => None,
    }
}

// split-helper 13/30 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12ff720_part12(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    match pc {
        480 => {
            return Some(496);
        }
        481 => {
            l.v515 = (l.mem5.len() as i64);
            l.v516 = (l.v515.wrapping_add(8_i64));
            l.v517 = (0_i64 as u64);
            l.v519 = (l.v517 as i64);
            l.v520 = 0_i64;
            l.v521 = l.v516;
            l.v522 = l.v523;
            l.v524 = l.v523;
            l.v525 = l.v516;
            l.v526 = l.v527;
            return Some(if ((l.v517 as i64) <= 9223372036854775784_i64) { 482 } else { 493 });
        }
        482 => {
            l.v528 = l.v522;
            l.v529 = 0_i64;
            l.size6 = 0_i64;
            l.mem6 = vec![0u8; (l.size6 as usize).min(65536)];
            l.v530 = l.size6;
            return Some(483);
        }
        483 => {
            return Some(if !l.mem6.is_empty() { 484 } else { 491 });
        }
        484 => {
            l.v531 = l.v521;
            l.v532 = (l.mem6.len() as i64);
            // *mem6 = 1;
            // *(int64_t *)(v532 + 8) = 1;
            // memcpy: memcpy((int64_t *)(v532 + 16), (int64_t *)v529, (int32_t)v519);
            // *(int64_t *)(v531 - 8) = v532;
            // *(int64_t *)v531 = v519;
            l.v533 = (l.v520.wrapping_add(1_i64));
            return Some(if (l.v533 == l.v503) { 485 } else { 487 });
        }
        485 => {
            // *(int64_t *)result2 = v503;
            // *(int64_t *)(result2 + 8) = v515;
            // *(int64_t *)(result2 + 16) = v503;
            l.v513 = l.result2;
            l.v514 = (l.v511.wrapping_add(8_i64));
            l.v512 = l.v503;
            return Some(681);
        }
        486 => {
            return Some(487);
        }
        487 => {
            l.v534 = (l.v531.wrapping_add(16_i64));
            l.v535 = (l.v528.wrapping_add(24_i64));
            l.v536 = (0_i64 as u64);
            l.v519 = (l.v536 as i64);
            l.v520 = l.v533;
            l.v521 = l.v534;
            l.v522 = l.v535;
            l.v524 = l.v535;
            l.v525 = l.v534;
            l.v526 = l.v529;
            return Some(if ((l.v536 as i64) > 9223372036854775784_i64) { 488 } else { 490 });
        }
        488 => {
            return Some(494);
        }
        489 => {
            return Some(490);
        }
        490 => {
            l.v528 = l.v522;
            l.v529 = 0_i64;
            l.size6 = 0_i64;
            // mem6 = malloc((int32_t)size6);
            l.v530 = l.size6;
            return Some(483);
        }
        491 => {
            panic!("allocation failed");
            l._ret = 0_i64;
            return None;
        }
        492 => {
            return Some(493);
        }
        493 => {
            return Some(494);
        }
        494 => {
            l.v537 = 0_i64;
            l.v367 = l.a5;
            l.v369 = l.v497;
            l.v371 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v499 as i64).wrapping_rem(_d) } });
            l.v373 = ((l.v538 as i64) as i16);
            l.v375 = l.v505;
            l.v376 = ((l.v539 as i64) as i32);
            l.v379 = l.v515;
            l.v381 = 9223372036854775784_i64;
            l.v383 = (-8_i64 as i32);
            l.v385 = ((l.v540 as i64) as i128);
            l.v387 = ((l.v541 as i64) as i128);
            l.v389 = ((l.v542 as i64) as i128);
            l.v391 = ((l.v543 as i64) as i128);
            l.v365 = l.v537;
            l.v392 = l.v524;
            l.v395 = l.v525;
            l.v397 = l.v526;
            l.v399 = l.v503;
            return Some(438);
        }
        495 => {
            return Some(496);
        }
        496 => {
            return Some(497);
        }
        497 => {
            l.size7 = 0_i64;
            l.v544 = l.size7;
            l.mem7 = vec![0u8; (l.size7 as usize).min(65536)];
            l.v545 = l.v544;
            l.v546 = l.v310;
            return Some(if l.mem7.is_empty() { 498 } else { 500 });
        }
        498 => {
            return Some(551);
        }
        499 => {
            return Some(520);
        }
        500 => {
            return Some(if (l.size7 != 0_i64) { 501 } else { 518 });
        }
        501 => {
            l.v547 = l.v310;
            l.v548 = 0_i64;
            l.v549 = 8_i64;
            l.v550 = 0_i64;
            l.v551 = 0_i64;
            l.v552 = 1_i64;
            return Some(if (l.v551 != 0_i64) { 502 } else { 506 });
        }
        502 => {
            l.v553 = 0_i64;
            l.size8 = (l.v551 as i32);
            l.mem8 = 0_i64;
            return Some(if (l.mem8 == 0_i64) { 503 } else { 505 });
        }
        503 => {
            panic!("allocation failed");
            l.v470 = l.v544;
            l.v471 = l.v318;
            l.v469 = l.v548;
            l.v465 = l.v547;
            l.v467 = l.v553;
            l.v468 = l.v550;
            return Some(547);
        }
        504 => {
            return Some(505);
        }
        505 => {
            // memcpy: memcpy(mem8, (int64_t *)v553, size8);
            l.v552 = l.mem8;
            return Some(506);
        }
        506 => {
            l.v554 = l.v552;
            l.v555 = (l.v548.wrapping_add(1_i64));
            l.v557 = (l.v550.wrapping_add(l.v556));
            // *(int64_t *)v557 = v551;
            // *(int64_t *)(v557 + 8) = v554;
            // *(int64_t *)(v557 + 16) = v551;
            return Some(507);
        }
        507 => {
            return Some(if (l.v555 != l.v320) { 508 } else { 517 });
        }
        508 => {
            l.v558 = (l.v550.wrapping_add(24_i64));
            l.v559 = l.v558;
            l.v547 = l.v554;
            l.v560 = (l.v549.wrapping_add(24_i64));
            l.v561 = l.v555;
            return Some(if (l.v558 == l.size7) { 509 } else { 511 });
        }
        509 => {
            return Some(517);
        }
        510 => {
            return Some(511);
        }
        511 => {
            l.v548 = l.v561;
            l.v549 = l.v560;
            l.v550 = l.v559;
            l.v551 = 0_i64;
            l.v552 = 1_i64;
            return Some(if (l.v551 != 0_i64) { 512 } else { 516 });
        }
        512 => {
            l.v553 = 0_i64;
            l.size8 = (l.v551 as i32);
            l.mem8 = 0_i64;
            return Some(if (l.mem8 == 0_i64) { 513 } else { 515 });
        }
        513 => {
            panic!("allocation failed");
            l.v470 = l.v544;
            l.v471 = l.v318;
            l.v469 = l.v548;
            l.v465 = l.v547;
            l.v467 = l.v553;
            l.v468 = l.v550;
            return Some(547);
        }
        514 => {
            return Some(515);
        }
        515 => {
            // memcpy: memcpy(mem8, (int64_t *)v553, size8);
            l.v552 = l.mem8;
            return Some(516);
        }
        516 => {
            l.v554 = l.v552;
            l.v555 = (l.v548.wrapping_add(1_i64));
            l.v557 = (l.v550.wrapping_add(l.v556));
            // *(int64_t *)v557 = v551;
            // *(int64_t *)(v557 + 8) = v554;
            // *(int64_t *)(v557 + 16) = v551;
            return Some(507);
        }
        517 => {
            return Some(518);
        }
        518 => {
            l.v328 = ((l.v324 as i64) as i16);
            l.v329 = l.v544;
            l.v330 = ((l.v321 as i64) as i32);
            l.v331 = l.v320;
            l.v332 = (l.mem7.len() as i64);
            l.v333 = l.v318;
            l.v334 = ((l.v316 as i64) as i32);
            l.v335 = ((l.v314 as i64) as i128);
            l.v336 = l.v327;
            l.v337 = l.v312;
            l.v338 = (l.v316 as i64);
            return Some(360);
        }
        519 => {
            return Some(520);
        }
        _ => None,
    }
}

// split-helper 14/30 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12ff720_part13(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    match pc {
        520 => {
            return Some(521);
        }
        521 => {
            l.v562 = ((l.v563 as i64) as i32);
            l.v564 = (l.v264.wrapping_add(528_i64));
            l.v565 = l.v564;
            l.size9 = (l.v233 as i32);
            l.v566 = l.v232;
            l.v567 = l.v233;
            l.v568 = (l.v264.wrapping_add(544_i64));
            l.v569 = (l.v264.wrapping_add(552_i64));
            l.v570 = (l.v564 as i128);
            l.v571 = (l.v264.wrapping_add(536_i64));
            l.v572 = ((l.v573 as i64) as i128);
            l.v574 = (l.v264.wrapping_add(556_i64));
            l.v575 = ((l.v492 as i64) as i128);
            l.v576 = ((l.v493 as i64) as i128);
            l.v577 = ((l.v494 as i64) as i128);
            l.v578 = 0_i64;
            l.v579 = l.v473;
            return Some(522);
        }
        522 => {
            return Some(if true { 523 } else { 545 });
        }
        523 => {
            l.v584 = l.v578;
            l.v585 = ((l.v577 as i64) as i128);
            l.v586 = ((l.v576 as i64) as i128);
            l.v587 = ((l.v575 as i64) as i128);
            l.v588 = 1_i64;
            return Some(if (l.v233 != 0_i64) { 524 } else { 528 });
        }
        524 => {
            l.mem9 = vec![0u8; ((l.size9 as i64) as usize).min(65536)];
            l.v582 = l.v565;
            l.v583 = l.v233;
            l.v580 = l.v579;
            l.v581 = l.v233;
            return Some(if l.mem9.is_empty() { 525 } else { 527 });
        }
        525 => {
            return Some(545);
        }
        526 => {
            return Some(527);
        }
        527 => {
            // memcpy: memcpy(mem9, v566, size9);
            l.v588 = (l.mem9.len() as i64);
            return Some(528);
        }
        528 => {
            l.v24 = -9223372036854775807_i64;
            // function_3ce4a0(v589, &v24, (int128_t)(int64_t)v464, v247, v584);
            return Some(if (l.v28 == -1_i64) { 529 } else { 532 });
        }
        529 => {
            l.v595 = l.v588;
            l.v591 = l.v567;
            l.v592 = ((l.v587 as i64) as i128);
            l.v593 = ((l.v586 as i64) as i128);
            l.v594 = ((l.v585 as i64) as i128);
            l.v590 = l.v595;
            return Some(if (0_i64 >= 2_i64) { 530 } else { 531 });
        }
        530 => {
            l.v24 = 0_i64;
            l.v591 = 0_i64;
            l.v592 = ((l.v587 as i64) as i128);
            l.v593 = ((l.v586 as i64) as i128);
            l.v594 = ((l.v585 as i64) as i128);
            l.v590 = l.v595;
            return Some(531);
        }
        531 => {
            return Some(541);
        }
        532 => {
            l.v596 = (0_i64 as u64);
            l.v597 = (0_i64 as u32);
            l.v598 = ((l.v597 as i64) as u64);
            return Some(if ((l.v596 as i64) > (l.v598 as i64)) { 533 } else { 534 });
        }
        533 => {
            l.v602 = 0_i64;
            l.v603 = (l.v602.wrapping_add(112_i64));
            l.v604 = (0_i64 as i32);
            // *v569 = *(int32_t *)v602;
            // __asm_movups_92(*(int128_t *)(v602 + 64), __asm_movups(v1));
            l.v605 = (0_i64 as i128);
            l.v606 = (0_i64 as i128);
            l.v607 = (0_i64 as i128);
            l.v608 = (0_i64 as i128);
            // __asm_movups_92(*(int128_t *)(v602 + 48), v608);
            // *(int128_t *)(v602 + 32) = (int128_t)__asm_movdqu_94(v607);
            // *(int128_t *)(v602 + 16) = (int128_t)__asm_movdqu_94(v606);
            // __asm_movups_92(*(int128_t *)v602, v605);
            // *(int32_t *)(v602 + 88) = v604;
            // *(int32_t *)(v602 + 92) = v597;
            l.v609 = (0_i64 as i128);
            // *(int128_t *)(v602 + 96) = (int128_t)__asm_movdqu_94(v609);
            // *v603 = v604;
            l.v599 = ((l.v609 as i64) as i128);
            l.v600 = ((l.v607 as i64) as i128);
            l.v601 = ((l.v608 as i64) as i128);
            return Some(540);
        }
        534 => {
            l.v239 = l.v565;
            l.v243 = -9223372036854775807_i64;
            l.v245 = l.v464;
            l.v250 = ((l.v586 as i64) as i128);
            l.v252 = ((l.v585 as i64) as i128);
            l.v256 = l.v247;
            l.v260 = l.v247;
            l.v262 = l.v232;
            return Some(if ((l.v596 as i64) >= 4294967295_i64) { 535 } else { 537 });
        }
        535 => {
            return Some(114);
        }
        536 => {
            return Some(537);
        }
        537 => {
            return Some(if ((l.v596 as i64) == 0_i64) { 538 } else { 539 });
        }
        538 => {
            // function_178980(v570);
            return Some(539);
        }
        539 => {
            l.v610 = 0_i64;
            // __asm_movups_92(*(int128_t *)(v610 + 64), __asm_movups(v1));
            l.v611 = (0_i64 as i128);
            l.v612 = (0_i64 as i128);
            l.v613 = (0_i64 as i128);
            l.v614 = (0_i64 as i128);
            // __asm_movups_92(*(int128_t *)(v610 + 48), v614);
            // *(int128_t *)(v610 + 32) = (int128_t)__asm_movdqu_94(v613);
            // *(int128_t *)(v610 + 16) = (int128_t)__asm_movdqu_94(v612);
            // __asm_movups_92(*(int128_t *)v610, v611);
            // *(int32_t *)(v610 + 88) = 1;
            l.v615 = ((l.v596 as i64) as i32);
            // *(int32_t *)(v610 + 92) = v615;
            l.v616 = (0_i64 as i128);
            // *(int128_t *)(v610 + 96) = (int128_t)__asm_movdqu_94(v616);
            // *(int32_t *)(v610 + 112) = 1;
            // *v568 = v596 + 1;
            // *v569 = v615 + 1;
            l.v599 = ((l.v616 as i64) as i128);
            l.v600 = ((l.v613 as i64) as i128);
            l.v601 = ((l.v614 as i64) as i128);
            return Some(540);
        }
        540 => {
            // *v574 = *v574 + 1;
            l.v591 = l.v567;
            l.v592 = ((l.v599 as i64) as i128);
            l.v593 = ((l.v600 as i64) as i128);
            l.v594 = ((l.v601 as i64) as i128);
            l.v590 = (l.v596 as i64);
            return Some(541);
        }
        541 => {
            l.v617 = (l.v584.wrapping_add(1_i64));
            l.v575 = ((l.v592 as i64) as i128);
            l.v576 = ((l.v593 as i64) as i128);
            l.v577 = ((l.v594 as i64) as i128);
            l.v578 = 0_i64;
            l.v579 = l.v590;
            l.v230 = l.v591;
            l.v228 = l.v565;
            l.v226 = ((l.v592 as i64) as i128);
            l.v224 = ((l.v593 as i64) as i128);
            l.v222 = ((l.v594 as i64) as i128);
            return Some(if ((l.v562 as i64) == l.v617) { 542 } else { 544 });
        }
        542 => {
            return Some(102);
        }
        543 => {
            return Some(544);
        }
        544 => {
            return Some(522);
        }
        545 => {
            return Some(553);
        }
        546 => {
            return Some(547);
        }
        547 => {
            panic!("allocation failed");
            l.v504 = l.v470;
            l.v506 = l.v471;
            l.v508 = l.v465;
            l.v509 = l.v467;
            l.v510 = l.v468;
            return Some(549);
        }
        548 => {
            return Some(549);
        }
        549 => {
            panic!("allocation failed");
            l.v582 = l.v504;
            l.v583 = l.v506;
            l.v580 = l.v508;
            l.v581 = l.v510;
            return Some(553);
        }
        550 => {
            return Some(551);
        }
        551 => {
            l.v618 = l.v545;
            panic!("allocation failed");
            l.v619 = l.v618;
            l.v620 = l.v546;
            return Some(555);
        }
        552 => {
            return Some(553);
        }
        553 => {
            panic!("allocation failed");
            l.v29 = l.v582;
            l.v33 = l.v583;
            l.v9 = l.v580;
            return Some(557);
        }
        554 => {
            return Some(555);
        }
        555 => {
            panic!("allocation failed");
            l.v621 = l.v620;
            return Some(559);
        }
        556 => {
            return Some(557);
        }
        557 => {
            panic!("allocation failed");
            l.v545 = l.v29;
            l.v546 = l.v9;
            return Some(551);
        }
        558 => {
            return Some(559);
        }
        559 => {
            panic!("allocation failed");
            l.v496 = l.v621;
            return Some(410);
        }
        _ => None,
    }
}

// split-helper 15/30 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12ff720_part14(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    match pc {
        560 => {
            return Some(561);
        }
        561 => {
            l.v622 = l.v234;
            l.v623 = (l.v464 as u64);
            l.v624 = (l.v622 | (l.v623 as i64));
            return Some(if (l.v624 < 4294967296_i64) { 562 } else { 563 });
        }
        562 => {
            l.v625 = 0_i64;
            return Some(564);
        }
        563 => {
            l.v625 = ({ let _d = l.v622; if _d == 0 { 0_i64 } else { (l.v623 as i64).wrapping_rem(_d) } });
            return Some(564);
        }
        564 => {
            l.v626 = (l.v625.wrapping_add(l.v247));
            l.v627 = 1_i64;
            l.v628 = (l.v623 as i64);
            return Some(if (l.v626 != 0_i64) { 565 } else { 575 });
        }
        565 => {
            return Some(if (l.v622 == 0_i64) { 566 } else { 571 });
        }
        566 => {
            l.v629 = (0_i64 as i32);
            l.v630 = (l.v629 as i64);
            // g184 = v630;
            return Some(if ((l.v629 as i64) == 0_i64) { 567 } else { 570 });
        }
        567 => {
            return Some(568);
        }
        568 => {
            l._ret = 0_i64;
            return None;
        }
        569 => {
            return Some(570);
        }
        570 => {
            l.v631 = (l.v630 | (l.v623 as i64));
            return Some(571);
        }
        571 => {
            l.v632 = (l.v622 as u64);
            return Some(if (l.v624 < 4294967296_i64) { 572 } else { 573 });
        }
        572 => {
            l.v633 = 0_i64;
            return Some(574);
        }
        573 => {
            l.v633 = ({ let _d = (l.v632 as i64); if _d == 0 { 0_i64 } else { (l.v623 as i64).wrapping_rem(_d) } });
            return Some(574);
        }
        574 => {
            l.v627 = l.v626;
            l.v628 = ((l.v623 as i64).wrapping_sub(l.v633));
            return Some(575);
        }
        575 => {
            l.v634 = 0_i64;
            // munmap((int64_t *)v628, (int32_t)v627);
            // close(fd2);
            l.v635 = (l.v264.wrapping_add(536_i64));
            l.v636 = 0_i64;
            l.v637 = (l.v264.wrapping_add(544_i64));
            l.v638 = 0_i64;
            l.v639 = 0_i64;
            l.v640 = (l.v639.wrapping_add(l.v636));
            l.v641 = 0_i64;
            l.v642 = (l.v641.wrapping_add(l.v636));
            return Some(if (l.v643 == 0_i64) { 576 } else { 583 });
        }
        576 => {
            l.v644 = l.v642;
            l.v645 = (l.v641.wrapping_sub(l.v639));
            return Some(577);
        }
        577 => {
            return Some(if (l.v645 != 0_i64) { 578 } else { 582 });
        }
        578 => {
            l.v646 = l.v644;
            l.v647 = (l.v646.wrapping_add(120_i64));
            l.v644 = l.v647;
            l.v648 = (l.v645.wrapping_add(120_i64));
            return Some(if (0_i64 != 0_i64) { 579 } else { 581 });
        }
        579 => {
            l.v649 = ((l.v227 as i64) as i128);
            l.v650 = ((l.v225 as i64) as i128);
            l.v651 = ((l.v223 as i64) as i128);
            l.v652 = 0_i64;
            l.v653 = l.v647;
            l.v654 = (0_i64 as i32);
            return Some(212);
        }
        580 => {
            return Some(581);
        }
        581 => {
            l.v645 = l.v648;
            return Some(577);
        }
        582 => {
            return Some(619);
        }
        583 => {
            l.v655 = (0_i64 as i128);
            l.v656 = l.v642;
            return Some(584);
        }
        584 => {
            return Some(if true { 585 } else { 618 });
        }
        585 => {
            return Some(586);
        }
        586 => {
            l.v657 = l.v656;
            return Some(if (l.v657 == l.v640) { 587 } else { 589 });
        }
        587 => {
            return Some(123);
        }
        588 => {
            return Some(589);
        }
        589 => {
            l.v658 = (l.v657.wrapping_add(120_i64));
            return Some(590);
        }
        590 => {
            return Some(if (0_i64 == 0_i64) { 591 } else { 595 });
        }
        591 => {
            l.v657 = l.v658;
            return Some(if (l.v657 == l.v640) { 592 } else { 594 });
        }
        592 => {
            return Some(123);
        }
        593 => {
            return Some(594);
        }
        594 => {
            l.v658 = (l.v657.wrapping_add(120_i64));
            return Some(590);
        }
        595 => {
            l.v659 = (0_i64 as u32);
            l.v660 = (l.v659 as i64);
            l.v661 = (0_i64 as u32);
            l.v662 = 0_i64;
            l.v663 = (0_i64 as u64);
            l.v664 = (0_i64 as i128);
            l.v665 = (0_i64 as i128);
            l.v666 = 0_i64;
            l.v667 = 0_i64;
            return Some(596);
        }
        596 => {
            return Some(if true { 597 } else { 617 });
        }
        597 => {
            l.v668 = l.v667;
            l.v669 = 0_i64;
            l.v670 = (0_i64 as i128);
            l.v671 = (0_i64 as i128);
            l.v672 = (0_i64 as i32);
            return Some(if ((l.v672 as i64) != 0_i64) { 598 } else { 612 });
        }
        598 => {
            l.v673 = (l.v672 as i64);
            return Some(599);
        }
        599 => {
            return Some(if true { 600 } else { 611 });
        }
        _ => None,
    }
}

// split-helper 16/30 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12ff720_part15(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    match pc {
        600 => {
            return Some(601);
        }
        601 => {
            l.v674 = l.v673;
            l.v675 = 0_i64;
            return Some(if (0_i64 != (l.v661 as i64)) { 602 } else { 604 });
        }
        602 => {
            return Some(226);
        }
        603 => {
            return Some(610);
        }
        604 => {
            l.v656 = l.v658;
            return Some(if (0_i64 == (l.v659 as i64)) { 605 } else { 607 });
        }
        605 => {
            return Some(586);
        }
        606 => {
            return Some(609);
        }
        607 => {
            return Some(226);
        }
        608 => {
            return Some(609);
        }
        609 => {
            return Some(610);
        }
        610 => {
            return Some(599);
        }
        611 => {
            return Some(612);
        }
        612 => {
            return Some(613);
        }
        613 => {
            l.v676 = (0_i64 as i128);
            l.v677 = (0_i64 as i32);
            l.v649 = ((l.v655 as i64) as i128);
            l.v650 = ((l.v676 as i64) as i128);
            l.v651 = ((l.v671 as i64) as i128);
            l.v652 = l.v660;
            l.v653 = l.v658;
            l.v654 = ((l.v661 as i64) as i32);
            return Some(if ((l.v677 as i64) != 0_i64) { 614 } else { 616 });
        }
        614 => {
            return Some(212);
        }
        615 => {
            return Some(616);
        }
        616 => {
            l.v667 = (l.v668.wrapping_add(16_i64));
            l.v666 = (l.v667.wrapping_add(l.v669));
            return Some(596);
        }
        617 => {
            return Some(584);
        }
        618 => {
            return Some(619);
        }
        619 => {
            return Some(123);
        }
        620 => {
            return Some(621);
        }
        621 => {
            l.v887 = 0_i64;
            // *v887 = *v887 - 1;
            l.v294 = (513_i64 as i16);
            l.v295 = l.v41;
            l.v296 = (1_i64 as i32);
            l.v297 = l.v44;
            l.v298 = l.size;
            l.v299 = ((l.v40 as i64) as i128);
            l.v300 = ((l.v46 as i64) as i128);
            l.v301 = ((l.v48 as i64) as i128);
            l.v303 = l.v8;
            l.v304 = l.v43;
            l.v305 = l.v11;
            return Some(444);
        }
        622 => {
            return Some(623);
        }
        623 => {
            l.v891 = l.v16;
            l.v892 = l.v12;
            l.v893 = 0_i64;
            l.v894 = 1_i64;
            return Some(if (l.v893 == 0_i64) { 624 } else { 626 });
        }
        624 => {
            return Some(633);
        }
        625 => {
            return Some(632);
        }
        626 => {
            l.size12 = (l.v893 as i32);
            l.mem13 = vec![0u8; ((l.size12 as i64) as usize).min(65536)];
            l.v342 = l.v39;
            l.v344 = l.v42;
            l.v346 = -1_i64;
            l.v348 = (513_i64 as i16);
            l.v349 = l.v41;
            l.v350 = l.a3;
            l.v351 = l.size;
            l.v352 = ((l.v38 as i64) as i32);
            l.v353 = ((l.v40 as i64) as i128);
            l.v355 = ((l.v46 as i64) as i128);
            l.v359 = l.v891;
            l.v360 = 1_i64;
            l.v362 = l.v893;
            l.v363 = l.v892;
            return Some(if !l.mem13.is_empty() { 627 } else { 629 });
        }
        627 => {
            // memcpy: memcpy(mem13, (int64_t *)*(int64_t *)(v891 + 8), size12);
            l.v894 = (l.mem13.len() as i64);
            return Some(633);
        }
        628 => {
            return Some(631);
        }
        629 => {
            return Some(121);
        }
        630 => {
            return Some(631);
        }
        631 => {
            return Some(632);
        }
        632 => {
            return Some(633);
        }
        633 => {
            l.v895 = (l.v15.wrapping_add(1_i64));
            l.v896 = (l.v892.wrapping_add(l.v44));
            // *(int64_t *)v896 = v893;
            // *(int64_t *)(v896 + 8) = v894;
            // *(int64_t *)(v896 + 16) = v893;
            l.v8 = l.v894;
            l.v11 = l.v893;
            return Some(if (l.v43 == l.v895) { 634 } else { 636 });
        }
        634 => {
            return Some(621);
        }
        635 => {
            return Some(642);
        }
        636 => {
            l.v897 = (l.v892.wrapping_add(24_i64));
            l.v12 = l.v897;
            l.v15 = l.v895;
            l.v16 = (l.v891.wrapping_add(24_i64));
            l.v8 = l.v894;
            l.v11 = l.v893;
            return Some(if (l.size == l.v897) { 637 } else { 639 });
        }
        637 => {
            return Some(621);
        }
        638 => {
            return Some(641);
        }
        639 => {
            return Some(623);
        }
        _ => None,
    }
}

// split-helper 17/30 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12ff720_part16(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    match pc {
        640 => {
            return Some(641);
        }
        641 => {
            return Some(642);
        }
        642 => {
            return Some(643);
        }
        643 => {
            return Some(if (l.v204 == -1_i64) { 644 } else { 650 });
        }
        644 => {
            l.v900 = (l.v220.wrapping_add(16_i64));
            // *v900 = *v900 + 1;
            l.v294 = (513_i64 as i16);
            l.v295 = l.v219;
            l.v296 = ((l.v477 as i64) as i32);
            l.v297 = 8_i64;
            l.v298 = l.v210;
            l.v299 = ((l.v174 as i64) as i128);
            l.v300 = ((l.v203 as i64) as i128);
            l.v301 = ((l.v190 as i64) as i128);
            l.v302 = ((l.v202 as i64) as i128);
            l.v303 = l.v206;
            l.v304 = l.v207;
            l.v305 = -1_i64;
            l.v306 = ((l.v477 as i64) as i32);
            l.v307 = 8_i64;
            return Some(if (l.v208 != 0_i64) { 645 } else { 647 });
        }
        645 => {
            return Some(444);
        }
        646 => {
            return Some(649);
        }
        647 => {
            return Some(454);
        }
        648 => {
            return Some(649);
        }
        649 => {
            return Some(656);
        }
        650 => {
            return Some(if (l.v206 == 0_i64) { 651 } else { 653 });
        }
        651 => {
            return Some(657);
        }
        652 => {
            return Some(655);
        }
        653 => {
            l.v898 = l.v206;
            l.v899 = (l.v205.wrapping_add(8_i64));
            return Some(669);
        }
        654 => {
            return Some(655);
        }
        655 => {
            return Some(656);
        }
        656 => {
            return Some(657);
        }
        657 => {
            return Some(if (l.v204 == 0_i64) { 658 } else { 660 });
        }
        658 => {
            return Some(663);
        }
        659 => {
            return Some(662);
        }
        660 => {
            // free((int64_t *)v205);
            return Some(663);
        }
        661 => {
            return Some(662);
        }
        662 => {
            return Some(663);
        }
        663 => {
            l.v901 = (l.v220.wrapping_add(16_i64));
            // *v901 = *v901 + 1;
            l.v294 = (513_i64 as i16);
            l.v295 = l.v219;
            l.v296 = ((l.v477 as i64) as i32);
            l.v297 = 8_i64;
            l.v298 = l.v210;
            l.v299 = ((l.v174 as i64) as i128);
            l.v300 = ((l.v203 as i64) as i128);
            l.v301 = ((l.v190 as i64) as i128);
            l.v302 = ((l.v202 as i64) as i128);
            l.v303 = 0_i64;
            l.v304 = l.v207;
            l.v305 = l.v204;
            l.v306 = ((l.v477 as i64) as i32);
            l.v307 = 8_i64;
            return Some(if (l.v208 != 0_i64) { 664 } else { 666 });
        }
        664 => {
            return Some(444);
        }
        665 => {
            return Some(668);
        }
        666 => {
            return Some(454);
        }
        667 => {
            return Some(668);
        }
        668 => {
            return Some(669);
        }
        669 => {
            l.v902 = l.v899;
            return Some(if (0_i64 == 0_i64) { 670 } else { 672 });
        }
        670 => {
            return Some(675);
        }
        671 => {
            return Some(674);
        }
        672 => {
            // free((int64_t *)*(int64_t *)v902);
            return Some(675);
        }
        673 => {
            return Some(674);
        }
        674 => {
            return Some(675);
        }
        675 => {
            l.v903 = (l.v898.wrapping_sub(1_i64));
            l.v898 = l.v903;
            l.v899 = (l.v902.wrapping_add(24_i64));
            return Some(if (l.v903 == 0_i64) { 676 } else { 678 });
        }
        676 => {
            return Some(657);
        }
        677 => {
            return Some(680);
        }
        678 => {
            return Some(669);
        }
        679 => {
            return Some(680);
        }
        _ => None,
    }
}

// split-helper 18/30 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12ff720_part17(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    match pc {
        680 => {
            return Some(681);
        }
        681 => {
            l.v904 = l.v514;
            l.v905 = l.v513;
            return Some(if (0_i64 == 0_i64) { 682 } else { 684 });
        }
        682 => {
            return Some(687);
        }
        683 => {
            return Some(686);
        }
        684 => {
            // free((int64_t *)*(int64_t *)v904);
            l.v905 = 0_i64;
            return Some(687);
        }
        685 => {
            return Some(686);
        }
        686 => {
            return Some(687);
        }
        687 => {
            l.v906 = (l.v512.wrapping_sub(1_i64));
            l.v513 = l.v905;
            l.v514 = (l.v904.wrapping_add(24_i64));
            l.v512 = l.v906;
            return Some(if (l.v906 == 0_i64) { 688 } else { 694 });
        }
        688 => {
            l.v889 = l.v511;
            return Some(if ((l.v539 as i64) == 0_i64) { 689 } else { 691 });
        }
        689 => {
            return None;
        }
        690 => {
            return Some(693);
        }
        691 => {
            return Some(458);
        }
        692 => {
            return Some(693);
        }
        693 => {
            return Some(696);
        }
        694 => {
            return Some(681);
        }
        695 => {
            return Some(696);
        }
        696 => {
            return Some(697);
        }
        697 => {
            l.v907 = l.v762;
            l.v908 = ((l.v772 as i64) as i128);
            l.v909 = l.v764;
            l.v910 = l.v760;
            l.v911 = ((l.v770 as i64) as i128);
            l.v912 = ((l.v768 as i64) as i128);
            l.v913 = l.v909;
            l.v914 = ((l.v768 as i64) as i128);
            l.v915 = ((l.v770 as i64) as i128);
            l.v916 = ((l.v908 as i64) as i128);
            l.v917 = l.v907;
            return Some(if (l.v760 == l.v640) { 698 } else { 700 });
        }
        698 => {
            return Some(709);
        }
        699 => {
            return Some(702);
        }
        700 => {
            return Some(711);
        }
        701 => {
            return Some(702);
        }
        702 => {
            return Some(703);
        }
        703 => {
            l.v918 = l.v763;
            l.v919 = ((l.v773 as i64) as i128);
            l.v920 = ((l.v771 as i64) as i128);
            l.v921 = ((l.v769 as i64) as i128);
            l.v922 = l.v765;
            l.v923 = l.v761;
            l.v913 = l.v922;
            l.v914 = ((l.v921 as i64) as i128);
            l.v915 = ((l.v920 as i64) as i128);
            l.v916 = ((l.v919 as i64) as i128);
            l.v917 = l.v918;
            return Some(if (l.v761 == l.v640) { 704 } else { 706 });
        }
        704 => {
            return Some(709);
        }
        705 => {
            return Some(708);
        }
        706 => {
            return Some(713);
        }
        707 => {
            return Some(708);
        }
        708 => {
            return Some(709);
        }
        709 => {
            l.v924 = ((l.v916 as i64) as i128);
            l.v925 = ((l.v915 as i64) as i128);
            l.v926 = l.v913;
            l.v927 = l.v28;
            l.v928 = 0_i64;
            l.v929 = 0_i64;
            l.v930 = (l.v929.wrapping_shr((56_i64 as u32)));
            l.v931 = (l.v1 as i64);
            l.v932 = (l.v237 as i64);
            l.v933 = (l.v1 as i64);
            l.v935 = (0_i64 as u64);
            l.v936 = (l.v929.wrapping_shr((51_i64 as u32)));
            l.size13 = (l.v936 as i32);
            l.v937 = l.v930;
            l.v938 = ({ let _d = 65536_i64; if _d == 0 { 0_i64 } else { (l.v935 as i64).wrapping_rem(_d) } });
            l.v939 = l.v643;
            l.v940 = (l.v930.wrapping_add(16_i64));
            l.v941 = 0_i64;
            l.v942 = ((l.v935 as i64) as i16);
            l.v943 = (0_i64 ^ -9223372036854775808_i64);
            l.v944 = l.v643;
            l.v945 = l.v932;
            l.v946 = (l.v264.wrapping_add(552_i64));
            l.v947 = (l.v264.wrapping_add(556_i64));
            l.v948 = (l.v264.wrapping_add(528_i64));
            l.v949 = l.v948;
            l.v950 = (l.v948 as i128);
            l.v951 = l.v766;
            l.v952 = l.v229;
            l.v953 = l.v464;
            l.v954 = ((l.v914 as i64) as i128);
            l.v955 = 0_i64;
            l.v956 = l.v766;
            return Some(723);
        }
        710 => {
            return Some(711);
        }
        711 => {
            l.v993 = ((l.v912 as i64) as i128);
            l.v994 = ((l.v911 as i64) as i128);
            l.v985 = l.v910;
            return Some(741);
        }
        712 => {
            return Some(713);
        }
        713 => {
            l.v1216 = l.v923;
            l.v1217 = (l.v1216.wrapping_add(120_i64));
            return Some(if (0_i64 == 0_i64) { 714 } else { 720 });
        }
        714 => {
            l.v923 = l.v1217;
            l.v913 = l.v922;
            l.v914 = ((l.v921 as i64) as i128);
            l.v915 = ((l.v920 as i64) as i128);
            l.v916 = ((l.v919 as i64) as i128);
            l.v917 = l.v918;
            return Some(if (l.v1217 == l.v640) { 715 } else { 717 });
        }
        715 => {
            return Some(709);
        }
        716 => {
            return Some(719);
        }
        717 => {
            return Some(713);
        }
        718 => {
            return Some(719);
        }
        719 => {
            return Some(722);
        }
        _ => None,
    }
}

// split-helper 19/30 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12ff720_part18(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    match pc {
        720 => {
            l.v1009 = l.v922;
            l.v1008 = ((l.v921 as i64) as i128);
            l.v1006 = ((l.v920 as i64) as i128);
            l.v1004 = ((l.v919 as i64) as i128);
            l.v1002 = l.v918;
            l.v1049 = (0_i64 as i32);
            l.v1050 = l.v1217;
            l.v1000 = 0_i64;
            return Some(761);
        }
        721 => {
            return Some(722);
        }
        722 => {
            return Some(723);
        }
        723 => {
            l.v957 = l.v956;
            l.v958 = l.v955;
            l.v959 = ((l.v954 as i64) as i128);
            l.v960 = l.v953;
            l.v961 = l.v952;
            l.v962 = l.v951;
            l.v963 = (0_i64 as u32);
            l.v964 = ((l.v963 as i64) as u64);
            l.v965 = 0_i64;
            l.v966 = l.v962;
            l.v967 = l.v961;
            l.v968 = l.v960;
            l.v969 = ((l.v959 as i64) as i128);
            l.v970 = l.v958;
            l.v971 = l.v957;
            return Some(if (0_i64 == 0_i64) { 724 } else { 726 });
        }
        724 => {
            return Some(751);
        }
        725 => {
            return Some(740);
        }
        726 => {
            l.v979 = (0_i64 as u32);
            l.v980 = 0_i64;
            l.v981 = (l.v980.wrapping_add(112_i64));
            l.v966 = l.v962;
            l.v967 = l.v961;
            l.v968 = l.v960;
            l.v969 = ((l.v959 as i64) as i128);
            l.v970 = l.v958;
            l.v971 = l.v957;
            return Some(if (0_i64 != (l.v979 as i64)) { 727 } else { 729 });
        }
        727 => {
            return Some(751);
        }
        728 => {
            return Some(739);
        }
        729 => {
            // function_12937c0(v589, v965 + v980, v963, (int128_t)v980);
            l.v982 = l.v28;
            l.v978 = 8_i64;
            l.v983 = ((l.v959 as i64) as i128);
            l.v977 = 0_i64;
            l.v973 = l.v958;
            return Some(if (l.v929 == 0_i64) { 730 } else { 732 });
        }
        730 => {
            return Some(777);
        }
        731 => {
            return Some(738);
        }
        732 => {
            l.mem14 = 0_i64;
            l.v619 = l.v936;
            l.v620 = l.v958;
            return Some(if (l.mem14 == 0_i64) { 733 } else { 735 });
        }
        733 => {
            return Some(555);
        }
        734 => {
            return Some(737);
        }
        735 => {
            l.v975 = 0_i64;
            l.v974 = l.v957;
            l.v972 = l.v962;
            l.v976 = l.v930;
            return Some(861);
        }
        736 => {
            return Some(737);
        }
        737 => {
            return Some(738);
        }
        738 => {
            return Some(739);
        }
        739 => {
            return Some(740);
        }
        740 => {
            return Some(741);
        }
        741 => {
            l.v984 = l.v985;
            l.v986 = (l.v984.wrapping_add(120_i64));
            return Some(if (0_i64 == 0_i64) { 742 } else { 748 });
        }
        742 => {
            l.v985 = l.v986;
            l.v913 = l.v909;
            l.v914 = ((l.v993 as i64) as i128);
            l.v915 = ((l.v994 as i64) as i128);
            l.v916 = ((l.v908 as i64) as i128);
            l.v917 = l.v907;
            return Some(if (l.v986 == l.v640) { 743 } else { 745 });
        }
        743 => {
            return Some(709);
        }
        744 => {
            return Some(747);
        }
        745 => {
            return Some(741);
        }
        746 => {
            return Some(747);
        }
        747 => {
            return Some(750);
        }
        748 => {
            l.v989 = (0_i64 as u32);
            l.v990 = (l.v989 as i64);
            l.v991 = (0_i64 as u32);
            l.v995 = 0_i64;
            l.v996 = (0_i64 as u64);
            l.v997 = (0_i64 as i128);
            l.v992 = (0_i64 as i128);
            l.v987 = 0_i64;
            l.v988 = 0_i64;
            return Some(771);
        }
        749 => {
            return Some(750);
        }
        750 => {
            return Some(751);
        }
        751 => {
            l.v998 = (l.v971.wrapping_add(8_i64));
            l.v951 = l.v966;
            l.v952 = l.v967;
            l.v953 = l.v968;
            l.v954 = ((l.v969 as i64) as i128);
            l.v955 = l.v970;
            l.v956 = l.v998;
            return Some(if (l.v998 == l.v928) { 752 } else { 758 });
        }
        752 => {
            return Some(if (l.v927 == 0_i64) { 753 } else { 755 });
        }
        753 => {
            return Some(123);
        }
        754 => {
            return Some(757);
        }
        755 => {
            // free(mem11);
            return Some(123);
        }
        756 => {
            return Some(757);
        }
        757 => {
            return Some(760);
        }
        758 => {
            return Some(723);
        }
        759 => {
            return Some(760);
        }
        _ => None,
    }
}

// split-helper 20/30 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12ff720_part19(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    match pc {
        760 => {
            return Some(761);
        }
        761 => {
            l.v999 = l.v1000;
            l.v1001 = l.v1002;
            l.v1003 = ((l.v1004 as i64) as i128);
            l.v1005 = ((l.v1006 as i64) as i128);
            l.v1007 = ((l.v1008 as i64) as i128);
            l.v913 = l.v1009;
            l.v914 = ((l.v1007 as i64) as i128);
            l.v915 = ((l.v1005 as i64) as i128);
            l.v916 = ((l.v1003 as i64) as i128);
            l.v917 = l.v1001;
            return Some(if (l.v999 != 0_i64) { 762 } else { 768 });
        }
        762 => {
            l.v1010 = ((l.v1003 as i64) as i128);
            return Some(if (l.v1001 == l.v28) { 763 } else { 765 });
        }
        763 => {
            // function_1dc630(v589, v1001, 1, 4, 8);
            l.v1010 = (0_i64 as i128);
            return Some(943);
        }
        764 => {
            return Some(767);
        }
        765 => {
            return Some(943);
        }
        766 => {
            return Some(767);
        }
        767 => {
            return Some(770);
        }
        768 => {
            return Some(709);
        }
        769 => {
            return Some(770);
        }
        770 => {
            return Some(771);
        }
        771 => {
            l.v1011 = l.v988;
            l.v1012 = 0_i64;
            l.v1013 = (0_i64 as i128);
            l.v1014 = (0_i64 as i128);
            l.v1015 = (0_i64 as i32);
            return Some(if ((l.v1015 as i64) == 0_i64) { 772 } else { 774 });
        }
        772 => {
            return Some(827);
        }
        773 => {
            return Some(776);
        }
        774 => {
            l.v1016 = (l.v1015 as i64);
            return Some(847);
        }
        775 => {
            return Some(776);
        }
        776 => {
            return Some(777);
        }
        777 => {
            l.v1017 = l.v973;
            l.v1018 = ((l.v983 as i64) as i128);
            l.v1019 = l.v978;
            l.v1020 = ((l.v963 as i64) as u64);
            l.v1021 = 0_i64;
            l.v1022 = l.v938;
            l.v1023 = l.v962;
            l.v1024 = l.v960;
            l.v1025 = 0_i64;
            l.v1026 = 0_i64;
            l.v1027 = l.v1017;
            return Some(if (0_i64 == 0_i64) { 778 } else { 780 });
        }
        778 => {
            return Some(833);
        }
        779 => {
            return Some(826);
        }
        780 => {
            l.v1022 = l.v938;
            l.v1023 = l.v962;
            l.v1024 = l.v960;
            l.v1025 = l.v980;
            l.v1026 = 0_i64;
            l.v1027 = l.v1017;
            return Some(if (0_i64 != (l.v979 as i64)) { 781 } else { 783 });
        }
        781 => {
            return Some(833);
        }
        782 => {
            return Some(825);
        }
        783 => {
            l.v1039 = (l.v1021.wrapping_add(l.v980));
            // function_3cdc60(v589, v1039 + 48);
            l.v1040 = l.v28;
            return Some(if (l.v1040 == -1_i64) { 784 } else { 786 });
        }
        784 => {
            return Some(833);
        }
        785 => {
            return Some(824);
        }
        786 => {
            l.v1034 = 0_i64;
            l.v1041 = 0_i64;
            return Some(if (l.v1041 == 0_i64) { 787 } else { 793 });
        }
        787 => {
            l.v1042 = 0_i64;
            l.v1043 = 0_i64;
            l.v1044 = l.v962;
            l.v1045 = 0_i64;
            // *v1044 = v1045;
            l.v1033 = l.v960;
            l.v1031 = l.v1042;
            l.v1029 = l.v1017;
            l.v1030 = l.v1043;
            return Some(if (l.v1045 != 0_i64) { 788 } else { 790 });
        }
        788 => {
            return Some(985);
        }
        789 => {
            return Some(792);
        }
        790 => {
            // function_19bff20(v962, v930);
            l.v1033 = l.v960;
            l.v1031 = l.v1042;
            l.v1029 = l.v1017;
            l.v1030 = l.v1043;
            return Some(985);
        }
        791 => {
            return Some(792);
        }
        792 => {
            return Some(823);
        }
        793 => {
            l.v1035 = l.v962;
            return Some(if (l.v1041 != 1_i64) { 794 } else { 800 });
        }
        794 => {
            l.v1036 = (l.v807 as i64);
            l.v1037 = (0_i64 as u64);
            return Some(if (l.v1040 == 0_i64) { 795 } else { 797 });
        }
        795 => {
            return Some(1030);
        }
        796 => {
            return Some(799);
        }
        797 => {
            // free(v1035);
            return Some(1030);
        }
        798 => {
            return Some(799);
        }
        799 => {
            return Some(822);
        }
        _ => None,
    }
}

// split-helper 21/30 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12ff720_part20(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    match pc {
        800 => {
            l.v28 = 1881195675648_i64;
            // function_18406f0(&v24, v589, v930, v643);
            return Some(if (l.v24 == 0_i64) { 801 } else { 819 });
        }
        801 => {
            l.v1028 = l.v930;
            return Some(if (0_i64 != 0_i64) { 802 } else { 804 });
        }
        802 => {
            return Some(1062);
        }
        803 => {
            return Some(818);
        }
        804 => {
            return Some(if (l.v929 >= 0_i64) { 805 } else { 815 });
        }
        805 => {
            l.v1046 = 0_i64;
            return Some(if (l.v1046 != 0_i64) { 806 } else { 808 });
        }
        806 => {
            return Some(1116);
        }
        807 => {
            return Some(814);
        }
        808 => {
            l.v1047 = (0_i64 as i32);
            // g184 = v1047;
            l.v496 = l.v1038;
            return Some(if ((l.v1047 as i64) == 0_i64) { 809 } else { 811 });
        }
        809 => {
            return Some(410);
        }
        810 => {
            return Some(813);
        }
        811 => {
            return Some(1116);
        }
        812 => {
            return Some(813);
        }
        813 => {
            return Some(814);
        }
        814 => {
            return Some(817);
        }
        815 => {
            l.v1028 = 0_i64;
            return Some(1062);
        }
        816 => {
            return Some(817);
        }
        817 => {
            return Some(818);
        }
        818 => {
            return Some(821);
        }
        819 => {
            l.v1032 = 0_i64;
            return Some(1064);
        }
        820 => {
            return Some(821);
        }
        821 => {
            return Some(822);
        }
        822 => {
            return Some(823);
        }
        823 => {
            return Some(824);
        }
        824 => {
            return Some(825);
        }
        825 => {
            return Some(826);
        }
        826 => {
            return Some(827);
        }
        827 => {
            l.v1048 = (0_i64 as i128);
            l.v1009 = l.v909;
            l.v1008 = ((l.v992 as i64) as i128);
            l.v1006 = ((l.v1014 as i64) as i128);
            l.v1004 = ((l.v908 as i64) as i128);
            l.v1002 = l.v907;
            l.v1049 = ((l.v991 as i64) as i32);
            l.v1050 = l.v986;
            l.v1000 = l.v990;
            return Some(if (0_i64 != 0_i64) { 828 } else { 830 });
        }
        828 => {
            return Some(761);
        }
        829 => {
            return Some(832);
        }
        830 => {
            l.v1051 = (l.v1011.wrapping_add(16_i64));
            l.v987 = (l.v1051.wrapping_add(l.v1012));
            l.v988 = l.v1051;
            return Some(771);
        }
        831 => {
            return Some(832);
        }
        832 => {
            return Some(833);
        }
        833 => {
            l.v1052 = l.v1026;
            l.v1053 = l.v1023;
            l.v1054 = l.v1022;
            l.v1055 = (0_i64 as i32);
            return Some(if (l.v929 == 0_i64) { 834 } else { 840 });
        }
        834 => {
            l.v1062 = l.v1024;
            l.v1060 = l.v1025;
            l.v1057 = l.v1027;
            l.v1061 = l.v1025;
            l.v1063 = l.v1024;
            return Some(if ((l.v942 as i64) == l.v1054) { 835 } else { 837 });
        }
        835 => {
            return Some(877);
        }
        836 => {
            return Some(839);
        }
        837 => {
            return Some(899);
        }
        838 => {
            return Some(839);
        }
        839 => {
            return Some(846);
        }
        _ => None,
    }
}

// split-helper 22/30 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12ff720_part21(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    match pc {
        840 => {
            l.mem15 = 0_i64;
            l.v621 = l.v936;
            return Some(if (l.mem15 == 0_i64) { 841 } else { 843 });
        }
        841 => {
            return Some(559);
        }
        842 => {
            return Some(845);
        }
        843 => {
            l.v1064 = l.mem15;
            l.v1058 = 0_i64;
            l.v1056 = l.v962;
            l.v1059 = 0_i64;
            return Some(963);
        }
        844 => {
            return Some(845);
        }
        845 => {
            return Some(846);
        }
        846 => {
            return Some(847);
        }
        847 => {
            l.v1065 = l.v1016;
            l.v1066 = 0_i64;
            return Some(if (0_i64 != (l.v991 as i64)) { 848 } else { 850 });
        }
        848 => {
            return Some(871);
        }
        849 => {
            return Some(860);
        }
        850 => {
            return Some(if (0_i64 == (l.v989 as i64)) { 851 } else { 857 });
        }
        851 => {
            l.v910 = l.v986;
            l.v911 = ((l.v1014 as i64) as i128);
            l.v912 = ((l.v992 as i64) as i128);
            l.v913 = l.v909;
            l.v914 = ((l.v992 as i64) as i128);
            l.v915 = ((l.v1014 as i64) as i128);
            l.v916 = ((l.v908 as i64) as i128);
            l.v917 = l.v907;
            return Some(if (l.v986 == l.v640) { 852 } else { 854 });
        }
        852 => {
            return Some(709);
        }
        853 => {
            return Some(856);
        }
        854 => {
            return Some(711);
        }
        855 => {
            return Some(856);
        }
        856 => {
            return Some(859);
        }
        857 => {
            return Some(871);
        }
        858 => {
            return Some(859);
        }
        859 => {
            return Some(860);
        }
        860 => {
            return Some(861);
        }
        861 => {
            l.v1067 = l.v972;
            l.v1068 = l.v975;
            l.v1069 = 0_i64;
            l.v1070 = 1_i64;
            return Some(if (l.v1069 == 0_i64) { 862 } else { 864 });
        }
        862 => {
            return Some(933);
        }
        863 => {
            return Some(870);
        }
        864 => {
            l.v1071 = 0_i64;
            l.size14 = (l.v1069 as i32);
            l.mem16 = vec![0u8; ((l.size14 as i64) as usize).min(65536)];
            l.v470 = l.mem14;
            l.v471 = l.v233;
            l.v469 = l.v1069;
            l.v465 = l.v1071;
            l.v467 = l.v974;
            l.v468 = l.v1068;
            return Some(if l.mem16.is_empty() { 865 } else { 867 });
        }
        865 => {
            return Some(547);
        }
        866 => {
            return Some(869);
        }
        867 => {
            // memcpy: memcpy(mem16, (int64_t *)v1071, size14);
            l.v1070 = (l.mem16.len() as i64);
            return Some(933);
        }
        868 => {
            return Some(869);
        }
        869 => {
            return Some(870);
        }
        870 => {
            return Some(871);
        }
        871 => {
            l.v1072 = (l.v1065.wrapping_add(4294967295_i64));
            l.v1073 = (0_i64 as u64);
            l.v1016 = 0_i64;
            return Some(if ((l.v1073 as i64) != 0_i64) { 872 } else { 874 });
        }
        872 => {
            return Some(847);
        }
        873 => {
            return Some(876);
        }
        874 => {
            return Some(827);
        }
        875 => {
            return Some(876);
        }
        876 => {
            return Some(877);
        }
        877 => {
            l.v1074 = l.v1062;
            l.v1061 = l.v1060;
            l.v1063 = l.v1074;
            return Some(if (l.v1052 != 0_i64) { 878 } else { 880 });
        }
        878 => {
            return Some(899);
        }
        879 => {
            return Some(898);
        }
        _ => None,
    }
}

// split-helper 23/30 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12ff720_part22(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    match pc {
        880 => {
            l.v1075 = l.v1057;
            l.v1076 = 0_i64;
            return Some(if (l.v943 == 0_i64) { 881 } else { 887 });
        }
        881 => {
            l.v1079 = 0_i64;
            // *v945 = v1079;
            l.v966 = l.v1053;
            l.v967 = l.v1019;
            l.v968 = l.v1074;
            l.v969 = ((l.v1018 as i64) as i128);
            l.v970 = l.v1075;
            l.v971 = l.v1076;
            l.v1077 = l.v932;
            l.v1078 = l.v933;
            return Some(if (l.v1079 != 0_i64) { 882 } else { 884 });
        }
        882 => {
            return Some(751);
        }
        883 => {
            return Some(886);
        }
        884 => {
            return Some(1020);
        }
        885 => {
            return Some(886);
        }
        886 => {
            return Some(897);
        }
        887 => {
            l.v966 = l.v1053;
            l.v967 = l.v1019;
            l.v968 = l.v1074;
            l.v969 = ((l.v1018 as i64) as i128);
            l.v970 = l.v1075;
            l.v971 = l.v1076;
            return Some(if (l.v943 != 1_i64) { 888 } else { 894 });
        }
        888 => {
            l.v1080 = 0_i64;
            // *v944 = v1080;
            l.v966 = l.v1053;
            l.v967 = l.v1019;
            l.v968 = l.v1074;
            l.v969 = ((l.v1018 as i64) as i128);
            l.v970 = l.v1075;
            l.v971 = l.v1076;
            return Some(if (l.v1080 != 0_i64) { 889 } else { 891 });
        }
        889 => {
            return Some(751);
        }
        890 => {
            return Some(893);
        }
        891 => {
            return Some(1020);
        }
        892 => {
            return Some(893);
        }
        893 => {
            return Some(896);
        }
        894 => {
            return Some(751);
        }
        895 => {
            return Some(896);
        }
        896 => {
            return Some(897);
        }
        897 => {
            return Some(898);
        }
        898 => {
            return Some(899);
        }
        899 => {
            l.v1081 = l.v1063;
            // function_383d30(v854);
            l.v1082 = (0_i64 as u64);
            l.v1083 = 0_i64;
            l.v1084 = l.v936;
            l.v1085 = l.v1081;
            l.v1086 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 900 } else { 902 });
        }
        900 => {
            return Some(949);
        }
        901 => {
            return Some(932);
        }
        902 => {
            l.v1084 = l.v936;
            l.v1085 = l.v1081;
            l.v1086 = (l.v979 as i64);
            return Some(if (0_i64 != (l.v979 as i64)) { 903 } else { 905 });
        }
        903 => {
            return Some(949);
        }
        904 => {
            return Some(931);
        }
        905 => {
            l.v1098 = (l.v1083.wrapping_add(l.v980));
            l.v1089 = 0_i64;
            l.v1090 = 0_i64;
            l.v1091 = 0_i64;
            l.v1092 = 0_i64;
            l.v1093 = l.v1092;
            l.v1094 = 0_i64;
            l.v1095 = 0_i64;
            l.v1099 = 0_i64;
            l.v1100 = 0_i64;
            l.v1096 = 0_i64;
            l.v1097 = 0_i64;
            // *(int32_t *)v1098 = *v946;
            // *v946 = v963;
            // *v947 = *v947 - 1;
            // *(int32_t *)(v1098 + 112) = v979 + 1;
            l.v1084 = l.v1090;
            l.v1085 = l.v1093;
            l.v1086 = l.v1095;
            return Some(if (l.v1089 == -1_i64) { 906 } else { 908 });
        }
        906 => {
            return Some(949);
        }
        907 => {
            return Some(930);
        }
        908 => {
            l.v1101 = (0_i64 ^ -9223372036854775808_i64);
            return Some(if (l.v1101 == 0_i64) { 909 } else { 915 });
        }
        909 => {
            l.v1102 = l.v1099;
            l.v1103 = 0_i64;
            // *v1102 = v1103;
            l.v1088 = l.v1100;
            l.v1087 = l.v1099;
            return Some(if (l.v1103 != 0_i64) { 910 } else { 912 });
        }
        910 => {
            return Some(1088);
        }
        911 => {
            return Some(914);
        }
        912 => {
            return Some(1094);
        }
        913 => {
            return Some(914);
        }
        914 => {
            return Some(929);
        }
        915 => {
            return Some(if (l.v1101 != 1_i64) { 916 } else { 922 });
        }
        916 => {
            return Some(if (l.v1095 == 0_i64) { 917 } else { 919 });
        }
        917 => {
            return Some(1110);
        }
        918 => {
            return Some(921);
        }
        919 => {
            // free((int64_t *)v1099);
            return Some(1110);
        }
        _ => None,
    }
}

// split-helper 24/30 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12ff720_part23(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    match pc {
        920 => {
            return Some(921);
        }
        921 => {
            return Some(928);
        }
        922 => {
            return Some(if (l.v1099 == 0_i64) { 923 } else { 925 });
        }
        923 => {
            return Some(1088);
        }
        924 => {
            return Some(927);
        }
        925 => {
            // free((int64_t *)v1100);
            return Some(1088);
        }
        926 => {
            return Some(927);
        }
        927 => {
            return Some(928);
        }
        928 => {
            return Some(929);
        }
        929 => {
            return Some(930);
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
            l.v1104 = l.v1070;
            l.v1105 = (l.v976.wrapping_sub(1_i64));
            l.v1106 = 0_i64;
            // *(int64_t *)v1106 = v1069;
            // *(int64_t *)(v1106 + 8) = v1104;
            // *(int64_t *)(v1106 + 16) = v1069;
            // *(char *)(v1106 + 24) = *(char *)(v1067 + 24);
            return Some(if (l.v1105 == 0_i64) { 934 } else { 936 });
        }
        934 => {
            return Some(973);
        }
        935 => {
            return Some(942);
        }
        936 => {
            l.v1107 = (l.v1068.wrapping_add(32_i64));
            l.v975 = l.v1107;
            l.v974 = l.v1104;
            l.v972 = (l.v1067.wrapping_add(32_i64));
            l.v976 = l.v1105;
            return Some(if (l.v936 == l.v1107) { 937 } else { 939 });
        }
        937 => {
            return Some(973);
        }
        938 => {
            return Some(941);
        }
        939 => {
            return Some(861);
        }
        940 => {
            return Some(941);
        }
        941 => {
            return Some(942);
        }
        942 => {
            return Some(943);
        }
        943 => {
            l.v1108 = 0_i64;
            // *(int32_t *)(v1108 + v766) = (int32_t)v999;
            // *(int32_t *)(v1108 + v767) = v1049;
            l.v1109 = (l.v1001.wrapping_add(1_i64));
            l.v1110 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { l.v1109.wrapping_rem(_d) } });
            l.v764 = l.v1110;
            l.v768 = ((l.v1007 as i64) as i128);
            l.v770 = ((l.v1005 as i64) as i128);
            l.v772 = ((l.v1010 as i64) as i128);
            l.v762 = l.v1109;
            l.v760 = l.v1050;
            l.v765 = l.v1110;
            l.v769 = ((l.v1007 as i64) as i128);
            l.v771 = ((l.v1005 as i64) as i128);
            l.v773 = ((l.v1010 as i64) as i128);
            l.v763 = l.v1109;
            l.v761 = l.v1050;
            return Some(if (l.v643 != 0_i64) { 944 } else { 946 });
        }
        944 => {
            return Some(697);
        }
        945 => {
            return Some(948);
        }
        946 => {
            return Some(703);
        }
        947 => {
            return Some(948);
        }
        948 => {
            return Some(949);
        }
        949 => {
            l.v1111 = l.v982;
            l.v1112 = (l.v807 as i64);
            l.v1114 = ((l.v1113 as i64) as i32);
            l.v1115 = l.v1085;
            // function_383d30(v854);
            l.v1116 = (0_i64 as u64);
            l.v1117 = (0_i64 as u32);
            l.v1118 = ((l.v1117 as i64) as u64);
            return Some(if ((l.v1116 as i64) > (l.v1118 as i64)) { 950 } else { 952 });
        }
        950 => {
            l.v1121 = 0_i64;
            l.v1122 = (l.v1121.wrapping_add(112_i64));
            // *v946 = *(int32_t *)v1121;
            // *(int64_t *)v1121 = v1111;
            // *(int64_t *)(v1121 + 8) = v962;
            // *(int64_t *)(v1121 + 16) = v930;
            // *(int64_t *)(v1121 + 32) = v1112;
            // *(int64_t *)(v1121 + 48) = v931;
            // *(int64_t *)(v1121 + 56) = v932;
            // *(int64_t *)(v1121 + 64) = v933;
            l.v1123 = (0_i64 as i32);
            // *(int32_t *)(v1121 + 88) = v1123;
            // *(int32_t *)(v1121 + 92) = v1117;
            // *(int32_t *)(v1121 + 96) = v1114;
            // *(int16_t *)(v1121 + 100) = (int16_t)v1055;
            // *(char *)(v1121 + 103) = (char)v1052;
            // *v1122 = v1123;
            l.v1119 = 0_i64;
            return Some(1022);
        }
        951 => {
            return Some(962);
        }
        952 => {
            l.v1120 = 0_i64;
            return Some(if ((l.v1116 as i64) < 4294967295_i64) { 953 } else { 959 });
        }
        953 => {
            return Some(if ((l.v1116 as i64) == 0_i64) { 954 } else { 956 });
        }
        954 => {
            // function_178980(v950);
            return Some(1036);
        }
        955 => {
            return Some(958);
        }
        956 => {
            return Some(1036);
        }
        957 => {
            return Some(958);
        }
        958 => {
            return Some(961);
        }
        959 => {
            l.v239 = l.v1019;
            l.v241 = (l.v930 as i32);
            l.v243 = l.v1084;
            l.v245 = l.v1115;
            l.v250 = ((l.v925 as i64) as i128);
            l.v252 = ((l.v924 as i64) as i128);
            l.v256 = l.v1086;
            l.v260 = l.v854;
            l.v262 = l.v1120;
            return Some(114);
        }
        _ => None,
    }
}

// split-helper 25/30 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=960..1000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12ff720_part24(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    match pc {
        960 => {
            return Some(961);
        }
        961 => {
            return Some(962);
        }
        962 => {
            return Some(963);
        }
        963 => {
            l.v1124 = l.v1059;
            l.v1125 = l.v1056;
            l.v1126 = l.v1058;
            l.v1127 = 0_i64;
            l.v1128 = 1_i64;
            return Some(if (l.v1127 == 0_i64) { 964 } else { 966 });
        }
        964 => {
            return Some(975);
        }
        965 => {
            return Some(972);
        }
        966 => {
            l.v1129 = 0_i64;
            l.size15 = (l.v1127 as i32);
            l.mem17 = vec![0u8; ((l.size15 as i64) as usize).min(65536)];
            l.v342 = l.v231;
            l.v344 = l.v1053;
            l.v346 = l.v926;
            l.v348 = ((l.v237 as i64) as i16);
            l.v349 = l.v1019;
            l.v350 = l.v247;
            l.v351 = l.v233;
            l.v352 = ((l.v491 as i64) as i32);
            l.v353 = ((l.v1018 as i64) as i128);
            l.v355 = ((l.v925 as i64) as i128);
            l.v357 = ((l.v254 as i64) as i128);
            l.v359 = l.v1124;
            l.v360 = l.v1125;
            l.v362 = l.v1127;
            l.v363 = l.v1126;
            return Some(if l.mem17.is_empty() { 967 } else { 969 });
        }
        967 => {
            return Some(121);
        }
        968 => {
            return Some(971);
        }
        969 => {
            // memcpy: memcpy(mem17, (int64_t *)v1129, size15);
            l.v1128 = (l.mem17.len() as i64);
            return Some(975);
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
            l.v1130 = ((l.v959 as i64) as i128);
            l.v1131 = 0_i64;
            l.v1132 = l.v962;
            l.v1133 = l.v936;
            return Some(991);
        }
        974 => {
            return Some(975);
        }
        975 => {
            l.v1213 = (l.v1124.wrapping_add(1_i64));
            l.v1214 = (l.v1126.wrapping_add(l.v1064));
            // *(int64_t *)v1214 = v1127;
            // *(int64_t *)(v1214 + 8) = v1128;
            // *(int64_t *)(v1214 + 16) = v1127;
            // *(char *)(v1214 + 24) = *(char *)(v1125 + 24);
            return Some(if (l.v1213 == l.v930) { 976 } else { 978 });
        }
        976 => {
            return Some(1028);
        }
        977 => {
            return Some(984);
        }
        978 => {
            l.v1215 = (l.v1126.wrapping_add(32_i64));
            l.v1058 = l.v1215;
            l.v1056 = (l.v1125.wrapping_add(32_i64));
            l.v1059 = l.v1213;
            return Some(if (l.v936 == l.v1215) { 979 } else { 981 });
        }
        979 => {
            return Some(1028);
        }
        980 => {
            return Some(983);
        }
        981 => {
            return Some(963);
        }
        982 => {
            return Some(983);
        }
        983 => {
            return Some(984);
        }
        984 => {
            return Some(985);
        }
        985 => {
            l.v1157 = l.v1029;
            l.v1158 = l.v1033;
            l.v1159 = l.v962;
            l.v1022 = l.v938;
            l.v1023 = l.v1159;
            l.v1024 = l.v1158;
            l.v1025 = 2_i64;
            l.v1026 = 0_i64;
            l.v1027 = l.v1157;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { l.v1031.wrapping_rem(_d) } }) == 0_i64) { 986 } else { 988 });
        }
        986 => {
            return Some(833);
        }
        987 => {
            return Some(990);
        }
        988 => {
            l.v1022 = ({ let _d = 0_i64; if _d == 0 { 0_i64 } else { l.v1030.wrapping_rem(_d) } });
            l.v1023 = l.v1159;
            l.v1024 = l.v1158;
            l.v1025 = 1_i64;
            l.v1026 = 0_i64;
            l.v1027 = l.v1157;
            return Some(833);
        }
        989 => {
            return Some(990);
        }
        990 => {
            return Some(991);
        }
        991 => {
            l.v1134 = l.v1133;
            l.v1135 = l.v1132;
            l.v1136 = l.v1131;
            l.v1137 = ((l.v1130 as i64) as i128);
            l.v1138 = (l.v1135.wrapping_add(8_i64));
            l.data2 = 0_i64;
            l.v1139 = (l.v1135.wrapping_add(16_i64));
            l.v1140 = 0_i64;
            return Some(match l.v1140 {
                _ => 1019, /* unrecovered default arm at 0x12ff720 */
            });
        }
        992 => {
            l.v1142 = ((l.v1137 as i64) as i128);
            l.v1141 = l.v1136;
            l.v1143 = ((l.v1137 as i64) as i128);
            return Some(if (0_i64 == 0_i64) { 993 } else { 995 });
        }
        993 => {
            return Some(1076);
        }
        994 => {
            return Some(997);
        }
        995 => {
            return Some(1070);
        }
        996 => {
            return Some(997);
        }
        997 => {
            return Some(998);
        }
        998 => {
            l.data3 = l.data2;
            l.v1143 = ((l.v1137 as i64) as i128);
            return Some(if (0_i64 == 0_i64) { 999 } else { 1001 });
        }
        999 => {
            return Some(1076);
        }
        _ => None,
    }
}

// split-helper 26/30 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=1000..1040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12ff720_part25(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    match pc {
        1000 => {
            return Some(1007);
        }
        1001 => {
            l.v1142 = ((l.v1137 as i64) as i128);
            l.v1141 = l.v1136;
            l.v1143 = ((l.v1137 as i64) as i128);
            return Some(if (0_i64 != 0_i64) { 1002 } else { 1004 });
        }
        1002 => {
            return Some(1070);
        }
        1003 => {
            return Some(1006);
        }
        1004 => {
            return Some(1076);
        }
        1005 => {
            return Some(1006);
        }
        1006 => {
            return Some(1007);
        }
        1007 => {
            return Some(1008);
        }
        1008 => {
            l.v1142 = ((l.v1137 as i64) as i128);
            l.v1141 = l.v1136;
            return Some(if (l.v1140 != 16_i64) { 1009 } else { 1011 });
        }
        1009 => {
            return Some(1070);
        }
        1010 => {
            return Some(1017);
        }
        1011 => {
            l.v1144 = (0_i64 as i128);
            l.v1145 = (0_i64 as i32);
            l.v1142 = ((l.v1144 as i64) as i128);
            l.v1141 = l.v1136;
            l.v1143 = ((l.v1144 as i64) as i128);
            return Some(if ((l.v1145 as i64) != 0_i64) { 1012 } else { 1014 });
        }
        1012 => {
            return Some(1070);
        }
        1013 => {
            return Some(1016);
        }
        1014 => {
            return Some(1076);
        }
        1015 => {
            return Some(1016);
        }
        1016 => {
            return Some(1017);
        }
        1017 => {
            return Some(1018);
        }
        1018 => {
            return Some(1019);
        }
        1019 => {
            return Some(1020);
        }
        1020 => {
            // function_19bff20(v1077, v1078);
            l.v966 = l.v1053;
            l.v967 = l.v1019;
            l.v968 = l.v1074;
            l.v969 = ((l.v1018 as i64) as i128);
            l.v970 = l.v1075;
            l.v971 = l.v1076;
            return Some(751);
        }
        1021 => {
            return Some(1022);
        }
        1022 => {
            l.v1146 = l.v1119;
            l.v1147 = 0_i64;
            // *v947 = *v947 + 1;
            l.v966 = l.v1053;
            l.v967 = l.v1019;
            l.v968 = l.v1115;
            l.v969 = ((l.v1018 as i64) as i128);
            l.v970 = l.v1147;
            l.v971 = l.v1146;
            return Some(if (l.v929 == 0_i64) { 1023 } else { 1025 });
        }
        1023 => {
            return Some(751);
        }
        1024 => {
            return Some(1027);
        }
        1025 => {
            l.v1149 = (l.v1019.wrapping_add(8_i64));
            l.v1148 = l.v930;
            return Some(1082);
        }
        1026 => {
            return Some(1027);
        }
        1027 => {
            return Some(1028);
        }
        1028 => {
            l.v1150 = l.v1019;
            l.v1151 = 24_i64;
            l.v1152 = l.v930;
            return Some(1038);
        }
        1029 => {
            return Some(1030);
        }
        1030 => {
            l.v1210 = 0_i64;
            // *v939 = v1210;
            return Some(if (l.v1210 != 0_i64) { 1031 } else { 1033 });
        }
        1031 => {
            return Some(1060);
        }
        1032 => {
            return Some(1035);
        }
        1033 => {
            // function_19bff20(v643, v1036);
            return Some(1060);
        }
        1034 => {
            return Some(1035);
        }
        1035 => {
            return Some(1036);
        }
        1036 => {
            l.v1211 = 0_i64;
            // *(int64_t *)v1211 = v1111;
            // *(int64_t *)(v1211 + 8) = v962;
            // *(int64_t *)(v1211 + 16) = v930;
            // *(int64_t *)(v1211 + 32) = v1112;
            // *(int64_t *)(v1211 + 48) = v931;
            // *(int64_t *)(v1211 + 56) = v932;
            // *(int64_t *)(v1211 + 64) = v933;
            // *(int32_t *)(v1211 + 88) = 1;
            // *(int32_t *)(v1211 + 92) = (int32_t)v1116;
            // *(int32_t *)(v1211 + 96) = v1114;
            // *(int16_t *)(v1211 + 100) = (int16_t)v1055;
            // *(char *)(v1211 + 103) = (char)v1052;
            // *(int32_t *)(v1211 + 112) = 1;
            l.v1212 = ((l.v1116 as i64).wrapping_add(1_i64));
            // *v637 = v1212;
            // *v946 = (int32_t)v1212;
            l.v1119 = l.v1120;
            return Some(1022);
        }
        1037 => {
            return Some(1038);
        }
        1038 => {
            l.v1153 = l.v1151;
            l.v1154 = (l.v1153.wrapping_add(l.v1150));
            l.n2 = 0_i64;
            l.v1155 = (l.v1153.wrapping_add(l.v1064));
            l.v1061 = l.v1064;
            l.v1063 = l.mem15;
            return Some(if (l.n2 != 0_i64) { 1039 } else { 1041 });
        }
        1039 => {
            return Some(899);
        }
        _ => None,
    }
}

// split-helper 27/30 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=1040..1080
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12ff720_part26(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    match pc {
        1040 => {
            return Some(1059);
        }
        1041 => {
            l.data5 = 0_i64;
            l.data4 = 0_i64;
            l.v1061 = l.v1064;
            l.v1063 = l.mem15;
            return Some(if (0_i64 != 0_i64) { 1042 } else { 1044 });
        }
        1042 => {
            return Some(899);
        }
        1043 => {
            return Some(1058);
        }
        1044 => {
            l.v1061 = l.v1064;
            l.v1063 = l.mem15;
            return Some(if (0_i64 != 0_i64) { 1045 } else { 1047 });
        }
        1045 => {
            return Some(899);
        }
        1046 => {
            return Some(1057);
        }
        1047 => {
            l.v1156 = (l.v1152.wrapping_sub(1_i64));
            l.v1151 = (l.v1153.wrapping_add(32_i64));
            l.v1152 = l.v1156;
            return Some(if (l.v1156 != 0_i64) { 1048 } else { 1050 });
        }
        1048 => {
            return Some(1038);
        }
        1049 => {
            return Some(1056);
        }
        1050 => {
            l.v1062 = l.mem15;
            l.v1060 = l.v1064;
            l.v1057 = 0_i64;
            l.v1061 = l.v1064;
            l.v1063 = l.mem15;
            return Some(if ((l.v942 as i64) == (l.v1055 as i64)) { 1051 } else { 1053 });
        }
        1051 => {
            return Some(877);
        }
        1052 => {
            return Some(1055);
        }
        1053 => {
            return Some(899);
        }
        1054 => {
            return Some(1055);
        }
        1055 => {
            return Some(1056);
        }
        1056 => {
            return Some(1057);
        }
        1057 => {
            return Some(1058);
        }
        1058 => {
            return Some(1059);
        }
        1059 => {
            return Some(1060);
        }
        1060 => {
            l.v1033 = l.v1035;
            l.v1031 = ({ let _d = 65536_i64; if _d == 0 { 0_i64 } else { (l.v1037 as i64).wrapping_rem(_d) } });
            l.v1029 = 0_i64;
            l.v1030 = 0_i64;
            return Some(985);
        }
        1061 => {
            return Some(1062);
        }
        1062 => {
            // close(fd3);
            l.v1032 = 0_i64;
            return Some(1064);
        }
        1063 => {
            return Some(1064);
        }
        1064 => {
            l.v1160 = 0_i64;
            l.v1161 = l.v1032;
            l.v1022 = l.v938;
            l.v1023 = 1_i64;
            l.v1024 = l.v1035;
            l.v1025 = l.v1161;
            l.v1026 = 0_i64;
            l.v1027 = l.v1160;
            return Some(if (l.v962 == 0_i64) { 1065 } else { 1067 });
        }
        1065 => {
            return Some(833);
        }
        1066 => {
            return Some(1069);
        }
        1067 => {
            // free(v937);
            l.v1022 = l.v938;
            l.v1023 = 1_i64;
            l.v1024 = l.v1035;
            l.v1025 = l.v1161;
            l.v1026 = 0_i64;
            l.v1027 = l.v1160;
            return Some(833);
        }
        1068 => {
            return Some(1069);
        }
        1069 => {
            return Some(1070);
        }
        1070 => {
            l.v1162 = l.v1141;
            l.v1163 = ((l.v1142 as i64) as i128);
            l.v1164 = (l.v1134.wrapping_sub(32_i64));
            l.v1130 = ((l.v1163 as i64) as i128);
            l.v1131 = l.v1162;
            l.v1132 = (l.v1135.wrapping_add(32_i64));
            l.v1133 = l.v1164;
            return Some(if (l.v1164 == 0_i64) { 1071 } else { 1073 });
        }
        1071 => {
            l.v978 = l.mem14;
            l.v983 = ((l.v1163 as i64) as i128);
            l.v977 = l.v1162;
            l.v973 = 0_i64;
            return Some(777);
        }
        1072 => {
            return Some(1075);
        }
        1073 => {
            return Some(991);
        }
        1074 => {
            return Some(1075);
        }
        1075 => {
            return Some(1076);
        }
        1076 => {
            l.v1165 = l.v1135;
            l.v1166 = l.v1136;
            l.v1167 = l.data2;
            l.v1168 = l.v1140;
            return Some(if (0_i64 < 3_i64) { 1077 } else { 1079 });
        }
        1077 => {
            // function_1dc630(v1165, v1140, 3, 1, 1);
            l.v1166 = 1_i64;
            l.v1167 = 0_i64;
            l.v1168 = 0_i64;
            return Some(1096);
        }
        1078 => {
            return Some(1081);
        }
        1079 => {
            return Some(1096);
        }
        _ => None,
    }
}

// split-helper 28/30 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=1080..1120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12ff720_part27(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    match pc {
        1080 => {
            return Some(1081);
        }
        1081 => {
            return Some(1082);
        }
        1082 => {
            l.v1169 = l.v1148;
            l.v1170 = l.v1149;
            return Some(if (0_i64 == 0_i64) { 1083 } else { 1085 });
        }
        1083 => {
            return Some(1098);
        }
        1084 => {
            return Some(1087);
        }
        1085 => {
            // free((int64_t *)*(int64_t *)v1170);
            return Some(1098);
        }
        1086 => {
            return Some(1087);
        }
        1087 => {
            return Some(1088);
        }
        1088 => {
            return Some(if (l.v1091 == 0_i64) { 1089 } else { 1091 });
        }
        1089 => {
            return Some(1104);
        }
        1090 => {
            return Some(1093);
        }
        1091 => {
            l.v1171 = l.v1091;
            l.v1172 = (l.v1090.wrapping_add(8_i64));
            return Some(1140);
        }
        1092 => {
            return Some(1093);
        }
        1093 => {
            return Some(1094);
        }
        1094 => {
            // function_19bff20(v1087, v1088);
            return Some(1088);
        }
        1095 => {
            return Some(1096);
        }
        1096 => {
            l.v1173 = (l.v1168.wrapping_add(l.v1167));
            // *(char *)(v1173 + 2) = 114;
            // *(int16_t *)v1173 = (int16_t)&g195;
            // *v1139 = v1168 + 3;
            l.v1142 = ((l.v1143 as i64) as i128);
            l.v1141 = l.v1166;
            return Some(1070);
        }
        1097 => {
            return Some(1098);
        }
        1098 => {
            l.v1174 = (l.v1169.wrapping_sub(1_i64));
            l.v1149 = (l.v1170.wrapping_add(32_i64));
            l.v1148 = l.v1174;
            return Some(if (l.v1174 == 0_i64) { 1099 } else { 1101 });
        }
        1099 => {
            // free(v1019);
            l.v966 = l.v1053;
            l.v967 = l.v1019;
            l.v968 = l.v1115;
            l.v969 = ((l.v1018 as i64) as i128);
            l.v970 = l.v1147;
            l.v971 = l.v1146;
            return Some(751);
        }
        1100 => {
            return Some(1103);
        }
        1101 => {
            return Some(1082);
        }
        1102 => {
            return Some(1103);
        }
        1103 => {
            return Some(1104);
        }
        1104 => {
            return Some(if (l.v1089 == 0_i64) { 1105 } else { 1107 });
        }
        1105 => {
            return Some(1134);
        }
        1106 => {
            return Some(1109);
        }
        1107 => {
            // free((int64_t *)v1090);
            return Some(1134);
        }
        1108 => {
            return Some(1109);
        }
        1109 => {
            return Some(1110);
        }
        1110 => {
            l.v1175 = l.v1096;
            l.v1176 = 0_i64;
            // *v1175 = v1176;
            l.v1088 = l.v1097;
            l.v1087 = l.v1096;
            return Some(if (l.v1176 != 0_i64) { 1111 } else { 1113 });
        }
        1111 => {
            return Some(1088);
        }
        1112 => {
            return Some(1115);
        }
        1113 => {
            return Some(1094);
        }
        1114 => {
            return Some(1115);
        }
        1115 => {
            return Some(1116);
        }
        1116 => {
            l.v1178 = 0_i64;
            return Some(if (l.v1178 == -1_i64) { 1117 } else { 1123 });
        }
        1117 => {
            l.v1182 = 0_i64;
            l.v1183 = (0_i64 as u32);
            l.v1184 = 0_i64;
            return Some(if (l.v1184 != 0_i64) { 1118 } else { 1120 });
        }
        1118 => {
            // g183 = &g158;
            l.v1028 = 0_i64;
            l.fd3 = ((l.fd4 as i64) as i32);
            return Some(1062);
        }
        1119 => {
            return Some(1122);
        }
        _ => None,
    }
}

// split-helper 29/30 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=1120..1160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12ff720_part28(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    match pc {
        1120 => {
            l.v1028 = 0_i64;
            l.fd3 = ((l.fd4 as i64) as i32);
            return Some(1062);
        }
        1121 => {
            return Some(1122);
        }
        1122 => {
            return Some(1133);
        }
        1123 => {
            l.v1180 = l.v1178;
            l.v1181 = 0_i64;
            l.v1185 = 0_i64;
            l.v1179 = l.v1185;
            return Some(if (l.v1185 != 0_i64) { 1124 } else { 1126 });
        }
        1124 => {
            return Some(1152);
        }
        1125 => {
            return Some(1132);
        }
        1126 => {
            l.v1186 = (0_i64 as i32);
            l.v1187 = (l.v1186 as i64);
            // g184 = v1187;
            l.v1179 = l.v1187;
            return Some(if ((l.v1186 as i64) == 0_i64) { 1127 } else { 1129 });
        }
        1127 => {
            return Some(474);
        }
        1128 => {
            return Some(1131);
        }
        1129 => {
            return Some(1152);
        }
        1130 => {
            return Some(1131);
        }
        1131 => {
            return Some(1132);
        }
        1132 => {
            return Some(1133);
        }
        1133 => {
            return Some(1134);
        }
        1134 => {
            l.v1084 = l.v1090;
            l.v1085 = l.v1093;
            l.v1086 = l.v1095;
            return Some(if (l.v1092 == 0_i64) { 1135 } else { 1137 });
        }
        1135 => {
            return Some(949);
        }
        1136 => {
            return Some(1139);
        }
        1137 => {
            // free((int64_t *)v1094);
            l.v1084 = l.v1090;
            l.v1085 = l.v1093;
            l.v1086 = l.v1095;
            return Some(949);
        }
        1138 => {
            return Some(1139);
        }
        1139 => {
            return Some(1140);
        }
        1140 => {
            l.v1188 = l.v1172;
            return Some(if (0_i64 == 0_i64) { 1141 } else { 1143 });
        }
        1141 => {
            return Some(1146);
        }
        1142 => {
            return Some(1145);
        }
        1143 => {
            // free((int64_t *)*(int64_t *)v1188);
            return Some(1146);
        }
        1144 => {
            return Some(1145);
        }
        1145 => {
            return Some(1146);
        }
        1146 => {
            l.v1189 = (l.v1171.wrapping_sub(1_i64));
            l.v1171 = l.v1189;
            l.v1172 = (l.v1188.wrapping_add(32_i64));
            return Some(if (l.v1189 == 0_i64) { 1147 } else { 1149 });
        }
        1147 => {
            return Some(1104);
        }
        1148 => {
            return Some(1151);
        }
        1149 => {
            return Some(1140);
        }
        1150 => {
            return Some(1151);
        }
        1151 => {
            return Some(1152);
        }
        1152 => {
            l.v1190 = l.v1179;
            l.v1191 = (0_i64 as u64);
            l.v1192 = (l.v1190 | (l.v1191 as i64));
            return Some(if (l.v1192 < 4294967296_i64) { 1153 } else { 1155 });
        }
        1153 => {
            l.v1193 = 0_i64;
            return Some(1158);
        }
        1154 => {
            return Some(1157);
        }
        1155 => {
            l.v1193 = ({ let _d = l.v1190; if _d == 0 { 0_i64 } else { (l.v1191 as i64).wrapping_rem(_d) } });
            return Some(1158);
        }
        1156 => {
            return Some(1157);
        }
        1157 => {
            return Some(1158);
        }
        1158 => {
            l.v1194 = l.v1193;
            l.v1195 = (l.v1194.wrapping_add(l.v930));
            l.v1196 = (l.v1191 as i64);
            l.v1197 = 1_i64;
            return Some(if (l.v1195 == 0_i64) { 1159 } else { 1161 });
        }
        1159 => {
            return Some(1172);
        }
        _ => None,
    }
}

// split-helper 30/30 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=1160..1186
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12ff720_part29(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    match pc {
        1160 => {
            return Some(1171);
        }
        1161 => {
            l.v1198 = l.v1192;
            l.v1199 = l.v1190;
            return Some(if (l.v1190 != 0_i64) { 1162 } else { 1164 });
        }
        1162 => {
            return Some(1178);
        }
        1163 => {
            return Some(1170);
        }
        1164 => {
            l.v1200 = (0_i64 as i32);
            l.v1201 = (l.v1200 as i64);
            // g184 = v1201;
            return Some(if ((l.v1200 as i64) == 0_i64) { 1165 } else { 1167 });
        }
        1165 => {
            return Some(568);
        }
        1166 => {
            return Some(1169);
        }
        1167 => {
            l.v1198 = ((l.v1191 as i64) | l.v1201);
            l.v1199 = l.v1201;
            return Some(1178);
        }
        1168 => {
            return Some(1169);
        }
        1169 => {
            return Some(1170);
        }
        1170 => {
            return Some(1171);
        }
        1171 => {
            return Some(1172);
        }
        1172 => {
            l.v1202 = 0_i64;
            l.v1203 = l.v1197;
            l.v1204 = l.v1196;
            // munmap((int64_t *)v1204, (int32_t)v1203);
            // close(fd4);
            l.v1033 = l.v1035;
            l.v1031 = l.v1202;
            l.v1029 = l.v1038;
            l.v1030 = l.v1205;
            return Some(if (l.v962 == 0_i64) { 1173 } else { 1175 });
        }
        1173 => {
            return Some(985);
        }
        1174 => {
            return Some(1177);
        }
        1175 => {
            // free(v937);
            l.v1033 = l.v1035;
            l.v1031 = l.v1202;
            l.v1029 = l.v1038;
            l.v1030 = l.v1205;
            return Some(985);
        }
        1176 => {
            return Some(1177);
        }
        1177 => {
            return Some(1178);
        }
        1178 => {
            l.v1206 = l.v1199;
            l.v1207 = (l.v1198 as u64);
            return Some(if ((l.v1207 as i64) < 4294967296_i64) { 1179 } else { 1181 });
        }
        1179 => {
            l.v1208 = 0_i64;
            return Some(1184);
        }
        1180 => {
            return Some(1183);
        }
        1181 => {
            l.v1208 = ({ let _d = l.v1206; if _d == 0 { 0_i64 } else { (l.v1191 as i64).wrapping_rem(_d) } });
            return Some(1184);
        }
        1182 => {
            return Some(1183);
        }
        1183 => {
            return Some(1184);
        }
        1184 => {
            l.v1209 = l.v1208;
            l.v1196 = ((l.v1191 as i64).wrapping_sub(l.v1209));
            l.v1197 = l.v1195;
            return Some(1172);
        }
        1185 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x12ff720 | size=10841B | source=crates/kr-ui/src/text.rs:454
// attributed_module=kr_ui::text | attr_crate=kr-ui | attr_source=crates/kr-ui/src/text.rs:454 | confidence=low (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_12ff720(result2: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64) -> i64 {
    let mut l = Locals12FF720 {
        a2,
        a3,
        a4,
        a5,
        a6,
        data: 0_i64,
        data2: 0_i64,
        data3: 0_i64,
        data4: 0_i64,
        data5: 0_i64,
        fd: 0_i32,
        fd2: 0_i32,
        fd3: 0_i32,
        fd4: 0_i32,
        mem: 0_i64,
        mem10: Vec::new(),
        mem11: 0_i64,
        mem12: Vec::new(),
        mem13: Vec::new(),
        mem14: 0_i64,
        mem15: 0_i64,
        mem16: Vec::new(),
        mem17: Vec::new(),
        mem2: Vec::new(),
        mem3: Vec::new(),
        mem4: Vec::new(),
        mem5: Vec::new(),
        mem6: Vec::new(),
        mem7: Vec::new(),
        mem8: 0_i64,
        mem9: Vec::new(),
        n: 0_i32,
        n2: 0_i64,
        result2,
        size: 0_i64,
        size10: 0_i32,
        size11: 0_i32,
        size12: 0_i32,
        size13: 0_i32,
        size14: 0_i32,
        size15: 0_i32,
        size2: 0_i32,
        size3: 0_i32,
        size4: 0_i32,
        size5: 0_i64,
        size6: 0_i64,
        size7: 0_i64,
        size8: 0_i32,
        size9: 0_i32,
        v1: 0_i128,
        v10: 0_i64,
        v100: 0_i128,
        v1000: 0_i64,
        v1001: 0_i64,
        v1002: 0_i64,
        v1003: 0_i128,
        v1004: 0_i128,
        v1005: 0_i128,
        v1006: 0_i128,
        v1007: 0_i128,
        v1008: 0_i128,
        v1009: 0_i64,
        v101: 0_i128,
        v1010: 0_i128,
        v1011: 0_i64,
        v1012: 0_i64,
        v1013: 0_i128,
        v1014: 0_i128,
        v1015: 0_i32,
        v1016: 0_i64,
        v1017: 0_i64,
        v1018: 0_i128,
        v1019: 0_i64,
        v102: 0_i64,
        v1020: 0_u64,
        v1021: 0_i64,
        v1022: 0_i64,
        v1023: 0_i64,
        v1024: 0_i64,
        v1025: 0_i64,
        v1026: 0_i64,
        v1027: 0_i64,
        v1028: 0_i64,
        v1029: 0_i64,
        v103: 0_i64,
        v1030: 0_i64,
        v1031: 0_i64,
        v1032: 0_i64,
        v1033: 0_i64,
        v1034: 0_i64,
        v1035: 0_i64,
        v1036: 0_i64,
        v1037: 0_u64,
        v1038: 0_i64,
        v1039: 0_i64,
        v104: 0_u64,
        v1040: 0_i64,
        v1041: 0_i64,
        v1042: 0_i64,
        v1043: 0_i64,
        v1044: 0_i64,
        v1045: 0_i64,
        v1046: 0_i64,
        v1047: 0_i32,
        v1048: 0_i128,
        v1049: 0_i32,
        v105: 0_i64,
        v1050: 0_i64,
        v1051: 0_i64,
        v1052: 0_i64,
        v1053: 0_i64,
        v1054: 0_i64,
        v1055: 0_i32,
        v1056: 0_i64,
        v1057: 0_i64,
        v1058: 0_i64,
        v1059: 0_i64,
        v106: 0_i64,
        v1060: 0_i64,
        v1061: 0_i64,
        v1062: 0_i64,
        v1063: 0_i64,
        v1064: 0_i64,
        v1065: 0_i64,
        v1066: 0_i64,
        v1067: 0_i64,
        v1068: 0_i64,
        v1069: 0_i64,
        v107: 0_i64,
        v1070: 0_i64,
        v1071: 0_i64,
        v1072: 0_i64,
        v1073: 0_u64,
        v1074: 0_i64,
        v1075: 0_i64,
        v1076: 0_i64,
        v1077: 0_i64,
        v1078: 0_i64,
        v1079: 0_i64,
        v108: 0_i64,
        v1080: 0_i64,
        v1081: 0_i64,
        v1082: 0_u64,
        v1083: 0_i64,
        v1084: 0_i64,
        v1085: 0_i64,
        v1086: 0_i64,
        v1087: 0_i64,
        v1088: 0_i64,
        v1089: 0_i64,
        v109: 0_i64,
        v1090: 0_i64,
        v1091: 0_i64,
        v1092: 0_i64,
        v1093: 0_i64,
        v1094: 0_i64,
        v1095: 0_i64,
        v1096: 0_i64,
        v1097: 0_i64,
        v1098: 0_i64,
        v1099: 0_i64,
        v11: 0_i64,
        v110: 0_u32,
        v1100: 0_i64,
        v1101: 0_i64,
        v1102: 0_i64,
        v1103: 0_i64,
        v1104: 0_i64,
        v1105: 0_i64,
        v1106: 0_i64,
        v1107: 0_i64,
        v1108: 0_i64,
        v1109: 0_i64,
        v111: 0_i128,
        v1110: 0_i64,
        v1111: 0_i64,
        v1112: 0_i64,
        v1113: 0_i128,
        v1114: 0_i32,
        v1115: 0_i64,
        v1116: 0_u64,
        v1117: 0_u32,
        v1118: 0_u64,
        v1119: 0_i64,
        v112: 0_i128,
        v1120: 0_i64,
        v1121: 0_i64,
        v1122: 0_i64,
        v1123: 0_i32,
        v1124: 0_i64,
        v1125: 0_i64,
        v1126: 0_i64,
        v1127: 0_i64,
        v1128: 0_i64,
        v1129: 0_i64,
        v113: 0_i128,
        v1130: 0_i128,
        v1131: 0_i64,
        v1132: 0_i64,
        v1133: 0_i64,
        v1134: 0_i64,
        v1135: 0_i64,
        v1136: 0_i64,
        v1137: 0_i128,
        v1138: 0_i64,
        v1139: 0_i64,
        v114: 0_i128,
        v1140: 0_i64,
        v1141: 0_i64,
        v1142: 0_i128,
        v1143: 0_i128,
        v1144: 0_i128,
        v1145: 0_i32,
        v1146: 0_i64,
        v1147: 0_i64,
        v1148: 0_i64,
        v1149: 0_i64,
        v115: 0_i128,
        v1150: 0_i64,
        v1151: 0_i64,
        v1152: 0_i64,
        v1153: 0_i64,
        v1154: 0_i64,
        v1155: 0_i64,
        v1156: 0_i64,
        v1157: 0_i64,
        v1158: 0_i64,
        v1159: 0_i64,
        v116: 0_i128,
        v1160: 0_i64,
        v1161: 0_i64,
        v1162: 0_i64,
        v1163: 0_i128,
        v1164: 0_i64,
        v1165: 0_i64,
        v1166: 0_i64,
        v1167: 0_i64,
        v1168: 0_i64,
        v1169: 0_i64,
        v117: 0_i128,
        v1170: 0_i64,
        v1171: 0_i64,
        v1172: 0_i64,
        v1173: 0_i64,
        v1174: 0_i64,
        v1175: 0_i64,
        v1176: 0_i64,
        v1177: 0_i32,
        v1178: 0_i64,
        v1179: 0_i64,
        v118: 0_i128,
        v1180: 0_i64,
        v1181: 0_i64,
        v1182: 0_i64,
        v1183: 0_u32,
        v1184: 0_i64,
        v1185: 0_i64,
        v1186: 0_i32,
        v1187: 0_i64,
        v1188: 0_i64,
        v1189: 0_i64,
        v119: 0_i64,
        v1190: 0_i64,
        v1191: 0_u64,
        v1192: 0_i64,
        v1193: 0_i64,
        v1194: 0_i64,
        v1195: 0_i64,
        v1196: 0_i64,
        v1197: 0_i64,
        v1198: 0_i64,
        v1199: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
        v1200: 0_i32,
        v1201: 0_i64,
        v1202: 0_i64,
        v1203: 0_i64,
        v1204: 0_i64,
        v1205: 0_i64,
        v1206: 0_i64,
        v1207: 0_u64,
        v1208: 0_i64,
        v1209: 0_i64,
        v121: 0_i64,
        v1210: 0_i64,
        v1211: 0_i64,
        v1212: 0_i64,
        v1213: 0_i64,
        v1214: 0_i64,
        v1215: 0_i64,
        v1216: 0_i64,
        v1217: 0_i64,
        v1218: 0_i64,
        v1219: 0_u64,
        v122: 0_i64,
        v123: 0_u32,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i128,
        v127: 0_i128,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i32,
        v138: 0_i32,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i128,
        v142: 0_i128,
        v143: 0_i128,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i16,
        v151: 0_i16,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_i128,
        v155: 0_i128,
        v156: 0_i128,
        v157: 0_i128,
        v158: 0_i128,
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
        v168: 0_i128,
        v169: 0_i128,
        v17: 0_i64,
        v170: 0_i128,
        v171: 0_i64,
        v172: 0_i128,
        v173: 0_i64,
        v174: 0_i128,
        v175: 0_i32,
        v176: 0_i64,
        v177: 0_i16,
        v178: 0_i64,
        v179: 0_i128,
        v18: 0_i64,
        v180: 0_i128,
        v181: 0_i128,
        v182: 0_i128,
        v183: 0_i64,
        v184: 0_i128,
        v185: 0_i128,
        v186: 0_i64,
        v187: 0_i128,
        v188: 0_i128,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0_i128,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_i64,
        v2: 0_i128,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i128,
        v203: 0_i128,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_i64,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_u64,
        v213: 0_i128,
        v214: 0_i128,
        v215: 0_i128,
        v216: 0_i128,
        v217: 0_i128,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_i64,
        v221: 0_i32,
        v222: 0_i128,
        v223: 0_i128,
        v224: 0_i128,
        v225: 0_i128,
        v226: 0_i128,
        v227: 0_i128,
        v228: 0_i64,
        v229: 0_i64,
        v23: 0_i64,
        v230: 0_i64,
        v231: 0_i64,
        v232: 0_i64,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i32,
        v236: 0_i64,
        v237: 0_i16,
        v238: 0_i16,
        v239: 0_i64,
        v24: 0_i64,
        v240: 0_i64,
        v241: 0_i32,
        v242: 0_i32,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_i64,
        v246: 0_i64,
        v247: 0_i64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_i16,
        v250: 0_i128,
        v251: 0_i128,
        v252: 0_i128,
        v253: 0_i128,
        v254: 0_i128,
        v255: 0_i128,
        v256: 0_i64,
        v257: 0_i64,
        v258: 0_i64,
        v259: 0_i64,
        v26: 0_i64,
        v260: 0_i64,
        v261: 0_i64,
        v262: 0_i64,
        v263: 0_i64,
        v264: 0_i64,
        v265: 0_i64,
        v266: 0_i32,
        v267: 0_i16,
        v268: 0_i64,
        v269: 0_i32,
        v27: 0_i64,
        v270: 0_i64,
        v271: 0_i64,
        v272: 0_i64,
        v273: 0_i64,
        v274: 0_i128,
        v275: 0_i128,
        v276: 0_i128,
        v277: 0_i64,
        v278: 0_i64,
        v279: 0_i64,
        v28: 0_i64,
        v280: 0_i64,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_i64,
        v284: 0_i64,
        v285: 0_i64,
        v286: 0_i8,
        v287: 0_i64,
        v288: 0_i128,
        v289: 0_i128,
        v29: 0_i64,
        v290: 0_i128,
        v291: 0_i64,
        v292: 0_i64,
        v293: 0_i64,
        v294: 0_i16,
        v295: 0_i64,
        v296: 0_i32,
        v297: 0_i64,
        v298: 0_i64,
        v299: 0_i128,
        v3: 0_i64,
        v30: 0_i64,
        v300: 0_i128,
        v301: 0_i128,
        v302: 0_i128,
        v303: 0_i64,
        v304: 0_i64,
        v305: 0_i64,
        v306: 0_i32,
        v307: 0_i64,
        v308: 0_i64,
        v309: 0_i64,
        v31: 0_i64,
        v310: 0_i64,
        v311: 0_i64,
        v312: 0_i64,
        v313: 0_i64,
        v314: 0_i128,
        v315: 0_i128,
        v316: 0_i32,
        v317: 0_i32,
        v318: 0_i64,
        v319: 0_i64,
        v32: 0_i64,
        v320: 0_i64,
        v321: 0_i32,
        v322: 0_i64,
        v323: 0_i64,
        v324: 0_i16,
        v325: 0_i16,
        v326: 0_i64,
        v327: 0_i64,
        v328: 0_i16,
        v329: 0_i64,
        v33: 0_i64,
        v330: 0_i32,
        v331: 0_i64,
        v332: 0_i64,
        v333: 0_i64,
        v334: 0_i32,
        v335: 0_i128,
        v336: 0_i64,
        v337: 0_i64,
        v338: 0_i64,
        v339: 0_i64,
        v34: 0_i64,
        v340: 0_i64,
        v341: 0_i64,
        v342: 0_i64,
        v343: 0_i64,
        v344: 0_i64,
        v345: 0_i64,
        v346: 0_i64,
        v347: 0_i64,
        v348: 0_i16,
        v349: 0_i64,
        v35: 0_i64,
        v350: 0_i64,
        v351: 0_i64,
        v352: 0_i32,
        v353: 0_i128,
        v354: 0_i128,
        v355: 0_i128,
        v356: 0_i128,
        v357: 0_i128,
        v358: 0_i128,
        v359: 0_i64,
        v36: 0_i32,
        v360: 0_i64,
        v361: 0_i64,
        v362: 0_i64,
        v363: 0_i64,
        v364: 0_i64,
        v365: 0_i64,
        v366: 0_i64,
        v367: 0_i64,
        v368: 0_i64,
        v369: 0_i64,
        v37: 0_i32,
        v370: 0_i64,
        v371: 0_i64,
        v372: 0_i16,
        v373: 0_i16,
        v374: 0_i64,
        v375: 0_i64,
        v376: 0_i32,
        v377: 0_i32,
        v378: 0_i64,
        v379: 0_i64,
        v38: 0_i32,
        v380: 0_i64,
        v381: 0_i64,
        v382: 0_i32,
        v383: 0_i32,
        v384: 0_i128,
        v385: 0_i128,
        v386: 0_i128,
        v387: 0_i128,
        v388: 0_i128,
        v389: 0_i128,
        v39: 0_i64,
        v390: 0_i128,
        v391: 0_i128,
        v392: 0_i64,
        v393: 0_i64,
        v394: 0_i64,
        v395: 0_i64,
        v396: 0_i64,
        v397: 0_i64,
        v398: 0_i64,
        v399: 0_i64,
        v4: 0_i64,
        v40: 0_i128,
        v400: 0_i64,
        v401: 0_i64,
        v402: 0_i64,
        v403: 0_i16,
        v404: 0_i64,
        v405: 0_i64,
        v406: 0_i64,
        v407: 0_i32,
        v408: 0_i128,
        v409: 0_i128,
        v41: 0_i64,
        v410: 0_i128,
        v411: 0_i128,
        v412: 0_i64,
        v413: 0_i64,
        v414: 0_i64,
        v415: 0_i64,
        v416: 0_i64,
        v417: 0_i64,
        v418: 0_i64,
        v419: 0_i16,
        v42: 0_i64,
        v420: 0_i64,
        v421: 0_i64,
        v422: 0_i64,
        v423: 0_i32,
        v424: 0_i128,
        v425: 0_i128,
        v426: 0_i128,
        v427: 0_i128,
        v428: 0_i64,
        v429: 0_i64,
        v43: 0_i64,
        v430: 0_i64,
        v431: 0_i64,
        v432: 0_i64,
        v433: 0_i64,
        v434: 0_i64,
        v435: 0_i64,
        v436: 0_i64,
        v437: 0_i128,
        v438: 0_i128,
        v439: 0_i128,
        v44: 0_i64,
        v440: 0_i128,
        v441: 0_i32,
        v442: 0_i64,
        v443: 0_i64,
        v444: 0_i64,
        v445: 0_i16,
        v446: 0_i64,
        v447: 0_i64,
        v448: 0_i64,
        v449: 0_i64,
        v45: 0_i128,
        v450: 0_i64,
        v451: 0_i64,
        v452: 0_i64,
        v453: 0_i64,
        v454: 0_i64,
        v455: 0_i64,
        v456: 0_i128,
        v457: 0_i128,
        v458: 0_i128,
        v459: 0_i64,
        v46: 0_i128,
        v460: 0_i64,
        v461: 0_i64,
        v462: 0_i64,
        v463: 0_i64,
        v464: 0_i64,
        v465: 0_i64,
        v466: 0_i64,
        v467: 0_i64,
        v468: 0_i64,
        v469: 0_i64,
        v47: 0_i128,
        v470: 0_i64,
        v471: 0_i64,
        v472: 0_i64,
        v473: 0_i64,
        v474: 0_i64,
        v475: 0_i64,
        v476: 0_i128,
        v477: 0_i32,
        v478: 0_i64,
        v479: 0_i64,
        v48: 0_i128,
        v480: 0_u64,
        v481: 0_i64,
        v482: 0_i128,
        v483: 0_i128,
        v484: 0_i128,
        v485: 0_i64,
        v486: 0_i64,
        v487: 0_i128,
        v488: 0_i64,
        v489: 0_i64,
        v49: 0_i64,
        v490: 0_i64,
        v491: 0_i32,
        v492: 0_i128,
        v493: 0_i128,
        v494: 0_i128,
        v495: 0_i64,
        v496: 0_i64,
        v497: 0_i64,
        v498: 0_i64,
        v499: 0_u64,
        v5: 0_u64,
        v50: 0_i64,
        v500: 0_i64,
        v501: 0_i64,
        v502: 0_i64,
        v503: 0_i64,
        v504: 0_i64,
        v505: 0_i64,
        v506: 0_i64,
        v507: 0_i64,
        v508: 0_i64,
        v509: 0_i64,
        v51: 0_u64,
        v510: 0_i64,
        v511: 0_i64,
        v512: 0_i64,
        v513: 0_i64,
        v514: 0_i64,
        v515: 0_i64,
        v516: 0_i64,
        v517: 0_u64,
        v518: 0_i64,
        v519: 0_i64,
        v52: 0_i64,
        v520: 0_i64,
        v521: 0_i64,
        v522: 0_i64,
        v523: 0_i64,
        v524: 0_i64,
        v525: 0_i64,
        v526: 0_i64,
        v527: 0_i64,
        v528: 0_i64,
        v529: 0_i64,
        v53: 0_i128,
        v530: 0_i64,
        v531: 0_i64,
        v532: 0_i64,
        v533: 0_i64,
        v534: 0_i64,
        v535: 0_i64,
        v536: 0_u64,
        v537: 0_i64,
        v538: 0_i16,
        v539: 0_i32,
        v54: 0_i128,
        v540: 0_i128,
        v541: 0_i128,
        v542: 0_i128,
        v543: 0_i128,
        v544: 0_i64,
        v545: 0_i64,
        v546: 0_i64,
        v547: 0_i64,
        v548: 0_i64,
        v549: 0_i64,
        v55: 0_i128,
        v550: 0_i64,
        v551: 0_i64,
        v552: 0_i64,
        v553: 0_i64,
        v554: 0_i64,
        v555: 0_i64,
        v556: 0_i64,
        v557: 0_i64,
        v558: 0_i64,
        v559: 0_i64,
        v56: 0_i64,
        v560: 0_i64,
        v561: 0_i64,
        v562: 0_i32,
        v563: 0_i32,
        v564: 0_i64,
        v565: 0_i64,
        v566: 0_i64,
        v567: 0_i64,
        v568: 0_i64,
        v569: 0_i64,
        v57: 0_i64,
        v570: 0_i128,
        v571: 0_i64,
        v572: 0_i128,
        v573: 0_u64,
        v574: 0_i64,
        v575: 0_i128,
        v576: 0_i128,
        v577: 0_i128,
        v578: 0_i64,
        v579: 0_i64,
        v58: 0_i64,
        v580: 0_i64,
        v581: 0_i64,
        v582: 0_i64,
        v583: 0_i64,
        v584: 0_i64,
        v585: 0_i128,
        v586: 0_i128,
        v587: 0_i128,
        v588: 0_i64,
        v589: 0_i64,
        v59: 0_i64,
        v590: 0_i64,
        v591: 0_i64,
        v592: 0_i128,
        v593: 0_i128,
        v594: 0_i128,
        v595: 0_i64,
        v596: 0_u64,
        v597: 0_u32,
        v598: 0_u64,
        v599: 0_i128,
        v6: 0_i64,
        v60: 0_i128,
        v600: 0_i128,
        v601: 0_i128,
        v602: 0_i64,
        v603: 0_i64,
        v604: 0_i32,
        v605: 0_i128,
        v606: 0_i128,
        v607: 0_i128,
        v608: 0_i128,
        v609: 0_i128,
        v61: 0_i32,
        v610: 0_i64,
        v611: 0_i128,
        v612: 0_i128,
        v613: 0_i128,
        v614: 0_i128,
        v615: 0_i32,
        v616: 0_i128,
        v617: 0_i64,
        v618: 0_i64,
        v619: 0_i64,
        v62: 0_i64,
        v620: 0_i64,
        v621: 0_i64,
        v622: 0_i64,
        v623: 0_u64,
        v624: 0_i64,
        v625: 0_i64,
        v626: 0_i64,
        v627: 0_i64,
        v628: 0_i64,
        v629: 0_i32,
        v63: 0_i64,
        v630: 0_i64,
        v631: 0_i64,
        v632: 0_u64,
        v633: 0_i64,
        v634: 0_i64,
        v635: 0_i64,
        v636: 0_i64,
        v637: 0_i64,
        v638: 0_i64,
        v639: 0_i64,
        v64: 0_i64,
        v640: 0_i64,
        v641: 0_i64,
        v642: 0_i64,
        v643: 0_i64,
        v644: 0_i64,
        v645: 0_i64,
        v646: 0_i64,
        v647: 0_i64,
        v648: 0_i64,
        v649: 0_i128,
        v65: 0_i64,
        v650: 0_i128,
        v651: 0_i128,
        v652: 0_i64,
        v653: 0_i64,
        v654: 0_i32,
        v655: 0_i128,
        v656: 0_i64,
        v657: 0_i64,
        v658: 0_i64,
        v659: 0_u32,
        v66: 0_i64,
        v660: 0_i64,
        v661: 0_u32,
        v662: 0_i64,
        v663: 0_u64,
        v664: 0_i128,
        v665: 0_i128,
        v666: 0_i64,
        v667: 0_i64,
        v668: 0_i64,
        v669: 0_i64,
        v67: 0_i64,
        v670: 0_i128,
        v671: 0_i128,
        v672: 0_i32,
        v673: 0_i64,
        v674: 0_i64,
        v675: 0_i64,
        v676: 0_i128,
        v677: 0_i32,
        v678: 0_i64,
        v679: 0_i64,
        v68: 0_i64,
        v680: 0_i64,
        v681: 0_i64,
        v682: 0_i64,
        v683: 0_i128,
        v684: 0_i128,
        v685: 0_i64,
        v686: 0_i64,
        v687: 0_i64,
        v688: 0_i64,
        v689: 0_i128,
        v69: 0_i16,
        v690: 0_i128,
        v691: 0_i128,
        v692: 0_i128,
        v693: 0_i128,
        v694: 0_i128,
        v695: 0_i64,
        v696: 0_i64,
        v697: 0_i128,
        v698: 0_i128,
        v699: 0_i64,
        v7: 0_i64,
        v70: 0_i16,
        v700: 0_i64,
        v701: 0_i64,
        v702: 0_i64,
        v703: 0_i128,
        v704: 0_i128,
        v705: 0_i64,
        v706: 0_i64,
        v707: 0_i64,
        v708: 0_u32,
        v709: 0_u32,
        v71: 0_i64,
        v710: 0_i64,
        v711: 0_u64,
        v712: 0_i128,
        v713: 0_i128,
        v714: 0_i64,
        v715: 0_i64,
        v716: 0_i64,
        v717: 0_i64,
        v718: 0_i128,
        v719: 0_i128,
        v72: 0_i64,
        v720: 0_i32,
        v721: 0_i64,
        v722: 0_i64,
        v723: 0_i128,
        v724: 0_i128,
        v725: 0_i64,
        v726: 0_i64,
        v727: 0_i64,
        v728: 0_i64,
        v729: 0_i64,
        v73: 0_i128,
        v730: 0_i64,
        v731: 0_i64,
        v732: 0_i64,
        v733: 0_i64,
        v734: 0_i64,
        v735: 0_i128,
        v736: 0_i128,
        v737: 0_i64,
        v738: 0_i64,
        v739: 0_i64,
        v74: 0_i128,
        v740: 0_i128,
        v741: 0_i128,
        v742: 0_i32,
        v743: 0_i16,
        v744: 0_i64,
        v745: 0_i32,
        v746: 0_i64,
        v747: 0_i64,
        v748: 0_i32,
        v749: 0_i128,
        v75: 0_i128,
        v750: 0_i128,
        v751: 0_i64,
        v752: 0_i64,
        v753: 0_i64,
        v754: 0_i32,
        v755: 0_i64,
        v756: 0_i64,
        v757: 0_i32,
        v758: 0_i64,
        v759: 0_i128,
        v76: 0_i64,
        v760: 0_i64,
        v761: 0_i64,
        v762: 0_i64,
        v763: 0_i64,
        v764: 0_i64,
        v765: 0_i64,
        v766: 0_i64,
        v767: 0_i64,
        v768: 0_i128,
        v769: 0_i128,
        v77: 0_i64,
        v770: 0_i128,
        v771: 0_i128,
        v772: 0_i128,
        v773: 0_i128,
        v774: 0_i128,
        v775: 0_i64,
        v776: 0_u64,
        v777: 0_i64,
        v778: 0_i64,
        v779: 0_i64,
        v78: 0_i64,
        v780: 0_i64,
        v781: 0_i64,
        v782: 0_i64,
        v783: 0_i16,
        v784: 0_i16,
        v785: 0_i64,
        v786: 0_i64,
        v787: 0_i64,
        v788: 0_i64,
        v789: 0_i64,
        v79: 0_i64,
        v790: 0_i64,
        v791: 0_i32,
        v792: 0_i32,
        v793: 0_i128,
        v794: 0_i128,
        v795: 0_i128,
        v796: 0_i128,
        v797: 0_i128,
        v798: 0_i128,
        v799: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v800: 0_i64,
        v801: 0_i64,
        v802: 0_i64,
        v803: 0_i64,
        v804: 0_i64,
        v805: 0_i64,
        v806: 0_i64,
        v807: 0_i128,
        v808: 0_i64,
        v809: 0_i64,
        v81: 0_i64,
        v810: 0_i64,
        v811: 0_i64,
        v812: 0_i16,
        v813: 0_i64,
        v814: 0_i64,
        v815: 0_i64,
        v816: 0_i32,
        v817: 0_i128,
        v818: 0_i128,
        v819: 0_i128,
        v82: 0_u64,
        v820: 0_i64,
        v821: 0_i64,
        v822: 0_i64,
        v823: 0_i64,
        v824: 0_i128,
        v825: 0_i64,
        v826: 0_i128,
        v827: 0_i64,
        v828: 0_i128,
        v829: 0_i128,
        v83: 0_u64,
        v830: 0_i128,
        v831: 0_i128,
        v832: 0_i64,
        v833: 0_i64,
        v834: 0_i64,
        v835: 0_u64,
        v836: 0_i64,
        v837: 0_i64,
        v838: 0_i128,
        v839: 0_i128,
        v84: 0_i64,
        v840: 0_i64,
        v841: 0_i64,
        v842: 0_u64,
        v843: 0_i128,
        v844: 0_i64,
        v845: 0_i8,
        v846: 0_i64,
        v847: 0_i64,
        v848: 0_i8,
        v849: 0_i8,
        v85: 0_i64,
        v850: 0_i128,
        v851: 0_i128,
        v852: 0_u64,
        v853: 0_i64,
        v854: 0_i64,
        v855: 0_i32,
        v856: 0_i64,
        v857: 0_i64,
        v858: 0_i64,
        v859: 0_i64,
        v86: 0_i64,
        v860: 0_i64,
        v861: 0_i16,
        v862: 0_i64,
        v863: 0_i128,
        v864: 0_i128,
        v865: 0_i128,
        v866: 0_i128,
        v867: 0_i64,
        v868: 0_i64,
        v869: 0_i64,
        v87: 0_i64,
        v870: 0_i128,
        v871: 0_i128,
        v872: 0_i32,
        v873: 0_i64,
        v874: 0_i64,
        v875: 0_i64,
        v876: 0_i16,
        v877: 0_i64,
        v878: 0_i64,
        v879: 0_i64,
        v88: 0_i64,
        v880: 0_i64,
        v881: 0_i64,
        v882: 0_i64,
        v883: 0_i64,
        v884: 0_u32,
        v885: 0_i64,
        v886: 0_i128,
        v887: 0_i64,
        v888: 0_i64,
        v889: 0_i64,
        v89: 0_i64,
        v890: 0_i32,
        v891: 0_i64,
        v892: 0_i64,
        v893: 0_i64,
        v894: 0_i64,
        v895: 0_i64,
        v896: 0_i64,
        v897: 0_i64,
        v898: 0_i64,
        v899: 0_i64,
        v9: 0_i64,
        v90: 0_u64,
        v900: 0_i64,
        v901: 0_i64,
        v902: 0_i64,
        v903: 0_i64,
        v904: 0_i64,
        v905: 0_i64,
        v906: 0_i64,
        v907: 0_i64,
        v908: 0_i128,
        v909: 0_i64,
        v91: 0_i128,
        v910: 0_i64,
        v911: 0_i128,
        v912: 0_i128,
        v913: 0_i64,
        v914: 0_i128,
        v915: 0_i128,
        v916: 0_i128,
        v917: 0_i64,
        v918: 0_i64,
        v919: 0_i128,
        v92: 0_i128,
        v920: 0_i128,
        v921: 0_i128,
        v922: 0_i64,
        v923: 0_i64,
        v924: 0_i128,
        v925: 0_i128,
        v926: 0_i64,
        v927: 0_i64,
        v928: 0_i64,
        v929: 0_i64,
        v93: 0_i128,
        v930: 0_i64,
        v931: 0_i64,
        v932: 0_i64,
        v933: 0_i64,
        v934: 0_i64,
        v935: 0_u64,
        v936: 0_i64,
        v937: 0_i64,
        v938: 0_i64,
        v939: 0_i64,
        v94: 0_i64,
        v940: 0_i64,
        v941: 0_i64,
        v942: 0_i16,
        v943: 0_i64,
        v944: 0_i64,
        v945: 0_i64,
        v946: 0_i64,
        v947: 0_i64,
        v948: 0_i64,
        v949: 0_i64,
        v95: 0_i128,
        v950: 0_i128,
        v951: 0_i64,
        v952: 0_i64,
        v953: 0_i64,
        v954: 0_i128,
        v955: 0_i64,
        v956: 0_i64,
        v957: 0_i64,
        v958: 0_i64,
        v959: 0_i128,
        v96: 0_i64,
        v960: 0_i64,
        v961: 0_i64,
        v962: 0_i64,
        v963: 0_u32,
        v964: 0_u64,
        v965: 0_i64,
        v966: 0_i64,
        v967: 0_i64,
        v968: 0_i64,
        v969: 0_i128,
        v97: 0_i64,
        v970: 0_i64,
        v971: 0_i64,
        v972: 0_i64,
        v973: 0_i64,
        v974: 0_i64,
        v975: 0_i64,
        v976: 0_i64,
        v977: 0_i64,
        v978: 0_i64,
        v979: 0_u32,
        v98: 0_i128,
        v980: 0_i64,
        v981: 0_i64,
        v982: 0_i64,
        v983: 0_i128,
        v984: 0_i64,
        v985: 0_i64,
        v986: 0_i64,
        v987: 0_i64,
        v988: 0_i64,
        v989: 0_u32,
        v99: 0_i128,
        v990: 0_i64,
        v991: 0_u32,
        v992: 0_i128,
        v993: 0_i128,
        v994: 0_i128,
        v995: 0_i64,
        v996: 0_u64,
        v997: 0_i128,
        v998: 0_i64,
        v999: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_12ff720_part0(&mut l, _pc),
            1 => sub_12ff720_part1(&mut l, _pc),
            2 => sub_12ff720_part2(&mut l, _pc),
            3 => sub_12ff720_part3(&mut l, _pc),
            4 => sub_12ff720_part4(&mut l, _pc),
            5 => sub_12ff720_part5(&mut l, _pc),
            6 => sub_12ff720_part6(&mut l, _pc),
            7 => sub_12ff720_part7(&mut l, _pc),
            8 => sub_12ff720_part8(&mut l, _pc),
            9 => sub_12ff720_part9(&mut l, _pc),
            10 => sub_12ff720_part10(&mut l, _pc),
            11 => sub_12ff720_part11(&mut l, _pc),
            12 => sub_12ff720_part12(&mut l, _pc),
            13 => sub_12ff720_part13(&mut l, _pc),
            14 => sub_12ff720_part14(&mut l, _pc),
            15 => sub_12ff720_part15(&mut l, _pc),
            16 => sub_12ff720_part16(&mut l, _pc),
            17 => sub_12ff720_part17(&mut l, _pc),
            18 => sub_12ff720_part18(&mut l, _pc),
            19 => sub_12ff720_part19(&mut l, _pc),
            20 => sub_12ff720_part20(&mut l, _pc),
            21 => sub_12ff720_part21(&mut l, _pc),
            22 => sub_12ff720_part22(&mut l, _pc),
            23 => sub_12ff720_part23(&mut l, _pc),
            24 => sub_12ff720_part24(&mut l, _pc),
            25 => sub_12ff720_part25(&mut l, _pc),
            26 => sub_12ff720_part26(&mut l, _pc),
            27 => sub_12ff720_part27(&mut l, _pc),
            28 => sub_12ff720_part28(&mut l, _pc),
            29 => sub_12ff720_part29(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=native-exact | addr=0x1294f20 | size=1635B | source=crates/kr-ui/src/text.rs:475 | panic_locs=1
// attributed_module=kr_ui::text | attr_crate=kr-ui | attr_source=crates/kr-ui/src/text.rs:475 | confidence=high
pub fn sub_1294f20() {
    todo!()
}

// evidence=native-exact | addr=0x113a5d0 | size=892B | source=crates/kr-ui/src/text.rs:534 | panic_locs=1
// attributed_module=kr_ui::text | attr_crate=kr-ui | attr_source=crates/kr-ui/src/text.rs:534 | confidence=high
pub fn sub_113a5d0() {
    todo!()
}

// evidence=native-exact | addr=0x122cac0 | size=7413B | source=crates/kr-ui/src/text.rs:824 | panic_locs=1
// attributed_module=kr_ui::text | attr_crate=kr-ui | attr_source=crates/kr-ui/src/text.rs:824 | confidence=low (uncertain)
pub fn sub_122cac0() {
    todo!()
}

// evidence=native-exact | addr=0x10cf960 | size=13202B | source=crates/kr-ui/src/text.rs:1324 | panic_locs=1
pub fn sub_10cf960() {
    todo!()
}

// evidence=native-exact | addr=0x10d4960 | size=9401B | source=crates/kr-ui/src/text.rs:1342 | panic_locs=1
pub fn sub_10d4960() {
    todo!()
}

// evidence=native-exact | addr=0x10d9080 | size=31361B | source=crates/kr-ui/src/text.rs:1940 | panic_locs=20
// attributed_module=kr_ui::text | attr_crate=kr-ui | attr_source=crates/kr-ui/src/text.rs:1940 | confidence=high
pub fn sub_10d9080() {
    todo!()
}

// evidence=native-exact | addr=0x10e4420 | size=354B | source=crates/kr-ui/src/text.rs:2010 | panic_locs=2
// attributed_module=kr_ui::text | attr_crate=kr-ui | attr_source=crates/kr-ui/src/text.rs:2010 | confidence=high
pub fn sub_10e4420() {
    todo!()
}

// evidence=native-exact | addr=0x10e48f0 | size=1738B | source=crates/kr-ui/src/text.rs:2100 | panic_locs=2
// attributed_module=kr_ui::text | attr_crate=kr-ui | attr_source=crates/kr-ui/src/text.rs:2100 | confidence=high
pub fn sub_10e48f0() {
    todo!()
}

// evidence=native-exact | addr=0x10e4fc0 | size=1535B | source=crates/kr-ui/src/text.rs:2120 | panic_locs=2
// attributed_module=kr_ui::text | attr_crate=kr-ui | attr_source=crates/kr-ui/src/text.rs:2120 | confidence=high
pub fn sub_10e4fc0() {
    todo!()
}

// evidence=native-exact | addr=0x10e34a0 | size=3960B | source=crates/kr-ui/src/text.rs:2164 | panic_locs=9
// attributed_module=kr_ui::text | attr_crate=kr-ui | attr_source=crates/kr-ui/src/text.rs:2155 | confidence=high
pub fn sub_10e34a0() {
    todo!()
}

// evidence=native-neighbor | addr=0x10cf120 | size=980B | source=crates/kr-ui/src/text.rs:? | panic_locs=0
pub fn sub_10cf120() {
    todo!()
}

// evidence=ida-hexrays | addr=0x10cf500 | size=341B | source=crates/kr-ui/src/text.rs:?
pub unsafe fn sub_10cf500(a1: *mut u64, mut a2: *const u8, a3: *const u8) {
    use std::alloc::{alloc, handle_alloc_error, realloc, Layout};
    let (v7, v8, v20) = loop {
        if a2 == a3 {
            *a1 = 0;
            *a1.add(1) = 8;
            *a1.add(2) = 0;
            return;
        }
        let weight = core::ptr::read_unaligned(a2.add(16) as *const f32);
        let cur = a2;
        a2 = a2.add(24);
        if weight != 0.0 {
            break (
                core::ptr::read_unaligned(cur as *const u64),
                *cur.add(12),
                weight,
            );
        }
    };
    let init_layout = Layout::from_size_align(64, 8).expect("capacity overflow");
    let mut ptr = alloc(init_layout);
    if ptr.is_null() {
        handle_alloc_error(init_layout);
    }
    let mut cap: usize = 4;
    let mut len: usize = 1;
    core::ptr::write_unaligned(ptr as *mut u64, v7);
    *ptr.add(8) = v8;
    core::ptr::write_unaligned(ptr.add(12) as *mut f32, v20);
    while a2 != a3 {
        let weight = core::ptr::read_unaligned(a2.add(16) as *const f32);
        let cur = a2;
        a2 = a2.add(24);
        if weight != 0.0 {
            let val = core::ptr::read_unaligned(cur as *const u64);
            let flag = *cur.add(12);
            if len == cap {
                let new_cap = cap.saturating_mul(2).max(len + 1).max(4);
                let old_layout = Layout::from_size_align(cap * 16, 8).expect("capacity overflow");
                let new_layout = Layout::from_size_align(new_cap * 16, 8).expect("capacity overflow");
                let grown = realloc(ptr, old_layout, new_layout.size());
                if grown.is_null() {
                    handle_alloc_error(new_layout);
                }
                ptr = grown;
                cap = new_cap;
            }
            let dst = ptr.add(len * 16);
            core::ptr::write_unaligned(dst as *mut u64, val);
            *dst.add(8) = flag;
            core::ptr::write_unaligned(dst.add(12) as *mut f32, weight);
            len += 1;
        }
    }
    *a1 = cap as u64;
    *a1.add(1) = ptr as usize as u64;
    *a1.add(2) = len as u64;
}

// evidence=native-neighbor | addr=0x10cf660 | size=758B | source=crates/kr-ui/src/text.rs:? | panic_locs=0
pub fn sub_10cf660() {
    todo!()
}

// evidence=native-neighbor | addr=0x10d2d00 | size=333B | source=crates/kr-ui/src/text.rs:? | panic_locs=0
pub fn sub_10d2d00() {
    todo!()
}

// evidence=native-neighbor | addr=0x10d6e20 | size=1021B | source=crates/kr-ui/src/text.rs:? | panic_locs=0
pub fn sub_10d6e20() {
    todo!()
}

// evidence=native-neighbor | addr=0x10d7220 | size=332B | source=crates/kr-ui/src/text.rs:? | panic_locs=0
pub fn sub_10d7220() {
    todo!()
}

// evidence=native-neighbor | addr=0x10e4590 | size=849B | source=crates/kr-ui/src/text.rs:? | panic_locs=0
pub fn sub_10e4590() {
    todo!()
}

// evidence=ida-hexrays | addr=0x1294ee0 | size=60B | source=crates/kr-ui/src/text.rs:?
pub unsafe fn sub_1294ee0(a1: *mut u8) {
    extern "C" {
        fn free(ptr: *mut core::ffi::c_void);
    }
    let v1: i8 = *(a1.add(40) as *const i8);
    *(a1.add(40) as *mut i8) = 2;
    if v1 == 1 {
        let v2: i64 = *(a1.add(16) as *const i64);
        if v2 != 0 {
            let v3: u64 = (8_i64.wrapping_mul(v2) as u64) & 0xFFFF_FFFF_FFFF_FFF0_u64;
            if v3.wrapping_add(v2 as u64) != (-33_i64 as u64) {
                let base = (*(a1.add(8) as *const u64))
                    .wrapping_sub(v3)
                    .wrapping_sub(16);
                free(base as usize as *mut core::ffi::c_void);
            }
        }
    }
}

#[cfg(test)]
mod text_lifted_tests {
    use super::*;

    #[test]
    fn test_1294ee0_marks_state_and_frees_raw_table() {
        extern "C" {
            fn malloc(size: usize) -> *mut core::ffi::c_void;
        }
        unsafe {
            // Allocate backing buffer for bucket_mask = 15 (v2 = 15):
            // v3 = (8 * 15) & !15 = 120 & !15 = 112; offset = v3 + 16 = 128
            let raw = malloc(256) as *mut u8;
            assert!(!raw.is_null());
            let mut state_words = [0_u64; 6];
            let state = state_words.as_mut_ptr() as *mut u8;
            *state.add(40) = 1;
            *(state.add(16) as *mut i64) = 15;
            *(state.add(8) as *mut u64) = raw.add(128) as usize as u64;
            sub_1294ee0(state);
            assert_eq!(*state.add(40), 2);

            // Non-1 state does not free
            *state.add(40) = 0;
            *(state.add(8) as *mut u64) = 0x1000;
            sub_1294ee0(state);
            assert_eq!(*state.add(40), 2);
        }
    }

    #[test]
    fn test_10cf500_filters_nonzero_weights() {
        use std::alloc::{dealloc, Layout};
        let mut src = [0_u8; 24 * 6];
        let mut set_entry = |i: usize, id: u64, flag: u8, weight: f32| unsafe {
            let p = src.as_mut_ptr().add(i * 24);
            core::ptr::write_unaligned(p as *mut u64, id);
            *p.add(12) = flag;
            core::ptr::write_unaligned(p.add(16) as *mut f32, weight);
        };
        set_entry(0, 10, 1, 0.0);
        set_entry(1, 20, 2, 1.5);
        set_entry(2, 30, 3, 2.5);
        set_entry(3, 40, 4, 0.0);
        set_entry(4, 50, 5, 3.5);
        set_entry(5, 60, 6, 4.5);
        let mut out = [0_u64; 3];
        unsafe {
            sub_10cf500(out.as_mut_ptr(), src.as_ptr(), src.as_ptr().add(src.len()));
            assert_eq!(out[2], 4);
            let p = out[1] as usize as *const u8;
            assert_eq!(core::ptr::read_unaligned(p as *const u64), 20);
            assert_eq!(*p.add(8), 2);
            assert_eq!(core::ptr::read_unaligned(p.add(12) as *const f32), 1.5);
            assert_eq!(core::ptr::read_unaligned(p.add(48) as *const u64), 60);
            dealloc(p as *mut u8, Layout::from_size_align(out[0] as usize * 16, 8).unwrap());

            // All-zero input returns empty vec [0, 8, 0].
            sub_10cf500(out.as_mut_ptr(), src.as_ptr(), src.as_ptr().add(24));
            assert_eq!(out, [0, 8, 0]);
        }
    }
}
