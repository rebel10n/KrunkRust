// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-ui/src/fonts.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe
// Note: upstream embeds binary/data asset(s) via include_str!/include_bytes!: ../assets/fonts/ChakraPetch-*.ttf, ../assets/fonts/fallback/index.txt

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=native-exact | addr=0x11d1cb0 | size=21952B | source=crates/kr-ui/src/fonts.rs:49 | panic_locs=9
// attributed_module=kr_ui::fonts | attr_crate=kr-ui | attr_source=crates/kr-ui/src/fonts.rs:201 | confidence=high
pub fn sub_11d1cb0() {
    todo!()
}

// evidence=retdec-exact | addr=0x12e2280 | size=744B | source=crates/kr-ui/src/fonts.rs:349
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_12e2280(a1: i64, a2: u64) -> i64 {
    let mut mem: Vec<u8> = Vec::new();
    let mut mem2: Vec<u8> = Vec::new();
    let mut result: i64 = 0_i64;
    let mut result2: i64 = 0_i64;
    let mut result3: i32 = 0_i32;
    let mut result4: u32 = 0_u32;
    let mut v1: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i32 = 0_i32;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i32 = 0_i32;
    let mut v19: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i8 = 0_i8;
    let mut v23: i8 = 0_i8;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Lab12e254c,
        Lab12e23ae,
        Lab12e24c9,
        Lab12e23bc,
        Lab12e250e,
        Lab12e2423,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                v2 = v1;
                v3 = v1;
                if (0_i64 == 0_i64) {
                    return result;
                }
                result2 = 0_i64;
                v4 = 0_i64;
                v5 = (v4.wrapping_add(75_i64));
                if (0_i64 != 0_i64) {
                    return result2;
                }
                // *v5 = 1;
                v6 = (a1.wrapping_add(240_i64));
                // *v6 = *v6 + 1;
                v7 = 0_i64;
                v8 = v7;
                v9 = 0_i64;
                // *v8 = v9;
                if (v9 < 1_i64) {
                    { _block = CfgBlock::Lab12e254c; continue; }
                } else {
                    v16 = v4;
                    v17 = 0_i64;
                    // function_30d440(v17, &g25, &v16);
                    v16 = v4;
                    // function_30d440(v17, &g26, &v16);
                    v13 = 0_i64;
                    if ((v12 as i64) != 0_i64) {
                        // free((int64_t *)v3);
                    }
                    if ((v12 as i64) != 0_i64) {
                        // free((int64_t *)v3);
                    }
                    v14 = (v7.wrapping_add(16_i64));
                    v15 = v14;
                    v18 = (0_i64 as i32);
                    // *v15 = v18 == 0 ? 1 : v18;
                    if ((v18 as i64) != 0_i64) {
                        // function_220730(v14);
                        v10 = v14;
                        v11 = v14;
                        if (0_i64 == 0_i64) {
                            { _block = CfgBlock::Lab12e23ae; continue; }
                        } else {
                            { _block = CfgBlock::Lab12e24c9; continue; }
                        }
                    } else {
                        if (0_i64 != 0_i64) {
                            { _block = CfgBlock::Lab12e24c9; continue; }
                        } else {
                            { _block = CfgBlock::Lab12e23ae; continue; }
                        }
                    }
                }
                _block = CfgBlock::Lab12e254c;
                continue;
            }
            CfgBlock::Lab12e254c => {
                panic!("allocation failed");
                panic!("allocation failed");
                _block = CfgBlock::Lab12e23ae;
                continue;
            }
            CfgBlock::Lab12e23ae => {
                v22 = (0_i64 as i8);
                v23 = ((v22 as i64) as i8);
                v24 = 0_i64;
                v25 = v10;
                if ((v22 as i64) != 0_i64) {
                    v12 = (v14 as i32);
                    panic!("runtime panic");
                    { _block = CfgBlock::Lab12e250e; continue; }
                } else {
                    { _block = CfgBlock::Lab12e23bc; continue; }
                }
                _block = CfgBlock::Lab12e24c9;
                continue;
            }
            CfgBlock::Lab12e24c9 => {
                v23 = (0_i64 as i8);
                v24 = 0_i64;
                v25 = v11;
                if (0_i64 == 0_i64) {
                    { _block = CfgBlock::Lab12e23bc; continue; }
                } else {
                    v12 = (v14 as i32);
                    panic!("runtime panic");
                    { _block = CfgBlock::Lab12e250e; continue; }
                }
                _block = CfgBlock::Lab12e23bc;
                continue;
            }
            CfgBlock::Lab12e23bc => {
                v26 = (v23 as i64);
                if (0_i64 >= 0_i64) {
                    mem = vec![0u8; (0_i64 as usize).min(65536)];
                    if mem.is_empty() {
                        v30 = 0_i64;
                        panic!("allocation failed");
                    }
                    // memcpy: memcpy(mem, (int64_t *)v13, (int32_t)&g29);
                    v29 = (mem.len() as i64);
                    v27 = 0_i64;
                    v28 = 0_i64;
                    { _block = CfgBlock::Lab12e2423; continue; }
                } else {
                    panic!("capacity overflow");
                    mem2 = vec![0u8; (7_i64 as usize).min(65536)];
                    v19 = v26;
                    v20 = 0_i64;
                    v21 = 7_i64;
                    if mem2.is_empty() {
                        { _block = CfgBlock::Lab12e254c; continue; }
                    } else {
                        v29 = (mem2.len() as i64);
                        // *(int32_t *)(v29 + 3) = 0x676e6973;
                        // *(int32_t *)mem2 = 0x7373696d;
                        v27 = 7_i64;
                        v28 = 1_i64;
                        { _block = CfgBlock::Lab12e2423; continue; }
                    }
                }
                _block = CfgBlock::Lab12e250e;
                continue;
            }
            CfgBlock::Lab12e250e => {
                result3 = (0_i64 as i32);
                v31 = 0_i64;
                // *v8 = v31;
                if (v31 != 0_i64) {
                    return (result3 as i64);
                }
                return 0_i64;
                _block = CfgBlock::Lab12e2423;
                continue;
            }
            CfgBlock::Lab12e2423 => {
                v32 = (v7.wrapping_add(40_i64));
                v33 = 0_i64;
                v34 = (v7.wrapping_add(24_i64));
                if (v33 == 0_i64) {
                    // function_1df590(v34);
                }
                v35 = 0_i64;
                // *(int64_t *)v35 = a2;
                // *(int64_t *)(v35 + 8) = v28;
                // *(int64_t *)(v35 + 16) = v27;
                // *(int64_t *)(v35 + 24) = v29;
                // *(int64_t *)(v35 + 32) = v27;
                // *v32 = v33 + 1;
                if (v24 == 0_i64) {
                    if (0_i64 != 0_i64) {
                        if (0_i64 == 0_i64) {
                            // *(char *)(v7 + 20) = 1;
                        }
                    }
                }
                result4 = (0_i64 as u32);
                // *v15 = 0;
                if ((result4 as i64) != 2_i64) {
                    v36 = 0_i64;
                    // *v8 = v36;
                    if (v36 != 0_i64) {
                        return (result4 as i64);
                    }
                    return 0_i64;
                }
                { _block = CfgBlock::Lab12e250e; continue; }
                break;
            }
        }
    }
    0_i64
}

