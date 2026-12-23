// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-screens/src/social/end_screen/mod.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

pub mod brag;
pub mod lean;
pub mod match_details;
pub mod shareable;

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=retdec-exact | addr=0xd420e2 | size=662B | source=crates/kr-screens/src/social/end_screen/mod.rs:241
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d420e2(a1: i64, a2: i32, a3: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i128 = 0_i128;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i8 = 0_i8;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i8 = 0_i8;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: u64 = 0_u64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i128 = 0_i128;
    let mut v33: i128 = 0_i128;
    let mut v34: i128 = 0_i128;
    let mut v35: i128 = 0_i128;
    let mut v36: i128 = 0_i128;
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
    let mut v48: i128 = 0_i128;
    let mut v49: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v50: i64 = 0_i64;
    let mut v6: i128 = 0_i128;
    let mut v7: i8 = 0_i8;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v1 = (a2 as i64);
                // function_cedf24((int64_t *)&v2, v1 + (int64_t)&g525);
                v3 = (a3.wrapping_add(16_i64));
                v5 = 0_i64;
                v6 = (0_i64 as i128);
                v7 = (0_i64 as i8);
                v8 = a3;
                // *v8 = a3 - 1;
                v9 = 0_i64;
                // function_d184ef((int64_t)&v10, v1, v6);
                v11 = 0_i64;
                v13 = 0_i64;
                v14 = v13;
                v15 = v8;
                v16 = a3;
                v17 = (1_i64 as i8);
                _pc = if (v13 != 0_i64) { 1 } else { 15 };
            }
            1 => {
                v19 = v18;
                v20 = 0_i64;
                v21 = 0_i64;
                v22 = v20;
                _pc = if (v21 == 0_i64) { 2 } else { 6 };
            }
            2 => {
                v23 = 0_i64;
                v22 = v19;
                _pc = if (v23 != 0_i64) { 3 } else { 5 };
            }
            3 => {
                break 'cfg;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                // v14 -= 104;
                v18 = (v19.wrapping_add(104_i64));
                v24 = v22;
                v17 = (1_i64 as i8);
                _pc = 7;
            }
            7 => {
                _pc = if (v14 != 0_i64) { 8 } else { 14 };
            }
            8 => {
                v19 = v18;
                v20 = 0_i64;
                v21 = 0_i64;
                v22 = v20;
                _pc = if (v21 == 0_i64) { 9 } else { 13 };
            }
            9 => {
                v23 = 0_i64;
                v22 = v19;
                v24 = v19;
                v17 = (0_i64 as i8);
                _pc = if (v23 != 0_i64) { 10 } else { 12 };
            }
            10 => {
                _pc = 14;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                // v14 -= 104;
                v18 = (v19.wrapping_add(104_i64));
                v24 = v22;
                v17 = (1_i64 as i8);
                _pc = 7;
            }
            14 => {
                v16 = v24;
                v15 = v16;
                _pc = 15;
            }
            15 => {
                v25 = v15;
                v26 = 0_i64;
                // *(char *)(function_cf6d5f(v26, (char (**)[37])&g370) + 170) = v17;
                // *v25 = *v25 + 1;
                v27 = (0_i64 as u64);
                v28 = 0_i64;
                v29 = 0_i64;
                v30 = v29;
                v31 = 0_i64;
                // *v30 = v31;
                result = v29;
                _pc = if (v31 == 0_i64) { 16 } else { 19 };
            }
            16 => {
                _pc = 17;
            }
            17 => {
                return result;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                v32 = (0_i64 as i128);
                v33 = (0_i64 as i128);
                v34 = (0_i64 as i128);
                v35 = (0_i64 as i128);
                _pc = if ((v17 as i64) == 0_i64) { 20 } else { 21 };
            }
            20 => {
                v35 = (0_i64 as i128);
                _pc = 21;
            }
            21 => {
                v36 = ((v35 as i64) as i128);
                _pc = if ((v7 as i64) == 0_i64) { 22 } else { 23 };
            }
            22 => {
                v36 = (0_i64 as i128);
                _pc = 23;
            }
            23 => {
                v37 = 0_i64;
                // *v25 = *v25 - 1;
                v38 = 0_i64;
                v39 = 0_i64;
                v40 = 0_i64;
                // *(int64_t *)v40 = __asm_movsd(__asm_movsd_92(v37));
                // *(int64_t *)(v40 + 8) = v29;
                // *(int64_t *)(v40 + 16) = v38;
                v41 = 0_i64;
                // *(char *)(v40 + 24) = (char)v27;
                // *(char *)(v40 + 25) = 0;
                // function_ceab3e(v39, v40, &g325, v41);
                // *(char *)(a1 + (int64_t)&g18) = 1;
                v42 = v13;
                _pc = if (v13 == 0_i64) { 24 } else { 26 };
            }
            24 => {
                // function_d18677(&v10);
                return 0_i64;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                v44 = v43;
                _pc = if ((v7 as i64) != 0_i64) { 27 } else { 35 };
            }
            27 => {
                result = 0_i64;
                _pc = if (result != 0_i64) { 28 } else { 34 };
            }
            28 => {
                v45 = (a3.wrapping_add(8_i64));
                v46 = 0_i64;
                // *v45 = v46;
                _pc = if (v46 == 0_i64) { 29 } else { 31 };
            }
            29 => {
                return result;
            }
            30 => {
                _pc = 33;
            }
            31 => {
                v47 = 0_i64;
                // *v47 = *v47 + 1;
                v48 = (0_i64 as i128);
                v49 = 0_i64;
                v50 = 0_i64;
                // *(int64_t *)v50 = 1;
                // *(int64_t *)(v50 + 8) = 1;
                // *(int64_t *)(v50 + 16) = a3;
                // __asm_movsd(__asm_movsd_92(v49));
                // function_cf3997(a1 + (int64_t)&g15);
                _pc = 48;
            }
            32 => {
                _pc = 33;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                // v42 -= 104;
                v43 = (v44.wrapping_add(104_i64));
                _pc = 36;
            }
            36 => {
                _pc = if (v42 != 0_i64) { 37 } else { 47 };
            }
            37 => {
                v44 = v43;
                _pc = if ((v7 as i64) != 0_i64) { 38 } else { 46 };
            }
            38 => {
                result = 0_i64;
                _pc = if (result != 0_i64) { 39 } else { 45 };
            }
            39 => {
                v45 = (a3.wrapping_add(8_i64));
                v46 = 0_i64;
                // *v45 = v46;
                _pc = if (v46 == 0_i64) { 40 } else { 42 };
            }
            40 => {
                return result;
            }
            41 => {
                _pc = 44;
            }
            42 => {
                v47 = 0_i64;
                // *v47 = *v47 + 1;
                v48 = (0_i64 as i128);
                v49 = 0_i64;
                v50 = 0_i64;
                // *(int64_t *)v50 = 1;
                // *(int64_t *)(v50 + 8) = 1;
                // *(int64_t *)(v50 + 16) = a3;
                // __asm_movsd(__asm_movsd_92(v49));
                // function_cf3997(a1 + (int64_t)&g15);
                _pc = 48;
            }
            43 => {
                _pc = 44;
            }
            44 => {
                _pc = 45;
            }
            45 => {
                _pc = 46;
            }
            46 => {
                // v42 -= 104;
                v43 = (v44.wrapping_add(104_i64));
                _pc = 36;
            }
            47 => {
                _pc = 48;
            }
            48 => {
                // function_d18677(&v10);
                return 0_i64;
            }
            49 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=retdec-exact | addr=0xd54953 | size=664B | source=crates/kr-screens/src/social/end_screen/mod.rs:241
