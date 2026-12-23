// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-ui/src/color.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=retdec-exact | addr=0x10c1f40 | size=1180B | source=crates/kr-ui/src/color.rs:146
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_10c1f40(result: i64, a2: i64, size: u64) -> i64 {
    let mut data: i64 = 0_i64;
    let mut mem: Vec<u8> = Vec::new();
    let mut memcmp_rc: i32 = 0_i32;
    let mut memcmp_rc2: i32 = 0_i32;
    let mut memcmp_rc3: i32 = 0_i32;
    let mut memcmp_rc4: i32 = 0_i32;
    let mut memcmp_rc5: i32 = 0_i32;
    let mut memcmp_rc6: i32 = 0_i32;
    let mut memcmp_rc7: i32 = 0_i32;
    let mut memcmp_rc8: i32 = 0_i32;
    let mut memcmp_rc9: i32 = 0_i32;
    let mut n: i64 = 0_i64;
    let mut result2: i64 = 0_i64;
    let mut result3: i64 = 0_i64;
    let mut str: i64 = 0_i64;
    let mut str2: i64 = 0_i64;
    let mut str3: i64 = 0_i64;
    let mut str4: i64 = 0_i64;
    let mut str5: i64 = 0_i64;
    let mut str6: i64 = 0_i64;
    let mut str7: i64 = 0_i64;
    let mut str8: i64 = 0_i64;
    let mut str9: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v10: i128 = 0_i128;
    let mut v11: i128 = 0_i128;
    let mut v12: i128 = 0_i128;
    let mut v13: bool = false;
    let mut v14: i64 = 0_i64;
    let mut v15: bool = false;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i32 = 0_i32;
    let mut v19: i128 = 0_i128;
    let mut v2: bool = false;
    let mut v20: i128 = 0_i128;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: u64 = 0_u64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: u64 = 0_u64;
    let mut v29: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: u64 = 0_u64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: u64 = 0_u64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: u64 = 0_u64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v40: u64 = 0_u64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: u64 = 0_u64;
    let mut v44: u64 = 0_u64;
    let mut v45: i64 = 0_i64;
    let mut v46: u64 = 0_u64;
    let mut v47: u32 = 0_u32;
    let mut v48: i128 = 0_i128;
    let mut v49: i128 = 0_i128;
    let mut v5: i64 = 0_i64;
    let mut v50: i128 = 0_i128;
    let mut v51: i8 = 0_i8;
    let mut v52: i128 = 0_i128;
    let mut v53: i128 = 0_i128;
    let mut v54: i64 = 0_i64;
    let mut v55: i64 = 0_i64;
    let mut v56: i64 = 0_i64;
    let mut v57: i128 = 0_i128;
    let mut v58: i64 = 0_i64;
    let mut v59: i128 = 0_i128;
    let mut v6: i64 = 0_i64;
    let mut v60: i128 = 0_i128;
    let mut v61: i128 = 0_i128;
    let mut v62: i64 = 0_i64;
    let mut v63: i128 = 0_i128;
    let mut v64: i128 = 0_i128;
    let mut v65: i128 = 0_i128;
    let mut v66: i64 = 0_i64;
    let mut v67: i64 = 0_i64;
    let mut v68: i128 = 0_i128;
    let mut v69: i128 = 0_i128;
    let mut v7: i64 = 0_i64;
    let mut v70: i128 = 0_i128;
    let mut v71: i128 = 0_i128;
    let mut v72: i128 = 0_i128;
    let mut v73: i128 = 0_i128;
    let mut v74: i128 = 0_i128;
    let mut v75: i128 = 0_i128;
    let mut v76: i64 = 0_i64;
    let mut v77: i64 = 0_i64;
    let mut v78: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Lab10c1f83,
        Lab10c20fb,
        Lab10c2118,
        Lab10c20cf,
        Lab10c20e8,
        Lab10c2060,
        Lab10c1ff0,
        Lab10c2090,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                v1 = 0_i64;
                v2 = (1_i64 != 0_i64);
                v3 = (size as i64);
                while (v1 != (size as i64)) {
                    if (0_i64 < 91_i64) {
                        if ((size as i64) >= 0_i64) {
                            mem = vec![0u8; ((size as i64) as usize).min(65536)];
                            if mem.is_empty() {
                                panic!("allocation failed");
                                v7 = (size as i64);
                                { _block = CfgBlock::Lab10c20cf; continue; }
                            } else {
                                v8 = (mem.len() as i64);
                                v4 = v8;
                                v7 = 0_i64;
                                if ((size as i64) >= 8_i64) {
                                    v6 = 0_i64;
                                    if ((size as i64) >= 32_i64) {
                                        v9 = 0_i64;
                                        v10 = (0_i64 as i128);
                                        v11 = (0_i64 as i128);
                                        v12 = (0_i64 as i128);
                                        v5 = 0_i64;
                                        { _block = CfgBlock::Lab10c1ff0; continue; }
                                    } else {
                                        { _block = CfgBlock::Lab10c2060; continue; }
                                    }
                                } else {
                                    { _block = CfgBlock::Lab10c20cf; continue; }
                                }
                            }
                        } else {
                            v2 = (0_i64 != 0_i64);
                            panic!("capacity overflow");
                            { _block = CfgBlock::Lab10c1f83; continue; }
                        }
                    }
                    // v1++;
                    v2 = (1_i64 != 0_i64);
                    v3 = (size as i64);
                }
                { _block = CfgBlock::Lab10c1f83; continue; }
                _block = CfgBlock::Lab10c1f83;
                continue;
            }
            CfgBlock::Lab10c1f83 => {
                v13 = ((v2 as i64) != 0_i64);
                v14 = v3;
                data = a2;
                v15 = ((v2 as i64) != 0_i64);
                v16 = v3;
                v17 = a2;
                if ((size as i64) == 11_i64) {
                    { _block = CfgBlock::Lab10c20fb; continue; }
                } else {
                    { _block = CfgBlock::Lab10c2118; continue; }
                }
                _block = CfgBlock::Lab10c20fb;
                continue;
            }
            CfgBlock::Lab10c20fb => {
                v18 = (0_i64 as i32);
                v15 = ((v13 as i64) != 0_i64);
                v16 = v14;
                v17 = data;
                if ((v18 as i64) == 0_i64) {
                    v20 = ((v19 as i64) as i128);
                    // *(int128_t *)(result + 4) = (int128_t)__asm_movdqu(__asm_pxor(v20, v20));
                    // *(int32_t *)result = 1;
                    if ((v13 as i64) != 0_i64) {
                        return result;
                    }
                    // free((int64_t *)v14);
                    return 0_i64;
                }
                { _block = CfgBlock::Lab10c2118; continue; }
                _block = CfgBlock::Lab10c2118;
                continue;
            }
            CfgBlock::Lab10c2118 => {
                n = 0_i64;
                str = v17;
                memcmp_rc = (0_i64 as i32);
                v21 = 0_i64;
                v22 = 0_i64;
                v23 = (v22 | 37_i64);
                v24 = 0_i64;
                str2 = 0_i64;
                v25 = (0_i64 as u64);
                memcmp_rc2 = (0_i64 as i32);
                v26 = 0_i64;
                v27 = 0_i64;
                str3 = 0_i64;
                v28 = (0_i64 as u64);
                memcmp_rc3 = (0_i64 as i32);
                v29 = 0_i64;
                v30 = 0_i64;
                str4 = 0_i64;
                v31 = (0_i64 as u64);
                memcmp_rc4 = (0_i64 as i32);
                v32 = 0_i64;
                v33 = 0_i64;
                str5 = 0_i64;
                v34 = (0_i64 as u64);
                memcmp_rc5 = (0_i64 as i32);
                v35 = 0_i64;
                v36 = 0_i64;
                str6 = 0_i64;
                v37 = (0_i64 as u64);
                memcmp_rc6 = (0_i64 as i32);
                v38 = 0_i64;
                v39 = 0_i64;
                str7 = 0_i64;
                v40 = (0_i64 as u64);
                memcmp_rc7 = (0_i64 as i32);
                v41 = 0_i64;
                v42 = 0_i64;
                str8 = 0_i64;
                v43 = (0_i64 as u64);
                memcmp_rc8 = (0_i64 as i32);
                v44 = (0_i64 as u64);
                v45 = 0_i64;
                str9 = 0_i64;
                v46 = (0_i64 as u64);
                memcmp_rc9 = (0_i64 as i32);
                if (0_i64 == 0_i64) {
                    if ((v44 as i64) >= 148_i64) {
                        panic!("index out of bounds");
                        return result2;
                    }
                    v47 = (0_i64 as u32);
                    v48 = (0_i64 as i128);
                    v49 = (0_i64 as i128);
                    v50 = (0_i64 as i128);
                    // __asm_movups_96(*(int128_t *)(result + 4), v50);
                    // *(int32_t *)result = 1;
                    result3 = 1_i64;
                    if ((v15 as i64) != 0_i64) {
                        return 1_i64;
                    }
                } else {
                    // *(int32_t *)result = 0;
                    result3 = 0_i64;
                    if ((v15 as i64) != 0_i64) {
                        return 0_i64;
                    }
                }
                if ((size as i64) != 0_i64) {
                    // free((int64_t *)v16);
                    return 0_i64;
                }
                return result3;
                _block = CfgBlock::Lab10c20cf;
                continue;
            }
            CfgBlock::Lab10c20cf => {
                v51 = (0_i64 as i8);
                // *(char *)(v7 + v4) = 32 * (char)(v51 < 91) | v51;
                v53 = ((v52 as i64) as i128);
                v54 = v4;
                v55 = (v7.wrapping_add(1_i64));
                { _block = CfgBlock::Lab10c20e8; continue; }
                _block = CfgBlock::Lab10c20e8;
                continue;
            }
            CfgBlock::Lab10c20e8 => {
                v56 = v54;
                v57 = ((v53 as i64) as i128);
                v52 = ((v57 as i64) as i128);
                v4 = v56;
                v7 = v55;
                if (v55 != (size as i64)) {
                    { _block = CfgBlock::Lab10c20cf; continue; }
                } else {
                    v13 = (0_i64 != 0_i64);
                    v14 = v56;
                    v19 = ((v57 as i64) as i128);
                    data = v56;
                    v15 = (0_i64 != 0_i64);
                    v16 = v56;
                    v17 = v56;
                    if ((size as i64) != 11_i64) {
                        { _block = CfgBlock::Lab10c2118; continue; }
                    } else {
                        { _block = CfgBlock::Lab10c20fb; continue; }
                    }
                }
                _block = CfgBlock::Lab10c2060;
                continue;
            }
            CfgBlock::Lab10c2060 => {
                v58 = 0_i64;
                v59 = (0_i64 as i128);
                v60 = (0_i64 as i128);
                v61 = (0_i64 as i128);
                v62 = v6;
                { _block = CfgBlock::Lab10c2090; continue; }
                _block = CfgBlock::Lab10c1ff0;
                continue;
            }
            CfgBlock::Lab10c1ff0 => {
                v67 = (v5.wrapping_add(a2));
                v68 = (0_i64 as i128);
                v69 = (0_i64 as i128);
                v70 = (0_i64 as i128);
                v71 = (0_i64 as i128);
                v72 = (0_i64 as i128);
                v73 = (0_i64 as i128);
                v74 = (0_i64 as i128);
                v75 = (0_i64 as i128);
                v76 = 0_i64;
                v77 = (v5.wrapping_add(v8));
                // *(int128_t *)v77 = (int128_t)v76;
                // *(int128_t *)(v77 + 16) = (int128_t)__asm_movdqu(v75);
                v78 = (v5.wrapping_add(32_i64));
                v5 = v78;
                if (v9 != v78) {
                    { _block = CfgBlock::Lab10c1ff0; continue; }
                } else {
                    v15 = (0_i64 != 0_i64);
                    v16 = v8;
                    v17 = v8;
                    if (v9 != (size as i64)) {
                        v6 = v9;
                        v52 = ((v10 as i64) as i128);
                        v4 = v8;
                        v7 = v9;
                        if (0_i64 == 0_i64) {
                            { _block = CfgBlock::Lab10c20cf; continue; }
                        } else {
                            { _block = CfgBlock::Lab10c2060; continue; }
                        }
                    } else {
                        { _block = CfgBlock::Lab10c2118; continue; }
                    }
                }
                _block = CfgBlock::Lab10c2090;
                continue;
            }
            CfgBlock::Lab10c2090 => {
                v63 = (0_i64 as i128);
                v64 = (0_i64 as i128);
                v65 = (0_i64 as i128);
                // __asm_movq_104(*(int64_t *)(v62 + v8), v65);
                v66 = (v62.wrapping_add(8_i64));
                v62 = v66;
                v53 = ((v59 as i64) as i128);
                v54 = v8;
                v55 = v58;
                if (v58 != v66) {
                    { _block = CfgBlock::Lab10c2090; continue; }
                } else {
                    { _block = CfgBlock::Lab10c20e8; continue; }
                }
                break;
            }
        }
    }
    0_i64
}
