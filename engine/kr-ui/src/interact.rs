// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-ui/src/interact.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=native-exact | addr=0x11caf70 | size=8602B | source=crates/kr-ui/src/interact.rs:228 | panic_locs=11
// attributed_module=kr_ui::input | attr_crate=kr-ui | attr_source=crates/kr-ui/src/input.rs:228 | confidence=high
pub fn sub_11caf70() {
    todo!()
}

// evidence=retdec-exact | addr=0x12f5770 | size=1818B | source=crates/kr-ui/src/interact.rs:317
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_12f5770(a1: i64, a2: u64, a3: i64, a4: i64, a5: i64, a6: i64, a7: i64) -> i64 {
    let mut data: i64 = 0_i64;
    let mut data2: i64 = 0_i64;
    let mut data3: i64 = 0_i64;
    let mut mem: Vec<u8> = Vec::new();
    let mut n: i64 = 0_i64;
    let mut result: i64 = 0_i64;
    let mut v1: i128 = 0_i128;
    let mut v10: i8 = 0_i8;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i8 = 0_i8;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i128 = 0_i128;
    let mut v20: i64 = 0_i64;
    let mut v21: u64 = 0_u64;
    let mut v22: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i32 = 0_i32;
    let mut v27: i8 = 0_i8;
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
    let mut v4: u64 = 0_u64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i64 = 0_i64;
    let mut v44: i64 = 0_i64;
    let mut v45: i32 = 0_i32;
    let mut v46: i64 = 0_i64;
    let mut v47: i32 = 0_i32;
    let mut v48: i32 = 0_i32;
    let mut v49: i128 = 0_i128;
    let mut v5: i64 = 0_i64;
    let mut v50: i128 = 0_i128;
    let mut v51: i64 = 0_i64;
    let mut v52: i64 = 0_i64;
    let mut v53: i64 = 0_i64;
    let mut v54: i128 = 0_i128;
    let mut v55: i64 = 0_i64;
    let mut v56: i64 = 0_i64;
    let mut v57: i64 = 0_i64;
    let mut v58: i128 = 0_i128;
    let mut v59: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v60: u64 = 0_u64;
    let mut v61: u64 = 0_u64;
    let mut v62: i64 = 0_i64;
    let mut v63: i64 = 0_i64;
    let mut v64: i64 = 0_i64;
    let mut v65: i64 = 0_i64;
    let mut v66: i64 = 0_i64;
    let mut v67: i128 = 0_i128;
    let mut v68: i64 = 0_i64;
    let mut v69: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v70: i64 = 0_i64;
    let mut v71: i64 = 0_i64;
    let mut v74: i64 = 0_i64;
    let mut v75: i32 = 0_i32;
    let mut v76: i64 = 0_i64;
    let mut v77: i64 = 0_i64;
    let mut v78: i64 = 0_i64;
    let mut v79: i128 = 0_i128;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Lab12f5e66,
        Lab12f5851,
        Lab12f5919,
        Lab12f5bcc,
        Lab12f5b91,
        Lab12f5962,
        Lab12f5913,
        Lab12f5981,
        Lab12f5a37,
        Lab12f5a3e,
        Lab12f5b8a,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                v2 = ((v1 as i64) as i128);
                v3 = ({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (a2 as i64).wrapping_rem(_d) } });
                v4 = (0_i64 as u64);
                v5 = a4;
                v6 = (v4 as i64);
                v7 = v3;
                if ((v4 as i64) > v3) {
                    v22 = 0_i64;
                    v14 = 0_i64;
                    v15 = 0_i64;
                    v16 = (0_i64 as i8);
                    // unsigned char v23 = v16 + 64;
                    if ((v16 as i64) < 216_i64) {
                        n = 0_i64;
                    } else {
                        n = 0_i64;
                    }
                    v24 = a3;
                    v17 = 0_i64;
                    v18 = 0_i64;
                    v19 = (v14.wrapping_add(1840_i64));
                    v20 = (v24.wrapping_add(8_i64));
                    data2 = 0_i64;
                    v21 = (0_i64 as u64);
                    v13 = v19;
                    data = v3;
                    if (n != (v21 as i64)) {
                        { _block = CfgBlock::Lab12f5851; continue; }
                    } else {
                        v25 = v19;
                        if ((v16 as i64) >= 216_i64) {
                            v25 = 0_i64;
                        }
                        data = v25;
                        v26 = (0_i64 as i32);
                        v13 = 0_i64;
                        if ((v26 as i64) == 0_i64) {
                            v11 = v18;
                            v12 = n;
                            v10 = (0_i64 as i8);
                            v8 = data2;
                            v9 = 0_i64;
                            { _block = CfgBlock::Lab12f5bcc; continue; }
                        } else {
                            { _block = CfgBlock::Lab12f5851; continue; }
                        }
                    }
                } else {
                    { _block = CfgBlock::Lab12f5e66; continue; }
                }
                _block = CfgBlock::Lab12f5e66;
                continue;
            }
            CfgBlock::Lab12f5e66 => {
                panic!("index out of bounds");
                // function_1720b0((char (**)[88])&g153);
                return 0_i64;
                _block = CfgBlock::Lab12f5851;
                continue;
            }
            CfgBlock::Lab12f5851 => {
                if ((v21 as i64) >= 25_i64) {
                    v37 = 0_i64;
                    if (v37 == 0_i64) {
                        return 0_i64;
                    }
                    v32 = v18;
                    v31 = v37;
                    v33 = data2;
                    v27 = (0_i64 as i8);
                    v28 = (v21 as i64);
                    v29 = n;
                    { _block = CfgBlock::Lab12f5919; continue; }
                } else {
                    v35 = 0_i64;
                    if ((v21 as i64) < 16_i64) {
                        if ((v21 as i64) < 8_i64) {
                            if ((v21 as i64) < 4_i64) {
                                if ((v21 as i64) < 2_i64) {
                                    v32 = v18;
                                    v31 = 0_i64;
                                    v33 = data;
                                    v27 = ((v16 as i64) as i8);
                                    v28 = 0_i64;
                                    v29 = v35;
                                    if ((v21 as i64) == 1_i64) {
                                        v32 = v18;
                                        v31 = 0_i64;
                                        v33 = data;
                                        v27 = ((v16 as i64) as i8);
                                        v28 = 0_i64;
                                        v29 = v35;
                                    }
                                    { _block = CfgBlock::Lab12f5919; continue; }
                                } else {
                                    v36 = 0_i64;
                                    v30 = 0_i64;
                                    v34 = 0_i64;
                                    { _block = CfgBlock::Lab12f5913; continue; }
                                }
                            } else {
                                v38 = 0_i64;
                                v36 = v38;
                                v30 = 0_i64;
                                v34 = 0_i64;
                                { _block = CfgBlock::Lab12f5913; continue; }
                            }
                        } else {
                            v39 = 0_i64;
                            v32 = v18;
                            v31 = v39;
                            v33 = data;
                            v27 = ((v16 as i64) as i8);
                            v28 = 0_i64;
                            v29 = v35;
                            if ((v21 as i64) != 8_i64) {
                                v40 = 0_i64;
                                v41 = (v40.wrapping_neg());
                                v32 = 0_i64;
                                v31 = v39;
                                v33 = data;
                                v27 = ((v16 as i64) as i8);
                                v28 = 0_i64;
                                v29 = v35;
                            }
                            { _block = CfgBlock::Lab12f5919; continue; }
                        }
                    } else {
                        v42 = 0_i64;
                        if ((v21 as i64) != 16_i64) {
                            v42 = 0_i64;
                        }
                        v32 = 0_i64;
                        v31 = 0_i64;
                        v33 = data;
                        v27 = ((v16 as i64) as i8);
                        v28 = 0_i64;
                        v29 = 0_i64;
                        { _block = CfgBlock::Lab12f5919; continue; }
                    }
                }
                _block = CfgBlock::Lab12f5919;
                continue;
            }
            CfgBlock::Lab12f5919 => {
                v43 = v33;
                if ((v27 as i64) == -40_i64) {
                    v44 = 0_i64;
                    // free((int64_t *)v44);
                    v43 = v44;
                }
                // *(int64_t *)v19 = v31;
                // *(int64_t *)(v14 + 1848) = v28;
                // *(int64_t *)(v14 + 1856) = v29;
                if (0_i64 != 0_i64) {
                    // function_1dd903(v43, v13, n);
                    v47 = (0_i64 as i32);
                    v46 = v32;
                    if (0_i64 == (v47 as i64)) {
                        v45 = (0_i64 as i32);
                        { _block = CfgBlock::Lab12f5962; continue; }
                    } else {
                        { _block = CfgBlock::Lab12f5b91; continue; }
                    }
                } else {
                    v48 = (0_i64 as i32);
                    v45 = (0_i64 as i32);
                    v46 = v32;
                    if (0_i64 != (v48 as i64)) {
                        { _block = CfgBlock::Lab12f5b91; continue; }
                    } else {
                        { _block = CfgBlock::Lab12f5962; continue; }
                    }
                }
                _block = CfgBlock::Lab12f5bcc;
                continue;
            }
            CfgBlock::Lab12f5bcc => {
                v50 = ((v49 as i64) as i128);
                if ((v21 as i64) >= 25_i64) {
                    v52 = 0_i64;
                    v51 = v12;
                    if (v52 == 0_i64) {
                        // function_1720b0((char (**)[88])&g153);
                        return 0_i64;
                    }
                } else {
                    v51 = 1_i64;
                    if ((v21 as i64) >= 16_i64) {
                        if ((v21 as i64) != 16_i64) {
                        }
                        v51 = 0_i64;
                    }
                }
                v53 = 0_i64;
                v54 = (0_i64 as i128);
                // __asm_movups_92(v1, v54);
                // __asm_movups_92(v1, v54);
                // __asm_movups_92(v1, v54);
                // __asm_movups_92(v1, v54);
                // __asm_movups_92(v1, v54);
                v55 = 0_i64;
                // __asm_movups_92(v1, v54);
                if ((v10 as i64) == 0_i64) {
                    if (v53 == 0_i64) {
                        result = 0_i64;
                        if (v51 == 0_i64) {
                            return result;
                        }
                        // free((int64_t *)v8);
                        return 0_i64;
                    }
                } else {
                    // function_11c6ed0(a1, v9, 27, &v55, a6, a7);
                    if (v53 == 0_i64) {
                        // function_11ac550(&v55);
                        // free((int64_t *)v8);
                        return 0_i64;
                    }
                }
                // function_11c6ed0(a1, v9, 32, &v55, a6, a7);
                // function_11ac550(&v55);
                // free((int64_t *)v8);
                return 0_i64;
                _block = CfgBlock::Lab12f5b91;
                continue;
            }
            CfgBlock::Lab12f5b91 => {
                v56 = 0_i64;
                // function_114d430(a1 + (int64_t)"M\v", v56, 33, v46, a5);
                // *(char *)(a1 + (int64_t)&g40) = 1;
                v57 = 0_i64;
                // *v57 = *v57 | 2;
                v49 = ((v58 as i64) as i128);
                v11 = v46;
                v12 = 33_i64;
                v10 = (a4 as i8);
                v8 = 0_i64;
                v9 = v56;
                { _block = CfgBlock::Lab12f5bcc; continue; }
                _block = CfgBlock::Lab12f5962;
                continue;
            }
            CfgBlock::Lab12f5962 => {
                if ((v45 as i64) != 0_i64) {
                    // function_1dd903(v43, v13, n);
                    v60 = (0_i64 as u64);
                    v59 = (v60 as i64);
                    if ((v60 as i64) >= 3_i64) {
                        { _block = CfgBlock::Lab12f5981; continue; }
                    } else {
                        { _block = CfgBlock::Lab12f5a37; continue; }
                    }
                } else {
                    v61 = (0_i64 as u64);
                    v59 = (v61 as i64);
                    if ((v61 as i64) < 3_i64) {
                        { _block = CfgBlock::Lab12f5a37; continue; }
                    } else {
                        { _block = CfgBlock::Lab12f5981; continue; }
                    }
                }
                _block = CfgBlock::Lab12f5913;
                continue;
            }
            CfgBlock::Lab12f5913 => {
                v32 = 0_i64;
                v31 = (v34 | v30);
                v33 = data;
                v27 = ((v16 as i64) as i8);
                v28 = 0_i64;
                v29 = v35;
                { _block = CfgBlock::Lab12f5919; continue; }
                _block = CfgBlock::Lab12f5981;
                continue;
            }
            CfgBlock::Lab12f5981 => {
                v62 = 0_i64;
                v63 = 0_i64;
                { _block = CfgBlock::Lab12f5a3e; continue; }
                _block = CfgBlock::Lab12f5a37;
                continue;
            }
            CfgBlock::Lab12f5a37 => {
                v62 = v59;
                v63 = 0_i64;
                { _block = CfgBlock::Lab12f5a3e; continue; }
                _block = CfgBlock::Lab12f5a3e;
                continue;
            }
            CfgBlock::Lab12f5a3e => {
                v64 = (v63.wrapping_sub(32_i64));
                v65 = 0_i64;
                v46 = v64;
                while (v65 != 0_i64) {
                    v68 = (v64.wrapping_add(32_i64));
                    v69 = (v65.wrapping_sub(32_i64));
                    v70 = v68;
                    if (0_i64 == 0_i64) {
                        v71 = (v64.wrapping_add(40_i64));
                        // unsigned char v72 = *(char *)(v64 + 63);
                        // unsigned char v73 = v72 + 64;
                        v5 = 0_i64;
                        data3 = 0_i64;
                        v46 = v5;
                        if (data3 == 0_i64) {
                            { _block = CfgBlock::Lab12f5b91; continue; }
                        } else {
                            v74 = 0_i64;
                            v46 = v5;
                            if (0_i64 != 5_i64) {
                                { _block = CfgBlock::Lab12f5b91; continue; }
                            } else {
                                v75 = (0_i64 as i32);
                                v46 = v5;
                                if ((v75 as i64) != 0_i64) {
                                    { _block = CfgBlock::Lab12f5b91; continue; }
                                } else {
                                    v76 = (v14.wrapping_add(2120_i64));
                                    v77 = 0_i64;
                                    v66 = v77;
                                    if (v77 != 0_i64) {
                                        { _block = CfgBlock::Lab12f5b8a; continue; }
                                    } else {
                                        mem = vec![0u8; (240_i64 as usize).min(65536)];
                                        if mem.is_empty() {
                                            panic!("allocation failed");
                                            v6 = 240_i64;
                                            v7 = 8_i64;
                                            { _block = CfgBlock::Lab12f5e66; continue; }
                                        } else {
                                            v78 = (mem.len() as i64);
                                            v79 = (0_i64 as i128);
                                            // __asm_movups_92(*(int128_t *)(v78 + 64), v79);
                                            // __asm_movups_92(*(int128_t *)(v78 + 48), v79);
                                            // *(int64_t *)(v78 + 80) = 0;
                                            // *(int32_t *)mem = 0;
                                            // *(int32_t *)(v78 + 8) = 0;
                                            // __asm_movups_92(*(int128_t *)(v78 + 16), v79);
                                            // *(int64_t *)(v78 + 31) = 0;
                                            // *(char *)(v78 + 39) = -64;
                                            // *(int64_t *)(v78 + 40) = 0;
                                            // *(int32_t *)(v78 + 96) = 0;
                                            // *(int32_t *)(v78 + 108) = 0;
                                            // __asm_movups_92(*(int128_t *)(v78 + 120), v79);
                                            // __asm_movups_92(*(int128_t *)(v78 + 136), v79);
                                            // *(int32_t *)(v78 + 151) = 0;
                                            // *(int32_t *)(v78 + 156) = 0;
                                            // *(int32_t *)(v78 + 176) = 0;
                                            // *(int32_t *)(v78 + 188) = 0;
                                            // *(char *)(v78 + 216) = -1;
                                            // *(int64_t *)(v78 + 225) = 0;
                                            // *(int64_t *)(v78 + 220) = 0;
                                            // *v76 = v78;
                                            v67 = ((v79 as i64) as i128);
                                            v66 = v78;
                                            { _block = CfgBlock::Lab12f5b8a; continue; }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    v64 = v70;
                    v65 = v69;
                    v46 = v64;
                }
                { _block = CfgBlock::Lab12f5b91; continue; }
                _block = CfgBlock::Lab12f5b8a;
                continue;
            }
            CfgBlock::Lab12f5b8a => {
                // *(char *)(v66 + 229) = 1;
                v58 = ((v67 as i64) as i128);
                v46 = v5;
                { _block = CfgBlock::Lab12f5b91; continue; }
                break;
            }
        }
    }
    0_i64
}

// split-locals | addr=0x130d180 | source=crates/kr-ui/src/interact.rs:509 | blocks=234 | chunks=6
#[allow(dead_code)]
struct Locals130D180 {
    a1: i64,
    a2: i64,
    a3: u64,
    a4: i64,
    a5: i64,
    data: i64,
    v1: i128,
    v10: i64,
    v100: i64,
    v102: i64,
    v103: i128,
    v104: i128,
    v105: i128,
    v106: u64,
    v107: i64,
    v108: i64,
    v109: i128,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: i128,
    v113: i128,
    v114: i128,
    v115: i64,
    v116: i64,
    v117: i8,
    v118: i64,
    v119: i64,
    v12: i64,
    v120: i64,
    v121: i8,
    v122: i64,
    v124: i64,
    v125: i64,
    v126: i128,
    v127: i128,
    v128: i32,
    v129: i64,
    v13: i64,
    v130: i128,
    v131: i64,
    v132: i128,
    v133: i128,
    v134: i128,
    v135: bool,
    v136: i128,
    v137: i32,
    v138: i128,
    v139: i128,
    v14: i64,
    v140: i128,
    v141: i128,
    v142: i128,
    v143: i128,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: i128,
    v148: i128,
    v149: i128,
    v15: i128,
    v150: i128,
    v151: i128,
    v152: i128,
    v153: i128,
    v154: i128,
    v155: i128,
    v156: i128,
    v157: i128,
    v158: i128,
    v159: i128,
    v16: i64,
    v160: i128,
    v161: i64,
    v162: i128,
    v163: i128,
    v164: i128,
    v165: i128,
    v166: i128,
    v167: i128,
    v168: i128,
    v169: i128,
    v17: i128,
    v170: i128,
    v171: i128,
    v172: i128,
    v173: i128,
    v174: i128,
    v175: i128,
    v176: i128,
    v177: i64,
    v178: i128,
    v179: i128,
    v180: u64,
    v181: i128,
    v182: i128,
    v183: u64,
    v184: i128,
    v185: i128,
    v186: i128,
    v187: u64,
    v188: i128,
    v189: i32,
    v19: i64,
    v190: i128,
    v191: i64,
    v192: i64,
    v193: i64,
    v194: i64,
    v195: i64,
    v196: i128,
    v197: i128,
    v198: u64,
    v199: i128,
    v2: i128,
    v20: i128,
    v200: i64,
    v201: i64,
    v202: i128,
    v203: u64,
    v204: i64,
    v21: i128,
    v22: i64,
    v23: i128,
    v24: u64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: i64,
    v30: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i128,
    v36: i128,
    v37: i128,
    v38: i64,
    v39: i64,
    v4: u64,
    v40: i128,
    v41: i64,
    v42: i128,
    v43: i32,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: u64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i128,
    v54: i64,
    v55: i128,
    v56: i128,
    v57: i64,
    v58: u64,
    v59: i128,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i128,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: u64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: u64,
    v85: i64,
    v86: i64,
    v87: i128,
    v88: u64,
    v89: i64,
    v9: i64,
    v90: i64,
    v91: i128,
    v92: i128,
    v93: i128,
    v94: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/6 | addr=0x130d180 | source=crates/kr-ui/src/interact.rs:509 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_130d180_part0(l: &mut Locals130D180, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v2 = ((l.v1 as i64) as i128);
            l.v3 = 0_i64;
            l.v4 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.a3 as i64).wrapping_rem(_d) } }) as u64);
            l.v5 = (0_i64 as u64);
            l.v6 = l.a4;
            l.v7 = (l.v5 as i64);
            l.v8 = (l.v4 as i64);
            l.v9 = l.a5;
            // unsigned char v18;
            return Some(if ((l.v5 as i64) > (l.v4 as i64)) { 1 } else { 21 });
        }
        1 => {
            l.v22 = 0_i64;
            l.v11 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 2 } else { 3 });
        }
        2 => {
            // function_1dd903(v4, v5, a3);
            l.v23 = (0_i64 as i128);
            return Some(3);
        }
        3 => {
            l.v12 = 0_i64;
            l.v13 = 0_i64;
            l.v14 = 0_i64;
            l.v24 = (0_i64 as u64);
            l.v25 = (l.v24 as i64);
            l.v26 = l.v13;
            return Some(if ((l.v24 as i64) >= 3_i64) { 4 } else { 5 });
        }
        4 => {
            l.v26 = 0_i64;
            l.v25 = 0_i64;
            return Some(5);
        }
        5 => {
            l.v15 = (l.v3 as i128);
            l.v16 = 0_i64;
            l.v17 = (0_i64 as i128);
            l.v27 = 0_i64;
            l.v28 = (l.v26.wrapping_sub(32_i64));
            l.v20 = ((l.v23 as i64) as i128);
            l.v21 = ((l.v17 as i64) as i128);
            return Some(6);
        }
        6 => {
            return Some(if (l.v27 != 0_i64) { 7 } else { 19 });
        }
        7 => {
            l.v29 = l.v28;
            l.v28 = (l.v29.wrapping_add(32_i64));
            // v27 -= 32;
            return Some(if (0_i64 == 0_i64) { 8 } else { 18 });
        }
        8 => {
            // v18 = *(char *)(v29 + 63);
            l.v30 = (l.v29.wrapping_add(40_i64));
            return Some(if (0_i64 < 216_i64) { 9 } else { 11 });
        }
        9 => {
            // unsigned char v31 = v18 + 64;
            l.v19 = 0_i64;
            l.v10 = l.v30;
            return Some(168);
        }
        10 => {
            return Some(17);
        }
        11 => {
            l.v32 = 0_i64;
            return Some(if (l.v32 == 0_i64) { 12 } else { 14 });
        }
        12 => {
            return Some(69);
        }
        13 => {
            return Some(16);
        }
        14 => {
            l.v19 = 0_i64;
            l.v10 = l.v32;
            return Some(168);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v20 = ((l.v23 as i64) as i128);
            l.v21 = ((l.v17 as i64) as i128);
            return Some(6);
        }
        19 => {
            return Some(69);
        }
        20 => {
            return Some(23);
        }
        21 => {
            panic!("index out of bounds");
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v6 = l.v34;
            l.v36 = ((l.v35 as i64) as i128);
            return Some(if (l.v38 != 0_i64) { 25 } else { 26 });
        }
        25 => {
            // free(v39);
            l.v36 = (0_i64 as i128);
            return Some(26);
        }
        26 => {
            l.v40 = ((l.v36 as i64) as i128);
            return Some(if (l.v41 == 0_i64) { 27 } else { 29 });
        }
        27 => {
            return Some(166);
        }
        28 => {
            return Some(34);
        }
        29 => {
            return Some(if (l.v41 <= 0_i64) { 30 } else { 32 });
        }
        30 => {
            l.v44 = 0_i64;
            l.v42 = (0_i64 as i128);
            l._ret = 0_i64;
            return None;
        }
        31 => {
            return Some(32);
        }
        32 => {
            // function_1724b0(&g69, 65, (char (**)[72])&g151, v6);
            l.v7 = 65_i64;
            l.v8 = 0_i64;
            l.v33 = l.v45;
            panic!("index out of bounds");
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v47 = l.v46;
            l.v49 = (l.v47.wrapping_add(l.v48));
            l.v50 = (l.v49.wrapping_add(1_i64));
            return Some(if (l.v49 < l.v54) { 36 } else { 44 });
        }
        36 => {
            return Some(if (0_i64 == 46_i64) { 37 } else { 43 });
        }
        37 => {
            l.v52 = (l.v54.wrapping_sub(l.v50));
            l.v56 = (0_i64 as i128);
            l.v35 = ((l.v56 as i64) as i128);
            l.v34 = -9187201950435737472_i64;
            l.v9 = l.v49;
            l.v41 = l.v52;
            return Some(if (l.v54 >= l.v50) { 38 } else { 40 });
        }
        38 => {
            l.v53 = (l.v54 as i128);
            l.v55 = ((l.v56 as i64) as i128);
            l.v51 = l.v50;
            return Some(194);
        }
        39 => {
            return Some(42);
        }
        _ => None,
    }
}

