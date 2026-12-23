// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-ui/src/atlas.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-hexrays | addr=0x10e1960 | size=517B | source=crates/kr-ui/src/atlas.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_10e1960(mut a1: i64, mut a2: u64) -> i64 {
    let mut si128: i128 = 0_i128;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: u64 = 0_u64;
    let mut v14: u64 = 0_u64;
    let mut v15: u64 = 0_u64;
    let mut v16: u64 = 0_u64;
    let mut v17: i64 = 0_i64;
    let mut v18: u16 = 0_u16;
    let mut v21: i8 = 0_i8;
    let mut v22: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: u64 = 0_u64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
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
                _pc = if (0_i64 < (a2 as i64)) { 1 } else { 2 };
            }
            1 => {
                a2 = (0_i64 as u64);
                _pc = 2;
            }
            2 => {
                // _RAX = a1[13];
                _pc = if (0_i64 != 0_i64) { 3 } else { 19 };
            }
            3 => {
                v4 = 0_i64;
                v29 = 0_i64;
                // _EBP = ~_mm_movemask_epi8(_mm_load_si128(v4));
                v6 = (v4.wrapping_add(1_i64));
                v27 = 0_i64;
                v25 = (0_i64 as u64);
                v24 = 0_i64;
                v7 = 0_i64;
                v8 = v4;
                v26 = v7;
                v9 = v7;
                v28 = v4;
                _pc = 4;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                _pc = if true { 6 } else { 7 };
            }
            6 => {
                si128 = (0_i64 as i128);
                v8 = (v8 as i64).wrapping_sub(80_i64);
                v6 = (v6 as i64).wrapping_add(1_i64) as i64;
                // _EBP = _mm_movemask_epi8(si128);
                _pc = 5;
            }
            7 => {
                // __asm { tzcnt   eax, ebp }
                v11 = (-5_i64.wrapping_mul(0_i64));
                v12 = 0_i64;
                v13 = (0_i64 as u64);
                _pc = if (((v13 as i64) < (a2 as i64)) && (0_i64 != 0_i64)) { 8 } else { 11 };
            }
            8 => {
                v31 = v7;
                v32 = v9;
                v14 = (0_i64 as u64);
                _pc = if ((v25 as i64) <= (v14 as i64)) { 9 } else { 10 };
            }
            9 => {
                panic!("index out of bounds");
                _pc = 10;
            }
            10 => {
                v15 = ((a2 as i64) as u64);
                v30 = 0_i64;
                // sub_3BA5F0(v27 + (unsigned int)(80 * v14), v12[-3].m128i_u32[1]);
                v12 = v30;
                a2 = ((v15 as i64) as u64);
                v4 = v28;
                v9 = v32;
                v7 = v31;
                _pc = 11;
            }
            11 => {
                _pc = if ((v13 as i64) < (a2 as i64)) { 12 } else { 15 };
            }
            12 => {
                v16 = ((-3689348814741910323_i64.wrapping_mul((v4.wrapping_sub(v12)))) as u64);
                v17 = (v29 & ((v16 as i64).wrapping_sub(16_i64)));
                // _BitScanReverse( &v18, _mm_movemask_epi8(_mm_cmpeq_epi8(_mm_loadu_si128((const __m128i *)((char *)v4 + v17)), (__m128i)-1LL)));
                // _R9D = _mm_movemask_epi8(_mm_cmpeq_epi8(_mm_loadu_si128((const __m128i *)((char *)v4 + v16)), (__m128i)-1LL)) | 0x10000;
                // __asm { tzcnt   r9d, r9d }
                v21 = (128_i64 as i8);
                _pc = if ((((v18 as i64) ^ 15_i64).wrapping_add(0_i64)) <= 15_i64) { 13 } else { 14 };
            }
            13 => {
                // a1[12] = ++v24;
                v21 = (-1_i64 as i8);
                _pc = 14;
            }
            14 => {
                // v4->m128i_i8[v16] = v21;
                // v4[1].m128i_i8[v17] = v21;
                // a1[13] = --v9;
                _pc = 15;
            }
            15 => {
                // _RAX = _EBP & (unsigned int)(_EBP - 1);
                // _EBP &= _EBP - 1;
                v7 = (v7 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v7 != 0_i64) { 4 } else { 16 };
            }
            16 => {
                // _RAX = v26;
                v22 = v26;
                _pc = if (v26 != v9) { 17 } else { 18 };
            }
            17 => {
                // ++a1[19];
                v22 = v9;
                _pc = 18;
            }
            18 => {
                _pc = 20;
            }
            19 => {
                v22 = 0_i64;
                _pc = 20;
            }
            20 => {
                return (0_i64.wrapping_sub(v22));
            }
            21 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-hexrays | addr=0x10fddf0 | size=513B | source=crates/kr-ui/src/atlas.rs:?
