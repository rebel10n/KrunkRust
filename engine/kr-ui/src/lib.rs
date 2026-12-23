// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-ui/src/lib.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

pub mod anim;
pub mod atlas;
pub mod atom;
pub mod builder;
pub mod canvas;
pub mod color;
pub mod css;
pub mod css_layout;
pub mod dom;
pub mod domapi;
pub mod draw;
pub mod fonts;
pub mod html;
pub mod html_parse;
pub mod icons;
pub mod image;
pub mod input;
pub mod interact;
pub mod kr_document;
pub mod kst;
pub mod layout;
pub mod paint;
pub mod render;
pub mod render_pass;
pub mod retain;
pub mod style;
pub mod styling;
pub mod svgdom;
pub mod text;
pub mod text_metrics;
pub mod text_layout;
pub mod viewstack;
pub mod widgets;

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=retdec-exact | addr=0x1318b20 | size=573B | source=crates/kr-ui/src/lib.rs:810
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_1318b20(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut mem: Vec<u8> = Vec::new();
    let mut mem2: Vec<u8> = Vec::new();
    let mut result: i64 = 0_i64;
    let mut v1: i128 = 0_i128;
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i32 = 0_i32;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i128 = 0_i128;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: u64 = 0_u64;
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
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i64 = 0_i64;
    let mut v44: i64 = 0_i64;
    let mut v45: i64 = 0_i64;
    let mut v46: i64 = 0_i64;
    let mut v47: i64 = 0_i64;
    let mut v48: i64 = 0_i64;
    let mut v49: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v50: i64 = 0_i64;
    let mut v51: i64 = 0_i64;
    let mut v52: i64 = 0_i64;
    let mut v53: i64 = 0_i64;
    let mut v54: i64 = 0_i64;
    let mut v55: i64 = 0_i64;
    let mut v56: i64 = 0_i64;
    let mut v57: i64 = 0_i64;
    let mut v58: i64 = 0_i64;
    let mut v59: i32 = 0_i32;
    let mut v6: i64 = 0_i64;
    let mut v60: i64 = 0_i64;
    let mut v61: i64 = 0_i64;
    let mut v62: i64 = 0_i64;
    let mut v63: i64 = 0_i64;
    let mut v64: i32 = 0_i32;
    let mut v65: i64 = 0_i64;
    let mut v66: i64 = 0_i64;
    let mut v67: i64 = 0_i64;
    let mut v68: i64 = 0_i64;
    let mut v69: i64 = 0_i64;
    let mut v7: i128 = 0_i128;
    let mut v70: i64 = 0_i64;
    let mut v71: i64 = 0_i64;
    let mut v72: i64 = 0_i64;
    let mut v73: i8 = 0_i8;
    let mut v74: i64 = 0_i64;
    let mut v75: i64 = 0_i64;
    let mut v76: i8 = 0_i8;
    let mut v77: i64 = 0_i64;
    let mut v78: i64 = 0_i64;
    let mut v79: i64 = 0_i64;
    let mut v8: i128 = 0_i128;
    let mut v80: i64 = 0_i64;
    let mut v81: i64 = 0_i64;
    let mut v82: i128 = 0_i128;
    let mut v84: i128 = 0_i128;
    let mut v85: i64 = 0_i64;
    let mut v86: i64 = 0_i64;
    let mut v87: i64 = 0_i64;
    let mut v88: i64 = 0_i64;
    let mut v89: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    let mut v90: i32 = 0_i32;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Lab1318cef,
        Lab1318d16,
        Lab1318c0d,
        Lab1318d25,
        Lab1318c45,
        Lab1318cbb,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                v2 = ((v1 as i64) as i128);
                v3 = 0_i64;
                v4 = 0_i64;
                v5 = 0_i64;
                v6 = 0_i64;
                v7 = (0_i64 as i128);
                v8 = (0_i64 as i128);
                v9 = 0_i64;
                v10 = 0_i64;
                v11 = (0_i64 as i128);
                v12 = (0_i64 as i32);
                if ((v12 as i64) != 0_i64) {
                    v16 = (v12 as i64);
                    v20 = 0_i64;
                    v21 = 0_i64;
                    if (0_i64 == (0_i64.wrapping_neg())) {
                        v18 = 0_i64;
                        v19 = v9;
                        v17 = 0_i64;
                        v13 = 5812823516962758725_i64;
                        v14 = -3750727459723385883_i64;
                        v15 = -1877437449264239375_i64;
                        { _block = CfgBlock::Lab1318cbb; continue; }
                    }
                    v22 = (v16.wrapping_add(4294967295_i64));
                    v23 = (0_i64 as u64);
                    v16 = 0_i64;
                    while ((v23 as i64) != 0_i64) {
                        v20 = 0_i64;
                        v21 = 0_i64;
                        if (0_i64 == (0_i64.wrapping_neg())) {
                            v18 = 0_i64;
                            v19 = v9;
                            v17 = 0_i64;
                            v13 = 5812823516962758725_i64;
                            v14 = -3750727459723385883_i64;
                            v15 = -1877437449264239375_i64;
                            { _block = CfgBlock::Lab1318cbb; continue; }
                        }
                        v22 = (v16.wrapping_add(4294967295_i64));
                        v23 = (0_i64 as u64);
                        v16 = 0_i64;
                    }
                }
                while (0_i64 == 0_i64) {
                    v24 = (v9.wrapping_add(16_i64));
                    v9 = v24;
                    v10 = 0_i64;
                    v11 = (0_i64 as i128);
                    v12 = (0_i64 as i32);
                    if ((v12 as i64) != 0_i64) {
                        v16 = (v12 as i64);
                        v20 = 0_i64;
                        v21 = 0_i64;
                        if (0_i64 == (0_i64.wrapping_neg())) {
                            v18 = 0_i64;
                            v19 = v9;
                            v17 = 0_i64;
                            v13 = 5812823516962758725_i64;
                            v14 = -3750727459723385883_i64;
                            v15 = -1877437449264239375_i64;
                            { _block = CfgBlock::Lab1318cbb; continue; }
                        }
                        v22 = (v16.wrapping_add(4294967295_i64));
                        v23 = (0_i64 as u64);
                        v16 = 0_i64;
                        while ((v23 as i64) != 0_i64) {
                            v20 = 0_i64;
                            v21 = 0_i64;
                            if (0_i64 == (0_i64.wrapping_neg())) {
                                v18 = 0_i64;
                                v19 = v9;
                                v17 = 0_i64;
                                v13 = 5812823516962758725_i64;
                                v14 = -3750727459723385883_i64;
                                v15 = -1877437449264239375_i64;
                                { _block = CfgBlock::Lab1318cbb; continue; }
                            }
                            v22 = (v16.wrapping_add(4294967295_i64));
                            v23 = (0_i64 as u64);
                            v16 = 0_i64;
                        }
                    }
                }
                v18 = v6;
                v25 = v9;
                v13 = 5812823516962758725_i64;
                v26 = a1;
                v27 = -3750727459723385883_i64;
                v28 = -1877437449264239375_i64;
                if (0_i64 == 0_i64) {
                    { _block = CfgBlock::Lab1318cef; continue; }
                } else {
                    mem = vec![0u8; (40_i64 as usize).min(65536)];
                    v30 = v5;
                    v29 = v3;
                    v39 = (mem.len() as i64);
                    v31 = 5812823516962758725_i64;
                    v33 = a1;
                    v35 = -3750727459723385883_i64;
                    v37 = -1877437449264239375_i64;
                    v40 = v6;
                    v41 = v9;
                    v32 = 5812823516962758725_i64;
                    v34 = a1;
                    v36 = -3750727459723385883_i64;
                    v38 = -1877437449264239375_i64;
                    if mem.is_empty() {
                        { _block = CfgBlock::Lab1318d16; continue; }
                    } else {
                        { _block = CfgBlock::Lab1318c0d; continue; }
                    }
                }
                _block = CfgBlock::Lab1318cef;
                continue;
            }
            CfgBlock::Lab1318cef => {
                v42 = v28;
                v43 = v27;
                v44 = v26;
                v45 = v13;
                v46 = 0_i64;
                // function_1d4110(v46, v44 + (int64_t)&g188);
                mem2 = vec![0u8; (40_i64 as usize).min(65536)];
                v40 = v18;
                v41 = v25;
                v48 = v47;
                v32 = v45;
                v34 = v44;
                v36 = v43;
                v38 = v42;
                if !mem2.is_empty() {
                    v30 = 0_i64;
                    v29 = v46;
                    v39 = (mem2.len() as i64);
                    v31 = v45;
                    v33 = v44;
                    v35 = v43;
                    v37 = v42;
                    { _block = CfgBlock::Lab1318c0d; continue; }
                } else {
                    { _block = CfgBlock::Lab1318d16; continue; }
                }
                _block = CfgBlock::Lab1318d16;
                continue;
            }
            CfgBlock::Lab1318d16 => {
                panic!("allocation failed");
                v50 = v40;
                v51 = v41;
                v52 = v48;
                v53 = v32;
                v54 = v34;
                v55 = v36;
                v56 = v38;
                { _block = CfgBlock::Lab1318d25; continue; }
                _block = CfgBlock::Lab1318c0d;
                continue;
            }
            CfgBlock::Lab1318c0d => {
                v86 = v39;
                // *v39 = 0;
                // *(int64_t *)(v86 + 16) = -2;
                v87 = 0_i64;
                v88 = 0_i64;
                v89 = 0_i64;
                v90 = (0_i64 as i32);
                v60 = v33;
                v61 = v87;
                v62 = v88;
                v63 = v86;
                v64 = ((v90 as i64) as i32);
                v65 = v89;
                v66 = v33;
                v67 = v35;
                v68 = v37;
                v49 = v33;
                v50 = v87;
                v51 = v88;
                v52 = v86;
                v53 = v89;
                v54 = v33;
                v55 = v35;
                v56 = v37;
                if ((v90 as i64) == 0_i64) {
                    { _block = CfgBlock::Lab1318d25; continue; }
                } else {
                    { _block = CfgBlock::Lab1318c45; continue; }
                }
                _block = CfgBlock::Lab1318d25;
                continue;
            }
            CfgBlock::Lab1318d25 => {
                v57 = 16_i64;
                v58 = 0_i64;
                v59 = (0_i64 as i32);
                v60 = v49;
                v61 = v50;
                v62 = v51;
                v63 = v52;
                v64 = ((v59 as i64) as i32);
                v65 = v58;
                v66 = v54;
                v67 = v55;
                v68 = v56;
                // v57 += 16;
                v69 = v58;
                while ((v59 as i64) == 0_i64) {
                    v58 = 0_i64;
                    v59 = (0_i64 as i32);
                    v60 = v49;
                    v61 = v50;
                    v62 = v51;
                    v63 = v52;
                    v64 = ((v59 as i64) as i32);
                    v65 = v58;
                    v66 = v54;
                    v67 = v55;
                    v68 = v56;
                    // v57 += 16;
                    v69 = v58;
                }
                { _block = CfgBlock::Lab1318c45; continue; }
                _block = CfgBlock::Lab1318c45;
                continue;
            }
            CfgBlock::Lab1318c45 => {
                v70 = v61;
                v71 = 0_i64;
                v72 = (v71.wrapping_add(v70));
                v73 = (0_i64 as i8);
                v74 = v72;
                v75 = v71;
                v76 = ((v73 as i64) as i8);
                if ((v73 as i64) >= 0_i64) {
                    v77 = 0_i64;
                    v78 = (v70.wrapping_add(v77));
                    v74 = v78;
                    v75 = v77;
                    v76 = (0_i64 as i8);
                }
                // *v74 = 40;
                // *(char *)(v70 + 16 + (v75 - 16 & v62)) = 40;
                v79 = 0_i64;
                v80 = (v70.wrapping_sub(v79));
                // *(int64_t *)(v70 - 32 - v79) = v68;
                // *(int64_t *)(v80 - 24) = v67;
                // *(int64_t *)(v80 - 16) = v63;
                // *(int64_t *)(v80 - 8) = (int64_t)&g154;
                v81 = 0_i64;
                v82 = (0_i64 as i128);
                // unsigned char v83 = v76 % 2;
                v84 = (0_i64 as i128);
                // *v81 = (int128_t)__asm_movdqa(__asm_psubq(v82, v84));
                v18 = 0_i64;
                v19 = 0_i64;
                v17 = v63;
                v13 = v65;
                v26 = v66;
                v14 = v67;
                v15 = v68;
                { _block = CfgBlock::Lab1318cbb; continue; }
                _block = CfgBlock::Lab1318cbb;
                continue;
            }
            CfgBlock::Lab1318cbb => {
                result = v17;
                v27 = (v14 ^ v85);
                v28 = ((v15 ^ v85) | v27);
                if (v28 == 0_i64) {
                    return result;
                }
                v25 = v19;
                panic!("runtime panic");
                v47 = result;
                { _block = CfgBlock::Lab1318cef; continue; }
                break;
            }
        }
    }
    0_i64
}

