// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-ui/src/layout.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=native-exact | addr=0x118e3a0 | size=1242B | source=crates/kr-ui/src/layout.rs:162 | panic_locs=2
// attributed_module=kr_ui::layout | attr_crate=kr-ui | attr_source=crates/kr-ui/src/layout.rs:162 | confidence=high
pub fn sub_118e3a0() {
    todo!()
}

// evidence=native-exact | addr=0x11fa490 | size=30332B | source=crates/kr-ui/src/layout.rs:324 | panic_locs=6
// attributed_module=kr_ui::layout | attr_crate=kr-ui | attr_source=crates/kr-ui/src/layout.rs:3667 | confidence=high
pub fn sub_11fa490() {
    todo!()
}

// evidence=native-exact | addr=0x1225470 | size=28630B | source=crates/kr-ui/src/layout.rs:1263 | panic_locs=20
pub fn sub_1225470() {
    todo!()
}

// evidence=retdec-exact | addr=0x1277670 | size=501B | source=crates/kr-ui/src/layout.rs:1302
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_1277670(a1: i64, a2: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v2: i128 = 0_i128;
    let mut v3: i128 = 0_i128;
    let mut v4: u64 = 0_u64;
    let mut v5: i128 = 0_i128;
    v1 = result;
    v3 = ((v2 as i64) as i128);
    v4 = (0_i64 as u64);
    if ((v4 as i64) >= 0_i64) {
        // *(int64_t *)a1 = 0;
        // *(int64_t *)(a1 + 8) = 8;
        // *(int64_t *)(a1 + 16) = 0;
        return result;
    }
    v5 = (0_i64 as i128);
    panic!("index out of bounds");
    panic!("index out of bounds");
    panic!("index out of bounds");
    panic!("index out of bounds");
    panic!("allocation failed");
    0_i64
}

// evidence=ida-hexrays | addr=0x1277870 | size=83B | source=crates/kr-ui/src/layout.rs:1303
pub unsafe fn sub_1277870(a1: *const u64, a2: *const u64, a3: *const f32, a4: u64) -> f32 {
    if a1 == a2 {
        return -0.0_f32;
    }
    let v4 = ((a2 as usize).wrapping_sub(a1 as usize)) >> 3;
    let mut result = -0.0_f32;
    let mut v6 = 0_usize;
    loop {
        let v7 = *a1.add(v6);
        if v7 >= a4 {
            panic!("index out of bounds: the len is {} but the index is {}", a4, v7);
        }
        result += *a3.add(v7 as usize);
        v6 += 1;
        if v4 == v6 {
            return result;
        }
    }
}

// evidence=retdec-exact | addr=0x12778d0 | size=374B | source=crates/kr-ui/src/layout.rs:1438
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_12778d0(a1: i64) -> i64 {
    let mut v1: i64 = 0_i64;
    let mut v10: u64 = 0_u64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: u64 = 0_u64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: u64 = 0_u64;
    let mut v19: i128 = 0_i128;
    let mut v2: u64 = 0_u64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i32 = 0_i32;
    let mut v24: i64 = 0_i64;
    let mut v3: u64 = 0_u64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: u64 = 0_u64;
    let mut v9: i64 = 0_i64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Lab1277a2b,
        Lab1277a3a2,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                v1 = (a1.wrapping_add(24_i64));
                v2 = (0_i64 as u64);
                v3 = (0_i64 as u64);
                if ((v2 as i64) >= (v3 as i64)) {
                    return 0_i64;
                }
                v4 = (a1.wrapping_add(8_i64));
                v5 = 0_i64;
                v6 = (a1.wrapping_add(16_i64));
                v7 = 0_i64;
                v8 = ((v2 as i64) as u64);
                v9 = ((v8 as i64).wrapping_add(1_i64));
                // *v1 = v9;
                v10 = (0_i64 as u64);
                while ((v8 as i64) < (v10 as i64)) {
                    if (0_i64 == 0_i64) {
                        v15 = (0_i64 as u64);
                        v13 = (v15 as i64);
                        if ((v8 as i64) >= (v15 as i64)) {
                            { _block = CfgBlock::Lab1277a2b; continue; }
                        }
                        v16 = 0_i64;
                        v17 = 0_i64;
                        v18 = (0_i64 as u64);
                        if ((v18 as i64) <= v17) {
                            v11 = 0_i64;
                            v14 = (v18 as i64);
                            v12 = v17;
                            panic!("index out of bounds");
                        }
                        v20 = 0_i64;
                        v21 = v5;
                        v22 = 0_i64;
                        while (0_i64 != v22) {
                            v23 = (0_i64 as i32);
                            v24 = 0_i64;
                            // v22 += 4;
                            if (v24 != 0_i64) {
                                break;
                            }
                        }
                        return 1_i64;
                    }
                    if (v9 == (v3 as i64)) {
                        return 0_i64;
                    }
                    v8 = (v9 as u64);
                    v9 = ((v8 as i64).wrapping_add(1_i64));
                    // *v1 = v9;
                    v10 = (0_i64 as u64);
                }
                panic!("index out of bounds");
                v13 = (v10 as i64);
                _block = CfgBlock::Lab1277a2b;
                continue;
            }
            CfgBlock::Lab1277a2b => {
                panic!("index out of bounds");
                v11 = (v3 as i64);
                v14 = v13;
                v12 = (v8 as i64);
                _block = CfgBlock::Lab1277a3a2;
                continue;
            }
            CfgBlock::Lab1277a3a2 => {
                panic!("index out of bounds");
                break;
            }
        }
    }
    0_i64
}