// attributed_module=kr_ui::atlas | attr_crate=kr-ui | attr_source=crates/kr-ui/src/atlas.rs:291 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_10fddf0(mut a1: i64, mut a2: u64) -> i64 {
    let mut si128: i128 = 0_i128;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: u64 = 0_u64;
    let mut v14: u64 = 0_u64;
    let mut v15: u64 = 0_u64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: u16 = 0_u16;
    let mut v21: i8 = 0_i8;
    let mut v22: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: u64 = 0_u64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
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
                _pc = if (0_i64 < (a2 as i64)) { 1 } else { 2 };
            }
            1 => {
                a2 = (0_i64 as u64);
                _pc = 2;
            }
            2 => {
                // _RAX = a1[13];
                _pc = if (0_i64 != 0_i64) { 3 } else { 19 };
            }
            3 => {
                v4 = 0_i64;
                v29 = 0_i64;
                // _EBP = ~_mm_movemask_epi8(_mm_load_si128(v4));
                v6 = (v4.wrapping_add(1_i64));
                v27 = 0_i64;
                v25 = (0_i64 as u64);
                v24 = 0_i64;
                v7 = 0_i64;
                v8 = v4;
                v26 = v7;
                v9 = v7;
                v28 = v4;
                _pc = 4;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                _pc = if true { 6 } else { 7 };
            }
            6 => {
                si128 = (0_i64 as i128);
                v8 = (v8 as i64).wrapping_sub(56_i64);
                v6 = (v6 as i64).wrapping_add(1_i64) as i64;
                // _EBP = _mm_movemask_epi8(si128);
                _pc = 5;
            }
            7 => {
                // __asm { tzcnt   eax, ebp }
                v11 = (-56_i64.wrapping_mul(0_i64));
                v12 = 0_i64;
                v13 = (0_i64 as u64);
                _pc = if (((v13 as i64) < (a2 as i64)) && (0_i64 != 0_i64)) { 8 } else { 11 };
            }
            8 => {
                v31 = v7;
                v32 = v9;
                v14 = (0_i64 as u64);
                _pc = if ((v25 as i64) <= (v14 as i64)) { 9 } else { 10 };
            }
            9 => {
                panic!("index out of bounds");
                _pc = 10;
            }
            10 => {
                v15 = ((a2 as i64) as u64);
                v30 = 0_i64;
                // sub_3BA5F0(v27 + (unsigned int)(80 * v14), *((unsigned int *)v12 - 11));
                v12 = v30;
                a2 = ((v15 as i64) as u64);
                v4 = v28;
                v9 = v32;
                v7 = v31;
                _pc = 11;
            }
            11 => {
                _pc = if ((v13 as i64) < (a2 as i64)) { 12 } else { 15 };
            }
            12 => {
                v16 = (7905747460161236407_i64.wrapping_mul(((v4.wrapping_sub(v12)).wrapping_shr((3_i64 as u32)))));
                v17 = (v29 & (v16.wrapping_sub(16_i64)));
                // _BitScanReverse( &v18, _mm_movemask_epi8(_mm_cmpeq_epi8(_mm_loadu_si128((const __m128i *)((char *)v4 + v17)), (__m128i)-1LL)));
                // _R9D = _mm_movemask_epi8(_mm_cmpeq_epi8(_mm_loadu_si128((const __m128i *)((char *)v4 + v16)), (__m128i)-1LL)) | 0x10000;
                // __asm { tzcnt   r9d, r9d }
                v21 = (128_i64 as i8);
                _pc = if ((((v18 as i64) ^ 15_i64).wrapping_add(0_i64)) <= 15_i64) { 13 } else { 14 };
            }
            13 => {
                // a1[12] = ++v24;
                v21 = (-1_i64 as i8);
                _pc = 14;
            }
            14 => {
                // v4->m128i_i8[v16] = v21;
                // v4[1].m128i_i8[v17] = v21;
                // a1[13] = --v9;
                _pc = 15;
            }
            15 => {
                // _RAX = _EBP & (unsigned int)(_EBP - 1);
                // _EBP &= _EBP - 1;
                v7 = (v7 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v7 != 0_i64) { 4 } else { 16 };
            }
            16 => {
                // _RAX = v26;
                v22 = v26;
                _pc = if (v26 != v9) { 17 } else { 18 };
            }
            17 => {
                // ++a1[19];
                v22 = v9;
                _pc = 18;
            }
            18 => {
                _pc = 20;
            }
            19 => {
                v22 = 0_i64;
                _pc = 20;
            }
            20 => {
                return (0_i64.wrapping_sub(v22));
            }
            21 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-hexrays | addr=0x10e2130 | size=1242B | source=crates/kr-ui/src/atlas.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_10e2130(mut a1: i64, mut a2: u64) -> i8 {
    let mut ptr: i64 = 0_i64;
    let mut result: i8 = 0_i8;
    let mut si128: i128 = 0_i128;
    let mut v10: i32 = 0_i32;
    let mut v11: f64 = 0.0_f64;
    let mut v12: u64 = 0_u64;
    let mut v13: u64 = 0_u64;
    let mut v14: u64 = 0_u64;
    let mut v15: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: u64 = 0_u64;
    let mut v19: i64 = 0_i64;
    let mut v2: u64 = 0_u64;
    let mut v20: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v25: i128 = 0_i128;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i8 = 0_i8;
    let mut v3: u64 = 0_u64;
    let mut v30: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: u64 = 0_u64;
    let mut v34: u64 = 0_u64;
    let mut v35: i64 = 0_i64;
    let mut v36: u64 = 0_u64;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: u64 = 0_u64;
    let mut v4: bool = false;
    let mut v40: u16 = 0_u16;
    let mut v44: u64 = 0_u64;
    let mut v45: i32 = 0_i32;
    let mut v46: u64 = 0_u64;
    let mut v47: i64 = 0_i64;
    let mut v48: u64 = 0_u64;
    let mut v49: i64 = 0_i64;
    let mut v5: u64 = 0_u64;
    let mut v51: i64 = 0_i64;
    let mut v52: i64 = 0_i64;
    let mut v53: i64 = 0_i64;
    let mut v54: i64 = 0_i64;
    let mut v56: i64 = 0_i64;
    let mut v58: i64 = 0_i64;
    let mut v59: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v60: i64 = 0_i64;
    let mut v61: i64 = 0_i64;
    let mut v62: i64 = 0_i64;
    let mut v63: i64 = 0_i64;
    let mut v64: i64 = 0_i64;
    let mut v65: i64 = 0_i64;
    let mut v66: i64 = 0_i64;
    let mut v67: u64 = 0_u64;
    let mut v68: i64 = 0_i64;
    let mut v69: i64 = 0_i64;
    let mut v70: i64 = 0_i64;
    let mut v71: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: u64 = 0_u64;
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // void (__fastcall **v16)(void *, _QWORD **);
                // __int64 (__fastcall *v55)();
                // __int64 (__fastcall *v57)();
                v48 = ((a2 as i64) as u64);
                v2 = ((0_i64.wrapping_add(1_i64)) as u64);
                v3 = (0_i64 as u64);
                v4 = (0_i64 != 0_i64);
                v5 = (((v2 as i64).wrapping_sub((a2 as i64))) as u64);
                _pc = if (!((v4 as i64) != 0_i64)) { 1 } else { 2 };
            }
            1 => {
                v3 = ((v5 as i64) as u64);
                _pc = 2;
            }
            2 => {
                v6 = 0_i64;
                result = (1_i64 as i8);
                _pc = if (v6 == 0_i64) { 3 } else { 46 };
            }
            3 => {
                v8 = 0_i64;
                v9 = (0_i64 as u64);
                // ++*(_QWORD *)(a1 + 136);
                v10 = (0_i64 as i32);
                v44 = ((v9 as i64) as u64);
                v67 = ((v9 as i64) as u64);
                v45 = ((v10 as i64) as i32);
                v68 = v8;
                v11 = (0_i64 as f64);
                v12 = ((v11 as i64) as u64);
                _pc = if ((v11 as i64) < 0_i64) { 4 } else { 5 };
            }
            4 => {
                v12 = (0_i64 as u64);
                _pc = 5;
            }
            5 => {
                v13 = (-1_i64 as u64);
                _pc = if ((v11 as i64) <= 0_i64) { 6 } else { 7 };
            }
            6 => {
                v13 = ((v12 as i64) as u64);
                _pc = 7;
            }
            7 => {
                v14 = (((v13 as i64).wrapping_sub(0_i64)) as u64);
                _pc = if ((v13 as i64) < 0_i64) { 8 } else { 9 };
            }
            8 => {
                v14 = (0_i64 as u64);
                _pc = 9;
            }
            9 => {
                _pc = if ((0_i64 != 0_i64) && ((v14 as i64) < 10000_i64)) { 10 } else { 11 };
            }
            10 => {
                // _InterlockedIncrement64(&qword_328B1C8);
                _pc = 25;
            }
            11 => {
                // qword_328B188 = (v13 == 0) + v13;
                v15 = 0_i64;
                v69 = v15;
                _pc = if (0_i64 > 1_i64) { 12 } else { 24 };
            }
            12 => {
                v52 = 0_i64;
                v53 = 0_i64;
                v54 = 0_i64;
                // v55 = sub_35E860;
                v56 = 0_i64;
                // v57 = sub_35E860;
                v58 = 0_i64;
                v59 = 0_i64;
                // sub_30D440(v71, &unk_25A15DE, &v52);
                _pc = if (v15 != 0_i64) { 13 } else { 14 };
            }
            13 => {
                v52 = 0_i64;
                v53 = 0_i64;
                v54 = 0_i64;
                // v55 = sub_35E860;
                // sub_30D440(&v49, &unk_2028086, &v52);
                _pc = 15;
            }
            14 => {
                v49 = 0_i64;
                ptr = (0_i64.wrapping_add(1_i64));
                v51 = 0_i64;
                _pc = 15;
            }
            15 => {
                // v70[0] = v71;
                // v70[1] = sub_306CE0;
                // v70[2] = &v49;
                // v70[3] = sub_306CE0;
                v58 = (0_i64.wrapping_add(2_i64));
                v59 = 0_i64;
                v60 = 12_i64;
                v62 = 0_i64;
                v63 = v70;
                v52 = 0_i64;
                v53 = 0_i64;
                v54 = (0_i64.wrapping_add(3_i64));
                // v55 = nullptr;
                v56 = 0_i64;
                // v57 = (__int64 (__fastcall *)())(&off_18 + 1);
                v61 = 154618822657_i64;
                // v16 = (void (__fastcall **)(void *, _QWORD **))&unk_31FB288;
                _pc = if (0_i64 == 2_i64) { 16 } else { 17 };
            }
            16 => {
                // v16 = (void (__fastcall **)(void *, _QWORD **))off_32859D8;
                _pc = 17;
            }
            17 => {
                v17 = 0_i64;
                _pc = if (0_i64 == 2_i64) { 18 } else { 19 };
            }
            18 => {
                v17 = 0_i64;
                _pc = 19;
            }
            19 => {
                // v16[4](v17, &v52);
                _pc = if (v49 != 0_i64) { 20 } else { 21 };
            }
            20 => {
                // free(ptr);
                _pc = 21;
            }
            21 => {
                _pc = if (0_i64 != 0_i64) { 22 } else { 23 };
            }
            22 => {
                // free(v71[1]);
                _pc = 23;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                v18 = ((v44 as i64) as u64);
                _pc = if (v8 != 0_i64) { 26 } else { 43 };
            }
            26 => {
                v19 = 0_i64;
                v20 = 0_i64;
                // _EBP = ~_mm_movemask_epi8(_mm_load_si128(v19));
                v22 = (v19.wrapping_add(1_i64));
                v23 = 0_i64;
                // _RCX = *(_QWORD *)(a1 + 8);
                v64 = 0_i64;
                v46 = (0_i64 as u64);
                result = (0_i64 as i8);
                v25 = (-1_i64 as i128);
                v26 = v19;
                v27 = v8;
                _pc = 27;
            }
            27 => {
                _pc = 28;
            }
            28 => {
                _pc = if true { 29 } else { 30 };
            }
            29 => {
                si128 = (0_i64 as i128);
                v26 = (v26 as i64).wrapping_sub(80_i64);
                v22 = (v22 as i64).wrapping_add(1_i64) as i64;
                // _EBP = _mm_movemask_epi8(si128);
                _pc = 28;
            }
            30 => {
                // __asm { tzcnt   ecx, ebp }
                v32 = (-5_i64.wrapping_mul(0_i64));
                v33 = (((v18 as i64).wrapping_sub(0_i64)) as u64);
                v34 = (0_i64 as u64);
                _pc = if ((v18 as i64) >= 0_i64) { 31 } else { 32 };
            }
            31 => {
                v34 = ((v33 as i64) as u64);
                _pc = 32;
            }
            32 => {
                _pc = if ((v34 as i64) >= (v48 as i64)) { 33 } else { 41 };
            }
            33 => {
                v47 = v27;
                v35 = 0_i64;
                _pc = if (0_i64 == 1_i64) { 34 } else { 37 };
            }
            34 => {
                v65 = v23;
                v66 = v8;
                v36 = (0_i64 as u64);
                _pc = if ((v46 as i64) <= (v36 as i64)) { 35 } else { 36 };
            }
            35 => {
                panic!("index out of bounds");
                _pc = 36;
            }
            36 => {
                v37 = v19;
                v38 = v20;
                // sub_3BA5F0(v64 + (unsigned int)(80 * v36), v35[-3].m128i_u32[1]);
                v18 = ((v44 as i64) as u64);
                v20 = v38;
                v19 = v37;
                v8 = v66;
                v23 = v65;
                v25 = (-1_i64 as i128);
                _pc = 37;
            }
            37 => {
                v39 = ((v20 & ((-3689348814741910323_i64.wrapping_mul((v19.wrapping_sub(v35)))).wrapping_sub(16_i64))) as u64);
                // _BitScanReverse( &v40, _mm_movemask_epi8(_mm_cmpeq_epi8(_mm_loadu_si128((const __m128i *)((char *)v19 + v39)), v25)));
                // _ESI = _mm_movemask_epi8( _mm_cmpeq_epi8( _mm_loadu_si128((const __m128i *)((char *)v19 - 0x3333333333333333LL * (v19 - v35))), v25)) | 0...
                // __asm { tzcnt   esi, esi }
                v29 = (128_i64 as i8);
                _pc = if ((((v40 as i64) ^ 15_i64).wrapping_add(0_i64)) <= 15_i64) { 38 } else { 39 };
            }
            38 => {
                v23 = (v23 as i64).wrapping_add(1_i64) as i64;
                v28 = a1;
                // *(_QWORD *)(a1 + 96) = v23;
                v29 = (-1_i64 as i8);
                _pc = 40;
            }
            39 => {
                v28 = a1;
                _pc = 40;
            }
            40 => {
                v30 = v47;
                // v19->m128i_i8[0xCCCCCCCCCCCCCCCDLL * (v19 - v35)] = v29;
                // v19[1].m128i_i8[v39] = v29;
                v27 = (v30.wrapping_sub(1_i64));
                // *(_QWORD *)(v28 + 104) = v27;
                result = (1_i64 as i8);
                _pc = 41;
            }
            41 => {
                // _RCX = _EBP & (unsigned int)(_EBP - 1);
                // _EBP &= _EBP - 1;
                v8 = (v8 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v8 != 0_i64) { 27 } else { 42 };
            }
            42 => {
                _pc = 45;
            }
            43 => {
                return (0_i64 as i8);
            }
            44 => {
                _pc = 45;
            }
            45 => {
                _pc = 46;
            }
            46 => {
                return ((result as i64) as i8);
            }
            47 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i8
}

