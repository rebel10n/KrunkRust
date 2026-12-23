// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-screens/src/store/new_store.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=retdec-exact | addr=0xd2c69f | size=868B | source=crates/kr-screens/src/store/new_store.rs:87
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d2c69f(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: u64 = 0_u64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: u64 = 0_u64;
    let mut v20: i64 = 0_i64;
    let mut v21: i128 = 0_i128;
    let mut v22: i64 = 0_i64;
    let mut v23: i128 = 0_i128;
    let mut v24: i64 = 0_i64;
    let mut v25: i128 = 0_i128;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i128 = 0_i128;
    let mut v33: i128 = 0_i128;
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
    let mut v51: bool = false;
    let mut v52: i64 = 0_i64;
    let mut v53: i64 = 0_i64;
    let mut v54: i64 = 0_i64;
    let mut v55: i64 = 0_i64;
    let mut v56: i64 = 0_i64;
    let mut v57: i64 = 0_i64;
    let mut v58: i64 = 0_i64;
    let mut v6: u64 = 0_u64;
    let mut v7: i8 = 0_i8;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Labd2c752,
        Labd2c8af2,
        Labd2c937,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                v1 = (0_i64 as u64);
                v2 = (0_i64 as u64);
                v3 = 0_i64;
                v4 = 0_i64;
                if (v4 == 0_i64) {
                    return 0_i64;
                }
                v5 = v4;
                v6 = (0_i64 as u64);
                if ((v6 as i64) >= 9223372036854775807_i64) {
                    // function_172700(&g150);
                    // function_1726d0((char (**)[37])&g151);
                    return 0_i64;
                }
                v7 = ((v2 as i64) as i8);
                v8 = 0_i64;
                v9 = ((v6 as i64).wrapping_add(1_i64));
                // *v5 = v9;
                // unsigned char v10 = *(char *)(v4 + 24);
                v11 = 0_i64;
                v12 = 0_i64;
                v13 = v12;
                if (0_i64 == 2_i64) {
                    { _block = CfgBlock::Labd2c752; continue; }
                } else {
                    v13 = v12;
                    if (0_i64 != a2) {
                        { _block = CfgBlock::Labd2c752; continue; }
                    } else {
                        v16 = 0_i64;
                        v13 = 0_i64;
                        if (0_i64 == 0_i64) {
                            { _block = CfgBlock::Labd2c752; continue; }
                        } else {
                            v13 = (v11 | ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (v2 as i64).wrapping_rem(_d) } }));
                            if (0_i64 != (v7 as i64)) {
                                { _block = CfgBlock::Labd2c752; continue; }
                            } else {
                                v17 = 0_i64;
                                v18 = v17;
                                v19 = 0_i64;
                                // *v18 = v19;
                                v14 = v5;
                                v15 = -1_i64;
                                result = v17;
                                if (v19 == 0_i64) {
                                    // function_1726d0((char (**)[37])&g151);
                                    return 0_i64;
                                }
                                { _block = CfgBlock::Labd2c937; continue; }
                            }
                        }
                    }
                }
                _block = CfgBlock::Labd2c752;
                continue;
            }
            CfgBlock::Labd2c752 => {
                // *v5 = v6;
                v20 = 0_i64;
                // function_30da80((int64_t *)&v21, *(int64_t *)(a2 + 8), v20, v13);
                v22 = 0_i64;
                // function_30da80((int64_t *)&v23, *(int64_t *)(a2 + 32), v22, v13);
                v24 = 0_i64;
                // function_eef58d((int64_t *)&v25, *(int64_t *)(a2 + 56), v24);
                v26 = -256_i64;
                if (0_i64 != -1_i64) {
                    v27 = 0_i64;
                    // function_30da80(&v28, *(int64_t *)(a2 + 80), v27, v13);
                    v26 = 0_i64;
                }
                if (0_i64 != -1_i64) {
                    v29 = 0_i64;
                    // function_30da80(&v30, *(int64_t *)(a2 + 104), v29, v13);
                }
                // function_edd2e8((int64_t)&v31, a2 + 120);
                v32 = (0_i64 as i128);
                // __asm_movups_92(v33, __asm_movups(0));
                // __asm_movaps(__asm_movups(0));
                // __asm_movaps(__asm_movups(v33));
                // __asm_movups_92(v33, __asm_movups(v33));
                v34 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (v1 as i64).wrapping_rem(_d) } });
                v35 = (v26 | v34);
                v36 = v35;
                if (0_i64 == 0_i64) {
                    v39 = v38;
                    v40 = 0_i64;
                    while (0_i64 != 0_i64) {
                        v41 = (v40.wrapping_add(1_i64));
                        v36 = v35;
                        if (v37 == v41) {
                            { _block = CfgBlock::Labd2c8af2; continue; }
                        }
                        // v39 += 168;
                        v40 = v41;
                    }
                    // function_d2cbf3(v39);
                    v42 = (v40.wrapping_add(1_i64));
                    v36 = v34;
                    v43 = v40;
                    if (v42 < v37) {
                        v44 = 0_i64;
                        v45 = v42;
                        while (0_i64 == 0_i64) {
                            // function_d2cbf3(v44);
                            v46 = (v45.wrapping_add(1_i64));
                            v36 = v34;
                            if (v46 >= v37) {
                                { _block = CfgBlock::Labd2c8af2; continue; }
                            }
                            // v44 += 168;
                            v45 = v46;
                        }
                        // __asm_rep_movsb_memcpy((char *)(168 * v43 + v37), (char *)v44, 168);
                        v47 = (v45.wrapping_add(1_i64));
                        v36 = v34;
                        // v43++;
                        while (v47 < v37) {
                            v44 = 0_i64;
                            v45 = v47;
                            while (0_i64 == 0_i64) {
                                // function_d2cbf3(v44);
                                v46 = (v45.wrapping_add(1_i64));
                                v36 = v34;
                                if (v46 >= v37) {
                                    { _block = CfgBlock::Labd2c8af2; continue; }
                                }
                                // v44 += 168;
                                v45 = v46;
                            }
                            // __asm_rep_movsb_memcpy((char *)(168 * v43 + v37), (char *)v44, 168);
                            v47 = (v45.wrapping_add(1_i64));
                            v36 = v34;
                            // v43++;
                        }
                    }
                }
                _block = CfgBlock::Labd2c8af2;
                continue;
            }
            CfgBlock::Labd2c8af2 => {
                v48 = 0_i64;
                v49 = v48;
                // *v49 = 1;
                // *(int64_t *)(v48 + 8) = 1;
                v50 = (v48.wrapping_add(16_i64));
                // __asm_rep_movsb_memcpy((char *)v50, (char *)&v32, 152);
                v52 = 0_i64;
                v53 = 0_i64;
                if (v53 == 0_i64) {
                    return 0_i64;
                }
                v54 = 0_i64;
                // *v49 = v54;
                if (v54 == 0_i64) {
                    // function_1726d0((char (**)[37])&g151);
                    return 0_i64;
                }
                v55 = v53;
                if (0_i64 != 0_i64) {
                    // function_1726d0((char (**)[37])&g151);
                    return 0_i64;
                }
                // *v55 = -1;
                v56 = (v53.wrapping_add(32_i64));
                v57 = (v53.wrapping_add(24_i64));
                // function_d2cbc7(*(int32_t *)v57, *v56);
                // *(int64_t *)(v53 + 8) = a2;
                // *(int64_t *)(v53 + 16) = v8;
                // *(char *)v57 = (char)v36;
                // *(char *)(v53 + 25) = v7;
                // *v56 = v48;
                v14 = v55;
                v15 = 1_i64;
                result = v48;
                { _block = CfgBlock::Labd2c937; continue; }
                _block = CfgBlock::Labd2c937;
                continue;
            }
            CfgBlock::Labd2c937 => {
                v58 = v14;
                // *v58 = *v58 + v15;
                return result;
                break;
            }
        }
    }
    0_i64
}