// split-helper 2/6 | addr=0x130d180 | source=crates/kr-ui/src/interact.rs:509 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_130d180_part1(l: &mut Locals130D180, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(24);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v57 = l.v50;
            return Some(if (l.v54 < l.v50) { 45 } else { 47 });
        }
        45 => {
            l.v35 = (0_i64 as i128);
            l.v34 = -9187201950435737472_i64;
            l.v9 = l.v50;
            l.v41 = 0_i64;
            return Some(24);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(134);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v71 = (l.v69 as u64);
            l.v72 = l.v68;
            l.v73 = (l.v72.wrapping_add(l.v45));
            l.v74 = 0_i64;
            l.v75 = 0_i64;
            l.v70 = l.v72;
            return Some(50);
        }
        50 => {
            return Some(if (0_i64 == -9187201950435737472_i64) { 51 } else { 55 });
        }
        51 => {
            l.v76 = (l.v72.wrapping_add(16_i64));
            l.v77 = l.v76;
            l.v70 = l.v76;
            return Some(if (l.v76 > (l.v71 as i64)) { 52 } else { 54 });
        }
        52 => {
            return Some(55);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v72 = l.v77;
            l.v73 = (l.v72.wrapping_add(l.v45));
            l.v74 = 0_i64;
            l.v75 = 0_i64;
            l.v70 = l.v72;
            return Some(50);
        }
        55 => {
            return Some(57);
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v78 = l.v70;
            l.v35 = ((l.v63 as i64) as i128);
            l.v34 = -9187201950435737472_i64;
            l.v9 = l.v48;
            l.v41 = 0_i64;
            return Some(if ((l.v58 as i64) == l.v78) { 58 } else { 60 });
        }
        58 => {
            return Some(24);
        }
        59 => {
            return Some(60);
        }
        60 => {
            l.v79 = ((l.v58 as i64).wrapping_sub(l.v78));
            l.v80 = 0_i64;
            l.v81 = (l.v80.wrapping_add(l.v78));
            l.v46 = l.v81;
            return Some(61);
        }
        61 => {
            return Some(if (0_i64 != 46_i64) { 62 } else { 66 });
        }
        62 => {
            l.v82 = (l.v80.wrapping_add(1_i64));
            l.v83 = l.v82;
            l.v35 = ((l.v63 as i64) as i128);
            l.v34 = -9187201950435737472_i64;
            l.v9 = l.v48;
            l.v41 = 0_i64;
            return Some(if (l.v79 == l.v82) { 63 } else { 65 });
        }
        63 => {
            return Some(24);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v80 = l.v83;
            l.v81 = (l.v80.wrapping_add(l.v78));
            l.v46 = l.v81;
            return Some(61);
        }
        66 => {
            return Some(35);
        }
        67 => {
            panic!("index out of bounds");
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v84 = (0_i64 as u64);
            l.v85 = (l.v84 as i64);
            l.v86 = l.v13;
            return Some(if ((l.v84 as i64) >= 3_i64) { 70 } else { 71 });
        }
        70 => {
            l.v85 = 0_i64;
            l.v86 = 0_i64;
            return Some(71);
        }
        71 => {
            l.v87 = (0_i64 as i128);
            l.v88 = (0_i64 as u64);
            l.v89 = (l.v86.wrapping_sub(32_i64));
            l.v90 = 0_i64;
            l.v91 = ((l.v87 as i64) as i128);
            l.v92 = ((l.v20 as i64) as i128);
            l.v93 = ((l.v21 as i64) as i128);
            // unsigned char v95;
            return Some(72);
        }
        72 => {
            return Some(if (l.v90 != 0_i64) { 73 } else { 85 });
        }
        73 => {
            l.v97 = l.v89;
            l.v98 = (l.v97.wrapping_add(32_i64));
            l.v99 = (l.v90.wrapping_sub(32_i64));
            l.v89 = l.v98;
            return Some(if (0_i64 == 0_i64) { 74 } else { 84 });
        }
        74 => {
            // v95 = *(char *)(v97 + 63);
            l.v100 = (l.v97.wrapping_add(40_i64));
            return Some(if (0_i64 < 216_i64) { 75 } else { 77 });
        }
        75 => {
            // unsigned char v101 = v95 + 64;
            l.v96 = 0_i64;
            l.v94 = l.v100;
            return Some(174);
        }
        76 => {
            return Some(83);
        }
        77 => {
            l.v102 = 0_i64;
            l.v91 = ((l.v87 as i64) as i128);
            l.v92 = ((l.v20 as i64) as i128);
            l.v93 = ((l.v21 as i64) as i128);
            return Some(if (l.v102 == 0_i64) { 78 } else { 80 });
        }
        78 => {
            return Some(87);
        }
        79 => {
            return Some(82);
        }
        _ => None,
    }
}