// evidence=ida-hexrays | addr=0x10fe000 | size=1238B | source=crates/kr-ui/src/atlas.rs:?
// attributed_module=kr_ui::atlas | attr_crate=kr-ui | attr_source=crates/kr-ui/src/atlas.rs:350 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_10fe000(mut a1: i64, mut a2: u64) -> i8 {
    let mut ptr: i64 = 0_i64;
    let mut result: i8 = 0_i8;
    let mut si128: i128 = 0_i128;
    let mut v10: i32 = 0_i32;
    let mut v11: f64 = 0.0_f64;
    let mut v12: u64 = 0_u64;
    let mut v13: u64 = 0_u64;
    let mut v14: u64 = 0_u64;
    let mut v15: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: u64 = 0_u64;
    let mut v19: i64 = 0_i64;
    let mut v2: u64 = 0_u64;
    let mut v20: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v25: i128 = 0_i128;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i8 = 0_i8;
    let mut v3: u64 = 0_u64;
    let mut v30: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: u64 = 0_u64;
    let mut v34: u64 = 0_u64;
    let mut v35: i64 = 0_i64;
    let mut v36: u64 = 0_u64;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v4: bool = false;
    let mut v40: i64 = 0_i64;
    let mut v41: u16 = 0_u16;
    let mut v45: u64 = 0_u64;
    let mut v46: i32 = 0_i32;
    let mut v47: u64 = 0_u64;
    let mut v48: i64 = 0_i64;
    let mut v49: u64 = 0_u64;
    let mut v5: u64 = 0_u64;
    let mut v50: i64 = 0_i64;
    let mut v52: i64 = 0_i64;
    let mut v53: i64 = 0_i64;
    let mut v54: i64 = 0_i64;
    let mut v55: i64 = 0_i64;
    let mut v57: i64 = 0_i64;
    let mut v59: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v60: i64 = 0_i64;
    let mut v61: i64 = 0_i64;
    let mut v62: i64 = 0_i64;
    let mut v63: i64 = 0_i64;
    let mut v64: i64 = 0_i64;
    let mut v65: i64 = 0_i64;
    let mut v66: i64 = 0_i64;
    let mut v67: i64 = 0_i64;
    let mut v68: u64 = 0_u64;
    let mut v69: i64 = 0_i64;
    let mut v70: i64 = 0_i64;
    let mut v71: i64 = 0_i64;
    let mut v72: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: u64 = 0_u64;
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // void (__fastcall **v16)(void *, _QWORD **);
                // __int64 (__fastcall *v56)();
                // __int64 (__fastcall *v58)();
                v49 = ((a2 as i64) as u64);
                v2 = ((0_i64.wrapping_add(1_i64)) as u64);
                v3 = (0_i64 as u64);
                v4 = (0_i64 != 0_i64);
                v5 = (((v2 as i64).wrapping_sub((a2 as i64))) as u64);
                _pc = if (!((v4 as i64) != 0_i64)) { 1 } else { 2 };
            }
            1 => {
                v3 = ((v5 as i64) as u64);
                _pc = 2;
            }
            2 => {
                v6 = 0_i64;
                result = (1_i64 as i8);
                _pc = if (v6 == 0_i64) { 3 } else { 46 };
            }
            3 => {
                v8 = 0_i64;
                v9 = (0_i64 as u64);
                // ++*(_QWORD *)(a1 + 136);
                v10 = (0_i64 as i32);
                v45 = ((v9 as i64) as u64);
                v68 = ((v9 as i64) as u64);
                v46 = ((v10 as i64) as i32);
                v69 = v8;
                v11 = (0_i64 as f64);
                v12 = ((v11 as i64) as u64);
                _pc = if ((v11 as i64) < 0_i64) { 4 } else { 5 };
            }
            4 => {
                v12 = (0_i64 as u64);
                _pc = 5;
            }
            5 => {
                v13 = (-1_i64 as u64);
                _pc = if ((v11 as i64) <= 0_i64) { 6 } else { 7 };
            }
            6 => {
                v13 = ((v12 as i64) as u64);
                _pc = 7;
            }
            7 => {
                v14 = (((v13 as i64).wrapping_sub(0_i64)) as u64);
                _pc = if ((v13 as i64) < 0_i64) { 8 } else { 9 };
            }
            8 => {
                v14 = (0_i64 as u64);
                _pc = 9;
            }
            9 => {
                _pc = if ((0_i64 != 0_i64) && ((v14 as i64) < 10000_i64)) { 10 } else { 11 };
            }
            10 => {
                // _InterlockedIncrement64(&qword_328B1C8);
                _pc = 25;
            }
            11 => {
                // qword_328B188 = (v13 == 0) + v13;
                v15 = 0_i64;
                v70 = v15;
                _pc = if (0_i64 > 1_i64) { 12 } else { 24 };
            }
            12 => {
                v53 = 0_i64;
                v54 = 0_i64;
                v55 = 0_i64;
                // v56 = sub_35E860;
                v57 = 0_i64;
                // v58 = sub_35E860;
                v59 = 0_i64;
                v60 = 0_i64;
                // sub_30D440(v72, &unk_25A15DE, &v53);
                _pc = if (v15 != 0_i64) { 13 } else { 14 };
            }
            13 => {
                v53 = 0_i64;
                v54 = 0_i64;
                v55 = 0_i64;
                // v56 = sub_35E860;
                // sub_30D440(&v50, &unk_2028086, &v53);
                _pc = 15;
            }
            14 => {
                v50 = 0_i64;
                ptr = (0_i64.wrapping_add(1_i64));
                v52 = 0_i64;
                _pc = 15;
            }
            15 => {
                // v71[0] = v72;
                // v71[1] = sub_306CE0;
                // v71[2] = &v50;
                // v71[3] = sub_306CE0;
                v59 = (0_i64.wrapping_add(2_i64));
                v60 = 0_i64;
                v61 = 12_i64;
                v63 = 0_i64;
                v64 = v71;
                v53 = 0_i64;
                v54 = 0_i64;
                v55 = (0_i64.wrapping_add(3_i64));
                // v56 = nullptr;
                v57 = 0_i64;
                // v58 = (__int64 (__fastcall *)())(&off_18 + 1);
                v62 = 154618822657_i64;
                // v16 = (void (__fastcall **)(void *, _QWORD **))&unk_31FB288;
                _pc = if (0_i64 == 2_i64) { 16 } else { 17 };
            }
            16 => {
                // v16 = (void (__fastcall **)(void *, _QWORD **))off_32859D8;
                _pc = 17;
            }
            17 => {
                v17 = 0_i64;
                _pc = if (0_i64 == 2_i64) { 18 } else { 19 };
            }
            18 => {
                v17 = 0_i64;
                _pc = 19;
            }
            19 => {
                // v16[4](v17, &v53);
                _pc = if (v50 != 0_i64) { 20 } else { 21 };
            }
            20 => {
                // free(ptr);
                _pc = 21;
            }
            21 => {
                _pc = if (0_i64 != 0_i64) { 22 } else { 23 };
            }
            22 => {
                // free(v72[1]);
                _pc = 23;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                v18 = ((v45 as i64) as u64);
                _pc = if (v8 != 0_i64) { 26 } else { 43 };
            }
            26 => {
                v19 = 0_i64;
                v20 = 0_i64;
                // _EBP = ~_mm_movemask_epi8(_mm_load_si128(v19));
                v22 = (v19.wrapping_add(1_i64));
                v23 = 0_i64;
                // _RCX = *(_QWORD *)(a1 + 8);
                v65 = 0_i64;
                v47 = (0_i64 as u64);
                result = (0_i64 as i8);
                v25 = (-1_i64 as i128);
                v26 = v19;
                v27 = v8;
                _pc = 27;
            }
            27 => {
                _pc = 28;
            }
            28 => {
                _pc = if true { 29 } else { 30 };
            }
            29 => {
                si128 = (0_i64 as i128);
                v26 = (v26 as i64).wrapping_sub(56_i64);
                v22 = (v22 as i64).wrapping_add(1_i64) as i64;
                // _EBP = _mm_movemask_epi8(si128);
                _pc = 28;
            }
            30 => {
                // __asm { tzcnt   ecx, ebp }
                v32 = (-56_i64.wrapping_mul(0_i64));
                v33 = (((v18 as i64).wrapping_sub(0_i64)) as u64);
                v34 = (0_i64 as u64);
                _pc = if ((v18 as i64) >= 0_i64) { 31 } else { 32 };
            }
            31 => {
                v34 = ((v33 as i64) as u64);
                _pc = 32;
            }
            32 => {
                _pc = if ((v34 as i64) >= (v49 as i64)) { 33 } else { 41 };
            }
            33 => {
                v48 = v27;
                v35 = 0_i64;
                _pc = if (0_i64 == 1_i64) { 34 } else { 37 };
            }
            34 => {
                v66 = v23;
                v67 = v8;
                v36 = (0_i64 as u64);
                _pc = if ((v47 as i64) <= (v36 as i64)) { 35 } else { 36 };
            }
            35 => {
                panic!("index out of bounds");
                _pc = 36;
            }
            36 => {
                v37 = v19;
                v38 = v20;
                // sub_3BA5F0(v65 + (unsigned int)(80 * v36), *((unsigned int *)v35 - 11));
                v18 = ((v45 as i64) as u64);
                v20 = v38;
                v19 = v37;
                v8 = v67;
                v23 = v66;
                v25 = (-1_i64 as i128);
                _pc = 37;
            }
            37 => {
                v39 = (7905747460161236407_i64.wrapping_mul(((v19.wrapping_sub(v35)).wrapping_shr((3_i64 as u32)))));
                v40 = (v20 & (v39.wrapping_sub(16_i64)));
                // _BitScanReverse( &v41, _mm_movemask_epi8(_mm_cmpeq_epi8(_mm_loadu_si128((const __m128i *)((char *)v19 + v40)), v25)));
                // _ESI = _mm_movemask_epi8(_mm_cmpeq_epi8(_mm_loadu_si128((const __m128i *)((char *)v19 + v39)), v25)) | 0x10000;
                // __asm { tzcnt   esi, esi }
                v29 = (128_i64 as i8);
                _pc = if ((((v41 as i64) ^ 15_i64).wrapping_add(0_i64)) <= 15_i64) { 38 } else { 39 };
            }
            38 => {
                v23 = (v23 as i64).wrapping_add(1_i64) as i64;
                v28 = a1;
                // *(_QWORD *)(a1 + 96) = v23;
                v29 = (-1_i64 as i8);
                _pc = 40;
            }
            39 => {
                v28 = a1;
                _pc = 40;
            }
            40 => {
                v30 = v48;
                // v19->m128i_i8[v39] = v29;
                // v19[1].m128i_i8[v40] = v29;
                v27 = (v30.wrapping_sub(1_i64));
                // *(_QWORD *)(v28 + 104) = v27;
                result = (1_i64 as i8);
                _pc = 41;
            }
            41 => {
                // _RCX = _EBP & (unsigned int)(_EBP - 1);
                // _EBP &= _EBP - 1;
                v8 = (v8 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v8 != 0_i64) { 27 } else { 42 };
            }
            42 => {
                _pc = 45;
            }
            43 => {
                return (0_i64 as i8);
            }
            44 => {
                _pc = 45;
            }
            45 => {
                _pc = 46;
            }
            46 => {
                return ((result as i64) as i8);
            }
            47 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i8
}

