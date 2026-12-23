// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-ui/src/atom.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=retdec-exact | addr=0x10bcfe0 | size=917B | source=crates/kr-ui/src/atom.rs:28
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_10bcfe0(a1: i64, a2: i64) -> i64 {
    let mut mem: Vec<u8> = Vec::new();
    let mut result: i64 = 0_i64;
    let mut result2: i64 = 0_i64;
    let mut result3: i64 = 0_i64;
    let mut size: i32 = 0_i32;
    let mut v1: i64 = 0_i64;
    let mut v10: i32 = 0_i32;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i32 = 0_i32;
    let mut v20: i32 = 0_i32;
    let mut v21: i32 = 0_i32;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i32 = 0_i32;
    let mut v3: u32 = 0_u32;
    let mut v4: u32 = 0_u32;
    let mut v5: i64 = 0_i64;
    let mut v6: i32 = 0_i32;
    let mut v7: i64 = 0_i64;
    let mut v8: i32 = 0_i32;
    let mut v9: i32 = 0_i32;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Lab10bd022,
        Lab10bd23b,
        Lab10bd256,
        Lab10bd031,
        Lab10bd2a9,
        Lab10bd09b,
        Lab10bd0b0,
        Lab10bd2c3,
        Lab10bd2e2,
        Lab10bd0c3,
        Lab10bd0d4,
        Lab10bd2fc,
        Lab10bd32e,
        Lab10bd105,
        Lab10bd17f,
        Lab10bd191,
        Lab10bd124,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                v1 = a1;
                if (0_i64 != 0_i64) {
                    // function_1dc991();
                    v3 = (0_i64 as u32);
                    v2 = ((v3 as i64) as i32);
                    if ((v3 as i64) < 1073741822_i64) {
                        { _block = CfgBlock::Lab10bd022; continue; }
                    } else {
                        { _block = CfgBlock::Lab10bd23b; continue; }
                    }
                } else {
                    v4 = (0_i64 as u32);
                    v2 = ((v4 as i64) as i32);
                    if ((v4 as i64) < 1073741822_i64) {
                        { _block = CfgBlock::Lab10bd022; continue; }
                    } else {
                        { _block = CfgBlock::Lab10bd23b; continue; }
                    }
                }
                _block = CfgBlock::Lab10bd022;
                continue;
            }
            CfgBlock::Lab10bd022 => {
                // *(int32_t *)&g431 = v2 + 1;
                if (0_i64 != 0_i64) {
                    { _block = CfgBlock::Lab10bd256; continue; }
                } else {
                    { _block = CfgBlock::Lab10bd031; continue; }
                }
                _block = CfgBlock::Lab10bd23b;
                continue;
            }
            CfgBlock::Lab10bd23b => {
                // function_220380(&g431);
                if (0_i64 == 0_i64) {
                    { _block = CfgBlock::Lab10bd031; continue; }
                } else {
                    { _block = CfgBlock::Lab10bd256; continue; }
                }
                _block = CfgBlock::Lab10bd256;
                continue;
            }
            CfgBlock::Lab10bd256 => {
                v5 = 0_i64;
                panic!("runtime panic");
                // function_224bc0(&g431, 43);
                if (0_i64 == 0_i64) {
                    v6 = (0_i64 as i32);
                    { _block = CfgBlock::Lab10bd09b; continue; }
                } else {
                    { _block = CfgBlock::Lab10bd2a9; continue; }
                }
                _block = CfgBlock::Lab10bd031;
                continue;
            }
            CfgBlock::Lab10bd031 => {
                v7 = 0_i64;
                if (v7 != 0_i64) {
                    // *(int32_t *)&g431 = *(int32_t *)&g431 - 1;
                    return 0_i64;
                }
                v8 = (0_i64 as i32);
                // *(int32_t *)&g431 = v8;
                v6 = ((v8 as i64) as i32);
                if (0_i64 != 0_i64) {
                    { _block = CfgBlock::Lab10bd2a9; continue; }
                } else {
                    { _block = CfgBlock::Lab10bd09b; continue; }
                }
                _block = CfgBlock::Lab10bd2a9;
                continue;
            }
            CfgBlock::Lab10bd2a9 => {
                // function_1dc991();
                v9 = (0_i64 as i32);
                // *(int32_t *)&g431 = v9 == 0 ? 0x3fffffff : v9;
                if ((v9 as i64) == 0_i64) {
                    { _block = CfgBlock::Lab10bd0b0; continue; }
                } else {
                    { _block = CfgBlock::Lab10bd2c3; continue; }
                }
                _block = CfgBlock::Lab10bd09b;
                continue;
            }
            CfgBlock::Lab10bd09b => {
                v10 = ((v6 as i64) as i32);
                // *(int32_t *)&g431 = v10 == 0 ? 0x3fffffff : v10;
                if ((v10 as i64) != 0_i64) {
                    { _block = CfgBlock::Lab10bd2c3; continue; }
                } else {
                    { _block = CfgBlock::Lab10bd0b0; continue; }
                }
                _block = CfgBlock::Lab10bd0b0;
                continue;
            }
            CfgBlock::Lab10bd0b0 => {
                if (0_i64 != 0_i64) {
                    { _block = CfgBlock::Lab10bd2e2; continue; }
                } else {
                    { _block = CfgBlock::Lab10bd0c3; continue; }
                }
                _block = CfgBlock::Lab10bd2c3;
                continue;
            }
            CfgBlock::Lab10bd2c3 => {
                // function_225110(&g431);
                if (0_i64 == 0_i64) {
                    { _block = CfgBlock::Lab10bd0c3; continue; }
                } else {
                    { _block = CfgBlock::Lab10bd2e2; continue; }
                }
                _block = CfgBlock::Lab10bd2e2;
                continue;
            }
            CfgBlock::Lab10bd2e2 => {
                v11 = 0_i64;
                if (0_i64 == 0_i64) {
                    { _block = CfgBlock::Lab10bd0d4; continue; }
                } else {
                    { _block = CfgBlock::Lab10bd2fc; continue; }
                }
                _block = CfgBlock::Lab10bd0c3;
                continue;
            }
            CfgBlock::Lab10bd0c3 => {
                v11 = 0_i64;
                if (0_i64 != 0_i64) {
                    { _block = CfgBlock::Lab10bd2fc; continue; }
                } else {
                    { _block = CfgBlock::Lab10bd0d4; continue; }
                }
                _block = CfgBlock::Lab10bd0d4;
                continue;
            }
            CfgBlock::Lab10bd0d4 => {
                v12 = 0_i64;
                if (v12 == 0_i64) {
                    if (a2 < 0_i64) {
                        panic!("capacity overflow");
                    }
                    if (a2 == 0_i64) {
                        v16 = 0_i64;
                        v13 = 1_i64;
                        result3 = 0_i64;
                        v14 = 1_i64;
                        if (0_i64 == 0_i64) {
                            { _block = CfgBlock::Lab10bd17f; continue; }
                        } else {
                            { _block = CfgBlock::Lab10bd191; continue; }
                        }
                    } else {
                        size = (a2 as i32);
                        mem = vec![0u8; ((size as i64) as usize).min(65536)];
                        if mem.is_empty() {
                            panic!("allocation failed");
                        }
                        v17 = (mem.len() as i64);
                        // memcpy: memcpy(mem, a1, size);
                        v16 = 0_i64;
                        v13 = v17;
                        result3 = 0_i64;
                        v14 = v17;
                        if (0_i64 != 0_i64) {
                            { _block = CfgBlock::Lab10bd191; continue; }
                        } else {
                            { _block = CfgBlock::Lab10bd17f; continue; }
                        }
                    }
                } else {
                    v18 = 0_i64;
                    result = v18;
                    if (v11 != 0_i64) {
                        { _block = CfgBlock::Lab10bd105; continue; }
                    } else {
                        result = v18;
                        v15 = v18;
                        if (0_i64 != 0_i64) {
                            { _block = CfgBlock::Lab10bd32e; continue; }
                        } else {
                            { _block = CfgBlock::Lab10bd105; continue; }
                        }
                    }
                }
                _block = CfgBlock::Lab10bd2fc;
                continue;
            }
            CfgBlock::Lab10bd2fc => {
                v5 = 0_i64;
                panic!("runtime panic");
                v15 = v19;
                { _block = CfgBlock::Lab10bd32e; continue; }
                _block = CfgBlock::Lab10bd32e;
                continue;
            }
            CfgBlock::Lab10bd32e => {
                result = v15;
                if (0_i64 == 0_i64) {
                    // g432 = 1;
                    result = v15;
                }
                { _block = CfgBlock::Lab10bd105; continue; }
                _block = CfgBlock::Lab10bd105;
                continue;
            }
            CfgBlock::Lab10bd105 => {
                v20 = (0_i64 as i32);
                // *(int32_t *)&g431 = v20;
                result2 = result;
                v21 = ((v20 as i64) as i32);
                if ((v20 as i64) < 1073741824_i64) {
                    return result;
                }
                { _block = CfgBlock::Lab10bd124; continue; }
                _block = CfgBlock::Lab10bd17f;
                continue;
            }
            CfgBlock::Lab10bd17f => {
                // function_16f4262(&g433);
                result3 = v16;
                v14 = v13;
                { _block = CfgBlock::Lab10bd191; continue; }
                _block = CfgBlock::Lab10bd191;
                continue;
            }
            CfgBlock::Lab10bd191 => {
                v22 = 0_i64;
                // *(int64_t *)v22 = v14;
                // *(int64_t *)(v22 + 8) = a2;
                // g435 = result3 + 1;
                // function_10bdc30(&g436, v14, a2, result3);
                if (v11 == 0_i64) {
                    v23 = 0_i64;
                    if (0_i64 != 0_i64) {
                        if (0_i64 == 0_i64) {
                            // g432 = 1;
                        }
                    }
                }
                v24 = (0_i64 as i32);
                // *(int32_t *)&g431 = v24;
                result2 = result3;
                v21 = ((v24 as i64) as i32);
                if ((v24 as i64) < 1073741824_i64) {
                    return result3;
                }
                { _block = CfgBlock::Lab10bd124; continue; }
                _block = CfgBlock::Lab10bd124;
                continue;
            }
            CfgBlock::Lab10bd124 => {
                // function_224bc0(&g431, v21);
                return result2;
                break;
            }
        }
    }
    0_i64
}

// evidence=retdec-exact | addr=0x10c1e20 | size=274B | source=crates/kr-ui/src/atom.rs:45
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_10c1e20(a1: i64, a2: i64) -> i64 {
    let mut v1: i32 = 0_i32;
    let mut v2: u32 = 0_u32;
    let mut v3: u32 = 0_u32;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Lab10c1e4c,
        Lab10c1eb6,
        Lab10c1ee0,
        Lab10c1e5b,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                if (0_i64 != 0_i64) {
                    // function_1dc991();
                    v2 = (0_i64 as u32);
                    v1 = ((v2 as i64) as i32);
                    if ((v2 as i64) < 1073741822_i64) {
                        { _block = CfgBlock::Lab10c1e4c; continue; }
                    } else {
                        { _block = CfgBlock::Lab10c1eb6; continue; }
                    }
                } else {
                    v3 = (0_i64 as u32);
                    v1 = ((v3 as i64) as i32);
                    if ((v3 as i64) < 1073741822_i64) {
                        { _block = CfgBlock::Lab10c1e4c; continue; }
                    } else {
                        { _block = CfgBlock::Lab10c1eb6; continue; }
                    }
                }
                _block = CfgBlock::Lab10c1e4c;
                continue;
            }
            CfgBlock::Lab10c1e4c => {
                // *(int32_t *)&g431 = v1 + 1;
                if (0_i64 != 0_i64) {
                    { _block = CfgBlock::Lab10c1ee0; continue; }
                } else {
                    { _block = CfgBlock::Lab10c1e5b; continue; }
                }
                _block = CfgBlock::Lab10c1eb6;
                continue;
            }
            CfgBlock::Lab10c1eb6 => {
                // function_220380(&g431);
                if (0_i64 == 0_i64) {
                    { _block = CfgBlock::Lab10c1e5b; continue; }
                } else {
                    { _block = CfgBlock::Lab10c1ee0; continue; }
                }
                _block = CfgBlock::Lab10c1ee0;
                continue;
            }
            CfgBlock::Lab10c1ee0 => {
                v4 = 0_i64;
                panic!("runtime panic");
                // function_224bc0(&g431, 43);
                return 0_i64;
                _block = CfgBlock::Lab10c1e5b;
                continue;
            }
            CfgBlock::Lab10c1e5b => {
                v6 = 0_i64;
                // *(int32_t *)&g431 = *(int32_t *)&g431 - 1;
                return 0_i64;
                break;
            }
        }
    }
    0_i64
}

// evidence=retdec-exact | addr=0x10c1d00 | size=283B | source=crates/kr-ui/src/atom.rs:49
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_10c1d00(a1: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i32 = 0_i32;
    let mut v10: i64 = 0_i64;
    let mut v11: u64 = 0_u64;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: u32 = 0_u32;
    let mut v6: u32 = 0_u32;
    let mut v7: u32 = 0_u32;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Lab10c1d2b,
        Lab10c1d95,
        Lab10c1d36,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                if (0_i64 != 0_i64) {
                    // function_1dc991();
                    v4 = 0_i64;
                    v5 = (0_i64 as u32);
                    v1 = ((v5 as i64) as i32);
                    v2 = v4;
                    v3 = v4;
                    if ((v5 as i64) < 1073741822_i64) {
                        { _block = CfgBlock::Lab10c1d2b; continue; }
                    } else {
                        { _block = CfgBlock::Lab10c1d95; continue; }
                    }
                } else {
                    v6 = (0_i64 as u32);
                    v1 = ((v6 as i64) as i32);
                    v2 = a1;
                    v3 = a1;
                    if ((v6 as i64) < 1073741822_i64) {
                        { _block = CfgBlock::Lab10c1d2b; continue; }
                    } else {
                        { _block = CfgBlock::Lab10c1d95; continue; }
                    }
                }
                _block = CfgBlock::Lab10c1d2b;
                continue;
            }
            CfgBlock::Lab10c1d2b => {
                v7 = (((v1 as i64).wrapping_add(1_i64)) as u32);
                // *(int32_t *)&g431 = v7;
                v8 = (v7 as i64);
                v9 = v2;
                if (0_i64 != 0_i64) {
                    v10 = 0_i64;
                    panic!("runtime panic");
                    // function_224bc0(&g431, 43);
                    return result;
                }
                { _block = CfgBlock::Lab10c1d36; continue; }
                _block = CfgBlock::Lab10c1d95;
                continue;
            }
            CfgBlock::Lab10c1d95 => {
                // function_220380(&g431);
                v9 = 0_i64;
                if (0_i64 != 0_i64) {
                    v10 = 0_i64;
                    panic!("runtime panic");
                    // function_224bc0(&g431, 43);
                    return result;
                }
                { _block = CfgBlock::Lab10c1d36; continue; }
                _block = CfgBlock::Lab10c1d36;
                continue;
            }
            CfgBlock::Lab10c1d36 => {
                v11 = (0_i64 as u64);
                if (0_i64 <= (v11 as i64)) {
                    panic!("index out of bounds");
                }
                // *(int32_t *)&g431 = *(int32_t *)&g431 - 1;
                return 0_i64;
                break;
            }
        }
    }
    0_i64
}

// split-locals | addr=0x11d9b30 | source=crates/kr-ui/src/atom.rs:? | blocks=204 | chunks=6
#[allow(dead_code)]
struct Locals11D9B30 {
    a1: i64,
    a2: u32,
    a3: f32,
    a4: f32,
    a5: f32,
    a6: f32,
    i: u32,
    j: u64,
    ptr: i64,
    v10: i64,
    v100: f32,
    v101: u32,
    v102: i64,
    v103: u64,
    v104: i64,
    v105: i64,
    v106: i64,
    v108: u64,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: i64,
    v12: i64,
    v13: i64,
    v14: f32,
    v15: f32,
    v16: i32,
    v17: i128,
    v18: i128,
    v19: i64,
    v20: i8,
    v21: u8,
    v22: u32,
    v23: i32,
    v25: u64,
    v26: u64,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: u64,
    v31: u64,
    v32: i64,
    v33: u32,
    v34: u64,
    v35: i8,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: u64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i32,
    v44: u64,
    v45: i64,
    v46: i64,
    v47: u64,
    v48: i32,
    v49: i64,
    v50: i64,
    v51: i64,
    v52: bool,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: u32,
    v60: i64,
    v61: i128,
    v62: i128,
    v63: i64,
    v64: i64,
    v65: i128,
    v66: i128,
    v67: i128,
    v68: i128,
    v69: i128,
    v7: u64,
    v70: i128,
    v71: i32,
    v72: u64,
    v73: u64,
    v74: i64,
    v75: i64,
    v77: i64,
    v78: u32,
    v79: i8,
    v8: u64,
    v80: f32,
    v81: u64,
    v82: i64,
    v83: i64,
    v84: u64,
    v85: i64,
    v86: i64,
    v87: i32,
    v88: u64,
    v89: i64,
    v9: i64,
    v90: f64,
    v91: f32,
    v92: f32,
    v94: f32,
    v95: f32,
    v97: f32,
    v98: f32,
    v99: f32,
}

// split-helper 1/6 | addr=0x11d9b30 | source=crates/kr-ui/src/atom.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_11d9b30_part0(l: &mut Locals11D9B30, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v6 = ((l.a2 as i64) as u32);
            l.v7 = (((l.a2 as i64) & 16777215_i64) as u64);
            l.v8 = (0_i64 as u64);
            return Some(if ((l.v8 as i64) <= (l.v7 as i64)) { 1 } else { 3 });
        }
        1 => {
            return Some(66);
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v9 = l.a1;
            l.v10 = 0_i64;
            l.v11 = (2184_i64.wrapping_mul((l.v7 as i64)));
            l.v12 = 0_i64;
            l.v13 = ((2184_i64.wrapping_mul((l.v7 as i64))).wrapping_add(l.v10));
            return Some(if (l.v12 != 0_i64) { 4 } else { 5 });
        }
        4 => {
            l.v14 = (0_i64 as f32);
            l.v15 = (0_i64 as f32);
            return Some(6);
        }
        5 => {
            l.v14 = (0_i64 as f32);
            l.v15 = (0_i64 as f32);
            return Some(6);
        }
        6 => {
            l.v97 = (((l.a5 as i64).wrapping_add(0_i64)) as f32);
            l.v94 = (((l.a6 as i64).wrapping_add(0_i64)) as f32);
            l.v16 = ((((l.v16 as i64) & !0xFF_i64) | (1_i64 & 0xFF_i64)) as i32);
            l.v99 = ((0_i64.wrapping_add((l.a3 as i64))) as f32);
            l.v91 = ((0_i64.wrapping_add((l.a4 as i64))) as f32);
            return Some(if ((0_i64 == (l.v99 as i64)) && ((0_i64 == (0_i64.wrapping_add((l.a4 as i64)))) && (0_i64 == ((l.v97 as i64).wrapping_sub((l.v99 as i64)))))) { 7 } else { 8 });
        }
        7 => {
            l.v17 = (((l.v94 as i64) & 0xFFFF_FFFF_i64) as i128);
            // v17.m128_f32[0] = v94 - v91;
            // v18.m128_i32[0] = *(_DWORD *)(v13 + 1396);
            l.v16 = ((0_i64 & 1_i64) as i32);
            return Some(8);
        }
        8 => {
            l.v19 = 0_i64;
            l.v102 = 0_i64;
            l.v20 = (0_i64 as i8);
            // *(float *)(v13 + 1368) = v99;
            // *(float *)(v13 + 1372) = v91;
            l.v21 = (0_i64 as u8);
            // *(_DWORD *)(v13 + 1376) = __readfsdword(0xFFFFFA80);
            // *(_BYTE *)(v13 + 1384) = v21;
            // *(float *)(v13 + 1380) = a3;
            // *(float *)(v13 + 1388) = a4;
            l.v22 = (0_i64 as u32);
            l.v8 = ((((l.v8 as i64) & !0xFFFF_FFFF_i64) | (0_i64 & 0xFFFF_FFFF_i64)) as u64);
            return Some(if ((l.v22 as i64) == -1_i64) { 9 } else { 10 });
        }
        9 => {
            // __writefsdword(0xFFFFF4B8, v6);
            l.v22 = ((l.v6 as i64) as u32);
            return Some(10);
        }
        10 => {
            return Some(if ((l.v8 as i64) == 2_i64) { 11 } else { 12 });
        }
        11 => {
            // sub_225610(&stru_324EFB8, v8);
            return Some(12);
        }
        12 => {
            // *(_DWORD *)(v13 + 1468) = __readfsdword(0xFFFFF4B4);
            // *(_DWORD *)(v13 + 1472) = v22;
            // *(_DWORD *)(v13 + 1476) = v8;
            // *(float *)(v13 + 1392) = v97 - v99;
            // *(float *)(v13 + 1396) = v94 - v91;
            return Some(if (((l.v16 as i64) != 0_i64) && ((l.v6 as i64) != -1_i64)) { 13 } else { 22 });
        }
        13 => {
            l.v23 = (0_i64 as i32);
            return Some(14);
        }
        14 => {
            return Some(if true { 15 } else { 21 });
        }
        15 => {
            l.v25 = (((l.i as i64) & 16777215_i64) as u64);
            l.v26 = (0_i64 as u64);
            return Some(if ((l.v26 as i64) <= (l.v25 as i64)) { 16 } else { 17 });
        }
        16 => {
            panic!("index out of bounds");
            return Some(17);
        }
        17 => {
            l.v27 = 0_i64;
            return Some(if (0_i64 == (l.v23 as i64)) { 18 } else { 20 });
        }
        18 => {
            return Some(21);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v28 = ((2184_i64.wrapping_mul((l.v25 as i64))).wrapping_add(l.v27));
            // *(_DWORD *)(v28 + 2164) = v23;
            return Some(14);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v8 = (0_i64 as u64);
            return Some(if ((l.v8 as i64) <= (l.v7 as i64)) { 23 } else { 25 });
        }
        23 => {
            return Some(66);
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v29 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 26 } else { 28 });
        }
        26 => {
            // *(_BYTE *)(v11 + v29 + 1384) |= 8u;
            return None;
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v100 = (((l.v99 as i64).wrapping_sub((l.v14 as i64))) as f32);
            l.v92 = (((l.v91 as i64).wrapping_sub((l.v15 as i64))) as f32);
            l.v98 = (((l.v97 as i64).wrapping_sub((l.v14 as i64))) as f32);
            l.v95 = (((l.v94 as i64).wrapping_sub((l.v15 as i64))) as f32);
            return Some(if (l.v102 == 0_i64) { 29 } else { 67 });
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v80 = ((l.v92 as i64) as f32);
            return Some(if (l.v19 == 0_i64) { 31 } else { 33 });
        }
        31 => {
            return None;
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v81 = (0_i64 as u64);
            return Some(34);
        }
        34 => {
            return Some(if true { 35 } else { 65 });
        }
        35 => {
            l.v8 = (0_i64 as u64);
            return Some(if ((l.v8 as i64) <= (l.v7 as i64)) { 36 } else { 38 });
        }
        36 => {
            return Some(65);
        }
        37 => {
            return Some(38);
        }
        38 => {
            l.v82 = 0_i64;
            return Some(if ((l.v81 as i64) < 0_i64) { 39 } else { 63 });
        }
        39 => {
            l.v83 = 0_i64;
            return Some(if (l.v83 != -1_i64) { 40 } else { 59 });
        }
        _ => None,
    }
}

// split-helper 2/6 | addr=0x11d9b30 | source=crates/kr-ui/src/atom.rs:? | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_11d9b30_part1(l: &mut Locals11D9B30, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            l.v84 = ((0_i64 & 16777215_i64) as u64);
            return Some(if ((l.v8 as i64) > (l.v84 as i64)) { 41 } else { 58 });
        }
        41 => {
            l.v85 = (2184_i64.wrapping_mul((l.v84 as i64)));
            return Some(if (0_i64 == 1_i64) { 42 } else { 57 });
        }
        42 => {
            l.v86 = (l.v82.wrapping_add(l.v85));
            return Some(if ((0_i64 == ((((l.v83 as u64) >> 24) & 0xFF) as i64)) && (((l.v6 as i64) != l.v83) && ((0_i64 & 6_i64) == 2_i64))) { 43 } else { 56 });
        }
        43 => {
            l.v87 = (0_i64 as i32);
            return Some(44);
        }
        44 => {
            return Some(if ((l.v87 as i64) != -1_i64) { 45 } else { 55 });
        }
        45 => {
            l.v88 = (((l.v87 as i64) & 16777215_i64) as u64);
            return Some(if ((l.v8 as i64) <= (l.v88 as i64)) { 46 } else { 48 });
        }
        46 => {
            return Some(55);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v89 = (2184_i64.wrapping_mul((l.v88 as i64)));
            return Some(if (0_i64 != (((((l.v87 as i64) as u64) >> 8) & 0xFF) as i64)) { 49 } else { 51 });
        }
        49 => {
            return Some(55);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v52 = (0_i64 != 0_i64);
            l.v87 = (0_i64 as i32);
            return Some(if ((l.v52 as i64) != 0_i64) { 52 } else { 54 });
        }
        52 => {
            // *(_DWORD *)(v86 + 1692) = v6;
            // __writefsdword(0xFFFFF4B4, v6);
            // __writefsbyte(0xFFFFF4BC, 1u);
            // sub_11D9B30(v9, (unsigned int)v83, v100, v80, v98, v95);
            l.v80 = ((l.v92 as i64) as f32);
            return Some(55);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(44);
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
            return Some(if (0_i64 != l.v19) { 60 } else { 62 });
        }
        60 => {
            return Some(34);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return None;
        }
        64 => {
            return Some(34);
        }
        65 => {
            return Some(66);
        }
        66 => {
            panic!("index out of bounds");
            return Some(67);
        }
        67 => {
            l.v103 = ((l.v7 as i64) as u64);
            return Some(if ((l.v20 as i64) != 5_i64) { 68 } else { 84 });
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(if true { 70 } else { 82 });
        }
        70 => {
            l.v31 = (0_i64 as u64);
            return Some(if ((l.v31 as i64) <= (l.v7 as i64)) { 71 } else { 73 });
        }
        71 => {
            return Some(72);
        }
        72 => {
            panic!("index out of bounds");
            return Some(73);
        }
        73 => {
            l.v77 = 0_i64;
            return Some(if ((l.j as i64) >= 0_i64) { 74 } else { 76 });
        }
        74 => {
            return Some(82);
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v78 = (0_i64 as u32);
            l.v34 = (((l.v78 as i64) & 16777215_i64) as u64);
            return Some(if ((l.v31 as i64) <= (l.v34 as i64)) { 77 } else { 79 });
        }
        77 => {
            return Some(78);
        }
        78 => {
            panic!("index out of bounds");
            return Some(79);
        }
        79 => {
            l.v79 = ((0_i64 & 6_i64) as i8);
            // *(_DWORD *)(v77 + 2184 * v34 + 1668) = v6;
            return Some(if ((l.v79 as i64) != 2_i64) { 80 } else { 81 });
        }
        _ => None,
    }
}