// split-helper 3/6 | addr=0x130d180 | source=crates/kr-ui/src/interact.rs:509 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_130d180_part2(l: &mut Locals130D180, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            l.v96 = 0_i64;
            l.v94 = l.v102;
            return Some(174);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v90 = l.v99;
            l.v91 = ((l.v87 as i64) as i128);
            l.v92 = ((l.v20 as i64) as i128);
            l.v93 = ((l.v21 as i64) as i128);
            return Some(72);
        }
        85 => {
            return Some(87);
        }
        86 => {
            return Some(87);
        }
        87 => {
            l.v103 = ((l.v93 as i64) as i128);
            l.v104 = ((l.v92 as i64) as i128);
            l.v105 = ((l.v91 as i64) as i128);
            l.v106 = (0_i64 as u64);
            l.v107 = (l.v106 as i64);
            l.v108 = l.v13;
            return Some(if ((l.v106 as i64) >= 3_i64) { 88 } else { 89 });
        }
        88 => {
            l.v107 = 0_i64;
            l.v108 = 0_i64;
            return Some(89);
        }
        89 => {
            l.v109 = (0_i64 as i128);
            l.v110 = (l.v108.wrapping_sub(32_i64));
            l.v111 = 0_i64;
            l.v112 = ((l.v104 as i64) as i128);
            l.v113 = ((l.v103 as i64) as i128);
            l.v114 = ((l.v109 as i64) as i128);
            return Some(90);
        }
        90 => {
            return Some(if (l.v111 != 0_i64) { 91 } else { 111 });
        }
        91 => {
            l.v118 = l.v110;
            l.v119 = (l.v118.wrapping_add(32_i64));
            l.v120 = (l.v111.wrapping_sub(32_i64));
            l.v110 = l.v119;
            return Some(if (0_i64 == 0_i64) { 92 } else { 110 });
        }
        92 => {
            l.v121 = (0_i64 as i8);
            l.v122 = (l.v118.wrapping_add(40_i64));
            return Some(if ((l.v121 as i64) < 216_i64) { 93 } else { 99 });
        }
        93 => {
            // unsigned char v123 = v121 + 64;
            l.data = l.v122;
            return Some(if (0_i64 != 3_i64) { 94 } else { 96 });
        }
        94 => {
            return Some(180);
        }
        95 => {
            return Some(98);
        }
        96 => {
            return Some(186);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(109);
        }
        99 => {
            l.v124 = 0_i64;
            l.v112 = ((l.v104 as i64) as i128);
            l.v113 = ((l.v103 as i64) as i128);
            l.v114 = ((l.v109 as i64) as i128);
            return Some(if (l.v124 == 0_i64) { 100 } else { 102 });
        }
        100 => {
            return Some(113);
        }
        101 => {
            return Some(108);
        }
        102 => {
            l.v125 = 0_i64;
            l.data = l.v124;
            l.v117 = ((l.v121 as i64) as i8);
            l.v115 = l.v125;
            l.v116 = l.v124;
            return Some(if (l.v125 == 3_i64) { 103 } else { 105 });
        }
        103 => {
            return Some(186);
        }
        104 => {
            return Some(107);
        }
        105 => {
            return Some(180);
        }
        106 => {
            return Some(107);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(110);
        }
        110 => {
            l.v111 = l.v120;
            l.v112 = ((l.v104 as i64) as i128);
            l.v113 = ((l.v103 as i64) as i128);
            l.v114 = ((l.v109 as i64) as i128);
            return Some(90);
        }
        111 => {
            return Some(113);
        }
        112 => {
            return Some(113);
        }
        113 => {
            l.v126 = ((l.v114 as i64) as i128);
            l.v127 = ((l.v112 as i64) as i128);
            l.v128 = (0_i64 as i32);
            l.v129 = 0_i64;
            l.v130 = ((l.v127 as i64) as i128);
            l.v131 = 0_i64;
            return Some(if (l.v129 == 0_i64) { 114 } else { 119 });
        }
        114 => {
            return Some(115);
        }
        115 => {
            // function_11c2ea0((int64_t *)&v42, a2, v16, v131);
            return Some(if ((l.v42 as i64) != 0_i64) { 116 } else { 117 });
        }
        116 => {
            l.v136 = (0_i64 as i128);
            return Some(118);
        }
        117 => {
            l.v138 = ((l.v130 as i64) as i128);
            l.v136 = (0_i64 as i128);
            return Some(118);
        }
        118 => {
            l.v139 = (0_i64 as i128);
            l.v135 = (0_i64 != 0_i64);
            l.v132 = (0_i64 as i128);
            l.v133 = ((l.v139 as i64) as i128);
            l.v134 = (0_i64 as i128);
            return Some(126);
        }
        119 => {
            l.v140 = ((l.v113 as i64) as i128);
            l.v141 = (0_i64 as i128);
            l.v142 = (0_i64 as i128);
            l.v143 = (0_i64 as i128);
            l.v144 = 0_i64;
            l.v145 = 0_i64;
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/6 | addr=0x130d180 | source=crates/kr-ui/src/interact.rs:509 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_130d180_part3(l: &mut Locals130D180, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(if (0_i64 != (l.a3 as i64)) { 121 } else { 125 });
        }
        121 => {
            // v144 -= 80;
            l.v146 = (l.v145.wrapping_add(80_i64));
            l.v130 = ((l.v143 as i64) as i128);
            l.v131 = l.v144;
            return Some(if (l.v144 == 0_i64) { 122 } else { 124 });
        }
        122 => {
            return Some(115);
        }
        123 => {
            return Some(124);
        }
        124 => {
            l.v145 = l.v146;
            return Some(120);
        }
        125 => {
            l.v147 = (0_i64 as i128);
            l.v148 = (0_i64 as i128);
            l.v149 = (0_i64 as i128);
            l.v150 = (0_i64 as i128);
            l.v135 = (1_i64 != 0_i64);
            l.v132 = (0_i64 as i128);
            l.v133 = ((l.v140 as i64) as i128);
            l.v134 = ((l.v126 as i64) as i128);
            return Some(126);
        }
        126 => {
            l.v151 = ((l.v134 as i64) as i128);
            l.v152 = ((l.v133 as i64) as i128);
            l.v153 = (0_i64 as i128);
            l.v154 = (0_i64 as i128);
            l.v155 = (0_i64 as i128);
            l.v156 = (0_i64 as i128);
            l.v157 = (0_i64 as i128);
            // __asm_ucomiss(v151, v157);
            l.v158 = (0_i64 as i128);
            l.v159 = (0_i64 as i128);
            l.v160 = (0_i64 as i128);
            l.v161 = 0_i64;
            l.v162 = ((l.v160 as i64) as i128);
            l.v163 = ((l.v152 as i64) as i128);
            l.v164 = ((l.v151 as i64) as i128);
            return Some(if (0_i64 != 0_i64) { 127 } else { 128 });
        }
        127 => {
            l.v165 = (0_i64 as i128);
            // function_1fa2330(v165);
            l.v166 = (0_i64 as i128);
            l.v167 = (0_i64 as i128);
            l.v162 = (0_i64 as i128);
            l.v163 = ((l.v167 as i64) as i128);
            l.v164 = ((l.v166 as i64) as i128);
            return Some(128);
        }
        128 => {
            l.v168 = ((l.v163 as i64) as i128);
            l.v169 = (0_i64 as i128);
            l.v170 = (0_i64 as i128);
            l.v171 = (0_i64 as i128);
            l.v172 = (0_i64 as i128);
            l.v173 = (0_i64 as i128);
            l.v174 = (0_i64 as i128);
            l.v175 = (0_i64 as i128);
            // __asm_ucomiss(v175, v172);
            // __asm_ucomiss(v164, __asm_xorps(v174, v174));
            l.v176 = (0_i64 as i128);
            l.v43 = (0_i64 as i32);
            l.v40 = ((l.v176 as i64) as i128);
            return Some(if ((l.v135 as i64) != 0_i64) { 129 } else { 131 });
        }
        129 => {
            return Some(166);
        }
        130 => {
            return Some(165);
        }
        131 => {
            l.v178 = (0_i64 as i128);
            l.v37 = (0_i64 as i128);
            // function_1fa2470();
            // __asm_movaps_93(v37);
            // __asm_ucomiss(__asm_subss(__asm_movss((int32_t)v161), v178), __asm_xorps(v178, v178));
            l.v177 = 0_i64;
            // function_30d440((int64_t)&v42, &g75, &v177);
            l.v38 = (l.v42 as i64);
            l.v39 = l.v54;
            l.v57 = 0_i64;
            return Some(132);
        }
        132 => {
            return Some(if true { 133 } else { 163 });
        }
        133 => {
            return Some(134);
        }
        134 => {
            l.v48 = l.v57;
            l.v58 = ((l.v54.wrapping_sub(l.v48)) as u64);
            l.v45 = (l.v48.wrapping_add(l.v54));
            return Some(if ((l.v58 as i64) < 16_i64) { 135 } else { 146 });
        }
        135 => {
            l.v59 = (0_i64 as i128);
            l.v35 = ((l.v59 as i64) as i128);
            l.v34 = -9187201950435737472_i64;
            l.v41 = 0_i64;
            return Some(if (l.v54 == l.v48) { 136 } else { 138 });
        }
        136 => {
            return Some(163);
        }
        137 => {
            return Some(138);
        }
        138 => {
            l.v60 = 0_i64;
            l.v46 = l.v60;
            return Some(139);
        }
        139 => {
            return Some(if (0_i64 != 46_i64) { 140 } else { 144 });
        }
        140 => {
            l.v61 = (l.v60.wrapping_add(1_i64));
            l.v35 = ((l.v59 as i64) as i128);
            l.v34 = -9187201950435737472_i64;
            l.v9 = l.v48;
            l.v41 = 0_i64;
            return Some(if ((l.v58 as i64) == l.v61) { 141 } else { 143 });
        }
        141 => {
            return Some(24);
        }
        142 => {
            return Some(143);
        }
        143 => {
            l.v60 = l.v61;
            l.v46 = l.v60;
            return Some(139);
        }
        144 => {
            return Some(35);
        }
        145 => {
            return Some(162);
        }
        146 => {
            l.v62 = 0_i64;
            l.v63 = (0_i64 as i128);
            return Some(if (l.v62 != 0_i64) { 147 } else { 159 });
        }
        147 => {
            l.v64 = 0_i64;
            l.v46 = l.v64;
            return Some(148);
        }
        148 => {
            return Some(if (0_i64 != 46_i64) { 149 } else { 157 });
        }
        149 => {
            l.v65 = (l.v64.wrapping_add(1_i64));
            l.v66 = l.v65;
            return Some(if (l.v62 == l.v65) { 150 } else { 156 });
        }
        150 => {
            l.v67 = ((l.v58 as i64).wrapping_sub(16_i64));
            l.v68 = l.v62;
            l.v69 = l.v67;
            l.v70 = l.v62;
            return Some(if (l.v62 > l.v67) { 151 } else { 153 });
        }
        151 => {
            return Some(57);
        }
        152 => {
            return Some(155);
        }
        153 => {
            return Some(49);
        }
        154 => {
            return Some(155);
        }
        155 => {
            return Some(156);
        }
        156 => {
            l.v64 = l.v66;
            l.v46 = l.v64;
            return Some(148);
        }
        157 => {
            return Some(35);
        }
        158 => {
            return Some(161);
        }
        159 => {
            l.v68 = 0_i64;
            l.v69 = ((l.v58 as i64).wrapping_sub(16_i64));
            return Some(49);
        }
        _ => None,
    }
}