// evidence=native-exact | addr=0x10e28d0 | size=1098B | source=crates/kr-ui/src/atlas.rs:463 | panic_locs=8
// attributed_module=kr_ui::atlas | attr_crate=kr-ui | attr_source=crates/kr-ui/src/atlas.rs:463 | confidence=high
pub fn sub_10e28d0() {
    todo!()
}

// evidence=ida-hexrays | addr=0x10e1b70 | size=1472B | source=crates/kr-ui/src/atlas.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_10e1b70(mut a1: i64, mut a2: i64, mut a3: i32, mut a4: i32) {
    let mut ptr: i64 = 0_i64;
    let mut v10: u64 = 0_u64;
    let mut v11: i128 = 0_i128;
    let mut v12: i32 = 0_i32;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i128 = 0_i128;
    let mut v16: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
    let mut v18: i32 = 0_i32;
    let mut v19: i64 = 0_i64;
    let mut v20: f64 = 0.0_f64;
    let mut v21: u64 = 0_u64;
    let mut v22: u64 = 0_u64;
    let mut v23: u64 = 0_u64;
    let mut v24: i32 = 0_i32;
    let mut v25: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v30: i32 = 0_i32;
    let mut v31: i128 = 0_i128;
    let mut v32: u64 = 0_u64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v4: u32 = 0_u32;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i64 = 0_i64;
    let mut v44: i64 = 0_i64;
    let mut v45: i64 = 0_i64;
    let mut v46: i64 = 0_i64;
    let mut v47: i64 = 0_i64;
    let mut v49: i128 = 0_i128;
    let mut v5: u32 = 0_u32;
    let mut v50: i64 = 0_i64;
    let mut v51: i64 = 0_i64;
    let mut v52: i64 = 0_i64;
    let mut v53: u64 = 0_u64;
    let mut v54: i64 = 0_i64;
    let mut v55: i64 = 0_i64;
    let mut v56: i64 = 0_i64;
    let mut v57: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i16 = 0_i16;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // void (__fastcall **v26)(void *, _QWORD **);
                // __int64 (__fastcall *v36)();
                // __int64 (__fastcall *v38)();
                _pc = if (0_i64 >= 0_i64) { 1 } else { 2 };
            }
            1 => {
                // *(_DWORD *)a1 = 0;
                _pc = 57;
            }
            2 => {
                v4 = (((a3 as i64).wrapping_add(2_i64)) as u32);
                _pc = if (((a3 as i64).wrapping_add(2_i64)) < 2_i64) { 3 } else { 4 };
            }
            3 => {
                v4 = (1_i64 as u32);
                _pc = 4;
            }
            4 => {
                v5 = (((a4 as i64).wrapping_add(2_i64)) as u32);
                _pc = if (((a4 as i64).wrapping_add(2_i64)) < 2_i64) { 5 } else { 6 };
            }
            5 => {
                v5 = (1_i64 as u32);
                _pc = 6;
            }
            6 => {
                v28 = 0_i64;
                v52 = a2;
                v32 = (0_i64 as u64);
                _pc = if ((v32 as i64) != 0_i64) { 7 } else { 17 };
            }
            7 => {
                v6 = (80_i64.wrapping_mul((v32 as i64)));
                v7 = (0_i64 as i16);
                v8 = v28;
                _pc = 8;
            }
            8 => {
                _pc = if true { 9 } else { 16 };
            }
            9 => {
                // sub_3BA830(&v33, v8, v4, v5);
                _pc = if (v33 != 0_i64) { 10 } else { 12 };
            }
            10 => {
                _pc = 16;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                v7 = (v7 as i64).wrapping_add(1_i64) as i16;
                v8 = (v8 as i64).wrapping_add(80_i64);
                v6 = (v6 as i64).wrapping_sub(80_i64);
                _pc = if (v6 == 0_i64) { 13 } else { 15 };
            }
            13 => {
                _pc = 18;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                _pc = 8;
            }
            16 => {
                v24 = (((((v34 as u64) >> 32) as i64).wrapping_add(1_i64)) as i32);
                // *(_QWORD *)(a1 + 4) = _mm_add_epi32( _mm_loadl_epi64((const __m128i *)((char *)&v33 + 4)), (__m128i)xmmword_1FA8E90).m128i_u64[0];
                // *(_WORD *)(a1 + 12) = v7;
                // *(_DWORD *)(a1 + 16) = v24;
                // *(_DWORD *)a1 = 1;
                _pc = 56;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                v9 = v52;
                v10 = ((v32 as i64) as u64);
                _pc = if ((v32 as i64) >= 0_i64) { 19 } else { 20 };
            }
            19 => {
                // *(_DWORD *)a1 = 0;
                _pc = 55;
            }
            20 => {
                // ptr[0] = nullptr;
                // ptr[1] = &dword_0 + 2;
                v49 = (0_i64 as i128);
                // v50[0] = &dword_0 + 2;
                // v50[1] = nullptr;
                // *(_QWORD *)((char *)&v51[1] + 4) = 0xFFFF080008000800LL;
                // BYTE2(v51[3]) = 0;
                // v51[0] = 0x100000001LL;
                // HIDWORD(v51[2]) = 0x8000000;
                // LOWORD(v51[3]) = 1;
                // LODWORD(v51[1]) = 0;
                // sub_3BA830(&v33, ptr, v4, v5);
                _pc = if (v33 != 0_i64) { 21 } else { 49 };
            }
            21 => {
                v11 = (0_i64 as i128);
                v12 = ((((v34 as u64) >> 32) as i64) as i32);
                _pc = if ((v32 as i64) == 0_i64) { 22 } else { 23 };
            }
            22 => {
                v31 = ((v11 as i64) as i128);
                // sub_1DD420(v9);
                v11 = (0_i64 as i128);
                v28 = 0_i64;
                _pc = 23;
            }
            23 => {
                v13 = (80_i64.wrapping_mul((v32 as i64)));
                v14 = (((v14 as i64) & !0xFFFF_i64) | (((v32 as i64).wrapping_add(1_i64)) & 0xFFFF_i64));
                // *(_OWORD *)(v28 + v13 + 64) = *(_OWORD *)&v51[2];
                v15 = (0_i64 as i128);
                v16 = ((v49 as i64) as i128);
                v17 = (0_i64 as i128);
                // *(_OWORD *)(v28 + v13 + 48) = *(_OWORD *)v51;
                // *(_OWORD *)(v28 + v13 + 32) = v17;
                // *(_OWORD *)(v28 + v13 + 16) = v16;
                // *(_OWORD *)(v28 + v13) = v15;
                // v9[2] = v10 + 1;
                // v9[16] = v10 + 1;
                // v9[27] = v9[26];
                _pc = if ((v10 as i64) != 0_i64) { 24 } else { 47 };
            }
            24 => {
                v31 = ((v11 as i64) as i128);
                v18 = (0_i64 as i32);
                v19 = 0_i64;
                v53 = (((v10 as i64).wrapping_add(1_i64)) as u64);
                v30 = ((v18 as i64) as i32);
                v54 = v19;
                v20 = (0_i64 as f64);
                v21 = ((v20 as i64) as u64);
                _pc = if ((v20 as i64) < 0_i64) { 25 } else { 26 };
            }
            25 => {
                v21 = (0_i64 as u64);
                _pc = 26;
            }
            26 => {
                v22 = (-1_i64 as u64);
                _pc = if ((v20 as i64) <= 0_i64) { 27 } else { 28 };
            }
            27 => {
                v22 = ((v21 as i64) as u64);
                _pc = 28;
            }
            28 => {
                v23 = (((v22 as i64).wrapping_sub(0_i64)) as u64);
                _pc = if ((v22 as i64) < 0_i64) { 29 } else { 30 };
            }
            29 => {
                v23 = (0_i64 as u64);
                _pc = 30;
            }
            30 => {
                _pc = if ((0_i64 != 0_i64) && ((v23 as i64) < 10000_i64)) { 31 } else { 32 };
            }
            31 => {
                // _InterlockedIncrement64(&qword_328B1C0);
                _pc = 46;
            }
            32 => {
                // qword_328B180 = (v22 == 0) + v22;
                v25 = 0_i64;
                v55 = v25;
                _pc = if (0_i64 > 1_i64) { 33 } else { 45 };
            }
            33 => {
                v33 = 0_i64;
                v34 = 0_i64;
                v35 = 0_i64;
                // v36 = sub_35E860;
                v37 = (v9.wrapping_add(14_i64));
                // v38 = sub_35E860;
                v39 = 0_i64;
                v40 = 0_i64;
                // sub_30D440(v57, &unk_2028858, &v33);
                _pc = if (v25 != 0_i64) { 34 } else { 35 };
            }
            34 => {
                v33 = 0_i64;
                v34 = 0_i64;
                v35 = 0_i64;
                // v36 = sub_35E860;
                // sub_30D440(&v45, &unk_2028086, &v33);
                _pc = 36;
            }
            35 => {
                v45 = 0_i64;
                v46 = (0_i64.wrapping_add(1_i64));
                v47 = 0_i64;
                _pc = 36;
            }
            36 => {
                // v56[0] = v57;
                // v56[1] = sub_306CE0;
                // v56[2] = &v45;
                // v56[3] = sub_306CE0;
                v39 = (0_i64.wrapping_add(2_i64));
                v40 = 0_i64;
                v41 = 12_i64;
                v43 = 0_i64;
                v44 = v56;
                v33 = 0_i64;
                v34 = 0_i64;
                v35 = (0_i64.wrapping_add(3_i64));
                // v36 = nullptr;
                v37 = 0_i64;
                // v38 = (__int64 (__fastcall *)())(&off_18 + 1);
                v42 = 154618822657_i64;
                // v26 = (void (__fastcall **)(void *, _QWORD **))&unk_31FB288;
                _pc = if (0_i64 == 2_i64) { 37 } else { 38 };
            }
            37 => {
                // v26 = (void (__fastcall **)(void *, _QWORD **))off_32859D8;
                _pc = 38;
            }
            38 => {
                v27 = 0_i64;
                _pc = if (0_i64 == 2_i64) { 39 } else { 40 };
            }
            39 => {
                v27 = 0_i64;
                _pc = 40;
            }
            40 => {
                // v26[4](v27, &v33);
                _pc = if (v45 != 0_i64) { 41 } else { 42 };
            }
            41 => {
                // free(v46);
                _pc = 42;
            }
            42 => {
                _pc = if (0_i64 != 0_i64) { 43 } else { 44 };
            }
            43 => {
                // free(v57[1]);
                _pc = 44;
            }
            44 => {
                v14 = 0_i64;
                _pc = 45;
            }
            45 => {
                _pc = 46;
            }
            46 => {
                v11 = (0_i64 as i128);
                _pc = 48;
            }
            47 => {
                v14 = (((v14 as i64) & !0xFFFF_i64) | (1_i64 & 0xFFFF_i64));
                _pc = 48;
            }
            48 => {
                // *(_QWORD *)(a1 + 4) = _mm_add_epi32(v11, (__m128i)xmmword_1FA8E90).m128i_u64[0];
                // *(_WORD *)(a1 + 12) = v14 - 1;
                // *(_DWORD *)(a1 + 16) = v12 + 1;
                // *(_DWORD *)a1 = 1;
                _pc = 54;
            }
            49 => {
                // *(_DWORD *)a1 = 0;
                _pc = if (0_i64 != 0_i64) { 50 } else { 51 };
            }
            50 => {
                // free(ptr[1]);
                _pc = 51;
            }
            51 => {
                _pc = if (0_i64 != 0_i64) { 52 } else { 53 };
            }
            52 => {
                // free(v50[0]);
                _pc = 53;
            }
            53 => {
                _pc = 54;
            }
            54 => {
                _pc = 55;
            }
            55 => {
                _pc = 56;
            }
            56 => {
                _pc = 57;
            }
            57 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-hexrays | addr=0x10e2610 | size=645B | source=crates/kr-ui/src/atlas.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_10e2610(mut a1: i64) {
    let mut ptr: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v2: f64 = 0.0_f64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v3: u64 = 0_u64;
    let mut v4: u64 = 0_u64;
    let mut v5: u64 = 0_u64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    // void (__fastcall **v9)(void *, _QWORD **);
    // __int64 (__fastcall *v17)();
    // __int64 (__fastcall *v19)();
    v2 = (0_i64 as f64);
    v3 = ((v2 as i64) as u64);
    if ((v2 as i64) < 0_i64) {
        v3 = (0_i64 as u64);
    }
    v4 = (-1_i64 as u64);
    if ((v2 as i64) <= 0_i64) {
        v4 = ((v3 as i64) as u64);
    }
    v5 = (((v4 as i64).wrapping_sub(0_i64)) as u64);
    if ((v4 as i64) < 0_i64) {
        v5 = (0_i64 as u64);
    }
    if ((0_i64 != 0_i64) && ((v5 as i64) < 10000_i64)) {
        // _InterlockedIncrement64(&qword_328B1C0);
    } else {
        // qword_328B180 = (v4 == 0) + v4;
        v6 = 0_i64;
        v26 = v6;
        if (0_i64 > 1_i64) {
            v7 = 0_i64;
            // v27[0] = *(_QWORD *)*a1 - 1LL;
            v8 = 0_i64;
            v14 = 0_i64;
            v15 = 0_i64;
            v16 = v27;
            // v17 = sub_35E860;
            v18 = v7;
            // v19 = sub_35E860;
            v20 = v8;
            v21 = 0_i64;
            // sub_30D440(v28, &unk_20287C0, &v14);
            if (v6 != 0_i64) {
                v14 = 0_i64;
                v15 = 0_i64;
                v16 = 0_i64;
                // v17 = sub_35E860;
                // sub_30D440(&v11, &unk_2028086, &v14);
            } else {
                v11 = 0_i64;
                ptr = (0_i64.wrapping_add(1_i64));
                v13 = 0_i64;
            }
            // v27[0] = v28;
            // v27[1] = sub_306CE0;
            // v27[2] = &v11;
            // v27[3] = sub_306CE0;
            v20 = 2_i64;
            v21 = 0_i64;
            v22 = 12_i64;
            v24 = 0_i64;
            v25 = v27;
            v14 = 0_i64;
            v15 = 0_i64;
            v16 = (0_i64.wrapping_add(3_i64));
            // v17 = nullptr;
            v18 = 0_i64;
            // v19 = (__int64 (__fastcall *)())(&off_18 + 1);
            v23 = 154618822657_i64;
            // v9 = (void (__fastcall **)(void *, _QWORD **))&unk_31FB288;
            if (0_i64 == 2_i64) {
                // v9 = (void (__fastcall **)(void *, _QWORD **))off_32859D8;
            }
            v10 = 0_i64;
            if (0_i64 == 2_i64) {
                v10 = 0_i64;
            }
            // v9[4](v10, &v14);
            if (v11 != 0_i64) {
                // free(ptr);
            }
            if (0_i64 != 0_i64) {
                // free(v28[1]);
            }
        }
    }
}