// split-locals | addr=0xdba08c | source=crates/kr-screens/src/store/new_store.rs:595 | blocks=108 | chunks=3
#[allow(dead_code)]
struct LocalsDBA08C {
    a1: i64,
    a2: i64,
    v1: i64,
    v10: i64,
    v100: i64,
    v101: i32,
    v102: i64,
    v103: i64,
    v104: i128,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i128,
    v116: u32,
    v117: i128,
    v118: i64,
    v119: u32,
    v12: i64,
    v120: i64,
    v121: i64,
    v122: i128,
    v123: i64,
    v124: i128,
    v125: i32,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i128,
    v13: i64,
    v130: i64,
    v131: i128,
    v133: i64,
    v134: i32,
    v135: i64,
    v136: i64,
    v137: i64,
    v138: i64,
    v139: i64,
    v14: i64,
    v140: u32,
    v141: i64,
    v142: i64,
    v143: i64,
    v144: u32,
    v145: i64,
    v146: i64,
    v147: i8,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: i64,
    v151: u32,
    v152: i64,
    v153: i128,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: i64,
    v158: i128,
    v159: i128,
    v16: i64,
    v160: i128,
    v161: i64,
    v162: i64,
    v163: u64,
    v164: i64,
    v165: i64,
    v166: i64,
    v167: i64,
    v168: i64,
    v169: u64,
    v17: i64,
    v170: i64,
    v171: i64,
    v172: i64,
    v173: i64,
    v174: i64,
    v175: i128,
    v176: i64,
    v177: i32,
    v178: i128,
    v179: i64,
    v18: i64,
    v180: i64,
    v181: u64,
    v182: i64,
    v183: u64,
    v184: u64,
    v185: i64,
    v186: i64,
    v187: i64,
    v188: i32,
    v189: i128,
    v19: i64,
    v190: i64,
    v191: i64,
    v192: u64,
    v193: i64,
    v194: u64,
    v195: u64,
    v196: i64,
    v197: i64,
    v198: i128,
    v199: i64,
    v2: i64,
    v20: i64,
    v200: i64,
    v201: i64,
    v202: i64,
    v203: i64,
    v204: i64,
    v205: i64,
    v206: i64,
    v207: i64,
    v208: i64,
    v209: i64,
    v21: i64,
    v210: i32,
    v211: i128,
    v212: i64,
    v213: i64,
    v214: u64,
    v215: i64,
    v216: u64,
    v217: u64,
    v218: i64,
    v219: i64,
    v22: i64,
    v220: i64,
    v221: i128,
    v222: i128,
    v223: i64,
    v224: i64,
    v225: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: i64,
    v30: i64,
    v31: i64,
    v32: i64,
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
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: bool,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i128,
    v87: i128,
    v88: i64,
    v89: i64,
    v9: i64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/3 | addr=0xdba08c | source=crates/kr-screens/src/store/new_store.rs:595 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_dba08c_part0(l: &mut LocalsDBA08C, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            // function_13120b0(a1, a2);
            // *(char *)(a1 + 60) = 1;
            l.v1 = 0_i64;
            // function_130e130(*(int64_t *)(a1 + 32), v1, v2, v2);
            l.v3 = 0_i64;
            l.v5 = 0_i64;
            l.v6 = (l.v5.wrapping_add(184_i64));
            return Some(if (l.v3 == 0_i64) { 1 } else { 4 });
        }
        1 => {
            return Some(2);
        }
        2 => {
            l.v7 = 0_i64;
            // function_13130d0(*(int64_t *)(v7 + 32));
            l._ret = 0_i64;
            return None;
        }
        3 => {
            return Some(4);
        }
        4 => {
            l.v8 = 0_i64;
            l.v9 = (l.v5.wrapping_add(336_i64));
            l.v10 = (l.v5.wrapping_add(96_i64));
            l.v11 = (l.v5.wrapping_sub(8_i64));
            l.v12 = 0_i64;
            l.v13 = l.v9;
            l.v14 = (l.v5.wrapping_add(72_i64));
            l.v15 = (l.v5.wrapping_add(344_i64));
            l.v16 = (l.v5.wrapping_add(352_i64));
            l.v17 = (l.v5.wrapping_add(144_i64));
            l.v18 = (l.v5.wrapping_add(104_i64));
            l.v19 = (l.v5.wrapping_add(16_i64));
            l.v20 = l.v19;
            l.v21 = (l.v5.wrapping_add(48_i64));
            l.v22 = l.v21;
            l.v23 = (l.v5.wrapping_add(24_i64));
            l.v24 = (l.v5.wrapping_add(32_i64));
            l.v25 = l.v24;
            l.v26 = (l.v5.wrapping_add(1872_i64));
            l.v27 = (l.v5.wrapping_add(40_i64));
            l.v28 = (l.v5.wrapping_add(88_i64));
            l.v29 = (l.v5.wrapping_add(152_i64));
            l.v30 = (l.v5.wrapping_add(56_i64));
            l.v31 = l.v30;
            l.v32 = (l.v5.wrapping_add(64_i64));
            l.v33 = (l.v5.wrapping_add(992_i64));
            l.v34 = (l.v5.wrapping_add(1216_i64));
            l.v35 = (l.v5.wrapping_add(1168_i64));
            l.v36 = (l.v5.wrapping_add(1176_i64));
            l.v37 = (l.v5.wrapping_add(1200_i64));
            l.v38 = (l.v5.wrapping_add(1208_i64));
            l.v39 = (l.v5.wrapping_add(976_i64));
            l.v40 = (l.v5.wrapping_add(984_i64));
            l.v41 = (l.v5.wrapping_add(128_i64));
            l.v42 = (l.v5.wrapping_add(112_i64));
            l.v43 = (l.v5.wrapping_add(656_i64));
            l.v44 = (l.v5.wrapping_add(192_i64));
            l.v45 = (l.v5.wrapping_add(200_i64));
            l.v46 = l.v43;
            l.v47 = (l.v5.wrapping_add(664_i64));
            l.v48 = (l.v5.wrapping_add(80_i64));
            l.v49 = (l.v5.wrapping_add(264_i64));
            l.v50 = (l.v5.wrapping_add(1096_i64));
            l.v51 = (l.v5.wrapping_add(272_i64));
            l.v52 = (l.v5.wrapping_add(1296_i64));
            l.v53 = (l.v5.wrapping_add(1328_i64));
            l.v54 = (l.v5.wrapping_add(1440_i64));
            l.v55 = (l.v5.wrapping_add(1496_i64));
            l.v56 = (l.v5.wrapping_add(396_i64));
            l.v57 = (l.v5.wrapping_add(392_i64));
            l.v58 = (l.v5.wrapping_add(368_i64));
            l.v59 = (l.v5.wrapping_add(1224_i64));
            l.v60 = (l.v5.wrapping_add(1280_i64));
            l.v61 = (l.v5.wrapping_add(248_i64));
            l.v62 = (l.v5.wrapping_add(312_i64));
            l.v63 = (l.v5.wrapping_add(716_i64));
            l.v64 = (l.v5.wrapping_add(712_i64));
            l.v65 = (l.v5.wrapping_add(688_i64));
            l.v66 = (l.v5.wrapping_add(1512_i64));
            l.v67 = (l.v5.wrapping_add(208_i64));
            l.v68 = l.v21;
            l.v69 = (l.v5.wrapping_add(672_i64));
            l.v70 = l.v69;
            l.v71 = (l.v5.wrapping_add(1536_i64));
            l.v72 = l.v43;
            l.v73 = (l.v5.wrapping_add(1368_i64));
            l.v74 = l.v73;
            l.v76 = 0_i64;
            l.v77 = (l.v5.wrapping_add(288_i64));
            l.v78 = (l.v5.wrapping_add(304_i64));
            l.v79 = (l.v5.wrapping_add(1400_i64));
            l.v80 = (l.v5.wrapping_add(1424_i64));
            l.v81 = l.v9;
            l.v82 = l.v3;
            return Some(5);
        }
        5 => {
            return Some(if true { 6 } else { 32 });
        }
        6 => {
            return Some(7);
        }
        7 => {
            l.v87 = ((l.v86 as i64) as i128);
            l.v88 = l.v82;
            return Some(8);
        }
        8 => {
            return Some(if true { 9 } else { 22 });
        }
        9 => {
            l.v82 = (l.v88.wrapping_add(8_i64));
            l.v83 = l.v88;
            l.v84 = 0_i64;
            return Some(if (l.v84 == 0_i64) { 10 } else { 11 });
        }
        10 => {
            // function_cf6645(*v10, 1, 0);
            return Some(18);
        }
        11 => {
            // function_da48fa(v8, *(int64_t *)(v5 + 168), v84);
            l.v85 = 0_i64;
            // function_d0a2b7(v85, *(int64_t *)(v84 + 224), &g450);
            // function_d90d2c(v9, v8);
            return Some(if (0_i64 != 2_i64) { 12 } else { 16 });
        }
        12 => {
            // __asm_rep_movsb_memcpy((char *)v12, v13, 168);
            l.v89 = 0_i64;
            // *v11 = 8;
            l.v90 = 0_i64;
            return Some(if (l.v90 == 0_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(22);
        }
        14 => {
            return Some(15);
        }
        15 => {
            // *v11 = 1;
            // function_cf6645(*v10, 1, 0);
            // function_d00944(v12);
            return Some(17);
        }
        16 => {
            // *v11 = 1;
            // function_cf6645(*v10, 1, 0);
            return Some(17);
        }
        17 => {
            // function_da5231(v8);
            return Some(18);
        }
        18 => {
            l.v88 = l.v82;
            return Some(if (l.v82 == 0_i64) { 19 } else { 21 });
        }
        19 => {
            return Some(33);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(8);
        }
        22 => {
            // function_cd7810(v9, *v83 + 312);
            l.v91 = 0_i64;
            // *v14 = v91;
            return Some(if (l.v91 == -1_i64) { 23 } else { 25 });
        }
        23 => {
            // *v11 = -1;
            // *v14 = -1;
            return Some(35);
        }
        24 => {
            return Some(31);
        }
        25 => {
            l.v92 = 0_i64;
            l.v93 = 0_i64;
            return Some(if (l.v93 == 0_i64) { 26 } else { 28 });
        }
        26 => {
            // function_3f795d(v91, v92);
            // *v11 = -1;
            // *v14 = -1;
            return Some(35);
        }
        27 => {
            return Some(30);
        }
        28 => {
            // *v17 = v93;
            // *v18 = v92;
            return Some(35);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(5);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v7 = 0_i64;
            // function_13130d0(*(int64_t *)(v7 + 32));
            l._ret = 0_i64;
            return None;
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v94 = (l.v84.wrapping_add(168_i64));
            l.v95 = (l.v84.wrapping_add(176_i64));
            l.v96 = 0_i64;
            // function_30da80(v5 + (int64_t)&g555, *v94, v96, 8);
            l.v97 = 0_i64;
            l.v98 = l.v96;
            l.v99 = 1_i64;
            return Some(if (l.v97 == 0_i64) { 36 } else { 38 });
        }
        36 => {
            return Some(45);
        }
        37 => {
            return Some(44);
        }
        38 => {
            // *v20 = v96;
            // *v11 = 5;
            l.v102 = 0_i64;
            l.v101 = (0_i64 as i32);
            l.v100 = 0_i64;
            return Some(if (l.v102 == 0_i64) { 39 } else { 41 });
        }
        39 => {
            l.v103 = 0_i64;
            l.v98 = 0_i64;
            l.v99 = 0_i64;
            return Some(45);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xdba08c | source=crates/kr-screens/src/store/new_store.rs:595 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_dba08c_part1(l: &mut LocalsDBA08C, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(43);
        }
        41 => {
            return Some(47);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v101 = (l.v99 as i32);
            l.v100 = l.v98;
            return Some(47);
        }
        46 => {
            return Some(47);
        }
        47 => {
            // *v22 = v101;
            return Some(if (0_i64 != 0_i64) { 48 } else { 49 });
        }
        48 => {
            l.v104 = (0_i64 as i128);
            return Some(50);
        }
        49 => {
            l.v104 = (0_i64 as i128);
            return Some(50);
        }
        50 => {
            // *v23 = __asm_movsd_93(v104);
            l.v105 = 0_i64;
            l.v106 = 0_i64;
            // *v20 = v106;
            // *v11 = 1;
            // *v25 = v105 == 0 ? 1 : v105;
            // *v27 = *(int32_t *)v26 == -1 ? 0 : v26;
            // *v28 = function_cd54ad(v84 + 232, v104);
            // *v29 = v106;
            l.v107 = 0_i64;
            l.v108 = 0_i64;
            // *v31 = v108;
            l.v109 = 0_i64;
            l.v110 = 0_i64;
            l.v111 = 0_i64;
            // *v11 = 7;
            l.v112 = 0_i64;
            // *v32 = *v14 == -1 ? 0 : *v18;
            // function_da4c6d(v33, *v94, *v95, v12);
            l.v113 = 0_i64;
            l.v114 = 0_i64;
            l.v115 = (0_i64 as i128);
            l.v116 = (0_i64 as u32);
            // *v34 = (char)v116;
            l.v117 = (0_i64 as i128);
            // *v35 = __asm_movsd_93(v117);
            // *(int64_t *)(v5 + 1112) = *v25;
            // *(int64_t *)(v5 + 1120) = *v20;
            // *(int64_t *)(v5 + 1128) = v12;
            // *v36 = *v27;
            l.v118 = 0_i64;
            // *(int64_t *)(v5 + 1184) = v118;
            // *(int64_t *)(v5 + 1192) = v114;
            // *v27 = v109;
            // *(int64_t *)(v5 + 1136) = v109;
            // *(int64_t *)(v5 + 1144) = *v31;
            // *(int64_t *)(v5 + 1152) = v111;
            // *v23 = v112;
            // *(int64_t *)(v5 + 1160) = v112;
            // *v37 = *v32;
            // *v38 = *v17;
            // *(int64_t *)v39 = v113;
            // *v32 = __asm_movsd_93(v115);
            // *v40 = __asm_movsd_93(v115);
            l.v119 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v116 as i64).wrapping_rem(_d) } }) as u32);
            l.v120 = (l.v119 as i64);
            return Some(if (l.v118 == 0_i64) { 51 } else { 53 });
        }
        51 => {
            return Some(60);
        }
        52 => {
            return Some(59);
        }
        53 => {
            // function_cd54fd(v9, (int64_t *)v118, v114, (int64_t)v116);
            return Some(if (0_i64 == -1_i64) { 54 } else { 56 });
        }
        54 => {
            return Some(60);
        }
        55 => {
            return Some(58);
        }
        56 => {
            l.v123 = 0_i64;
            // *v41 = v123;
            l.v124 = (0_i64 as i128);
            // *(int128_t *)v42 = (int128_t)__asm_movapd(v124);
            l.v122 = ((l.v124 as i64) as i128);
            l.v121 = l.v123;
            return Some(62);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(60);
        }
        60 => {
            l.v125 = (0_i64 as i32);
            l.v126 = 0_i64;
            // *(int64_t *)v44 = v126;
            // *v45 = (int64_t)*(char *)(v120 + (int64_t)&g390);
            // *v46 = v44;
            // *v47 = 0x17011ca;
            l.v127 = 0_i64;
            l.v122 = ((l.v117 as i64) as i128);
            l.v121 = l.v127;
            return Some(62);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v128 = (l.v113.wrapping_sub(1_i64));
            l.v129 = (0_i64 as i128);
            l.v130 = 0_i64;
            return Some(if (l.v128 == 0_i64) { 63 } else { 66 });
        }
        63 => {
            l.v131 = ((l.v122 as i64) as i128);
            // unsigned char v132 = llvm_ctpop_i8((char)v128);
            // __asm_ucomisd_96(v129, __asm_xorpd(v131, v131));
            l.v130 = 0_i64;
            return Some(if (l.v128 == ({ let _d = 0_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } })) { 64 } else { 65 });
        }
        64 => {
            l.v133 = 0_i64;
            // __asm_ucomisd_96(__asm_movsd(*(int64_t *)(v133 + 24)), v129);
            l.v130 = 0_i64;
            return Some(65);
        }
        65 => {
            return Some(66);
        }
        66 => {
            // *v22 = (int32_t)v130;
            l.v134 = (0_i64 as i32);
            l.v135 = 0_i64;
            // *v46 = v135;
            // *v47 = (int64_t)*(char *)(v120 + (int64_t)&g392);
            // *v81 = v43;
            // *v15 = 0x17011ca;
            // function_cd549c(v49, &g98, v9, v135);
            l.v136 = 0_i64;
            l.v137 = 0_i64;
            l.v138 = 0_i64;
            // *v11 = 20;
            // function_d47832(v9, v138, ".store-currency-card--store-currency-border-color.currency-display.extra-value-displaydiv.store-itemstore-item...
            // function_1314cd0(v43, v9, *v51, *(int64_t *)(v5 + 280));
            // *v11 = 29;
            l.v139 = 0_i64;
            // function_cf3077(v52, v43, (int64_t *)"--store-currency-border-color.currency-display.extra-value-displaydiv.store-itemstore-item--with-bu...
            // function_13120b0(v52, v43);
            // *(char *)(v5 + 1356) = 1;
            l.v140 = (0_i64 as u32);
            l.v141 = 0_i64;
            // function_130e130(v141, (int64_t)v140, (int64_t)"--store-currency-border-color.currency-display.extra-value-displaydiv.store-itemstore-ite...
            // *v23 = v141;
            // *v11 = 26;
            // function_13144b0(v54, v141, &g307, 26);
            // function_13120b0(v54, v141);
            // *(char *)(v5 + 1500) = 1;
            l.v142 = 0_i64;
            // function_130e130(v142, (int64_t)*v55, (int64_t)&g307, 26);
            // *v11 = 32;
            // function_13144b0(v9, v142, (int64_t *)".store-currency-background-image.store-market-timer__info-holder.store-market-item__chatbot-text.s...
            l.v143 = 0_i64;
            // function_13120b0(v9, v142);
            // *v56 = 1;
            l.v144 = (0_i64 as u32);
            l.v145 = 0_i64;
            // function_130e130(v145, (int64_t)v144, (int64_t)".store-currency-background-image.store-market-timer__info-holder.store-market-item__chatb...
            // *v28 = v143;
            // *v11 = 1;
            // function_cf98d3(v145, (int64_t *)v143, *v41, 1, 0);
            // function_13130d0(v145);
            // function_cf3407(v9);
            // *v11 = 21;
            // function_13144b0(v9, v142, &g263, 21);
            // function_13120b0(v9, v142);
            // *v56 = 1;
            l.v146 = 0_i64;
            // function_130e130(v146, (int64_t)*v57, (int64_t)&g263, 21);
            // *v11 = 28;
            // function_cf98d3(v146, (int64_t *)*v27, *v31, (int64_t)&g208, 28);
            // function_13130d0(v146);
            // function_cf3407(v9);
            // *v11 = 11;
            // function_13144b0(v9, v142, &g264, 11);
            l.v147 = (0_i64 as i8);
            // *v11 = 16;
            // function_1315340(v43, v9, (int32_t)(v147 == 0) | ((int32_t)&g264 ^ (int32_t)&g264) & -256, &g65, 16);
            // function_1310d10(v43, v9);
            // *v32 = v142;
            // *v11 = 23;
            // function_13144b0(v59, v142, &g265, 23);
            // function_13120b0(v59, v142);
            // *(char *)(v5 + 1284) = 1;
            l.v148 = 0_i64;
            // function_130e130(v148, (int64_t)*v60, (int64_t)&g265, 23);
            // *v11 = 22;
            // function_13144b0(v44, v148, &g206, 22);
            // function_13120b0(v44, v148);
            // *(char *)(v5 + 252) = 1;
            l.v149 = 0_i64;
            // *v31 = v149;
            // function_130e130(v149, (int64_t)*v61, (int64_t)&g206, 22);
            // *v27 = __asm_movsd_93(__asm_movsd(*v35));
            // *v11 = 1;
            // function_f02460(v62, *(int64_t *)*v48, *v25, *v20, 1);
            // *v11 = 17;
            // function_13144b0(v43, v149, (int64_t *)".currency-display.extra-value-displaydiv.store-itemstore-item--with-button--store-item-border-col...
            l.v150 = 0_i64;
            // *v20 = *(int64_t *)(v5 + 328);
            // function_13120b0(v43, v149);
            // *v63 = 1;
            l.v151 = (0_i64 as u32);
            l.v152 = 0_i64;
            // function_130e130(v152, (int64_t)v151, (int64_t)".currency-display.extra-value-displaydiv.store-itemstore-item--with-button--store-item-bo...
            // *v11 = 24;
            // function_13144b0(v9, v152, &g308, 24);
            l.v153 = (0_i64 as i128);
            // function_a53c60((int64_t *)v66, v153);
            // function_cf5b55(v9, v66);
            // *v11 = 25;
            // function_cf98d3(v152, (int64_t *)v150, *v20, (int64_t)&g309, 25);
            // function_13130d0(v152);
            // function_cf3407(v43);
            // function_3f795d(*(int64_t *)v62, v150);
            // function_13130d0(*v31);
            // function_cf3407(v44);
            // *v20 = v148;
            return Some(if (0_i64 == 0_i64) { 67 } else { 77 });
        }
        67 => {
            return Some(if (0_i64 != 0_i64) { 68 } else { 69 });
        }
        68 => {
            l.v159 = (0_i64 as i128);
            return Some(70);
        }
        69 => {
            l.v159 = (0_i64 as i128);
            return Some(70);
        }
        70 => {
            // *v11 = 8;
            l.v160 = (0_i64 as i128);
            // *(int64_t *)(v5 + 560) = (int64_t)&g207;
            // *(int64_t *)(v5 + 568) = 42;
            // *v81 = 0;
            // *v16 = 0;
            // *v58 = 0;
            // *(int64_t *)(v5 + 384) = 0;
            // *(int64_t *)(v5 + 400) = 0;
            // *(int64_t *)(v5 + 416) = 0;
            // *(char *)(v5 + 635) = 0;
            // *(int64_t *)(v5 + 432) = 0;
            // *(int64_t *)(v5 + 448) = 0;
            // *(int64_t *)(v5 + 464) = 0;
            // *(int64_t *)(v5 + 576) = 8;
            // *(int64_t *)(v5 + 584) = 0;
            // *(int64_t *)(v5 + 480) = 0;
            // *(int64_t *)(v5 + 496) = 0;
            // *(int64_t *)(v5 + 512) = 0;
            // *v25 = __asm_movsd_93(__asm_divsd(v160, 0x408f400000000000));
            // *(int64_t *)(v5 + 528) = 0;
            // *(int64_t *)(v5 + 544) = 0;
            // *(int64_t *)(v5 + 592) = 8;
            // *(int64_t *)(v5 + 600) = 0;
            // *(int32_t *)(v5 + 631) = 510;
            // *v11 = 12;
            // function_13144b0(v73, *v20, &g368, 12);
            // *v11 = 42;
            // function_1314cd0(v43, v73, (int64_t)&g207, 42);
            // *v11 = 72;
            // __asm_rep_movsb_memcpy(v74, v72, 72);
            // *v11 = 11;
            // function_1314cd0(v43, v73, (int64_t)&g369, 11);
            // __asm_rep_movsb_memcpy(v74, v72, 72);
            // __asm_rep_movsb_memcpy(v72, v74, 72);
            // function_1314360(v43, v43 + v76);
            l.v161 = 0_i64;
            l.v162 = 0_i64;
            l.v163 = (0_i64 as u64);
            l.v157 = (l.v163 as i64);
            l.v156 = l.v162;
            return Some(if ((l.v163 as i64) <= l.v162) { 71 } else { 73 });
        }
        71 => {
            panic!("index out of bounds");
        }
        72 => {
            return Some(73);
        }
        73 => {
            l.v164 = 0_i64;
            l.v165 = 0_i64;
            // *v11 = 32;
            l.v166 = 0_i64;
            // *v11 = 1;
            // *(int64_t *)v166 = 1;
            // *(int64_t *)(v166 + 8) = 1;
            // *(int64_t *)(v166 + 16) = 0;
            // *(char *)v44 = 14;
            // *v45 = v166;
            // *v67 = (int64_t)&g410;
            // function_cfb9fe(v165 + 2016 + v164, v44);
            // __asm_rep_movsb_memcpy(v74, v72, 72);
            // *(int64_t *)v77 = 0;
            // *(int64_t *)(v5 + 296) = 8;
            // *v78 = 0;
            // function_1314360(v73, v73 + v76);
            l.v167 = 0_i64;
            l.v168 = 0_i64;
            l.v169 = (0_i64 as u64);
            l.v157 = (l.v169 as i64);
            l.v156 = l.v168;
            return Some(if ((l.v169 as i64) <= l.v168) { 74 } else { 76 });
        }
        74 => {
            panic!("index out of bounds");
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v170 = 0_i64;
            l.v171 = 0_i64;
            // *v11 = 112;
            l.v172 = 0_i64;
            // *(int64_t *)v172 = 1;
            // *(int64_t *)(v172 + 8) = 1;
            // __asm_movups_92(*(int128_t *)(v172 + 16), __asm_movups(*(int128_t *)v77));
            // *(int64_t *)(v172 + 32) = *v78;
            // *(int64_t *)(v172 + 40) = -1;
            // *(int64_t *)(v172 + 64) = -1;
            // *(int64_t *)(v172 + 88) = 0;
            // *(char *)(v172 + 104) = 0;
            // *v72 = 0;
            // *v47 = v172;
            // *v70 = (int64_t)&g411;
            // function_cfb9fe(v171 + (int64_t)&g595 + v170, v43);
            // function_13120b0(v73, v43);
            // *(char *)(v5 + 1428) = 1;
            l.v173 = 0_i64;
            // function_130e130(v173, (int64_t)*v80, (int64_t)&g369, 0);
            // *v11 = 21;
            // function_13144b0(v43, v173, &g371, 21);
            // function_13120b0(v43, v173);
            // *v63 = 1;
            l.v174 = 0_i64;
            // function_130e130(v174, (int64_t)*v64, (int64_t)&g371, 21);
            l.v175 = (0_i64 as i128);
            // function_da6d3d(v175);
            // function_13130d0(v174);
            // function_cf3407(v43);
            // function_13130d0(v173);
            // function_cf3407(v73);
            // function_cfb98b(v9);
            l.v158 = ((l.v175 as i64) as i128);
            l.v155 = 0_i64;
            l.v154 = 0_i64;
            return Some(94);
        }
        77 => {
            // *(char *)(v5 + 215) = -2;
            // function_1315470();
            l.v176 = 0_i64;
            // *v11 = 14;
            l.v177 = (0_i64 as i32);
            // *(int32_t *)v24 = v177;
            l.v178 = ((l.v153 as i64) as i128);
            l.v179 = 0_i64;
            l.v180 = l.v176;
            return Some(if ((l.v177 as i64) != 1_i64) { 78 } else { 82 });
        }
        78 => {
            l.v181 = (0_i64 as u64);
            l.v182 = 0_i64;
            l.v183 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v181 as i64).wrapping_rem(_d) } }) as u64);
            l.v184 = (0_i64 as u64);
            l.v157 = (l.v184 as i64);
            l.v156 = (l.v183 as i64);
            return Some(if ((l.v184 as i64) <= (l.v183 as i64)) { 79 } else { 81 });
        }
        79 => {
            panic!("index out of bounds");
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xdba08c | source=crates/kr-screens/src/store/new_store.rs:595 | blocks=80..108
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_dba08c_part2(l: &mut LocalsDBA08C, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            l.v179 = 0_i64;
            l.v185 = 0_i64;
            l.v186 = (l.v185.wrapping_add(1864_i64));
            // function_cf304b(v186, v184);
            // *(int64_t *)(v185 + 1880) = *v67;
            l.v178 = (0_i64 as i128);
            // __asm_movupd_97(*(int128_t *)v186, v178);
            l.v180 = 0_i64;
            return Some(82);
        }
        82 => {
            // function_13147d0(v148, v180);
            // function_130e130(v148, v180, v176, v179);
            // *v68 = *v36;
            // *v27 = *(int64_t *)*v48;
            // *(char *)(v5 + 679) = -2;
            // function_1315470();
            l.v187 = 0_i64;
            // *v11 = 14;
            l.v188 = (0_i64 as i32);
            // *(int32_t *)v30 = v188;
            l.v189 = ((l.v178 as i64) as i128);
            l.v190 = 0_i64;
            l.v191 = l.v187;
            return Some(if ((l.v188 as i64) != 1_i64) { 83 } else { 87 });
        }
        83 => {
            l.v192 = (0_i64 as u64);
            l.v193 = 0_i64;
            l.v194 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v192 as i64).wrapping_rem(_d) } }) as u64);
            l.v195 = (0_i64 as u64);
            l.v157 = (l.v195 as i64);
            l.v156 = (l.v194 as i64);
            return Some(if ((l.v195 as i64) <= (l.v194 as i64)) { 84 } else { 86 });
        }
        84 => {
            panic!("index out of bounds");
        }
        85 => {
            return Some(86);
        }
        86 => {
            l.v190 = 0_i64;
            l.v196 = 0_i64;
            l.v197 = (l.v196.wrapping_add(1864_i64));
            // function_cf304b(v197, v195);
            // *(int64_t *)(v196 + 1880) = *v70;
            l.v189 = (0_i64 as i128);
            // __asm_movupd_97(*(int128_t *)v197, v189);
            l.v191 = 0_i64;
            return Some(87);
        }
        87 => {
            l.v198 = ((l.v189 as i64) as i128);
            l.v199 = 0_i64;
            l.v200 = 0_i64;
            // function_13147d0(v200, v191);
            // function_130e130(v200, v191, v187, v190);
            l.v201 = 0_i64;
            l.v202 = l.v191;
            return Some(if (l.v201 != 0_i64) { 88 } else { 89 });
        }
        88 => {
            // *v11 = 22;
            // function_13144b0(v9, v200, &g134, 22);
            // function_13120b0(v9, v200);
            // *v56 = 1;
            l.v203 = 0_i64;
            // function_130e130(v203, (int64_t)*v57, (int64_t)&g134, 22);
            // *(int32_t *)&v4 = 0;
            l.v204 = 0_i64;
            // *v11 = 45;
            // function_da056d(v203, v204, v201, 0, (int64_t)&g127, 45);
            // function_13130d0(v203);
            // function_cf3407(v9);
            l.v202 = l.v204;
            return Some(89);
        }
        89 => {
            // function_13130d0(v200);
            return Some(if (0_i64 != 0_i64) { 90 } else { 91 });
        }
        90 => {
            // function_cf304b(v43, v202);
            return Some(91);
        }
        91 => {
            // function_d9cf32(v43, v71);
            // *(int64_t *)(v5 + 920) = (int64_t)&g186;
            // *v11 = 2;
            // *(int64_t *)(v5 + 928) = 2;
            // *(int64_t *)(v5 + 936) = (int64_t)&g187;
            // *(int64_t *)(v5 + 944) = 2;
            // function_d905ae(v9, v33);
            // function_d9c172(v69, v33);
            // *v11 = 96;
            // __asm_rep_movsb_memcpy((char *)v69, v13, 96);
            // __asm_rep_movsb_memcpy(v13, v72, 320);
            l.v205 = 0_i64;
            l.v206 = 0_i64;
            // function_d9cfe8(v205, v206, v9, 0);
            // function_13130d0(v205);
            l.v158 = ((l.v198 as i64) as i128);
            l.v155 = l.v205;
            l.v154 = l.v199;
            return Some(if (0_i64 != 0_i64) { 92 } else { 93 });
        }
        92 => {
            // function_cf304b(v44, v206);
            l.v158 = ((l.v198 as i64) as i128);
            l.v155 = l.v205;
            l.v154 = l.v199;
            return Some(93);
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v207 = l.v154;
            // function_13130d0(v155);
            // function_cf3407(v59);
            // function_13130d0(*v32);
            // function_cf3407(v54);
            l.v208 = 0_i64;
            // *v25 = *v38;
            // *(char *)(v5 + 1247) = -2;
            // function_1315470();
            l.v209 = 0_i64;
            // *v11 = 14;
            l.v210 = (0_i64 as i32);
            // *(int32_t *)v19 = v210;
            l.v211 = ((l.v158 as i64) as i128);
            l.v212 = 0_i64;
            l.v213 = l.v209;
            return Some(if ((l.v210 as i64) != 1_i64) { 95 } else { 99 });
        }
        95 => {
            l.v214 = (0_i64 as u64);
            l.v215 = 0_i64;
            l.v216 = (({ let _d = 16777216_i64; if _d == 0 { 0_i64 } else { (l.v214 as i64).wrapping_rem(_d) } }) as u64);
            l.v217 = (0_i64 as u64);
            l.v157 = (l.v217 as i64);
            l.v156 = (l.v216 as i64);
            return Some(if ((l.v217 as i64) <= (l.v216 as i64)) { 96 } else { 98 });
        }
        96 => {
            panic!("index out of bounds");
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v218 = 0_i64;
            l.v219 = 0_i64;
            l.v220 = (l.v219.wrapping_add(1864_i64));
            // function_cf304b(v220, v217);
            // *(int64_t *)(v219 + 1880) = *(int64_t *)(v5 + 1240);
            l.v221 = (0_i64 as i128);
            // __asm_movupd_97(*(int128_t *)v220, v221);
            l.v211 = ((l.v221 as i64) as i128);
            l.v212 = l.v218;
            l.v213 = 0_i64;
            return Some(99);
        }
        99 => {
            l.v222 = ((l.v211 as i64) as i128);
            // function_13147d0(v207, v213);
            // function_130e130(v207, v213, v209, v212);
            l.v223 = l.v207;
            l.v224 = l.v213;
            return Some(if (l.v208 != 0_i64) { 100 } else { 101 });
        }
        100 => {
            // *v11 = 20;
            // function_13144b0(v9, v207, (int64_t *)".extra-value-displaydiv.store-itemstore-item--with-button--store-item-border-color.price-label-100...
            // *v11 = 28;
            // function_1314cd0(v43, v9, (int64_t)&g266, 28);
            // function_13120b0(v43, v9);
            // *v63 = 1;
            l.v225 = 0_i64;
            // function_130e130(v225, (int64_t)*v64, (int64_t)&g266, 28);
            // *v11 = 27;
            // function_13144b0(v9, v225, &g310, 27);
            // function_cf3450(v9, v208, (int32_t)*v25);
            // *v11 = 26;
            // function_13144b0(v9, v225, &g311, 26);
            // *v11 = 16;
            // function_dd3c6f(v44, &g63, 16, 26, v222);
            // function_cf5b55(v9, v44);
            // function_13130d0(v225);
            // function_cf3407(v43);
            l.v223 = 0_i64;
            l.v224 = l.v44;
            return Some(101);
        }
        101 => {
            // function_13130d0(v223);
            return Some(if (0_i64 != 0_i64) { 102 } else { 103 });
        }
        102 => {
            // function_cf304b(v59, v224);
            return Some(103);
        }
        103 => {
            // function_13130d0(*v53);
            // function_cf3407(v52);
            // function_3f795d(*(int64_t *)v49, *v51);
            // function_3f795d(*(int64_t *)v42, *v28);
            // function_3f795d(*(int64_t *)(v5 + 1088), *v50);
            // function_d004a2(v33);
            // function_cf5237(*v14, *v18);
            // function_d00944(v71);
            // function_da5231(v5 + 1704);
            // *v11 = 1;
            l.v86 = ((l.v222 as i64) as i128);
            return Some(if (l.v82 == 0_i64) { 104 } else { 106 });
        }
        104 => {
            return Some(33);
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(7);
        }
        107 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xdba08c | size=4782B | source=crates/kr-screens/src/store/new_store.rs:595