// split-helper 3/6 | addr=0x11d9b30 | source=crates/kr-ui/src/atom.rs:? | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_11d9b30_part2(l: &mut Locals11D9B30, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            // __writefsdword(0xFFFFF4B4, v6);
            // __writefsbyte(0xFFFFF4BC, 0);
            // sub_11D9B30(v9, v78, v100, v92, v98, v95);
            return Some(81);
        }
        81 => {
            return Some(69);
        }
        82 => {
            return Some(30);
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v30 = (0_i64 as u64);
            l.v101 = ((l.v6 as i64) as u32);
            l.v104 = l.v9;
            l.v106 = (2184_i64.wrapping_mul((l.v7 as i64)));
            l.v105 = l.v19;
            return Some(85);
        }
        85 => {
            return Some(if true { 86 } else { 108 });
        }
        86 => {
            l.v31 = (0_i64 as u64);
            return Some(if ((l.v31 as i64) <= (l.v7 as i64)) { 87 } else { 89 });
        }
        87 => {
            return Some(72);
        }
        88 => {
            return Some(89);
        }
        89 => {
            l.v32 = 0_i64;
            return Some(if ((l.v30 as i64) >= 0_i64) { 90 } else { 92 });
        }
        90 => {
            return Some(30);
        }
        91 => {
            return Some(92);
        }
        92 => {
            l.v33 = (0_i64 as u32);
            l.v34 = (((l.v33 as i64) & 16777215_i64) as u64);
            return Some(if ((l.v31 as i64) <= (l.v34 as i64)) { 93 } else { 95 });
        }
        93 => {
            return Some(78);
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v35 = ((0_i64 & 6_i64) as i8);
            // *(_DWORD *)(v32 + 2184 * v34 + 1668) = v6;
            return Some(if ((l.v35 as i64) != 2_i64) { 96 } else { 97 });
        }
        96 => {
            // __writefsdword(0xFFFFF4B4, v6);
            // __writefsbyte(0xFFFFF4BC, 0);
            // sub_11D9B30(v9, v33, v100, v92, v98, v95);
            return Some(97);
        }
        97 => {
            l.v108 = ((l.v30 as i64) as u64);
            l.v8 = (0_i64 as u64);
            return Some(if ((l.v8 as i64) <= (l.v7 as i64)) { 98 } else { 100 });
        }
        98 => {
            return Some(66);
        }
        99 => {
            return Some(100);
        }
        100 => {
            l.v36 = 0_i64;
            l.v37 = 0_i64;
            return Some(if (l.v37 != 0_i64) { 101 } else { 103 });
        }
        101 => {
            return Some(108);
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(104);
        }
        104 => {
            l.v30 = (((l.v108 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v108 as i64).wrapping_add(1_i64)) == l.v102) { 105 } else { 107 });
        }
        105 => {
            return Some(30);
        }
        106 => {
            return Some(107);
        }
        107 => {
            return Some(85);
        }
        108 => {
            l.v38 = 0_i64;
            l.v39 = ((4_i64.wrapping_mul(l.v37)) as u64);
            l.v40 = 0_i64;
            return Some(if (l.v40 != 0_i64) { 109 } else { 203 });
        }
        109 => {
            l.v41 = l.v40;
            // memcpy: memcpy(v40, v38, v39);
            l.v109 = 0_i64;
            l.ptr = l.v41;
            l.v42 = l.v41;
            l.v9 = l.v104;
            return Some(110);
        }
        110 => {
            return Some(if true { 111 } else { 202 });
        }
        111 => {
            l.v43 = (0_i64 as i32);
            l.v44 = ((0_i64 & 16777215_i64) as u64);
            l.v31 = (0_i64 as u64);
            return Some(if ((l.v31 as i64) <= (l.v44 as i64)) { 112 } else { 114 });
        }
        112 => {
            return Some(113);
        }
        113 => {
            panic!("index out of bounds");
            return Some(114);
        }
        114 => {
            l.v45 = 0_i64;
            l.v46 = (2184_i64.wrapping_mul((l.v44 as i64)));
            l.v47 = (0_i64 as u64);
            return Some(if (0_i64 != 0_i64) { 115 } else { 119 });
        }
        115 => {
            // sub_1DC991();
            l.v48 = (0_i64 as i32);
            return Some(if (0_i64 > 1073741821_i64) { 116 } else { 118 });
        }
        116 => {
            return Some(130);
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(123);
        }
        119 => {
            l.v48 = (0_i64 as i32);
            return Some(if (0_i64 > 1073741821_i64) { 120 } else { 122 });
        }
        _ => None,
    }
}

// split-helper 4/6 | addr=0x11d9b30 | source=crates/kr-ui/src/atom.rs:? | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_11d9b30_part3(l: &mut Locals11D9B30, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(130);
        }
        121 => {
            return Some(122);
        }
        122 => {
            return Some(123);
        }
        123 => {
            return Some(if ((l.v48 as i64) == 0_i64) { 124 } else { 129 });
        }
        124 => {
            return Some(if (0_i64 != 0_i64) { 125 } else { 127 });
        }
        125 => {
            return Some(132);
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(134);
        }
        128 => {
            return Some(129);
        }
        129 => {
            return Some(130);
        }
        130 => {
            // sub_220380(&dword_3285368);
            return Some(if (0_i64 != 0_i64) { 131 } else { 133 });
        }
        131 => {
            return Some(132);
        }
        132 => {
            // v111[0] = &qword_3285378;
            // v111[1] = &dword_3285368;
            panic!("runtime panic");
            return Some(133);
        }
        133 => {
            return Some(134);
        }
        134 => {
            l.v110 = l.v42;
            return Some(if (0_i64 <= (l.v47 as i64)) { 135 } else { 136 });
        }
        135 => {
            panic!("index out of bounds");
            return Some(136);
        }
        136 => {
            l.v49 = (16_i64.wrapping_mul((l.v47 as i64)));
            l.v50 = 0_i64;
            l.v51 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 137 } else { 141 });
        }
        137 => {
            // sub_224BC0(&dword_3285368);
            l.v52 = (0_i64 != 0_i64);
            l.v9 = l.v104;
            return Some(if (!((l.v52 as i64) != 0_i64)) { 138 } else { 140 });
        }
        138 => {
            return Some(198);
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(145);
        }
        141 => {
            l.v52 = (0_i64 != 0_i64);
            l.v9 = l.v104;
            return Some(if (!((l.v52 as i64) != 0_i64)) { 142 } else { 144 });
        }
        142 => {
            return Some(198);
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(145);
        }
        145 => {
            return Some(if ((0_i64 != 0_i64) && ((0_i64 != 0_i64) && (0_i64 != 0_i64))) { 146 } else { 148 });
        }
        146 => {
            return Some(198);
        }
        147 => {
            return Some(148);
        }
        148 => {
            l.v53 = (l.v46.wrapping_add(l.v45));
            return Some(if (0_i64 == 0_i64) { 149 } else { 151 });
        }
        149 => {
            return Some(198);
        }
        150 => {
            return Some(151);
        }
        151 => {
            l.v54 = 0_i64;
            return Some(if (l.v54 == 4294967295_i64) { 152 } else { 154 });
        }
        152 => {
            return Some(198);
        }
        153 => {
            return Some(154);
        }
        154 => {
            l.v34 = ((l.v54 & 16777215_i64) as u64);
            l.v31 = (0_i64 as u64);
            return Some(if ((l.v31 as i64) <= (l.v34 as i64)) { 155 } else { 157 });
        }
        155 => {
            return Some(78);
        }
        156 => {
            return Some(157);
        }
        157 => {
            l.v55 = (0_i64.wrapping_add((2184_i64.wrapping_mul((l.v34 as i64)))));
            return Some(if (0_i64 != 0_i64) { 158 } else { 162 });
        }
        158 => {
            // sub_1DD903();
            return Some(if (0_i64 != 0_i64) { 159 } else { 161 });
        }
        159 => {
            return Some(198);
        }
        _ => None,
    }
}

// split-helper 5/6 | addr=0x11d9b30 | source=crates/kr-ui/src/atom.rs:? | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_11d9b30_part4(l: &mut Locals11D9B30, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            return Some(166);
        }
        162 => {
            return Some(if (0_i64 != 0_i64) { 163 } else { 165 });
        }
        163 => {
            return Some(198);
        }
        164 => {
            return Some(165);
        }
        165 => {
            return Some(166);
        }
        166 => {
            l.v31 = (0_i64 as u64);
            return Some(if ((l.v31 as i64) <= (l.v44 as i64)) { 167 } else { 169 });
        }
        167 => {
            return Some(113);
        }
        168 => {
            return Some(169);
        }
        169 => {
            l.v56 = 0_i64;
            l.v57 = (l.v56.wrapping_add(l.v46));
            l.v58 = 0_i64;
            return Some(if (l.v58 != 0_i64) { 170 } else { 194 });
        }
        170 => {
            l.v59 = (4_i64.wrapping_mul(l.v58));
            l.v60 = 0_i64;
            l.v61 = (0_i64 as i128);
            l.v62 = (0_i64 as i128);
            return Some(171);
        }
        171 => {
            l.v34 = ((0_i64 & 16777215_i64) as u64);
            return Some(if ((l.v31 as i64) <= (l.v34 as i64)) { 172 } else { 174 });
        }
        172 => {
            return Some(78);
        }
        173 => {
            return Some(174);
        }
        174 => {
            l.v63 = (2184_i64.wrapping_mul((l.v34 as i64)));
            return Some(if (0_i64 == 1_i64) { 175 } else { 178 });
        }
        175 => {
            l.v64 = (l.v56.wrapping_add(l.v63));
            return Some(if (0_i64 == (l.v101 as i64)) { 176 } else { 177 });
        }
        176 => {
            l.v65 = (0_i64 as i128);
            l.v66 = (0_i64 as i128);
            l.v67 = (0_i64 as i128);
            l.v68 = (0_i64 as i128);
            l.v61 = (0_i64 as i128);
            l.v69 = (0_i64 as i128);
            l.v70 = (0_i64 as i128);
            l.v62 = (0_i64 as i128);
            return Some(177);
        }
        177 => {
            return Some(178);
        }
        178 => {
            l.v60 = (l.v60 as i64).wrapping_add(4_i64);
            return Some(if (l.v59 != l.v60) { 171 } else { 179 });
        }
        179 => {
            // *(_BYTE *)(v57 + 1696) = v62.m128_f32[0] >= v61.m128_f32[0];
            return Some(if (0_i64 >= 0_i64) { 180 } else { 181 });
        }
        180 => {
            // *(_BYTE *)(v57 + 1709) = 0;
            // *(_OWORD *)(v57 + 1636) = 0;
            // *(_OWORD *)(v57 + 1648) = 0;
            // *(_OWORD *)(v57 + 1572) = 0;
            // *(_OWORD *)(v57 + 1588) = 0;
            // *(_OWORD *)(v57 + 1604) = 0;
            // *(_OWORD *)(v57 + 1620) = 0;
            // _mm_storel_ps((double *)(v57 + 1636), v61);
            // _mm_storel_ps((double *)(v57 + 1644), _mm_sub_ps(v62, v61));
            // *(float *)(v57 + 1368) = v100 + v61.m128_f32[0];
            // *(float *)(v57 + 1372) = _mm_shuffle_ps(v61, v61, 85).m128_f32[0] + v92;
            // *(float *)(v57 + 1392) = v98 - v100;
            // *(float *)(v57 + 1396) = v95 - v92;
            // *(_DWORD *)(v57 + 1668) = v101;
            return Some(181);
        }
        181 => {
            return Some(if ((l.v43 as i64) == -1_i64) { 182 } else { 184 });
        }
        182 => {
            return Some(198);
        }
        183 => {
            return Some(184);
        }
        184 => {
            return Some(185);
        }
        185 => {
            l.v71 = (0_i64 as i32);
            return Some(186);
        }
        186 => {
            l.v72 = (((l.v43 as i64) & 16777215_i64) as u64);
            l.v73 = (0_i64 as u64);
            return Some(if ((l.v73 as i64) <= (l.v72 as i64)) { 187 } else { 188 });
        }
        187 => {
            panic!("index out of bounds");
            return Some(188);
        }
        188 => {
            l.v74 = 0_i64;
            return Some(if (0_i64 == (l.v71 as i64)) { 189 } else { 191 });
        }
        189 => {
            return Some(192);
        }
        190 => {
            return Some(191);
        }
        191 => {
            l.v75 = ((2184_i64.wrapping_mul((l.v72 as i64))).wrapping_add(l.v74));
            // *(_DWORD *)(v75 + 2164) = v71;
            l.v43 = (0_i64 as i32);
            return Some(if ((l.v43 as i64) != -1_i64) { 186 } else { 192 });
        }
        192 => {
            return Some(198);
        }
        193 => {
            return Some(194);
        }
        194 => {
            // *(_BYTE *)(v57 + 1696) = 0;
            return Some(if ((l.v43 as i64) != -1_i64) { 195 } else { 197 });
        }
        195 => {
            return Some(185);
        }
        196 => {
            return Some(197);
        }
        197 => {
            return Some(198);
        }
        198 => {
            l.v42 = (l.v110.wrapping_add(1_i64));
            return Some(if ((l.v110.wrapping_add(1_i64)) == l.v109) { 199 } else { 201 });
        }
        199 => {
            // free(ptr);
            l.v7 = ((l.v103 as i64) as u64);
            l.v6 = ((l.v101 as i64) as u32);
            l.v11 = l.v106;
            l.v19 = l.v105;
            return Some(104);
        }
        _ => None,
    }
}

// split-helper 6/6 | addr=0x11d9b30 | source=crates/kr-ui/src/atom.rs:? | blocks=200..204
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_11d9b30_part5(l: &mut Locals11D9B30, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            return Some(110);
        }
        202 => {
            return Some(203);
        }
        203 => {
            panic!("allocation failed");
            // sub_11DA600(v90);
            return None;
        }
        _ => None,
    }
}