// evidence=retdec-exact | addr=0x12ecd10 | size=464B | source=crates/kr-ui/src/fonts.rs:542
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_12ecd10(a1: i64, a2: i64) -> i64 {
    let mut result: i32 = 0_i32;
    let mut result2: u32 = 0_u32;
    let mut v1: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i128 = 0_i128;
    let mut v13: i128 = 0_i128;
    let mut v14: i128 = 0_i128;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i128 = 0_i128;
    let mut v2: i64 = 0_i64;
    let mut v20: i128 = 0_i128;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i32 = 0_i32;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i128 = 0_i128;
    let mut v9: i64 = 0_i64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Lab12ecd50,
        Lab12ece3c,
        Lab12ece5f,
        Lab12ecd5e,
        Lab12ece8d,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                v1 = a2;
                v2 = (a1.wrapping_add(16_i64));
                v3 = v2;
                v4 = (0_i64 as i32);
                // *v3 = v4 == 0 ? 1 : v4;
                if ((v4 as i64) != 0_i64) {
                    // function_220730(v2, v1);
                    if (0_i64 == 0_i64) {
                        { _block = CfgBlock::Lab12ecd50; continue; }
                    } else {
                        { _block = CfgBlock::Lab12ece3c; continue; }
                    }
                } else {
                    if (0_i64 != 0_i64) {
                        { _block = CfgBlock::Lab12ece3c; continue; }
                    } else {
                        { _block = CfgBlock::Lab12ecd50; continue; }
                    }
                }
                _block = CfgBlock::Lab12ecd50;
                continue;
            }
            CfgBlock::Lab12ecd50 => {
                v5 = 0_i64;
                if (0_i64 != 0_i64) {
                    { _block = CfgBlock::Lab12ece5f; continue; }
                } else {
                    { _block = CfgBlock::Lab12ecd5e; continue; }
                }
                _block = CfgBlock::Lab12ece3c;
                continue;
            }
            CfgBlock::Lab12ece3c => {
                v7 = 0_i64;
                v5 = 0_i64;
                if (0_i64 == 0_i64) {
                    { _block = CfgBlock::Lab12ecd5e; continue; }
                } else {
                    { _block = CfgBlock::Lab12ece5f; continue; }
                }
                _block = CfgBlock::Lab12ece5f;
                continue;
            }
            CfgBlock::Lab12ece5f => {
                v8 = (v2 as i128);
                panic!("runtime panic");
                v9 = 0_i64;
                { _block = CfgBlock::Lab12ece8d; continue; }
                _block = CfgBlock::Lab12ecd5e;
                continue;
            }
            CfgBlock::Lab12ecd5e => {
                v12 = (0_i64 as i128);
                v13 = (0_i64 as i128);
                // __asm_movups_92(v14, __asm_movups(*(int128_t *)((int64_t)v12 + 16)));
                // __asm_movups_92(v14, v13);
                v15 = (a1.wrapping_add(40_i64));
                v16 = 0_i64;
                v17 = (a1.wrapping_add(24_i64));
                if (v16 == 0_i64) {
                    // function_1e2290(v17);
                }
                v18 = 0_i64;
                // *(int64_t *)v18 = 0;
                // *(char *)(v18 + 16) = *(char *)(a1 + 8);
                v19 = (0_i64 as i128);
                v20 = (0_i64 as i128);
                // __asm_movups_92(*(int128_t *)(v18 + 17), v19);
                // __asm_movups_92(*(int128_t *)(v18 + 33), v20);
                // *v15 = v16 + 1;
                if (v5 == 0_i64) {
                    if (0_i64 != 0_i64) {
                        if (0_i64 == 0_i64) {
                            // *(char *)(a1 + 20) = 1;
                        }
                    }
                }
                result2 = (0_i64 as u32);
                // *v3 = 0;
                v9 = a1;
                if ((result2 as i64) != 2_i64) {
                    v21 = a1;
                    v22 = 0_i64;
                    // *v21 = v22;
                    if (v22 == 0_i64) {
                        return 0_i64;
                    }
                    return (result2 as i64);
                }
                { _block = CfgBlock::Lab12ece8d; continue; }
                _block = CfgBlock::Lab12ece8d;
                continue;
            }
            CfgBlock::Lab12ece8d => {
                // syscall(SYS_getegid32);
                v10 = v9;
                v11 = 0_i64;
                // *v10 = v11;
                if (v11 != 0_i64) {
                    return (result as i64);
                }
                return 0_i64;
                break;
            }
        }
    }
    0_i64
}