// evidence=retdec-exact | addr=0xcec863 | size=191B | source=crates/kr-ui/src/lib.rs:810
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_cec863(a1: i64) -> i64 {
    let mut v1: i128 = 0_i128;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i128 = 0_i128;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    // function_ceca8b((int64_t *)&v1, a1 + (int64_t)&g325, &g52);
    v2 = (v1 as i64);
    if (v2 != 0_i64) {
        // __asm_movups_93(0, __asm_movups(v4));
        v5 = 0_i64;
        // *(int64_t *)v5 = 0;
        // *(int64_t *)(v5 + 8) = 8;
        // *(int64_t *)(v5 + 16) = 0;
        v3 = 0_i64;
    }
    if (0_i64 != 0_i64) {
        panic!("runtime panic");
    }
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xcfcc40 | size=177B | source=crates/kr-ui/src/lib.rs:810
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_cfcc40(a1: i64) -> i64 {
    let mut v1: i128 = 0_i128;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i128 = 0_i128;
    let mut v5: i64 = 0_i64;
    let mut v6: i32 = 0_i32;
    // function_ceca8b((int64_t *)&v1, a1 + (int64_t)&g325, &g57);
    v2 = (v1 as i64);
    if (v2 != 0_i64) {
        // __asm_movups_93(0, __asm_movups(v4));
        // *(char *)function_cd27c1(1, 1) = 0;
        v3 = 0_i64;
    }
    v6 = (0_i64 as i32);
    if ((v6 as i64) != 0_i64) {
        panic!("runtime panic");
    }
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xd03797 | size=243B | source=crates/kr-ui/src/lib.rs:810
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d03797(a1: i64) -> i64 {
    let mut v1: i128 = 0_i128;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i128 = 0_i128;
    let mut v5: i128 = 0_i128;
    let mut v6: i64 = 0_i64;
    let mut v7: i128 = 0_i128;
    let mut v8: i64 = 0_i64;
    let mut v9: i32 = 0_i32;
    // function_ceca8b((int64_t *)&v1, a1 + (int64_t)&g325, &g58);
    v2 = (v1 as i64);
    if (v2 != 0_i64) {
        v5 = (0_i64 as i128);
        // __asm_movups_93(0, v5);
        v6 = 0_i64;
        // *(int64_t *)v6 = 0;
        // *(int64_t *)(v6 + 8) = 8;
        v7 = (0_i64 as i128);
        // __asm_movups_93(*(int128_t *)(v6 + 16), v7);
        // *(int64_t *)(v6 + 32) = 8;
        // __asm_movups_93(*(int128_t *)(v6 + 40), v7);
        // *(int64_t *)(v6 + 56) = 8;
        // __asm_movups_93(*(int128_t *)(v6 + 64), v7);
        // *(int64_t *)(v6 + 80) = 8;
        // __asm_movups_93(*(int128_t *)(v6 + 88), v7);
        // *(int64_t *)(v6 + 104) = 8;
        // *(int64_t *)(v6 + 112) = 0;
        // *(int32_t *)(v6 + 120) = 0;
        // *(int32_t *)(v6 + 128) = 0;
        v3 = 0_i64;
    }
    v9 = (0_i64 as i32);
    if ((v9 as i64) != 0_i64) {
        panic!("runtime panic");
    }
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xd16402 | size=210B | source=crates/kr-ui/src/lib.rs:810
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d16402(a1: i64) -> i64 {
    let mut v1: i128 = 0_i128;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i128 = 0_i128;
    let mut v5: i128 = 0_i128;
    let mut v6: i64 = 0_i64;
    let mut v7: i128 = 0_i128;
    let mut v8: i64 = 0_i64;
    // function_ceca8b((int64_t *)&v1, a1 + (int64_t)&g325, &g59);
    v2 = (v1 as i64);
    if (v2 != 0_i64) {
        v5 = (0_i64 as i128);
        // __asm_movups_93(0, v5);
        v6 = 0_i64;
        // *(int64_t *)v6 = 0;
        // *(int64_t *)(v6 + 8) = 1;
        v7 = (0_i64 as i128);
        // __asm_movups_93(*(int128_t *)(v6 + 16), v7);
        // *(int64_t *)(v6 + 32) = 8;
        // *(int64_t *)(v6 + 56) = 0;
        // __asm_movups_93(*(int128_t *)(v6 + 40), v7);
        v3 = 0_i64;
    }
    if (0_i64 != 0_i64) {
        panic!("runtime panic");
    }
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xd1911a | size=268B | source=crates/kr-ui/src/lib.rs:810
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d1911a(a1: i64) -> i64 {
    let mut v1: i128 = 0_i128;
    let mut v10: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i128 = 0_i128;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i128 = 0_i128;
    let mut v9: i128 = 0_i128;
    // function_ceca8b((int64_t *)&v1, a1 + (int64_t)&g325, &g61);
    v2 = (v1 as i64);
    if (v2 != 0_i64) {
        // __asm_movups_93(0, __asm_movups(v4));
        v5 = 0_i64;
        v6 = 0_i64;
        v7 = 0_i64;
        v8 = (0_i64 as i128);
        // __asm_movups_93(*(int128_t *)v7, v8);
        v9 = (0_i64 as i128);
        // __asm_movups_93(*(int128_t *)(v7 + 16), v9);
        // *(int64_t *)(v7 + 32) = v5;
        // *(int64_t *)(v7 + 40) = (int64_t)&g61;
        // __asm_movups_93(*(int128_t *)(v7 + 48), v8);
        // __asm_movups_93(*(int128_t *)(v7 + 64), v9);
        // *(int64_t *)(v7 + 80) = v6;
        // *(int64_t *)(v7 + 88) = (int64_t)&g61;
        v3 = 0_i64;
    }
    if (0_i64 != 0_i64) {
        panic!("runtime panic");
    }
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xd19bf2 | size=222B | source=crates/kr-ui/src/lib.rs:810
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d19bf2(a1: i64) -> i64 {
    let mut v1: i128 = 0_i128;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i128 = 0_i128;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    // function_ceca8b((int64_t *)&v1, a1 + (int64_t)&g325, &g65);
    v2 = (v1 as i64);
    if (v2 != 0_i64) {
        // __asm_movups_93(0, __asm_movups(v4));
        v5 = 0_i64;
        v6 = 0_i64;
        // __asm_movups_93(*(int128_t *)v6, __asm_movaps(*(int128_t *)&g305));
        // __asm_movups_93(*(int128_t *)(v6 + 16), __asm_movaps(g306));
        // *(int64_t *)(v6 + 32) = v5;
        // *(int64_t *)(v6 + 40) = (int64_t)&g65;
        v3 = 0_i64;
    }
    if (0_i64 != 0_i64) {
        panic!("runtime panic");
    }
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xd19efb | size=191B | source=crates/kr-ui/src/lib.rs:810
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d19efb(a1: i64) -> i64 {
    let mut v1: i128 = 0_i128;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i128 = 0_i128;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i32 = 0_i32;
    // function_ceca8b((int64_t *)&v1, a1 + (int64_t)&g325, &g67);
    v2 = (v1 as i64);
    if (v2 != 0_i64) {
        // __asm_movups_93(0, __asm_movups(v4));
        v5 = 0_i64;
        // *(int64_t *)v5 = 0;
        // *(int64_t *)(v5 + 8) = 8;
        // *(int64_t *)(v5 + 16) = 0;
        v3 = 0_i64;
    }
    v7 = (0_i64 as i32);
    if ((v7 as i64) != 0_i64) {
        panic!("runtime panic");
    }
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xd1a3f8 | size=214B | source=crates/kr-ui/src/lib.rs:810
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d1a3f8(a1: i64) -> i64 {
    let mut v1: i128 = 0_i128;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i128 = 0_i128;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i32 = 0_i32;
    // function_ceca8b((int64_t *)&v1, a1 + (int64_t)&g433, &g11);
    v2 = (v1 as i64);
    if (v2 != 0_i64) {
        // __asm_movups_92(0, __asm_movups(v4));
        v6 = 0_i64;
        // *(int64_t *)v6 = 0;
        // *(int64_t *)(v6 + 16) = 0;
        // *(int64_t *)(v6 + 32) = 0;
        // *(int64_t *)(v6 + 48) = 0;
        // *(int64_t *)(v6 + 56) = 8;
        // *(int64_t *)(v6 + 64) = 0;
        // *(char *)(v6 + 72) = -1;
        // *(char *)(v6 + 104) = 0;
        v3 = 0_i64;
    }
    v7 = (0_i64 as i32);
    if ((v7 as i64) != 0_i64) {
        panic!("runtime panic");
    }
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xd1a66e | size=177B | source=crates/kr-ui/src/lib.rs:810
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d1a66e(a1: i64) -> i64 {
    let mut v1: i128 = 0_i128;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i128 = 0_i128;
    let mut v5: i64 = 0_i64;
    // function_ceca8b((int64_t *)&v1, a1 + (int64_t)&g433, &g12);
    v2 = (v1 as i64);
    if (v2 != 0_i64) {
        // __asm_movups_92(0, __asm_movups(v4));
        // *(char *)function_cd27c1(1, 1, (int64_t)&g12, v5) = 0;
        v3 = 0_i64;
    }
    if (0_i64 != 0_i64) {
        panic!("runtime panic");
    }
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xd2a8b5 | size=302B | source=crates/kr-ui/src/lib.rs:810
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d2a8b5(a1: i64) -> i64 {
    let mut v1: i128 = 0_i128;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i128 = 0_i128;
    let mut v5: i128 = 0_i128;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i128 = 0_i128;
    // function_ceca8b((int64_t *)&v1, a1 + (int64_t)&g433, &g15);
    v2 = (v1 as i64);
    if (v2 != 0_i64) {
        v5 = (0_i64 as i128);
        // __asm_movups_92(0, v5);
        v7 = 0_i64;
        // *(int64_t *)v7 = 0;
        // *(int64_t *)(v7 + 8) = 1;
        v8 = (0_i64 as i128);
        // __asm_movups_92(*(int128_t *)(v7 + 16), v8);
        // *(int64_t *)(v7 + 32) = 1;
        // __asm_movups_92(*(int128_t *)(v7 + 40), v8);
        // *(int64_t *)(v7 + 56) = 1;
        // *(int64_t *)(v7 + 64) = 0;
        // *(int64_t *)(v7 + 72) = -1;
        // *(int64_t *)(v7 + 96) = 0;
        // *(int16_t *)(v7 + 112) = 0;
        // *(int64_t *)(v7 + 120) = 0;
        // *(int64_t *)(v7 + 128) = 1;
        // __asm_movups_92(*(int128_t *)(v7 + 136), v8);
        // *(int64_t *)(v7 + 152) = 1;
        // __asm_movups_92(*(int128_t *)(v7 + 160), v8);
        // *(int64_t *)(v7 + 176) = 1;
        // *(int64_t *)(v7 + 184) = 0;
        // *(int64_t *)(v7 + 192) = -1;
        // *(int64_t *)(v7 + 216) = 0;
        // *(int16_t *)(v7 + 232) = 0;
        v3 = 0_i64;
    }
    if (0_i64 != 0_i64) {
        panic!("runtime panic");
    }
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xd2aa3f | size=177B | source=crates/kr-ui/src/lib.rs:810
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d2aa3f(a1: i64) -> i64 {
    let mut v1: i128 = 0_i128;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i128 = 0_i128;
    let mut v5: i64 = 0_i64;
    // function_ceca8b((int64_t *)&v1, a1 + (int64_t)&g433, &g16);
    v2 = (v1 as i64);
    if (v2 != 0_i64) {
        // __asm_movups_92(0, __asm_movups(v4));
        // *(char *)function_cd27c1(1, 1, (int64_t)&g16, v5) = 0;
        v3 = 0_i64;
    }
    if (0_i64 != 0_i64) {
        panic!("runtime panic");
    }
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xd2aafe | size=177B | source=crates/kr-ui/src/lib.rs:810
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d2aafe(a1: i64) -> i64 {
    let mut v1: i128 = 0_i128;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i128 = 0_i128;
    let mut v5: i64 = 0_i64;
    let mut v6: i32 = 0_i32;
    // function_ceca8b((int64_t *)&v1, a1 + (int64_t)&g433, &g17);
    v2 = (v1 as i64);
    if (v2 != 0_i64) {
        // __asm_movups_92(0, __asm_movups(v4));
        // *(char *)function_cd27c1(1, 1, (int64_t)&g17, v5) = 0;
        v3 = 0_i64;
    }
    v6 = (0_i64 as i32);
    if ((v6 as i64) != 0_i64) {
        panic!("runtime panic");
    }
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xd2b860 | size=229B | source=crates/kr-ui/src/lib.rs:810
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d2b860(a1: i64) -> i64 {
    let mut v1: i128 = 0_i128;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i128 = 0_i128;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    // function_ceca8b((int64_t *)&v1, a1 + (int64_t)&g433, &g18);
    v2 = (v1 as i64);
    if (v2 != 0_i64) {
        // __asm_movups_92(0, __asm_movups(v4));
        v6 = 0_i64;
        // *(int64_t *)v6 = 1;
        // *(int64_t *)(v6 + 8) = 1;
        // *(int64_t *)(v6 + 16) = 0;
        // *(char *)(v6 + 24) = -1;
        // *(int64_t *)(v6 + 56) = 0;
        // *(int64_t *)function_cd27c1(8, 8, (int64_t)&g18, v5) = v6;
        v3 = 0_i64;
    }
    if (0_i64 != 0_i64) {
        panic!("runtime panic");
    }
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xd3350b | size=918B | source=crates/kr-ui/src/lib.rs:810
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d3350b(a1: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i128 = 0_i128;
    let mut v10: i128 = 0_i128;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i128 = 0_i128;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i128 = 0_i128;
    let mut v19: i128 = 0_i128;
    let mut v2: i64 = 0_i64;
    let mut v20: i128 = 0_i128;
    let mut v21: i128 = 0_i128;
    let mut v22: i128 = 0_i128;
    let mut v23: i128 = 0_i128;
    let mut v24: i128 = 0_i128;
    let mut v25: i64 = 0_i64;
    let mut v26: i32 = 0_i32;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i128 = 0_i128;
    let mut v5: i128 = 0_i128;
    let mut v6: i128 = 0_i128;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    // function_ceca8b((int64_t *)&v1, a1 + (int64_t)&g433, &g20);
    v2 = (v1 as i64);
    if (v2 != 0_i64) {
        v5 = (0_i64 as i128);
        v7 = 0_i64;
        // __asm_movups_92(0, v5);
        v8 = 0_i64;
        v9 = 0_i64;
        // *(int64_t *)v9 = 1;
        // *(int64_t *)(v9 + 8) = 1;
        v10 = (0_i64 as i128);
        // __asm_movups_92(*(int128_t *)(v9 + 16), v10);
        // *(int64_t *)(v9 + 32) = 8;
        // *(int64_t *)(v9 + 40) = 0;
        v11 = 0_i64;
        // function_19ff2f0((int64_t *)&v1);
        v12 = 0_i64;
        // function_19ff2f0((int64_t *)&v13);
        v14 = 0_i64;
        v15 = 0_i64;
        v16 = 0_i64;
        v17 = 0_i64;
        // *(int64_t *)v8 = 1;
        // *(int64_t *)(v8 + 8) = 1;
        v18 = (0_i64 as i128);
        // __asm_movups_92(*(int128_t *)(v8 + 16), v18);
        // *(int64_t *)(v8 + 32) = 8;
        // __asm_movups_92(*(int128_t *)(v8 + 40), v18);
        // *(int64_t *)(v8 + 56) = 8;
        // __asm_movups_92(*(int128_t *)(v8 + 64), v18);
        // *(int64_t *)(v8 + 80) = 8;
        // __asm_movups_92(*(int128_t *)(v8 + 88), v18);
        // *(int64_t *)(v8 + 104) = 8;
        // __asm_movups_92(*(int128_t *)(v8 + 112), v18);
        // *(int64_t *)(v8 + 128) = 8;
        // __asm_movups_92(*(int128_t *)(v8 + 136), v18);
        // *(int64_t *)(v8 + 152) = 8;
        // __asm_movups_92(*(int128_t *)(v8 + 160), v18);
        // *(int64_t *)(v8 + 176) = 8;
        // *(int64_t *)(v8 + 184) = 0;
        // *(int32_t *)(v8 + 192) = 0;
        // *(int64_t *)(v8 + 200) = v9;
        v19 = (0_i64 as i128);
        // __asm_movups_92(*(int128_t *)(v8 + 224), v19);
        v20 = (0_i64 as i128);
        // __asm_movups_92(*(int128_t *)(v8 + 208), v20);
        // *(int64_t *)(v8 + 240) = v11;
        // *(int64_t *)(v8 + 248) = (int64_t)&g20;
        v21 = (0_i64 as i128);
        v22 = (0_i64 as i128);
        // __asm_movups_92(*(int128_t *)(v8 + 288), __asm_movups(v4));
        // __asm_movups_92(*(int128_t *)(v8 + 272), v22);
        // __asm_movups_92(*(int128_t *)(v8 + 256), v21);
        // __asm_movups_92(*(int128_t *)(v8 + 320), v19);
        // __asm_movups_92(*(int128_t *)(v8 + 304), v20);
        // *(int64_t *)(v8 + 336) = v12;
        // *(int64_t *)(v8 + 344) = (int64_t)&g20;
        v23 = (0_i64 as i128);
        v24 = (0_i64 as i128);
        // __asm_movups_92(*(int128_t *)(v8 + 384), __asm_movups(v4));
        // __asm_movups_92(*(int128_t *)(v8 + 368), v24);
        // __asm_movups_92(*(int128_t *)(v8 + 352), v23);
        // __asm_movups_92(*(int128_t *)(v8 + 400), v20);
        // __asm_movups_92(*(int128_t *)(v8 + 416), v19);
        // *(int64_t *)(v8 + 432) = v14;
        // *(int64_t *)(v8 + 440) = (int64_t)&g20;
        // __asm_movups_92(*(int128_t *)(v8 + 464), v19);
        // __asm_movups_92(*(int128_t *)(v8 + 448), v20);
        // *(int64_t *)(v8 + 480) = v15;
        // *(int64_t *)(v8 + 488) = (int64_t)&g20;
        // __asm_movups_92(*(int128_t *)(v8 + 512), v19);
        // __asm_movups_92(*(int128_t *)(v8 + 496), v20);
        // *(int64_t *)(v8 + 528) = v16;
        // *(int64_t *)(v8 + 536) = (int64_t)&g20;
        // __asm_movups_92(*(int128_t *)(v8 + 560), v19);
        // __asm_movups_92(*(int128_t *)(v8 + 544), v20);
        // *(int64_t *)(v8 + 576) = v17;
        // *(int64_t *)(v8 + 584) = (int64_t)&g20;
        // *(int64_t *)(v8 + 592) = 1;
        // *(int64_t *)(v8 + 600) = 1;
        // __asm_rep_stosb_memset((char *)(v8 + 608), 0, 136);
        // __asm_movups_92(*(int128_t *)(v8 + 744), __asm_movaps(g19));
        // *(int64_t *)(v8 + 760) = -1;
        // *(int16_t *)(v8 + 768) = 0;
        // *(int64_t *)function_cd27c1(8, 8, (int64_t)&g20, 0) = v8;
        v3 = 0_i64;
    }
    v26 = (0_i64 as i32);
    if ((v26 as i64) != 0_i64) {
        panic!("runtime panic");
    } else {
        v27 = 0_i64;
        v28 = v27;
        // *v28 = *v28 + 1;
        result = v27;
    }
    return result;
    0_i64
}

// evidence=retdec-exact | addr=0xdcf50f | size=759B | source=crates/kr-ui/src/lib.rs:810
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_dcf50f(a1: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i128 = 0_i128;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i128 = 0_i128;
    let mut v14: i64 = 0_i64;
    let mut v15: i128 = 0_i128;
    let mut v16: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
    let mut v18: i128 = 0_i128;
    let mut v19: i128 = 0_i128;
    let mut v2: i64 = 0_i64;
    let mut v20: i128 = 0_i128;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i128 = 0_i128;
    let mut v25: i64 = 0_i64;
    let mut v26: i128 = 0_i128;
    let mut v27: i32 = 0_i32;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v3: i32 = 0_i32;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i128 = 0_i128;
    let mut v7: i128 = 0_i128;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    // function_ceca8b((int64_t *)&v1, a1 + (int64_t)&g485, &g7);
    v2 = (v1 as i64);
    v4 = (v3 as i64);
    v5 = v4;
    if (v2 != 0_i64) {
        v7 = (0_i64 as i128);
        // __asm_movups_93(0, v7);
        v8 = 0_i64;
        v9 = 0_i64;
        // *(int64_t *)v9 = 1;
        // *(int64_t *)(v9 + 8) = 1;
        // __asm_movups_93(*(int128_t *)(v9 + 16), __asm_xorps(v7, v7));
        // *(int64_t *)(v9 + 32) = 8;
        // *(int64_t *)(v9 + 40) = 0;
        v10 = 0_i64;
        v11 = 0_i64;
        v12 = 0_i64;
        // __asm_movups_93(v6, __asm_movaps_98(*(int128_t *)&g443));
        v13 = (0_i64 as i128);
        // __asm_movups_93(v6, v13);
        v14 = 0_i64;
        // *(int64_t *)v14 = 1;
        // *(int64_t *)(v14 + 8) = 1;
        v15 = (0_i64 as i128);
        // __asm_movups_93(*(int128_t *)(v14 + 16), v15);
        // *(int64_t *)(v14 + 32) = 8;
        // __asm_movups_93(*(int128_t *)(v14 + 40), v15);
        // *(int64_t *)(v14 + 56) = 8;
        // __asm_movups_93(*(int128_t *)(v14 + 64), v15);
        // *(int64_t *)(v14 + 80) = 8;
        // *(int64_t *)(v14 + 88) = 0;
        // *(int64_t *)(v14 + 96) = -2;
        v16 = (0_i64 as i128);
        v17 = (0_i64 as i128);
        v18 = (0_i64 as i128);
        // __asm_movups_93(*(int128_t *)(v14 + 104), v16);
        // __asm_movups_93(*(int128_t *)(v14 + 120), v17);
        // __asm_movups_93(*(int128_t *)(v14 + 136), v18);
        // *(int64_t *)(v14 + 152) = v10;
        // *(int64_t *)(v14 + 160) = v4;
        v19 = (0_i64 as i128);
        // __asm_movups_93(*(int128_t *)(v14 + 168), v19);
        v20 = (0_i64 as i128);
        // __asm_movups_93(*(int128_t *)(v14 + 184), v20);
        // *(int64_t *)(v14 + 200) = v11;
        // *(int64_t *)(v14 + 208) = v4;
        // __asm_movups_93(*(int128_t *)(v14 + 232), v20);
        // __asm_movups_93(*(int128_t *)(v14 + 216), v19);
        // *(int64_t *)(v14 + 248) = v12;
        // *(int64_t *)(v14 + 256) = v4;
        // *(char *)(v14 + 264) = 0;
        v21 = 0_i64;
        v22 = 0_i64;
        v23 = 0_i64;
        // *(int64_t *)v23 = 1;
        // *(int64_t *)(v23 + 8) = 1;
        v24 = (0_i64 as i128);
        // __asm_movups_93(*(int128_t *)(v23 + 16), v24);
        // *(int64_t *)(v23 + 40) = 0;
        // *(char *)(v23 + 48) = 0;
        v25 = 0_i64;
        // *(int64_t *)v8 = 1;
        // *(int64_t *)(v8 + 8) = 1;
        v26 = (0_i64 as i128);
        // __asm_movups_93(*(int128_t *)(v8 + 16), v26);
        // *(int64_t *)(v8 + 32) = 8;
        // __asm_movups_93(*(int128_t *)(v8 + 40), v26);
        // *(int64_t *)(v8 + 56) = 8;
        // __asm_movups_93(*(int128_t *)(v8 + 64), v26);
        // *(int64_t *)(v8 + 80) = 8;
        // *(int64_t *)(v8 + 88) = 0;
        // *(int64_t *)(v8 + 96) = v9;
        // *(int64_t *)(v8 + 104) = v14;
        // *(int64_t *)(v8 + 112) = v21;
        // *(int64_t *)(v8 + 120) = v22;
        // *(int64_t *)(v8 + 128) = v23;
        // *(int64_t *)(v8 + 136) = v25;
        // *(int64_t *)(v8 + 144) = 0;
        // *(char *)(v8 + 152) = 0;
        // *(int16_t *)(v8 + 154) = 512;
        // *(char *)(v8 + 156) = 2;
        // *(int64_t *)function_cd27c1(8, 8) = v8;
        v5 = 0_i64;
    }
    v27 = (0_i64 as i32);
    if ((v27 as i64) != 0_i64) {
        panic!("runtime panic");
    } else {
        v28 = 0_i64;
        v29 = v28;
        // *v29 = *v29 + 1;
        result = v28;
    }
    return result;
    0_i64
}

// evidence=native-exact | addr=0x1290330 | size=437B | source=crates/kr-ui/src/lib.rs:923 | panic_locs=1
// attributed_module=kr_ui | attr_crate=kr-ui | attr_source=crates/kr-ui/src/lib.rs:923 | confidence=high
pub fn sub_1290330() {
    todo!()
}

// evidence=native-exact | addr=0x11acdd0 | size=87339B | source=crates/kr-ui/src/lib.rs:1319 | panic_locs=20
// attributed_module=kr_ui::interact | attr_crate=kr-ui | attr_source=crates/kr-ui/src/interact.rs:189 | confidence=low (uncertain)
pub fn sub_11acdd0() {
    todo!()
}

// evidence=native-exact | addr=0x11ef150 | size=348B | source=crates/kr-ui/src/lib.rs:3742 | panic_locs=2
// attributed_module=kr_ui | attr_crate=kr-ui | attr_source=crates/kr-ui/src/lib.rs:3742 | confidence=high
pub fn sub_11ef150() {
    todo!()
}

// evidence=native-exact | addr=0x11f0000 | size=1255B | source=crates/kr-ui/src/lib.rs:3768 | panic_locs=1
// attributed_module=kr_ui | attr_crate=kr-ui | attr_source=crates/kr-ui/src/lib.rs:3768 | confidence=high
pub fn sub_11f0000() {
    todo!()
}

// evidence=native-exact | addr=0x11dcc80 | size=4762B | source=crates/kr-ui/src/lib.rs:4416 | panic_locs=17
// attributed_module=kr_ui | attr_crate=kr-ui | attr_source=crates/kr-ui/src/lib.rs:4416 | confidence=high
pub fn sub_11dcc80() {
    todo!()
}

// evidence=native-exact | addr=0x11df340 | size=41328B | source=crates/kr-ui/src/lib.rs:4825 | panic_locs=20
// attributed_module=kr_ui | attr_crate=kr-ui | attr_source=crates/kr-ui/src/lib.rs:4824 | confidence=high
pub fn sub_11df340() {
    todo!()
}

// evidence=native-exact | addr=0x1144cb0 | size=454B | source=crates/kr-ui/src/lib.rs:5277 | panic_locs=1
// attributed_module=kr_ui | attr_crate=kr-ui | attr_source=crates/kr-ui/src/lib.rs:5277 | confidence=high
pub fn sub_1144cb0() {
    todo!()
}

// evidence=native-neighbor | addr=0xd2a9e3 | size=22B | source=crates/kr-ui/src/lib.rs:? | panic_locs=0
pub fn sub_d2a9e3() {
    todo!()
}

// evidence=native-neighbor | addr=0xd2a9f9 | size=14B | source=crates/kr-ui/src/lib.rs:? | panic_locs=0
pub fn sub_d2a9f9() {
    todo!()
}

// evidence=native-neighbor | addr=0xd2aa07 | size=56B | source=crates/kr-ui/src/lib.rs:? | panic_locs=0
pub fn sub_d2aa07() {
    todo!()
}

// evidence=native-neighbor | addr=0xd2aaf0 | size=14B | source=crates/kr-ui/src/lib.rs:? | panic_locs=0
pub fn sub_d2aaf0() {
    todo!()
}