// evidence=ida-hexrays | addr=0x11d9b30 | size=2768B | source=crates/kr-ui/src/atom.rs:?
// attributed_module=kr_ui::atom | attr_crate=kr-ui | attr_source=crates/kr-ui/src/atom.rs:49 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_11d9b30(mut a1: i64, mut a2: u32, mut a3: f32, mut a4: f32, mut a5: f32, mut a6: f32) {
    let mut l = Locals11D9B30 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        i: 0_u32,
        j: 0_u64,
        ptr: 0_i64,
        v10: 0_i64,
        v100: 0.0_f32,
        v101: 0_u32,
        v102: 0_i64,
        v103: 0_u64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v108: 0_u64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0.0_f32,
        v15: 0.0_f32,
        v16: 0_i32,
        v17: 0_i128,
        v18: 0_i128,
        v19: 0_i64,
        v20: 0_i8,
        v21: 0_u8,
        v22: 0_u32,
        v23: 0_i32,
        v25: 0_u64,
        v26: 0_u64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_u64,
        v31: 0_u64,
        v32: 0_i64,
        v33: 0_u32,
        v34: 0_u64,
        v35: 0_i8,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_u64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i32,
        v44: 0_u64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_u64,
        v48: 0_i32,
        v49: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: false,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_u32,
        v60: 0_i64,
        v61: 0_i128,
        v62: 0_i128,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i128,
        v66: 0_i128,
        v67: 0_i128,
        v68: 0_i128,
        v69: 0_i128,
        v7: 0_u64,
        v70: 0_i128,
        v71: 0_i32,
        v72: 0_u64,
        v73: 0_u64,
        v74: 0_i64,
        v75: 0_i64,
        v77: 0_i64,
        v78: 0_u32,
        v79: 0_i8,
        v8: 0_u64,
        v80: 0.0_f32,
        v81: 0_u64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_u64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i32,
        v88: 0_u64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0.0_f64,
        v91: 0.0_f32,
        v92: 0.0_f32,
        v94: 0.0_f32,
        v95: 0.0_f32,
        v97: 0.0_f32,
        v98: 0.0_f32,
        v99: 0.0_f32,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_11d9b30_part0(&mut l, _pc),
            1 => sub_11d9b30_part1(&mut l, _pc),
            2 => sub_11d9b30_part2(&mut l, _pc),
            3 => sub_11d9b30_part3(&mut l, _pc),
            4 => sub_11d9b30_part4(&mut l, _pc),
            5 => sub_11d9b30_part5(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x1292e90 | source=crates/kr-ui/src/atom.rs:? | blocks=65 | chunks=2
#[allow(dead_code)]
struct Locals1292E90 {
    a1: i64,
    i: i64,
    v1: i64,
    v10: i64,
    v11: i64,
    v13: u64,
    v14: i32,
    v15: i64,
    v16: i64,
    v17: i64,
    v19: i64,
    v2: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v3: i64,
    v4: i64,
    v5: i64,
    v6: u64,
    v7: i64,
    v8: i64,
    v9: i64,
    _ret: i8,
}

// split-helper 1/2 | addr=0x1292e90 | source=crates/kr-ui/src/atom.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1292e90_part0(l: &mut Locals1292E90, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v1 = 0_i64;
            return Some(1);
        }
        1 => {
            l.v2 = 0_i64;
            return Some(2);
        }
        2 => {
            return Some(if true { 3 } else { 12 });
        }
        3 => {
            return Some(if (l.v1 == l.v2) { 4 } else { 6 });
        }
        4 => {
            l._ret = (0_i64 as i8);
            return None;
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v3 = l.v1;
            l.v1 = (l.v1 as i64).wrapping_add(32_i64);
            // *a1 = v1;
            return Some(if ((0_i64.wrapping_sub(12_i64)) <= 2_i64) { 7 } else { 11 });
        }
        7 => {
            l.v4 = 0_i64;
            return Some(if (l.v4 != 0_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(12);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(2);
        }
        12 => {
            l.v5 = 0_i64;
            l.v22 = 0_i64;
            l.v23 = l.a1;
            return Some(13);
        }
        13 => {
            l.v6 = (0_i64 as u64);
            return Some(if ((l.v6 as i64) < 4_i64) { 14 } else { 15 });
        }
        14 => {
            l.v7 = (l.v5.wrapping_add(5_i64));
            return Some(16);
        }
        15 => {
            l.v7 = 0_i64;
            l.v6 = (0_i64 as u64);
            return Some(16);
        }
        16 => {
            l.v24 = (l.v5.wrapping_add(42_i64));
            l.v25 = 0_i64;
            return Some(17);
        }
        17 => {
            return Some(if (l.v7 == l.v25) { 18 } else { 23 });
        }
        18 => {
            l.v5 = l.v24;
            l.a1 = l.v23;
            return Some(if (l.v24 == l.v22) { 19 } else { 21 });
        }
        19 => {
            return Some(1);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(13);
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v9 = 0_i64;
            return Some(if (l.v9 != 0_i64) { 24 } else { 62 });
        }
        24 => {
            l.v10 = 0_i64;
            l.v11 = (40_i64.wrapping_mul(l.v9));
            return Some(25);
        }
        25 => {
            return Some(if true { 26 } else { 61 });
        }
        26 => {
            l.v13 = (0_i64 as u64);
            return Some(if (0_i64 != 0_i64) { 27 } else { 31 });
        }
        27 => {
            // sub_1DC991();
            l.v14 = (0_i64 as i32);
            return Some(if (0_i64 > 1073741821_i64) { 28 } else { 30 });
        }
        28 => {
            return Some(42);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(35);
        }
        31 => {
            l.v14 = (0_i64 as i32);
            return Some(if (0_i64 > 1073741821_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(42);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(if ((l.v14 as i64) == 0_i64) { 36 } else { 41 });
        }
        36 => {
            return Some(if (0_i64 != 0_i64) { 37 } else { 39 });
        }
        37 => {
            return Some(44);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(46);
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0x1292e90 | source=crates/kr-ui/src/atom.rs:? | blocks=40..65
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1292e90_part1(l: &mut Locals1292E90, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(42);
        }
        42 => {
            // sub_220380(&dword_3285368);
            return Some(if (0_i64 != 0_i64) { 43 } else { 45 });
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v19 = 0_i64;
            l.v20 = 0_i64;
            panic!("runtime panic");
            return Some(45);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(if (0_i64 <= (l.v13 as i64)) { 47 } else { 48 });
        }
        47 => {
            panic!("index out of bounds");
            return Some(48);
        }
        48 => {
            l.v15 = (16_i64.wrapping_mul((l.v13 as i64)));
            l.v16 = 0_i64;
            l.v17 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 49 } else { 53 });
        }
        49 => {
            l.v21 = l.v16;
            // sub_224BC0(&dword_3285368);
            l.v16 = l.v21;
            return Some(if (l.v17 != 5_i64) { 50 } else { 52 });
        }
        50 => {
            return Some(25);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(57);
        }
        53 => {
            return Some(if (l.v17 != 5_i64) { 54 } else { 56 });
        }
        54 => {
            return Some(25);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(if (0_i64 == 0_i64) { 58 } else { 60 });
        }
        58 => {
            l._ret = (1_i64 as i8);
            return None;
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(25);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v8 = (0_i64.wrapping_add((32_i64.wrapping_mul(0_i64))));
            l.v19 = 0_i64;
            l.v20 = l.v8;
            l.v7 = (l.v7 as i64).wrapping_add(11_i64);
            return Some(if (0_i64 == 0_i64) { 17 } else { 63 });
        }
        63 => {
            l._ret = (1_i64 as i8);
            return None;
        }
        64 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-hexrays | addr=0x1292e90 | size=620B | source=crates/kr-ui/src/atom.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_1292e90(mut a1: i64) -> i8 {
    let mut l = Locals1292E90 {
        a1,
        i: 0_i64,
        v1: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v13: 0_u64,
        v14: 0_i32,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v19: 0_i64,
        v2: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v3: 0_i64,
        v4: 0_i64,
        v5: 0_i64,
        v6: 0_u64,
        v7: 0_i64,
        v8: 0_i64,
        v9: 0_i64,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_1292e90_part0(&mut l, _pc),
            1 => sub_1292e90_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x1293540 | source=crates/kr-ui/src/atom.rs:? | blocks=68 | chunks=2
#[allow(dead_code)]
struct Locals1293540 {
    a1: i64,
    i: i64,
    v1: i64,
    v10: i64,
    v11: i64,
    v12: i64,
    v14: u64,
    v15: i32,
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
    v4: i64,
    v5: i64,
    v6: i64,
    v7: u64,
    v8: i64,
    v9: i64,
    _ret: i8,
}

// split-helper 1/2 | addr=0x1293540 | source=crates/kr-ui/src/atom.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1293540_part0(l: &mut Locals1293540, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v1 = 0_i64;
            l.v2 = 0_i64;
            return Some(if (0_i64 == l.v2) { 1 } else { 3 });
        }
        1 => {
            l._ret = (0_i64 as i8);
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(if true { 5 } else { 15 });
        }
        5 => {
            l.v4 = l.v1;
            l.v1 = (l.v1 as i64).wrapping_add(32_i64);
            // *a1 = v1;
            return Some(if ((0_i64.wrapping_sub(12_i64)) <= 2_i64) { 6 } else { 10 });
        }
        6 => {
            l.v5 = 0_i64;
            return Some(if (l.v5 != 0_i64) { 7 } else { 9 });
        }
        7 => {
            return Some(15);
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(if (l.v1 == l.v2) { 12 } else { 14 });
        }
        12 => {
            l._ret = (0_i64 as i8);
            return None;
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(4);
        }
        15 => {
            l.v6 = 0_i64;
            l.v22 = 0_i64;
            l.v23 = l.a1;
            return Some(16);
        }
        16 => {
            l.v7 = (0_i64 as u64);
            return Some(if ((l.v7 as i64) < 4_i64) { 17 } else { 18 });
        }
        17 => {
            l.v8 = (l.v6.wrapping_add(5_i64));
            return Some(19);
        }
        18 => {
            l.v8 = 0_i64;
            l.v7 = (0_i64 as u64);
            return Some(19);
        }
        19 => {
            l.v24 = (l.v6.wrapping_add(42_i64));
            l.v25 = 0_i64;
            return Some(20);
        }
        20 => {
            return Some(if (l.v8 == l.v25) { 21 } else { 26 });
        }
        21 => {
            l.v6 = l.v24;
            l.a1 = l.v23;
            return Some(if (l.v24 == l.v22) { 22 } else { 24 });
        }
        22 => {
            l.v2 = 0_i64;
            return Some(11);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(16);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v10 = 0_i64;
            return Some(if (l.v10 != 0_i64) { 27 } else { 65 });
        }
        27 => {
            l.v11 = 0_i64;
            l.v12 = (40_i64.wrapping_mul(l.v10));
            return Some(28);
        }
        28 => {
            return Some(if true { 29 } else { 64 });
        }
        29 => {
            l.v14 = (0_i64 as u64);
            return Some(if (0_i64 != 0_i64) { 30 } else { 34 });
        }
        30 => {
            // sub_1DC991();
            l.v15 = (0_i64 as i32);
            return Some(if (0_i64 > 1073741821_i64) { 31 } else { 33 });
        }
        31 => {
            return Some(45);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(38);
        }
        34 => {
            l.v15 = (0_i64 as i32);
            return Some(if (0_i64 > 1073741821_i64) { 35 } else { 37 });
        }
        35 => {
            return Some(45);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(if ((l.v15 as i64) == 0_i64) { 39 } else { 44 });
        }
        39 => {
            return Some(if (0_i64 != 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0x1293540 | source=crates/kr-ui/src/atom.rs:? | blocks=40..68
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1293540_part1(l: &mut Locals1293540, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(47);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(49);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(45);
        }
        45 => {
            // sub_220380(&dword_3285368);
            return Some(if (0_i64 != 0_i64) { 46 } else { 48 });
        }
        46 => {
            return Some(47);
        }
        47 => {
            l.v19 = 0_i64;
            l.v20 = 0_i64;
            panic!("runtime panic");
            return Some(48);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(if (0_i64 <= (l.v14 as i64)) { 50 } else { 51 });
        }
        50 => {
            panic!("index out of bounds");
            return Some(51);
        }
        51 => {
            l.v16 = (16_i64.wrapping_mul((l.v14 as i64)));
            l.v17 = 0_i64;
            l.v18 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 52 } else { 56 });
        }
        52 => {
            l.v21 = l.v17;
            // sub_224BC0(&dword_3285368);
            l.v17 = l.v21;
            return Some(if (l.v18 != 5_i64) { 53 } else { 55 });
        }
        53 => {
            return Some(28);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(60);
        }
        56 => {
            return Some(if (l.v18 != 5_i64) { 57 } else { 59 });
        }
        57 => {
            return Some(28);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(if (0_i64 == 0_i64) { 61 } else { 63 });
        }
        61 => {
            l._ret = (1_i64 as i8);
            return None;
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(28);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v9 = (0_i64.wrapping_add((32_i64.wrapping_mul(0_i64))));
            l.v19 = 0_i64;
            l.v20 = l.v9;
            l.v8 = (l.v8 as i64).wrapping_add(11_i64);
            return Some(if (0_i64 == 0_i64) { 20 } else { 66 });
        }
        66 => {
            l._ret = (1_i64 as i8);
            return None;
        }
        67 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-hexrays | addr=0x1293540 | size=632B | source=crates/kr-ui/src/atom.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_1293540(mut a1: i64) -> i8 {
    let mut l = Locals1293540 {
        a1,
        i: 0_i64,
        v1: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v14: 0_u64,
        v15: 0_i32,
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
        v4: 0_i64,
        v5: 0_i64,
        v6: 0_i64,
        v7: 0_u64,
        v8: 0_i64,
        v9: 0_i64,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_1293540_part0(&mut l, _pc),
            1 => sub_1293540_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x12e2000 | source=crates/kr-ui/src/atom.rs:49 | blocks=73 | chunks=2
#[allow(dead_code)]
struct Locals12E2000 {
    a1: i64,
    a2: i64,
    a3: i64,
    data: i64,
    data2: i64,
    n: i64,
    result: i64,
    result2: i64,
    result3: i64,
    v1: i64,
    v10: i64,
    v11: i64,
    v12: i64,
    v13: u32,
    v14: u32,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v2: i64,
    v20: i64,
    v21: u32,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v3: i64,
    v4: i64,
    v5: i32,
    v6: i64,
    v7: i64,
    v8: i64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/2 | addr=0x12e2000 | source=crates/kr-ui/src/atom.rs:49 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12e2000_part0(l: &mut Locals12E2000, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v1 = (l.a3.wrapping_add(8_i64));
            return Some(if (0_i64 == l.a3) { 1 } else { 3 });
        }
        1 => {
            l._ret = l.result;
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v2 = (l.a2.wrapping_add(1_i64));
            l.v3 = l.a2;
            l.v4 = l.a3;
            return Some(4);
        }
        4 => {
            return Some(if true { 5 } else { 34 });
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v7 = l.v4;
            l.v4 = (l.v7.wrapping_add(80_i64));
            // *(int64_t *)a3 = v4;
            return Some(if (0_i64 < 0_i64) { 7 } else { 9 });
        }
        7 => {
            // *v3 = v2;
            return Some(68);
        }
        8 => {
            return Some(33);
        }
        9 => {
            l.v10 = 0_i64;
            return Some(if (l.v10 == 0_i64) { 10 } else { 12 });
        }
        10 => {
            // *v3 = v2;
            return Some(68);
        }
        11 => {
            return Some(32);
        }
        12 => {
            l.v11 = 0_i64;
            l.v8 = l.v10;
            l.v6 = 0_i64;
            return Some(13);
        }
        13 => {
            return Some(if true { 14 } else { 29 });
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v9 = l.v8;
            l.v12 = 0_i64;
            l.data = 0_i64;
            l.n = 0_i64;
            return Some(if (0_i64 != 0_i64) { 16 } else { 22 });
        }
        16 => {
            // function_1dc991();
            l.v13 = (0_i64 as u32);
            l.v5 = ((l.v13 as i64) as i32);
            return Some(if ((l.v13 as i64) < 1073741822_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(41);
        }
        18 => {
            return Some(21);
        }
        19 => {
            return Some(46);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(28);
        }
        22 => {
            l.v14 = (0_i64 as u32);
            l.v5 = ((l.v14 as i64) as i32);
            return Some(if ((l.v14 as i64) < 1073741822_i64) { 23 } else { 25 });
        }
        23 => {
            return Some(41);
        }
        24 => {
            return Some(27);
        }
        25 => {
            return Some(46);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(13);
        }
        29 => {
            return Some(30);
        }
        30 => {
            // *v3 = v2;
            return Some(68);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(4);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.result2 = l.result;
            l._ret = l.result2;
            return None;
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.v15 = 0_i64;
            panic!("runtime panic");
            l.v16 = 0_i64;
            l.v17 = 0_i64;
            l.v18 = 43_i64;
            l.v19 = 0_i64;
            return Some(39);
        }
        38 => {
            return Some(39);
        }
        39 => {
            panic!("index out of bounds");
            l._ret = l.result3;
            return None;
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0x12e2000 | source=crates/kr-ui/src/atom.rs:49 | blocks=40..73
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12e2000_part1(l: &mut Locals12E2000, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v21 = (((l.v5 as i64).wrapping_add(1_i64)) as u32);
            // *(int32_t *)&g98 = v21;
            l.v22 = (l.v21 as i64);
            return Some(if (0_i64 != 0_i64) { 42 } else { 44 });
        }
        42 => {
            return Some(37);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(51);
        }
        45 => {
            return Some(46);
        }
        46 => {
            // function_220380(&g98);
            l.v22 = l.v9;
            return Some(if (0_i64 != 0_i64) { 47 } else { 49 });
        }
        47 => {
            return Some(37);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(51);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v23 = l.v22;
            l.v16 = l.v11;
            l.v17 = l.v23;
            l.v18 = 0_i64;
            l.v19 = l.data;
            return Some(if (0_i64 <= l.v11) { 52 } else { 54 });
        }
        52 => {
            return Some(39);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v24 = 0_i64;
            l.data2 = 0_i64;
            // *(int32_t *)&g98 = *(int32_t *)&g98 - 1;
            return Some(if (l.n == 0_i64) { 55 } else { 63 });
        }
        55 => {
            return Some(if (0_i64 == 0_i64) { 56 } else { 62 });
        }
        56 => {
            // *v3 = v2;
            l.result = l.a2;
            return Some(if (l.v7 == 0_i64) { 57 } else { 59 });
        }
        57 => {
            return Some(68);
        }
        58 => {
            return Some(61);
        }
        59 => {
            return Some(35);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v25 = (l.v6.wrapping_add(24_i64));
            l.v8 = l.v23;
            l.v6 = l.v25;
            return Some(if (0_i64 == l.v25) { 64 } else { 66 });
        }
        64 => {
            return Some(30);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(15);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(if (l.v4 == 0_i64) { 69 } else { 71 });
        }
        69 => {
            return Some(35);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(6);
        }
        72 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x12e2000 | size=639B | source=crates/kr-ui/src/atom.rs:49
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_12e2000(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut l = Locals12E2000 {
        a1,
        a2,
        a3,
        data: 0_i64,
        data2: 0_i64,
        n: 0_i64,
        result: 0_i64,
        result2: 0_i64,
        result3: 0_i64,
        v1: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_u32,
        v14: 0_u32,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v2: 0_i64,
        v20: 0_i64,
        v21: 0_u32,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v3: 0_i64,
        v4: 0_i64,
        v5: 0_i32,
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
            0 => sub_12e2000_part0(&mut l, _pc),
            1 => sub_12e2000_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x631c90 | source=crates/kr-ui/src/atom.rs:? | blocks=966 | chunks=25
#[allow(dead_code)]
struct Locals631C90 {
    a1: i64,
    a2: i64,
    a3: u64,
    a4: u64,
    a5: i64,
    a6: i64,
    a7: i128,
    dest: i64,
    i: i64,
    j: i64,
    n: i64,
    ptr: i64,
    s2: i64,
    si128: i128,
    size: u64,
    sizea: i64,
    sizeb: u64,
    sizec: i64,
    sized: u64,
    src: i64,
    v10: i64,
    v100: i64,
    v101: u64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: u32,
    v106: u64,
    v107: i32,
    v108: i64,
    v109: i64,
    v11: u64,
    v110: i64,
    v111: i64,
    v112: u64,
    v114: i64,
    v115: i64,
    v116: i128,
    v117: i128,
    v119: u64,
    v12: u64,
    v120: i128,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: u64,
    v134: u64,
    v136: u64,
    v137: i64,
    v138: i64,
    v139: i128,
    v14: i64,
    v140: i128,
    v142: u64,
    v143: i128,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i32,
    v150: i64,
    v151: u64,
    v152: i64,
    v153: i64,
    v154: i64,
    v155: i64,
    v156: i32,
    v157: i64,
    v158: i64,
    v159: i64,
    v16: i32,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: u64,
    v166: i64,
    v167: i64,
    v168: i128,
    v169: i128,
    v17: i64,
    v170: i64,
    v171: u64,
    v172: i128,
    v174: i64,
    v175: u64,
    v176: i64,
    v177: i64,
    v178: i64,
    v179: i64,
    v18: i64,
    v180: u64,
    v181: i64,
    v182: u64,
    v183: i64,
    v184: i64,
    v185: u64,
    v186: u64,
    v187: i8,
    v188: i128,
    v189: i64,
    v19: i64,
    v190: u64,
    v193: u64,
    v194: i64,
    v195: i64,
    v196: u64,
    v197: i128,
    v198: i128,
    v199: i64,
    v20: i64,
    v200: i64,
    v201: u64,
    v202: i128,
    v204: i64,
    v205: i64,
    v206: i128,
    v207: i8,
    v208: i64,
    v209: i128,
    v21: i64,
    v210: u64,
    v212: i128,
    v213: i128,
    v214: i64,
    v215: u64,
    v216: i128,
    v218: i64,
    v219: i64,
    v22: i64,
    v220: u64,
    v221: i64,
    v222: f64,
    v223: i64,
    v224: i8,
    v225: i64,
    v226: i64,
    v227: u64,
    v228: i64,
    v229: i128,
    v23: u64,
    v230: u64,
    v231: i64,
    v232: i128,
    v233: i128,
    v234: i64,
    v235: i64,
    v236: i128,
    v237: u64,
    v238: i64,
    v239: bool,
    v24: i32,
    v240: i128,
    v241: i128,
    v242: i128,
    v243: i64,
    v244: i128,
    v245: i64,
    v246: i64,
    v248: i64,
    v249: i64,
    v25: u64,
    v250: i32,
    v251: i32,
    v252: i128,
    v253: i64,
    v254: i64,
    v255: i64,
    v256: i64,
    v257: i64,
    v258: i64,
    v259: u64,
    v26: u64,
    v260: i64,
    v262: i64,
    v263: i64,
    v264: i64,
    v265: i64,
    v266: i64,
    v267: i32,
    v268: i64,
    v269: i64,
    v27: u64,
    v270: i32,
    v271: i32,
    v272: f64,
    v273: u64,
    v274: f64,
    v275: f64,
    v276: f64,
    v277: u64,
    v278: u64,
    v279: i64,
    v28: i64,
    v280: i64,
    v281: i64,
    v282: i64,
    v283: i64,
    v284: u64,
    v285: i64,
    v286: i64,
    v287: i64,
    v288: i64,
    v289: i64,
    v29: i64,
    v290: i64,
    v291: i64,
    v292: i64,
    v293: i64,
    v294: i64,
    v295: i64,
    v296: u32,
    v297: i64,
    v298: i128,
    v299: i64,
    v30: i64,
    v300: u32,
    v301: i64,
    v302: i128,
    v303: i128,
    v304: i128,
    v305: i64,
    v306: u64,
    v307: i64,
    v308: i64,
    v309: i64,
    v31: i64,
    v310: f32,
    v311: f32,
    v312: i64,
    v313: i64,
    v314: i64,
    v315: i64,
    v316: i64,
    v317: u32,
    v318: u64,
    v319: i64,
    v32: i32,
    v320: i64,
    v321: i32,
    v322: i64,
    v323: i64,
    v324: u8,
    v325: i64,
    v326: i64,
    v327: i64,
    v328: i64,
    v329: u64,
    v33: i32,
    v330: i64,
    v331: i128,
    v332: i128,
    v333: i64,
    v334: u64,
    v335: f64,
    v336: i128,
    v337: i128,
    v339: i64,
    v34: u64,
    v341: i64,
    v342: u64,
    v343: u64,
    v344: i64,
    v345: i64,
    v346: u32,
    v347: i64,
    v348: i64,
    v349: i64,
    v35: i64,
    v350: u64,
    v351: u64,
    v352: u64,
    v353: i64,
    v354: i64,
    v355: u32,
    v356: u32,
    v357: i64,
    v358: i64,
    v359: u32,
    v36: i64,
    v360: u32,
    v361: i64,
    v362: i32,
    v363: i32,
    v364: f64,
    v365: i64,
    v366: i64,
    v367: i64,
    v368: i64,
    v369: i64,
    v37: i32,
    v370: i64,
    v371: i64,
    v372: i64,
    v373: i64,
    v374: u64,
    v375: i64,
    v376: i64,
    v377: i64,
    v378: i64,
    v379: i64,
    v38: i64,
    v380: i64,
    v381: i64,
    v382: i64,
    v39: i64,
    v390: i8,
    v391: i32,
    v392: u64,
    v393: i64,
    v395: i64,
    v396: i32,
    v397: i64,
    v398: i64,
    v399: u64,
    v40: i64,
    v400: i64,
    v401: i64,
    v402: i64,
    v403: i64,
    v404: i64,
    v405: i128,
    v406: i32,
    v408: i64,
    v409: i64,
    v41: i128,
    v410: i64,
    v411: i64,
    v412: i64,
    v413: i128,
    v414: i128,
    v415: i128,
    v416: i64,
    v417: i64,
    v418: i64,
    v419: i64,
    v42: i128,
    v420: i64,
    v421: f32,
    v422: i32,
    v423: f64,
    v424: i64,
    v426: u128,
    v428: i8,
    v429: i32,
    v43: i128,
    v430: i16,
    v431: i8,
    v432: i128,
    v433: i64,
    v434: i128,
    v435: i128,
    v436: i64,
    v437: u64,
    v438: i64,
    v439: i64,
    v44: i64,
    v440: i64,
    v441: i64,
    v442: i128,
    v443: i64,
    v444: i64,
    v445: i128,
    v446: i128,
    v447: i128,
    v448: i128,
    v449: i128,
    v45: i64,
    v450: i128,
    v451: i128,
    v452: i64,
    v454: i64,
    v455: i128,
    v456: i128,
    v457: u64,
    v458: i8,
    v459: i32,
    v46: i64,
    v460: i16,
    v461: i8,
    v462: i64,
    v463: i64,
    v464: i64,
    v465: i32,
    v466: u32,
    v467: u32,
    v468: u32,
    v469: i128,
    v47: i64,
    v470: i128,
    v471: i64,
    v48: i64,
    v49: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i32,
    v57: i64,
    v58: i64,
    v59: i64,
    v60: i64,
    v61: i64,
    v62: i32,
    v63: i64,
    v64: i32,
    v65: i32,
    v66: i128,
    v68: i64,
    v69: i64,
    v7: u64,
    v70: i64,
    v71: i64,
    v73: i32,
    v74: i64,
    v75: bool,
    v76: u64,
    v77: i64,
    v78: i64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i128,
    v84: i32,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: u64,
    v97: u64,
    v98: i64,
    v99: i64,
}

// split-helper 1/25 | addr=0x631c90 | source=crates/kr-ui/src/atom.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_631c90_part0(l: &mut Locals631C90, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            // void (__fastcall **v247)(void *, void **);
            // void (__fastcall **v261)(void *, void **);
            // void (__fastcall **v338)(void *, void **);
            // void (__fastcall **v340)(void *, void **);
            l.v419 = (l.a3 as i64);
            l.v420 = l.a2;
            l.v8 = l.a1;
            return Some(if (0_i64 == 0_i64) { 1 } else { 2 });
        }
        1 => {
            // a1[777].m128i_i8[12] = 1;
            return Some(2);
        }
        2 => {
            l.v408 = 0_i64;
            return Some(if (0_i64 == -2_i64) { 3 } else { 4 });
        }
        3 => {
            l.v7 = ((l.a4 as i64) as u64);
            // sub_B68E70(ptr, aUirNew, 7);
            // sub_119F360(src, v420, v419, v7);
            // sub_B71920(ptr);
            // memcpy: memcpy(&v8[630].m128i_u64[1], src, 0x788u);
            return Some(4);
        }
        4 => {
            l.v409 = 0_i64;
            l.v410 = 0_i64;
            l.v411 = 0_i64;
            // _R12 = v8[203].m128i_u64[1];
            l.v374 = (l.v8 as u64);
            return Some(if (0_i64 == 0_i64) { 5 } else { 8 });
        }
        5 => {
            // ptr[0] = nullptr;
            // ptr[1] = &byte_8;
            return Some(6);
        }
        6 => {
            l.v52 = 0_i64;
            l.a3 = ((((l.a3 as i64) & !0xFF_i64) | (1_i64 & 0xFF_i64)) as u64);
            l.v54 = 0_i64;
            return Some(185);
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v365 = (((l.v365 as i64) & !0xFFFF_FFFF_i64) | (0_i64 & 0xFFFF_FFFF_i64));
            l.v7 = (0_i64 as u64);
            l.v10 = 0_i64;
            l.v392 = (0_i64 as u64);
            l.v11 = (0_i64 as u64);
            l.v367 = l.v10;
            return Some(9);
        }
        9 => {
            l.v12 = ((0_i64 & 16777215_i64) as u64);
            return Some(if (((l.v392 as i64) <= (l.v12 as i64)) || (((0_i64.wrapping_mul(0_i64)) != 1_i64) || ((0_i64 != 5_i64) || (0_i64 != 0_i64)))) { 10 } else { 26 });
        }
        10 => {
            l.v342 = (((l.v11 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v11 as i64).wrapping_add(1_i64)) >= 0_i64) { 11 } else { 12 });
        }
        11 => {
            l.v16 = (l.v365 as i32);
            return Some(21);
        }
        12 => {
            l.v16 = (l.v365 as i32);
            return Some(13);
        }
        13 => {
            l.v343 = ((0_i64 & 16777215_i64) as u64);
            return Some(if ((l.v392 as i64) > (l.v343 as i64)) { 14 } else { 19 });
        }
        14 => {
            l.v344 = (2184_i64.wrapping_mul((l.v343 as i64)));
            return Some(if (0_i64 == 1_i64) { 15 } else { 18 });
        }
        15 => {
            l.v345 = 0_i64;
            return Some(if (((l.a3 as i64) == 5_i64) && (0_i64 == 0_i64)) { 16 } else { 17 });
        }
        16 => {
            // *(_DWORD *)(v7 + 4 * v11++) = *(_DWORD *)(v7 + 4 * v342);
            return Some(17);
        }
        17 => {
            l.v16 = (l.v365 as i32);
            l.v10 = l.v367;
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.v342 = (l.v342 as i64).wrapping_add(1_i64) as u64;
            return Some(if (0_i64 != (l.v342 as i64)) { 13 } else { 20 });
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v8 = (l.v374 as i64);
            // *(_QWORD *)(v374 + 3256) = v11;
            // _R12 = v11;
            return Some(if ((l.v11 as i64) < 2_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(94);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(31);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v11 = (l.v11 as i64).wrapping_add(1_i64) as u64;
            return Some(if (0_i64 != (l.v11 as i64)) { 9 } else { 27 });
        }
        27 => {
            l.v16 = (l.v365 as i32);
            return Some(if (0_i64 < 2_i64) { 28 } else { 30 });
        }
        28 => {
            return Some(94);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(if (0_i64 >= 21_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(481);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(if ((0_i64 & 1_i64) != 0_i64) { 35 } else { 36 });
        }
        35 => {
            l.v349 = ((l.v7 as i64).wrapping_add(4_i64));
            return Some(39);
        }
        36 => {
            l.v346 = (0_i64 as u32);
            return Some(if ((l.v346 as i64) < 0_i64) { 37 } else { 38 });
        }
        37 => {
            // *(_DWORD *)(v7 + 4) = *(_DWORD *)v7;
            // *(_DWORD *)v7 = v346;
            return Some(38);
        }
        38 => {
            l.v349 = ((l.v7 as i64).wrapping_add(8_i64));
            return Some(39);
        }
        39 => {
            return Some(if (0_i64 != 2_i64) { 40 } else { 79 });
        }
        _ => None,
    }
}

// split-helper 2/25 | addr=0x631c90 | source=crates/kr-ui/src/atom.rs:? | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_631c90_part1(l: &mut Locals631C90, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            l.v353 = (l.v349.wrapping_add(1_i64));
            return Some(41);
        }
        41 => {
            return Some(if true { 42 } else { 63 });
        }
        42 => {
            l.v355 = (0_i64 as u32);
            l.v356 = (0_i64 as u32);
            return Some(if (0_i64 >= (l.v355 as i64)) { 43 } else { 45 });
        }
        43 => {
            return Some(63);
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v357 = l.v349;
            return Some(46);
        }
        46 => {
            return Some(if true { 47 } else { 54 });
        }
        47 => {
            l.v358 = (l.v357.wrapping_sub(1_i64));
            // *v357 = v355;
            return Some(if ((l.v357.wrapping_sub(1_i64)) == (l.v7 as i64)) { 48 } else { 50 });
        }
        48 => {
            return Some(54);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v355 = (0_i64 as u32);
            l.v357 = (l.v357 as i64).wrapping_sub(1_i64) as i64;
            return Some(if ((l.v356 as i64) >= (l.v355 as i64)) { 51 } else { 53 });
        }
        51 => {
            return Some(55);
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(46);
        }
        54 => {
            l.v358 = (l.v7 as i64);
            return Some(55);
        }
        55 => {
            // *v358 = v356;
            l.v359 = (0_i64 as u32);
            l.v360 = (0_i64 as u32);
            return Some(if ((l.v360 as i64) < 0_i64) { 56 } else { 58 });
        }
        56 => {
            return Some(67);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v349 = (l.v349 as i64).wrapping_add(2_i64);
            l.v353 = (l.v353 as i64).wrapping_add(2_i64);
            return Some(if (l.v349 == ((l.v7 as i64).wrapping_add((4_i64.wrapping_mul(0_i64))))) { 60 } else { 62 });
        }
        60 => {
            return Some(80);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(41);
        }
        63 => {
            l.v359 = (0_i64 as u32);
            l.v360 = (0_i64 as u32);
            return Some(if ((l.v360 as i64) >= 0_i64) { 64 } else { 66 });
        }
        64 => {
            return Some(59);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(67);
        }
        67 => {
            l.v361 = l.v353;
            return Some(68);
        }
        68 => {
            return Some(if true { 69 } else { 76 });
        }
        69 => {
            l.v354 = (l.v361.wrapping_sub(1_i64));
            // *v361 = v359;
            return Some(if ((l.v361.wrapping_sub(1_i64)) == (l.v7 as i64)) { 70 } else { 72 });
        }
        70 => {
            return Some(76);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v359 = (0_i64 as u32);
            l.v361 = (l.v361 as i64).wrapping_sub(1_i64) as i64;
            return Some(if ((l.v360 as i64) >= (l.v359 as i64)) { 73 } else { 75 });
        }
        73 => {
            return Some(77);
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(68);
        }
        76 => {
            l.v354 = (l.v7 as i64);
            return Some(77);
        }
        77 => {
            // *v354 = v360;
            return Some(59);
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

// split-helper 3/25 | addr=0x631c90 | source=crates/kr-ui/src/atom.rs:? | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_631c90_part2(l: &mut Locals631C90, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(if (2_i64 != 0_i64) { 82 } else { 485 });
        }
        82 => {
            l.a3 = (1_i64 as u64);
            return Some(83);
        }
        83 => {
            l.v350 = (((l.a3 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (0_i64 == 0_i64) { 84 } else { 115 });
        }
        84 => {
            return Some(if ((l.v350 as i64) >= 0_i64) { 85 } else { 87 });
        }
        85 => {
            l.v352 = ((l.a3 as i64) as u64);
            return Some(93);
        }
        86 => {
            return Some(87);
        }
        87 => {
            l.v351 = (((l.a3 as i64).wrapping_sub(1_i64)) as u64);
            l.v352 = ((0_i64.wrapping_sub(((l.a3 as i64).wrapping_sub(1_i64)))) as u64);
            return Some(if (((0_i64.wrapping_sub(((l.a3 as i64).wrapping_sub(1_i64)))) & 1_i64) != 0_i64) { 88 } else { 91 });
        }
        88 => {
            l.v362 = (0_i64 as i32);
            l.v352 = ((l.a3 as i64) as u64);
            return Some(if ((l.v362 as i64) != 0_i64) { 89 } else { 90 });
        }
        89 => {
            // *(_DWORD *)(v7 + 4 * a3) = v362;
            l.v352 = (((l.a3 as i64).wrapping_add(1_i64)) as u64);
            return Some(90);
        }
        90 => {
            l.v350 = (((l.a3 as i64).wrapping_add(2_i64)) as u64);
            l.a3 = ((l.v352 as i64) as u64);
            return Some(91);
        }
        91 => {
            return Some(if ((0_i64.wrapping_sub(3_i64)) == (l.v351 as i64)) { 92 } else { 99 });
        }
        92 => {
            return Some(93);
        }
        93 => {
            // v8[203].m128i_i64[1] = v352;
            // _R12 = v352;
            return Some(94);
        }
        94 => {
            // ptr[0] = nullptr;
            // ptr[1] = &byte_8;
            // *(_QWORD *)&v426 = 0;
            return Some(if (0_i64 != 0_i64) { 95 } else { 97 });
        }
        95 => {
            return Some(117);
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(6);
        }
        98 => {
            return Some(99);
        }
        99 => {
            l.v352 = ((l.a3 as i64) as u64);
            return Some(100);
        }
        100 => {
            return Some(if true { 101 } else { 114 });
        }
        101 => {
            l.v363 = (0_i64 as i32);
            return Some(if ((l.v363 as i64) == 0_i64) { 102 } else { 106 });
        }
        102 => {
            l.a3 = ((((l.a3 as i64) & !0xFFFF_FFFF_i64) | (0_i64 & 0xFFFF_FFFF_i64)) as u64);
            return Some(if ((l.a3 as i64) != 0_i64) { 103 } else { 105 });
        }
        103 => {
            return Some(108);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(110);
        }
        106 => {
            // *(_DWORD *)(v7 + 4 * v352++) = v363;
            l.a3 = ((((l.a3 as i64) & !0xFFFF_FFFF_i64) | (0_i64 & 0xFFFF_FFFF_i64)) as u64);
            return Some(if ((l.a3 as i64) != 0_i64) { 107 } else { 109 });
        }
        107 => {
            return Some(108);
        }
        108 => {
            // *(_DWORD *)(v7 + 4 * v352++) = a3;
            return Some(109);
        }
        109 => {
            return Some(110);
        }
        110 => {
            l.v350 = ((l.v350 as i64).wrapping_add(2_i64) as u64);
            return Some(if (0_i64 == (l.v350 as i64)) { 111 } else { 113 });
        }
        111 => {
            return Some(93);
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(100);
        }
        114 => {
            return Some(115);
        }
        115 => {
            l.a3 = (l.a3 as i64).wrapping_add(1_i64) as u64;
            return Some(if (0_i64 != (l.v350 as i64)) { 83 } else { 116 });
        }
        116 => {
            // ptr[0] = nullptr;
            // ptr[1] = &byte_8;
            // *(_QWORD *)&v426 = 0;
            return Some(117);
        }
        117 => {
            l.v17 = ((l.v7 as i64).wrapping_add((4_i64.wrapping_mul(0_i64))));
            l.s2 = l.v17;
            return Some(118);
        }
        118 => {
            l.v33 = (0_i64 as i32);
            // src[0] = nullptr;
            // src[1] = &byte_8;
            // src[2] = nullptr;
            return Some(if ((l.v33 as i64) != (l.v16 as i64)) { 119 } else { 152 });
        }
        119 => {
            l.v21 = 0_i64;
            l.a3 = (1_i64 as u64);
            l.v22 = -16_i64;
            l.v402 = -8_i64;
            l.v23 = (0_i64 as u64);
            l.v24 = ((l.v33 as i64) as i32);
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/25 | addr=0x631c90 | source=crates/kr-ui/src/atom.rs:? | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_631c90_part3(l: &mut Locals631C90, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            l.v25 = (((l.v24 as i64) & 16777215_i64) as u64);
            return Some(if ((l.v392 as i64) <= (l.v25 as i64)) { 121 } else { 122 });
        }
        121 => {
            panic!("index out of bounds");
            return Some(122);
        }
        122 => {
            l.v26 = ((l.v7 as i64) as u64);
            l.v27 = ((l.a3 as i64) as u64);
            l.v28 = 0_i64;
            l.a3 = ((((l.a3 as i64) & !0xFFFF_FFFF_i64) | (-1_i64 & 0xFFFF_FFFF_i64)) as u64);
            return Some(if ((l.v28 == 4294967295_i64) || (((0_i64 & 0_i64) <= (l.a3 as i64)) || ((0_i64 != 1_i64) || (0_i64 == 0_i64)))) { 123 } else { 128 });
        }
        123 => {
            return Some(124);
        }
        124 => {
            l.v8 = (l.v374 as i64);
            l.v7 = ((l.v26 as i64) as u64);
            return Some(if (0_i64 != 0_i64) { 125 } else { 126 });
        }
        125 => {
            // free(src[1]);
            l.v17 = l.s2;
            l.v10 = l.v367;
            l.v16 = (l.v365 as i32);
            return Some(126);
        }
        126 => {
            return Some(156);
        }
        127 => {
            return Some(128);
        }
        128 => {
            l.v30 = 0_i64;
            l.a3 = ((l.a3 as i64).wrapping_mul(4_i64) as u64);
            l.v31 = 0_i64;
            return Some(129);
        }
        129 => {
            return Some(if (0_i64 != (l.v24 as i64)) { 130 } else { 134 });
        }
        130 => {
            l.v31 = (l.v31 as i64).wrapping_add(1_i64) as i64;
            l.a3 = ((l.a3 as i64).wrapping_sub(4_i64) as u64);
            return Some(if ((l.a3 as i64) == 0_i64) { 131 } else { 133 });
        }
        131 => {
            return Some(124);
        }
        132 => {
            return Some(133);
        }
        133 => {
            return Some(129);
        }
        134 => {
            return Some(if ((l.v23 as i64) == 0_i64) { 135 } else { 136 });
        }
        135 => {
            l.n = (((l.n as i64) & !0xFFFF_FFFF_i64) | ((l.v33 as i64) & 0xFFFF_FFFF_i64));
            // sub_1E06A0(src, v30, a3);
            l.v33 = (l.n as i32);
            l.v17 = l.s2;
            l.v10 = l.v367;
            l.v16 = (l.v365 as i32);
            l.v21 = 0_i64;
            return Some(136);
        }
        136 => {
            // v21[v23++] = v31;
            // src[2] = (void *)v23;
            l.a3 = (((l.v27 as i64).wrapping_add(1_i64)) as u64);
            l.v22 = (l.v22 as i64).wrapping_add(8_i64);
            l.v402 = (l.v402 as i64).wrapping_add(8_i64);
            l.v24 = (l.v28 as i32);
            l.v7 = ((l.v26 as i64) as u64);
            return Some(if (l.v28 != (l.v16 as i64)) { 120 } else { 137 });
        }
        137 => {
            l.v34 = (((l.v23 as i64).wrapping_shr((1_i64 as u32))) as u64);
            return Some(if (((l.v23 as i64).wrapping_shr((1_i64 as u32))) == 0_i64) { 138 } else { 140 });
        }
        138 => {
            return Some(153);
        }
        139 => {
            return Some(140);
        }
        140 => {
            l.v35 = 0_i64;
            return Some(if ((l.v23 as i64) < 8_i64) { 141 } else { 146 });
        }
        141 => {
            l.v36 = 0_i64;
            return Some(142);
        }
        142 => {
            l.v44 = (l.v36.wrapping_sub(((l.v27 as i64).wrapping_shr((1_i64 as u32)))));
            l.v45 = 0_i64;
            l.v46 = 0_i64;
            l.v47 = 0_i64;
            return Some(143);
        }
        143 => {
            l.v48 = 0_i64;
            // *(_QWORD *)v45 = *(_QWORD *)&v46[8 * v47];
            // *(_QWORD *)&v46[8 * v47--] = v48;
            l.v45 = (l.v45 as i64).wrapping_add(8_i64);
            return Some(if (l.v44 != l.v47) { 143 } else { 144 });
        }
        144 => {
            return Some(153);
        }
        145 => {
            return Some(146);
        }
        146 => {
            l.v37 = ((l.v33 as i64) as i32);
            l.v36 = ((l.v34 as i64) & 9223372036854775804_i64);
            l.v38 = (0_i64.wrapping_add(16_i64));
            l.v39 = (0_i64.wrapping_add(l.v22));
            l.v40 = 0_i64;
            return Some(147);
        }
        147 => {
            l.v41 = (0_i64 as i128);
            l.v42 = (0_i64 as i128);
            l.v43 = (0_i64 as i128);
            // v38[-1] = _mm_shuffle_epi32(_mm_loadu_si128((const __m128i *)&v39[8 * v40]), 78);
            // *v38 = v43;
            // *(__m128i *)&v39[8 * v40] = _mm_shuffle_epi32(v41, 78);
            // *(__m128i *)&v39[8 * v40 - 16] = _mm_shuffle_epi32(v42, 78);
            l.v40 = (l.v40 as i64).wrapping_sub(4_i64);
            l.v38 = (l.v38 as i64).wrapping_add(2_i64);
            return Some(if (((((l.v27 as i64).wrapping_shr((1_i64 as u32))) & 9223372036854775804_i64).wrapping_neg()) != l.v40) { 147 } else { 148 });
        }
        148 => {
            l.v33 = ((l.v37 as i64) as i32);
            return Some(if ((l.v34 as i64) != l.v36) { 149 } else { 151 });
        }
        149 => {
            return Some(142);
        }
        150 => {
            return Some(151);
        }
        151 => {
            return Some(152);
        }
        152 => {
            return Some(153);
        }
        153 => {
            l.v18 = (l.v426 as i64);
            return Some(if ((l.v426 as i64) == 0_i64) { 154 } else { 155 });
        }
        154 => {
            l.v32 = ((l.v33 as i64) as i32);
            // sub_1DD7C0(ptr);
            l.v33 = ((l.v32 as i64) as i32);
            l.v17 = l.s2;
            l.v10 = l.v367;
            l.v16 = (l.v365 as i32);
            return Some(155);
        }
        155 => {
            l.v19 = 0_i64;
            l.v20 = (32_i64.wrapping_mul(l.v18));
            l.a3 = ((((l.a3 as i64) & !0xFFFF_FFFF_i64) | (0_i64 & 0xFFFF_FFFF_i64)) as u64);
            // *(void **)((char *)ptr[1] + v20 + 16) = src[2];
            l.a7 = (0_i64 as i128);
            // *(__m128 *)&v19[v20] = a7;
            // *(_DWORD *)&v19[v20 + 24] = v33;
            // *(_QWORD *)&v426 = v18 + 1;
            l.v8 = (l.v374 as i64);
            return Some(156);
        }
        156 => {
            l.v7 = ((l.v7 as i64).wrapping_add(4_i64) as u64);
            return Some(if ((l.v7 as i64) != l.v17) { 118 } else { 157 });
        }
        157 => {
            l.v49 = 0_i64;
            l.v7 = ((l.v426 as i64) as u64);
            return Some(if ((l.v426 as i64) >= 2_i64) { 158 } else { 163 });
        }
        158 => {
            l.v347 = 0_i64;
            l.v348 = (l.v426 as i64);
            return Some(if ((l.v426 as i64) >= 21_i64) { 159 } else { 161 });
        }
        159 => {
            return Some(171);
        }
        _ => None,
    }
}

// split-helper 5/25 | addr=0x631c90 | source=crates/kr-ui/src/atom.rs:? | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_631c90_part4(l: &mut Locals631C90, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            // sub_1307F10(ptr[1], v426);
            l.v50 = 0_i64;
            return Some(165);
        }
        162 => {
            return Some(163);
        }
        163 => {
            l.v50 = 0_i64;
            return Some(if ((l.v426 as i64) != 0_i64) { 164 } else { 180 });
        }
        164 => {
            return Some(165);
        }
        165 => {
            return Some(166);
        }
        166 => {
            return Some(if true { 167 } else { 172 });
        }
        167 => {
            l.v367 = l.v50;
            l.v51 = 0_i64;
            return Some(if (l.v51 != 0_i64) { 168 } else { 170 });
        }
        168 => {
            return Some(172);
        }
        169 => {
            return Some(170);
        }
        170 => {
            panic!("allocation failed");
            return Some(171);
        }
        171 => {
            // sub_10AA7C0(v347, v348, *(double *)a7.m128_u64);
            l.v50 = 0_i64;
            return Some(166);
        }
        172 => {
            l.v52 = l.v51;
            l.v7 = (0_i64 as u64);
            l.v53 = (l.v49.wrapping_add(8_i64));
            l.v54 = 0_i64;
            return Some(173);
        }
        173 => {
            l.v56 = (0_i64 as i32);
            return Some(if (0_i64 != 0_i64) { 174 } else { 175 });
        }
        174 => {
            l.v57 = l.v52;
            // free(*(void **)v53);
            l.v52 = l.v57;
            return Some(175);
        }
        175 => {
            l.v55 = (l.v53.wrapping_sub(8_i64));
            // *(_DWORD *)&v52[4 * v54++] = v56;
            l.v53 = (l.v53 as i64).wrapping_add(32_i64);
            return Some(if ((l.v55.wrapping_add(32_i64)) != (l.v7 as i64)) { 173 } else { 176 });
        }
        176 => {
            l.a3 = ((((l.a3 as i64) & !0xFFFF_FFFF_i64) | (0_i64 & 0xFFFF_FFFF_i64)) as u64);
            l.v8 = (l.v374 as i64);
            return Some(if (l.v367 != 0_i64) { 177 } else { 179 });
        }
        177 => {
            return Some(178);
        }
        178 => {
            l.v7 = ((l.a3 as i64) as u64);
            l.v58 = l.v52;
            // free(v49);
            l.a3 = ((((l.a3 as i64) & !0xFFFF_FFFF_i64) | ((l.v7 as i64) & 0xFFFF_FFFF_i64)) as u64);
            l.v52 = l.v58;
            return Some(179);
        }
        179 => {
            return Some(184);
        }
        180 => {
            l.a3 = ((((l.a3 as i64) & !0xFF_i64) | (1_i64 & 0xFF_i64)) as u64);
            l.v52 = 0_i64;
            l.v54 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 181 } else { 183 });
        }
        181 => {
            return Some(178);
        }
        182 => {
            return Some(183);
        }
        183 => {
            return Some(184);
        }
        184 => {
            return Some(185);
        }
        185 => {
            return Some(if ((l.v54 | 0_i64) == 0_i64) { 186 } else { 190 });
        }
        186 => {
            l.v59 = l.v410;
            l.v60 = l.v411;
            l.v366 = l.v409;
            return Some(if ((l.a3 as i64) == 0_i64) { 187 } else { 188 });
        }
        187 => {
            // free(v52);
            return Some(188);
        }
        188 => {
            return Some(260);
        }
        189 => {
            return Some(190);
        }
        190 => {
            l.v422 = ((l.a3 as i64) as i32);
            l.v365 = l.v52;
            l.v61 = l.v8;
            l.v62 = (0_i64 as i32);
            l.v403 = l.v54;
            return Some(if ((l.v62 as i64) == -1_i64) { 191 } else { 192 });
        }
        191 => {
            l.v63 = 0_i64;
            l.v62 = ((l.v64 as i64) as i32);
            // v61[773].m128i_i64[1] = (__int64)v63;
            // v61[774].m128i_i32[0] = v64;
            return Some(193);
        }
        192 => {
            l.v63 = 0_i64;
            return Some(193);
        }
        193 => {
            // v412[0] = (void *)sub_18308D0(1);
            // LODWORD(v412[1]) = v65;
            // ptr[0] = v63;
            // LODWORD(ptr[1]) = v62;
            // sub_18307C0(src, v412, ptr);
            l.v423 = (0_i64 as f64);
            return Some(if ((0_i64 & 0xFF_i64) == 0_i64) { 194 } else { 195 });
        }
        194 => {
            l.v66 = (0_i64 as i128);
            l.v423 = ((({ let _d = 0_i64; if _d == 0 { 0_i64 } else { ((0_i64 as i32) as i64).wrapping_div(_d) } }).wrapping_add((0_i64.wrapping_add(0_i64)))) as f64);
            return Some(195);
        }
        195 => {
            // _RCX = v374 + 12392;
            l.v392 = (((l.v374 as i64).wrapping_add(12392_i64)) as u64);
            l.v68 = 0_i64;
            l.v69 = l.v365;
            l.v70 = l.v54;
            return Some(if (l.v68 == 0_i64) { 196 } else { 198 });
        }
        196 => {
            return Some(207);
        }
        197 => {
            return Some(198);
        }
        198 => {
            l.v71 = 0_i64;
            // LODWORD(_R12) = ~_mm_movemask_epi8(_mm_load_si128(v71));
            l.v8 = (l.v71.wrapping_add(1_i64));
            l.v7 = ((4_i64.wrapping_mul(l.v403)) as u64);
            return Some(199);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/25 | addr=0x631c90 | source=crates/kr-ui/src/atom.rs:? | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_631c90_part5(l: &mut Locals631C90, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            return Some(if (0_i64 == 0_i64) { 201 } else { 202 });
        }
        201 => {
            l.si128 = (0_i64 as i128);
            l.v71 = (l.v71 as i64).wrapping_sub(288_i64);
            l.v8 = (l.v8 as i64).wrapping_add(1_i64) as i64;
            // LODWORD(_R12) = _mm_movemask_epi8(si128);
            // LOWORD(_R12) = ~(_WORD)_R12;
            return Some(200);
        }
        202 => {
            // __asm { tzcnt   ecx, r12d }
            // _R12 = (unsigned int)_R12 & ((_DWORD)_R12 - 1);
            // _RCX = -(__int64)_RCX;
            l.v68 = (l.v68 as i64).wrapping_sub(1_i64) as i64;
            l.v73 = (0_i64 as i32);
            l.v74 = 0_i64;
            return Some(203);
        }
        203 => {
            return Some(if ((l.v7 as i64) != l.v74) { 204 } else { 212 });
        }
        204 => {
            l.v75 = (0_i64 != 0_i64);
            l.v74 = (l.v74 as i64).wrapping_add(4_i64);
            return Some(if ((l.v75 as i64) != 0_i64) { 205 } else { 211 });
        }
        205 => {
            return Some(if (l.v68 == 0_i64) { 206 } else { 209 });
        }
        206 => {
            return Some(207);
        }
        207 => {
            l.v76 = ((l.v374 as i64) as u64);
            return Some(255);
        }
        208 => {
            return Some(209);
        }
        209 => {
            return Some(199);
        }
        210 => {
            return Some(211);
        }
        211 => {
            return Some(203);
        }
        212 => {
            l.v77 = l.v68;
            l.v78 = 0_i64;
            return Some(if (l.v78 == 0_i64) { 213 } else { 215 });
        }
        213 => {
            return Some(480);
        }
        214 => {
            return Some(215);
        }
        215 => {
            // *v78 = v73;
            // src[0] = &byte_4;
            // src[1] = v78;
            // src[2] = &dword_0 + 1;
            return Some(if (l.v77 != 0_i64) { 216 } else { 231 });
        }
        216 => {
            l.v80 = l.v77;
            l.v81 = 1_i64;
            l.v82 = l.v365;
            return Some(217);
        }
        217 => {
            return Some(218);
        }
        218 => {
            return Some(if true { 219 } else { 220 });
        }
        219 => {
            l.v83 = (0_i64 as i128);
            l.v71 = (l.v71 as i64).wrapping_sub(288_i64);
            l.v8 = (l.v8 as i64).wrapping_add(1_i64) as i64;
            // LODWORD(_R12) = _mm_movemask_epi8(v83);
            return Some(218);
        }
        220 => {
            // __asm { tzcnt   edx, r12d }
            // LODWORD(_R12) = _R12 & (_R12 - 1);
            // _RDX = -_RDX;
            l.v80 = (l.v80 as i64).wrapping_sub(1_i64) as i64;
            l.v84 = (0_i64 as i32);
            l.v85 = 0_i64;
            return Some(221);
        }
        221 => {
            return Some(if ((l.v7 as i64) != l.v85) { 222 } else { 226 });
        }
        222 => {
            l.v75 = (0_i64 != 0_i64);
            l.v85 = (l.v85 as i64).wrapping_add(4_i64);
            return Some(if ((l.v75 as i64) != 0_i64) { 223 } else { 225 });
        }
        223 => {
            return Some(229);
        }
        224 => {
            return Some(225);
        }
        225 => {
            return Some(221);
        }
        226 => {
            return Some(if (l.v81 == 0_i64) { 227 } else { 228 });
        }
        227 => {
            l.v368 = l.v80;
            // sub_18AE00(src, v81, 1, 4, 4);
            l.v80 = l.v368;
            l.v82 = l.v365;
            l.v78 = 0_i64;
            return Some(228);
        }
        228 => {
            // v78[v81++] = v84;
            // src[2] = (void *)v81;
            return Some(229);
        }
        229 => {
            // ;
            return Some(if (l.v80 != 0_i64) { 217 } else { 230 });
        }
        230 => {
            return Some(232);
        }
        231 => {
            l.v81 = 1_i64;
            return Some(232);
        }
        232 => {
            l.v369 = 0_i64;
            l.s2 = 0_i64;
            l.v86 = (4_i64.wrapping_mul(l.v81));
            l.v87 = 0_i64;
            l.v7 = (l.ptr as u64);
            l.v88 = l.src;
            l.v76 = ((l.v374 as i64) as u64);
            return Some(233);
        }
        233 => {
            return Some(if (2_i64 != 0_i64) { 234 } else { 252 });
        }
        234 => {
            // sub_61FBF0(ptr, v392, *(unsigned int *)&v369[v87]);
            return Some(if ((0_i64 & 0xFFFF_FFFF_i64) != -1_i64) { 235 } else { 247 });
        }
        235 => {
            l.v89 = l.v88;
            // memcpy: memcpy(v88, ptr, 0x118u);
            l.v90 = l.v462;
            l.v91 = l.v463;
            l.v92 = l.v464;
            l.v462 = -1_i64;
            return Some(if ((l.a6 == 0_i64) || (l.v90 == -1_i64)) { 236 } else { 240 });
        }
        236 => {
            return Some(if ((l.v90.wrapping_sub(1_i64)) < -2_i64) { 237 } else { 239 });
        }
        237 => {
            return Some(244);
        }
        238 => {
            return Some(239);
        }
        239 => {
            return Some(246);
        }
        _ => None,
    }
}

// split-helper 7/25 | addr=0x631c90 | source=crates/kr-ui/src/atom.rs:? | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_631c90_part6(l: &mut Locals631C90, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(if (((l.v465 as i64) & 1_i64) != 0_i64) { 241 } else { 242 });
        }
        241 => {
            // sub_9C7C10(a6, v466, v467);
            return Some(242);
        }
        242 => {
            // sub_9C8100(a6, v91, v92);
            return Some(if (l.v90 != 0_i64) { 243 } else { 245 });
        }
        243 => {
            return Some(244);
        }
        244 => {
            // free(v91);
            return Some(245);
        }
        245 => {
            return Some(246);
        }
        246 => {
            // sub_119F1F0(v408, v468);
            l.v88 = l.v89;
            // sub_61FD70(v89);
            l.v76 = ((l.v374 as i64) as u64);
            l.v7 = (l.ptr as u64);
            return Some(247);
        }
        247 => {
            l.v87 = (l.v87 as i64).wrapping_add(4_i64);
            return Some(if (l.v86 != l.v87) { 248 } else { 250 });
        }
        248 => {
            return Some(233);
        }
        249 => {
            return Some(250);
        }
        250 => {
            return Some(252);
        }
        251 => {
            return Some(233);
        }
        252 => {
            l.v69 = l.v365;
            l.v70 = l.v403;
            return Some(if (l.s2 != 0_i64) { 253 } else { 254 });
        }
        253 => {
            // free(v369);
            l.v70 = l.v403;
            l.v69 = l.v365;
            return Some(254);
        }
        254 => {
            return Some(255);
        }
        255 => {
            return Some(if (l.v70 == 0_i64) { 256 } else { 296 });
        }
        256 => {
            return Some(257);
        }
        257 => {
            return Some(if ((l.v422 as i64) == 0_i64) { 258 } else { 259 });
        }
        258 => {
            // free(v69);
            return Some(259);
        }
        259 => {
            l.v366 = l.v409;
            l.v59 = l.v410;
            l.v60 = l.v411;
            return Some(260);
        }
        260 => {
            return Some(if (l.v60 == 0_i64) { 261 } else { 266 });
        }
        261 => {
            return Some(262);
        }
        262 => {
            return Some(if (l.v366 != 0_i64) { 263 } else { 264 });
        }
        263 => {
            // free(v59);
            return Some(264);
        }
        264 => {
            return None;
        }
        265 => {
            return Some(266);
        }
        266 => {
            l.v328 = (4_i64.wrapping_mul(l.v60));
            l.v329 = (((l.v374 as i64).wrapping_add(9672_i64)) as u64);
            l.v330 = 0_i64;
            l.v405 = (0_i64 as i128);
            l.v371 = l.v59;
            l.v393 = l.v328;
            return Some(267);
        }
        267 => {
            return Some(if true { 268 } else { 295 });
        }
        268 => {
            // sub_62C860(src, v329, &unk_2498344, 10);
            return Some(if ((0_i64 & 0xFF_i64) == 255_i64) { 269 } else { 283 });
        }
        269 => {
            l.v333 = 0_i64;
            l.v334 = (0_i64 as u64);
            // __writefsqword(0xFFFFFE20, v374);
            // sub_13369F0();
            // sub_635AF0(v335);
            // sub_1336E80(v374);
            // __writefsqword(0xFFFFFE20, v334);
            // sub_13CDFD0(&src[1]);
            return Some(if (l.v333 != -1_i64) { 270 } else { 273 });
        }
        270 => {
            l.v75 = (0_i64 != 0_i64);
            return Some(if ((l.v75 as i64) != 0_i64) { 271 } else { 272 });
        }
        271 => {
            // free(v333);
            return Some(272);
        }
        272 => {
            return Some(273);
        }
        273 => {
            l.v59 = l.v371;
            l.v328 = l.v393;
            l.v329 = (((l.v374 as i64).wrapping_add(9672_i64)) as u64);
            return Some(if ((0_i64 & 0xFF_i64) == 255_i64) { 274 } else { 282 });
        }
        274 => {
            return Some(if (0_i64 >= 3_i64) { 275 } else { 280 });
        }
        275 => {
            // v454[0] = &dword_0 + 3;
            // v454[1] = aKrAppPlayIoui;
            // *(_QWORD *)&v455 = 18;
            l.v456 = ((l.v405 as i64) as i128);
            // src[0] = nullptr;
            // src[1] = aKrAppPlayIoui;
            // src[2] = &word_12;
            // src[3] = nullptr;
            // src[4] = MEMORY[0x201C5DF];
            // src[5] = &off_18 + 6;
            // *((_QWORD *)&v455 + 1) = 0x89800000001LL;
            // v340 = (void (__fastcall **)(void *, void **))off_32859D8;
            return Some(if (0_i64 != 2_i64) { 276 } else { 277 });
        }
        276 => {
            // v340 = (void (__fastcall **)(void *, void **))&unk_31FB288;
            return Some(277);
        }
        277 => {
            l.v341 = 0_i64;
            return Some(if (0_i64 != 2_i64) { 278 } else { 279 });
        }
        278 => {
            l.v341 = 0_i64;
            return Some(279);
        }
        279 => {
            // v340[4](v341, src);
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/25 | addr=0x631c90 | source=crates/kr-ui/src/atom.rs:? | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_631c90_part7(l: &mut Locals631C90, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            return Some(291);
        }
        281 => {
            return Some(282);
        }
        282 => {
            return Some(284);
        }
        283 => {
            l.v416 = (l.v455 as i64);
            l.v331 = (0_i64 as i128);
            l.v332 = (0_i64 as i128);
            l.v415 = (0_i64 as i128);
            l.v414 = ((l.v332 as i64) as i128);
            l.v413 = ((l.v331 as i64) as i128);
            // *(_OWORD *)v412 = *(_OWORD *)src;
            return Some(284);
        }
        284 => {
            // *(_QWORD *)&dest[8] = v416;
            l.v336 = (0_i64 as i128);
            l.v337 = (0_i64 as i128);
            // *(__m128i *)&dest[4] = _mm_load_si128(&v415);
            // *(__m128i *)dest = v337;
            l.v426 = ((l.v336 as i64) as u128);
            // *(_OWORD *)ptr = *(_OWORD *)v412;
            return Some(if (0_i64 > 1_i64) { 285 } else { 290 });
        }
        285 => {
            // v434.m128i_i64[0] = (__int64)ptr;
            // v434.m128i_i64[1] = (__int64)sub_13D2750;
            // v454[0] = &dword_0 + 2;
            // v454[1] = aKrAppPlayIoui;
            // *(_QWORD *)&v455 = 18;
            // *(_QWORD *)&v456.m128d_f64[0] = &unk_201E536;
            // *(_QWORD *)&v456.m128d_f64[1] = &v434;
            // src[0] = nullptr;
            // src[1] = aKrAppPlayIoui;
            // src[2] = &word_12;
            // src[3] = nullptr;
            // src[4] = MEMORY[0x201C5DF];
            // src[5] = &off_18 + 6;
            // *((_QWORD *)&v455 + 1) = 0x89600000001LL;
            // v338 = (void (__fastcall **)(void *, void **))off_32859D8;
            return Some(if (0_i64 != 2_i64) { 286 } else { 287 });
        }
        286 => {
            // v338 = (void (__fastcall **)(void *, void **))&unk_31FB288;
            return Some(287);
        }
        287 => {
            l.v339 = 0_i64;
            return Some(if (0_i64 != 2_i64) { 288 } else { 289 });
        }
        288 => {
            l.v339 = 0_i64;
            return Some(289);
        }
        289 => {
            // v338[4](v339, src);
            return Some(290);
        }
        290 => {
            // sub_62D220(ptr);
            return Some(291);
        }
        291 => {
            l.v330 = (l.v330 as i64).wrapping_add(4_i64);
            return Some(if (l.v328 == l.v330) { 292 } else { 294 });
        }
        292 => {
            return Some(262);
        }
        293 => {
            return Some(294);
        }
        294 => {
            return Some(267);
        }
        295 => {
            return Some(296);
        }
        296 => {
            l.v440 = 0_i64;
            l.v420 = (l.v420 as i64).wrapping_add(16_i64);
            l.v437 = (((l.v76 as i64).wrapping_add(3072_i64)) as u64);
            l.v93 = l.src;
            l.v94 = l.v69;
            return Some(297);
        }
        297 => {
            l.v404 = l.v94;
            l.v95 = 0_i64;
            // sub_116D280(v93, v76, v95, aSrc, 3);
            // _R12 = (unsigned __int64)src[0];
            l.v367 = (l.v7 as i64);
            return Some(if (0_i64 != -1_i64) { 298 } else { 307 });
        }
        298 => {
            return Some(if (0_i64 != 0_i64) { 299 } else { 304 });
        }
        299 => {
            l.n = 0_i64;
            l.s2 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 300 } else { 302 });
        }
        300 => {
            return Some(415);
        }
        301 => {
            return Some(302);
        }
        302 => {
            return Some(315);
        }
        303 => {
            return Some(304);
        }
        304 => {
            return Some(if (0_i64 != 0_i64) { 305 } else { 306 });
        }
        305 => {
            // free(src[1]);
            return Some(306);
        }
        306 => {
            return Some(307);
        }
        307 => {
            l.v96 = ((l.v95 & 16777215_i64) as u64);
            l.v97 = (0_i64 as u64);
            return Some(if ((l.v97 as i64) <= (l.v96 as i64)) { 308 } else { 310 });
        }
        308 => {
            return Some(309);
        }
        309 => {
            panic!("index out of bounds");
            return Some(310);
        }
        310 => {
            l.v98 = 0_i64;
            l.v99 = 0_i64;
            return Some(if (l.v99 == 0_i64) { 311 } else { 356 });
        }
        311 => {
            // _R12 = -1;
            l.v93 = l.src;
            return Some(if (0_i64 == 0_i64) { 312 } else { 314 });
        }
        312 => {
            return Some(415);
        }
        313 => {
            return Some(314);
        }
        314 => {
            return Some(315);
        }
        315 => {
            l.v112 = (0_i64 as u64);
            l.v114 = 0_i64;
            l.v115 = 0_i64;
            l.v116 = (0_i64 as i128);
            l.v117 = (0_i64 as i128);
            return Some(316);
        }
        316 => {
            return Some(if true { 317 } else { 325 });
        }
        317 => {
            l.v119 = ((l.v115 & (l.v112 as i64)) as u64);
            l.v120 = (0_i64 as i128);
            // _EDI = _mm_movemask_epi8(_mm_cmpeq_epi8(v120, v117));
            return Some(if (0_i64 != 0_i64) { 318 } else { 320 });
        }
        318 => {
            return Some(325);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/25 | addr=0x631c90 | source=crates/kr-ui/src/atom.rs:? | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_631c90_part8(l: &mut Locals631C90, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            return Some(if (0_i64 != 0_i64) { 322 } else { 324 });
        }
        322 => {
            return Some(415);
        }
        323 => {
            return Some(324);
        }
        324 => {
            l.v112 = ((l.i.wrapping_add(((l.v119 as i64).wrapping_add(16_i64)))) as u64);
            return Some(316);
        }
        325 => {
            return Some(326);
        }
        326 => {
            return Some(if true { 327 } else { 334 });
        }
        327 => {
            // __asm { tzcnt   r8d, edi }
            l.v122 = (-288_i64.wrapping_mul((l.v115 & ((l.v119 as i64).wrapping_add(0_i64)))));
            return Some(if (l.v95 == 0_i64) { 328 } else { 330 });
        }
        328 => {
            return Some(334);
        }
        329 => {
            return Some(330);
        }
        330 => {
            // _R8 = (unsigned int)(_EDI - 1);
            // LOWORD(_R8) = _EDI & (_EDI - 1);
            // _EDI = _R8;
            return Some(if (0_i64 == 0_i64) { 331 } else { 333 });
        }
        331 => {
            return Some(321);
        }
        332 => {
            return Some(333);
        }
        333 => {
            return Some(326);
        }
        334 => {
            return Some(if (0_i64 != -1_i64) { 335 } else { 339 });
        }
        335 => {
            l.v123 = (l.v122.wrapping_add(l.v114));
            return Some(if ((0_i64 == l.n) && (0_i64 == 0_i64)) { 336 } else { 338 });
        }
        336 => {
            return Some(415);
        }
        337 => {
            return Some(338);
        }
        338 => {
            return Some(339);
        }
        339 => {
            // sub_61FBF0(ptr, v392, (unsigned int)v95);
            return Some(if ((0_i64 & 0xFFFF_FFFF_i64) == -1_i64) { 340 } else { 342 });
        }
        340 => {
            return Some(415);
        }
        341 => {
            return Some(342);
        }
        342 => {
            l.v381 = 0_i64;
            l.v124 = l.v93;
            l.v125 = l.v95;
            l.v126 = l.v124;
            // memcpy: memcpy(v124, ptr, 0x118u);
            l.v127 = l.v462;
            l.v128 = l.v463;
            l.v129 = l.v464;
            l.v462 = -1_i64;
            return Some(if ((l.a6 == 0_i64) || (l.v127 == -1_i64)) { 343 } else { 347 });
        }
        343 => {
            return Some(if ((l.v127.wrapping_sub(1_i64)) >= -2_i64) { 344 } else { 346 });
        }
        344 => {
            return Some(354);
        }
        345 => {
            return Some(346);
        }
        346 => {
            return Some(353);
        }
        347 => {
            return Some(if (((l.v465 as i64) & 1_i64) != 0_i64) { 348 } else { 349 });
        }
        348 => {
            // sub_9C7C10(a6, v466, v467);
            return Some(349);
        }
        349 => {
            // sub_9C8100(a6, v128, v129);
            return Some(if (l.v127 == 0_i64) { 350 } else { 352 });
        }
        350 => {
            return Some(354);
        }
        351 => {
            return Some(352);
        }
        352 => {
            return Some(353);
        }
        353 => {
            // free(v128);
            return Some(354);
        }
        354 => {
            // sub_119F1F0(v408, v468);
            // sub_61FD70(v126);
            l.v7 = (l.v367 as u64);
            l.v95 = l.v125;
            l.v93 = l.v126;
            // _R12 = (unsigned __int64)v381;
            return Some(415);
        }
        355 => {
            return Some(356);
        }
        356 => {
            l.v375 = l.v95;
            l.v100 = 0_i64;
            l.v101 = ((4_i64.wrapping_mul(l.v99)) as u64);
            l.v102 = 0_i64;
            return Some(if (l.v102 == 0_i64) { 357 } else { 359 });
        }
        357 => {
            panic!("allocation failed");
            return Some(949);
        }
        358 => {
            return Some(359);
        }
        359 => {
            l.v103 = l.v102;
            // memcpy: memcpy(v102, v100, v101);
            l.v104 = 0_i64;
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/25 | addr=0x631c90 | source=crates/kr-ui/src/atom.rs:? | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_631c90_part9(l: &mut Locals631C90, pc: usize) -> Option<usize> {
    match pc {
        360 => {
            return Some(if (2_i64 != 0_i64) { 361 } else { 405 });
        }
        361 => {
            l.v105 = (0_i64 as u32);
            l.v96 = (((l.v105 as i64) & 16777215_i64) as u64);
            l.v97 = (0_i64 as u64);
            return Some(if ((l.v97 as i64) <= (l.v96 as i64)) { 362 } else { 364 });
        }
        362 => {
            return Some(309);
        }
        363 => {
            return Some(364);
        }
        364 => {
            l.v106 = (0_i64 as u64);
            return Some(if (0_i64 == 0_i64) { 365 } else { 370 });
        }
        365 => {
            l.v107 = (0_i64 as i32);
            return Some(if (0_i64 <= 1073741821_i64) { 366 } else { 368 });
        }
        366 => {
            return Some(374);
        }
        367 => {
            return Some(368);
        }
        368 => {
            return Some(380);
        }
        369 => {
            return Some(370);
        }
        370 => {
            // sub_1DC991();
            l.v107 = (0_i64 as i32);
            return Some(if (0_i64 > 1073741821_i64) { 371 } else { 373 });
        }
        371 => {
            return Some(380);
        }
        372 => {
            return Some(373);
        }
        373 => {
            return Some(374);
        }
        374 => {
            return Some(if ((l.v107 as i64) == 0_i64) { 375 } else { 379 });
        }
        375 => {
            return Some(if (0_i64 != 0_i64) { 376 } else { 378 });
        }
        376 => {
            return Some(382);
        }
        377 => {
            return Some(378);
        }
        378 => {
            return Some(384);
        }
        379 => {
            return Some(380);
        }
        380 => {
            // sub_220380(&dword_3285368);
            return Some(if (0_i64 != 0_i64) { 381 } else { 383 });
        }
        381 => {
            return Some(382);
        }
        382 => {
            // src[0] = &qword_3285378;
            // src[1] = &dword_3285368;
            panic!("runtime panic");
            return Some(383);
        }
        383 => {
            return Some(384);
        }
        384 => {
            return Some(if (0_i64 <= (l.v106 as i64)) { 385 } else { 386 });
        }
        385 => {
            panic!("index out of bounds");
            return Some(386);
        }
        386 => {
            l.v108 = (16_i64.wrapping_mul((l.v106 as i64)));
            l.v109 = 0_i64;
            l.v110 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 387 } else { 392 });
        }
        387 => {
            l.v111 = l.v109;
            // sub_224BC0(&dword_3285368);
            l.v109 = l.v111;
            l.v76 = ((l.v374 as i64) as u64);
            return Some(if (l.v110 == 6_i64) { 388 } else { 390 });
        }
        388 => {
            return Some(396);
        }
        389 => {
            return Some(390);
        }
        390 => {
            return Some(398);
        }
        391 => {
            return Some(392);
        }
        392 => {
            l.v76 = ((l.v374 as i64) as u64);
            return Some(if (l.v110 != 6_i64) { 393 } else { 395 });
        }
        393 => {
            return Some(398);
        }
        394 => {
            return Some(395);
        }
        395 => {
            return Some(396);
        }
        396 => {
            return Some(if ((0_i64 != 0_i64) || (0_i64 == -1_i64)) { 397 } else { 403 });
        }
        397 => {
            return Some(398);
        }
        398 => {
            l.v104 = (l.v104 as i64).wrapping_add(4_i64);
            return Some(if ((l.v101 as i64) == l.v104) { 399 } else { 401 });
        }
        399 => {
            // _R12 = -1;
            return Some(411);
        }
        _ => None,
    }
}

// split-helper 11/25 | addr=0x631c90 | source=crates/kr-ui/src/atom.rs:? | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_631c90_part10(l: &mut Locals631C90, pc: usize) -> Option<usize> {
    match pc {
        400 => {
            return Some(401);
        }
        401 => {
            return Some(360);
        }
        402 => {
            return Some(403);
        }
        403 => {
            return Some(405);
        }
        404 => {
            return Some(360);
        }
        405 => {
            return Some(if (0_i64 == 0_i64) { 406 } else { 410 });
        }
        406 => {
            return Some(if (0_i64 != 0_i64) { 407 } else { 408 });
        }
        407 => {
            // free(src[1]);
            return Some(408);
        }
        408 => {
            return Some(398);
        }
        409 => {
            return Some(410);
        }
        410 => {
            l.n = 0_i64;
            l.s2 = 0_i64;
            return Some(411);
        }
        411 => {
            // free(v103);
            l.v93 = l.src;
            l.v7 = (l.v367 as u64);
            l.v95 = l.v375;
            return Some(if (0_i64 != 0_i64) { 412 } else { 414 });
        }
        412 => {
            return Some(315);
        }
        413 => {
            return Some(414);
        }
        414 => {
            return Some(415);
        }
        415 => {
            // sub_11C2EA0(v93, v76, (unsigned int)v95);
            return Some(if (((0_i64 & 0xFFFF_FFFF_i64) != 1_i64) || ((0_i64 <= 0_i64) || (0_i64 <= 0_i64))) { 416 } else { 438 });
        }
        416 => {
            // sub_61FBF0(ptr, v392, (unsigned int)v95);
            return Some(if ((0_i64 & 0xFFFF_FFFF_i64) != -1_i64) { 417 } else { 429 });
        }
        417 => {
            // memcpy: memcpy(v93, ptr, 0x118u);
            l.v146 = l.v462;
            l.v147 = l.v463;
            l.v148 = l.v464;
            l.v462 = -1_i64;
            return Some(if ((l.a6 == 0_i64) || (l.v146 == -1_i64)) { 418 } else { 422 });
        }
        418 => {
            return Some(if ((l.v146.wrapping_sub(1_i64)) < -2_i64) { 419 } else { 421 });
        }
        419 => {
            return Some(426);
        }
        420 => {
            return Some(421);
        }
        421 => {
            return Some(428);
        }
        422 => {
            return Some(if (((l.v465 as i64) & 1_i64) != 0_i64) { 423 } else { 424 });
        }
        423 => {
            // sub_9C7C10(a6, v466, v467);
            return Some(424);
        }
        424 => {
            // sub_9C8100(a6, v147, v148);
            return Some(if (l.v146 != 0_i64) { 425 } else { 427 });
        }
        425 => {
            return Some(426);
        }
        426 => {
            // free(v147);
            return Some(427);
        }
        427 => {
            return Some(428);
        }
        428 => {
            // sub_119F1F0(v408, v468);
            // sub_61FD70(v93);
            l.v7 = (l.v367 as u64);
            return Some(429);
        }
        429 => {
            return Some(430);
        }
        430 => {
            l.v69 = l.v365;
            return Some(431);
        }
        431 => {
            l.v149 = l.s2;
            return Some(if ((0_i64.wrapping_sub(1_i64)) >= -2_i64) { 432 } else { 434 });
        }
        432 => {
            return Some(646);
        }
        433 => {
            return Some(434);
        }
        434 => {
            return Some(435);
        }
        435 => {
            // free(v149);
            return Some(436);
        }
        436 => {
            l.v69 = l.v365;
            return Some(646);
        }
        437 => {
            return Some(438);
        }
        438 => {
            // sub_116D280(v93, v76, (unsigned int)v95, aDataKrRestart, 15);
            l.v130 = 0_i64;
            return Some(if (0_i64 == -1_i64) { 439 } else { 440 });
        }
        439 => {
            l.v130 = 0_i64;
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/25 | addr=0x631c90 | source=crates/kr-ui/src/atom.rs:? | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_631c90_part11(l: &mut Locals631C90, pc: usize) -> Option<usize> {
    match pc {
        440 => {
            l.v401 = l.v130;
            l.v131 = 0_i64;
            return Some(if (0_i64 == -1_i64) { 441 } else { 442 });
        }
        441 => {
            l.v131 = (0_i64.wrapping_add(1_i64));
            return Some(442);
        }
        442 => {
            l.v382 = l.v131;
            l.v132 = 0_i64;
            return Some(if (0_i64 == -1_i64) { 443 } else { 444 });
        }
        443 => {
            l.v132 = 0_i64;
            return Some(444);
        }
        444 => {
            // sub_116D280(v93, v76, (unsigned int)v95, aLoop, 4);
            l.v397 = 0_i64;
            return Some(if (0_i64 > 0_i64) { 445 } else { 446 });
        }
        445 => {
            // free(src[1]);
            return Some(446);
        }
        446 => {
            l.v133 = (0_i64 as u64);
            l.v372 = l.v132;
            return Some(if ((l.v133 as i64) == 0_i64) { 447 } else { 449 });
        }
        447 => {
            return Some(511);
        }
        448 => {
            return Some(449);
        }
        449 => {
            l.v134 = (0_i64 as u64);
            l.v136 = ((l.v76 as i64) as u64);
            l.v137 = 0_i64;
            l.v138 = 0_i64;
            l.v139 = (0_i64 as i128);
            l.v140 = (0_i64 as i128);
            return Some(450);
        }
        450 => {
            return Some(if true { 451 } else { 459 });
        }
        451 => {
            l.v142 = ((l.v138 & (l.v134 as i64)) as u64);
            l.v143 = (0_i64 as i128);
            // _ESI = _mm_movemask_epi8(_mm_cmpeq_epi8(v143, v140));
            return Some(if (0_i64 != 0_i64) { 452 } else { 454 });
        }
        452 => {
            return Some(459);
        }
        453 => {
            return Some(454);
        }
        454 => {
            return Some(455);
        }
        455 => {
            return Some(if (0_i64 != 0_i64) { 456 } else { 458 });
        }
        456 => {
            return Some(470);
        }
        457 => {
            return Some(458);
        }
        458 => {
            l.v134 = ((l.j.wrapping_add(((l.v142 as i64).wrapping_add(16_i64)))) as u64);
            return Some(450);
        }
        459 => {
            return Some(460);
        }
        460 => {
            return Some(if true { 461 } else { 468 });
        }
        461 => {
            // __asm { tzcnt   edi, esi }
            l.v145 = (-288_i64.wrapping_mul((l.v138 & ((l.v142 as i64).wrapping_add(0_i64)))));
            return Some(if (l.v95 == 0_i64) { 462 } else { 464 });
        }
        462 => {
            return Some(468);
        }
        463 => {
            return Some(464);
        }
        464 => {
            // _RDI = (unsigned int)(_ESI - 1);
            // LOWORD(_RDI) = _ESI & (_ESI - 1);
            // _ESI = _RDI;
            return Some(if (0_i64 == 0_i64) { 465 } else { 467 });
        }
        465 => {
            return Some(455);
        }
        466 => {
            return Some(467);
        }
        467 => {
            return Some(460);
        }
        468 => {
            l.v8 = (l.v145.wrapping_add(l.v137));
            return Some(if ((0_i64 == l.v132) && (0_i64 == 0_i64)) { 469 } else { 472 });
        }
        469 => {
            return Some(470);
        }
        470 => {
            l.v76 = ((l.v374 as i64) as u64);
            return Some(517);
        }
        471 => {
            return Some(472);
        }
        472 => {
            return Some(if (l.v132 != 0_i64) { 473 } else { 483 });
        }
        473 => {
            l.v150 = 0_i64;
            l.v151 = (l.v132 as u64);
            return Some(if (l.v150 != 0_i64) { 474 } else { 479 });
        }
        474 => {
            l.v152 = l.v150;
            // memcpy: memcpy(v150, v382, v151);
            l.v376 = l.v95;
            return Some(if (0_i64 != 0_i64) { 475 } else { 477 });
        }
        475 => {
            return Some(487);
        }
        476 => {
            return Some(477);
        }
        477 => {
            return Some(489);
        }
        478 => {
            return Some(479);
        }
        479 => {
            panic!("allocation failed");
            return Some(480);
        }
        _ => None,
    }
}

// split-helper 13/25 | addr=0x631c90 | source=crates/kr-ui/src/atom.rs:? | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_631c90_part12(l: &mut Locals631C90, pc: usize) -> Option<usize> {
    match pc {
        480 => {
            panic!("allocation failed");
            return Some(481);
        }
        481 => {
            // sub_10B1E90(v7, _R12, *(double *)a7.m128_u64);
            l.v10 = l.v367;
            l.v16 = (l.v365 as i32);
            return Some(81);
        }
        482 => {
            return Some(483);
        }
        483 => {
            return Some(485);
        }
        484 => {
            return Some(81);
        }
        485 => {
            l.v152 = 1_i64;
            l.v376 = l.v95;
            return Some(if (0_i64 != 0_i64) { 486 } else { 488 });
        }
        486 => {
            return Some(487);
        }
        487 => {
            // free((void *)v8[-10].m128i_i64[0]);
            return Some(488);
        }
        488 => {
            return Some(489);
        }
        489 => {
            // v8[-11].m128i_i64[1] = v372;
            // v8[-10].m128i_i64[0] = v152;
            // v8[-10].m128i_i64[1] = v372;
            // v8[-1].m128i_i8[12] = 0;
            l.v153 = 0_i64;
            l.v154 = 0_i64;
            l.v155 = 0_i64;
            l.v156 = (0_i64 as i32);
            l.v157 = 0_i64;
            l.v158 = 0_i64;
            // v8[-9].m128i_i64[0] = -1;
            return Some(if ((l.a6 == 0_i64) || (l.v153 == -1_i64)) { 490 } else { 494 });
        }
        490 => {
            return Some(if ((l.v153.wrapping_sub(1_i64)) < -2_i64) { 491 } else { 493 });
        }
        491 => {
            return Some(498);
        }
        492 => {
            return Some(493);
        }
        493 => {
            return Some(500);
        }
        494 => {
            return Some(if (((l.v156 as i64) & 1_i64) != 0_i64) { 495 } else { 496 });
        }
        495 => {
            // sub_9C7C10(a6, v157, v158);
            return Some(496);
        }
        496 => {
            // sub_9C8100(a6, v154, v155);
            return Some(if (l.v153 != 0_i64) { 497 } else { 499 });
        }
        497 => {
            return Some(498);
        }
        498 => {
            // free(v154);
            return Some(499);
        }
        499 => {
            return Some(500);
        }
        500 => {
            l.v159 = 0_i64;
            l.v160 = 6_i64;
            return Some(if (l.v159 != 0_i64) { 501 } else { 508 });
        }
        501 => {
            return Some(if (0_i64 > 0_i64) { 502 } else { 506 });
        }
        502 => {
            l.v161 = 0_i64;
            return Some(if (l.v161 != -1_i64) { 503 } else { 504 });
        }
        503 => {
            l.v439 = l.v162;
            l.v438 = l.v161;
            l.v160 = 0_i64;
            return Some(504);
        }
        504 => {
            return Some(509);
        }
        505 => {
            return Some(506);
        }
        506 => {
            return Some(507);
        }
        507 => {
            panic!("BUG()");
            return Some(508);
        }
        508 => {
            return Some(509);
        }
        509 => {
            // sub_6204E0(&v8[-18].m128i_u64[1]);
            // v8[-18].m128i_i64[1] = v160;
            // v8[-17].m128i_i64[1] = v438;
            // v8[-16].m128i_i64[0] = v439;
            // v8[-16].m128i_i64[1] = -1;
            // v8[-13].m128i_i32[2] = 0;
            // v8[-13].m128i_i8[12] = 0;
            l.v76 = ((l.v374 as i64) as u64);
            l.v133 = (0_i64 as u64);
            l.v95 = l.v376;
            return Some(if ((l.v133 as i64) == 0_i64) { 510 } else { 516 });
        }
        510 => {
            l.v7 = (l.v367 as u64);
            return Some(511);
        }
        511 => {
            l.v93 = l.src;
            return Some(if (0_i64 != -1_i64) { 512 } else { 514 });
        }
        512 => {
            return Some(537);
        }
        513 => {
            return Some(514);
        }
        514 => {
            return Some(531);
        }
        515 => {
            return Some(516);
        }
        516 => {
            return Some(517);
        }
        517 => {
            l.v163 = 0_i64;
            l.size = (0_i64 as u64);
            l.v164 = (0_i64 as u64);
            l.v166 = 0_i64;
            l.v167 = 0_i64;
            l.v168 = (0_i64 as i128);
            l.v169 = (0_i64 as i128);
            l.v170 = 0_i64;
            return Some(518);
        }
        518 => {
            return Some(if (2_i64 != 0_i64) { 519 } else { 653 });
        }
        519 => {
            l.v171 = ((l.v167 & (l.v164 as i64)) as u64);
            l.v172 = (0_i64 as i128);
            // _EDX = _mm_movemask_epi8(_mm_cmpeq_epi8(v172, v169));
            return Some(if (0_i64 == 0_i64) { 520 } else { 651 });
        }
        _ => None,
    }
}

// split-helper 14/25 | addr=0x631c90 | source=crates/kr-ui/src/atom.rs:? | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_631c90_part13(l: &mut Locals631C90, pc: usize) -> Option<usize> {
    match pc {
        520 => {
            return Some(521);
        }
        521 => {
            return Some(if (0_i64 == 0_i64) { 522 } else { 524 });
        }
        522 => {
            l.v164 = ((l.v170.wrapping_add(((l.v171 as i64).wrapping_add(16_i64)))) as u64);
            l.v170 = (l.v170 as i64).wrapping_add(16_i64);
            return Some(518);
        }
        523 => {
            return Some(524);
        }
        524 => {
            return Some(if (0_i64 == -1_i64) { 525 } else { 527 });
        }
        525 => {
            l.v76 = ((l.v374 as i64) as u64);
            l.v93 = l.src;
            l.v7 = (l.v367 as u64);
            return Some(531);
        }
        526 => {
            return Some(527);
        }
        527 => {
            l.v76 = ((l.v374 as i64) as u64);
            l.v7 = (l.v367 as u64);
            return Some(if ((l.v133 as i64) >= 4_i64) { 528 } else { 536 });
        }
        528 => {
            l.v93 = l.src;
            return Some(if (0_i64 != 0_i64) { 529 } else { 530 });
        }
        529 => {
            // free(s2);
            return Some(530);
        }
        530 => {
            return Some(531);
        }
        531 => {
            l.v69 = l.v365;
            l.v149 = l.v382;
            return Some(if (l.v401 == 0_i64) { 532 } else { 534 });
        }
        532 => {
            return Some(646);
        }
        533 => {
            return Some(534);
        }
        534 => {
            return Some(435);
        }
        535 => {
            return Some(536);
        }
        536 => {
            return Some(537);
        }
        537 => {
            l.v391 = (0_i64 as i32);
            // *(_DWORD *)(v76 + 12440) = v391 + 1;
            // src[0] = nullptr;
            // src[1] = n;
            // src[2] = s2;
            // src[3] = n;
            // src[4] = nullptr;
            // src[5] = n;
            // v454[0] = (void *)0x2F0000002FLL;
            // LOBYTE(v454[1]) = 1;
            l.v455 = ((((l.v455 as i64) & !0xFFFF_i64) | (1_i64 & 0xFFFF_i64)) as i128);
            l.v174 = 0_i64;
            return Some(if (l.v174 != 0_i64) { 538 } else { 602 });
        }
        538 => {
            l.v176 = 0_i64;
            return Some(539);
        }
        539 => {
            return Some(540);
        }
        540 => {
            return Some(if true { 541 } else { 589 });
        }
        541 => {
            l.v177 = ((l.v175 as i64).wrapping_sub(l.v176));
            l.v178 = 0_i64;
            return Some(if (((l.v175 as i64).wrapping_sub(l.v176)) > 15_i64) { 542 } else { 571 });
        }
        542 => {
            l.v180 = ((((l.v178.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v178)) as u64);
            return Some(if ((l.v180 as i64) != 0_i64) { 543 } else { 553 });
        }
        543 => {
            l.v179 = 0_i64;
            return Some(544);
        }
        544 => {
            return Some(if (0_i64 != 63_i64) { 545 } else { 552 });
        }
        545 => {
            return Some(if ((l.v180 as i64) == 0_i64) { 546 } else { 551 });
        }
        546 => {
            l.v181 = l.v95;
            l.v182 = ((l.v177.wrapping_sub(16_i64)) as u64);
            return Some(if ((l.v180 as i64) <= (l.v177.wrapping_sub(16_i64))) { 547 } else { 549 });
        }
        547 => {
            return Some(555);
        }
        548 => {
            return Some(549);
        }
        549 => {
            return Some(560);
        }
        550 => {
            return Some(551);
        }
        551 => {
            return Some(544);
        }
        552 => {
            return Some(570);
        }
        553 => {
            l.v181 = l.v95;
            l.v182 = ((l.v177.wrapping_sub(16_i64)) as u64);
            l.v180 = (0_i64 as u64);
            return Some(554);
        }
        554 => {
            return Some(555);
        }
        555 => {
            return Some(if ((((0_i64 ^ 4557430888798830399_i64) | (72340172838076672_i64.wrapping_sub((0_i64 ^ 4557430888798830399_i64)))) & ((0_i64 | (72340172838076672_i64.wrapping_sub((0_i64 ^ 4557430888798830399_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 556 } else { 558 });
        }
        556 => {
            return Some(559);
        }
        557 => {
            return Some(558);
        }
        558 => {
            l.v180 = ((l.v180 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v180 as i64) <= (l.v182 as i64)) { 554 } else { 559 });
        }
        559 => {
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/25 | addr=0x631c90 | source=crates/kr-ui/src/atom.rs:? | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_631c90_part14(l: &mut Locals631C90, pc: usize) -> Option<usize> {
    match pc {
        560 => {
            return Some(if (l.v177 == (l.v180 as i64)) { 561 } else { 563 });
        }
        561 => {
            return Some(596);
        }
        562 => {
            return Some(563);
        }
        563 => {
            l.v183 = 0_i64;
            l.v184 = 0_i64;
            l.v95 = l.v181;
            return Some(564);
        }
        564 => {
            return Some(if (0_i64 != 63_i64) { 565 } else { 569 });
        }
        565 => {
            return Some(if (((l.v175 as i64).wrapping_sub(((l.v180 as i64).wrapping_sub(l.v176)))) == 0_i64) { 566 } else { 568 });
        }
        566 => {
            return Some(586);
        }
        567 => {
            return Some(568);
        }
        568 => {
            return Some(564);
        }
        569 => {
            l.v179 = ((l.v180 as i64).wrapping_add(l.v184));
            return Some(570);
        }
        570 => {
            return Some(581);
        }
        571 => {
            return Some(if ((l.v175 as i64) == l.v176) { 572 } else { 574 });
        }
        572 => {
            return Some(586);
        }
        573 => {
            return Some(574);
        }
        574 => {
            l.v179 = 0_i64;
            return Some(575);
        }
        575 => {
            return Some(if (0_i64 != 63_i64) { 576 } else { 580 });
        }
        576 => {
            return Some(if (l.v177 == 0_i64) { 577 } else { 579 });
        }
        577 => {
            return Some(586);
        }
        578 => {
            return Some(579);
        }
        579 => {
            return Some(575);
        }
        580 => {
            return Some(581);
        }
        581 => {
            l.v185 = ((l.v176.wrapping_add((l.v179.wrapping_add(1_i64)))) as u64);
            l.v186 = ((l.v179.wrapping_add(l.v176)) as u64);
            return Some(if ((l.v179.wrapping_add(l.v176)) < (l.v175 as i64)) { 582 } else { 584 });
        }
        582 => {
            return Some(589);
        }
        583 => {
            return Some(584);
        }
        584 => {
            l.v176 = (l.v176 as i64).wrapping_add((l.v179.wrapping_add(1_i64)));
            return Some(if ((l.v185 as i64) > (l.v175 as i64)) { 585 } else { 588 });
        }
        585 => {
            return Some(586);
        }
        586 => {
            l.v181 = l.v95;
            return Some(596);
        }
        587 => {
            return Some(588);
        }
        588 => {
            return Some(540);
        }
        589 => {
            l.v187 = (0_i64 as i8);
            return Some(if ((l.v187 as i64) == 63_i64) { 590 } else { 592 });
        }
        590 => {
            return Some(593);
        }
        591 => {
            return Some(592);
        }
        592 => {
            l.v176 = (l.v176 as i64).wrapping_add((l.v179.wrapping_add(1_i64)));
            return Some(if ((l.v185 as i64) <= (l.v175 as i64)) { 539 } else { 593 });
        }
        593 => {
            l.v181 = l.v95;
            return Some(if ((l.v187 as i64) == 63_i64) { 594 } else { 595 });
        }
        594 => {
            l.v175 = ((l.v186 as i64) as u64);
            return Some(595);
        }
        595 => {
            return Some(596);
        }
        596 => {
            return Some(if (((l.v175 as i64) == 24_i64) && (0_i64 == 0_i64)) { 597 } else { 601 });
        }
        597 => {
            // sub_618FB0(src, &unk_21066CF, 531436);
            return Some(if (0_i64 != -1_i64) { 598 } else { 600 });
        }
        598 => {
            l.sizea = 0_i64;
            l.v452 = 0_i64;
            l.v451 = (0_i64 as i128);
            l.v450 = (0_i64 as i128);
            l.v424 = 0_i64;
            l.v188 = (0_i64 as i128);
            l.v434 = (0_i64 as i128);
            l.v435 = ((l.v188 as i64) as i128);
            l.v436 = l.v452;
            l.v189 = 4_i64;
            return Some(604);
        }
        599 => {
            return Some(600);
        }
        _ => None,
    }
}

// split-helper 16/25 | addr=0x631c90 | source=crates/kr-ui/src/atom.rs:? | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_631c90_part15(l: &mut Locals631C90, pc: usize) -> Option<usize> {
    match pc {
        600 => {
            return Some(601);
        }
        601 => {
            return Some(603);
        }
        602 => {
            l.v181 = l.v95;
            return Some(603);
        }
        603 => {
            l.sizea = 0_i64;
            l.v189 = 2_i64;
            return Some(604);
        }
        604 => {
            l.v193 = (0_i64 as u64);
            return Some(if (0_i64 == 0_i64) { 605 } else { 606 });
        }
        605 => {
            // sub_182560(v392, v374 + 12424);
            return Some(606);
        }
        606 => {
            l.v194 = 0_i64;
            l.v195 = 0_i64;
            l.v196 = (((l.v193 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v197 = (0_i64 as i128);
            l.v198 = (0_i64 as i128);
            l.v199 = 0_i64;
            l.v200 = 0_i64;
            l.v95 = l.v181;
            return Some(607);
        }
        607 => {
            return Some(if (2_i64 != 0_i64) { 608 } else { 636 });
        }
        608 => {
            l.v201 = ((l.v195 & (l.v193 as i64)) as u64);
            l.v202 = (0_i64 as i128);
            // _R8D = _mm_movemask_epi8(_mm_cmpeq_epi8(v202, v198));
            return Some(if (0_i64 != 0_i64) { 609 } else { 626 });
        }
        609 => {
            return Some(610);
        }
        610 => {
            return Some(if true { 611 } else { 618 });
        }
        611 => {
            // __asm { tzcnt   r9d, r8d }
            l.v204 = (1152921504606846958_i64.wrapping_mul((l.v195 & ((l.v201 as i64).wrapping_add(0_i64)))));
            return Some(if (l.v181 == 0_i64) { 612 } else { 614 });
        }
        612 => {
            return Some(618);
        }
        613 => {
            return Some(614);
        }
        614 => {
            // _R9 = (unsigned int)(_R8D - 1);
            // LOWORD(_R9) = _R8D & (_R8D - 1);
            // _R8D = _R9;
            return Some(if (0_i64 == 0_i64) { 615 } else { 617 });
        }
        615 => {
            return Some(627);
        }
        616 => {
            return Some(617);
        }
        617 => {
            return Some(610);
        }
        618 => {
            l.v205 = 0_i64;
            // memcpy: memcpy(src, &v205[-18].m128i_u64[1], 0x118u);
            // v205[-18].m128i_i64[1] = v189;
            // v205[-17].m128i_i64[0] = (__int64)sizea;
            l.v206 = (0_i64 as i128);
            // *(const __m128i *)((char *)&v205[-17] + 8) = _mm_load_si128(&v434);
            // *(__m128i *)((char *)v205 - 248) = v206;
            // v205[-15].m128i_i64[1] = v436;
            // v205[-14].m128i_i64[0] = v424;
            // v205[-14].m128i_i64[1] = (__int64)a592c74597e8ad1;
            // v205[-13].m128i_i64[0] = 64;
            // v205[-12].m128i_i64[0] = _R12;
            // v205[-12].m128i_i64[1] = (__int64)s2;
            // v205[-11].m128i_i64[0] = (__int64)n;
            // v205[-11].m128i_i64[1] = v401;
            // v205[-10].m128i_i64[0] = (__int64)v382;
            // v205[-10].m128i_i64[1] = v372;
            // v205[-9].m128i_i64[0] = -1;
            // v205[-4].m128i_i32[1] = -1;
            // v205[-1].m128i_i64[0] = 0;
            // v205[-1].m128i_i32[2] = v391 + 1000000;
            // v205[-1].m128i_i8[12] = 0;
            l.v93 = l.src;
            l.v95 = l.v181;
            return Some(if ((0_i64 & 0xFFFF_FFFF_i64) != -1_i64) { 619 } else { 620 });
        }
        619 => {
            // sub_61FD70(src);
            return Some(620);
        }
        620 => {
            l.v76 = ((l.v374 as i64) as u64);
            return Some(if (0_i64 == 0_i64) { 621 } else { 623 });
        }
        621 => {
            return Some(645);
        }
        622 => {
            return Some(623);
        }
        623 => {
            return Some(624);
        }
        624 => {
            l.v190 = (0_i64 as u64);
            l.v163 = 0_i64;
            l.v166 = 0_i64;
            l.v167 = 0_i64;
            l.v390 = (0_i64 as i8);
            return Some(663);
        }
        625 => {
            return Some(626);
        }
        626 => {
            return Some(627);
        }
        627 => {
            return Some(if (l.v199 != 1_i64) { 628 } else { 634 });
        }
        628 => {
            // _RDX = (unsigned int)_mm_movemask_epi8(v202);
            return Some(if (0_i64 != 0_i64) { 629 } else { 631 });
        }
        629 => {
            // __asm { tzcnt   edx, edx }
            // _RDX = v195 & (v201 + _RDX);
            return Some(636);
        }
        630 => {
            return Some(631);
        }
        631 => {
            l.v199 = 0_i64;
            return Some(632);
        }
        632 => {
            l.v193 = ((l.v200.wrapping_add(((l.v201 as i64).wrapping_add(16_i64)))) as u64);
            l.v200 = (l.v200 as i64).wrapping_add(16_i64);
            return Some(607);
        }
        633 => {
            return Some(634);
        }
        634 => {
            return Some(636);
        }
        635 => {
            return Some(607);
        }
        636 => {
            return Some(if (0_i64 == 0_i64) { 637 } else { 639 });
        }
        637 => {
            l.v199 = 1_i64;
            return Some(632);
        }
        638 => {
            return Some(639);
        }
        639 => {
            l.v207 = (0_i64 as i8);
            return Some(if ((l.v207 as i64) >= 0_i64) { 640 } else { 641 });
        }
        _ => None,
    }
}

// split-helper 17/25 | addr=0x631c90 | source=crates/kr-ui/src/atom.rs:? | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_631c90_part16(l: &mut Locals631C90, pc: usize) -> Option<usize> {
    match pc {
        640 => {
            // _RDX = (unsigned int)_mm_movemask_epi8(_mm_load_si128(v194));
            // __asm { tzcnt   edx, edx }
            l.v207 = (0_i64 as i8);
            return Some(641);
        }
        641 => {
            // v194->m128i_i8[_RDX] = v196;
            // v194[1].m128i_i8[v195 & (_RDX - 16)] = v196;
            // *(__m128i *)(v374 + 12408) = _mm_sub_epi64( _mm_loadu_si128((const __m128i *)(v374 + 12408)), (__m128i)_mm_shuffle_pd( (__m128d)_mm_cvtsi...
            l.v208 = (1152921504606846958_i64.wrapping_mul(0_i64));
            // v194[v208 - 18].m128i_i32[0] = v181;
            // *((_QWORD *)&v194[v208 - 17] - 1) = v189;
            // v194[v208 - 17].m128i_i64[0] = (__int64)sizea;
            l.v209 = (0_i64 as i128);
            // *(const __m128i *)((char *)&v194[v208 - 16] - 8) = _mm_load_si128(&v434);
            // *(__m128i *)((char *)&v194[v208 - 15] - 8) = v209;
            // *((_QWORD *)&v194[v208 - 14] - 1) = v436;
            // v194[v208 - 14].m128i_i64[0] = v424;
            // *((_QWORD *)&v194[v208 - 13] - 1) = a592c74597e8ad1;
            // v194[v208 - 13].m128i_i64[0] = 64;
            // v194[v208 - 12].m128i_i64[0] = _R12;
            // *((_QWORD *)&v194[v208 - 11] - 1) = s2;
            // v194[v208 - 11].m128i_i64[0] = (__int64)n;
            // *((_QWORD *)&v194[v208 - 10] - 1) = v401;
            // v194[v208 - 10].m128i_i64[0] = (__int64)v382;
            // *((_QWORD *)&v194[v208 - 9] - 1) = v372;
            // v194[v208 - 9].m128i_i64[0] = -1;
            // *((_DWORD *)&v194[v208 - 3] - 3) = -1;
            // v194[v208 - 1].m128i_i64[0] = 0;
            // v194[v208 - 1].m128i_i32[2] = v391 + 1000000;
            // v194[v208 - 1].m128i_i8[12] = 0;
            l.v93 = l.src;
            l.v76 = ((l.v374 as i64) as u64);
            return Some(if (0_i64 != 0_i64) { 642 } else { 644 });
        }
        642 => {
            return Some(624);
        }
        643 => {
            return Some(644);
        }
        644 => {
            return Some(645);
        }
        645 => {
            l.v69 = l.v365;
            l.v7 = (l.v367 as u64);
            return Some(646);
        }
        646 => {
            l.v94 = (l.v404.wrapping_add(1_i64));
            return Some(if ((l.v404.wrapping_add(1_i64)) == l.v440) { 647 } else { 649 });
        }
        647 => {
            return Some(257);
        }
        648 => {
            return Some(649);
        }
        649 => {
            return Some(297);
        }
        650 => {
            return Some(651);
        }
        651 => {
            return Some(653);
        }
        652 => {
            return Some(518);
        }
        653 => {
            return Some(654);
        }
        654 => {
            return Some(if true { 655 } else { 662 });
        }
        655 => {
            // __asm { tzcnt   esi, edx }
            l.v390 = (1_i64 as i8);
            return Some(if (l.v95 == 0_i64) { 656 } else { 658 });
        }
        656 => {
            return Some(662);
        }
        657 => {
            return Some(658);
        }
        658 => {
            // _RSI = (unsigned int)(_EDX - 1);
            // LOWORD(_RSI) = _EDX & (_EDX - 1);
            // _EDX = _RSI;
            return Some(if (0_i64 == 0_i64) { 659 } else { 661 });
        }
        659 => {
            return Some(521);
        }
        660 => {
            return Some(661);
        }
        661 => {
            return Some(654);
        }
        662 => {
            l.v93 = l.src;
            l.v190 = ((l.size as i64) as u64);
            return Some(663);
        }
        663 => {
            l.v210 = (0_i64 as u64);
            l.v212 = (0_i64 as i128);
            l.v213 = (0_i64 as i128);
            l.v214 = 0_i64;
            l.v69 = l.v365;
            l.v7 = (l.v367 as u64);
            return Some(664);
        }
        664 => {
            return Some(if true { 665 } else { 673 });
        }
        665 => {
            l.v215 = ((l.v167 & (l.v210 as i64)) as u64);
            l.v216 = (0_i64 as i128);
            // _EDX = _mm_movemask_epi8(_mm_cmpeq_epi8(v216, v213));
            return Some(if (0_i64 != 0_i64) { 666 } else { 668 });
        }
        666 => {
            return Some(673);
        }
        667 => {
            return Some(668);
        }
        668 => {
            return Some(669);
        }
        669 => {
            return Some(if (0_i64 != 0_i64) { 670 } else { 672 });
        }
        670 => {
            l.v76 = ((l.v374 as i64) as u64);
            return Some(804);
        }
        671 => {
            return Some(672);
        }
        672 => {
            l.v210 = ((l.v214.wrapping_add(((l.v215 as i64).wrapping_add(16_i64)))) as u64);
            l.v214 = (l.v214 as i64).wrapping_add(16_i64);
            return Some(664);
        }
        673 => {
            return Some(674);
        }
        674 => {
            return Some(if true { 675 } else { 682 });
        }
        675 => {
            // __asm { tzcnt   esi, edx }
            l.v218 = (-288_i64.wrapping_mul((l.v167 & ((l.v215 as i64).wrapping_add(0_i64)))));
            return Some(if (l.v95 == 0_i64) { 676 } else { 678 });
        }
        676 => {
            return Some(682);
        }
        677 => {
            return Some(678);
        }
        678 => {
            // _RSI = (unsigned int)(_EDX - 1);
            // LOWORD(_RSI) = _EDX & (_EDX - 1);
            // _EDX = _RSI;
            l.v69 = l.v365;
            return Some(if (0_i64 == 0_i64) { 679 } else { 681 });
        }
        679 => {
            return Some(669);
        }
        _ => None,
    }
}

// split-helper 18/25 | addr=0x631c90 | source=crates/kr-ui/src/atom.rs:? | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_631c90_part17(l: &mut Locals631C90, pc: usize) -> Option<usize> {
    match pc {
        680 => {
            return Some(681);
        }
        681 => {
            return Some(674);
        }
        682 => {
            l.v219 = (l.v218.wrapping_add(l.v166));
            l.v220 = ((l.v219.wrapping_sub(280_i64)) as u64);
            l.v221 = 0_i64;
            l.v76 = ((l.v374 as i64) as u64);
            l.v373 = l.v219;
            return Some(if (l.v221 != 4_i64) { 683 } else { 685 });
        }
        683 => {
            return Some(746);
        }
        684 => {
            return Some(685);
        }
        685 => {
            l.v69 = l.v365;
            l.v222 = (0_i64 as f64);
            return Some(if (0_i64 != 2_i64) { 686 } else { 688 });
        }
        686 => {
            return Some(804);
        }
        687 => {
            return Some(688);
        }
        688 => {
            l.v223 = 0_i64;
            l.v224 = (2_i64 as i8);
            return Some(if ((0_i64 == 2_i64) && (0_i64 == 0_i64)) { 689 } else { 718 });
        }
        689 => {
            l.sizeb = ((l.v219.wrapping_sub(280_i64)) as u64);
            l.v377 = l.v95;
            l.v395 = 0_i64;
            l.v399 = (0_i64 as u64);
            l.v225 = 0_i64;
            l.v226 = 0_i64;
            l.v227 = (0_i64 as u64);
            l.v428 = (0_i64 as i8);
            l.v426 = (0_i64 as u128);
            // *(_OWORD *)ptr = xmmword_1FC1A80;
            // memset: memset(dest, 0, sizeof(dest));
            return Some(if ((l.v227 as i64) >= 64_i64) { 690 } else { 691 });
        }
        690 => {
            l.v228 = 0_i64;
            // *(_QWORD *)dest = v227 >> 6;
            // sub_177E280(ptr, v226, v227 >> 6);
            // memcpy: memcpy(&dest[2], v228, v227 & 0x3F);
            l.v227 = ((((l.v227 as i64) & !0xFF_i64) | (((l.v227 as i64) & 63_i64) & 0xFF_i64)) as u64);
            return Some(692);
        }
        691 => {
            // memcpy: memcpy(&dest[2], v226, v227);
            return Some(692);
        }
        692 => {
            l.v428 = ((l.v227 as i64) as i8);
            l.v457 = (0_i64 as u64);
            l.v458 = ((l.v227 as i64) as i8);
            l.v459 = ((l.v429 as i64) as i32);
            l.v460 = ((l.v430 as i64) as i16);
            l.v461 = ((l.v431 as i64) as i8);
            l.v229 = (0_i64 as i128);
            // *(_OWORD *)&src[4] = *(_OWORD *)dest;
            l.v456 = (0_i64 as i128);
            l.v455 = (0_i64 as i128);
            // *(__m128i *)v454 = v229;
            // *(_OWORD *)&src[2] = v426;
            // *(_OWORD *)src = *(_OWORD *)ptr;
            l.v230 = (0_i64 as u64);
            // *((_BYTE *)&src[5] + (unsigned __int8)v227) = 0x80;
            return Some(if (((l.v227 as i64) == 63_i64) || (0_i64 <= 7_i64)) { 693 } else { 694 });
        }
        693 => {
            // sub_177E280(src, &src[5], 1);
            l.v414 = (0_i64 as i128);
            l.v413 = (0_i64 as i128);
            // *(_OWORD *)v412 = 0;
            // v415.m128i_i64[0] = 0;
            // v415.m128i_i64[1] = v230;
            l.v231 = l.v412;
            return Some(695);
        }
        694 => {
            l.v457 = ((l.v230 as i64) as u64);
            l.v231 = 0_i64;
            return Some(695);
        }
        695 => {
            // sub_177E280(src, v231, 1);
            l.v232 = (0_i64 as i128);
            l.v233 = (0_i64 as i128);
            // *(__m128i *)v412 = _mm_packus_epi16( _mm_shufflehi_epi16(_mm_shufflelo_epi16(_mm_unpacklo_epi8(v232, (__m128i)0LL), 27), 27), _mm_shuffle...
            l.v413 = (0_i64 as i128);
            // ptr[0] = v412;
            // src[0] = ptr;
            // src[1] = sub_1C89140;
            // sub_30D440(&v432, &unk_1FB5E00, src);
            return Some(if (0_i64 != -1_i64) { 696 } else { 714 });
        }
        696 => {
            l.v234 = l.v433;
            // *(_QWORD *)&v426 = v433;
            // *(__m128i *)ptr = _mm_loadu_si128(&v432);
            l.v235 = 1_i64;
            return Some(697);
        }
        697 => {
            return Some(if true { 698 } else { 711 });
        }
        698 => {
            l.v441 = (l.v412.wrapping_add(l.v235));
            // v444[0] = &v441;
            // v444[1] = sub_1C89140;
            // sub_30D440(src, &unk_1FB5E00, v444);
            l.v236 = (0_i64 as i128);
            l.v237 = (0_i64 as u64);
            return Some(if (0_i64 > (0_i64.wrapping_sub(l.v234))) { 699 } else { 701 });
        }
        699 => {
            return Some(711);
        }
        700 => {
            return Some(701);
        }
        701 => {
            return Some(if (0_i64 != 0_i64) { 702 } else { 704 });
        }
        702 => {
            return Some(712);
        }
        703 => {
            return Some(704);
        }
        704 => {
            return Some(705);
        }
        705 => {
            l.v234 = (l.v234 as i64).wrapping_add((l.v237 as i64));
            // *(_QWORD *)&v426 = v234;
            return Some(if ((l.v236 as i64) != 0_i64) { 706 } else { 707 });
        }
        706 => {
            // free(*((void **)&v236 + 1));
            return Some(707);
        }
        707 => {
            l.v235 = (l.v235 as i64).wrapping_add(1_i64) as i64;
            l.v93 = l.src;
            return Some(if (l.v235 == 32_i64) { 708 } else { 710 });
        }
        708 => {
            l.v238 = 0_i64;
            l.v239 = (0_i64 != 0_i64);
            return Some(715);
        }
        709 => {
            return Some(710);
        }
        710 => {
            return Some(697);
        }
        711 => {
            // sub_18AE00(ptr, v234, src[2], 1, 1);
            l.v234 = (l.v426 as i64);
            return Some(712);
        }
        712 => {
            // memcpy: memcpy((char *)ptr[1] + v234, *((const void **)&v236 + 1), v237);
            return Some(705);
        }
        713 => {
            return Some(714);
        }
        714 => {
            l.v239 = (1_i64 != 0_i64);
            l.v238 = (0_i64.wrapping_add(1_i64));
            l.v234 = 0_i64;
            return Some(715);
        }
        715 => {
            l.v224 = (0_i64 as i8);
            l.v219 = l.v373;
            l.v220 = ((l.sizeb as i64) as u64);
            return Some(if (!((l.v239 as i64) != 0_i64)) { 716 } else { 717 });
        }
        716 => {
            // free(v238);
            l.v219 = l.v373;
            return Some(717);
        }
        717 => {
            l.v7 = (l.v367 as u64);
            l.v95 = l.v377;
            return Some(718);
        }
        718 => {
            // sub_990310(a5, *(_QWORD *)(*(_QWORD *)(v219 - 224) + 32LL) + 16LL, *(_QWORD *)(*(_QWORD *)(v219 - 224) + 40LL), v222);
            l.v219 = l.v373;
            // v456.m128d_f64[0] = *(double *)(v220 + 80);
            l.v455 = (0_i64 as i128);
            l.v240 = (0_i64 as i128);
            l.v241 = (0_i64 as i128);
            l.v242 = (0_i64 as i128);
            // *(__m128i *)v454 = _mm_loadu_si128((const __m128i *)(v220 + 48));
            // *(__m128i *)&src[4] = v242;
            // *(__m128i *)&src[2] = v241;
            // *(_OWORD *)src = v240;
            // *(_QWORD *)(v373 - 280) = 6;
            return Some(if (0_i64 != 0_i64) { 719 } else { 724 });
        }
        719 => {
            // sub_6204E0(src);
            return Some(if ((l.v390 as i64) == 0_i64) { 720 } else { 722 });
        }
        _ => None,
    }
}

// split-helper 19/25 | addr=0x631c90 | source=crates/kr-ui/src/atom.rs:? | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_631c90_part18(l: &mut Locals631C90, pc: usize) -> Option<usize> {
    match pc {
        720 => {
            l.v76 = ((l.v374 as i64) as u64);
            return Some(436);
        }
        721 => {
            return Some(722);
        }
        722 => {
            l.v76 = ((l.v374 as i64) as u64);
            return Some(834);
        }
        723 => {
            return Some(724);
        }
        724 => {
            l.v378 = l.v95;
            l.v243 = 0_i64;
            l.sizec = 0_i64;
            l.v213 = (0_i64 as i128);
            l.v244 = (0_i64 as i128);
            l.v469 = ((l.v213 as i64) as i128);
            l.v470 = ((l.v244 as i64) as i128);
            l.v245 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 725 } else { 726 });
        }
        725 => {
            // sub_9008C0(v245);
            l.v219 = l.v373;
            return Some(726);
        }
        726 => {
            return Some(if ((l.v224 as i64) != 0_i64) { 727 } else { 734 });
        }
        727 => {
            return Some(if ((l.v224 as i64) == 2_i64) { 728 } else { 733 });
        }
        728 => {
            return Some(if (0_i64 >= 2_i64) { 729 } else { 731 });
        }
        729 => {
            // ptr[0] = (void *)(v219 - 192);
            // ptr[1] = sub_306CE0;
            // v454[0] = &dword_0 + 2;
            // v454[1] = aKrAppPlayUivid;
            // *(_QWORD *)&v455 = 21;
            // *(_QWORD *)&v456.m128d_f64[0] = &unk_201E138;
            // *(_QWORD *)&v456.m128d_f64[1] = ptr;
            // src[0] = nullptr;
            // src[1] = aKrAppPlayUivid;
            // src[2] = &dword_14 + 1;
            // src[3] = nullptr;
            // src[4] = aCratesKrAppSrc_12;
            // src[5] = &qword_20 + 1;
            l.v246 = 571230650369_i64;
            return Some(736);
        }
        730 => {
            return Some(731);
        }
        731 => {
            return Some(742);
        }
        732 => {
            return Some(733);
        }
        733 => {
            l.v249 = 0_i64;
            l.v251 = ((l.v250 as i64) as i32);
            // sub_6204E0(v220);
            l.v219 = l.v373;
            // *(_QWORD *)(v373 - 280) = 5;
            // *(_QWORD *)(v373 - 272) = 0;
            // *(_QWORD *)(v373 - 256) = v243;
            // *(_QWORD *)(v373 - 248) = sizec;
            l.v213 = (0_i64 as i128);
            l.v252 = (0_i64 as i128);
            // *(__m128i *)(v373 - 240) = v213;
            // *(__m128i *)(v373 - 224) = v252;
            // *(_QWORD *)(v373 - 208) = v249;
            l.v7 = (l.v367 as u64);
            // *(_DWORD *)(v373 - 200) = v251;
            l.v76 = ((l.v374 as i64) as u64);
            return Some(745);
        }
        734 => {
            return Some(if (0_i64 != 0_i64) { 735 } else { 741 });
        }
        735 => {
            // ptr[0] = (void *)(v219 - 192);
            // ptr[1] = sub_306CE0;
            // v454[0] = &dword_0 + 1;
            // v454[1] = aKrAppPlayUivid;
            // *(_QWORD *)&v455 = 21;
            // *(_QWORD *)&v456.m128d_f64[0] = &unk_249797F;
            // *(_QWORD *)&v456.m128d_f64[1] = ptr;
            // src[0] = nullptr;
            // src[1] = aKrAppPlayUivid;
            // src[2] = &dword_14 + 1;
            // src[3] = nullptr;
            // src[4] = aCratesKrAppSrc_12;
            // src[5] = &qword_20 + 1;
            l.v246 = 566935683073_i64;
            return Some(736);
        }
        736 => {
            // *((_QWORD *)&v455 + 1) = v246;
            // v247 = (void (__fastcall **)(void *, void **))off_32859D8;
            return Some(if (0_i64 != 2_i64) { 737 } else { 738 });
        }
        737 => {
            // v247 = (void (__fastcall **)(void *, void **))&unk_31FB288;
            return Some(738);
        }
        738 => {
            l.v248 = 0_i64;
            return Some(if (0_i64 != 2_i64) { 739 } else { 740 });
        }
        739 => {
            l.v248 = 0_i64;
            return Some(740);
        }
        740 => {
            // v247[4](v248, src);
            l.v219 = l.v373;
            return Some(741);
        }
        741 => {
            return Some(742);
        }
        742 => {
            l.v76 = ((l.v374 as i64) as u64);
            return Some(if (l.v243 != 0_i64) { 743 } else { 744 });
        }
        743 => {
            // free(sizec);
            l.v219 = l.v373;
            return Some(744);
        }
        744 => {
            return Some(745);
        }
        745 => {
            l.v221 = 0_i64;
            l.v95 = l.v378;
            return Some(746);
        }
        746 => {
            return Some(if (l.v221 != 2_i64) { 747 } else { 749 });
        }
        747 => {
            return Some(783);
        }
        748 => {
            return Some(749);
        }
        749 => {
            l.v69 = l.v365;
            return Some(if (0_i64 != 2_i64) { 750 } else { 752 });
        }
        750 => {
            return Some(804);
        }
        751 => {
            return Some(752);
        }
        752 => {
            l.v253 = 0_i64;
            l.v379 = l.v95;
            return Some(if ((0_i64 == 2_i64) && (0_i64 == 0_i64)) { 753 } else { 762 });
        }
        753 => {
            return Some(if (0_i64 <= 0_i64) { 754 } else { 756 });
        }
        754 => {
            return Some(507);
        }
        755 => {
            return Some(756);
        }
        756 => {
            l.v254 = 0_i64;
            l.v255 = 0_i64;
            return Some(if (l.v255 != 0_i64) { 757 } else { 761 });
        }
        757 => {
            return Some(758);
        }
        758 => {
            return Some(if (0_i64 == 0_i64) { 759 } else { 760 });
        }
        759 => {
            // sub_903F50(*(void **)(v219 - 16));
            l.v219 = l.v373;
            return Some(760);
        }
        _ => None,
    }
}

// split-helper 20/25 | addr=0x631c90 | source=crates/kr-ui/src/atom.rs:? | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_631c90_part19(l: &mut Locals631C90, pc: usize) -> Option<usize> {
    match pc {
        760 => {
            return Some(761);
        }
        761 => {
            return Some(766);
        }
        762 => {
            l.v254 = 0_i64;
            l.v255 = 0_i64;
            return Some(if (l.v255 != 0_i64) { 763 } else { 765 });
        }
        763 => {
            return Some(758);
        }
        764 => {
            return Some(765);
        }
        765 => {
            return Some(766);
        }
        766 => {
            // *(_QWORD *)(v219 - 16) = v254;
            // sub_990310( a5, *(_QWORD *)(*(_QWORD *)(v219 - 272) + 32LL) + 16LL, *(_QWORD *)(*(_QWORD *)(v219 - 272) + 40LL), *(double *)v213.m128i_i64);
            l.v256 = l.v373;
            l.v257 = 0_i64;
            return Some(if (l.v257 == 0_i64) { 767 } else { 769 });
        }
        767 => {
            return Some(774);
        }
        768 => {
            return Some(769);
        }
        769 => {
            return Some(if (0_i64 <= 0_i64) { 770 } else { 772 });
        }
        770 => {
            return Some(507);
        }
        771 => {
            return Some(772);
        }
        772 => {
            l.v258 = 0_i64;
            l.v256 = l.v373;
            return Some(if (l.v258 == -1_i64) { 773 } else { 781 });
        }
        773 => {
            return Some(774);
        }
        774 => {
            l.v260 = 6_i64;
            return Some(if (0_i64 > 1_i64) { 775 } else { 780 });
        }
        775 => {
            // ptr[0] = (void *)(v256 - 192);
            // ptr[1] = sub_306CE0;
            // v454[0] = &dword_0 + 2;
            // v454[1] = aKrAppPlayUivid;
            // *(_QWORD *)&v455 = 21;
            // *(_QWORD *)&v456.m128d_f64[0] = &unk_201E181;
            // *(_QWORD *)&v456.m128d_f64[1] = ptr;
            // src[0] = nullptr;
            // src[1] = aKrAppPlayUivid;
            // src[2] = &dword_14 + 1;
            // src[3] = nullptr;
            // src[4] = aCratesKrAppSrc_12;
            // src[5] = &qword_20 + 1;
            // *((_QWORD *)&v455 + 1) = 0x9100000001LL;
            // v261 = (void (__fastcall **)(void *, void **))off_32859D8;
            return Some(if (0_i64 != 2_i64) { 776 } else { 777 });
        }
        776 => {
            // v261 = (void (__fastcall **)(void *, void **))&unk_31FB288;
            return Some(777);
        }
        777 => {
            l.v262 = 0_i64;
            return Some(if (0_i64 != 2_i64) { 778 } else { 779 });
        }
        778 => {
            l.v262 = 0_i64;
            return Some(779);
        }
        779 => {
            // v261[4](v262, src);
            return Some(780);
        }
        780 => {
            return Some(782);
        }
        781 => {
            l.v260 = 0_i64;
            l.v7 = ((l.v259 as i64) as u64);
            return Some(782);
        }
        782 => {
            // sub_6204E0(v220);
            // *(_QWORD *)(v373 - 280) = v260;
            // *(_QWORD *)(v373 - 264) = 0;
            // *(_QWORD *)(v373 - 256) = v7;
            // *(_QWORD *)(v373 - 248) = -1;
            // *(_DWORD *)(v373 - 200) = 0;
            // *(_BYTE *)(v373 - 196) = 0;
            l.v95 = l.v379;
            return Some(783);
        }
        783 => {
            l.v380 = l.v95;
            // sub_116D280(src, v76, (unsigned int)v95, aDataKrPaused, 14);
            l.v263 = 0_i64;
            return Some(if (0_i64 > 0_i64) { 784 } else { 785 });
        }
        784 => {
            // free(src[1]);
            return Some(785);
        }
        785 => {
            // sub_116D280(src, v76, v380, aDataKrPlayed, 14);
            return Some(if (0_i64 != -1_i64) { 786 } else { 795 });
        }
        786 => {
            return Some(if (0_i64 != 0_i64) { 787 } else { 789 });
        }
        787 => {
            return Some(788);
        }
        788 => {
            // free(src[1]);
            return Some(789);
        }
        789 => {
            return Some(790);
        }
        790 => {
            l.v69 = l.v365;
            l.v264 = l.v373;
            return Some(if (l.v263 != -1_i64) { 791 } else { 793 });
        }
        791 => {
            return Some(802);
        }
        792 => {
            return Some(793);
        }
        793 => {
            return Some(815);
        }
        794 => {
            return Some(795);
        }
        795 => {
            // sub_116D280(src, v76, v380, &unk_1FB3668, 8);
            return Some(if (0_i64 == 0_i64) { 796 } else { 798 });
        }
        796 => {
            return Some(790);
        }
        797 => {
            return Some(798);
        }
        798 => {
            return Some(if (0_i64 != -1_i64) { 799 } else { 801 });
        }
        799 => {
            return Some(788);
        }
        _ => None,
    }
}

// split-helper 21/25 | addr=0x631c90 | source=crates/kr-ui/src/atom.rs:? | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_631c90_part20(l: &mut Locals631C90, pc: usize) -> Option<usize> {
    match pc {
        800 => {
            return Some(801);
        }
        801 => {
            l.v69 = l.v365;
            l.v264 = l.v373;
            return Some(802);
        }
        802 => {
            return Some(if (0_i64 != 0_i64) { 803 } else { 814 });
        }
        803 => {
            return Some(804);
        }
        804 => {
            l.v265 = l.v382;
            return Some(805);
        }
        805 => {
            return Some(if ((l.v390 as i64) == 0_i64) { 806 } else { 808 });
        }
        806 => {
            return Some(646);
        }
        807 => {
            return Some(808);
        }
        808 => {
            return Some(809);
        }
        809 => {
            return Some(if (l.v401 != 0_i64) { 810 } else { 812 });
        }
        810 => {
            // free(v265);
            return Some(430);
        }
        811 => {
            return Some(812);
        }
        812 => {
            return Some(431);
        }
        813 => {
            return Some(814);
        }
        814 => {
            return Some(815);
        }
        815 => {
            l.v266 = (0_i64.wrapping_sub(2_i64));
            return Some(if (0_i64 < 2_i64) { 816 } else { 817 });
        }
        816 => {
            l.v266 = 1_i64;
            return Some(817);
        }
        817 => {
            l.v265 = l.v382;
            return Some(if (l.v266 != 3_i64) { 818 } else { 836 });
        }
        818 => {
            return Some(if (l.v266 != 1_i64) { 819 } else { 821 });
        }
        819 => {
            return Some(805);
        }
        820 => {
            return Some(821);
        }
        821 => {
            // sub_620580(src, v220, v264, v382, v423);
            return Some(if (0_i64 != -1_i64) { 822 } else { 824 });
        }
        822 => {
            l.v400 = 0_i64;
            l.v418 = 0_i64;
            l.sized = (0_i64 as u64);
            l.v267 = (0_i64 as i32);
            l.v396 = ((((0_i64 as u64) >> 32) as i64) as i32);
            l.v268 = l.v380;
            return Some(874);
        }
        823 => {
            return Some(824);
        }
        824 => {
            return Some(if ((0_i64 == 1_i64) && (0_i64 == -1_i64)) { 825 } else { 830 });
        }
        825 => {
            // sub_6204E0(v220);
            // *(_QWORD *)v220 = 6;
            return Some(if (l.v397 == -1_i64) { 826 } else { 829 });
        }
        826 => {
            // sub_116DCD0(v76, (unsigned int)v380, aDataKrEnded, 13, a1_0, 1);
            l.v279 = l.v411;
            return Some(if (l.v411 == l.v409) { 827 } else { 828 });
        }
        827 => {
            // sub_1DEC10(&v409);
            return Some(828);
        }
        828 => {
            // *((_DWORD *)v410 + (_QWORD)v279) = v380;
            l.v411 = (l.v279.wrapping_add(1_i64));
            return Some(829);
        }
        829 => {
            return Some(830);
        }
        830 => {
            return Some(if ((l.v390 as i64) == 0_i64) { 831 } else { 833 });
        }
        831 => {
            return Some(436);
        }
        832 => {
            return Some(833);
        }
        833 => {
            return Some(834);
        }
        834 => {
            l.v69 = l.v365;
            l.v265 = l.v382;
            return Some(809);
        }
        835 => {
            return Some(836);
        }
        836 => {
            l.v269 = 0_i64;
            l.v270 = (0_i64 as i32);
            // v412[0] = (void *)sub_18308D0(1);
            // LODWORD(v412[1]) = v271;
            // ptr[0] = v269;
            // LODWORD(ptr[1]) = v270;
            // sub_18307C0(src, v412, ptr);
            l.v273 = (0_i64 as u64);
            return Some(if ((l.v273 as i64) == 0_i64) { 837 } else { 838 });
        }
        837 => {
            // sub_172890(&stru_31A1950);
            return Some(838);
        }
        838 => {
            l.v274 = ((((l.v274 as i64) & 0xFFFF_FFFF_i64) | (0_i64.wrapping_shl(32))) as f64);
            return Some(if (0_i64 < 0_i64) { 839 } else { 840 });
        }
        839 => {
            // *(float *)&v272 = (float)(int)(((unsigned __int64)src[1] >> 1) | (__int64)src[1] & 1) + (float)(int)(((unsigned __int64)src[1] >> 1) | (_...
            return Some(841);
        }
        _ => None,
    }
}

// split-helper 22/25 | addr=0x631c90 | source=crates/kr-ui/src/atom.rs:? | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_631c90_part21(l: &mut Locals631C90, pc: usize) -> Option<usize> {
    match pc {
        840 => {
            // *(float *)&v272 = (float)SLODWORD(src[1]);
            return Some(841);
        }
        841 => {
            l.v76 = ((l.v374 as i64) as u64);
            l.v268 = l.v380;
            l.v275 = (0_i64 as f64);
            return Some(if (0_i64 == 0_i64) { 842 } else { 843 });
        }
        842 => {
            // *(float *)&v274 = (float)((float)SLODWORD(src[2]) / 1000000000.0) + *(float *)&v272;
            l.v275 = ((l.v274 as i64) as f64);
            return Some(843);
        }
        843 => {
            // *(float *)&v275 = *(float *)&v275 * *(float *)(v373 - 216);
            l.v276 = ((((l.v276 as i64) & 0xFFFF_FFFF_i64) | (((((l.v275 as i64) as u64) >> 32) as i64).wrapping_shl(32))) as f64);
            l.v277 = (0_i64 as u64);
            return Some(if (0_i64 >= 0_i64) { 844 } else { 845 });
        }
        844 => {
            l.v277 = (0_i64 as u64);
            return Some(845);
        }
        845 => {
            return Some(if (0_i64 > 0_i64) { 846 } else { 847 });
        }
        846 => {
            l.v277 = (-1_i64 as u64);
            return Some(847);
        }
        847 => {
            return Some(if ((((l.v273 as i64) | (l.v277 as i64)).wrapping_shr((32_i64 as u32))) == 0_i64) { 848 } else { 853 });
        }
        848 => {
            l.v278 = (({ let _d = (l.v273 as i64); if _d == 0 { 0_i64 } else { (l.v277 as i64).wrapping_rem(_d) } }) as u64);
            return Some(if (0_i64 != 0_i64) { 849 } else { 851 });
        }
        849 => {
            return Some(855);
        }
        850 => {
            return Some(851);
        }
        851 => {
            return Some(860);
        }
        852 => {
            return Some(853);
        }
        853 => {
            l.v278 = (({ let _d = (l.v273 as i64); if _d == 0 { 0_i64 } else { (l.v277 as i64).wrapping_rem(_d) } }) as u64);
            return Some(if (0_i64 != 0_i64) { 854 } else { 859 });
        }
        854 => {
            return Some(855);
        }
        855 => {
            return Some(if (0_i64 == (l.v278 as i64)) { 856 } else { 858 });
        }
        856 => {
            return Some(933);
        }
        857 => {
            return Some(858);
        }
        858 => {
            return Some(859);
        }
        859 => {
            return Some(860);
        }
        860 => {
            // *(_QWORD *)(v373 - 272) = 1;
            // *(_QWORD *)(v373 - 264) = v278;
            l.v280 = 0_i64;
            l.v281 = (16_i64.wrapping_mul((l.v278 as i64)));
            l.v282 = 0_i64;
            l.v283 = 0_i64;
            l.v284 = (0_i64 as u64);
            return Some(if (((if (l.v282 as u64).overflowing_add(l.v283 as u64).1 { 1_i64 } else { 0_i64 }) != 0_i64) || ((l.v282.wrapping_add(l.v283)) > (l.v284 as i64))) { 861 } else { 862 });
        }
        861 => {
            // sub_172550(v282, v282 + v283, v284, &stru_31A1800);
            return Some(862);
        }
        862 => {
            // *(float *)&v276 = *(float *)&v275 - 9.223372e18;
            // sub_8F6B20(src, *(_QWORD *)(v373 - 232) + v282, v283, 1, v276, 0.0, v275, v272);
            return Some(if (0_i64 == -1_i64) { 863 } else { 873 });
        }
        863 => {
            return Some(if (0_i64 == 0_i64) { 864 } else { 870 });
        }
        864 => {
            return Some(865);
        }
        865 => {
            l.v265 = l.v382;
            return Some(if ((l.v390 as i64) == 0_i64) { 866 } else { 868 });
        }
        866 => {
            return Some(436);
        }
        867 => {
            return Some(868);
        }
        868 => {
            l.v69 = l.v365;
            return Some(809);
        }
        869 => {
            return Some(870);
        }
        870 => {
            l.v295 = 0_i64;
            return Some(871);
        }
        871 => {
            // free(v295);
            return Some(865);
        }
        872 => {
            return Some(873);
        }
        873 => {
            l.v400 = 0_i64;
            l.v418 = 0_i64;
            l.sized = (0_i64 as u64);
            l.v267 = (0_i64 as i32);
            l.v396 = ((((0_i64 as u64) >> 32) as i64) as i32);
            return Some(874);
        }
        874 => {
            l.v285 = l.v373;
            l.v370 = (l.v7 as i64);
            l.v406 = ((l.v267 as i64) as i32);
            return Some(if (0_i64 != 0_i64) { 875 } else { 950 });
        }
        875 => {
            return Some(876);
        }
        876 => {
            l.v398 = (l.v285.wrapping_sub(104_i64));
            return Some(if ((0_i64 != -1_i64) && ((0_i64 == (l.v267 as i64)) && (0_i64 == (l.v396 as i64)))) { 877 } else { 922 });
        }
        877 => {
            return Some(878);
        }
        878 => {
            return Some(if ((l.sized as i64) != 0_i64) { 879 } else { 883 });
        }
        879 => {
            l.v315 = 0_i64;
            return Some(if (l.v315 == 0_i64) { 880 } else { 882 });
        }
        _ => None,
    }
}

// split-helper 23/25 | addr=0x631c90 | source=crates/kr-ui/src/atom.rs:? | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_631c90_part22(l: &mut Locals631C90, pc: usize) -> Option<usize> {
    match pc {
        880 => {
            panic!("allocation failed");
            return Some(965);
        }
        881 => {
            return Some(882);
        }
        882 => {
            l.v316 = l.v315;
            return Some(884);
        }
        883 => {
            l.v316 = (0_i64.wrapping_add(1_i64));
            return Some(884);
        }
        884 => {
            l.v317 = ((4_i64.wrapping_mul((l.v406 as i64))) as u32);
            // v412[0] = (void *)sized;
            // v412[1] = v316;
            // v413.m128i_i64[0] = 0;
            return Some(if ((4_i64.wrapping_mul((l.v406 as i64))) == 0_i64) { 885 } else { 886 });
        }
        885 => {
            // sub_1724B0("chunk size must be non-zero", 55, &stru_31A1968);
            return Some(886);
        }
        886 => {
            return Some(if (((((l.sized as i64) as u64) >> 32) as i64) != 0_i64) { 887 } else { 891 });
        }
        887 => {
            l.v318 = (((l.sized as i64).wrapping_sub(({ let _d = (l.v317 as i64); if _d == 0 { 0_i64 } else { (l.sized as i64).wrapping_rem(_d) } }))) as u64);
            l.v319 = 0_i64;
            return Some(if ((l.v318 as i64) < (l.v317 as i64)) { 888 } else { 890 });
        }
        888 => {
            return Some(900);
        }
        889 => {
            return Some(890);
        }
        890 => {
            return Some(895);
        }
        891 => {
            l.v318 = (((l.sized as i64).wrapping_sub(({ let _d = (l.v317 as i64); if _d == 0 { 0_i64 } else { (l.sized as i64).wrapping_rem(_d) } }))) as u64);
            l.v319 = 0_i64;
            return Some(if ((l.v318 as i64) < (l.v317 as i64)) { 892 } else { 894 });
        }
        892 => {
            return Some(900);
        }
        893 => {
            return Some(894);
        }
        894 => {
            return Some(895);
        }
        895 => {
            return Some(896);
        }
        896 => {
            return Some(if (((l.sized as i64).wrapping_sub(l.v319)) < (l.v317 as i64)) { 897 } else { 898 });
        }
        897 => {
            // sub_18AE00(v412, v319, v317, 1, 1);
            l.v319 = 0_i64;
            l.sized = (0_i64 as u64);
            l.v316 = 0_i64;
            return Some(898);
        }
        898 => {
            l.v318 = ((l.v318 as i64).wrapping_sub((l.v317 as i64)) as u64);
            // memcpy: memcpy(&v316[v319], &v400[v318], v317);
            l.v319 = (l.v319 as i64).wrapping_add((l.v317 as i64));
            // v413.m128i_i64[0] = v319;
            return Some(if ((l.v318 as i64) >= (l.v317 as i64)) { 896 } else { 899 });
        }
        899 => {
            l.sized = (0_i64 as u64);
            l.v316 = 0_i64;
            return Some(900);
        }
        900 => {
            // ptr[0] = nullptr;
            // LODWORD(ptr[1]) = 1;
            // HIDWORD(ptr[1]) = 4 * v406;
            l.v426 = ((((l.v426 as i64) & !0xFFFF_FFFF_i64) | (1_i64 & 0xFFFF_FFFF_i64)) as u128);
            // DWORD1(v426) = v396;
            // v432.m128i_i64[0] = __PAIR64__(v396, v406);
            // v432.m128i_i32[2] = 1;
            l.v320 = 0_i64;
            l.v321 = ((0_i64.wrapping_add(16_i64)) as i32);
            // src[0] = *(void **)(*(_QWORD *)v398 + 24LL);
            // memset: memset(&src[1], 0, 20);
            l.v93 = l.src;
            // sub_1B6E250((unsigned int)v471, v321, v320, (unsigned int)src, (_DWORD)v316, v319, (__int64)ptr, (__int64)&v432);
            l.v7 = (l.v370 as u64);
            return Some(if ((0_i64 & 0xFF_i64) == 255_i64) { 901 } else { 905 });
        }
        901 => {
            l.v76 = ((l.v374 as i64) as u64);
            l.v322 = l.v382;
            return Some(if ((l.sized as i64) == 0_i64) { 902 } else { 904 });
        }
        902 => {
            return Some(907);
        }
        903 => {
            return Some(904);
        }
        904 => {
            return Some(920);
        }
        905 => {
            l.v323 = (0_i64.wrapping_add(16_i64));
            l.v324 = (0_i64 as u8);
            l.v325 = 0_i64;
            // memcpy: qmemcpy(v325, v471, 64);
            l.v326 = l.v323;
            l.v7 = (l.v370 as u64);
            // sub_230B00(v326, v324, v325, &off_325B9B0, 0, v327, aQueueWriteText, 20, &stru_325BA20);
            l.v76 = ((l.v374 as i64) as u64);
            l.v322 = l.v382;
            return Some(if ((l.sized as i64) == 0_i64) { 906 } else { 919 });
        }
        906 => {
            return Some(907);
        }
        907 => {
            return Some(if (l.v418 != 0_i64) { 908 } else { 909 });
        }
        908 => {
            // free(v400);
            return Some(909);
        }
        909 => {
            return Some(if ((l.v390 as i64) != 0_i64) { 910 } else { 917 });
        }
        910 => {
            return Some(if (l.v401 != 0_i64) { 911 } else { 912 });
        }
        911 => {
            // free(v322);
            return Some(912);
        }
        912 => {
            l.v149 = l.s2;
            l.v69 = l.v365;
            return Some(if ((0_i64.wrapping_sub(1_i64)) > -3_i64) { 913 } else { 915 });
        }
        913 => {
            return Some(646);
        }
        914 => {
            return Some(915);
        }
        915 => {
            return Some(435);
        }
        916 => {
            return Some(917);
        }
        917 => {
            return Some(436);
        }
        918 => {
            return Some(919);
        }
        919 => {
            return Some(920);
        }
        _ => None,
    }
}

// split-helper 24/25 | addr=0x631c90 | source=crates/kr-ui/src/atom.rs:? | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_631c90_part23(l: &mut Locals631C90, pc: usize) -> Option<usize> {
    match pc {
        920 => {
            // free(v316);
            return Some(907);
        }
        921 => {
            return Some(922);
        }
        922 => {
            // src[0] = &unk_1FB36C0;
            // src[1] = &byte_8;
            // src[2] = (void *)__PAIR64__(v396, v267);
            // *(_OWORD *)&src[3] = xmmword_1FA43B0;
            // LODWORD(src[5]) = 22;
            // HIDWORD(v454[0]) = 6;
            // v454[1] = &byte_4;
            // *(_QWORD *)&v455 = 0;
            l.v299 = 0_i64;
            l.v447 = ((((l.v447 as i64) & !0xFFFF_FFFF_i64) | (0_i64 & 0xFFFF_FFFF_i64)) as i128);
            // *((void **)&v446 + 1) = src[2];
            // *(void **)&v448 = src[5];
            // *((_QWORD *)&v448 + 1) = LODWORD(v454[0]) | 0x600000000LL;
            l.v445 = (l.v299 as i128);
            // *(_QWORD *)((char *)&v447 + 4) = 0x100000001LL;
            l.v447 = ((((l.v447 as i64) & 0xFFFF_FFFF_i64) | (1_i64.wrapping_shl(32))) as i128);
            l.v449 = (4_i64 as i128);
            l.v300 = (0_i64 as u32);
            // *((_QWORD *)&v426 + 1) = 0;
            // dest[4] = -1;
            // LODWORD(ptr[0]) = 0;
            // *(_QWORD *)&dest[2] = 0xFFFFFFFF00000000LL;
            // *(_QWORD *)&dest[7] = 0;
            // LODWORD(ptr[1]) = 0;
            l.v426 = ((((l.v426 as i64) & !0xFFFF_FFFF_i64) | (0_i64 & 0xFFFF_FFFF_i64)) as u128);
            // sub_1AA30D0(src, &v445, ptr);
            // sub_119EF60(v408, v300, src);
            l.v301 = l.v373;
            return Some(if ((0_i64 != -1_i64) && (0_i64 == 0_i64)) { 923 } else { 924 });
        }
        923 => {
            // sub_1A9FB40(*(void **)v398);
            l.v301 = l.v373;
            return Some(924);
        }
        924 => {
            // *(_OWORD *)(v398 + 64) = v449;
            l.v302 = ((l.v445 as i64) as i128);
            l.v303 = ((l.v446 as i64) as i128);
            l.v304 = ((l.v447 as i64) as i128);
            // *(_OWORD *)(v398 + 48) = v448;
            // *(_OWORD *)(v398 + 32) = v304;
            // *(_OWORD *)(v398 + 16) = v303;
            // *(_OWORD *)v398 = v302;
            // *(_DWORD *)(v301 - 24) = v267;
            // *(_DWORD *)(v301 - 20) = v396;
            l.v76 = ((l.v374 as i64) as u64);
            l.v305 = l.v268;
            return Some(if ((l.v268 == -1_i64) || (((0_i64 & 0_i64) <= (l.v306 as i64)) || (((0_i64.wrapping_mul(0_i64)) != 1_i64) || (0_i64 != ((((l.v305 as u64) >> 24) & 0xFF) as i64))))) { 925 } else { 935 });
        }
        925 => {
            return Some(926);
        }
        926 => {
            l.v314 = l.v301;
            // sub_11813F0(v374, v305, *(unsigned int *)(v301 - 8));
            return Some(if (0_i64 != -1_i64) { 927 } else { 929 });
        }
        927 => {
            return Some(878);
        }
        928 => {
            return Some(929);
        }
        929 => {
            return Some(if (l.v418 != 0_i64) { 930 } else { 932 });
        }
        930 => {
            l.v295 = l.v400;
            return Some(871);
        }
        931 => {
            return Some(932);
        }
        932 => {
            return Some(933);
        }
        933 => {
            l.v69 = l.v365;
            return Some(804);
        }
        934 => {
            return Some(935);
        }
        935 => {
            l.v310 = ((l.v267 as i64) as f32);
            l.v311 = ((l.v396 as i64) as f32);
            l.v312 = 0_i64;
            return Some(if (l.v312 != 0_i64) { 936 } else { 945 });
        }
        936 => {
            return Some(if (((0_i64 & 1_i64) != 0_i64) && (0_i64 == (l.v310 as i64))) { 937 } else { 941 });
        }
        937 => {
            l.v305 = l.v380;
            return Some(if (0_i64 == (l.v311 as i64)) { 938 } else { 940 });
        }
        938 => {
            return Some(926);
        }
        939 => {
            return Some(940);
        }
        940 => {
            return Some(942);
        }
        941 => {
            l.v305 = l.v380;
            return Some(942);
        }
        942 => {
            return Some(943);
        }
        943 => {
            // *((_DWORD *)v312 + 44) = 1;
            // *((float *)v312 + 45) = v310;
            // *((float *)v312 + 46) = v311;
            l.v313 = l.v305;
            // sub_114D430(v437, v305, 36);
            l.v301 = l.v373;
            l.v305 = l.v313;
            return Some(926);
        }
        944 => {
            return Some(945);
        }
        945 => {
            l.v421 = ((l.v396 as i64) as f32);
            // *(float *)&v417 = (float)v267;
            l.v312 = 0_i64;
            return Some(if (l.v312 != 0_i64) { 946 } else { 948 });
        }
        946 => {
            // *((_OWORD *)v312 + 4) = 0;
            // *((_OWORD *)v312 + 3) = 0;
            // *((_QWORD *)v312 + 10) = 0;
            // *(_DWORD *)v312 = 0;
            // *((_DWORD *)v312 + 2) = 0;
            // *((_OWORD *)v312 + 1) = 0;
            // *(_QWORD *)(v312 + 31) = 0;
            // v312[39] = -64;
            // *((_QWORD *)v312 + 5) = 0;
            // *((_DWORD *)v312 + 24) = 0;
            // *((_DWORD *)v312 + 27) = 0;
            // *(_OWORD *)(v312 + 120) = 0;
            // *(_OWORD *)(v312 + 136) = 0;
            // *(_DWORD *)(v312 + 151) = 0;
            // *((_DWORD *)v312 + 39) = 0;
            // *((_DWORD *)v312 + 44) = 0;
            // *((_DWORD *)v312 + 47) = 0;
            // v312[216] = -1;
            // *(_QWORD *)(v312 + 225) = 0;
            // *(_QWORD *)(v312 + 220) = 0;
            // *(_QWORD *)(v309 + 2120) = v312;
            l.v305 = l.v380;
            l.v310 = (0_i64 as f32);
            l.v311 = ((l.v421 as i64) as f32);
            return Some(943);
        }
        947 => {
            return Some(948);
        }
        948 => {
            return Some(949);
        }
        949 => {
            panic!("allocation failed");
            return Some(950);
        }
        950 => {
            // *(_BYTE *)(v373 - 4) = 1;
            // sub_116DCD0(v76, (unsigned int)v268, aDataKrReady, 13, a4_0, 1);
            l.v286 = l.v268;
            l.v287 = 0_i64;
            // sub_116D280(v412, v76, v286, aMuted, 5);
            return Some(if ((l.v287 == 0_i64) || ((l.a6 == 0_i64) || (0_i64 != -1_i64))) { 951 } else { 955 });
        }
        951 => {
            l.v268 = l.v380;
            l.v285 = l.v373;
            return Some(if ((0_i64.wrapping_sub(1_i64)) <= -3_i64) { 952 } else { 953 });
        }
        952 => {
            // free(v412[1]);
            l.v285 = l.v373;
            return Some(953);
        }
        953 => {
            return Some(876);
        }
        954 => {
            return Some(955);
        }
        955 => {
            // src[0] = (void *)(v373 - 8);
            // src[1] = sub_3523D0;
            // sub_30D440(&v442, &unk_201E19A, src);
            l.v288 = 0_i64;
            l.v289 = l.v443;
            l.v290 = 0_i64;
            l.v7 = (0_i64 as u64);
            return Some(if ((l.v7 as i64) == 0_i64) { 956 } else { 961 });
        }
        956 => {
            l.v294 = (0_i64.wrapping_add(1_i64));
            return Some(957);
        }
        957 => {
            // src[1] = (void *)v7;
            // src[2] = v294;
            // src[3] = (void *)v7;
            // src[0] = &dword_0 + 1;
            l.v296 = (0_i64 as u32);
            // sub_9C8F50(&src[3], a6, v296, v397 + 1 != nullptr, 1.0);
            // src[2] = v443;
            // *(_OWORD *)ptr = v442;
            // *(void **)dest = src[4];
            l.v426 = (0_i64 as u128);
            l.v285 = l.v373;
            return Some(if (0_i64 > 0_i64) { 958 } else { 959 });
        }
        958 => {
            // free(*(void **)(v373 - 136));
            l.v285 = l.v373;
            return Some(959);
        }
        959 => {
            l.v297 = (l.v285.wrapping_sub(144_i64));
            // *(_QWORD *)(v297 + 32) = *(_QWORD *)dest;
            l.v298 = (0_i64 as i128);
            // *(_OWORD *)(v297 + 16) = v426;
            // *(_OWORD *)v297 = v298;
            l.v7 = (l.v370 as u64);
            l.v268 = l.v380;
            l.v267 = ((l.v406 as i64) as i32);
            return Some(876);
        }
        _ => None,
    }
}

// split-helper 25/25 | addr=0x631c90 | source=crates/kr-ui/src/atom.rs:? | blocks=960..966
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_631c90_part24(l: &mut Locals631C90, pc: usize) -> Option<usize> {
    match pc {
        960 => {
            return Some(961);
        }
        961 => {
            l.v417 = l.v443;
            l.v291 = 0_i64;
            l.v292 = 0_i64;
            l.v293 = 0_i64;
            return Some(if (l.v293 != 0_i64) { 962 } else { 964 });
        }
        962 => {
            l.v294 = l.v293;
            // memcpy: memcpy(v293, v292, v7);
            l.v288 = l.v291;
            l.v289 = l.v417;
            return Some(957);
        }
        963 => {
            return Some(964);
        }
        964 => {
            return Some(965);
        }
        965 => {
            panic!("allocation failed");
            // sub_635AF0(v364);
            return None;
        }
        _ => None,
    }
}

// evidence=ida-hexrays | addr=0x631c90 | size=15968B | source=crates/kr-ui/src/atom.rs:?
// attributed_module=kr_app::play::video | attr_crate=kr-app | attr_source=crates/kr-app/src/play/video.rs:88 | confidence=low (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_631c90(mut a1: i64, mut a2: i64, mut a3: u64, mut a4: u64, mut a5: i64, mut a6: i64, mut a7: i128) {
    let mut l = Locals631C90 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        dest: 0_i64,
        i: 0_i64,
        j: 0_i64,
        n: 0_i64,
        ptr: 0_i64,
        s2: 0_i64,
        si128: 0_i128,
        size: 0_u64,
        sizea: 0_i64,
        sizeb: 0_u64,
        sizec: 0_i64,
        sized: 0_u64,
        src: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_u64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_u32,
        v106: 0_u64,
        v107: 0_i32,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_u64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_u64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i128,
        v117: 0_i128,
        v119: 0_u64,
        v12: 0_u64,
        v120: 0_i128,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_u64,
        v134: 0_u64,
        v136: 0_u64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i128,
        v14: 0_i64,
        v140: 0_i128,
        v142: 0_u64,
        v143: 0_i128,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i32,
        v150: 0_i64,
        v151: 0_u64,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i32,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i32,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_u64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i128,
        v169: 0_i128,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_u64,
        v172: 0_i128,
        v174: 0_i64,
        v175: 0_u64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_i64,
        v18: 0_i64,
        v180: 0_u64,
        v181: 0_i64,
        v182: 0_u64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_u64,
        v186: 0_u64,
        v187: 0_i8,
        v188: 0_i128,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0_u64,
        v193: 0_u64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_u64,
        v197: 0_i128,
        v198: 0_i128,
        v199: 0_i64,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_u64,
        v202: 0_i128,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_i128,
        v207: 0_i8,
        v208: 0_i64,
        v209: 0_i128,
        v21: 0_i64,
        v210: 0_u64,
        v212: 0_i128,
        v213: 0_i128,
        v214: 0_i64,
        v215: 0_u64,
        v216: 0_i128,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_u64,
        v221: 0_i64,
        v222: 0.0_f64,
        v223: 0_i64,
        v224: 0_i8,
        v225: 0_i64,
        v226: 0_i64,
        v227: 0_u64,
        v228: 0_i64,
        v229: 0_i128,
        v23: 0_u64,
        v230: 0_u64,
        v231: 0_i64,
        v232: 0_i128,
        v233: 0_i128,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_i128,
        v237: 0_u64,
        v238: 0_i64,
        v239: false,
        v24: 0_i32,
        v240: 0_i128,
        v241: 0_i128,
        v242: 0_i128,
        v243: 0_i64,
        v244: 0_i128,
        v245: 0_i64,
        v246: 0_i64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_u64,
        v250: 0_i32,
        v251: 0_i32,
        v252: 0_i128,
        v253: 0_i64,
        v254: 0_i64,
        v255: 0_i64,
        v256: 0_i64,
        v257: 0_i64,
        v258: 0_i64,
        v259: 0_u64,
        v26: 0_u64,
        v260: 0_i64,
        v262: 0_i64,
        v263: 0_i64,
        v264: 0_i64,
        v265: 0_i64,
        v266: 0_i64,
        v267: 0_i32,
        v268: 0_i64,
        v269: 0_i64,
        v27: 0_u64,
        v270: 0_i32,
        v271: 0_i32,
        v272: 0.0_f64,
        v273: 0_u64,
        v274: 0.0_f64,
        v275: 0.0_f64,
        v276: 0.0_f64,
        v277: 0_u64,
        v278: 0_u64,
        v279: 0_i64,
        v28: 0_i64,
        v280: 0_i64,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_i64,
        v284: 0_u64,
        v285: 0_i64,
        v286: 0_i64,
        v287: 0_i64,
        v288: 0_i64,
        v289: 0_i64,
        v29: 0_i64,
        v290: 0_i64,
        v291: 0_i64,
        v292: 0_i64,
        v293: 0_i64,
        v294: 0_i64,
        v295: 0_i64,
        v296: 0_u32,
        v297: 0_i64,
        v298: 0_i128,
        v299: 0_i64,
        v30: 0_i64,
        v300: 0_u32,
        v301: 0_i64,
        v302: 0_i128,
        v303: 0_i128,
        v304: 0_i128,
        v305: 0_i64,
        v306: 0_u64,
        v307: 0_i64,
        v308: 0_i64,
        v309: 0_i64,
        v31: 0_i64,
        v310: 0.0_f32,
        v311: 0.0_f32,
        v312: 0_i64,
        v313: 0_i64,
        v314: 0_i64,
        v315: 0_i64,
        v316: 0_i64,
        v317: 0_u32,
        v318: 0_u64,
        v319: 0_i64,
        v32: 0_i32,
        v320: 0_i64,
        v321: 0_i32,
        v322: 0_i64,
        v323: 0_i64,
        v324: 0_u8,
        v325: 0_i64,
        v326: 0_i64,
        v327: 0_i64,
        v328: 0_i64,
        v329: 0_u64,
        v33: 0_i32,
        v330: 0_i64,
        v331: 0_i128,
        v332: 0_i128,
        v333: 0_i64,
        v334: 0_u64,
        v335: 0.0_f64,
        v336: 0_i128,
        v337: 0_i128,
        v339: 0_i64,
        v34: 0_u64,
        v341: 0_i64,
        v342: 0_u64,
        v343: 0_u64,
        v344: 0_i64,
        v345: 0_i64,
        v346: 0_u32,
        v347: 0_i64,
        v348: 0_i64,
        v349: 0_i64,
        v35: 0_i64,
        v350: 0_u64,
        v351: 0_u64,
        v352: 0_u64,
        v353: 0_i64,
        v354: 0_i64,
        v355: 0_u32,
        v356: 0_u32,
        v357: 0_i64,
        v358: 0_i64,
        v359: 0_u32,
        v36: 0_i64,
        v360: 0_u32,
        v361: 0_i64,
        v362: 0_i32,
        v363: 0_i32,
        v364: 0.0_f64,
        v365: 0_i64,
        v366: 0_i64,
        v367: 0_i64,
        v368: 0_i64,
        v369: 0_i64,
        v37: 0_i32,
        v370: 0_i64,
        v371: 0_i64,
        v372: 0_i64,
        v373: 0_i64,
        v374: 0_u64,
        v375: 0_i64,
        v376: 0_i64,
        v377: 0_i64,
        v378: 0_i64,
        v379: 0_i64,
        v38: 0_i64,
        v380: 0_i64,
        v381: 0_i64,
        v382: 0_i64,
        v39: 0_i64,
        v390: 0_i8,
        v391: 0_i32,
        v392: 0_u64,
        v393: 0_i64,
        v395: 0_i64,
        v396: 0_i32,
        v397: 0_i64,
        v398: 0_i64,
        v399: 0_u64,
        v40: 0_i64,
        v400: 0_i64,
        v401: 0_i64,
        v402: 0_i64,
        v403: 0_i64,
        v404: 0_i64,
        v405: 0_i128,
        v406: 0_i32,
        v408: 0_i64,
        v409: 0_i64,
        v41: 0_i128,
        v410: 0_i64,
        v411: 0_i64,
        v412: 0_i64,
        v413: 0_i128,
        v414: 0_i128,
        v415: 0_i128,
        v416: 0_i64,
        v417: 0_i64,
        v418: 0_i64,
        v419: 0_i64,
        v42: 0_i128,
        v420: 0_i64,
        v421: 0.0_f32,
        v422: 0_i32,
        v423: 0.0_f64,
        v424: 0_i64,
        v426: 0_u128,
        v428: 0_i8,
        v429: 0_i32,
        v43: 0_i128,
        v430: 0_i16,
        v431: 0_i8,
        v432: 0_i128,
        v433: 0_i64,
        v434: 0_i128,
        v435: 0_i128,
        v436: 0_i64,
        v437: 0_u64,
        v438: 0_i64,
        v439: 0_i64,
        v44: 0_i64,
        v440: 0_i64,
        v441: 0_i64,
        v442: 0_i128,
        v443: 0_i64,
        v444: 0_i64,
        v445: 0_i128,
        v446: 0_i128,
        v447: 0_i128,
        v448: 0_i128,
        v449: 0_i128,
        v45: 0_i64,
        v450: 0_i128,
        v451: 0_i128,
        v452: 0_i64,
        v454: 0_i64,
        v455: 0_i128,
        v456: 0_i128,
        v457: 0_u64,
        v458: 0_i8,
        v459: 0_i32,
        v46: 0_i64,
        v460: 0_i16,
        v461: 0_i8,
        v462: 0_i64,
        v463: 0_i64,
        v464: 0_i64,
        v465: 0_i32,
        v466: 0_u32,
        v467: 0_u32,
        v468: 0_u32,
        v469: 0_i128,
        v47: 0_i64,
        v470: 0_i128,
        v471: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i32,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i32,
        v63: 0_i64,
        v64: 0_i32,
        v65: 0_i32,
        v66: 0_i128,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_u64,
        v70: 0_i64,
        v71: 0_i64,
        v73: 0_i32,
        v74: 0_i64,
        v75: false,
        v76: 0_u64,
        v77: 0_i64,
        v78: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i128,
        v84: 0_i32,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_u64,
        v97: 0_u64,
        v98: 0_i64,
        v99: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_631c90_part0(&mut l, _pc),
            1 => sub_631c90_part1(&mut l, _pc),
            2 => sub_631c90_part2(&mut l, _pc),
            3 => sub_631c90_part3(&mut l, _pc),
            4 => sub_631c90_part4(&mut l, _pc),
            5 => sub_631c90_part5(&mut l, _pc),
            6 => sub_631c90_part6(&mut l, _pc),
            7 => sub_631c90_part7(&mut l, _pc),
            8 => sub_631c90_part8(&mut l, _pc),
            9 => sub_631c90_part9(&mut l, _pc),
            10 => sub_631c90_part10(&mut l, _pc),
            11 => sub_631c90_part11(&mut l, _pc),
            12 => sub_631c90_part12(&mut l, _pc),
            13 => sub_631c90_part13(&mut l, _pc),
            14 => sub_631c90_part14(&mut l, _pc),
            15 => sub_631c90_part15(&mut l, _pc),
            16 => sub_631c90_part16(&mut l, _pc),
            17 => sub_631c90_part17(&mut l, _pc),
            18 => sub_631c90_part18(&mut l, _pc),
            19 => sub_631c90_part19(&mut l, _pc),
            20 => sub_631c90_part20(&mut l, _pc),
            21 => sub_631c90_part21(&mut l, _pc),
            22 => sub_631c90_part22(&mut l, _pc),
            23 => sub_631c90_part23(&mut l, _pc),
            24 => sub_631c90_part24(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-hexrays | addr=0x1293100 | size=688B | source=crates/kr-ui/src/atom.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_1293100(mut a1: i64, mut a2: u32, mut a3: i64, mut a4: i64) {
    let mut i: i64 = 0_i64;
    let mut v10: i128 = 0_i128;
    let mut v11: i128 = 0_i128;
    let mut v12: i64 = 0_i64;
    let mut v13: i128 = 0_i128;
    let mut v14: i64 = 0_i64;
    let mut v16: i128 = 0_i128;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v23: i8 = 0_i8;
    let mut v24: i64 = 0_i64;
    let mut v25: u64 = 0_u64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: u64 = 0_u64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: u32 = 0_u32;
    let mut v36: u32 = 0_u32;
    let mut v37: u32 = 0_u32;
    let mut v39: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v40: i32 = 0_i32;
    let mut v41: i32 = 0_i32;
    let mut v42: i64 = 0_i64;
    let mut v43: i32 = 0_i32;
    let mut v44: i32 = 0_i32;
    let mut v45: i64 = 0_i64;
    let mut v6: u64 = 0_u64;
    let mut v7: u64 = 0_u64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v45 = v4;
                v6 = ((((-1065810590584100411_i64.wrapping_mul((a2 as i64))) as u64).rotate_left(26_i64 as u32) as i64) as u64);
                v7 = (((v6 as i64).wrapping_shr((57_i64 as u32))) as u64);
                v8 = 0_i64;
                v9 = 0_i64;
                v10 = (0_i64 as i128);
                v11 = (0_i64 as i128);
                v12 = 0_i64;
                // v13.m128i_i64[0] = -1;
                v14 = (v6 as i64);
                _pc = 1;
            }
            1 => {
                _pc = if true { 2 } else { 21 };
            }
            2 => {
                // _R10 = v9 & v14;
                v16 = (0_i64 as i128);
                // _R11D = _mm_movemask_epi8(_mm_cmpeq_epi8(v16, v11));
                _pc = if (0_i64 != 0_i64) { 3 } else { 5 };
            }
            3 => {
                _pc = 21;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                _pc = if (0_i64 != 0_i64) { 7 } else { 20 };
            }
            7 => {
                _pc = if (0_i64 == 0_i64) { 8 } else { 9 };
            }
            8 => {
                v34 = a1;
                v35 = ((a2 as i64) as u32);
                v36 = (a4 as u32);
                v37 = (a3 as u32);
                // sub_1D0CB0(a1, a1 + 32, a3, a4, v9, v12, *(double *)v11.m128i_i64, NAN, v45);
                a2 = ((v35 as i64) as u32);
                a1 = v34;
                a3 = (v37 as i64);
                a4 = (v36 as i64);
                v8 = 0_i64;
                v9 = 0_i64;
                _pc = 9;
            }
            9 => {
                v20 = (v9 & (v6 as i64));
                // _R9D = _mm_movemask_epi8(_mm_loadu_si128((const __m128i *)((char *)v8 + v20)));
                _pc = if (0_i64 == 0_i64) { 10 } else { 13 };
            }
            10 => {
                // _R10 = 16;
                _pc = 11;
            }
            11 => {
                v20 = (v9 & (0_i64.wrapping_add(v20)));
                // _R9D = _mm_movemask_epi8(_mm_loadu_si128((const __m128i *)((char *)v8 + v20)));
                // _R10 += 16;
                _pc = if (0_i64 == 0_i64) { 11 } else { 12 };
            }
            12 => {
                _pc = 13;
            }
            13 => {
                // __asm { tzcnt   r10d, r9d }
                // _R10 = v9 & (v20 + _R10);
                v23 = (0_i64 as i8);
                _pc = if ((v23 as i64) >= 0_i64) { 14 } else { 15 };
            }
            14 => {
                // _R9D = _mm_movemask_epi8(_mm_load_si128(v8));
                // __asm { tzcnt   r10d, r9d }
                v23 = (0_i64 as i8);
                _pc = 15;
            }
            15 => {
                // v8->m128i_i8[_R10] = v7;
                // v8[1].m128i_i8[v9 & (_R10 - 16)] = v7;
                v19 = 0_i64;
                // *((_DWORD *)v19 - 14) = a2;
                // *((_QWORD *)v19 - 6) = 1;
                // *((_QWORD *)v19 - 1) = 0;
                v13 = (0_i64 as i128);
                v11 = (0_i64 as i128);
                // *(__m128i *)(a1 + 16) = v11;
                _pc = if (0_i64 != 1_i64) { 16 } else { 18 };
            }
            16 => {
                return;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                _pc = 32;
            }
            19 => {
                _pc = 20;
            }
            20 => {
                v14 = (v12.wrapping_add((0_i64.wrapping_add(16_i64))));
                v12 = (v12 as i64).wrapping_add(16_i64);
                _pc = 1;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                _pc = if true { 23 } else { 30 };
            }
            23 => {
                // __asm { tzcnt   ebx, r11d }
                v18 = (-56_i64.wrapping_mul((v9 & (0_i64.wrapping_add(0_i64)))));
                _pc = if (0_i64 == (a2 as i64)) { 24 } else { 26 };
            }
            24 => {
                _pc = 30;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                // _RBX = (unsigned int)(_R11D - 1);
                // LOWORD(_RBX) = _R11D & (_R11D - 1);
                // _R11D = _RBX;
                _pc = if (0_i64 == 0_i64) { 27 } else { 29 };
            }
            27 => {
                _pc = 6;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = 22;
            }
            30 => {
                v19 = 0_i64;
                _pc = if (0_i64 == 1_i64) { 31 } else { 56 };
            }
            31 => {
                _pc = 32;
            }
            32 => {
                v24 = (v19.wrapping_sub(40_i64));
                v25 = (0_i64 as u64);
                _pc = if (a3 == -1_i64) { 33 } else { 36 };
            }
            33 => {
                _pc = if ((v25 as i64) >= 5_i64) { 34 } else { 35 };
            }
            34 => {
                // free(*v24);
                _pc = 35;
            }
            35 => {
                // *((_QWORD *)v19 - 6) = 0;
                _pc = 55;
            }
            36 => {
                v26 = (v19.wrapping_sub(8_i64));
                v27 = (v19.wrapping_sub(32_i64));
                v28 = 0_i64;
                v29 = (0_i64 as u64);
                v30 = (v19.wrapping_sub(40_i64));
                _pc = if ((v25 as i64) >= 5_i64) { 37 } else { 38 };
            }
            37 => {
                v30 = 0_i64;
                _pc = 38;
            }
            38 => {
                v31 = 0_i64;
                _pc = if ((v25 as i64) >= 5_i64) { 39 } else { 40 };
            }
            39 => {
                v31 = 0_i64;
                _pc = 40;
            }
            40 => {
                _pc = 41;
            }
            41 => {
                _pc = if true { 42 } else { 46 };
            }
            42 => {
                v33 = v30;
                v30 = (v30 as i64).wrapping_add(8_i64);
                _pc = if ((0_i64 == a3) && (0_i64 == a4)) { 43 } else { 45 };
            }
            43 => {
                return;
            }
            44 => {
                _pc = 45;
            }
            45 => {
                _pc = 41;
            }
            46 => {
                _pc = if ((v25 as i64) < 5_i64) { 47 } else { 51 };
            }
            47 => {
                _pc = if ((v25 as i64) == 4_i64) { 48 } else { 49 };
            }
            48 => {
                v42 = (v19.wrapping_sub(40_i64));
                v43 = (a4 as i32);
                v44 = (a3 as i32);
                // sub_1E0710(v42, v29, a3, a4, v26, *(double *)v11.m128i_i64, *(double *)v13.m128i_i64);
                a3 = (((a3 as i64) & !0xFFFF_FFFF_i64) | ((v44 as i64) & 0xFFFF_FFFF_i64));
                a4 = (((a4 as i64) & !0xFFFF_FFFF_i64) | ((v43 as i64) & 0xFFFF_FFFF_i64));
                v24 = 0_i64;
                v25 = (0_i64 as u64);
                _pc = 50;
            }
            49 => {
                v27 = (v19.wrapping_sub(8_i64));
                _pc = 50;
            }
            50 => {
                // LODWORD(v24[v25]) = a3;
                // HIDWORD(v24[v25]) = a4;
                // ++*v27;
                _pc = 54;
            }
            51 => {
                _pc = if ((v29 as i64) == (v25 as i64)) { 52 } else { 53 };
            }
            52 => {
                v39 = (v19.wrapping_sub(40_i64));
                v40 = (a4 as i32);
                v41 = (a3 as i32);
                // sub_1E0710(v39, v29, a3, a4, v26, *(double *)v11.m128i_i64, *(double *)v13.m128i_i64);
                a3 = (((a3 as i64) & !0xFFFF_FFFF_i64) | ((v41 as i64) & 0xFFFF_FFFF_i64));
                a4 = (((a4 as i64) & !0xFFFF_FFFF_i64) | ((v40 as i64) & 0xFFFF_FFFF_i64));
                v29 = (0_i64 as u64);
                v28 = 0_i64;
                _pc = 53;
            }
            53 => {
                // v28[2 * v29] = a3;
                // v28[2 * v29 + 1] = a4;
                // *v27 = v29 + 1;
                _pc = 54;
            }
            54 => {
                _pc = 55;
            }
            55 => {
                _pc = 56;
            }
            56 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-hexrays | addr=0x12933b0 | size=385B | source=crates/kr-ui/src/atom.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_12933b0(mut a1: i64, mut a2: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v12: u64 = 0_u64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: u64 = 0_u64;
    let mut v16: u32 = 0_u32;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: u8 = 0_u8;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v3: u8 = 0_u8;
    let mut v4: u8 = 0_u8;
    let mut v5: i32 = 0_i32;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: u64 = 0_u64;
    let mut v9: i64 = 0_i64;
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if (a2 != 0_i64) { 1 } else { 44 };
            }
            1 => {
                v18 = 0_i64;
                v2 = (0_i64 as u8);
                v3 = (0_i64 as u8);
                v4 = (0_i64 as u8);
                _pc = 2;
            }
            2 => {
                _pc = if true { 3 } else { 43 };
            }
            3 => {
                v5 = (0_i64 as i32);
                v19 = a1;
                _pc = if ((0_i64.wrapping_sub(2_i64)) < 10_i64) { 4 } else { 5 };
            }
            4 => {
                v2 = (1_i64 as u8);
                _pc = 38;
            }
            5 => {
                _pc = if (((v5 as i64).wrapping_sub(12_i64)) >= 2_i64) { 6 } else { 13 };
            }
            6 => {
                _pc = if ((v5 as i64) == 14_i64) { 7 } else { 8 };
            }
            7 => {
                v4 = (1_i64 as u8);
                _pc = 11;
            }
            8 => {
                _pc = if ((v5 as i64) == 15_i64) { 9 } else { 10 };
            }
            9 => {
                v3 = (1_i64 as u8);
                _pc = 10;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                _pc = 39;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                v6 = 0_i64;
                _pc = if (v6 != 0_i64) { 14 } else { 37 };
            }
            14 => {
                v7 = 0_i64;
                v20 = 0_i64;
                _pc = 15;
            }
            15 => {
                v8 = (0_i64 as u64);
                _pc = if ((v8 as i64) < 3_i64) { 16 } else { 17 };
            }
            16 => {
                v9 = (v7.wrapping_add(38_i64));
                _pc = 18;
            }
            17 => {
                v9 = 0_i64;
                v8 = (0_i64 as u64);
                _pc = 18;
            }
            18 => {
                v10 = 0_i64;
                _pc = 19;
            }
            19 => {
                _pc = if ((v8 as i64) != v10) { 20 } else { 24 };
            }
            20 => {
                _pc = if (0_i64 >= 2_i64) { 21 } else { 23 };
            }
            21 => {
                v2 = (1_i64 as u8);
                _pc = 24;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                _pc = 19;
            }
            24 => {
                v12 = (0_i64 as u64);
                v21 = (v7.wrapping_add(42_i64));
                _pc = if ((v12 as i64) < 4_i64) { 25 } else { 31 };
            }
            25 => {
                v13 = (v7.wrapping_add(5_i64));
                _pc = if ((v12 as i64) != 0_i64) { 26 } else { 30 };
            }
            26 => {
                _pc = 27;
            }
            27 => {
                v14 = (88_i64.wrapping_mul((v12 as i64)));
                v15 = (0_i64 as u64);
                _pc = 28;
            }
            28 => {
                v16 = ((0_i64 & 16777215_i64) as u32);
                v9 = (((v9 as i64) & !0xFF_i64) | (0_i64 & 0xFF_i64));
                v2 = ((((v16 as i64) | (v2 as i64)) & 1_i64) as u8);
                v3 = (((v3 as i64) | ((((((v16 as i64) as u64) >> 8) & 0xFF) as i64) & 1_i64)) as u8);
                v4 = (((v4 as i64) | 0_i64) as u8);
                v15 = ((v15 as i64).wrapping_add(88_i64) as u64);
                _pc = if (v14 != (v15 as i64)) { 28 } else { 29 };
            }
            29 => {
                _pc = 30;
            }
            30 => {
                _pc = 35;
            }
            31 => {
                v12 = (0_i64 as u64);
                v13 = 0_i64;
                _pc = if ((v12 as i64) != 0_i64) { 32 } else { 34 };
            }
            32 => {
                _pc = 27;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                v7 = v21;
                _pc = if (v21 != v20) { 15 } else { 36 };
            }
            36 => {
                _pc = 37;
            }
            37 => {
                _pc = 38;
            }
            38 => {
                _pc = 39;
            }
            39 => {
                a1 = (v19.wrapping_add(8_i64));
                _pc = if ((v19.wrapping_add(8_i64)) == v18) { 40 } else { 42 };
            }
            40 => {
                return (((v4 as i64).wrapping_shl((16_i64 as u32))) | (((v3 as i64).wrapping_shl((8_i64 as u32))) | (v2 as i64)));
            }
            41 => {
                _pc = 42;
            }
            42 => {
                _pc = 2;
            }
            43 => {
                _pc = 44;
            }
            44 => {
                v4 = (0_i64 as u8);
                v3 = (0_i64 as u8);
                v2 = (0_i64 as u8);
                return (((v4 as i64).wrapping_shl((16_i64 as u32))) | (((v3 as i64).wrapping_shl((8_i64 as u32))) | (v2 as i64)));
            }
            45 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}