// evidence=retdec-exact | addr=0x127cf70 | size=341B | source=crates/kr-ui/src/layout.rs:2342
// attributed_module=kr_ui::layout | attr_crate=kr-ui | attr_source=crates/kr-ui/src/layout.rs:2342 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_127cf70(a1: i64, a2: u64, a3: i32, a4: i64, a5: i64, a6: i64) -> i64 {
    let mut result: u64 = 0_u64;
    let mut v1: u64 = 0_u64;
    let mut v10: u64 = 0_u64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: u64 = 0_u64;
    let mut v14: u32 = 0_u32;
    let mut v15: u64 = 0_u64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: u64 = 0_u64;
    let mut v20: u32 = 0_u32;
    let mut v21: u64 = 0_u64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: u64 = 0_u64;
    let mut v27: u32 = 0_u32;
    let mut v28: i64 = 0_i64;
    let mut v29: u64 = 0_u64;
    let mut v3: i64 = 0_i64;
    let mut v30: i8 = 0_i8;
    let mut v31: i128 = 0_i128;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v1 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (a2 as i64).wrapping_rem(_d) } }) as u64);
                v2 = (0_i64 as u64);
                v3 = (v1 as i64);
                v4 = a4;
                v5 = (v2 as i64);
                v6 = a5;
                _pc = if ((v1 as i64) < (v2 as i64)) { 1 } else { 51 };
            }
            1 => {
                v7 = (a3 as i64);
                v4 = 0_i64;
                v8 = 0_i64;
                v9 = 0_i64;
                v10 = (0_i64 as u64);
                _pc = if ((v10 as i64) > v7) { 2 } else { 16 };
            }
            2 => {
                v11 = 0_i64;
                v12 = 0_i64;
                _pc = 3;
            }
            3 => {
                _pc = if ((v11.wrapping_add(8_i64)) != v12) { 4 } else { 14 };
            }
            4 => {
                v13 = (0_i64 as u64);
                v14 = ((v13 as i64) as u32);
                _pc = if ((v14 as i64) == -1_i64) { 5 } else { 7 };
            }
            5 => {
                _pc = 17;
            }
            6 => {
                _pc = 7;
            }
            7 => {
                v15 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (v13 as i64).wrapping_rem(_d) } }) as u64);
                _pc = if ((v15 as i64) >= (v2 as i64)) { 8 } else { 10 };
            }
            8 => {
                _pc = 17;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                // v12 += 8;
                _pc = if (0_i64 != 0_i64) { 11 } else { 13 };
            }
            11 => {
                _pc = 17;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                _pc = 3;
            }
            14 => {
                return 0_i64;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                v16 = 0_i64;
                v17 = v9;
                _pc = if ((a3 as i64) == 0_i64) { 18 } else { 39 };
            }
            18 => {
                _pc = 19;
            }
            19 => {
                v18 = (v16.wrapping_add(v9));
                v6 = v17;
                _pc = if (v17 != v18) { 20 } else { 38 };
            }
            20 => {
                v19 = v17;
                result = (0_i64 as u64);
                v20 = ((result as i64) as u32);
                _pc = if ((v20 as i64) != -1_i64) { 21 } else { 27 };
            }
            21 => {
                v21 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (result as i64).wrapping_rem(_d) } }) as u64);
                _pc = if ((v21 as i64) < (v2 as i64)) { 22 } else { 26 };
            }
            22 => {
                _pc = if (0_i64 == 0_i64) { 23 } else { 25 };
            }
            23 => {
                return (result as i64);
            }
            24 => {
                _pc = 25;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                // v19 += 8;
                v6 = v18;
                _pc = 28;
            }
            28 => {
                _pc = if (v19 != v18) { 29 } else { 37 };
            }
            29 => {
                result = (0_i64 as u64);
                v20 = ((result as i64) as u32);
                _pc = if ((v20 as i64) != -1_i64) { 30 } else { 36 };
            }
            30 => {
                v21 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (result as i64).wrapping_rem(_d) } }) as u64);
                _pc = if ((v21 as i64) < (v2 as i64)) { 31 } else { 35 };
            }
            31 => {
                _pc = if (0_i64 == 0_i64) { 32 } else { 34 };
            }
            32 => {
                return (result as i64);
            }
            33 => {
                _pc = 34;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                _pc = 36;
            }
            36 => {
                // v19 += 8;
                v6 = v18;
                _pc = 28;
            }
            37 => {
                _pc = 38;
            }
            38 => {
                _pc = 50;
            }
            39 => {
                v22 = v7;
                v23 = v9;
                v24 = v16;
                v6 = v23;
                _pc = 40;
            }
            40 => {
                _pc = if (v24 != 0_i64) { 41 } else { 49 };
            }
            41 => {
                v25 = v22;
                v26 = (0_i64 as u64);
                v27 = ((v26 as i64) as u32);
                v28 = v25;
                _pc = if ((v27 as i64) != -1_i64) { 42 } else { 45 };
            }
            42 => {
                v29 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (v26 as i64).wrapping_rem(_d) } }) as u64);
                v28 = v25;
                _pc = if ((v29 as i64) < (v2 as i64)) { 43 } else { 44 };
            }
            43 => {
                v30 = (0_i64 as i8);
                v28 = 0_i64;
                _pc = 44;
            }
            44 => {
                _pc = 45;
            }
            45 => {
                v22 = v28;
                // v23 += 8;
                // v24 -= 8;
                v17 = v23;
                _pc = if (v22 == 0_i64) { 46 } else { 48 };
            }
            46 => {
                _pc = 19;
            }
            47 => {
                _pc = 48;
            }
            48 => {
                v6 = v23;
                _pc = 40;
            }
            49 => {
                _pc = 50;
            }
            50 => {
                panic!("runtime panic");
                v5 = 35_i64;
                _pc = 51;
            }
            51 => {
                panic!("index out of bounds");
            }
            52 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=retdec-exact | addr=0x127dc00 | size=401B | source=crates/kr-ui/src/layout.rs:3649