// attributed_module=kr_screens::social::end_screen | attr_crate=kr-screens | attr_source=crates/kr-screens/src/social/end_screen/mod.rs:241 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d54953(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i8 = 0_i8;
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i8 = 0_i8;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: u64 = 0_u64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i128 = 0_i128;
    let mut v32: i128 = 0_i128;
    let mut v33: i128 = 0_i128;
    let mut v34: i128 = 0_i128;
    let mut v35: i128 = 0_i128;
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
    let mut v47: i128 = 0_i128;
    let mut v48: i64 = 0_i64;
    let mut v49: i64 = 0_i64;
    let mut v5: i128 = 0_i128;
    let mut v6: i8 = 0_i8;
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
                // function_cedf24((int64_t *)&v1, a2 + (int64_t)&g525);
                v2 = (a3.wrapping_add(16_i64));
                v4 = 0_i64;
                v5 = (0_i64 as i128);
                v6 = (0_i64 as i8);
                v7 = a3;
                // *v7 = a3 - 1;
                v8 = 0_i64;
                // function_d184ef((int64_t)&v9, a2, v5);
                v10 = 0_i64;
                v12 = 0_i64;
                v13 = v12;
                v14 = v7;
                v15 = a3;
                v16 = (1_i64 as i8);
                _pc = if (v12 != 0_i64) { 1 } else { 15 };
            }
            1 => {
                v18 = v17;
                v19 = 0_i64;
                v20 = 0_i64;
                v21 = v19;
                _pc = if (v20 == 0_i64) { 2 } else { 6 };
            }
            2 => {
                v22 = 0_i64;
                v21 = v18;
                _pc = if (v22 != 0_i64) { 3 } else { 5 };
            }
            3 => {
                break 'cfg;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                // v13 -= 104;
                v17 = (v18.wrapping_add(104_i64));
                v23 = v21;
                v16 = (1_i64 as i8);
                _pc = 7;
            }
            7 => {
                _pc = if (v13 != 0_i64) { 8 } else { 14 };
            }
            8 => {
                v18 = v17;
                v19 = 0_i64;
                v20 = 0_i64;
                v21 = v19;
                _pc = if (v20 == 0_i64) { 9 } else { 13 };
            }
            9 => {
                v22 = 0_i64;
                v21 = v18;
                v23 = v18;
                v16 = (0_i64 as i8);
                _pc = if (v22 != 0_i64) { 10 } else { 12 };
            }
            10 => {
                _pc = 14;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                // v13 -= 104;
                v17 = (v18.wrapping_add(104_i64));
                v23 = v21;
                v16 = (1_i64 as i8);
                _pc = 7;
            }
            14 => {
                v15 = v23;
                v14 = v15;
                _pc = 15;
            }
            15 => {
                v24 = v14;
                v25 = 0_i64;
                // *(char *)(function_cf6d5f(v25, (char (**)[37])&g370) + 170) = v16;
                // *v24 = *v24 + 1;
                v26 = (0_i64 as u64);
                v27 = 0_i64;
                v28 = 0_i64;
                v29 = v28;
                v30 = 0_i64;
                // *v29 = v30;
                result = v28;
                _pc = if (v30 == 0_i64) { 16 } else { 19 };
            }
            16 => {
                _pc = 17;
            }
            17 => {
                return result;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                v31 = (0_i64 as i128);
                v32 = (0_i64 as i128);
                v33 = (0_i64 as i128);
                v34 = (0_i64 as i128);
                _pc = if ((v16 as i64) == 0_i64) { 20 } else { 21 };
            }
            20 => {
                v34 = (0_i64 as i128);
                _pc = 21;
            }
            21 => {
                v35 = ((v34 as i64) as i128);
                _pc = if ((v6 as i64) == 0_i64) { 22 } else { 23 };
            }
            22 => {
                v35 = (0_i64 as i128);
                _pc = 23;
            }
            23 => {
                v36 = 0_i64;
                // *v24 = *v24 - 1;
                v37 = 0_i64;
                v38 = 0_i64;
                v39 = 0_i64;
                // *(int64_t *)v39 = __asm_movsd(__asm_movsd_92(v36));
                // *(int64_t *)(v39 + 8) = v28;
                // *(int64_t *)(v39 + 16) = v37;
                v40 = 0_i64;
                // *(char *)(v39 + 24) = (char)v26;
                // *(char *)(v39 + 25) = 1;
                // function_ceab3e(v38, v39, &g324, v40);
                // *(char *)(a1 + (int64_t)&g18) = 1;
                v41 = v12;
                _pc = if (v12 == 0_i64) { 24 } else { 26 };
            }
            24 => {
                // function_d18677(&v9);
                return 0_i64;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                v43 = v42;
                _pc = if ((v6 as i64) != 0_i64) { 27 } else { 35 };
            }
            27 => {
                result = 0_i64;
                _pc = if (result != 0_i64) { 28 } else { 34 };
            }
            28 => {
                v44 = (a3.wrapping_add(8_i64));
                v45 = 0_i64;
                // *v44 = v45;
                _pc = if (v45 == 0_i64) { 29 } else { 31 };
            }
            29 => {
                return result;
            }
            30 => {
                _pc = 33;
            }
            31 => {
                v46 = 0_i64;
                // *v46 = *v46 + 1;
                v47 = (0_i64 as i128);
                v48 = 0_i64;
                v49 = 0_i64;
                // *(int64_t *)v49 = 1;
                // *(int64_t *)(v49 + 8) = 1;
                // *(int64_t *)(v49 + 16) = a3;
                // __asm_movsd(__asm_movsd_92(v48));
                // function_cf3997(a1 + (int64_t)&g15);
                _pc = 48;
            }
            32 => {
                _pc = 33;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                // v41 -= 104;
                v42 = (v43.wrapping_add(104_i64));
                _pc = 36;
            }
            36 => {
                _pc = if (v41 != 0_i64) { 37 } else { 47 };
            }
            37 => {
                v43 = v42;
                _pc = if ((v6 as i64) != 0_i64) { 38 } else { 46 };
            }
            38 => {
                result = 0_i64;
                _pc = if (result != 0_i64) { 39 } else { 45 };
            }
            39 => {
                v44 = (a3.wrapping_add(8_i64));
                v45 = 0_i64;
                // *v44 = v45;
                _pc = if (v45 == 0_i64) { 40 } else { 42 };
            }
            40 => {
                return result;
            }
            41 => {
                _pc = 44;
            }
            42 => {
                v46 = 0_i64;
                // *v46 = *v46 + 1;
                v47 = (0_i64 as i128);
                v48 = 0_i64;
                v49 = 0_i64;
                // *(int64_t *)v49 = 1;
                // *(int64_t *)(v49 + 8) = 1;
                // *(int64_t *)(v49 + 16) = a3;
                // __asm_movsd(__asm_movsd_92(v48));
                // function_cf3997(a1 + (int64_t)&g15);
                _pc = 48;
            }
            43 => {
                _pc = 44;
            }
            44 => {
                _pc = 45;
            }
            45 => {
                _pc = 46;
            }
            46 => {
                // v41 -= 104;
                v42 = (v43.wrapping_add(104_i64));
                _pc = 36;
            }
            47 => {
                _pc = 48;
            }
            48 => {
                // function_d18677(&v9);
                return 0_i64;
            }
            49 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=retdec-exact | addr=0xd183c2 | size=301B | source=crates/kr-screens/src/social/end_screen/mod.rs:301
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d183c2(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut v1: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i8 = 0_i8;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i8 = 0_i8;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i128 = 0_i128;
    let mut v9: i64 = 0_i64;
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v1 = 0_i64;
                v2 = 0_i64;
                v3 = 0_i64;
                _pc = if (v3 == 0_i64) { 1 } else { 3 };
            }
            1 => {
                return 0_i64;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v4 = v3;
                // function_cedf24((int64_t *)&v5, v2 + (int64_t)&g389);
                v6 = (v3.wrapping_add(16_i64));
                v7 = 0_i64;
                v8 = (0_i64 as i128);
                v9 = a3;
                // *v9 = a3 - 1;
                // function_d184ef(&v10, v2, v8);
                v12 = 0_i64;
                v13 = v9;
                v14 = (0_i64 as i8);
                _pc = if (v12 != 0_i64) { 4 } else { 18 };
            }
            4 => {
                v15 = 0_i64;
                v16 = v12;
                v18 = v17;
                v19 = a3;
                _pc = if (0_i64 != 0_i64) { 5 } else { 9 };
            }
            5 => {
                v21 = 0_i64;
                v19 = v18;
                _pc = if (v21 != 0_i64) { 6 } else { 8 };
            }
            6 => {
                break 'cfg;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                v22 = v19;
                // v16 -= 104;
                v17 = (v18.wrapping_add(104_i64));
                v14 = (0_i64 as i8);
                v23 = v22;
                _pc = 10;
            }
            10 => {
                _pc = if (v16 != 0_i64) { 11 } else { 17 };
            }
            11 => {
                v18 = v17;
                v19 = v22;
                _pc = if (0_i64 != 0_i64) { 12 } else { 16 };
            }
            12 => {
                v21 = 0_i64;
                v19 = v18;
                v14 = (1_i64 as i8);
                v23 = v18;
                _pc = if (v21 != 0_i64) { 13 } else { 15 };
            }
            13 => {
                _pc = 17;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                v22 = v19;
                // v16 -= 104;
                v17 = (v18.wrapping_add(104_i64));
                v14 = (0_i64 as i8);
                v23 = v22;
                _pc = 10;
            }
            17 => {
                v13 = v23;
                _pc = 18;
            }
            18 => {
                v24 = v13;
                // *(char *)(function_cf6d5f(v6, (char (**)[40])&g134) + 169) = v14;
                // *v24 = *v24 + 1;
                // __writefsbyte(-1912, 1);
                // function_d18677(&v10);
                // function_cd7806((int64_t *)&v5);
                // function_cff5f4(&v4);
                return 0_i64;
            }
            19 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=retdec-exact | addr=0xd188d7 | size=301B | source=crates/kr-screens/src/social/end_screen/mod.rs:301
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d188d7(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut v1: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i8 = 0_i8;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i8 = 0_i8;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i128 = 0_i128;
    let mut v9: i64 = 0_i64;
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v1 = 0_i64;
                v2 = 0_i64;
                v3 = 0_i64;
                _pc = if (v3 == 0_i64) { 1 } else { 3 };
            }
            1 => {
                return 0_i64;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v4 = v3;
                // function_cedf24((int64_t *)&v5, v2 + (int64_t)&g389);
                v6 = (v3.wrapping_add(16_i64));
                v7 = 0_i64;
                v8 = (0_i64 as i128);
                v9 = a3;
                // *v9 = a3 - 1;
                // function_d184ef(&v10, v2, v8);
                v12 = 0_i64;
                v13 = v9;
                v14 = (0_i64 as i8);
                _pc = if (v12 != 0_i64) { 4 } else { 18 };
            }
            4 => {
                v15 = 0_i64;
                v16 = v12;
                v18 = v17;
                v19 = a3;
                _pc = if (0_i64 != 0_i64) { 5 } else { 9 };
            }
            5 => {
                v21 = 0_i64;
                v19 = v18;
                _pc = if (v21 != 0_i64) { 6 } else { 8 };
            }
            6 => {
                break 'cfg;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                v22 = v19;
                // v16 -= 104;
                v17 = (v18.wrapping_add(104_i64));
                v14 = (0_i64 as i8);
                v23 = v22;
                _pc = 10;
            }
            10 => {
                _pc = if (v16 != 0_i64) { 11 } else { 17 };
            }
            11 => {
                v18 = v17;
                v19 = v22;
                _pc = if (0_i64 != 0_i64) { 12 } else { 16 };
            }
            12 => {
                v21 = 0_i64;
                v19 = v18;
                v14 = (1_i64 as i8);
                v23 = v18;
                _pc = if (v21 != 0_i64) { 13 } else { 15 };
            }
            13 => {
                _pc = 17;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                v22 = v19;
                // v16 -= 104;
                v17 = (v18.wrapping_add(104_i64));
                v14 = (0_i64 as i8);
                v23 = v22;
                _pc = 10;
            }
            17 => {
                v13 = v23;
                _pc = 18;
            }
            18 => {
                v24 = v13;
                // *(char *)(function_cf6d5f(v6, (char (**)[40])&g134) + 169) = v14;
                // *v24 = *v24 + 1;
                // __writefsbyte(-1912, 1);
                // function_d18677(&v10);
                // function_cd7806((int64_t *)&v5);
                // function_cff9c2(&v4);
                return 0_i64;
            }
            19 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=native-exact | addr=0xd18af5 | size=701B | source=crates/kr-screens/src/social/end_screen/mod.rs:320 | panic_locs=1
pub fn sub_d18af5() {
    todo!()
}

// evidence=retdec-exact | addr=0xd561cb | size=701B | source=crates/kr-screens/src/social/end_screen/mod.rs:320
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d561cb(a1: i64, a2: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i8 = 0_i8;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: u64 = 0_u64;
    let mut v29: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i128 = 0_i128;
    let mut v7: i64 = 0_i64;
    let mut v8: i128 = 0_i128;
    let mut v9: i128 = 0_i128;
    v1 = 0_i64;
    // unsigned char v2 = *(char *)(a1 + 16);
    v3 = 0_i64;
    v5 = 0_i64;
    v7 = 0_i64;
    // function_cec460(v7, (int64_t *)"Claim Rewardsuccessrewarded_referral_refereerewarded_referral_claim_referee_popup", 12);
    // *(int64_t *)v5 = (int64_t)&g72;
    // *(int64_t *)(v5 + 8) = 10;
    v8 = (0_i64 as i128);
    // __asm_movups_97(*(int128_t *)(v5 + 32), __asm_movups(v9));
    // __asm_movups_97(*(int128_t *)(v5 + 16), v8);
    v10 = 1_i64;
    // function_cebaa3((int64_t *)&v6, &v10);
    v11 = 0_i64;
    v12 = 0_i64;
    // function_ef8e70(v11, v12, &g73, 22, (int64_t *)&v6);
    v13 = 0_i64;
    if (v13 == 0_i64) {
        return 0_i64;
    }
    v14 = v13;
    v15 = 0_i64;
    v16 = 0_i64;
    // g73 = 0x657263735f646e64;
    // function_cedf24((int64_t *)&v17, v3 + (int64_t)&g525);
    // function_d184ef(v7, v3, __asm_movsd_92(v16));
    v19 = v18;
    v20 = 0_i64;
    v21 = (v20.wrapping_add(v19));
    v22 = v19;
    if (v20 != 0_i64) {
        v23 = 0_i64;
        // __asm_rep_movsb_memcpy((char *)&v9, (char *)(v23 + v19), 104);
        v6 = (v19 as i128);
        v24 = 0_i64;
        if (0_i64 == 0_i64) {
            // function_cfe388(&v9);
            v25 = v19;
        } else {
            // __asm_rep_movsb_memcpy((char *)v19, (char *)&v9, 104);
            v25 = (v19.wrapping_add(104_i64));
        }
        v26 = v25;
        // v23 += 104;
        v21 = 0_i64;
        v22 = v26;
        while (v20 != v23) {
            v27 = v26;
            // __asm_rep_movsb_memcpy((char *)&v9, (char *)(v23 + v19), 104);
            v6 = (v19 as i128);
            v24 = 0_i64;
            if (0_i64 == 0_i64) {
                // function_cfe388(&v9);
                v25 = v27;
            } else {
                // __asm_rep_movsb_memcpy((char *)v27, (char *)&v9, 104);
                v25 = (v27.wrapping_add(104_i64));
            }
            v26 = v25;
            // v23 += 104;
            v21 = 0_i64;
            v22 = v26;
        }
    }
    v28 = ((v22.wrapping_sub(v19)) as u64);
    // function_d18e18(&v10);
    v6 = (0_i64 as i128);
    v9 = (0_i64 as i128);
    v29 = 0_i64;
    v30 = (v13.wrapping_add(8_i64));
    v31 = 0_i64;
    // *v30 = v31;
    result = v29;
    if (v31 != 0_i64) {
        v32 = 0_i64;
        // *(int64_t *)v32 = v13;
        // *(int64_t *)(v32 + 8) = v1;
        // function_ef3ce0(v3, (int64_t *)&v6, v32, &g376, (int64_t)v2);
        // function_cd7806((int64_t *)&v17);
        v33 = 0_i64;
        // function_cff5f4(v33);
        result = 0_i64;
    }
    return result;
    0_i64
}

// evidence=native-exact | addr=0xd18db2 | size=102B | source=crates/kr-screens/src/social/end_screen/mod.rs:328 | panic_locs=1
pub fn sub_d18db2() {
    todo!()
}