// evidence=ida-hexrays | addr=0x10e28a0 | size=40B | source=crates/kr-ui/src/atlas.rs:?
pub fn sub_10e28a0(a1: i64) {
    extern "C" {
        fn free(ptr: *mut core::ffi::c_void);
    }
    let p = a1 as usize as *const u8;
    unsafe {
        if *(p as *const u64) != 0 {
            free(*(p.add(8) as *const *mut core::ffi::c_void));
        }
        if *(p.add(24) as *const u64) != 0 {
            free(*(p.add(32) as *const *mut core::ffi::c_void));
        }
    }
}

#[cfg(test)]
mod atlas_lifted_tests {
    use super::*;

    #[test]
    fn test_10e28a0_frees_allocated_buffers() {
        extern "C" {
            fn malloc(size: usize) -> *mut core::ffi::c_void;
        }
        unsafe {
            let p1 = malloc(32);
            let p2 = malloc(64);
            assert!(!p1.is_null() && !p2.is_null());
            let mut state = [0_u64; 5];
            state[0] = 32;
            state[1] = p1 as usize as u64;
            state[3] = 64;
            state[4] = p2 as usize as u64;
            sub_10e28a0(state.as_ptr() as usize as i64);

            // Zero capacities must not touch pointers
            let zero_state = [0_u64, 0xDEAD_BEEF, 0, 0, 0xCAFE_BABE];
            sub_10e28a0(zero_state.as_ptr() as usize as i64);
        }
    }
}