// attributed_module=kr_ui::layout | attr_crate=kr-ui | attr_source=crates/kr-ui/src/layout.rs:3649 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_127dc00(a1: i64, a2: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut result2: i64 = 0_i64;
    let mut v1: i128 = 0_i128;
    let mut v10: i128 = 0_i128;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i128 = 0_i128;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i128 = 0_i128;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i128 = 0_i128;
    let mut v32: i128 = 0_i128;
    let mut v33: i32 = 0_i32;
    let mut v36: i128 = 0_i128;
    let mut v37: i128 = 0_i128;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v40: i128 = 0_i128;
    let mut v41: i128 = 0_i128;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i128 = 0_i128;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v2 = ((v1 as i64) as i128);
                v3 = (a1.wrapping_add(8_i64));
                v4 = 0_i64;
                _pc = if (v4 == 0_i64) { 1 } else { 3 };
            }
            1 => {
                return 0_i64;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v5 = 0_i64;
                v6 = (v5.wrapping_add(1_i64));
                v7 = (0_i64 as i128);
                v8 = 0_i64;
                v9 = 0_i64;
                v10 = (0_i64 as i128);
                v11 = (v4.wrapping_sub(1_i64));
                v12 = (v6.wrapping_add(a1));
                v13 = a1;
                v14 = v11;
                v15 = v12;
                _pc = if (a1 >= 4_i64) { 4 } else { 7 };
            }
            4 => {
                _pc = 5;
            }
            5 => {
                // *(int64_t *)a1 = v15;
                // *v3 = v14;
                panic!("index out of bounds");
                return result;
            }
            6 => {
                _pc = 7;
            }
            7 => {
                v17 = 0_i64;
                v18 = v12;
                v19 = v11;
                v20 = 0_i64;
                v21 = a1;
                v22 = v4;
                v23 = (a2.wrapping_add((396_i64.wrapping_add(v17))));
                v24 = v17;
                _pc = 8;
            }
            8 => {
                _pc = if true { 9 } else { 26 };
            }
            9 => {
                _pc = 10;
            }
            10 => {
                v30 = v24;
                v25 = v18;
                // v22--;
                v33 = (0_i64 as i32);
                _pc = if ((v33 as i64) != 0_i64) { 11 } else { 13 };
            }
            11 => {
                _pc = 26;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                // unsigned char v34 = llvm_ctpop_i8((char)v33);
                v31 = (0_i64 as i128);
                // __asm_ucomiss(v31, v10);
                _pc = if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } }) == 0_i64) { 14 } else { 16 };
            }
            14 => {
                result2 = 0_i64;
                v27 = v22;
                _pc = 28;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                v28 = v21;
                v29 = v20;
                v26 = v19;
                _pc = if (0_i64 < 11_i64) { 17 } else { 19 };
            }
            17 => {
                _pc = 30;
            }
            18 => {
                _pc = 25;
            }
            19 => {
                v32 = ((v31 as i64) as i128);
                v24 = 0_i64;
                _pc = if (0_i64 == 0_i64) { 20 } else { 22 };
            }
            20 => {
                _pc = 42;
            }
            21 => {
                _pc = 24;
            }
            22 => {
                _pc = 30;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                _pc = 8;
            }
            26 => {
                result2 = 0_i64;
                v27 = v22;
                _pc = 28;
            }
            27 => {
                _pc = 28;
            }
            28 => {
                // *(int64_t *)a1 = v25;
                // *v3 = v27;
                return result2;
            }
            29 => {
                _pc = 30;
            }
            30 => {
                // unsigned char v35 = *(char *)(a2 + (int64_t)&g98 + v28);
                v32 = ((v31 as i64) as i128);
                v24 = 0_i64;
                _pc = match 0_i64 {
                    _ => 41, /* unrecovered default arm at 0x127dc00 */
                };
            }
            31 => {
                _pc = 42;
            }
            32 => {
                _pc = 33;
            }
            33 => {
                v32 = ((v31 as i64) as i128);
                v24 = 5_i64;
                _pc = 42;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                v36 = (0_i64 as i128);
                // __asm_ucomiss(v10, v36);
                v32 = ((v36 as i64) as i128);
                v24 = 0_i64;
                _pc = if (0_i64 < 5_i64) { 36 } else { 38 };
            }
            36 => {
                v37 = (0_i64 as i128);
                v38 = 0_i64;
                v39 = 0_i64;
                v40 = (0_i64 as i128);
                v41 = (0_i64 as i128);
                // __asm_ucomiss(__asm_divss_105(__asm_maxss(v37, v40), __asm_movss((int32_t)v38)), v41);
                result2 = 0_i64;
                v27 = v26;
                _pc = 28;
            }
            37 => {
                _pc = 38;
            }
            38 => {
                _pc = 42;
            }
            39 => {
                _pc = 40;
            }
            40 => {
                _pc = 41;
            }
            41 => {
                _pc = 42;
            }
            42 => {
                result2 = 0_i64;
                v27 = 0_i64;
                _pc = if (v26 == 0_i64) { 43 } else { 45 };
            }
            43 => {
                _pc = 28;
            }
            44 => {
                _pc = 45;
            }
            45 => {
                v19 = (v26.wrapping_sub(1_i64));
                v18 = (v25.wrapping_add(v6));
                v20 = (v29.wrapping_add(v8));
                v21 = v25;
                // v23 += v9;
                v16 = ((v32 as i64) as i128);
                v13 = v25;
                v14 = v19;
                v15 = v18;
                _pc = if (v25 >= 4_i64) { 46 } else { 48 };
            }
            46 => {
                _pc = 5;
            }
            47 => {
                _pc = 48;
            }
            48 => {
                _pc = 10;
            }
            49 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=native-exact | addr=0x1280c40 | size=642B | source=crates/kr-ui/src/layout.rs:3746 | panic_locs=2