// evidence=retdec-exact | addr=0xd5649a | size=102B | source=crates/kr-screens/src/social/end_screen/mod.rs:328
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d5649a(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut v1: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    v2 = 0_i64;
    v3 = 0_i64;
    if (v3 != 0_i64) {
        v4 = v3;
        v5 = 0_i64;
        // *(int16_t *)(v5 + 169) = 256;
        // *(char *)(v5 + 177) = 1;
        // *(int64_t *)a3 = a3 + 1;
        // function_cff5f4((int64_t)&v4);
    }
    // __writefsbyte(-1912, 1);
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xd4690c | size=258B | source=crates/kr-screens/src/social/end_screen/mod.rs:394
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d4690c(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i128 = 0_i128;
    let mut v10: i128 = 0_i128;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v2: i128 = 0_i128;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    v2 = ((v1 as i64) as i128);
    v3 = 0_i64;
    v5 = 0_i64;
    // *(int64_t *)v5 = 1;
    // *(int64_t *)(v5 + 8) = 1;
    // *(int64_t *)(v5 + 16) = v3;
    // *(char *)(v5 + 24) = *(char *)(a1 + 8);
    v6 = 0_i64;
    v7 = v5;
    v8 = 0_i64;
    // __asm_ucomisd_96(__asm_xorpd(v2, v2), *(int64_t *)(v8 + 112));
    if (0_i64 == 24_i64) {
        // *(int64_t *)a3 = a3 - 1;
        return 0_i64;
    }
    v10 = (0_i64 as i128);
    v11 = 0_i64;
    v12 = 0_i64;
    v13 = (a3.wrapping_sub(1_i64));
    // *(int64_t *)a3 = v13;
    // __asm_ucomisd(__asm_movsd_92(v11), v10);
    if (v13 == 0_i64) {
        return 0_i64;
    }
    v14 = 0_i64;
    // *(int64_t *)16 = v14;
    result = v12;
    if (v14 != 0_i64) {
        v15 = 0_i64;
        v16 = 0_i64;
        v17 = 0_i64;
        // *(int64_t *)v17 = 8;
        // *(int64_t *)(v17 + 8) = v15;
        // *(int64_t *)(v17 + 16) = v5;
        // *(int64_t *)(v17 + 24) = (int64_t)&g382;
        result = 0_i64;
        // *(char *)(v6 + (int64_t)&g18) = 1;
    }
    return result;
    0_i64
}

// evidence=retdec-exact | addr=0xd555e3 | size=272B | source=crates/kr-screens/src/social/end_screen/mod.rs:394
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d555e3(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut result2: i64 = 0_i64;
    let mut v1: i128 = 0_i128;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i128 = 0_i128;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i128 = 0_i128;
    let mut v20: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    v2 = ((v1 as i64) as i128);
    v3 = (a1.wrapping_add(8_i64));
    v4 = v3;
    v5 = 0_i64;
    // *v4 = v5;
    if (v5 == 0_i64) {
        return result;
    }
    v6 = 0_i64;
    v8 = 0_i64;
    // *(int64_t *)v8 = 1;
    // *(int64_t *)(v8 + 8) = 1;
    // *(int64_t *)(v8 + 16) = v6;
    // *(int64_t *)(v8 + 24) = a1;
    // *(char *)(v8 + 32) = *(char *)v3;
    v9 = 0_i64;
    v10 = v8;
    v11 = 0_i64;
    // __asm_ucomisd_96(__asm_xorpd(v2, v2), *(int64_t *)(v11 + 112));
    v12 = (0_i64 as i128);
    v13 = 0_i64;
    v14 = 0_i64;
    v15 = (a3.wrapping_sub(1_i64));
    // *(int64_t *)a3 = v15;
    // __asm_ucomisd(__asm_movsd_92(v13), v12);
    if (v15 == 0_i64) {
        return 0_i64;
    }
    v17 = 0_i64;
    // *v4 = v17;
    result2 = v14;
    if (v17 != 0_i64) {
        v18 = 0_i64;
        v19 = 0_i64;
        v20 = 0_i64;
        // *(int64_t *)v20 = a1;
        // *(int64_t *)(v20 + 8) = v18;
        // *(int64_t *)(v20 + 16) = v8;
        // *(int64_t *)(v20 + 24) = (int64_t)&g381;
        result2 = 0_i64;
        // *(char *)(v9 + (int64_t)&g18) = 1;
    }
    return result2;
    0_i64
}

// evidence=retdec-exact | addr=0xcff2e6 | size=782B | source=crates/kr-screens/src/social/end_screen/mod.rs:426
// attributed_module=kr_screens::social::end_screen | attr_crate=kr-screens | attr_source=crates/kr-screens/src/social/end_screen/mod.rs:426 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_cff2e6(a1: i64, a2: i64, a3: u64, a4: i64) -> i64 {
    let mut v1: i32 = 0_i32;
    let mut v10: i128 = 0_i128;
    let mut v11: i128 = 0_i128;
    let mut v12: i128 = 0_i128;
    let mut v13: i128 = 0_i128;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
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
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i128 = 0_i128;
    let mut v6: i64 = 0_i64;
    let mut v7: i128 = 0_i128;
    let mut v8: i64 = 0_i64;
    let mut v9: i128 = 0_i128;
    v1 = (0_i64 as i32);
    if ((v1 as i64) != 0_i64) {
        // function_cfd355(a3, a4);
        return 0_i64;
    }
    v3 = 0_i64;
    v5 = (0_i64 as i128);
    // __asm_movaps(__asm_movups_97(*(int128_t *)(a1 + 16)));
    // __asm_movaps(v5);
    v6 = ((a3 as i64).wrapping_add(8_i64));
    v7 = (0_i64 as i128);
    v8 = ((a3 as i64).wrapping_add(24_i64));
    v9 = (0_i64 as i128);
    if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (a3 as i64).wrapping_rem(_d) } }) == 0_i64) {
        // __asm_movaps(v9);
        v2 = (0_i64 as i128);
        // function_efca63((int64_t *)&v13, (int64_t *)&v2);
        // function_cd6a26(v3);
    } else {
        v14 = 0_i64;
        v12 = (0_i64 as i128);
        if (v14 != -1_i64) {
            v16 = (0_i64 as i128);
            v17 = (0_i64 as i128);
            v2 = (0_i64 as i128);
            v18 = 0_i64;
            v19 = 0_i64;
            v20 = 0_i64;
            // function_cd54fd((int64_t *)&v11, v20, v19);
            // function_cd545e((int64_t *)&v2);
            v14 = a2;
            v13 = (1_i64 as i128);
            v12 = (0_i64 as i128);
            v10 = (0_i64 as i128);
            v21 = v19;
            v22 = a4;
            if (0_i64 != 0_i64) {
                v23 = 0_i64;
                v2 = (0_i64 as i128);
                // function_176e864(&g173, &v23, 1, (int64_t *)&v2);
                v21 = 1_i64;
                v22 = v3;
            }
            // function_f05b56(a2);
            // __writefsbyte(-1912, 1);
            // function_3f795d((int64_t)v10, v15, v21, v22);
            // function_cff601((int64_t)&v14 + 112);
            // free((int64_t *)a3);
            return 0_i64;
        }
    }
    v24 = (0_i64 as i128);
    v11 = ((v24 as i64) as i128);
    v14 = a2;
    v13 = (0_i64 as i128);
    v12 = ((v24 as i64) as i128);
    if (v15 == 0_i64) {
        // __writefsbyte(-1912, 1);
        v25 = 0_i64;
    } else {
        // function_efcb4f(a2, v15, v15, &g206, 9);
        v26 = 0_i64;
        // function_eec73d(v26, *(int64_t *)(a2 + (int64_t)&g91), 80);
        v27 = 0_i64;
        if (v27 != 0_i64) {
            v10 = (v27 as i128);
            // __asm_movdqu_114(__asm_movdqu(0));
            v2 = (a2 as i128);
            // function_cff5f4(&v10, a2, &v10);
            // __writefsbyte(-1912, 1);
            // function_cff601((int64_t)&v14 + 112);
            // free((int64_t *)a3);
            return 0_i64;
        }
        // __writefsbyte(-1912, 1);
        v25 = 0_i64;
    }
    v4 = v25;
    // function_cdea8a((int64_t *)v25);
    // function_cff601((int64_t)&v14 + 112);
    // free((int64_t *)a3);
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xcff6b4 | size=782B | source=crates/kr-screens/src/social/end_screen/mod.rs:426
// attributed_module=kr_screens::social::end_screen | attr_crate=kr-screens | attr_source=crates/kr-screens/src/social/end_screen/mod.rs:426 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_cff6b4(a1: i64, a2: i64, a3: u64, a4: i64) -> i64 {
    let mut v1: i32 = 0_i32;
    let mut v10: i128 = 0_i128;
    let mut v11: i128 = 0_i128;
    let mut v12: i128 = 0_i128;
    let mut v13: i128 = 0_i128;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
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
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i128 = 0_i128;
    let mut v6: i64 = 0_i64;
    let mut v7: i128 = 0_i128;
    let mut v8: i64 = 0_i64;
    let mut v9: i128 = 0_i128;
    v1 = (0_i64 as i32);
    if ((v1 as i64) != 0_i64) {
        // function_cfd355(a3, a4);
        return 0_i64;
    }
    v3 = 0_i64;
    v5 = (0_i64 as i128);
    // __asm_movaps(__asm_movups_97(*(int128_t *)(a1 + 16)));
    // __asm_movaps(v5);
    v6 = ((a3 as i64).wrapping_add(8_i64));
    v7 = (0_i64 as i128);
    v8 = ((a3 as i64).wrapping_add(24_i64));
    v9 = (0_i64 as i128);
    if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (a3 as i64).wrapping_rem(_d) } }) == 0_i64) {
        // __asm_movaps(v9);
        v2 = (0_i64 as i128);
        // function_efca63((int64_t *)&v13, (int64_t *)&v2);
        // function_cd6a26(v3);
    } else {
        v14 = 0_i64;
        v12 = (0_i64 as i128);
        if (v14 != -1_i64) {
            v16 = (0_i64 as i128);
            v17 = (0_i64 as i128);
            v2 = (0_i64 as i128);
            v18 = 0_i64;
            v19 = 0_i64;
            v20 = 0_i64;
            // function_cd54fd((int64_t *)&v11, v20, v19);
            // function_cd545e((int64_t *)&v2);
            v14 = a2;
            v13 = (1_i64 as i128);
            v12 = (0_i64 as i128);
            v10 = (0_i64 as i128);
            v21 = v19;
            v22 = a4;
            if (0_i64 != 0_i64) {
                v23 = 0_i64;
                v2 = (0_i64 as i128);
                // function_176e864(&g173, &v23, 1, (int64_t *)&v2);
                v21 = 1_i64;
                v22 = v3;
            }
            // function_f05b56(a2);
            // __writefsbyte(-1912, 1);
            // function_3f795d((int64_t)v10, v15, v21, v22);
            // function_cff601((int64_t)&v14 + 112);
            // free((int64_t *)a3);
            return 0_i64;
        }
    }
    v24 = (0_i64 as i128);
    v11 = ((v24 as i64) as i128);
    v14 = a2;
    v13 = (0_i64 as i128);
    v12 = ((v24 as i64) as i128);
    if (v15 == 0_i64) {
        // __writefsbyte(-1912, 1);
        v25 = 0_i64;
    } else {
        // function_efcb4f(a2, v15, v15, &g206, 9);
        v26 = 0_i64;
        // function_eec73d(v26, *(int64_t *)(a2 + (int64_t)&g91), 80);
        v27 = 0_i64;
        if (v27 != 0_i64) {
            v10 = (v27 as i128);
            // __asm_movdqu_114(__asm_movdqu(0));
            v2 = (a2 as i128);
            // function_cff9c2(&v10, a2, &v10);
            // __writefsbyte(-1912, 1);
            // function_cff601((int64_t)&v14 + 112);
            // free((int64_t *)a3);
            return 0_i64;
        }
        // __writefsbyte(-1912, 1);
        v25 = 0_i64;
    }
    v4 = v25;
    // function_cdea8a((int64_t *)v25);
    // function_cff601((int64_t)&v14 + 112);
    // free((int64_t *)a3);
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xd46d13 | size=1322B | source=crates/kr-screens/src/social/end_screen/mod.rs:438
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d46d13(a1: i64, a2: i64, a3: i64, a4: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i128 = 0_i128;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i128 = 0_i128;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i128 = 0_i128;
    let mut v29: i128 = 0_i128;
    let mut v3: i64 = 0_i64;
    let mut v30: i128 = 0_i128;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v4: i128 = 0_i128;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i8 = 0_i8;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    v2 = 0_i64;
    v3 = v2;
    if (0_i64 != 0_i64) {
        // function_cfd355(a3, a4);
        return 0_i64;
    }
    v4 = (0_i64 as i128);
    v5 = 0_i64;
    v6 = 0_i64;
    v7 = (0_i64 as i8);
    // *(char *)(a2 + (int64_t)&g12) = 0;
    if (a3 == -1_i64) {
        if ((v7 as i64) == 0_i64) {
            v8 = 0_i64;
            if (v8 != 0_i64) {
                v1 = (v8 as i128);
                // *(char *)(function_cf6d5f(v8 + 16, (char (**)[37])&g377) + 171) = 1;
                // *(int64_t *)-1 = 0;
                // function_cff9c2(&v1);
            }
            // __writefsbyte(-1912, 1);
            v9 = 0_i64;
            v10 = 0_i64;
            // *v9 = v10 + 1;
            v11 = 0_i64;
            // *(int64_t *)v11 = v6;
            v12 = (0_i64 as i128);
            // *(int128_t *)(v11 + 8) = (int128_t)__asm_movdqu_103(v12);
            // function_cea3ff(function_ee5a44(a2 + 840, v10, v11, &g320), v11);
            v13 = 0_i64;
            // function_b56ba0();
            v14 = 0_i64;
            v15 = 0_i64;
            while (v15 == 0_i64) {
                v15 = 1_i64;
            }
            // g460 = v15 + 1;
            v16 = v14;
            result = 0_i64;
            // *v16 = result + 1;
            if (0_i64 != 1_i64) {
                if (result < 0_i64) {
                    return result;
                }
                v18 = 0_i64;
                v19 = 0_i64;
                v20 = v19;
                // *v20 = 204;
                // *(int64_t *)(v19 + 8) = 0;
                // *(int64_t *)(v19 + 16) = (int64_t)&g433;
                // *(int64_t *)(v19 + 24) = 0;
                // *(int64_t *)(v19 + 32) = v14;
                // *(int64_t *)(v19 + 40) = v15;
                // *(int32_t *)(v19 + 48) = 0;
                // *(int64_t *)(v19 + 56) = v13;
                // *(int64_t *)(v19 + 64) = v11;
                // *(int64_t *)(v19 + 72) = (int64_t)"rewardstoretick_0scare_0cough_1cough_2ambient_1ambient_2ambient_3ambient_4ambient_5ambient_6ambient_7ambient_8land_0punch_0punch_1slide_0whizz_0whizz_1melee_equipscare_1CUSTOM_ASSETSTUMPGRASSg6-1-2g4-1-2g5-1-2g4-0-1g6-0-1g3-1-2g5-0-1g3-0-1g6-0-3g2-0-3g5-0-3g2-1-1g6-1-1g1-0-3g5-1-1g1-1-1g6-0-2g1-1-0g5-0-2g1-0-2g6-1-0g2-1-0g5-1-0g2-0-2g4-0-2g1-0-0g3-0-2g1-1-3g4-1-0g2-0-0g3-1-0g2-1-3g4-0-3g2-1-2g3-0-3g2-0-1g4-1-1g1-1-2g3-1-1g1-0-1g6-1-3g3-0-0g5-1-3g3-1-3g6-0-0g4-0-0g5-0-0g4-1-3weaponbox_0krummachine_0#74a4b9#dce8ed#97a0a8#f2f8fc#8d9aa0correctLightstoneMappingtoneMappingExposureoutputEncodingggcrystal_0EVENT";
                // *(int64_t *)(v19 + 80) = 6;
                // *(int64_t *)(v19 + 88) = (int64_t)"double_match_xpBUNDLE_POPUPCONTENT_DROP_POPUPcheer_1#frvrMenuMobile.popupTOURNAMENT_ANNOUNCEMENTTOURNAMENT_REWARDS_POPUPSEASONAL_EVENT_POPUPDISCORD_QUEST_POPUPCHATBOTsocial.tournament_mini_resultssocial.discord_quest_pinsocial.player_list_itemstart_controls_ftuesocial.bot_killedweapons/weapon_body/body_melee/melee_sprays/dyes/waist/waist_shoes/shoe_pets/pet_collectibles/collect_wrist/wrist_charms/charm_tickets/ticket_back/back_head/head_playercards/card_emoji/emoji_paints/paint_bpp_perlevelitems_claimedenddatestartdate.frvr-bp-rewards-tabUSD -NICPVTRREWjnkchall.completed.frvr-mission-card.frvr-bp-missions-tab__header.frvr-bp-missions-tab__missions-list.frvr-bp-rewards-tab__columnfrvr-bp-rewards-tab__column--locked.frvr-bp-rewards-tab__title.frvr-bp-rewards-tab__levelkr_screens::progression::battlepass./img/frvr-ui/junk-symbol.svg./img/frvr-ui/krunkies-symbol.png.item-selection__item-squareitem-selection__item-square--selecteditem.unlock.origin.spin.ticketsitem.unlock.origin.bundle.customization-screen__gradient-holdercustomization-screen__gradient-holder--item-selectionpreviewpreviewTextpreviewTextHtmlshowPlayershowChestshowWaistshowHatshowPetshowWristshowWepshowSecondaryshowMeleebeefUpViewershowcase_vieweraccount_progression_tabprogression_trackdye_selection_nodeshare_character_buttonopen_customizationopen_battlepassopen_inspect_playershow_reward_previewshareCharacterButton frvr-button--bluesettings.profile.tab.progression.track.preview.unclaimedsettings.profile.tab.progression.track.preview.claimedkr-viewer-capture";
                // *(int64_t *)(v19 + 96) = 15;
                // *(char *)(v19 + (int64_t)&g520) = (char)((int32_t)"double_match_xpBUNDLE_POPUPCONTENT_DROP_POPUPcheer_1#frvrMenuMobile.popupTOURNAMENT_ANNOUNCEMENTTOURNAMENT_REWARDS_POPUPSEASONAL_EVENT_POPUPDISCORD_QUEST_POPUPCHATBOTsocial.tournament_mini_resultssocial.discord_quest_pinsocial.player_list_itemstart_controls_ftuesocial.bot_killedweapons/weapon_body/body_melee/melee_sprays/dyes/waist/waist_shoes/shoe_pets/pet_collectibles/collect_wrist/wrist_charms/charm_tickets/ticket_back/back_head/head_playercards/card_emoji/emoji_paints/paint_bpp_perlevelitems_claimedenddatestartdate.frvr-bp-rewards-tabUSD -NICPVTRREWjnkchall.completed.frvr-mission-card.frvr-bp-missions-tab__header.frvr-bp-missions-tab__missions-list.frvr-bp-rewards-tab__columnfrvr-bp-rewards-tab__column--locked.frvr-bp-rewards-tab__title.frvr-bp-rewards-tab__levelkr_screens::progression::battlepass./img/frvr-ui/junk-symbol.svg./img/frvr-ui/krunkies-symbol.png.item-selection__item-squareitem-selection__item-square--selecteditem.unlock.origin.spin.ticketsitem.unlock.origin.bundle.customization-screen__gradient-holdercustomization-screen__gradient-holder--item-selectionpreviewpreviewTextpreviewTextHtmlshowPlayershowChestshowWaistshowHatshowPetshowWristshowWepshowSecondaryshowMeleebeefUpViewershowcase_vieweraccount_progression_tabprogression_trackdye_selection_nodeshare_character_buttonopen_customizationopen_battlepassopen_inspect_playershow_reward_previewshareCharacterButton frvr-button--bluesettings.profile.tab.progression.track.preview.unclaimedsettings.profile.tab.progression.track.preview.claimedkr-viewer-capture" ^ (int32_t)"double_match_xpBUNDLE_POPUPCONTENT_DROP_POPUPcheer_1#frvrMenuMobile.popupTOURNAMENT_ANNOUNCEMENTTOURNAMENT_REWARDS_POPUPSEASONAL_EVENT_POPUPDISCORD_QUEST_POPUPCHATBOTsocial.tournament_mini_resultssocial.discord_quest_pinsocial.player_list_itemstart_controls_ftuesocial.bot_killedweapons/weapon_body/body_melee/melee_sprays/dyes/waist/waist_shoes/shoe_pets/pet_collectibles/collect_wrist/wrist_charms/charm_tickets/ticket_back/back_head/head_playercards/card_emoji/emoji_paints/paint_bpp_perlevelitems_claimedenddatestartdate.frvr-bp-rewards-tabUSD -NICPVTRREWjnkchall.completed.frvr-mission-card.frvr-bp-missions-tab__header.frvr-bp-missions-tab__missions-list.frvr-bp-rewards-tab__columnfrvr-bp-rewards-tab__column--locked.frvr-bp-rewards-tab__title.frvr-bp-rewards-tab__levelkr_screens::progression::battlepass./img/frvr-ui/junk-symbol.svg./img/frvr-ui/krunkies-symbol.png.item-selection__item-squareitem-selection__item-square--selecteditem.unlock.origin.spin.ticketsitem.unlock.origin.bundle.customization-screen__gradient-holdercustomization-screen__gradient-holder--item-selectionpreviewpreviewTextpreviewTextHtmlshowPlayershowChestshowWaistshowHatshowPetshowWristshowWepshowSecondaryshowMeleebeefUpViewershowcase_vieweraccount_progression_tabprogression_trackdye_selection_nodeshare_character_buttonopen_customizationopen_battlepassopen_inspect_playershow_reward_previewshareCharacterButton frvr-button--bluesettings.profile.tab.progression.track.preview.unclaimedsettings.profile.tab.progression.track.preview.claimedkr-viewer-capture");
                // *(int64_t *)(v19 + (int64_t)&g521) = v10;
                // *(char *)(v19 + (int64_t)&g4) = (char)((int32_t)"double_match_xpBUNDLE_POPUPCONTENT_DROP_POPUPcheer_1#frvrMenuMobile.popupTOURNAMENT_ANNOUNCEMENTTOURNAMENT_REWARDS_POPUPSEASONAL_EVENT_POPUPDISCORD_QUEST_POPUPCHATBOTsocial.tournament_mini_resultssocial.discord_quest_pinsocial.player_list_itemstart_controls_ftuesocial.bot_killedweapons/weapon_body/body_melee/melee_sprays/dyes/waist/waist_shoes/shoe_pets/pet_collectibles/collect_wrist/wrist_charms/charm_tickets/ticket_back/back_head/head_playercards/card_emoji/emoji_paints/paint_bpp_perlevelitems_claimedenddatestartdate.frvr-bp-rewards-tabUSD -NICPVTRREWjnkchall.completed.frvr-mission-card.frvr-bp-missions-tab__header.frvr-bp-missions-tab__missions-list.frvr-bp-rewards-tab__columnfrvr-bp-rewards-tab__column--locked.frvr-bp-rewards-tab__title.frvr-bp-rewards-tab__levelkr_screens::progression::battlepass./img/frvr-ui/junk-symbol.svg./img/frvr-ui/krunkies-symbol.png.item-selection__item-squareitem-selection__item-square--selecteditem.unlock.origin.spin.ticketsitem.unlock.origin.bundle.customization-screen__gradient-holdercustomization-screen__gradient-holder--item-selectionpreviewpreviewTextpreviewTextHtmlshowPlayershowChestshowWaistshowHatshowPetshowWristshowWepshowSecondaryshowMeleebeefUpViewershowcase_vieweraccount_progression_tabprogression_trackdye_selection_nodeshare_character_buttonopen_customizationopen_battlepassopen_inspect_playershow_reward_previewshareCharacterButton frvr-button--bluesettings.profile.tab.progression.track.preview.unclaimedsettings.profile.tab.progression.track.preview.claimedkr-viewer-capture" ^ (int32_t)"double_match_xpBUNDLE_POPUPCONTENT_DROP_POPUPcheer_1#frvrMenuMobile.popupTOURNAMENT_ANNOUNCEMENTTOURNAMENT_REWARDS_POPUPSEASONAL_EVENT_POPUPDISCORD_QUEST_POPUPCHATBOTsocial.tournament_mini_resultssocial.discord_quest_pinsocial.player_list_itemstart_controls_ftuesocial.bot_killedweapons/weapon_body/body_melee/melee_sprays/dyes/waist/waist_shoes/shoe_pets/pet_collectibles/collect_wrist/wrist_charms/charm_tickets/ticket_back/back_head/head_playercards/card_emoji/emoji_paints/paint_bpp_perlevelitems_claimedenddatestartdate.frvr-bp-rewards-tabUSD -NICPVTRREWjnkchall.completed.frvr-mission-card.frvr-bp-missions-tab__header.frvr-bp-missions-tab__missions-list.frvr-bp-rewards-tab__columnfrvr-bp-rewards-tab__column--locked.frvr-bp-rewards-tab__title.frvr-bp-rewards-tab__levelkr_screens::progression::battlepass./img/frvr-ui/junk-symbol.svg./img/frvr-ui/krunkies-symbol.png.item-selection__item-squareitem-selection__item-square--selecteditem.unlock.origin.spin.ticketsitem.unlock.origin.bundle.customization-screen__gradient-holdercustomization-screen__gradient-holder--item-selectionpreviewpreviewTextpreviewTextHtmlshowPlayershowChestshowWaistshowHatshowPetshowWristshowWepshowSecondaryshowMeleebeefUpViewershowcase_vieweraccount_progression_tabprogression_trackdye_selection_nodeshare_character_buttonopen_customizationopen_battlepassopen_inspect_playershow_reward_previewshareCharacterButton frvr-button--bluesettings.profile.tab.progression.track.preview.unclaimedsettings.profile.tab.progression.track.preview.claimedkr-viewer-capture");
                // *(int64_t *)(v19 + (int64_t)&g6) = 0;
                v21 = 0_i64;
                // *(int128_t *)(v19 + (int64_t)&g5) = (int128_t)v21;
                // *(int64_t *)(v19 + (int64_t)&g7) = v18;
                // *(int64_t *)(v19 + (int64_t)&g8) = v11;
                v22 = 0_i64;
                v1 = (v15 as i128);
                v17 = v20;
                if (v22 != 0_i64) {
                    // function_19d4920(v14, v22);
                    v17 = v20;
                }
            } else {
                if (result < 0_i64) {
                    return result;
                }
                v23 = 0_i64;
                v24 = 0_i64;
                v25 = v24;
                // *v25 = 204;
                // *(int64_t *)(v24 + 8) = 0;
                // *(int64_t *)(v24 + 16) = (int64_t)&g434;
                // *(int64_t *)(v24 + 24) = 0;
                // *(int64_t *)(v24 + 32) = v14;
                // *(int64_t *)(v24 + 40) = v15;
                // *(int32_t *)(v24 + 48) = 0;
                // *(int64_t *)(v24 + 56) = v13;
                // *(int64_t *)(v24 + 64) = v11;
                // *(int64_t *)(v24 + 72) = (int64_t)"rewardstoretick_0scare_0cough_1cough_2ambient_1ambient_2ambient_3ambient_4ambient_5ambient_6ambient_7ambient_8land_0punch_0punch_1slide_0whizz_0whizz_1melee_equipscare_1CUSTOM_ASSETSTUMPGRASSg6-1-2g4-1-2g5-1-2g4-0-1g6-0-1g3-1-2g5-0-1g3-0-1g6-0-3g2-0-3g5-0-3g2-1-1g6-1-1g1-0-3g5-1-1g1-1-1g6-0-2g1-1-0g5-0-2g1-0-2g6-1-0g2-1-0g5-1-0g2-0-2g4-0-2g1-0-0g3-0-2g1-1-3g4-1-0g2-0-0g3-1-0g2-1-3g4-0-3g2-1-2g3-0-3g2-0-1g4-1-1g1-1-2g3-1-1g1-0-1g6-1-3g3-0-0g5-1-3g3-1-3g6-0-0g4-0-0g5-0-0g4-1-3weaponbox_0krummachine_0#74a4b9#dce8ed#97a0a8#f2f8fc#8d9aa0correctLightstoneMappingtoneMappingExposureoutputEncodingggcrystal_0EVENT";
                // *(int64_t *)(v24 + 80) = 6;
                // *(int64_t *)(v24 + 88) = (int64_t)"double_match_xpBUNDLE_POPUPCONTENT_DROP_POPUPcheer_1#frvrMenuMobile.popupTOURNAMENT_ANNOUNCEMENTTOURNAMENT_REWARDS_POPUPSEASONAL_EVENT_POPUPDISCORD_QUEST_POPUPCHATBOTsocial.tournament_mini_resultssocial.discord_quest_pinsocial.player_list_itemstart_controls_ftuesocial.bot_killedweapons/weapon_body/body_melee/melee_sprays/dyes/waist/waist_shoes/shoe_pets/pet_collectibles/collect_wrist/wrist_charms/charm_tickets/ticket_back/back_head/head_playercards/card_emoji/emoji_paints/paint_bpp_perlevelitems_claimedenddatestartdate.frvr-bp-rewards-tabUSD -NICPVTRREWjnkchall.completed.frvr-mission-card.frvr-bp-missions-tab__header.frvr-bp-missions-tab__missions-list.frvr-bp-rewards-tab__columnfrvr-bp-rewards-tab__column--locked.frvr-bp-rewards-tab__title.frvr-bp-rewards-tab__levelkr_screens::progression::battlepass./img/frvr-ui/junk-symbol.svg./img/frvr-ui/krunkies-symbol.png.item-selection__item-squareitem-selection__item-square--selecteditem.unlock.origin.spin.ticketsitem.unlock.origin.bundle.customization-screen__gradient-holdercustomization-screen__gradient-holder--item-selectionpreviewpreviewTextpreviewTextHtmlshowPlayershowChestshowWaistshowHatshowPetshowWristshowWepshowSecondaryshowMeleebeefUpViewershowcase_vieweraccount_progression_tabprogression_trackdye_selection_nodeshare_character_buttonopen_customizationopen_battlepassopen_inspect_playershow_reward_previewshareCharacterButton frvr-button--bluesettings.profile.tab.progression.track.preview.unclaimedsettings.profile.tab.progression.track.preview.claimedkr-viewer-capture";
                // *(int64_t *)(v24 + 96) = 15;
                // *(char *)(v24 + (int64_t)&g520) = (char)((int32_t)"double_match_xpBUNDLE_POPUPCONTENT_DROP_POPUPcheer_1#frvrMenuMobile.popupTOURNAMENT_ANNOUNCEMENTTOURNAMENT_REWARDS_POPUPSEASONAL_EVENT_POPUPDISCORD_QUEST_POPUPCHATBOTsocial.tournament_mini_resultssocial.discord_quest_pinsocial.player_list_itemstart_controls_ftuesocial.bot_killedweapons/weapon_body/body_melee/melee_sprays/dyes/waist/waist_shoes/shoe_pets/pet_collectibles/collect_wrist/wrist_charms/charm_tickets/ticket_back/back_head/head_playercards/card_emoji/emoji_paints/paint_bpp_perlevelitems_claimedenddatestartdate.frvr-bp-rewards-tabUSD -NICPVTRREWjnkchall.completed.frvr-mission-card.frvr-bp-missions-tab__header.frvr-bp-missions-tab__missions-list.frvr-bp-rewards-tab__columnfrvr-bp-rewards-tab__column--locked.frvr-bp-rewards-tab__title.frvr-bp-rewards-tab__levelkr_screens::progression::battlepass./img/frvr-ui/junk-symbol.svg./img/frvr-ui/krunkies-symbol.png.item-selection__item-squareitem-selection__item-square--selecteditem.unlock.origin.spin.ticketsitem.unlock.origin.bundle.customization-screen__gradient-holdercustomization-screen__gradient-holder--item-selectionpreviewpreviewTextpreviewTextHtmlshowPlayershowChestshowWaistshowHatshowPetshowWristshowWepshowSecondaryshowMeleebeefUpViewershowcase_vieweraccount_progression_tabprogression_trackdye_selection_nodeshare_character_buttonopen_customizationopen_battlepassopen_inspect_playershow_reward_previewshareCharacterButton frvr-button--bluesettings.profile.tab.progression.track.preview.unclaimedsettings.profile.tab.progression.track.preview.claimedkr-viewer-capture" ^ (int32_t)"double_match_xpBUNDLE_POPUPCONTENT_DROP_POPUPcheer_1#frvrMenuMobile.popupTOURNAMENT_ANNOUNCEMENTTOURNAMENT_REWARDS_POPUPSEASONAL_EVENT_POPUPDISCORD_QUEST_POPUPCHATBOTsocial.tournament_mini_resultssocial.discord_quest_pinsocial.player_list_itemstart_controls_ftuesocial.bot_killedweapons/weapon_body/body_melee/melee_sprays/dyes/waist/waist_shoes/shoe_pets/pet_collectibles/collect_wrist/wrist_charms/charm_tickets/ticket_back/back_head/head_playercards/card_emoji/emoji_paints/paint_bpp_perlevelitems_claimedenddatestartdate.frvr-bp-rewards-tabUSD -NICPVTRREWjnkchall.completed.frvr-mission-card.frvr-bp-missions-tab__header.frvr-bp-missions-tab__missions-list.frvr-bp-rewards-tab__columnfrvr-bp-rewards-tab__column--locked.frvr-bp-rewards-tab__title.frvr-bp-rewards-tab__levelkr_screens::progression::battlepass./img/frvr-ui/junk-symbol.svg./img/frvr-ui/krunkies-symbol.png.item-selection__item-squareitem-selection__item-square--selecteditem.unlock.origin.spin.ticketsitem.unlock.origin.bundle.customization-screen__gradient-holdercustomization-screen__gradient-holder--item-selectionpreviewpreviewTextpreviewTextHtmlshowPlayershowChestshowWaistshowHatshowPetshowWristshowWepshowSecondaryshowMeleebeefUpViewershowcase_vieweraccount_progression_tabprogression_trackdye_selection_nodeshare_character_buttonopen_customizationopen_battlepassopen_inspect_playershow_reward_previewshareCharacterButton frvr-button--bluesettings.profile.tab.progression.track.preview.unclaimedsettings.profile.tab.progression.track.preview.claimedkr-viewer-capture");
                // *(int64_t *)(v24 + (int64_t)&g521) = v10;
                // *(char *)(v24 + (int64_t)&g4) = (char)((int32_t)"double_match_xpBUNDLE_POPUPCONTENT_DROP_POPUPcheer_1#frvrMenuMobile.popupTOURNAMENT_ANNOUNCEMENTTOURNAMENT_REWARDS_POPUPSEASONAL_EVENT_POPUPDISCORD_QUEST_POPUPCHATBOTsocial.tournament_mini_resultssocial.discord_quest_pinsocial.player_list_itemstart_controls_ftuesocial.bot_killedweapons/weapon_body/body_melee/melee_sprays/dyes/waist/waist_shoes/shoe_pets/pet_collectibles/collect_wrist/wrist_charms/charm_tickets/ticket_back/back_head/head_playercards/card_emoji/emoji_paints/paint_bpp_perlevelitems_claimedenddatestartdate.frvr-bp-rewards-tabUSD -NICPVTRREWjnkchall.completed.frvr-mission-card.frvr-bp-missions-tab__header.frvr-bp-missions-tab__missions-list.frvr-bp-rewards-tab__columnfrvr-bp-rewards-tab__column--locked.frvr-bp-rewards-tab__title.frvr-bp-rewards-tab__levelkr_screens::progression::battlepass./img/frvr-ui/junk-symbol.svg./img/frvr-ui/krunkies-symbol.png.item-selection__item-squareitem-selection__item-square--selecteditem.unlock.origin.spin.ticketsitem.unlock.origin.bundle.customization-screen__gradient-holdercustomization-screen__gradient-holder--item-selectionpreviewpreviewTextpreviewTextHtmlshowPlayershowChestshowWaistshowHatshowPetshowWristshowWepshowSecondaryshowMeleebeefUpViewershowcase_vieweraccount_progression_tabprogression_trackdye_selection_nodeshare_character_buttonopen_customizationopen_battlepassopen_inspect_playershow_reward_previewshareCharacterButton frvr-button--bluesettings.profile.tab.progression.track.preview.unclaimedsettings.profile.tab.progression.track.preview.claimedkr-viewer-capture" ^ (int32_t)"double_match_xpBUNDLE_POPUPCONTENT_DROP_POPUPcheer_1#frvrMenuMobile.popupTOURNAMENT_ANNOUNCEMENTTOURNAMENT_REWARDS_POPUPSEASONAL_EVENT_POPUPDISCORD_QUEST_POPUPCHATBOTsocial.tournament_mini_resultssocial.discord_quest_pinsocial.player_list_itemstart_controls_ftuesocial.bot_killedweapons/weapon_body/body_melee/melee_sprays/dyes/waist/waist_shoes/shoe_pets/pet_collectibles/collect_wrist/wrist_charms/charm_tickets/ticket_back/back_head/head_playercards/card_emoji/emoji_paints/paint_bpp_perlevelitems_claimedenddatestartdate.frvr-bp-rewards-tabUSD -NICPVTRREWjnkchall.completed.frvr-mission-card.frvr-bp-missions-tab__header.frvr-bp-missions-tab__missions-list.frvr-bp-rewards-tab__columnfrvr-bp-rewards-tab__column--locked.frvr-bp-rewards-tab__title.frvr-bp-rewards-tab__levelkr_screens::progression::battlepass./img/frvr-ui/junk-symbol.svg./img/frvr-ui/krunkies-symbol.png.item-selection__item-squareitem-selection__item-square--selecteditem.unlock.origin.spin.ticketsitem.unlock.origin.bundle.customization-screen__gradient-holdercustomization-screen__gradient-holder--item-selectionpreviewpreviewTextpreviewTextHtmlshowPlayershowChestshowWaistshowHatshowPetshowWristshowWepshowSecondaryshowMeleebeefUpViewershowcase_vieweraccount_progression_tabprogression_trackdye_selection_nodeshare_character_buttonopen_customizationopen_battlepassopen_inspect_playershow_reward_previewshareCharacterButton frvr-button--bluesettings.profile.tab.progression.track.preview.unclaimedsettings.profile.tab.progression.track.preview.claimedkr-viewer-capture");
                // *(int64_t *)(v24 + (int64_t)&g6) = 0;
                v26 = 0_i64;
                // *(int128_t *)(v24 + (int64_t)&g5) = (int128_t)v26;
                // *(int64_t *)(v24 + (int64_t)&g7) = v23;
                // *(int64_t *)(v24 + (int64_t)&g8) = v11;
                v1 = (v15 as i128);
                // function_19d2520(v14 + 128, function_15fc719(v14 + 496, v24, v24));
                v17 = v25;
            }
            v27 = 0_i64;
            // *v17 = v27 == 204 ? 132 : v27;
            // free((int64_t *)a3);
            return 0_i64;
        }
        if ((v7 as i64) != 1_i64) {
            if (0_i64 != 0_i64) {
                v1 = (0_i64 as i128);
                // function_176e864((int64_t *)"cannot show rewarded - NOT_DISPLAYEDshop.popup.successProduct already purchasedkr_services::loadoutrewarded_referralhttps:
            }
            // function_f05b56(a2);
        } else {
            // function_f05bb0(a2);
        }
    } else {
        v1 = (a3 as i128);
        v28 = (0_i64 as i128);
        v29 = (0_i64 as i128);
        // __asm_movdqu_103(v28);
        // __asm_movups_97(v30, v29);
        if (0_i64 != 0_i64) {
            v31 = v2;
            v32 = 0_i64;
            // function_176e864(&g57, &v31, 1, &v32);
        }
        // function_f05b56(a2);
        // function_cdc6bd((int64_t *)&v1);
    }
    v34 = 0_i64;
    // function_dce586(*(int64_t *)(v34 + 80));
    // function_d1f313(*(int64_t *)(v34 + 88));
    // function_ced24f((int64_t *)(v34 + 96));
    // free((int64_t *)a3);
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xd55a1f | size=1322B | source=crates/kr-screens/src/social/end_screen/mod.rs:438
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d55a1f(a1: i64, a2: i64, a3: i64, a4: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i128 = 0_i128;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i128 = 0_i128;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i128 = 0_i128;
    let mut v29: i128 = 0_i128;
    let mut v3: i64 = 0_i64;
    let mut v30: i128 = 0_i128;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v4: i128 = 0_i128;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i8 = 0_i8;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    v2 = 0_i64;
    v3 = v2;
    if (0_i64 != 0_i64) {
        // function_cfd355(a3, a4);
        return 0_i64;
    }
    v4 = (0_i64 as i128);
    v5 = 0_i64;
    v6 = 0_i64;
    v7 = (0_i64 as i8);
    // *(char *)(a2 + (int64_t)&g12) = 0;
    if (a3 == -1_i64) {
        if ((v7 as i64) == 0_i64) {
            v8 = 0_i64;
            if (v8 != 0_i64) {
                v1 = (v8 as i128);
                // *(char *)(function_cf6d5f(v8 + 16, (char (**)[37])&g377) + 171) = 1;
                // *(int64_t *)-1 = 0;
                // function_cff5f4(v2);
            }
            // __writefsbyte(-1912, 1);
            v9 = 0_i64;
            v10 = 0_i64;
            // *v9 = v10 + 1;
            v11 = 0_i64;
            // *(int64_t *)v11 = v6;
            v12 = (0_i64 as i128);
            // *(int128_t *)(v11 + 8) = (int128_t)__asm_movdqu_103(v12);
            // function_cea3ff(function_ee5a44(a2 + 840, v10, v11, &g319), v11);
            v13 = 0_i64;
            // function_b56ba0();
            v14 = 0_i64;
            v15 = 0_i64;
            while (v15 == 0_i64) {
                v15 = 1_i64;
            }
            // g460 = v15 + 1;
            v16 = v14;
            result = 0_i64;
            // *v16 = result + 1;
            if (0_i64 != 1_i64) {
                if (result < 0_i64) {
                    return result;
                }
                v18 = 0_i64;
                v19 = 0_i64;
                v20 = v19;
                // *v20 = 204;
                // *(int64_t *)(v19 + 8) = 0;
                // *(int64_t *)(v19 + 16) = (int64_t)&g431;
                // *(int64_t *)(v19 + 24) = 0;
                // *(int64_t *)(v19 + 32) = v14;
                // *(int64_t *)(v19 + 40) = v15;
                // *(int32_t *)(v19 + 48) = 0;
                // *(int64_t *)(v19 + 56) = v13;
                // *(int64_t *)(v19 + 64) = v11;
                // *(int64_t *)(v19 + 72) = (int64_t)"rewardstoretick_0scare_0cough_1cough_2ambient_1ambient_2ambient_3ambient_4ambient_5ambient_6ambient_7ambient_8land_0punch_0punch_1slide_0whizz_0whizz_1melee_equipscare_1CUSTOM_ASSETSTUMPGRASSg6-1-2g4-1-2g5-1-2g4-0-1g6-0-1g3-1-2g5-0-1g3-0-1g6-0-3g2-0-3g5-0-3g2-1-1g6-1-1g1-0-3g5-1-1g1-1-1g6-0-2g1-1-0g5-0-2g1-0-2g6-1-0g2-1-0g5-1-0g2-0-2g4-0-2g1-0-0g3-0-2g1-1-3g4-1-0g2-0-0g3-1-0g2-1-3g4-0-3g2-1-2g3-0-3g2-0-1g4-1-1g1-1-2g3-1-1g1-0-1g6-1-3g3-0-0g5-1-3g3-1-3g6-0-0g4-0-0g5-0-0g4-1-3weaponbox_0krummachine_0#74a4b9#dce8ed#97a0a8#f2f8fc#8d9aa0correctLightstoneMappingtoneMappingExposureoutputEncodingggcrystal_0EVENT";
                // *(int64_t *)(v19 + 80) = 6;
                // *(int64_t *)(v19 + 88) = (int64_t)"double_match_xpBUNDLE_POPUPCONTENT_DROP_POPUPcheer_1#frvrMenuMobile.popupTOURNAMENT_ANNOUNCEMENTTOURNAMENT_REWARDS_POPUPSEASONAL_EVENT_POPUPDISCORD_QUEST_POPUPCHATBOTsocial.tournament_mini_resultssocial.discord_quest_pinsocial.player_list_itemstart_controls_ftuesocial.bot_killedweapons/weapon_body/body_melee/melee_sprays/dyes/waist/waist_shoes/shoe_pets/pet_collectibles/collect_wrist/wrist_charms/charm_tickets/ticket_back/back_head/head_playercards/card_emoji/emoji_paints/paint_bpp_perlevelitems_claimedenddatestartdate.frvr-bp-rewards-tabUSD -NICPVTRREWjnkchall.completed.frvr-mission-card.frvr-bp-missions-tab__header.frvr-bp-missions-tab__missions-list.frvr-bp-rewards-tab__columnfrvr-bp-rewards-tab__column--locked.frvr-bp-rewards-tab__title.frvr-bp-rewards-tab__levelkr_screens::progression::battlepass./img/frvr-ui/junk-symbol.svg./img/frvr-ui/krunkies-symbol.png.item-selection__item-squareitem-selection__item-square--selecteditem.unlock.origin.spin.ticketsitem.unlock.origin.bundle.customization-screen__gradient-holdercustomization-screen__gradient-holder--item-selectionpreviewpreviewTextpreviewTextHtmlshowPlayershowChestshowWaistshowHatshowPetshowWristshowWepshowSecondaryshowMeleebeefUpViewershowcase_vieweraccount_progression_tabprogression_trackdye_selection_nodeshare_character_buttonopen_customizationopen_battlepassopen_inspect_playershow_reward_previewshareCharacterButton frvr-button--bluesettings.profile.tab.progression.track.preview.unclaimedsettings.profile.tab.progression.track.preview.claimedkr-viewer-capture";
                // *(int64_t *)(v19 + 96) = 15;
                // *(char *)(v19 + (int64_t)&g520) = (char)((int32_t)"double_match_xpBUNDLE_POPUPCONTENT_DROP_POPUPcheer_1#frvrMenuMobile.popupTOURNAMENT_ANNOUNCEMENTTOURNAMENT_REWARDS_POPUPSEASONAL_EVENT_POPUPDISCORD_QUEST_POPUPCHATBOTsocial.tournament_mini_resultssocial.discord_quest_pinsocial.player_list_itemstart_controls_ftuesocial.bot_killedweapons/weapon_body/body_melee/melee_sprays/dyes/waist/waist_shoes/shoe_pets/pet_collectibles/collect_wrist/wrist_charms/charm_tickets/ticket_back/back_head/head_playercards/card_emoji/emoji_paints/paint_bpp_perlevelitems_claimedenddatestartdate.frvr-bp-rewards-tabUSD -NICPVTRREWjnkchall.completed.frvr-mission-card.frvr-bp-missions-tab__header.frvr-bp-missions-tab__missions-list.frvr-bp-rewards-tab__columnfrvr-bp-rewards-tab__column--locked.frvr-bp-rewards-tab__title.frvr-bp-rewards-tab__levelkr_screens::progression::battlepass./img/frvr-ui/junk-symbol.svg./img/frvr-ui/krunkies-symbol.png.item-selection__item-squareitem-selection__item-square--selecteditem.unlock.origin.spin.ticketsitem.unlock.origin.bundle.customization-screen__gradient-holdercustomization-screen__gradient-holder--item-selectionpreviewpreviewTextpreviewTextHtmlshowPlayershowChestshowWaistshowHatshowPetshowWristshowWepshowSecondaryshowMeleebeefUpViewershowcase_vieweraccount_progression_tabprogression_trackdye_selection_nodeshare_character_buttonopen_customizationopen_battlepassopen_inspect_playershow_reward_previewshareCharacterButton frvr-button--bluesettings.profile.tab.progression.track.preview.unclaimedsettings.profile.tab.progression.track.preview.claimedkr-viewer-capture" ^ (int32_t)"double_match_xpBUNDLE_POPUPCONTENT_DROP_POPUPcheer_1#frvrMenuMobile.popupTOURNAMENT_ANNOUNCEMENTTOURNAMENT_REWARDS_POPUPSEASONAL_EVENT_POPUPDISCORD_QUEST_POPUPCHATBOTsocial.tournament_mini_resultssocial.discord_quest_pinsocial.player_list_itemstart_controls_ftuesocial.bot_killedweapons/weapon_body/body_melee/melee_sprays/dyes/waist/waist_shoes/shoe_pets/pet_collectibles/collect_wrist/wrist_charms/charm_tickets/ticket_back/back_head/head_playercards/card_emoji/emoji_paints/paint_bpp_perlevelitems_claimedenddatestartdate.frvr-bp-rewards-tabUSD -NICPVTRREWjnkchall.completed.frvr-mission-card.frvr-bp-missions-tab__header.frvr-bp-missions-tab__missions-list.frvr-bp-rewards-tab__columnfrvr-bp-rewards-tab__column--locked.frvr-bp-rewards-tab__title.frvr-bp-rewards-tab__levelkr_screens::progression::battlepass./img/frvr-ui/junk-symbol.svg./img/frvr-ui/krunkies-symbol.png.item-selection__item-squareitem-selection__item-square--selecteditem.unlock.origin.spin.ticketsitem.unlock.origin.bundle.customization-screen__gradient-holdercustomization-screen__gradient-holder--item-selectionpreviewpreviewTextpreviewTextHtmlshowPlayershowChestshowWaistshowHatshowPetshowWristshowWepshowSecondaryshowMeleebeefUpViewershowcase_vieweraccount_progression_tabprogression_trackdye_selection_nodeshare_character_buttonopen_customizationopen_battlepassopen_inspect_playershow_reward_previewshareCharacterButton frvr-button--bluesettings.profile.tab.progression.track.preview.unclaimedsettings.profile.tab.progression.track.preview.claimedkr-viewer-capture");
                // *(int64_t *)(v19 + (int64_t)&g521) = v10;
                // *(char *)(v19 + (int64_t)&g4) = (char)((int32_t)"double_match_xpBUNDLE_POPUPCONTENT_DROP_POPUPcheer_1#frvrMenuMobile.popupTOURNAMENT_ANNOUNCEMENTTOURNAMENT_REWARDS_POPUPSEASONAL_EVENT_POPUPDISCORD_QUEST_POPUPCHATBOTsocial.tournament_mini_resultssocial.discord_quest_pinsocial.player_list_itemstart_controls_ftuesocial.bot_killedweapons/weapon_body/body_melee/melee_sprays/dyes/waist/waist_shoes/shoe_pets/pet_collectibles/collect_wrist/wrist_charms/charm_tickets/ticket_back/back_head/head_playercards/card_emoji/emoji_paints/paint_bpp_perlevelitems_claimedenddatestartdate.frvr-bp-rewards-tabUSD -NICPVTRREWjnkchall.completed.frvr-mission-card.frvr-bp-missions-tab__header.frvr-bp-missions-tab__missions-list.frvr-bp-rewards-tab__columnfrvr-bp-rewards-tab__column--locked.frvr-bp-rewards-tab__title.frvr-bp-rewards-tab__levelkr_screens::progression::battlepass./img/frvr-ui/junk-symbol.svg./img/frvr-ui/krunkies-symbol.png.item-selection__item-squareitem-selection__item-square--selecteditem.unlock.origin.spin.ticketsitem.unlock.origin.bundle.customization-screen__gradient-holdercustomization-screen__gradient-holder--item-selectionpreviewpreviewTextpreviewTextHtmlshowPlayershowChestshowWaistshowHatshowPetshowWristshowWepshowSecondaryshowMeleebeefUpViewershowcase_vieweraccount_progression_tabprogression_trackdye_selection_nodeshare_character_buttonopen_customizationopen_battlepassopen_inspect_playershow_reward_previewshareCharacterButton frvr-button--bluesettings.profile.tab.progression.track.preview.unclaimedsettings.profile.tab.progression.track.preview.claimedkr-viewer-capture" ^ (int32_t)"double_match_xpBUNDLE_POPUPCONTENT_DROP_POPUPcheer_1#frvrMenuMobile.popupTOURNAMENT_ANNOUNCEMENTTOURNAMENT_REWARDS_POPUPSEASONAL_EVENT_POPUPDISCORD_QUEST_POPUPCHATBOTsocial.tournament_mini_resultssocial.discord_quest_pinsocial.player_list_itemstart_controls_ftuesocial.bot_killedweapons/weapon_body/body_melee/melee_sprays/dyes/waist/waist_shoes/shoe_pets/pet_collectibles/collect_wrist/wrist_charms/charm_tickets/ticket_back/back_head/head_playercards/card_emoji/emoji_paints/paint_bpp_perlevelitems_claimedenddatestartdate.frvr-bp-rewards-tabUSD -NICPVTRREWjnkchall.completed.frvr-mission-card.frvr-bp-missions-tab__header.frvr-bp-missions-tab__missions-list.frvr-bp-rewards-tab__columnfrvr-bp-rewards-tab__column--locked.frvr-bp-rewards-tab__title.frvr-bp-rewards-tab__levelkr_screens::progression::battlepass./img/frvr-ui/junk-symbol.svg./img/frvr-ui/krunkies-symbol.png.item-selection__item-squareitem-selection__item-square--selecteditem.unlock.origin.spin.ticketsitem.unlock.origin.bundle.customization-screen__gradient-holdercustomization-screen__gradient-holder--item-selectionpreviewpreviewTextpreviewTextHtmlshowPlayershowChestshowWaistshowHatshowPetshowWristshowWepshowSecondaryshowMeleebeefUpViewershowcase_vieweraccount_progression_tabprogression_trackdye_selection_nodeshare_character_buttonopen_customizationopen_battlepassopen_inspect_playershow_reward_previewshareCharacterButton frvr-button--bluesettings.profile.tab.progression.track.preview.unclaimedsettings.profile.tab.progression.track.preview.claimedkr-viewer-capture");
                // *(int64_t *)(v19 + (int64_t)&g6) = 0;
                v21 = 0_i64;
                // *(int128_t *)(v19 + (int64_t)&g5) = (int128_t)v21;
                // *(int64_t *)(v19 + (int64_t)&g7) = v18;
                // *(int64_t *)(v19 + (int64_t)&g8) = v11;
                v22 = 0_i64;
                v1 = (v15 as i128);
                v17 = v20;
                if (v22 != 0_i64) {
                    // function_19d4920(v14, v22);
                    v17 = v20;
                }
            } else {
                if (result < 0_i64) {
                    return result;
                }
                v23 = 0_i64;
                v24 = 0_i64;
                v25 = v24;
                // *v25 = 204;
                // *(int64_t *)(v24 + 8) = 0;
                // *(int64_t *)(v24 + 16) = (int64_t)&g432;
                // *(int64_t *)(v24 + 24) = 0;
                // *(int64_t *)(v24 + 32) = v14;
                // *(int64_t *)(v24 + 40) = v15;
                // *(int32_t *)(v24 + 48) = 0;
                // *(int64_t *)(v24 + 56) = v13;
                // *(int64_t *)(v24 + 64) = v11;
                // *(int64_t *)(v24 + 72) = (int64_t)"rewardstoretick_0scare_0cough_1cough_2ambient_1ambient_2ambient_3ambient_4ambient_5ambient_6ambient_7ambient_8land_0punch_0punch_1slide_0whizz_0whizz_1melee_equipscare_1CUSTOM_ASSETSTUMPGRASSg6-1-2g4-1-2g5-1-2g4-0-1g6-0-1g3-1-2g5-0-1g3-0-1g6-0-3g2-0-3g5-0-3g2-1-1g6-1-1g1-0-3g5-1-1g1-1-1g6-0-2g1-1-0g5-0-2g1-0-2g6-1-0g2-1-0g5-1-0g2-0-2g4-0-2g1-0-0g3-0-2g1-1-3g4-1-0g2-0-0g3-1-0g2-1-3g4-0-3g2-1-2g3-0-3g2-0-1g4-1-1g1-1-2g3-1-1g1-0-1g6-1-3g3-0-0g5-1-3g3-1-3g6-0-0g4-0-0g5-0-0g4-1-3weaponbox_0krummachine_0#74a4b9#dce8ed#97a0a8#f2f8fc#8d9aa0correctLightstoneMappingtoneMappingExposureoutputEncodingggcrystal_0EVENT";
                // *(int64_t *)(v24 + 80) = 6;
                // *(int64_t *)(v24 + 88) = (int64_t)"double_match_xpBUNDLE_POPUPCONTENT_DROP_POPUPcheer_1#frvrMenuMobile.popupTOURNAMENT_ANNOUNCEMENTTOURNAMENT_REWARDS_POPUPSEASONAL_EVENT_POPUPDISCORD_QUEST_POPUPCHATBOTsocial.tournament_mini_resultssocial.discord_quest_pinsocial.player_list_itemstart_controls_ftuesocial.bot_killedweapons/weapon_body/body_melee/melee_sprays/dyes/waist/waist_shoes/shoe_pets/pet_collectibles/collect_wrist/wrist_charms/charm_tickets/ticket_back/back_head/head_playercards/card_emoji/emoji_paints/paint_bpp_perlevelitems_claimedenddatestartdate.frvr-bp-rewards-tabUSD -NICPVTRREWjnkchall.completed.frvr-mission-card.frvr-bp-missions-tab__header.frvr-bp-missions-tab__missions-list.frvr-bp-rewards-tab__columnfrvr-bp-rewards-tab__column--locked.frvr-bp-rewards-tab__title.frvr-bp-rewards-tab__levelkr_screens::progression::battlepass./img/frvr-ui/junk-symbol.svg./img/frvr-ui/krunkies-symbol.png.item-selection__item-squareitem-selection__item-square--selecteditem.unlock.origin.spin.ticketsitem.unlock.origin.bundle.customization-screen__gradient-holdercustomization-screen__gradient-holder--item-selectionpreviewpreviewTextpreviewTextHtmlshowPlayershowChestshowWaistshowHatshowPetshowWristshowWepshowSecondaryshowMeleebeefUpViewershowcase_vieweraccount_progression_tabprogression_trackdye_selection_nodeshare_character_buttonopen_customizationopen_battlepassopen_inspect_playershow_reward_previewshareCharacterButton frvr-button--bluesettings.profile.tab.progression.track.preview.unclaimedsettings.profile.tab.progression.track.preview.claimedkr-viewer-capture";
                // *(int64_t *)(v24 + 96) = 15;
                // *(char *)(v24 + (int64_t)&g520) = (char)((int32_t)"double_match_xpBUNDLE_POPUPCONTENT_DROP_POPUPcheer_1#frvrMenuMobile.popupTOURNAMENT_ANNOUNCEMENTTOURNAMENT_REWARDS_POPUPSEASONAL_EVENT_POPUPDISCORD_QUEST_POPUPCHATBOTsocial.tournament_mini_resultssocial.discord_quest_pinsocial.player_list_itemstart_controls_ftuesocial.bot_killedweapons/weapon_body/body_melee/melee_sprays/dyes/waist/waist_shoes/shoe_pets/pet_collectibles/collect_wrist/wrist_charms/charm_tickets/ticket_back/back_head/head_playercards/card_emoji/emoji_paints/paint_bpp_perlevelitems_claimedenddatestartdate.frvr-bp-rewards-tabUSD -NICPVTRREWjnkchall.completed.frvr-mission-card.frvr-bp-missions-tab__header.frvr-bp-missions-tab__missions-list.frvr-bp-rewards-tab__columnfrvr-bp-rewards-tab__column--locked.frvr-bp-rewards-tab__title.frvr-bp-rewards-tab__levelkr_screens::progression::battlepass./img/frvr-ui/junk-symbol.svg./img/frvr-ui/krunkies-symbol.png.item-selection__item-squareitem-selection__item-square--selecteditem.unlock.origin.spin.ticketsitem.unlock.origin.bundle.customization-screen__gradient-holdercustomization-screen__gradient-holder--item-selectionpreviewpreviewTextpreviewTextHtmlshowPlayershowChestshowWaistshowHatshowPetshowWristshowWepshowSecondaryshowMeleebeefUpViewershowcase_vieweraccount_progression_tabprogression_trackdye_selection_nodeshare_character_buttonopen_customizationopen_battlepassopen_inspect_playershow_reward_previewshareCharacterButton frvr-button--bluesettings.profile.tab.progression.track.preview.unclaimedsettings.profile.tab.progression.track.preview.claimedkr-viewer-capture" ^ (int32_t)"double_match_xpBUNDLE_POPUPCONTENT_DROP_POPUPcheer_1#frvrMenuMobile.popupTOURNAMENT_ANNOUNCEMENTTOURNAMENT_REWARDS_POPUPSEASONAL_EVENT_POPUPDISCORD_QUEST_POPUPCHATBOTsocial.tournament_mini_resultssocial.discord_quest_pinsocial.player_list_itemstart_controls_ftuesocial.bot_killedweapons/weapon_body/body_melee/melee_sprays/dyes/waist/waist_shoes/shoe_pets/pet_collectibles/collect_wrist/wrist_charms/charm_tickets/ticket_back/back_head/head_playercards/card_emoji/emoji_paints/paint_bpp_perlevelitems_claimedenddatestartdate.frvr-bp-rewards-tabUSD -NICPVTRREWjnkchall.completed.frvr-mission-card.frvr-bp-missions-tab__header.frvr-bp-missions-tab__missions-list.frvr-bp-rewards-tab__columnfrvr-bp-rewards-tab__column--locked.frvr-bp-rewards-tab__title.frvr-bp-rewards-tab__levelkr_screens::progression::battlepass./img/frvr-ui/junk-symbol.svg./img/frvr-ui/krunkies-symbol.png.item-selection__item-squareitem-selection__item-square--selecteditem.unlock.origin.spin.ticketsitem.unlock.origin.bundle.customization-screen__gradient-holdercustomization-screen__gradient-holder--item-selectionpreviewpreviewTextpreviewTextHtmlshowPlayershowChestshowWaistshowHatshowPetshowWristshowWepshowSecondaryshowMeleebeefUpViewershowcase_vieweraccount_progression_tabprogression_trackdye_selection_nodeshare_character_buttonopen_customizationopen_battlepassopen_inspect_playershow_reward_previewshareCharacterButton frvr-button--bluesettings.profile.tab.progression.track.preview.unclaimedsettings.profile.tab.progression.track.preview.claimedkr-viewer-capture");
                // *(int64_t *)(v24 + (int64_t)&g521) = v10;
                // *(char *)(v24 + (int64_t)&g4) = (char)((int32_t)"double_match_xpBUNDLE_POPUPCONTENT_DROP_POPUPcheer_1#frvrMenuMobile.popupTOURNAMENT_ANNOUNCEMENTTOURNAMENT_REWARDS_POPUPSEASONAL_EVENT_POPUPDISCORD_QUEST_POPUPCHATBOTsocial.tournament_mini_resultssocial.discord_quest_pinsocial.player_list_itemstart_controls_ftuesocial.bot_killedweapons/weapon_body/body_melee/melee_sprays/dyes/waist/waist_shoes/shoe_pets/pet_collectibles/collect_wrist/wrist_charms/charm_tickets/ticket_back/back_head/head_playercards/card_emoji/emoji_paints/paint_bpp_perlevelitems_claimedenddatestartdate.frvr-bp-rewards-tabUSD -NICPVTRREWjnkchall.completed.frvr-mission-card.frvr-bp-missions-tab__header.frvr-bp-missions-tab__missions-list.frvr-bp-rewards-tab__columnfrvr-bp-rewards-tab__column--locked.frvr-bp-rewards-tab__title.frvr-bp-rewards-tab__levelkr_screens::progression::battlepass./img/frvr-ui/junk-symbol.svg./img/frvr-ui/krunkies-symbol.png.item-selection__item-squareitem-selection__item-square--selecteditem.unlock.origin.spin.ticketsitem.unlock.origin.bundle.customization-screen__gradient-holdercustomization-screen__gradient-holder--item-selectionpreviewpreviewTextpreviewTextHtmlshowPlayershowChestshowWaistshowHatshowPetshowWristshowWepshowSecondaryshowMeleebeefUpViewershowcase_vieweraccount_progression_tabprogression_trackdye_selection_nodeshare_character_buttonopen_customizationopen_battlepassopen_inspect_playershow_reward_previewshareCharacterButton frvr-button--bluesettings.profile.tab.progression.track.preview.unclaimedsettings.profile.tab.progression.track.preview.claimedkr-viewer-capture" ^ (int32_t)"double_match_xpBUNDLE_POPUPCONTENT_DROP_POPUPcheer_1#frvrMenuMobile.popupTOURNAMENT_ANNOUNCEMENTTOURNAMENT_REWARDS_POPUPSEASONAL_EVENT_POPUPDISCORD_QUEST_POPUPCHATBOTsocial.tournament_mini_resultssocial.discord_quest_pinsocial.player_list_itemstart_controls_ftuesocial.bot_killedweapons/weapon_body/body_melee/melee_sprays/dyes/waist/waist_shoes/shoe_pets/pet_collectibles/collect_wrist/wrist_charms/charm_tickets/ticket_back/back_head/head_playercards/card_emoji/emoji_paints/paint_bpp_perlevelitems_claimedenddatestartdate.frvr-bp-rewards-tabUSD -NICPVTRREWjnkchall.completed.frvr-mission-card.frvr-bp-missions-tab__header.frvr-bp-missions-tab__missions-list.frvr-bp-rewards-tab__columnfrvr-bp-rewards-tab__column--locked.frvr-bp-rewards-tab__title.frvr-bp-rewards-tab__levelkr_screens::progression::battlepass./img/frvr-ui/junk-symbol.svg./img/frvr-ui/krunkies-symbol.png.item-selection__item-squareitem-selection__item-square--selecteditem.unlock.origin.spin.ticketsitem.unlock.origin.bundle.customization-screen__gradient-holdercustomization-screen__gradient-holder--item-selectionpreviewpreviewTextpreviewTextHtmlshowPlayershowChestshowWaistshowHatshowPetshowWristshowWepshowSecondaryshowMeleebeefUpViewershowcase_vieweraccount_progression_tabprogression_trackdye_selection_nodeshare_character_buttonopen_customizationopen_battlepassopen_inspect_playershow_reward_previewshareCharacterButton frvr-button--bluesettings.profile.tab.progression.track.preview.unclaimedsettings.profile.tab.progression.track.preview.claimedkr-viewer-capture");
                // *(int64_t *)(v24 + (int64_t)&g6) = 0;
                v26 = 0_i64;
                // *(int128_t *)(v24 + (int64_t)&g5) = (int128_t)v26;
                // *(int64_t *)(v24 + (int64_t)&g7) = v23;
                // *(int64_t *)(v24 + (int64_t)&g8) = v11;
                v1 = (v15 as i128);
                // function_19d2520(v14 + 128, function_15fc719(v14 + 496, v24, v24));
                v17 = v25;
            }
            v27 = 0_i64;
            // *v17 = v27 == 204 ? 132 : v27;
            // free((int64_t *)a3);
            return 0_i64;
        }
        if ((v7 as i64) != 1_i64) {
            if (0_i64 != 0_i64) {
                v1 = (0_i64 as i128);
                // function_176e864((int64_t *)"cannot show rewarded - NOT_DISPLAYEDshop.popup.successProduct already purchasedkr_services::loadoutrewarded_referralhttps:
            }
            // function_f05b56(a2);
        } else {
            // function_f05bb0(a2);
        }
    } else {
        v1 = (a3 as i128);
        v28 = (0_i64 as i128);
        v29 = (0_i64 as i128);
        // __asm_movdqu_103(v28);
        // __asm_movups_97(v30, v29);
        if (0_i64 != 0_i64) {
            v31 = v2;
            v32 = 0_i64;
            // function_176e864(&g57, &v31, 1, &v32);
        }
        // function_f05b56(a2);
        // function_cdc6bd((int64_t *)&v1);
    }
    v34 = 0_i64;
    // function_dce586(*(int64_t *)(v34 + 80));
    // function_d1f313(*(int64_t *)(v34 + 88));
    // function_ced24f((int64_t *)(v34 + 96));
    // free((int64_t *)a3);
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xd1e5b9 | size=189B | source=crates/kr-screens/src/social/end_screen/mod.rs:452
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d1e5b9(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut v1: i128 = 0_i128;
    let mut v10: i128 = 0_i128;
    let mut v11: i128 = 0_i128;
    let mut v2: i128 = 0_i128;
    let mut v3: i128 = 0_i128;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i8 = 0_i8;
    let mut v9: i128 = 0_i128;
    v2 = ((v1 as i64) as i128);
    v3 = ((v1 as i64) as i128);
    v4 = 0_i64;
    v5 = v4;
    // function_d1e59c(&v5);
    if (v4 != 0_i64) {
        v6 = 0_i64;
        if (v6 != 0_i64) {
            v5 = v6;
            v7 = 0_i64;
            v8 = (0_i64 as i8);
            v9 = (0_i64 as i128);
            if ((v8 as i64) != 0_i64) {
                v10 = (0_i64 as i128);
            } else {
                v10 = (0_i64 as i128);
            }
            // *(char *)(a2 + (int64_t)&g14) = 1;
            // __asm_ucomisd(v10, v9);
            if ((v8 as i64) != 0_i64) {
                v11 = (0_i64 as i128);
                // *(int64_t *)v7 = 1;
                // *(int64_t *)(v7 + 8) = __asm_movsd_93(v11);
                // *(int64_t *)a3 = a3 + 1;
                return 0_i64;
            }
            // *(int64_t *)a3 = a3 + 1;
            // function_cff5f4(&v5);
        }
    }
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xd1e72d | size=189B | source=crates/kr-screens/src/social/end_screen/mod.rs:452
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d1e72d(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut v1: i128 = 0_i128;
    let mut v10: i128 = 0_i128;
    let mut v11: i128 = 0_i128;
    let mut v2: i128 = 0_i128;
    let mut v3: i128 = 0_i128;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i8 = 0_i8;
    let mut v9: i128 = 0_i128;
    v2 = ((v1 as i64) as i128);
    v3 = ((v1 as i64) as i128);
    v4 = 0_i64;
    v5 = v4;
    // function_d1e710(&v5);
    if (v4 != 0_i64) {
        v6 = 0_i64;
        if (v6 != 0_i64) {
            v5 = v6;
            v7 = 0_i64;
            v8 = (0_i64 as i8);
            v9 = (0_i64 as i128);
            if ((v8 as i64) != 0_i64) {
                v10 = (0_i64 as i128);
            } else {
                v10 = (0_i64 as i128);
            }
            // *(char *)(a2 + (int64_t)&g14) = 1;
            // __asm_ucomisd(v10, v9);
            if ((v8 as i64) != 0_i64) {
                v11 = (0_i64 as i128);
                // *(int64_t *)v7 = 1;
                // *(int64_t *)(v7 + 8) = __asm_movsd_93(v11);
                // *(int64_t *)a3 = a3 + 1;
                return 0_i64;
            }
            // *(int64_t *)a3 = a3 + 1;
            // function_cff9c2(&v5);
        }
    }
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xd1e514 | size=136B | source=crates/kr-screens/src/social/end_screen/mod.rs:474
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d1e514(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i8 = 0_i8;
    v1 = 0_i64;
    v2 = v1;
    // function_d1e59c(&v2);
    if (v1 != 0_i64) {
        // *(char *)(a2 + (int64_t)&g14) = 1;
        v3 = 0_i64;
        if (v3 != 0_i64) {
            v2 = v3;
            v4 = (0_i64 as i8);
            // *(int64_t *)a3 = a3 - 1;
            result = 0_i64;
            if ((v4 as i64) != 0_i64) {
                return result;
            }
        }
    }
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xd1e688 | size=136B | source=crates/kr-screens/src/social/end_screen/mod.rs:474
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d1e688(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i8 = 0_i8;
    v1 = 0_i64;
    v2 = v1;
    // function_d1e710(&v2);
    if (v1 != 0_i64) {
        // *(char *)(a2 + (int64_t)&g14) = 1;
        v3 = 0_i64;
        if (v3 != 0_i64) {
            v2 = v3;
            v4 = (0_i64 as i8);
            // *(int64_t *)a3 = a3 - 1;
            result = 0_i64;
            if ((v4 as i64) != 0_i64) {
                return result;
            }
        }
    }
    return 0_i64;
    0_i64
}

// evidence=native-neighbor | addr=0xd1e59c | size=11B | source=crates/kr-screens/src/social/end_screen/mod.rs:? | panic_locs=0
pub fn sub_d1e59c() {
    todo!()
}

// evidence=ida-playable | addr=0xd1e5a7 | size=18B | source=crates/kr-screens/src/social/end_screen/mod.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_d1e5a7(a1: i64, a2: i64, a3: i64) {
    let _ = sub_d1e5b9(a1, a2, a3);
    crate::social::common::sub_d1b19b();
}

// evidence=ida-playable | addr=0xd1e676 | size=18B | source=crates/kr-screens/src/social/end_screen/mod.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_d1e676(a1: i64, a2: i64, a3: i64) {
    let _ = sub_d1e688(a1, a2, a3);
    crate::social::common::sub_d1b19b();
}

// evidence=native-neighbor | addr=0xd1e710 | size=11B | source=crates/kr-screens/src/social/end_screen/mod.rs:? | panic_locs=0
pub fn sub_d1e710() {
    todo!()
}

// evidence=ida-playable | addr=0xd1e71b | size=18B | source=crates/kr-screens/src/social/end_screen/mod.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_d1e71b(a1: i64, a2: i64, a3: i64) {
    let _ = sub_d1e72d(a1, a2, a3);
    crate::social::common::sub_d1b19b();
}

#[cfg(test)]
mod lifted_end_screen_mod_thunk_tests {
    use super::{sub_d1e5a7, sub_d1e676, sub_d1e71b};

    #[test]
    #[should_panic(expected = "not yet implemented")]
    fn test_d1e5a7_calls_d1e5b9_then_d1b19b() {
        sub_d1e5a7(0, 0, 0);
    }

    #[test]
    #[should_panic(expected = "not yet implemented")]
    fn test_d1e676_calls_d1e688_then_d1b19b() {
        sub_d1e676(0, 0, 0);
    }

    #[test]
    #[should_panic(expected = "not yet implemented")]
    fn test_d1e71b_calls_d1e72d_then_d1b19b() {
        sub_d1e71b(0, 0, 0);
    }
}

// evidence=native-neighbor | addr=0xd46a0e | size=773B | source=crates/kr-screens/src/social/end_screen/mod.rs:? | panic_locs=0
pub fn sub_d46a0e() {
    todo!()
}

// evidence=native-neighbor | addr=0xd556f3 | size=34B | source=crates/kr-screens/src/social/end_screen/mod.rs:? | panic_locs=0
pub fn sub_d556f3() {
    todo!()
}

// evidence=native-neighbor | addr=0xd55715 | size=773B | source=crates/kr-screens/src/social/end_screen/mod.rs:? | panic_locs=0
pub fn sub_d55715() {
    todo!()
}

// evidence=native-neighbor | addr=0xd55a1a | size=5B | source=crates/kr-screens/src/social/end_screen/mod.rs:? | panic_locs=0
pub fn sub_d55a1a() {
    todo!()
}

// evidence=native-neighbor | addr=0xd56488 | size=18B | source=crates/kr-screens/src/social/end_screen/mod.rs:? | panic_locs=0
pub fn sub_d56488() {
    todo!()
}