// evidence=retdec-exact | addr=0x12e42b0 | size=487B | source=crates/kr-ui/src/fonts.rs:552
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_12e42b0(a1: i64, a2: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut result2: u32 = 0_u32;
    let mut v1: i64 = 0_i64;
    let mut v10: i128 = 0_i128;
    let mut v11: i128 = 0_i128;
    let mut v12: i128 = 0_i128;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i128 = 0_i128;
    let mut v18: i128 = 0_i128;
    let mut v19: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i32 = 0_i32;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i128 = 0_i128;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Lab12e42eb,
        Lab12e43ef,
        Lab12e4413,
        Lab12e42fa,
        Lab12e4441,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                v1 = a2;
                v2 = (a1.wrapping_add(16_i64));
                v3 = v2;
                v4 = (0_i64 as i32);
                // *v3 = v4 == 0 ? 1 : v4;
                if ((v4 as i64) != 0_i64) {
                    // function_220730(v2);
                    v5 = v1;
                    if (0_i64 == 0_i64) {
                        { _block = CfgBlock::Lab12e42eb; continue; }
                    } else {
                        { _block = CfgBlock::Lab12e43ef; continue; }
                    }
                } else {
                    if (0_i64 != 0_i64) {
                        v5 = v1;
                        { _block = CfgBlock::Lab12e43ef; continue; }
                    } else {
                        { _block = CfgBlock::Lab12e42eb; continue; }
                    }
                }
                _block = CfgBlock::Lab12e42eb;
                continue;
            }
            CfgBlock::Lab12e42eb => {
                v6 = 0_i64;
                if (0_i64 != 0_i64) {
                    { _block = CfgBlock::Lab12e4413; continue; }
                } else {
                    { _block = CfgBlock::Lab12e42fa; continue; }
                }
                _block = CfgBlock::Lab12e43ef;
                continue;
            }
            CfgBlock::Lab12e43ef => {
                v1 = v5;
                v6 = 0_i64;
                if (0_i64 == 0_i64) {
                    { _block = CfgBlock::Lab12e42fa; continue; }
                } else {
                    { _block = CfgBlock::Lab12e4413; continue; }
                }
                _block = CfgBlock::Lab12e4413;
                continue;
            }
            CfgBlock::Lab12e4413 => {
                v7 = (v2 as i128);
                panic!("runtime panic");
                v8 = 0_i64;
                { _block = CfgBlock::Lab12e4441; continue; }
                _block = CfgBlock::Lab12e42fa;
                continue;
            }
            CfgBlock::Lab12e42fa => {
                v10 = (0_i64 as i128);
                v11 = (0_i64 as i128);
                // __asm_movups(v12, __asm_movups_96(*(int128_t *)((int64_t)v10 + 16)));
                // __asm_movups(v12, v11);
                v13 = (a1.wrapping_add(40_i64));
                v14 = 0_i64;
                v15 = (a1.wrapping_add(24_i64));
                if (v14 == 0_i64) {
                    // function_1e2290(v15);
                }
                v16 = 0_i64;
                // *(int64_t *)v16 = 1;
                // *(int64_t *)(v16 + 8) = *(int64_t *)(a1 + 8);
                // *(char *)(v16 + 16) = *(char *)v2;
                v17 = (0_i64 as i128);
                v18 = (0_i64 as i128);
                // __asm_movups(*(int128_t *)(v16 + 17), v17);
                // __asm_movups(*(int128_t *)(v16 + 33), v18);
                // *v13 = v14 + 1;
                if (v6 == 0_i64) {
                    if (0_i64 != 0_i64) {
                        if (0_i64 == 0_i64) {
                            // *(char *)(a1 + 20) = 1;
                        }
                    }
                }
                result2 = (0_i64 as u32);
                // *v3 = 0;
                v8 = a1;
                if ((result2 as i64) != 2_i64) {
                    v19 = (a1.wrapping_sub(1_i64));
                    // *(int64_t *)a1 = v19;
                    if (v19 != 0_i64) {
                        return (result2 as i64);
                    }
                    return 0_i64;
                }
                { _block = CfgBlock::Lab12e4441; continue; }
                _block = CfgBlock::Lab12e4441;
                continue;
            }
            CfgBlock::Lab12e4441 => {
                // syscall(SYS_getegid32);
                v9 = (v8.wrapping_sub(1_i64));
                // *(int64_t *)a1 = v9;
                if (v9 == 0_i64) {
                    return 0_i64;
                }
                return result;
                break;
            }
        }
    }
    0_i64
}