// attributed_module=kr_screens::store::new_store | attr_crate=kr-screens | attr_source=crates/kr-screens/src/store/new_store.rs:595 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_dba08c(a1: i64, a2: i64) -> i64 {
    let mut l = LocalsDBA08C {
        a1,
        a2,
        v1: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i32,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i128,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i128,
        v116: 0_u32,
        v117: 0_i128,
        v118: 0_i64,
        v119: 0_u32,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i128,
        v123: 0_i64,
        v124: 0_i128,
        v125: 0_i32,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i128,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i128,
        v133: 0_i64,
        v134: 0_i32,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_u32,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_u32,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i8,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_u32,
        v152: 0_i64,
        v153: 0_i128,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i128,
        v159: 0_i128,
        v16: 0_i64,
        v160: 0_i128,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_u64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_u64,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i128,
        v176: 0_i64,
        v177: 0_i32,
        v178: 0_i128,
        v179: 0_i64,
        v18: 0_i64,
        v180: 0_i64,
        v181: 0_u64,
        v182: 0_i64,
        v183: 0_u64,
        v184: 0_u64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_i32,
        v189: 0_i128,
        v19: 0_i64,
        v190: 0_i64,
        v191: 0_i64,
        v192: 0_u64,
        v193: 0_i64,
        v194: 0_u64,
        v195: 0_u64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_i128,
        v199: 0_i64,
        v2: 0_i64,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_i64,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_i64,
        v210: 0_i32,
        v211: 0_i128,
        v212: 0_i64,
        v213: 0_i64,
        v214: 0_u64,
        v215: 0_i64,
        v216: 0_u64,
        v217: 0_u64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_i64,
        v221: 0_i128,
        v222: 0_i128,
        v223: 0_i64,
        v224: 0_i64,
        v225: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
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
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: false,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i128,
        v87: 0_i128,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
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
            0 => sub_dba08c_part0(&mut l, _pc),
            1 => sub_dba08c_part1(&mut l, _pc),
            2 => sub_dba08c_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=retdec-exact | addr=0xdb6544 | size=2130B | source=crates/kr-screens/src/store/new_store.rs:634
// attributed_module=kr_screens::store::new_store | attr_crate=kr-screens | attr_source=crates/kr-screens/src/store/new_store.rs:634 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_db6544(a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: u64, a7: i64, a8: i64, a9: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i128 = 0_i128;
    let mut v10: i64 = 0_i64;
    let mut v100: i64 = 0_i64;
    let mut v101: i64 = 0_i64;
    let mut v102: i64 = 0_i64;
    let mut v103: i64 = 0_i64;
    let mut v104: i64 = 0_i64;
    let mut v105: i64 = 0_i64;
    let mut v106: i64 = 0_i64;
    let mut v107: i64 = 0_i64;
    let mut v108: i64 = 0_i64;
    let mut v109: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v110: u32 = 0_u32;
    let mut v111: i8 = 0_i8;
    let mut v112: i64 = 0_i64;
    let mut v113: i64 = 0_i64;
    let mut v114: i64 = 0_i64;
    let mut v115: i64 = 0_i64;
    let mut v116: i64 = 0_i64;
    let mut v117: i64 = 0_i64;
    let mut v118: i64 = 0_i64;
    let mut v119: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v120: i64 = 0_i64;
    let mut v121: i64 = 0_i64;
    let mut v122: i64 = 0_i64;
    let mut v123: i64 = 0_i64;
    let mut v124: i64 = 0_i64;
    let mut v125: i64 = 0_i64;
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
    let mut v23: i64 = 0_i64;
    let mut v24: i128 = 0_i128;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v3: i128 = 0_i128;
    let mut v30: i64 = 0_i64;
    let mut v31: i128 = 0_i128;
    let mut v32: i128 = 0_i128;
    let mut v33: i64 = 0_i64;
    let mut v34: i128 = 0_i128;
    let mut v35: i64 = 0_i64;
    let mut v36: i128 = 0_i128;
    let mut v37: i64 = 0_i64;
    let mut v38: i128 = 0_i128;
    let mut v39: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i128 = 0_i128;
    let mut v42: i64 = 0_i64;
    let mut v43: i64 = 0_i64;
    let mut v44: i64 = 0_i64;
    let mut v45: i128 = 0_i128;
    let mut v46: i64 = 0_i64;
    let mut v47: i128 = 0_i128;
    let mut v48: i64 = 0_i64;
    let mut v49: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v50: i64 = 0_i64;
    let mut v51: i64 = 0_i64;
    let mut v52: i64 = 0_i64;
    let mut v53: i128 = 0_i128;
    let mut v54: i128 = 0_i128;
    let mut v55: i64 = 0_i64;
    let mut v56: i128 = 0_i128;
    let mut v57: i128 = 0_i128;
    let mut v58: i128 = 0_i128;
    let mut v59: i128 = 0_i128;
    let mut v6: i64 = 0_i64;
    let mut v60: i128 = 0_i128;
    let mut v61: i128 = 0_i128;
    let mut v62: i64 = 0_i64;
    let mut v63: i128 = 0_i128;
    let mut v64: i64 = 0_i64;
    let mut v65: i64 = 0_i64;
    let mut v66: i64 = 0_i64;
    let mut v67: i64 = 0_i64;
    let mut v68: i64 = 0_i64;
    let mut v69: i64 = 0_i64;
    let mut v7: i128 = 0_i128;
    let mut v70: i64 = 0_i64;
    let mut v71: i64 = 0_i64;
    let mut v72: i64 = 0_i64;
    let mut v73: i64 = 0_i64;
    let mut v74: i64 = 0_i64;
    let mut v75: i64 = 0_i64;
    let mut v76: i64 = 0_i64;
    let mut v77: i64 = 0_i64;
    let mut v78: i64 = 0_i64;
    let mut v79: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v80: u64 = 0_u64;
    let mut v81: i64 = 0_i64;
    let mut v82: i64 = 0_i64;
    let mut v83: i64 = 0_i64;
    let mut v84: i64 = 0_i64;
    let mut v85: u32 = 0_u32;
    let mut v86: i64 = 0_i64;
    let mut v87: i64 = 0_i64;
    let mut v88: i64 = 0_i64;
    let mut v89: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    let mut v90: i64 = 0_i64;
    let mut v91: i64 = 0_i64;
    let mut v92: i64 = 0_i64;
    let mut v93: i64 = 0_i64;
    let mut v94: i64 = 0_i64;
    let mut v95: i64 = 0_i64;
    let mut v96: i64 = 0_i64;
    let mut v97: i64 = 0_i64;
    let mut v98: i64 = 0_i64;
    let mut v99: i64 = 0_i64;
    v2 = ((v1 as i64) as i128);
    v3 = ((v1 as i64) as i128);
    if ((a6 as i64) == 0_i64) {
        return 0_i64;
    }
    v4 = 0_i64;
    // function_d0a2b7(v4, *(int64_t *)(a5 + 224), &g519);
    v5 = 0_i64;
    v6 = 0_i64;
    v7 = (0_i64 as i128);
    if (v6 != 0_i64) {
        if (0_i64 != 0_i64) {
            v7 = (0_i64 as i128);
        } else {
            v7 = (0_i64 as i128);
        }
    }
    // __asm_movsd_93(v7);
    v8 = 0_i64;
    v9 = v8;
    if (v8 < (a6 as i64)) {
        // function_16c957((int64_t)&v9, 0, a6, 8, 744);
    }
    v11 = 0_i64;
    v12 = 0_i64;
    v13 = 0_i64;
    v14 = a5;
    v15 = 0_i64;
    v16 = (a6 as i64);
    // function_d817e1(&v17, v14);
    v18 = 0_i64;
    // function_eec79e((int64_t)&v19, a2, v14, v18, 0);
    // v15 += 744;
    // __asm_rep_movsb_memcpy((char *)v15, (char *)&v17, 744);
    // v13++;
    // v16--;
    // v14 += 576;
    while (v16 != 0_i64) {
        // function_d817e1(&v17, v14);
        v18 = 0_i64;
        // function_eec79e((int64_t)&v19, a2, v14, v18, 0);
        // v15 += 744;
        // __asm_rep_movsb_memcpy((char *)v15, (char *)&v17, 744);
        // v13++;
        // v16--;
        // v14 += 576;
    }
    v17 = 0_i64;
    // function_f249b1(&v17, v13);
    if (v13 == 0_i64) {
        v25 = (v11.wrapping_add(80_i64));
        v20 = 0_i64;
        v21 = v25;
        v22 = 0_i64;
        v24 = ((v7 as i64) as i128);
        v23 = 1_i64;
    } else {
        v26 = (v11.wrapping_add(40_i64));
        v27 = (v11.wrapping_sub(8_i64));
        v28 = 0_i64;
        v29 = 0_i64;
        v30 = 0_i64;
        v31 = (0_i64 as i128);
        // *(int64_t *)v26 = v30;
        v32 = ((v31 as i64) as i128);
        v33 = v30;
        if (v30 != 2_i64) {
            v42 = 0_i64;
            v43 = 0_i64;
            // *v27 = 4;
            if (0_i64 == 0_i64) {
                // *v27 = 10;
                v44 = 0_i64;
                v45 = (0_i64 as i128);
                v32 = ((v45 as i64) as i128);
                v33 = 10_i64;
                if (v44 == 0_i64) {
                    // *v27 = 3;
                    v35 = 0_i64;
                    v36 = (0_i64 as i128);
                    v32 = ((v36 as i64) as i128);
                    v33 = 3_i64;
                    if (v35 == 0_i64) {
                        // *v27 = 16;
                        v37 = 0_i64;
                        v38 = (0_i64 as i128);
                        v32 = ((v38 as i64) as i128);
                        v33 = 16_i64;
                        if (v37 != 0_i64) {
                            v39 = 0_i64;
                            v40 = 0_i64;
                            // *v27 = 1;
                            // function_f181c0(*(int64_t *)(v11 + 56), v39 == 0 ? 1 : v39, v40);
                            if (0_i64 != 0_i64) {
                                v34 = (0_i64 as i128);
                            } else {
                                v34 = (0_i64 as i128);
                            }
                            v41 = (0_i64 as i128);
                            // function_1fa22b0(v41);
                            v32 = ((v41 as i64) as i128);
                            v33 = 16_i64;
                        }
                    }
                }
            } else {
                if (0_i64 != 0_i64) {
                    v32 = (0_i64 as i128);
                    v33 = 4_i64;
                } else {
                    v32 = (0_i64 as i128);
                    v33 = 4_i64;
                }
            }
        }
        v46 = v33;
        v47 = ((v32 as i64) as i128);
        // *(int64_t *)(*(int64_t *)(v11 + 8) + 8 * v28) = __asm_movsd_93(v47);
        v48 = (v28.wrapping_add(1_i64));
        v49 = (v29.wrapping_add(744_i64));
        v28 = v48;
        while (v13 != v48) {
            v29 = v49;
            v30 = 0_i64;
            v31 = (0_i64 as i128);
            // *(int64_t *)v26 = v30;
            v32 = ((v31 as i64) as i128);
            v33 = v30;
            if (v30 != 2_i64) {
                v42 = 0_i64;
                v43 = 0_i64;
                // *v27 = 4;
                if (0_i64 == 0_i64) {
                    // *v27 = 10;
                    v44 = 0_i64;
                    v45 = (0_i64 as i128);
                    v32 = ((v45 as i64) as i128);
                    v33 = 10_i64;
                    if (v44 == 0_i64) {
                        // *v27 = 3;
                        v35 = 0_i64;
                        v36 = (0_i64 as i128);
                        v32 = ((v36 as i64) as i128);
                        v33 = 3_i64;
                        if (v35 == 0_i64) {
                            // *v27 = 16;
                            v37 = 0_i64;
                            v38 = (0_i64 as i128);
                            v32 = ((v38 as i64) as i128);
                            v33 = 16_i64;
                            if (v37 != 0_i64) {
                                v39 = 0_i64;
                                v40 = 0_i64;
                                // *v27 = 1;
                                // function_f181c0(*(int64_t *)(v11 + 56), v39 == 0 ? 1 : v39, v40);
                                if (0_i64 != 0_i64) {
                                    v34 = (0_i64 as i128);
                                } else {
                                    v34 = (0_i64 as i128);
                                }
                                v41 = (0_i64 as i128);
                                // function_1fa22b0(v41);
                                v32 = ((v41 as i64) as i128);
                                v33 = 16_i64;
                            }
                        }
                    }
                } else {
                    if (0_i64 != 0_i64) {
                        v32 = (0_i64 as i128);
                        v33 = 4_i64;
                    } else {
                        v32 = (0_i64 as i128);
                        v33 = 4_i64;
                    }
                }
            }
            v46 = v33;
            v47 = ((v32 as i64) as i128);
            // *(int64_t *)(*(int64_t *)(v11 + 8) + 8 * v28) = __asm_movsd_93(v47);
            v48 = (v28.wrapping_add(1_i64));
            v49 = (v29.wrapping_add(744_i64));
            v28 = v48;
        }
        v50 = 0_i64;
        v51 = (v11.wrapping_add(80_i64));
        v52 = 0_i64;
        v20 = v52;
        v21 = v51;
        v22 = 0_i64;
        v24 = ((v47 as i64) as i128);
        v23 = v46;
        if (v50 != 0_i64) {
            v53 = (0_i64 as i128);
            v54 = (0_i64 as i128);
            v55 = 0_i64;
            v56 = (0_i64 as i128);
            v57 = (0_i64 as i128);
            v58 = (0_i64 as i128);
            v59 = (0_i64 as i128);
            v60 = (0_i64 as i128);
            v61 = (0_i64 as i128);
            v62 = (v55.wrapping_add(1_i64));
            v63 = (0_i64 as i128);
            v55 = v62;
            while (v50 != v62) {
                v56 = (0_i64 as i128);
                v57 = (0_i64 as i128);
                v58 = (0_i64 as i128);
                v59 = (0_i64 as i128);
                v60 = (0_i64 as i128);
                v61 = (0_i64 as i128);
                v62 = (v55.wrapping_add(1_i64));
                v63 = (0_i64 as i128);
                v55 = v62;
            }
            // __asm_ucomisd_96(__asm_movsd(0x3ff0000000000000), v61);
            v20 = v52;
            v21 = v51;
            v22 = v50;
            v24 = ((v61 as i64) as i128);
            v23 = v46;
            if (v50 <= v62) {
                // __asm_cvttsd2si(v61);
                // __asm_ucomisd(v61, 0x43dfffffffffffff);
                // __asm_ucomisd_96(v61, v61);
                // *v27 = 1;
                // *(int64_t *)(v11 + 64) = 1;
                v20 = v52;
                v21 = v51;
                v22 = v50;
                v24 = ((v61 as i64) as i128);
                v23 = 1_i64;
            }
        }
    }
    v64 = (v11.wrapping_add(640_i64));
    v65 = v64;
    result = 0_i64;
    v66 = 0_i64;
    v67 = v66;
    v68 = 0_i64;
    // *v67 = v68;
    if (v68 == 0_i64) {
        return result;
    }
    v69 = (v11.wrapping_add(56_i64));
    // *v69 = result;
    v70 = (v11.wrapping_add(8_i64));
    // *v70 = *(int64_t *)(v20 + 16);
    v71 = (v11.wrapping_add(152_i64));
    v72 = 0_i64;
    // function_cd54fd(v71, (int64_t *)*(int64_t *)(v11 + 88), v72, v23);
    v73 = 0_i64;
    v74 = 0_i64;
    v75 = (v11.wrapping_sub(8_i64));
    // *v75 = 8;
    v76 = 0_i64;
    v77 = (v11.wrapping_add(48_i64));
    // *v77 = v22;
    if (v76 == 0_i64) {
        // *v75 = -1;
        v78 = -1_i64;
    } else {
        v79 = 0_i64;
        // *v75 = 11;
        v80 = (0_i64 as u64);
        v78 = ((({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (v80 as i64).wrapping_rem(_d) } }).wrapping_sub(1_i64)) | 6_i64);
    }
    v81 = (v11.wrapping_add(40_i64));
    // *v81 = v78;
    v82 = (v11.wrapping_add(496_i64));
    // *v75 = 52;
    v83 = (v11.wrapping_add(32_i64));
    v84 = 0_i64;
    // function_13144b0(v82, v84, (int64_t *)".store-ticket-exchange.store-ticket-exchange--centerfrvr-new-store-screenrun-out--small--victory--...
    // function_13120b0(v82, v84);
    // *(char *)(v11 + 556) = 1;
    v85 = (0_i64 as u32);
    v86 = 0_i64;
    // *v83 = v86;
    // function_130e130(v86, (int64_t)v85, (int64_t)".store-ticket-exchange.store-ticket-exchange--centerfrvr-new-store-screenrun-out--small--vi...
    v87 = (v11.wrapping_add(176_i64));
    // *(char *)(v11 + 199) = -2;
    // *v75 = 24;
    v88 = 0_i64;
    // *v75 = 1;
    // *(int64_t *)v88 = 1;
    // *(int64_t *)(v88 + 8) = 1;
    // *(int64_t *)(v88 + 16) = __asm_movsd_93(__asm_movsd(*(int64_t *)(v11 + 112)));
    // *v75 = 56;
    v89 = 0_i64;
    // *(int64_t *)v89 = 1;
    // *(int64_t *)(v89 + 8) = 1;
    // __asm_movups_92(*(int128_t *)(v89 + 16), __asm_movups(*(int128_t *)v71));
    // *(int64_t *)(v89 + 32) = *(int64_t *)(v11 + 168);
    // *(int64_t *)(v89 + 40) = v66;
    // *(int64_t *)(v89 + 48) = *v70;
    v90 = (v11.wrapping_add(656_i64));
    // *v90 = 1;
    // *(int64_t *)(v11 + 664) = *(int64_t *)(v11 + 64);
    v91 = (v11.wrapping_add(72_i64));
    // *(int64_t *)(v11 + 672) = *v91;
    // *(int64_t *)(v11 + 680) = v88;
    // *(int64_t *)(v11 + 688) = (int64_t)&g463;
    // *v65 = v89;
    // *(int64_t *)(v11 + 648) = (int64_t)&g464;
    v92 = 0_i64;
    // function_131f7b0(v92, v87, v64);
    v93 = 0_i64;
    v94 = 0_i64;
    // *v75 = 39;
    v95 = 0_i64;
    // function_cf98d3(v92, v95, !((v93 == 0 | v94 == 0)) ? v94 : 39, 1, 0);
    v96 = (v11.wrapping_add(568_i64));
    // *v75 = 31;
    // function_13144b0(v96, v92, &g274, 31);
    // function_13120b0(v96, v92);
    // *(char *)(v11 + 628) = 1;
    v97 = 0_i64;
    v98 = 0_i64;
    // function_130e130(v98, v97, (int64_t)&g274, 31);
    // *v70 = __asm_movsd_93(__asm_cvtsi2sd(*v91));
    v99 = (v11.wrapping_add(24_i64));
    if (v15 == 0_i64) {
        v100 = (v11.wrapping_add(16_i64));
    } else {
        v101 = (v11.wrapping_add(312_i64));
        v102 = (v11.wrapping_add(16_i64));
        v103 = (v11.wrapping_add(288_i64));
        v104 = (v11.wrapping_add(296_i64));
        v105 = (v11.wrapping_add(192_i64));
        v106 = v15;
        v107 = 31_i64;
        v108 = 0_i64;
        v109 = 0_i64;
        v110 = (0_i64 as u32);
        if ((v110 as i64) != 2_i64) {
            // function_d9cf32(v87, v109);
            v114 = 0_i64;
            // function_30da80(v64, *(int64_t *)(v109 - 408), v114, v107);
            // function_cf5237(*(int64_t *)v101, *(int64_t *)(v11 + 320));
            // *(int64_t *)(v11 + 328) = *v90;
            // __asm_movups_92(*(int128_t *)v101, __asm_movups(*(int128_t *)v64));
            // *(int64_t *)v87 = 1;
            // *(int64_t *)(v11 + 184) = __asm_movsd_93(__asm_movsd(*v70));
            v115 = 0_i64;
            // __asm_ucomisd(__asm_movsd(0x3ff0000000000000), *(int64_t *)v115);
            v111 = (1_i64 as i8);
            if ((v110 as i64) < 3_i64) {
                v116 = 0_i64;
                // __asm_ucomisd(__asm_movsd(*v70), *(int64_t *)v116);
                v111 = (0_i64 as i8);
            }
            // *(char *)(v11 + 488) = v111;
            v117 = 0_i64;
            // function_3f795d(*v103, v117);
            // *v103 = 0;
            // *v104 = 1;
            // *(int64_t *)(v11 + 304) = 0;
            // function_d9c172(v105, v117);
            // *(int64_t *)v105 = *v81;
            // *(char *)(v11 + 200) = 55;
            // __asm_rep_movsb_memcpy((char *)v64, (char *)v87, 320);
            v118 = 0_i64;
            // function_d9cfe8(v98, v118, v64, 0);
            v112 = 0_i64;
            v113 = v118;
        } else {
            // function_1314560(v98, v97);
            v112 = v107;
            v113 = v97;
        }
        // v106 -= 744;
        v119 = (v109.wrapping_add(744_i64));
        v120 = v113;
        v121 = (v108.wrapping_add(1_i64));
        v100 = v102;
        while (v106 != 0_i64) {
            v107 = v112;
            v108 = v121;
            v109 = v119;
            v110 = (0_i64 as u32);
            if ((v110 as i64) != 2_i64) {
                // function_d9cf32(v87, v109);
                v114 = 0_i64;
                // function_30da80(v64, *(int64_t *)(v109 - 408), v114, v107);
                // function_cf5237(*(int64_t *)v101, *(int64_t *)(v11 + 320));
                // *(int64_t *)(v11 + 328) = *v90;
                // __asm_movups_92(*(int128_t *)v101, __asm_movups(*(int128_t *)v64));
                // *(int64_t *)v87 = 1;
                // *(int64_t *)(v11 + 184) = __asm_movsd_93(__asm_movsd(*v70));
                v115 = 0_i64;
                // __asm_ucomisd(__asm_movsd(0x3ff0000000000000), *(int64_t *)v115);
                v111 = (1_i64 as i8);
                if ((v110 as i64) < 3_i64) {
                    v116 = 0_i64;
                    // __asm_ucomisd(__asm_movsd(*v70), *(int64_t *)v116);
                    v111 = (0_i64 as i8);
                }
                // *(char *)(v11 + 488) = v111;
                v117 = 0_i64;
                // function_3f795d(*v103, v117);
                // *v103 = 0;
                // *v104 = 1;
                // *(int64_t *)(v11 + 304) = 0;
                // function_d9c172(v105, v117);
                // *(int64_t *)v105 = *v81;
                // *(char *)(v11 + 200) = 55;
                // __asm_rep_movsb_memcpy((char *)v64, (char *)v87, 320);
                v118 = 0_i64;
                // function_d9cfe8(v98, v118, v64, 0);
                v112 = 0_i64;
                v113 = v118;
            } else {
                // function_1314560(v98, v120);
                v112 = v107;
                v113 = v120;
            }
            // v106 -= 744;
            v119 = (v109.wrapping_add(744_i64));
            v120 = v113;
            v121 = (v108.wrapping_add(1_i64));
            v100 = v102;
        }
    }
    // function_13130d0(v98);
    // function_cf3407(v96);
    // function_13130d0(*v83);
    // function_cf3407(v82);
    // function_eab610(*v69, *v100);
    // *v75 = -1;
    v122 = 0_i64;
    v123 = 0_i64;
    v124 = -1_i64;
    v125 = v122;
    if (v123 == -1_i64) {
        // *v75 = 8;
        return 0_i64;
    }
    // function_d2e4c5(v125);
    // function_d008e2(v125 + 576);
    // v124++;
    // v125 += 744;
    while (v123 != v124) {
        // function_d2e4c5(v125);
        // function_d008e2(v125 + 576);
        // v124++;
        // v125 += 744;
    }
    // *v75 = 8;
    return 0_i64;
    0_i64
}