// split-helper 5/6 | addr=0x130d180 | source=crates/kr-ui/src/interact.rs:509 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_130d180_part4(l: &mut Locals130D180, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            return Some(162);
        }
        162 => {
            return Some(132);
        }
        163 => {
            return Some(24);
        }
        164 => {
            return Some(165);
        }
        165 => {
            return Some(166);
        }
        166 => {
            l.v179 = (0_i64 as i128);
            // function_1fa2330(v179);
            // __asm_cvttss2si(v179);
            // __asm_ucomiss_102(v179, 0x5effffff);
            // __asm_ucomiss(v179, v179);
            l.v177 = 0_i64;
            l.v44 = 0_i64;
            l.v42 = (0_i64 as i128);
            l._ret = 0_i64;
            return None;
        }
        167 => {
            return Some(168);
        }
        168 => {
            l.v180 = (0_i64 as u64);
            l.v181 = (0_i64 as i128);
            l.v182 = (0_i64 as i128);
            l.v20 = ((l.v182 as i64) as i128);
            l.v21 = ((l.v181 as i64) as i128);
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v180 as i64).wrapping_rem(_d) } }) != 0_i64) { 169 } else { 171 });
        }
        169 => {
            return Some(69);
        }
        170 => {
            return Some(173);
        }
        171 => {
            l.v20 = ((l.v182 as i64) as i128);
            l.v21 = (0_i64 as i128);
            return Some(69);
        }
        172 => {
            return Some(173);
        }
        173 => {
            return Some(174);
        }
        174 => {
            l.v183 = (0_i64 as u64);
            l.v184 = (0_i64 as i128);
            l.v185 = (0_i64 as i128);
            l.v91 = ((l.v87 as i64) as i128);
            l.v92 = ((l.v185 as i64) as i128);
            l.v93 = ((l.v184 as i64) as i128);
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v183 as i64).wrapping_rem(_d) } }) != 0_i64) { 175 } else { 177 });
        }
        175 => {
            return Some(87);
        }
        176 => {
            return Some(179);
        }
        177 => {
            l.v186 = (0_i64 as i128);
            l.v91 = (0_i64 as i128);
            l.v92 = ((l.v185 as i64) as i128);
            l.v93 = ((l.v184 as i64) as i128);
            return Some(87);
        }
        178 => {
            return Some(179);
        }
        179 => {
            return Some(180);
        }
        180 => {
            l.v187 = (0_i64 as u64);
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v187 as i64).wrapping_rem(_d) } }) != 0_i64) { 181 } else { 183 });
        }
        181 => {
            l.v188 = (0_i64 as i128);
            return Some(192);
        }
        182 => {
            return Some(185);
        }
        183 => {
            l.v188 = (0_i64 as i128);
            return Some(192);
        }
        184 => {
            return Some(185);
        }
        185 => {
            return Some(186);
        }
        186 => {
            l.v189 = (0_i64 as i32);
            l.v117 = (3_i64 as i8);
            l.v115 = 3_i64;
            l.v116 = l.data;
            return Some(if ((l.v189 as i64) == 0_i64) { 187 } else { 189 });
        }
        187 => {
            l.v188 = (0_i64 as i128);
            return Some(192);
        }
        188 => {
            return Some(191);
        }
        189 => {
            return Some(180);
        }
        190 => {
            return Some(191);
        }
        191 => {
            return Some(192);
        }
        192 => {
            l.v190 = (0_i64 as i128);
            l.v112 = (0_i64 as i128);
            l.v113 = ((l.v190 as i64) as i128);
            l.v114 = ((l.v188 as i64) as i128);
            return Some(113);
        }
        193 => {
            return Some(194);
        }
        194 => {
            l.v191 = l.v51;
            l.v192 = (l.v54.wrapping_sub(l.v191));
            l.v193 = (l.v191.wrapping_add(l.v54));
            return Some(if (l.v192 < 16_i64) { 195 } else { 201 });
        }
        195 => {
            l.v196 = ((l.v55 as i64) as i128);
            l.v35 = ((l.v196 as i64) as i128);
            l.v9 = l.v49;
            l.v41 = l.v52;
            l.v194 = 0_i64;
            return Some(if (l.v54 == l.v191) { 196 } else { 198 });
        }
        196 => {
            return Some(24);
        }
        197 => {
            return Some(200);
        }
        198 => {
            return Some(208);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/6 | addr=0x130d180 | source=crates/kr-ui/src/interact.rs:509 | blocks=200..234
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_130d180_part5(l: &mut Locals130D180, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            return Some(207);
        }
        201 => {
            l.v198 = (0_i64 as u64);
            l.v199 = (0_i64 as i128);
            l.v35 = ((l.v199 as i64) as i128);
            l.v9 = l.v49;
            l.v41 = l.v52;
            l.v197 = ((l.v199 as i64) as i128);
            l.v195 = l.v192;
            return Some(if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v198 as i64).wrapping_rem(_d) } }) == 0_i64) { 202 } else { 204 });
        }
        202 => {
            return Some(24);
        }
        203 => {
            return Some(206);
        }
        204 => {
            return Some(218);
        }
        205 => {
            return Some(206);
        }
        206 => {
            return Some(207);
        }
        207 => {
            return Some(208);
        }
        208 => {
            l.v200 = l.v194;
            l.v197 = ((l.v196 as i64) as i128);
            l.v195 = l.v200;
            return Some(if (0_i64 == 46_i64) { 209 } else { 211 });
        }
        209 => {
            return Some(218);
        }
        210 => {
            return Some(217);
        }
        211 => {
            l.v201 = (l.v200.wrapping_add(1_i64));
            l.v35 = ((l.v196 as i64) as i128);
            l.v9 = l.v49;
            l.v41 = l.v52;
            l.v194 = l.v201;
            return Some(if (l.v192 != l.v201) { 212 } else { 214 });
        }
        212 => {
            return Some(208);
        }
        213 => {
            return Some(216);
        }
        214 => {
            return Some(24);
        }
        215 => {
            return Some(216);
        }
        216 => {
            return Some(217);
        }
        217 => {
            return Some(218);
        }
        218 => {
            l.v202 = ((l.v197 as i64) as i128);
            l.v203 = ((l.v195.wrapping_add(l.v191)) as u64);
            return Some(if ((l.v203 as i64) >= l.v54) { 219 } else { 221 });
        }
        219 => {
            return Some(228);
        }
        220 => {
            return Some(227);
        }
        221 => {
            return Some(if (0_i64 != 46_i64) { 222 } else { 224 });
        }
        222 => {
            return Some(228);
        }
        223 => {
            return Some(226);
        }
        224 => {
            l.v35 = ((l.v202 as i64) as i128);
            l.v9 = l.v49;
            l.v41 = ((l.v203 as i64).wrapping_sub(l.v50));
            return Some(24);
        }
        225 => {
            return Some(226);
        }
        226 => {
            return Some(227);
        }
        227 => {
            return Some(228);
        }
        228 => {
            l.v204 = ((l.v203 as i64).wrapping_add(1_i64));
            l.v35 = ((l.v202 as i64) as i128);
            l.v9 = l.v49;
            l.v41 = l.v52;
            l.v55 = ((l.v202 as i64) as i128);
            l.v51 = l.v204;
            return Some(if (l.v204 > l.v54) { 229 } else { 231 });
        }
        229 => {
            return Some(24);
        }
        230 => {
            return Some(233);
        }
        231 => {
            return Some(194);
        }
        232 => {
            return Some(233);
        }
        233 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x130d180 | size=2022B | source=crates/kr-ui/src/interact.rs:509
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_130d180(a1: i64, a2: i64, a3: u64, a4: i64, a5: i64) -> i64 {
    let mut l = Locals130D180 {
        a1,
        a2,
        a3,
        a4,
        a5,
        data: 0_i64,
        v1: 0_i128,
        v10: 0_i64,
        v100: 0_i64,
        v102: 0_i64,
        v103: 0_i128,
        v104: 0_i128,
        v105: 0_i128,
        v106: 0_u64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i128,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i128,
        v113: 0_i128,
        v114: 0_i128,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i8,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i8,
        v122: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i128,
        v127: 0_i128,
        v128: 0_i32,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i128,
        v131: 0_i64,
        v132: 0_i128,
        v133: 0_i128,
        v134: 0_i128,
        v135: false,
        v136: 0_i128,
        v137: 0_i32,
        v138: 0_i128,
        v139: 0_i128,
        v14: 0_i64,
        v140: 0_i128,
        v141: 0_i128,
        v142: 0_i128,
        v143: 0_i128,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i128,
        v148: 0_i128,
        v149: 0_i128,
        v15: 0_i128,
        v150: 0_i128,
        v151: 0_i128,
        v152: 0_i128,
        v153: 0_i128,
        v154: 0_i128,
        v155: 0_i128,
        v156: 0_i128,
        v157: 0_i128,
        v158: 0_i128,
        v159: 0_i128,
        v16: 0_i64,
        v160: 0_i128,
        v161: 0_i64,
        v162: 0_i128,
        v163: 0_i128,
        v164: 0_i128,
        v165: 0_i128,
        v166: 0_i128,
        v167: 0_i128,
        v168: 0_i128,
        v169: 0_i128,
        v17: 0_i128,
        v170: 0_i128,
        v171: 0_i128,
        v172: 0_i128,
        v173: 0_i128,
        v174: 0_i128,
        v175: 0_i128,
        v176: 0_i128,
        v177: 0_i64,
        v178: 0_i128,
        v179: 0_i128,
        v180: 0_u64,
        v181: 0_i128,
        v182: 0_i128,
        v183: 0_u64,
        v184: 0_i128,
        v185: 0_i128,
        v186: 0_i128,
        v187: 0_u64,
        v188: 0_i128,
        v189: 0_i32,
        v19: 0_i64,
        v190: 0_i128,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_i128,
        v197: 0_i128,
        v198: 0_u64,
        v199: 0_i128,
        v2: 0_i128,
        v20: 0_i128,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i128,
        v203: 0_u64,
        v204: 0_i64,
        v21: 0_i128,
        v22: 0_i64,
        v23: 0_i128,
        v24: 0_u64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i128,
        v36: 0_i128,
        v37: 0_i128,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_u64,
        v40: 0_i128,
        v41: 0_i64,
        v42: 0_i128,
        v43: 0_i32,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_u64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i128,
        v54: 0_i64,
        v55: 0_i128,
        v56: 0_i128,
        v57: 0_i64,
        v58: 0_u64,
        v59: 0_i128,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i128,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_u64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_u64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i128,
        v88: 0_u64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i128,
        v92: 0_i128,
        v93: 0_i128,
        v94: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_130d180_part0(&mut l, _pc),
            1 => sub_130d180_part1(&mut l, _pc),
            2 => sub_130d180_part2(&mut l, _pc),
            3 => sub_130d180_part3(&mut l, _pc),
            4 => sub_130d180_part4(&mut l, _pc),
            5 => sub_130d180_part5(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=retdec-exact | addr=0x1308180 | size=19916B | source=crates/kr-ui/src/interact.rs:598
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_1308180(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut v1: i64 = 0_i64;
    let mut v2: i32 = 0_i32;
    v2 = (0_i64 as i32);
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0x12f40b0 | size=309B | source=crates/kr-ui/src/interact.rs:1167
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_12f40b0(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut result2: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: u64 = 0_u64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    v1 = 0_i64;
    v2 = 0_i64;
    v3 = 0_i64;
    if (v2 == 0_i64) {
        // function_1e2350(v3);
    }
    v4 = 0_i64;
    v5 = 0_i64;
    v6 = (v4.wrapping_add(v5));
    // *(int64_t *)v6 = a2;
    // memcpy: memcpy((int64_t *)(v6 + 8), a3, 256);
    result = (v2.wrapping_add(1_i64));
    // *v1 = result;
    if (v2 < 16_i64) {
        return result;
    }
    v7 = (0_i64 as u64);
    v8 = 0_i64;
    // memcpy: memcpy(&v9, (int64_t *)(v4 + 16), 248);
    // memmove((int64_t *)v4, (int64_t *)(v4 + 264), (int32_t)v5);
    // *v1 = v2;
    if ((v7 as i64) == -2_i64) {
        panic!("slice index out of bounds");
    }
    // __asm_movaps(__asm_movaps_93((int128_t)v8));
    // memcpy: memcpy(&v10, &v9, 248);
    if ((v7 as i64) < -9223372036854775804_i64) {
        return -9223372036854775805_i64;
    }
    result2 = 0_i64;
    if ((v7 as i64) >= 1_i64) {
        // free((int64_t *)v10);
        result2 = 0_i64;
    }
    return result2;
    0_i64
}

// evidence=native-neighbor | addr=0x130cf50 | size=554B | source=crates/kr-ui/src/interact.rs:? | panic_locs=0
pub fn sub_130cf50() {
    todo!()
}