// attributed_module=kr_ui::layout | attr_crate=kr-ui | attr_source=crates/kr-ui/src/layout.rs:3746 | confidence=high
pub fn sub_1280c40() {
    todo!()
}

// evidence=native-exact | addr=0x12872d0 | size=5941B | source=crates/kr-ui/src/layout.rs:4841 | panic_locs=2
// attributed_module=kr_ui::layout | attr_crate=kr-ui | attr_source=crates/kr-ui/src/layout.rs:4841 | confidence=high
pub fn sub_12872d0() {
    todo!()
}

// evidence=native-exact | addr=0x124fbc0 | size=2167B | source=crates/kr-ui/src/layout.rs:5157 | panic_locs=3
// attributed_module=kr_ui::layout | attr_crate=kr-ui | attr_source=crates/kr-ui/src/layout.rs:5143 | confidence=high
pub fn sub_124fbc0() {
    todo!()
}

// evidence=native-exact | addr=0x12065e0 | size=31809B | source=crates/kr-ui/src/layout.rs:5244 | panic_locs=7
// attributed_module=kr_ui::layout | attr_crate=kr-ui | attr_source=crates/kr-ui/src/layout.rs:5244 | confidence=high
pub fn sub_12065e0() {
    todo!()
}

// evidence=retdec-exact | addr=0x127abb0 | size=2539B | source=crates/kr-ui/src/layout.rs:5564
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_127abb0(a1: i64, a2: i64, a3: u64, a4: i64, a5: i64, a6: i64) -> i64 {
    let mut v1: i128 = 0_i128;
    let mut v10: i128 = 0_i128;
    let mut v100: i64 = 0_i64;
    let mut v101: i128 = 0_i128;
    let mut v102: u64 = 0_u64;
    let mut v103: i64 = 0_i64;
    let mut v104: i128 = 0_i128;
    let mut v105: i128 = 0_i128;
    let mut v106: i128 = 0_i128;
    let mut v107: i128 = 0_i128;
    let mut v108: i64 = 0_i64;
    let mut v109: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v110: i64 = 0_i64;
    let mut v111: i64 = 0_i64;
    let mut v112: i64 = 0_i64;
    let mut v113: i128 = 0_i128;
    let mut v114: i64 = 0_i64;
    let mut v115: i64 = 0_i64;
    let mut v116: i64 = 0_i64;
    let mut v117: i64 = 0_i64;
    let mut v118: i128 = 0_i128;
    let mut v119: i64 = 0_i64;
    let mut v12: i128 = 0_i128;
    let mut v120: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i128 = 0_i128;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i128 = 0_i128;
    let mut v2: i128 = 0_i128;
    let mut v20: i64 = 0_i64;
    let mut v21: i8 = 0_i8;
    let mut v22: i32 = 0_i32;
    let mut v23: i128 = 0_i128;
    let mut v24: i64 = 0_i64;
    let mut v25: i128 = 0_i128;
    let mut v26: i32 = 0_i32;
    let mut v27: i32 = 0_i32;
    let mut v28: i128 = 0_i128;
    let mut v29: i8 = 0_i8;
    let mut v3: i64 = 0_i64;
    let mut v30: u64 = 0_u64;
    let mut v31: u64 = 0_u64;
    let mut v32: i64 = 0_i64;
    let mut v33: i128 = 0_i128;
    let mut v34: i128 = 0_i128;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v38: i128 = 0_i128;
    let mut v39: i128 = 0_i128;
    let mut v4: i128 = 0_i128;
    let mut v40: i128 = 0_i128;
    let mut v41: i128 = 0_i128;
    let mut v42: i128 = 0_i128;
    let mut v43: i128 = 0_i128;
    let mut v44: i128 = 0_i128;
    let mut v45: i64 = 0_i64;
    let mut v46: i128 = 0_i128;
    let mut v47: i128 = 0_i128;
    let mut v48: u32 = 0_u32;
    let mut v49: i64 = 0_i64;
    let mut v5: i128 = 0_i128;
    let mut v50: i128 = 0_i128;
    let mut v51: i128 = 0_i128;
    let mut v52: i64 = 0_i64;
    let mut v53: i64 = 0_i64;
    let mut v54: i128 = 0_i128;
    let mut v55: i128 = 0_i128;
    let mut v56: i128 = 0_i128;
    let mut v57: i128 = 0_i128;
    let mut v58: i128 = 0_i128;
    let mut v59: i128 = 0_i128;
    let mut v6: i64 = 0_i64;
    let mut v60: i128 = 0_i128;
    let mut v61: i128 = 0_i128;
    let mut v62: i128 = 0_i128;
    let mut v63: i128 = 0_i128;
    let mut v64: i128 = 0_i128;
    let mut v65: i128 = 0_i128;
    let mut v66: i128 = 0_i128;
    let mut v67: i128 = 0_i128;
    let mut v68: i128 = 0_i128;
    let mut v69: i128 = 0_i128;
    let mut v7: i64 = 0_i64;
    let mut v70: i128 = 0_i128;
    let mut v71: i128 = 0_i128;
    let mut v72: i128 = 0_i128;
    let mut v73: i128 = 0_i128;
    let mut v74: i128 = 0_i128;
    let mut v75: i128 = 0_i128;
    let mut v76: i128 = 0_i128;
    let mut v77: i128 = 0_i128;
    let mut v78: i128 = 0_i128;
    let mut v79: i128 = 0_i128;
    let mut v8: i32 = 0_i32;
    let mut v80: i128 = 0_i128;
    let mut v81: i128 = 0_i128;
    let mut v82: i128 = 0_i128;
    let mut v83: i128 = 0_i128;
    let mut v84: i128 = 0_i128;
    let mut v85: i64 = 0_i64;
    let mut v86: i64 = 0_i64;
    let mut v87: i128 = 0_i128;
    let mut v88: i128 = 0_i128;
    let mut v89: i128 = 0_i128;
    let mut v9: i128 = 0_i128;
    let mut v90: i128 = 0_i128;
    let mut v91: i128 = 0_i128;
    let mut v92: i128 = 0_i128;
    let mut v93: i128 = 0_i128;
    let mut v94: i64 = 0_i64;
    let mut v95: i128 = 0_i128;
    let mut v96: i64 = 0_i64;
    let mut v97: u64 = 0_u64;
    let mut v98: i128 = 0_i128;
    let mut v99: i64 = 0_i64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Lab127ae19,
        Lab127aea0,
        Lab127ae80,
        Lab127aeb1,
        Lab127ae8c,
        Lab127aebe,
        Lab127ae192,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                v2 = ((v1 as i64) as i128);
                v3 = a1;
                // __asm_movss_92(v2);
                // __asm_movss_92(v1);
                v4 = (0_i64 as i128);
                v5 = (0_i64 as i128);
                v6 = 0_i64;
                // __asm_ucomiss(v5, v4);
                if (0_i64 >= 520_i64) {
                    // *(int64_t *)(a1 + 16) = 0;
                    // *(int64_t *)v3 = 0;
                    // *(int64_t *)(v3 + 8) = 4;
                    return 4_i64;
                }
                v8 = (0_i64 as i32);
                v9 = (0_i64 as i128);
                v10 = (0_i64 as i128);
                // __asm_movss_92(__asm_movss(*(int32_t *)(a4 + 108)));
                // __asm_movups_95(v1, v9);
                v11 = (0_i64 as i128);
                v12 = (0_i64 as i128);
                // __asm_movlps(v13, v12);
                // __asm_movups_95(v1, __asm_xorps(v12, v12));
                v14 = (a4.wrapping_add(216_i64));
                v15 = (a4.wrapping_add(208_i64));
                v16 = ((v5 as i64) as i128);
                v17 = 0_i64;
                // function_391930(&v18, (int32_t *)&v10);
                while ((v21 as i64) != 2_i64) {
                    v24 = v17;
                    v25 = ((v16 as i64) as i128);
                    v27 = ((v26 as i64) as i32);
                    v28 = (0_i64 as i128);
                    v16 = ((v25 as i64) as i128);
                    v29 = (0_i64 as i8);
                    if (v13 == 0_i64) {
                        v30 = ((v27 as i64) as u64);
                        v31 = (0_i64 as u64);
                        v16 = ((v25 as i64) as i128);
                        v29 = (0_i64 as i8);
                        if ((v31 as i64) > (v30 as i64)) {
                            v32 = 0_i64;
                            v33 = (0_i64 as i128);
                            v34 = (0_i64 as i128);
                            // __asm_ucomiss(v33, v34);
                            v16 = ((v34 as i64) as i128);
                            v29 = (0_i64 as i8);
                        }
                    }
                    v35 = 0_i64;
                    v37 = 0_i64;
                    // *(int32_t *)(v37 + 232) = (int32_t)v35;
                    // *(char *)(v37 + 236) = v29;
                    v26 = (((v27 as i64).wrapping_add(1_i64)) as i32);
                    v17 = (v24.wrapping_add(1_i64));
                    if (v24 == 15_i64) {
                        v20 = 16_i64;
                        v38 = (0_i64 as i128);
                        v39 = (0_i64 as i128);
                        v40 = (0_i64 as i128);
                        // __asm_movaps_96(__asm_movups(v1));
                        // __asm_movaps_96(v40);
                        // __asm_movaps_96(v39);
                        v19 = (0_i64 as i128);
                        v23 = ((v39 as i64) as i128);
                        { _block = CfgBlock::Lab127ae19; continue; }
                    }
                    // function_391930(&v18, (int32_t *)&v10);
                }
                v20 = 0_i64;
                v41 = (0_i64 as i128);
                if ((a3 as i64) == 0_i64) {
                    v42 = ((v41 as i64) as i128);
                    v43 = (0_i64 as i128);
                } else {
                    if ((a3 as i64) >= 9_i64) {
                        v48 = (({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (a3 as i64).wrapping_rem(_d) } }) as u32);
                        v49 = 0_i64;
                        v50 = (0_i64 as i128);
                        v51 = (0_i64 as i128);
                        v52 = (a2.wrapping_add(116_i64));
                        v53 = v49;
                        v54 = (0_i64 as i128);
                        v55 = (0_i64 as i128);
                        v56 = (0_i64 as i128);
                        v57 = (0_i64 as i128);
                        v58 = (0_i64 as i128);
                        v59 = (0_i64 as i128);
                        v60 = (0_i64 as i128);
                        v61 = (0_i64 as i128);
                        v62 = (0_i64 as i128);
                        v63 = (0_i64 as i128);
                        v64 = (0_i64 as i128);
                        v65 = (0_i64 as i128);
                        v66 = (0_i64 as i128);
                        v67 = (0_i64 as i128);
                        v68 = (0_i64 as i128);
                        v69 = (0_i64 as i128);
                        v70 = (0_i64 as i128);
                        // v53 -= 8;
                        v51 = ((v70 as i64) as i128);
                        v71 = ((v66 as i64) as i128);
                        // v52 += 128;
                        while (v53 != 0_i64) {
                            v54 = (0_i64 as i128);
                            v55 = (0_i64 as i128);
                            v56 = (0_i64 as i128);
                            v57 = (0_i64 as i128);
                            v58 = (0_i64 as i128);
                            v59 = (0_i64 as i128);
                            v60 = (0_i64 as i128);
                            v61 = (0_i64 as i128);
                            v62 = (0_i64 as i128);
                            v63 = (0_i64 as i128);
                            v64 = (0_i64 as i128);
                            v65 = (0_i64 as i128);
                            v66 = (0_i64 as i128);
                            v67 = (0_i64 as i128);
                            v68 = (0_i64 as i128);
                            v69 = (0_i64 as i128);
                            v70 = (0_i64 as i128);
                            // v53 -= 8;
                            v51 = ((v70 as i64) as i128);
                            v71 = ((v66 as i64) as i128);
                            // v52 += 128;
                        }
                        v72 = (0_i64 as i128);
                        v73 = (0_i64 as i128);
                        v74 = (0_i64 as i128);
                        v75 = (0_i64 as i128);
                        v76 = (0_i64 as i128);
                        v77 = (0_i64 as i128);
                        v78 = (0_i64 as i128);
                        v79 = (0_i64 as i128);
                        v80 = (0_i64 as i128);
                        v81 = (0_i64 as i128);
                        v82 = (0_i64 as i128);
                        v83 = (0_i64 as i128);
                        v84 = (0_i64 as i128);
                        v46 = (0_i64 as i128);
                        v47 = ((v69 as i64) as i128);
                        v45 = v49;
                    } else {
                        v46 = (0_i64 as i128);
                        v45 = 0_i64;
                    }
                    v85 = 0_i64;
                    v86 = ((a3 as i64).wrapping_sub(v45));
                    v87 = (0_i64 as i128);
                    v88 = (0_i64 as i128);
                    v89 = (0_i64 as i128);
                    v90 = (0_i64 as i128);
                    // v86--;
                    v91 = (0_i64 as i128);
                    // v85 += 16;
                    while (v86 != 0_i64) {
                        v87 = (0_i64 as i128);
                        v88 = (0_i64 as i128);
                        v89 = (0_i64 as i128);
                        v90 = (0_i64 as i128);
                        // v86--;
                        v91 = (0_i64 as i128);
                        // v85 += 16;
                    }
                    v92 = (0_i64 as i128);
                    v42 = (0_i64 as i128);
                    v43 = ((v92 as i64) as i128);
                    v44 = ((v47 as i64) as i128);
                }
                v93 = ((v44 as i64) as i128);
                v3 = 4_i64;
                // __asm_xorps(v93, v93);
                // __asm_movss(0x7f800000);
                // __asm_movss(0x3c23d70a);
                // __asm_movss(-0x43dc28f6);
                // __asm_movss_92(v43);
                // __asm_movss((int32_t)v6);
                // __asm_ucomiss(v42, v43);
                // *(int64_t *)(a1 + 16) = 0;
                // __asm_movups_95(*(int128_t *)&v3, __asm_movups(0));
                if (v20 < 17_i64) {
                    return 0_i64;
                }
                // free((int64_t *)v94);
                return 0_i64;
                _block = CfgBlock::Lab127ae19;
                continue;
            }
            CfgBlock::Lab127ae19 => {
                v95 = ((v23 as i64) as i128);
                v97 = (v96 as u64);
                // function_391930(&v18, (int32_t *)&v19);
                v98 = (0_i64 as i128);
                if (v13 != 0_i64) {
                    { _block = CfgBlock::Lab127aea0; continue; }
                } else {
                    v102 = (0_i64 as u64);
                    if ((v97 as i64) >= (v102 as i64)) {
                        { _block = CfgBlock::Lab127aea0; continue; }
                    } else {
                        v103 = 0_i64;
                        v104 = (0_i64 as i128);
                        v105 = (0_i64 as i128);
                        // __asm_ucomiss(v104, v105);
                        v101 = ((v105 as i64) as i128);
                        v100 = v20;
                        v99 = 0_i64;
                        if (v20 >= 17_i64) {
                            { _block = CfgBlock::Lab127aeb1; continue; }
                        } else {
                            { _block = CfgBlock::Lab127ae80; continue; }
                        }
                    }
                }
                _block = CfgBlock::Lab127aea0;
                continue;
            }
            CfgBlock::Lab127aea0 => {
                v101 = ((v95 as i64) as i128);
                v100 = v20;
                v99 = 0_i64;
                v106 = ((v95 as i64) as i128);
                if (v20 < 17_i64) {
                    { _block = CfgBlock::Lab127ae80; continue; }
                } else {
                    { _block = CfgBlock::Lab127aeb1; continue; }
                }
                _block = CfgBlock::Lab127ae80;
                continue;
            }
            CfgBlock::Lab127ae80 => {
                v107 = ((v98 as i64) as i128);
                v108 = v100;
                v109 = 0_i64;
                v110 = 0_i64;
                if (v100 == 16_i64) {
                    v112 = 0_i64;
                    // function_1e01d0();
                    v107 = (0_i64 as i128);
                    v108 = v111;
                    v109 = v94;
                    v110 = 0_i64;
                    { _block = CfgBlock::Lab127ae8c; continue; }
                } else {
                    { _block = CfgBlock::Lab127ae8c; continue; }
                }
                _block = CfgBlock::Lab127aeb1;
                continue;
            }
            CfgBlock::Lab127aeb1 => {
                v113 = ((v98 as i64) as i128);
                if (v111 == v20) {
                    v114 = 0_i64;
                    // function_1e01d0();
                    v113 = (0_i64 as i128);
                    { _block = CfgBlock::Lab127aebe; continue; }
                } else {
                    { _block = CfgBlock::Lab127aebe; continue; }
                }
                _block = CfgBlock::Lab127ae8c;
                continue;
            }
            CfgBlock::Lab127ae8c => {
                v115 = v110;
                v116 = 0_i64;
                v117 = 0_i64;
                // *(int32_t *)v117 = (int32_t)v116;
                // *(char *)(v117 + 4) = (char)v99;
                // *v115 = *v115 + 1;
                v118 = ((v101 as i64) as i128);
                { _block = CfgBlock::Lab127ae192; continue; }
                _block = CfgBlock::Lab127aebe;
                continue;
            }
            CfgBlock::Lab127aebe => {
                v119 = 0_i64;
                v120 = 0_i64;
                // *(int32_t *)v120 = (int32_t)v119;
                // *(char *)(v120 + 4) = (char)0;
                // v111++;
                v118 = ((v106 as i64) as i128);
                { _block = CfgBlock::Lab127ae192; continue; }
                _block = CfgBlock::Lab127ae192;
                continue;
            }
            CfgBlock::Lab127ae192 => {
                v96 = ((v97 as i64).wrapping_add(1_i64));
                v23 = ((v118 as i64) as i128);
                { _block = CfgBlock::Lab127ae19; continue; }
                break;
            }
        }
    }
    0_i64
}

// evidence=native-exact | addr=0x120f200 | size=11700B | source=crates/kr-ui/src/layout.rs:6023 | panic_locs=2
// attributed_module=kr_ui::layout | attr_crate=kr-ui | attr_source=crates/kr-ui/src/layout.rs:6023 | confidence=high
pub fn sub_120f200() {
    todo!()
}

#[cfg(test)]
mod layout_lifted_tests {
    use super::*;

    #[test]
    fn test_1277870_sums_indexed_floats() {
        let idxs = [2_u64, 0, 3];
        let vals = [1.5_f32, 100.0, 2.25, 4.0];
        unsafe {
            assert_eq!(sub_1277870(idxs.as_ptr(), idxs.as_ptr(), vals.as_ptr(), vals.len() as u64).to_bits(), (-0.0_f32).to_bits());
            let sum = sub_1277870(idxs.as_ptr(), idxs.as_ptr().add(idxs.len()), vals.as_ptr(), vals.len() as u64);
            assert!((sum - 7.75_f32).abs() < 1e-6);
        }
    }
}
