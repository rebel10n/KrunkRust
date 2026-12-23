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

// split-locals | addr=0x12fb700 | source=crates/kr-ui/src/text.rs:396 | blocks=62 | chunks=2
#[allow(dead_code)]
struct Locals12FB700 {
    a1: i64,
    a2: i64,
    a3: u64,
    i: i64,
    v10: i64,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: u128,
    v15: i64,
    v16: u64,
    v17: i64,
    v18: i64,
    v19: i128,
    v20: i128,
    v22: u64,
    v23: i128,
    v25: i64,
    v26: i64,
    v27: u64,
    v29: i64,
    v30: i64,
    v31: i64,
    v32: u64,
    v33: i8,
    v34: i64,
    v35: i64,
    v4: u64,
    v6: i64,
    v7: i64,
    v8: i64,
    v9: u64,
    _ret: i64,
}

// split-helper 1/2 | addr=0x12fb700 | source=crates/kr-ui/src/text.rs:396 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12fb700_part0(l: &mut Locals12FB700, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v4 = ((l.a1.wrapping_add(2_i64)) as u64);
            return Some(if ((l.v4 as i64) >= 9223372036854775807_i64) { 1 } else { 2 });
        }
        1 => {
            let _ = sub_172700(&[0_i64]);
            return Some(2);
        }
        2 => {
            let _ = ((l.a1.wrapping_add(2_i64)), ((l.v4 as i64).wrapping_add(1_i64)));
            return Some(if ((l.a3 as i64) > 16_i64) { 3 } else { 14 });
        }
        3 => {
            l.v8 = 2611923443488327891_i64;
            l.v7 = 1376283091369227076_i64;
            let _ = (0_i64, ((l.a3 as i64).wrapping_sub(17_i64)));
            return Some(if ((((l.a3 as i64).wrapping_sub(17_i64)).wrapping_shr((4_i64 as u32))) != 0_i64) { 4 } else { 10 });
        }
        4 => {
            l.v9 = ((((((l.a3 as i64).wrapping_sub(17_i64)).wrapping_shr((4_i64 as u32))).wrapping_add(1_i64)) & -2_i64) as u64);
            l.v10 = l.a2;
            return Some(5);
        }
        5 => {
            l.v8 = (((l.v10 ^ l.v8).wrapping_mul(((l.v10.wrapping_add(1_i64)) ^ -6626703657320631856_i64))) ^ (((l.v10 ^ l.v8).wrapping_mul(((l.v10.wrapping_add(1_i64)) ^ -6626703657320631856_i64))).wrapping_shr((64_i64 as u32))));
            l.v11 = ((l.v10.wrapping_add(2_i64)) ^ l.v7);
            l.v12 = (l.v10.wrapping_add(3_i64));
            l.v10 = (l.v10 as i64).wrapping_add(4_i64);
            l.v7 = ((l.v11.wrapping_mul((l.v12 ^ -6626703657320631856_i64))) ^ ((l.v11.wrapping_mul((l.v12 ^ -6626703657320631856_i64))).wrapping_shr((64_i64 as u32))));
            l.v9 = ((l.v9 as i64).wrapping_sub(2_i64) as u64);
            return Some(if ((l.v9 as i64) != 0_i64) { 5 } else { 6 });
        }
        6 => {
            return Some(if ((0_i64 & 16_i64) != 0_i64) { 7 } else { 9 });
        }
        7 => {
            return Some(12);
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(11);
        }
        10 => {
            l.v10 = l.a2;
            return Some(11);
        }
        11 => {
            l.v14 = (((l.v10 ^ l.v8).wrapping_mul(((l.v10.wrapping_add(1_i64)) ^ -6626703657320631856_i64))) as u128);
            l.v8 = l.v7;
            l.v7 = ((l.v14 as i64) ^ ((l.v14 as i64).wrapping_add(1_i64)));
            return Some(12);
        }
        12 => {
            l.v6 = ((l.a2.wrapping_add(((l.a3 as i64).wrapping_sub(16_i64)))) ^ l.v8);
            return Some(23);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(if ((l.a3 as i64) <= 7_i64) { 15 } else { 22 });
        }
        15 => {
            return Some(if ((l.a3 as i64) <= 3_i64) { 16 } else { 19 });
        }
        16 => {
            l.v6 = 2611923443488327891_i64;
            l.v13 = 1376283091369227076_i64;
            return Some(if ((l.a3 as i64) != 0_i64) { 17 } else { 18 });
        }
        17 => {
            l.v6 = (l.a2 ^ 2611923443488327891_i64);
            l.v13 = (((l.a2.wrapping_add(((l.a3 as i64).wrapping_shr((1_i64 as u32))))) | ((l.a2.wrapping_add(((l.a3 as i64).wrapping_sub(1_i64)))).wrapping_shl((8_i64 as u32)))) ^ 1376283091369227076_i64);
            return Some(18);
        }
        18 => {
            return Some(20);
        }
        19 => {
            l.v6 = (l.a2 ^ 2611923443488327891_i64);
            l.v13 = ((l.a2.wrapping_add(((l.a3 as i64).wrapping_sub(4_i64)))) ^ 1376283091369227076_i64);
            return Some(20);
        }
        20 => {
            return Some(24);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v6 = (l.a2 ^ 2611923443488327891_i64);
            l.v7 = 1376283091369227076_i64;
            return Some(23);
        }
        23 => {
            l.v13 = ((l.a2.wrapping_add(((l.a3 as i64).wrapping_sub(8_i64)))) ^ l.v7);
            return Some(24);
        }
        24 => {
            return Some(if ((l.a1.wrapping_add(131_i64)) != 0_i64) { 25 } else { 54 });
        }
        25 => {
            l.v15 = ({ let _ = (0_i64, [({ let _ = (-1065810590584100411_i64.wrapping_mul(((-1065810590584100411_i64.wrapping_mul((l.a3 as i64))).wrapping_add(((l.v13.wrapping_mul(l.v6)) ^ ((l.a3 as i64) ^ ((l.v13.wrapping_mul(l.v6)).wrapping_shr((64_i64 as u32))))))))); 26_i64 })]); 0_i64 });
            l.v16 = ((((-1065810590584100411_i64.wrapping_mul(((l.a3 as i64).wrapping_sub((1065810590584100411_i64.wrapping_mul(l.v15)))))) as u64).rotate_left(26_i64 as u32) as i64) as u64);
            l.v17 = (l.a1.wrapping_add(128_i64));
            l.v18 = (l.a1.wrapping_add(129_i64));
            l.v19 = (_mm_cvtsi32_si128(&[((l.v16 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v20 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v19 as i64), (l.v19 as i64)]), 0_i64]), 68_i64]) as i128);
            l.i = 0_i64;
            return Some(26);
        }
        26 => {
            return Some(if true { 27 } else { 36 });
        }
        27 => {
            l.v22 = ((l.v18 & (l.v16 as i64)) as u64);
            l.v23 = (_mm_loadu_si128(&[(l.v17.wrapping_add((l.v22 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v23 as i64), (l.v20 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 29 } else { 31 });
        }
        28 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(26);
        }
        29 => {
            return Some(36);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v23 as i64), -1_i64])]) != 0_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(55);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v16 = ((l.i.wrapping_add(((l.v22 as i64).wrapping_add(16_i64)))) as u64);
            return Some(26);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(if true { 38 } else { 45 });
        }
        38 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v25 = (-5_i64.wrapping_mul((l.v18 & ((l.v22 as i64).wrapping_add(0_i64)))));
            return Some(if ((l.v15 == (l.v17.wrapping_add(((8_i64.wrapping_mul(l.v25)).wrapping_sub(40_i64))))) && ((l.a3 as i64) == (l.v17.wrapping_add(((8_i64.wrapping_mul(l.v25)).wrapping_sub(32_i64)))))) { 39 } else { 41 });
        }
        39 => {
            return Some(45);
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0x12fb700 | source=crates/kr-ui/src/text.rs:396 | blocks=40..62
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12fb700_part1(l: &mut Locals12FB700, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 42 } else { 44 });
        }
        42 => {
            return Some(32);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(37);
        }
        45 => {
            l.v26 = (l.v17.wrapping_add((8_i64.wrapping_mul(l.v25))));
            l.v27 = ((l.v26.wrapping_sub(8_i64)) as u64);
            return Some(if ((l.v27 as i64) != 0_i64) { 46 } else { 53 });
        }
        46 => {
            l.v29 = (l.v26.wrapping_sub(16_i64));
            l.v30 = malloc(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v26.wrapping_sub(8_i64))]); 0_i64 })]);
            return Some(if (l.v30 != 0_i64) { 47 } else { 51 });
        }
        47 => {
            l.v31 = l.v30;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            let _ = ((l.a1.wrapping_add(2_i64)), (l.v4 as i64));
            return Some(if ((l.v27 as i64) <= 9223372036854775784_i64) { 48 } else { 50 });
        }
        48 => {
            l.v32 = ((((l.v27 as i64).wrapping_add(23_i64)) & 9223372036854775800_i64) as u64);
            l.v33 = (0_i64 as i8);
            return Some(56);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(52);
        }
        51 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(52);
        }
        52 => {
            let _ = sub_1724b0(&[0_i64, 0_i64, 0_i64]);
            return Some(53);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(55);
        }
        55 => {
            let _ = ((l.a1.wrapping_add(2_i64)), (l.v4 as i64));
            l.v33 = (1_i64 as i8);
            l.v31 = (0_i64.wrapping_add(1_i64));
            l.v32 = (16_i64 as u64);
            l.v27 = (0_i64 as u64);
            return Some(56);
        }
        56 => {
            l.v34 = malloc(&[0_i64]);
            return Some(if (l.v34 == 0_i64) { 57 } else { 58 });
        }
        57 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(58);
        }
        58 => {
            l.v35 = l.v34;
            let _ = (l.v34, 1_i64);
            let _ = ((l.v34.wrapping_add(1_i64)), 1_i64);
            let _ = memcpy(&[(0_i64.wrapping_add(2_i64)), 0_i64, 0_i64]);
            return Some(if ((l.v33 as i64) == 0_i64) { 59 } else { 60 });
        }
        59 => {
            let _ = free(&[0_i64]);
            return Some(60);
        }
        60 => {
            l._ret = l.v35;
            return None;
        }
        61 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x12fb700 | size=844B | source=crates/kr-ui/src/text.rs:396
// attributed_module=kr_ui::text | attr_crate=kr-ui | attr_source=crates/kr-ui/src/text.rs:396 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_12fb700(mut a1: i64, mut a2: i64, mut a3: u64) -> i64 {
    let mut l = Locals12FB700 {
        a1,
        a2,
        a3,
        i: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_u128,
        v15: 0_i64,
        v16: 0_u64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i128,
        v20: 0_i128,
        v22: 0_u64,
        v23: 0_i128,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_u64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_u64,
        v33: 0_i8,
        v34: 0_i64,
        v35: 0_i64,
        v4: 0_u64,
        v6: 0_i64,
        v7: 0_i64,
        v8: 0_i64,
        v9: 0_u64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_12fb700_part0(&mut l, _pc),
            1 => sub_12fb700_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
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

// split-locals | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=734 | chunks=19
#[allow(dead_code)]
struct Locals12FF720 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: i64,
    a7: f64,
    a9: i128,
    addr: i64,
    fd: i64,
    i: i64,
    ii: i64,
    j: i64,
    k: i64,
    m: i64,
    n: i64,
    ptr: i64,
    ptra: i64,
    ptrb: i64,
    si128: i128,
    size: i64,
    src: i64,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: u64,
    v104: i64,
    v105: i64,
    v106: i128,
    v107: i128,
    v108: i64,
    v109: i128,
    v11: u64,
    v110: i64,
    v111: i128,
    v112: u64,
    v113: i128,
    v114: i128,
    v116: i64,
    v117: bool,
    v118: i64,
    v119: i64,
    v12: bool,
    v120: i64,
    v121: i64,
    v122: bool,
    v123: i32,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: u64,
    v130: i64,
    v131: i64,
    v132: u32,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: u32,
    v137: u32,
    v138: i64,
    v139: i64,
    v14: i64,
    v140: i32,
    v141: i128,
    v142: i128,
    v143: i128,
    v144: i64,
    v145: u64,
    v146: i64,
    v147: i64,
    v148: i128,
    v149: i128,
    v15: u64,
    v150: i128,
    v151: u32,
    v152: i64,
    v154: i64,
    v155: u64,
    v156: i64,
    v157: u64,
    v158: i64,
    v159: u64,
    v16: i128,
    v160: u64,
    v161: u64,
    v162: u64,
    v163: i64,
    v164: u64,
    v167: i64,
    v168: i64,
    v169: i64,
    v170: i64,
    v171: i64,
    v172: u64,
    v173: i128,
    v175: i32,
    v176: u64,
    v178: i64,
    v179: u32,
    v18: u64,
    v180: i64,
    v181: i128,
    v182: i128,
    v183: i64,
    v184: i64,
    v185: i64,
    v187: i128,
    v188: i128,
    v189: i128,
    v19: i128,
    v190: i64,
    v191: i128,
    v192: u64,
    v194: i32,
    v195: u64,
    v197: i64,
    v198: u32,
    v199: i64,
    v20: i128,
    v200: i128,
    v201: i64,
    v202: i64,
    v203: i64,
    v204: u64,
    v205: i64,
    v206: f64,
    v207: i64,
    v208: i64,
    v209: i64,
    v210: i64,
    v211: i64,
    v212: i8,
    v213: i64,
    v214: i64,
    v215: i64,
    v216: i64,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: i64,
    v220: i64,
    v221: i64,
    v222: u32,
    v223: i64,
    v224: u64,
    v225: i64,
    v226: i64,
    v227: i64,
    v228: i8,
    v229: i64,
    v23: bool,
    v230: i8,
    v231: i8,
    v232: i8,
    v233: i64,
    v234: i8,
    v235: i8,
    v236: i16,
    v237: i32,
    v238: i32,
    v239: i64,
    v24: i64,
    v240: i64,
    v241: i64,
    v242: i64,
    v243: i64,
    v244: i32,
    v245: u64,
    v246: u64,
    v247: i32,
    v248: u64,
    v249: i64,
    v25: i64,
    v250: i64,
    v251: i64,
    v252: i64,
    v253: i64,
    v254: i8,
    v255: i64,
    v256: i64,
    v257: i64,
    v258: i64,
    v259: i64,
    v26: i64,
    v260: i64,
    v261: u64,
    v262: i64,
    v263: i64,
    v264: i64,
    v265: i64,
    v267: i64,
    v268: i64,
    v269: u64,
    v27: bool,
    v270: i64,
    v271: i64,
    v272: i64,
    v273: i64,
    v275: f64,
    v276: f64,
    v277: f64,
    v278: f64,
    v279: f64,
    v28: u32,
    v280: i32,
    v281: i64,
    v282: i64,
    v283: i64,
    v284: i64,
    v285: i64,
    v286: i64,
    v287: i64,
    v288: i64,
    v289: u64,
    v29: i64,
    v290: i64,
    v291: u64,
    v292: u64,
    v293: i64,
    v294: i64,
    v295: i32,
    v296: i64,
    v297: i64,
    v298: i64,
    v299: u64,
    v30: u64,
    v300: u64,
    v301: u64,
    v302: i64,
    v303: u64,
    v304: i64,
    v305: i64,
    v306: i64,
    v307: i64,
    v308: i64,
    v309: i64,
    v31: i64,
    v310: i64,
    v311: i64,
    v312: u64,
    v313: i64,
    v314: u64,
    v315: u64,
    v316: i128,
    v318: i32,
    v319: u64,
    v32: u64,
    v321: i128,
    v322: i128,
    v323: i64,
    v324: i64,
    v325: i64,
    v327: i64,
    v328: i8,
    v329: i32,
    v33: i64,
    v330: i16,
    v331: i64,
    v333: i8,
    v337: i64,
    v338: i64,
    v34: i64,
    v341: i64,
    v342: i64,
    v343: u64,
    v344: i64,
    v345: u64,
    v346: i32,
    v347: i64,
    v348: i64,
    v349: i128,
    v35: i64,
    v350: i128,
    v351: i128,
    v352: i64,
    v353: i64,
    v354: i128,
    v355: i64,
    v356: i32,
    v357: i64,
    v358: i64,
    v359: i64,
    v36: i64,
    v360: u64,
    v361: i128,
    v362: i128,
    v363: i64,
    v364: i64,
    v365: i64,
    v366: i64,
    v367: i64,
    v368: i64,
    v369: i64,
    v370: i64,
    v371: i64,
    v372: i32,
    v374: i64,
    v375: i64,
    v376: i64,
    v377: i64,
    v378: i64,
    v379: i64,
    v38: i64,
    v380: i64,
    v381: i64,
    v382: i64,
    v383: i64,
    v384: i64,
    v385: i64,
    v386: i64,
    v387: i64,
    v388: i32,
    v389: i64,
    v39: i64,
    v390: i64,
    v391: i64,
    v392: i64,
    v393: i64,
    v394: i64,
    v395: i64,
    v396: i64,
    v397: i64,
    v398: i64,
    v40: i64,
    v41: i64,
    v42: i128,
    v43: i64,
    v44: i64,
    v45: i128,
    v46: i128,
    v47: i64,
    v49: i32,
    v50: i64,
    v51: u64,
    v53: i8,
    v54: u64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v60: i32,
    v61: i64,
    v62: u64,
    v63: i128,
    v65: i64,
    v66: i64,
    v67: u64,
    v68: i8,
    v69: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i64,
    v80: u64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: u64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
}

// split-helper 1/19 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12ff720_part0(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let WORD4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1302180 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            l.v396 = l.a6;
            l.v395 = l.a5;
            l.v371 = l.a1;
            let _ = (0_i64, -9223372036854775808_i64);
            l.v394 = l.a2;
            l.v10 = (l.a2.wrapping_add(520_i64));
            l.v11 = (((l.v10.wrapping_add(1_i64)).wrapping_add(0_i64)) as u64);
            return Some(if ((l.v11 as i64) >= 9223372036854775807_i64) { 1 } else { 2 });
        }
        1 => {
            let _ = sub_172700(&[0_i64]);
            return Some(2);
        }
        2 => {
            let _ = (((l.v10.wrapping_add(1_i64)).wrapping_add(0_i64)), ((l.v11 as i64).wrapping_add(1_i64)));
            l.v12 = ((if (((l.v10.wrapping_add(67_i64)).wrapping_add(1_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v327 = l.v10;
            l.size = l.a4;
            l.src = l.a3;
            return Some(if (!((l.v12 as i64) != 0_i64)) { 3 } else { 41 });
        }
        3 => {
            let _ = ((l.v347.wrapping_add(0_i64)), 0_i64);
            let _ = sub_109d230(&[0_i64, 0_i64, 0_i64]);
            l.v13 = ((((l.v347.wrapping_add(0_i64)) as u64).rotate_left(26_i64 as u32) as i64) as u64);
            l.v14 = ((l.v10.wrapping_add(66_i64)).wrapping_add(0_i64));
            l.v15 = (((l.v10.wrapping_add(66_i64)).wrapping_add(1_i64)) as u64);
            l.v16 = (_mm_cvtsi32_si128(&[((l.v13 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.si128 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v16 as i64), (l.v16 as i64)]), 0_i64]), 68_i64]) as i128);
            let _ = (0_i64, 0_i64);
            l.a9 = (-1_i64 as i128);
            return Some(4);
        }
        4 => {
            return Some(if true { 5 } else { 40 });
        }
        5 => {
            l.v18 = (((l.v15 as i64) & (l.v13 as i64)) as u64);
            l.v19 = (_mm_loadu_si128(&[(l.v14.wrapping_add((l.v18 as i64)))]) as i128);
            l.v20 = (_mm_cmpeq_epi8(&[(l.v19 as i64), (l.si128 as i64)]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v20 as i64)]));
            return Some(if (0_i64 != 0_i64) { 6 } else { 36 });
        }
        6 => {
            let _ = (l.addr, (l.si128 as i64));
            l.ptr = 0_i64;
            l.v331 = (l.v15 as i64);
            let _ = (l.v344, (l.v19 as i64));
            return Some(7);
        }
        7 => {
            return Some(if (l.size != 0_i64) { 8 } else { 9 });
        }
        8 => {
            l.v22 = l.src;
            l.v23 = ((if (l.src == 47_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(10);
        }
        9 => {
            l.v23 = (0_i64 != 0_i64);
            l.v22 = l.src;
            return Some(10);
        }
        10 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v24 = (-48_i64.wrapping_mul(((l.v15 as i64) & (0_i64.wrapping_add((l.v18 as i64))))));
            l.v25 = (l.v14.wrapping_sub(((48_i64.wrapping_mul(((l.v15 as i64) & (0_i64.wrapping_add((l.v18 as i64)))))).wrapping_sub(40_i64))));
            l.v26 = (l.v14.wrapping_add((l.v24.wrapping_sub(32_i64))));
            let _ = (l.fd, l.v22);
            l.v374 = l.size;
            l.v375 = (((((l.v375 as i64) >> 8) << 8) | ((-1_i64 as u8) as i64)));
            let _ = (((((l.v380 as u64) >> 16) as u8) as i64), (l.v23 as i64));
            l.v380 = (((((l.v380 as i64) >> 16) << 16) | ((513_i64 as u16) as i64)));
            l.v27 = ((if ((l.v26 != 0_i64) && (l.v25 == 47_i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = ((l.v347.wrapping_add(0_i64)), l.v25);
            let _ = ((l.v347.wrapping_add(1_i64)), l.v26);
            let _ = ((((l.v348.wrapping_add(0_i64)) as u8) as i64), -1_i64);
            let _ = (BYTE10(&[(l.v350 as i64)]), (l.v27 as i64));
            let _ = (WORD4(&[(l.v350 as i64)]), 513_i64);
            return Some(if (sub_1302180(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 11 } else { 34 });
        }
        11 => {
            l.v29 = (l.v24.wrapping_add(l.v14));
            l.v30 = ((l.v29.wrapping_sub(8_i64)) as u64);
            return Some(if ((l.v30 as i64) == 0_i64) { 12 } else { 14 });
        }
        12 => {
            let _ = ((((l.v327.wrapping_add(1_i64)).wrapping_add(0_i64)).wrapping_neg()).wrapping_neg());
            l.v70 = l.v371;
            let _ = (l.v371, 0_i64);
            let _ = ((l.v70.wrapping_add(1_i64)), 8_i64);
            let _ = ((l.v70.wrapping_add(2_i64)), 0_i64);
            return None;
        }
        13 => {
            return Some(14);
        }
        14 => {
            l.v31 = (l.v29.wrapping_sub(16_i64));
            l.size = (24_i64.wrapping_mul((l.v30 as i64)));
            l.ptra = malloc(&[(0_i64.wrapping_mul((l.v30 as i64)))]);
            return Some(if (l.ptra == 0_i64) { 15 } else { 17 });
        }
        15 => {
            return Some(709);
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v32 = (0_i64 as u64);
            l.v33 = 0_i64;
            let _ = ((l.addr.wrapping_add(0_i64)), (l.v30 as i64));
            return Some(18);
        }
        18 => {
            return Some(if (l.size != (l.v32 as i64)) { 19 } else { 28 });
        }
        19 => {
            let _ = (0_i64, (l.v31.wrapping_add(16_i64)));
            l.v331 = (0_i64.wrapping_add(1_i64));
            l.v34 = 1_i64;
            return Some(if (0_i64 != 0_i64) { 20 } else { 24 });
        }
        20 => {
            l.v35 = (l.v31.wrapping_add(8_i64));
            l.v36 = malloc(&[0_i64]);
            return Some(if (l.v36 == 0_i64) { 21 } else { 23 });
        }
        21 => {
            return Some(587);
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v34 = l.v36;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v30 = ((l.addr.wrapping_add(0_i64)) as u64);
            return Some(24);
        }
        24 => {
            l.v33 = (l.v33 as i64).wrapping_add(1_i64) as i64;
            l.v31 = (l.v31 as i64).wrapping_add(24_i64);
            let _ = ((l.ptra.wrapping_add(({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v32 as i64).wrapping_div(_d) } }))), 0_i64);
            let _ = ((l.ptra.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v32 as i64).wrapping_div(_d) } }).wrapping_add(1_i64)))), l.v34);
            let _ = ((l.ptra.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v32 as i64).wrapping_div(_d) } }).wrapping_add(2_i64)))), 0_i64);
            l.v32 = ((l.v32 as i64).wrapping_add(24_i64) as u64);
            return Some(if ((l.v30 as i64) == l.v33) { 25 } else { 27 });
        }
        25 => {
            return Some(29);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(18);
        }
        28 => {
            l.v331 = (0_i64.wrapping_add(1_i64));
            return Some(29);
        }
        29 => {
            let _ = ((((l.v327.wrapping_add(1_i64)).wrapping_add(0_i64)).wrapping_neg()).wrapping_neg());
            return Some(if ((l.v30 as i64) == 0_i64) { 30 } else { 32 });
        }
        30 => {
            return Some(154);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(701);
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v28 = ((0_i64.wrapping_sub(1_i64)) as u32);
            l.v28 = ((((((l.v28 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as u32);
            let _ = (0_i64, (l.v28 as i64));
            l.si128 = (_mm_load_si128(&[l.addr]) as i128);
            let _ = (0_i64, l.ptr);
            l.a9 = (-1_i64 as i128);
            l.v15 = (l.v331 as u64);
            l.v19 = (_mm_load_si128(&[l.v344]) as i128);
            return Some(if ((l.v28 as i64) != 0_i64) { 7 } else { 35 });
        }
        35 => {
            return Some(36);
        }
        36 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v19 as i64), (l.a9 as i64)])]) != 0_i64) { 37 } else { 39 });
        }
        37 => {
            return Some(588);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v13 = ((0_i64.wrapping_add(((l.v18 as i64).wrapping_add(16_i64)))) as u64);
            let _ = (0_i64, 16_i64);
            return Some(4);
        }
        _ => None,
    }
}

// split-helper 2/19 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12ff720_part1(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ccd50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(42);
        }
        42 => {
            let _ = (((l.v10.wrapping_add(1_i64)).wrapping_add(0_i64)), (l.v11 as i64));
            return Some(if ((l.v11 as i64) != 0_i64) { 43 } else { 44 });
        }
        43 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(44);
        }
        44 => {
            let _ = (((l.v10.wrapping_add(1_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = (0_i64, ((l.v10.wrapping_add(33_i64)).wrapping_add(1_i64)));
            l.v38 = ((l.v10.wrapping_add(34_i64)).wrapping_add(0_i64));
            l.v39 = (120_i64.wrapping_mul(l.v38));
            l.v40 = 120_i64;
            return Some(if (l.v38 == 0_i64) { 45 } else { 46 });
        }
        45 => {
            l.v40 = 0_i64;
            return Some(46);
        }
        46 => {
            l.v41 = ((l.v10.wrapping_add(34_i64)).wrapping_add(3_i64));
            let _ = (l.v348, 0_i64);
            l.v42 = (_mm_load_si128(&[0_i64]) as i128);
            let _ = (l.v347, (l.v42 as i64));
            return Some(if (l.v41 != 0_i64) { 47 } else { 48 });
        }
        47 => {
            let _ = sub_1ccd50(&[0_i64, 0_i64, 0_i64]);
            return Some(48);
        }
        48 => {
            l.v43 = (0_i64.wrapping_add(l.v39));
            l.v44 = (0_i64.wrapping_add(l.v40));
            l.v45 = (-1_i64 as i128);
            l.v46 = (0_i64 as i128);
            return Some(49);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(if (2_i64 != 0_i64) { 51 } else { 82 });
        }
        51 => {
            return Some(if (l.v44 != l.v43) { 52 } else { 80 });
        }
        52 => {
            l.v57 = l.v44;
            l.v44 = (l.v44 as i64).wrapping_add(120_i64);
            return Some(if (((l.v57.wrapping_add(112_i64)) & 1_i64) == 0_i64) { 53 } else { 55 });
        }
        53 => {
            return Some(50);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v58 = (l.v57.wrapping_add(88_i64));
            l.v59 = (l.v57.wrapping_add(92_i64));
            return Some(if ((l.v348.wrapping_add(0_i64)) == 0_i64) { 56 } else { 57 });
        }
        56 => {
            let _ = sub_1ccd50(&[0_i64, 0_i64, 0_i64]);
            l.v45 = (-1_i64 as i128);
            l.v46 = (0_i64 as i128);
            return Some(57);
        }
        57 => {
            l.v60 = (l.v58 as i32);
            l.v51 = (({ let _ = (0_i64, [({ let _ = (-1065810590584100411_i64.wrapping_mul((l.v59 | (l.v58.wrapping_shl((32_i64 as u32)))))); 26_i64 })]); 0_i64 }) as u64);
            l.v61 = (l.v347.wrapping_add(0_i64));
            l.v62 = (((l.v51 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v63 = (_mm_cvtsi32_si128(&[((l.v51 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v42 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v63 as i64), (l.v63 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v50 = 0_i64;
            l.i = 0_i64;
            return Some(58);
        }
        58 => {
            return Some(if true { 59 } else { 79 });
        }
        59 => {
            l.v47 = ((l.v347.wrapping_add(1_i64)) & (l.v51 as i64));
            l.si128 = (_mm_loadu_si128(&[((l.v347.wrapping_add(0_i64)).wrapping_add(l.v47))]) as i128);
            l.a9 = (_mm_cmpeq_epi8(&[(l.si128 as i64), (l.v42 as i64)]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[(l.a9 as i64)]));
            return Some(if (0_i64 != 0_i64) { 61 } else { 67 });
        }
        60 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(58);
        }
        61 => {
            return Some(62);
        }
        62 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (8_i64.wrapping_mul(((l.v347.wrapping_add(1_i64)) & (l.v47.wrapping_add(0_i64))))));
            return Some(if ((l.v59 == ((l.v347.wrapping_add(0_i64)).wrapping_sub((0_i64.wrapping_sub(4_i64))))) && ((l.v60 as i64) == ((l.v347.wrapping_add(0_i64)).wrapping_sub((0_i64.wrapping_sub(8_i64)))))) { 63 } else { 65 });
        }
        63 => {
            return Some(49);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v49 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v49 = ((((((l.v49 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v49 as i64));
            return Some(if ((l.v49 as i64) != 0_i64) { 62 } else { 66 });
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(if (l.v50 != 1_i64) { 68 } else { 72 });
        }
        68 => {
            let _ = (0_i64, _mm_movemask_epi8(&[(l.si128 as i64)]));
            return Some(if (0_i64 == 0_i64) { 69 } else { 71 });
        }
        69 => {
            l.v50 = 0_i64;
            return Some(78);
        }
        70 => {
            return Some(71);
        }
        71 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, ((l.v347.wrapping_add(1_i64)) & (l.v47.wrapping_add(0_i64))));
            return Some(72);
        }
        72 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.si128 as i64), (l.v45 as i64)])]) != 0_i64) { 73 } else { 77 });
        }
        73 => {
            l.v53 = (((l.v347.wrapping_add(0_i64)).wrapping_add(0_i64)) as i8);
            return Some(if ((l.v53 as i64) >= 0_i64) { 74 } else { 75 });
        }
        74 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[(l.v347.wrapping_add(0_i64))])]));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v53 = (((l.v347.wrapping_add(0_i64)).wrapping_add(0_i64)) as i8);
            return Some(75);
        }
        75 => {
            l.v54 = (((l.v347.wrapping_add(1_i64)) & (0_i64.wrapping_sub(16_i64))) as u64);
            let _ = (((l.v347.wrapping_add(0_i64)).wrapping_add(0_i64)), (l.v62 as i64));
            let _ = ((l.v61.wrapping_add(((l.v54 as i64).wrapping_add(16_i64)))), (l.v62 as i64));
            l.si128 = (_mm_shuffle_ps(&[_mm_cvtsi32_si128(&[((l.v53 as i64) & 1_i64)]), (l.v46 as i64), 228_i64]) as i128);
            l.v42 = (_mm_sub_epi64(&[_mm_load_si128(&[l.v348]), (l.si128 as i64)]) as i128);
            let _ = (l.v348, (l.v42 as i64));
            l.v55 = (8_i64.wrapping_mul(0_i64));
            l.v56 = (l.v61.wrapping_add((l.v55.wrapping_neg())));
            let _ = (0_i64, (l.v55.wrapping_neg()));
            let _ = ((l.v61.wrapping_add((0_i64.wrapping_sub(8_i64)))), (l.v60 as i64));
            let _ = ((l.v56.wrapping_sub(1_i64)), l.v59);
            return Some(49);
        }
        76 => {
            return Some(77);
        }
        77 => {
            l.v50 = 1_i64;
            return Some(78);
        }
        78 => {
            l.v51 = ((l.i.wrapping_add((l.v47.wrapping_add(16_i64)))) as u64);
            return Some(58);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/19 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12ff720_part2(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __errno_location = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let close = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let mmap64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ba520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_182dc20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18406f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_383d30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sysconf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(82);
        }
        81 => {
            return Some(50);
        }
        82 => {
            l.v30 = ((l.v347.wrapping_add(0_i64)) as u64);
            let _ = (0_i64, (l.v347.wrapping_add(1_i64)));
            l.v65 = (l.v348.wrapping_add(1_i64));
            l.v66 = l.v327;
            let _ = sub_383d30(&[(0_i64.wrapping_add(57_i64)), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = ((l.v347.wrapping_add(0_i64)), 1881195675648_i64);
            let _ = ((l.v347.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = sub_18406f0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.fd.wrapping_add(0_i64)) == 1_i64) { 83 } else { 85 });
        }
        83 => {
            l.v67 = (l.v374 as u64);
            return Some(88);
        }
        84 => {
            return Some(85);
        }
        85 => {
            let _ = (0_i64, (l.fd.wrapping_add(1_i64)));
            l.v68 = (sub_13ba520(&[(0_i64.wrapping_add(1_i64))]) as i8);
            l.v67 = (l.v69 as u64);
            return Some(if (((l.v68 as i64) & 1_i64) != 0_i64) { 86 } else { 101 });
        }
        86 => {
            return Some(87);
        }
        87 => {
            let _ = close(&[0_i64]);
            l.v66 = l.v327;
            return Some(88);
        }
        88 => {
            return Some(if (((((l.v67 as i64) & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && (((l.v67 as i64) & 3_i64) != 0_i64)) { 89 } else { 90 });
        }
        89 => {
            let _ = (0_i64.wrapping_sub(1_i64));
            return Some(90);
        }
        90 => {
            return Some(if ((0_i64 == 0_i64) || ({ let _ = ({ l.v94 = (((8_i64.wrapping_mul(0_i64)) & -16_i64) as u64); (l.v94 as i64) }); ({ let _ = ({ let _ = 0_i64; (l.v94 as i64) }); (0_i64 == -33_i64) }) })) { 91 } else { 99 });
        }
        91 => {
            l.ptra = 0_i64;
            let _ = (0_i64, l.size);
            return Some(if (l.size != 0_i64) { 92 } else { 96 });
        }
        92 => {
            l.v100 = malloc(&[l.size]);
            return Some(if (l.v100 == 0_i64) { 93 } else { 95 });
        }
        93 => {
            return Some(587);
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v101 = l.v100;
            let _ = memcpy(&[0_i64, l.src, 0_i64]);
            let _ = ((l.addr.wrapping_add(0_i64)), 0_i64);
            l.v331 = 0_i64;
            l.src = 0_i64;
            return Some(97);
        }
        96 => {
            l.v101 = 1_i64;
            let _ = ((l.addr.wrapping_add(0_i64)), 0_i64);
            l.v331 = 0_i64;
            l.src = 0_i64;
            return Some(97);
        }
        97 => {
            return Some(647);
        }
        98 => {
            return Some(99);
        }
        99 => {
            l.ptra = 0_i64;
            l.v331 = 0_i64;
            let _ = ((l.addr.wrapping_add(0_i64)), 0_i64);
            let _ = (0_i64, l.size);
            return Some(615);
        }
        100 => {
            return Some(101);
        }
        101 => {
            return Some(if (l.v69 < 0_i64) { 102 } else { 104 });
        }
        102 => {
            l.v67 = (sub_182dc20(&[0_i64, 0_i64, 0_i64]) as u64);
            return Some(87);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(if (0_i64 == 0_i64) { 105 } else { 109 });
        }
        105 => {
            let _ = (0_i64, sysconf(&[0_i64]));
            return Some(if (0_i64 == 0_i64) { 106 } else { 108 });
        }
        106 => {
            return Some(713);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(109);
        }
        109 => {
            l.v331 = (((((l.v331 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v89 = mmap64(&[0_i64, (({ let _ = (0_i64, [(if ((l.v67 as i64) == 0_i64) { 1_i64 } else { 0_i64 })]); 0_i64 }).wrapping_add((l.v67 as i64))), 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (l.v89 == -1_i64) { 110 } else { 114 });
        }
        110 => {
            l.v93 = __errno_location(&[]);
            return Some(if (0_i64 != 0_i64) { 111 } else { 112 });
        }
        111 => {
            let _ = (0_i64, 0_i64);
            return Some(112);
        }
        112 => {
            l.v67 = (((l.v93.wrapping_shl((32_i64 as u32))) | 2_i64) as u64);
            return Some(87);
        }
        113 => {
            return Some(114);
        }
        114 => {
            return Some(if (l.size < 0_i64) { 115 } else { 116 });
        }
        115 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
            return Some(116);
        }
        116 => {
            let _ = ((l.addr.wrapping_add(0_i64)), l.v89);
            l.v367 = l.v65;
            return Some(if (l.size != 0_i64) { 117 } else { 121 });
        }
        117 => {
            l.v71 = l.size;
            l.v135 = malloc(&[l.size]);
            return Some(if (l.v135 == 0_i64) { 118 } else { 120 });
        }
        118 => {
            return Some(706);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/19 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12ff720_part3(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _byteswap_ulong = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220352 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3ce4a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            let _ = (0_i64, l.v135);
            let _ = memcpy(&[0_i64, l.src, 0_i64]);
            return Some(122);
        }
        121 => {
            let _ = (0_i64, 1_i64);
            return Some(122);
        }
        122 => {
            l.v343 = (0_i64 as u64);
            let _ = (((l.v362 as i64).wrapping_add(0_i64)), (l.v30 as i64));
            l.v136 = (1_i64 as u32);
            return Some(if (((l.v67 as i64) >= 4_i64) && (((l.addr.wrapping_add(0_i64)) == 1717793908_i64) && ((l.v67 as i64) >= 12_i64))) { 123 } else { 127 });
        }
        123 => {
            l.v137 = (((l.addr.wrapping_add(0_i64)).wrapping_add(2_i64)) as u32);
            return Some(if ((l.v137 as i64) == 0_i64) { 124 } else { 126 });
        }
        124 => {
            return Some(165);
        }
        125 => {
            return Some(126);
        }
        126 => {
            l.v136 = (_byteswap_ulong(&[(l.v137 as i64)]) as u32);
            return Some(127);
        }
        127 => {
            let _ = (0_i64, 0_i64);
            l.ptra = -9223372036854775807_i64;
            let _ = ((l.v344.wrapping_add(0_i64)), (l.v327.wrapping_add(33_i64)));
            return Some(128);
        }
        128 => {
            l.v372 = (0_i64 as i32);
            l.v66 = l.size;
            return Some(if (l.size != 0_i64) { 129 } else { 133 });
        }
        129 => {
            l.v144 = malloc(&[l.size]);
            return Some(if (l.v144 == 0_i64) { 130 } else { 132 });
        }
        130 => {
            return Some(708);
        }
        131 => {
            return Some(132);
        }
        132 => {
            l.v30 = (l.v144 as u64);
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(134);
        }
        133 => {
            l.v30 = (1_i64 as u64);
            return Some(134);
        }
        134 => {
            l.v374 = l.size;
            l.v375 = (l.v30 as i64);
            l.v376 = l.size;
            let _ = (l.fd, -9223372036854775807_i64);
            let _ = sub_3ce4a0(&[0_i64, 0_i64, (0_i64.wrapping_add(0_i64)), 0_i64, 0_i64]);
            return Some(if ((l.v347.wrapping_add(0_i64)) == -1_i64) { 135 } else { 144 });
        }
        135 => {
            l.v151 = ((l.v347.wrapping_add(1_i64)) as u32);
            l.v152 = (l.v348.wrapping_add(0_i64));
            l.v389 = (l.v347.wrapping_add(1_i64));
            l.v390 = (l.v348.wrapping_add(0_i64));
            return Some(if (0_i64 > 1_i64) { 136 } else { 141 });
        }
        136 => {
            let _ = ((l.v397.wrapping_add(0_i64)), l.src);
            let _ = ((l.v397.wrapping_add(1_i64)), l.size);
            let _ = ((l.v398.wrapping_add(0_i64)), (l.v372 as i64));
            let _ = ((l.v398.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v398.wrapping_add(2_i64)), l.v397);
            let _ = ((l.v398.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v398.wrapping_add(4_i64)), l.v389);
            let _ = ((l.v398.wrapping_add(5_i64)), 0_i64);
            l.v379 = 2_i64;
            l.v380 = 0_i64;
            l.v381 = 6_i64;
            l.v383 = 0_i64;
            l.v384 = l.v398;
            let _ = (l.fd, 0_i64);
            l.v374 = 0_i64;
            l.v375 = 6_i64;
            l.v376 = 0_i64;
            l.v377 = 0_i64;
            l.v378 = 77_i64;
            l.v382 = 1043677052929_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 != 2_i64) { 137 } else { 138 });
        }
        137 => {
            let _ = (0_i64, 0_i64);
            return Some(138);
        }
        138 => {
            l.v154 = 0_i64;
            return Some(if (0_i64 != 2_i64) { 139 } else { 140 });
        }
        139 => {
            l.v154 = 0_i64;
            return Some(140);
        }
        140 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [0_i64, 0_i64]); 0_i64 });
            l.v151 = (l.v389 as u32);
            l.v152 = l.v390;
            return Some(141);
        }
        141 => {
            return Some(if (((l.v151 as i64) >= 2_i64) && ((((l.v152 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v152 & 3_i64) != 0_i64))) { 142 } else { 143 });
        }
        142 => {
            let _ = (0_i64.wrapping_sub(1_i64));
            return Some(143);
        }
        143 => {
            return Some(163);
        }
        144 => {
            l.v66 = l.v327;
            l.v30 = (((l.v327.wrapping_add(34_i64)).wrapping_add(0_i64)) as u64);
            l.v145 = (((l.v327.wrapping_add(34_i64)).wrapping_add(2_i64)) as u64);
            return Some(if ((l.v30 as i64) > (l.v145 as i64)) { 145 } else { 146 });
        }
        145 => {
            l.v138 = ((l.v327.wrapping_add(33_i64)).wrapping_add(1_i64));
            l.v139 = (120_i64.wrapping_mul((l.v145 as i64)));
            l.v140 = (((l.v138.wrapping_add(((120_i64.wrapping_mul((l.v145 as i64))).wrapping_add(112_i64)))) | 1_i64) as i32);
            let _ = (((l.v327.wrapping_add(34_i64)).wrapping_add(2_i64)), (l.v138.wrapping_add((120_i64.wrapping_mul((l.v145 as i64))))));
            let _ = ((l.v138.wrapping_add((l.v139.wrapping_add(80_i64)))), l.v352);
            let _ = ((l.v138.wrapping_add((l.v139.wrapping_add(64_i64)))), (l.v351 as i64));
            l.v141 = (l.v347 as i128);
            l.v142 = (_mm_loadu_si128(&[l.v348]) as i128);
            l.v143 = (_mm_loadu_si128(&[(l.v349 as i64)]) as i128);
            let _ = ((l.v138.wrapping_add((l.v139.wrapping_add(48_i64)))), (l.v350 as i64));
            let _ = ((l.v138.wrapping_add((l.v139.wrapping_add(32_i64)))), (l.v143 as i64));
            let _ = ((l.v138.wrapping_add((l.v139.wrapping_add(16_i64)))), (l.v142 as i64));
            let _ = ((l.v138.wrapping_add(l.v139)), (l.v141 as i64));
            let _ = ((l.v138.wrapping_add((l.v139.wrapping_add(88_i64)))), (l.v140 as i64));
            let _ = ((l.v138.wrapping_add((l.v139.wrapping_add(92_i64)))), (l.v145 as i64));
            let _ = ((l.v138.wrapping_add((l.v139.wrapping_add(96_i64)))), _mm_loadu_si128(&[(l.v354 as i64)]));
            let _ = ((l.v138.wrapping_add((l.v139.wrapping_add(112_i64)))), (l.v140 as i64));
            return Some(162);
        }
        146 => {
            return Some(if ((l.v30 as i64) > 4294967294_i64) { 147 } else { 159 });
        }
        147 => {
            return Some(148);
        }
        148 => {
            let _ = sub_220352(&[0_i64, 0_i64, 0_i64]);
            return Some(149);
        }
        149 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[0_i64])]));
            let _ = ({ let _ = 0_i64; 0_i64 });
            return Some(150);
        }
        150 => {
            l.v131 = ((l.v66.wrapping_add(66_i64)).wrapping_add(0_i64));
            l.v132 = (((l.v131.wrapping_add(0_i64)) & 1_i64) as u32);
            l.v133 = (((l.v66.wrapping_add(66_i64)).wrapping_add(1_i64)) & (0_i64.wrapping_sub(16_i64)));
            let _ = ((l.v131.wrapping_add(0_i64)), l.v105);
            let _ = ((l.v131.wrapping_add((l.v133.wrapping_add(16_i64)))), l.v105);
            let _ = (((l.v111 as i64).wrapping_add(0_i64)), (_mm_cvtsi32_si128(&[(l.v132 as i64)]).wrapping_add(0_i64)));
            let _ = ((l.v66.wrapping_add(67_i64)), _mm_sub_epi64(&[_mm_loadu_si128(&[(l.v66.wrapping_add(67_i64))]), (l.v111 as i64)]));
            l.v134 = (-48_i64.wrapping_mul(0_i64));
            let _ = ((l.v131.wrapping_add((l.v134.wrapping_sub(48_i64)))), l.size);
            let _ = ((l.v131.wrapping_add((l.v134.wrapping_sub(40_i64)))), l.v125);
            let _ = ((l.v131.wrapping_add((l.v134.wrapping_sub(32_i64)))), l.size);
            l.v30 = ((l.addr.wrapping_add(0_i64)) as u64);
            let _ = ((l.v131.wrapping_add((l.v134.wrapping_sub(24_i64)))), (l.addr.wrapping_add(0_i64)));
            let _ = ((l.v131.wrapping_add((l.v134.wrapping_sub(16_i64)))), l.src);
            let _ = ((l.v131.wrapping_add((l.v134.wrapping_sub(8_i64)))), (l.v30 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)).wrapping_add(0_i64));
            return Some(if ((l.v30 as i64) != 0_i64) { 151 } else { 153 });
        }
        151 => {
            return Some(701);
        }
        152 => {
            return Some(153);
        }
        153 => {
            return Some(154);
        }
        154 => {
            l.v130 = l.v371;
            let _ = (l.v371, 0_i64);
            let _ = ((l.v130.wrapping_add(1_i64)), 8_i64);
            let _ = ((l.v130.wrapping_add(2_i64)), 0_i64);
            l.v86 = l.ptra;
            return Some(if (l.v331 != 0_i64) { 155 } else { 157 });
        }
        155 => {
            return Some(732);
        }
        156 => {
            return Some(157);
        }
        157 => {
            return None;
        }
        158 => {
            return Some(159);
        }
        159 => {
            l.v66 = l.v327;
            return Some(if ((l.v30 as i64) == ((l.v327.wrapping_add(33_i64)).wrapping_add(0_i64))) { 160 } else { 161 });
        }
        _ => None,
    }
}

// split-helper 5/19 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12ff720_part4(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let close = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let munmap = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172890 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_178980 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sysconf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            let _ = sub_178980(&[(0_i64.wrapping_add(0_i64))]);
            return Some(161);
        }
        161 => {
            l.v146 = ((l.v327.wrapping_add(33_i64)).wrapping_add(1_i64));
            l.v147 = (120_i64.wrapping_mul((l.v30 as i64)));
            let _ = ((l.v146.wrapping_add((l.v147.wrapping_add(80_i64)))), l.v352);
            let _ = ((l.v146.wrapping_add((l.v147.wrapping_add(64_i64)))), (l.v351 as i64));
            l.v148 = (l.v347 as i128);
            l.v149 = (_mm_loadu_si128(&[l.v348]) as i128);
            l.v150 = (_mm_loadu_si128(&[(l.v349 as i64)]) as i128);
            let _ = ((l.v146.wrapping_add((l.v147.wrapping_add(48_i64)))), (l.v350 as i64));
            let _ = ((l.v146.wrapping_add((l.v147.wrapping_add(32_i64)))), (l.v150 as i64));
            let _ = ((l.v146.wrapping_add((l.v147.wrapping_add(16_i64)))), (l.v149 as i64));
            let _ = ((l.v146.wrapping_add(l.v147)), (l.v148 as i64));
            let _ = ((l.v146.wrapping_add((l.v147.wrapping_add(88_i64)))), 1_i64);
            let _ = ((l.v146.wrapping_add((l.v147.wrapping_add(92_i64)))), (l.v30 as i64));
            let _ = ((l.v146.wrapping_add((l.v147.wrapping_add(96_i64)))), _mm_loadu_si128(&[(l.v354 as i64)]));
            let _ = ((l.v146.wrapping_add((l.v147.wrapping_add(112_i64)))), 1_i64);
            let _ = (((l.v327.wrapping_add(34_i64)).wrapping_add(0_i64)), ((l.v30 as i64).wrapping_add(1_i64)));
            let _ = (((l.v327.wrapping_add(34_i64)).wrapping_add(2_i64)), ((l.v30 as i64).wrapping_add(1_i64)));
            return Some(162);
        }
        162 => {
            let _ = ((0_i64.wrapping_add(34_i64)).wrapping_add(3_i64));
            return Some(163);
        }
        163 => {
            let _ = (0_i64, (0_i64.wrapping_add(1_i64)));
            return Some(if ((l.v136 as i64) != 0_i64) { 128 } else { 164 });
        }
        164 => {
            return Some(165);
        }
        165 => {
            return Some(if (l.size != 0_i64) { 166 } else { 167 });
        }
        166 => {
            let _ = free(&[0_i64]);
            return Some(167);
        }
        167 => {
            l.v155 = (0_i64 as u64);
            l.v156 = ((l.v362 as i64).wrapping_add(0_i64));
            l.v157 = ((l.v343 as i64) as u64);
            return Some(if (0_i64 == 0_i64) { 168 } else { 172 });
        }
        168 => {
            l.v155 = (sysconf(&[0_i64]) as u64);
            let _ = (0_i64, (l.v155 as i64));
            return Some(if ((l.v155 as i64) == 0_i64) { 169 } else { 171 });
        }
        169 => {
            return Some(170);
        }
        170 => {
            let _ = sub_172890(&[0_i64, 0_i64]);
            return Some(171);
        }
        171 => {
            return Some(172);
        }
        172 => {
            l.v159 = ((l.addr.wrapping_add(0_i64)) as u64);
            return Some(if ((((l.v155 as i64) | (l.addr.wrapping_add(0_i64))).wrapping_shr((32_i64 as u32))) != 0_i64) { 173 } else { 174 });
        }
        173 => {
            l.v160 = (({ let _d = (l.v155 as i64); if _d == 0 { 0_i64 } else { (l.addr.wrapping_add(0_i64)).wrapping_rem(_d) } }) as u64);
            return Some(175);
        }
        174 => {
            l.v160 = (({ let _d = (l.v155 as i64); if _d == 0 { 0_i64 } else { (((l.addr.wrapping_add(0_i64)) as u32) as i64).wrapping_rem(_d) } }) as u64);
            return Some(175);
        }
        175 => {
            l.v161 = (((l.v67 as i64).wrapping_add((l.v160 as i64))) as u64);
            return Some(if ((l.v161 as i64) != 0_i64) { 176 } else { 185 });
        }
        176 => {
            l.v162 = (0_i64 as u64);
            return Some(if (0_i64 == 0_i64) { 177 } else { 181 });
        }
        177 => {
            l.v162 = (sysconf(&[0_i64]) as u64);
            let _ = (0_i64, (l.v162 as i64));
            return Some(if ((l.v162 as i64) == 0_i64) { 178 } else { 180 });
        }
        178 => {
            return Some(179);
        }
        179 => {
            let _ = sub_172890(&[0_i64, 0_i64]);
            return Some(180);
        }
        180 => {
            return Some(181);
        }
        181 => {
            return Some(if ((((l.v162 as i64) | (l.v159 as i64)).wrapping_shr((32_i64 as u32))) != 0_i64) { 182 } else { 183 });
        }
        182 => {
            l.v164 = (({ let _d = (l.v162 as i64); if _d == 0 { 0_i64 } else { (l.v159 as i64).wrapping_rem(_d) } }) as u64);
            return Some(184);
        }
        183 => {
            l.v164 = (({ let _d = (l.v162 as i64); if _d == 0 { 0_i64 } else { (l.v159 as i64).wrapping_rem(_d) } }) as u64);
            return Some(184);
        }
        184 => {
            l.v159 = ((l.v159 as i64).wrapping_sub((l.v164 as i64)) as u64);
            return Some(186);
        }
        185 => {
            l.v161 = (1_i64 as u64);
            return Some(186);
        }
        186 => {
            let _ = munmap(&[0_i64, 0_i64]);
            let _ = close(&[0_i64]);
            l.v167 = ((l.v327.wrapping_add(33_i64)).wrapping_add(1_i64));
            l.v168 = ((l.v327.wrapping_add(34_i64)).wrapping_add(0_i64));
            l.v169 = (l.v167.wrapping_add((120_i64.wrapping_mul(l.v168))));
            l.v170 = 120_i64;
            return Some(if (l.v168 == 0_i64) { 187 } else { 188 });
        }
        187 => {
            l.v170 = 0_i64;
            return Some(188);
        }
        188 => {
            l.v171 = (l.v170.wrapping_add(l.v167));
            return Some(if (l.v367 != 0_i64) { 189 } else { 216 });
        }
        189 => {
            return Some(190);
        }
        190 => {
            return Some(if (l.v171 != l.v169) { 191 } else { 214 });
        }
        191 => {
            l.v178 = l.v171;
            l.v171 = (l.v171 as i64).wrapping_add(120_i64);
            return Some(if (((l.v178.wrapping_add(112_i64)) & 1_i64) != 0_i64) { 192 } else { 213 });
        }
        192 => {
            l.v179 = ((l.v178.wrapping_add(88_i64)) as u32);
            l.v180 = (l.v178.wrapping_add(92_i64));
            l.v176 = (({ let _ = (0_i64, [({ let _ = (-1065810590584100411_i64.wrapping_mul((l.v180 | ((l.v179 as i64).wrapping_shl((32_i64 as u32)))))); 26_i64 })]); 0_i64 }) as u64);
            l.v181 = (_mm_cvtsi32_si128(&[((l.v176 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v182 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v181 as i64), (l.v181 as i64)]), 0_i64]), 68_i64]) as i128);
            l.j = 0_i64;
            return Some(193);
        }
        193 => {
            return Some(if true { 194 } else { 203 });
        }
        194 => {
            l.v172 = (((l.v157 as i64) & (l.v176 as i64)) as u64);
            l.v173 = (_mm_loadu_si128(&[(l.v156.wrapping_add((l.v172 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v173 as i64), (l.v182 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 196 } else { 198 });
        }
        195 => {
            l.j = (l.j as i64).wrapping_add(16_i64);
            return Some(193);
        }
        196 => {
            return Some(203);
        }
        197 => {
            return Some(198);
        }
        198 => {
            return Some(199);
        }
        199 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v173 as i64), -1_i64])]) != 0_i64) { 200 } else { 202 });
        }
        _ => None,
    }
}

// split-helper 6/19 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12ff720_part5(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    match pc {
        200 => {
            l.v183 = l.v171;
            return Some(222);
        }
        201 => {
            return Some(202);
        }
        202 => {
            l.v176 = ((l.j.wrapping_add(((l.v172 as i64).wrapping_add(16_i64)))) as u64);
            return Some(193);
        }
        203 => {
            return Some(204);
        }
        204 => {
            return Some(if true { 205 } else { 212 });
        }
        205 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (8_i64.wrapping_mul(((l.v157 as i64) & ((l.v172 as i64).wrapping_add(0_i64))))));
            return Some(if ((l.v180 == (l.v156.wrapping_sub((0_i64.wrapping_sub(4_i64))))) && ((l.v179 as i64) == (l.v156.wrapping_sub((0_i64.wrapping_sub(8_i64)))))) { 206 } else { 208 });
        }
        206 => {
            return Some(212);
        }
        207 => {
            return Some(208);
        }
        208 => {
            l.v175 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v175 = ((((((l.v175 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v175 as i64));
            return Some(if ((l.v175 as i64) == 0_i64) { 209 } else { 211 });
        }
        209 => {
            return Some(199);
        }
        210 => {
            return Some(211);
        }
        211 => {
            return Some(204);
        }
        212 => {
            return Some(213);
        }
        213 => {
            return Some(190);
        }
        214 => {
            return Some(224);
        }
        215 => {
            return Some(216);
        }
        216 => {
            l.v184 = (l.v170.wrapping_sub((120_i64.wrapping_mul(l.v168))));
            return Some(217);
        }
        217 => {
            return Some(if (l.v184 == 0_i64) { 218 } else { 220 });
        }
        218 => {
            return Some(224);
        }
        219 => {
            return Some(220);
        }
        220 => {
            l.v183 = (l.v171.wrapping_add(120_i64));
            l.v184 = (l.v184 as i64).wrapping_add(120_i64);
            l.v12 = ((if (((l.v171.wrapping_add(112_i64)) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v171 = (l.v171 as i64).wrapping_add(120_i64);
            return Some(if ((l.v12 as i64) != 0_i64) { 217 } else { 221 });
        }
        221 => {
            l.v179 = ((l.v183.wrapping_sub(32_i64)) as u32);
            l.v180 = (((((l.v180 as i64) >> 32) << 32) | (((l.v183.wrapping_sub(28_i64)) as u32) as i64)));
            return Some(222);
        }
        222 => {
            return Some(if ((l.v179 as i64) == 0_i64) { 223 } else { 226 });
        }
        223 => {
            return Some(224);
        }
        224 => {
            l.v66 = l.v327;
            return Some(553);
        }
        225 => {
            return Some(226);
        }
        226 => {
            l.v185 = malloc(&[0_i64]);
            return Some(if (l.v185 == 0_i64) { 227 } else { 229 });
        }
        227 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(170);
        }
        228 => {
            return Some(229);
        }
        229 => {
            let _ = (l.v185, (l.v179 as i64));
            let _ = ((l.v185.wrapping_add(1_i64)), l.v180);
            let _ = ((l.v347.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v347.wrapping_add(1_i64)), l.v185);
            let _ = ((l.v348.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            l.v190 = 1_i64;
            l.v191 = (-1_i64 as i128);
            return Some(if (l.v367 != 0_i64) { 230 } else { 257 });
        }
        230 => {
            return Some(231);
        }
        231 => {
            return Some(232);
        }
        232 => {
            return Some(if (l.v183 != l.v169) { 233 } else { 256 });
        }
        233 => {
            l.v197 = l.v183;
            l.v183 = (l.v183 as i64).wrapping_add(120_i64);
            return Some(if (((l.v197.wrapping_add(112_i64)) & 1_i64) != 0_i64) { 234 } else { 255 });
        }
        234 => {
            l.v198 = ((l.v197.wrapping_add(88_i64)) as u32);
            l.v199 = (l.v197.wrapping_add(92_i64));
            l.v195 = (({ let _ = (0_i64, [({ let _ = (-1065810590584100411_i64.wrapping_mul((l.v199 | ((l.v198 as i64).wrapping_shl((32_i64 as u32)))))); 26_i64 })]); 0_i64 }) as u64);
            l.v200 = (_mm_cvtsi32_si128(&[((l.v195 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v187 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v200 as i64), (l.v200 as i64)]), 0_i64]), 68_i64]) as i128);
            l.k = 0_i64;
            return Some(235);
        }
        235 => {
            return Some(if true { 236 } else { 245 });
        }
        236 => {
            l.v192 = (((l.v343 as i64) & (l.v195 as i64)) as u64);
            l.v188 = (_mm_loadu_si128(&[(((l.v362 as i64).wrapping_add(0_i64)).wrapping_add((l.v192 as i64)))]) as i128);
            l.v189 = (_mm_cmpeq_epi8(&[(l.v188 as i64), (l.v187 as i64)]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v189 as i64)]));
            return Some(if (0_i64 != 0_i64) { 238 } else { 240 });
        }
        237 => {
            l.k = (l.k as i64).wrapping_add(16_i64);
            return Some(235);
        }
        238 => {
            return Some(245);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/19 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12ff720_part6(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_12937c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1dc630 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            l.v188 = (_mm_cmpeq_epi8(&[(l.v188 as i64), (l.v191 as i64)]) as i128);
            return Some(if (_mm_movemask_epi8(&[(l.v188 as i64)]) != 0_i64) { 242 } else { 244 });
        }
        242 => {
            return Some(261);
        }
        243 => {
            return Some(244);
        }
        244 => {
            l.v195 = ((l.k.wrapping_add(((l.v192 as i64).wrapping_add(16_i64)))) as u64);
            return Some(235);
        }
        245 => {
            return Some(246);
        }
        246 => {
            return Some(if true { 247 } else { 254 });
        }
        247 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (8_i64.wrapping_mul(((l.v343 as i64) & ((l.v192 as i64).wrapping_add(0_i64))))));
            return Some(if ((l.v199 == (((l.v362 as i64).wrapping_add(0_i64)).wrapping_sub((0_i64.wrapping_sub(4_i64))))) && ((l.v198 as i64) == (((l.v362 as i64).wrapping_add(0_i64)).wrapping_sub((0_i64.wrapping_sub(8_i64)))))) { 248 } else { 250 });
        }
        248 => {
            return Some(254);
        }
        249 => {
            return Some(250);
        }
        250 => {
            l.v194 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v194 = ((((((l.v194 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v194 as i64));
            return Some(if ((l.v194 as i64) == 0_i64) { 251 } else { 253 });
        }
        251 => {
            return Some(241);
        }
        252 => {
            return Some(253);
        }
        253 => {
            return Some(246);
        }
        254 => {
            return Some(255);
        }
        255 => {
            return Some(232);
        }
        256 => {
            return Some(272);
        }
        257 => {
            return Some(258);
        }
        258 => {
            return Some(if (l.v183 != l.v169) { 259 } else { 271 });
        }
        259 => {
            l.v201 = (l.v183.wrapping_add(120_i64));
            l.v12 = ((if (((l.v183.wrapping_add(112_i64)) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v183 = (l.v183 as i64).wrapping_add(120_i64);
            return Some(if (!((l.v12 as i64) != 0_i64)) { 260 } else { 270 });
        }
        260 => {
            l.v198 = ((l.v201.wrapping_sub(32_i64)) as u32);
            l.v199 = (((((l.v199 as i64) >> 32) << 32) | (((l.v201.wrapping_sub(28_i64)) as u32) as i64)));
            l.v183 = l.v201;
            return Some(261);
        }
        261 => {
            return Some(if ((l.v198 as i64) == 0_i64) { 262 } else { 264 });
        }
        262 => {
            return Some(271);
        }
        263 => {
            return Some(264);
        }
        264 => {
            return Some(if (l.v190 == (l.v347.wrapping_add(0_i64))) { 265 } else { 266 });
        }
        265 => {
            let _ = sub_1dc630(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v191 = (-1_i64 as i128);
            l.v185 = (l.v347.wrapping_add(1_i64));
            return Some(266);
        }
        266 => {
            let _ = ((l.v185.wrapping_add((2_i64.wrapping_mul(l.v190)))), (l.v198 as i64));
            let _ = ((l.v185.wrapping_add(((2_i64.wrapping_mul(0_i64)).wrapping_add(1_i64)))), l.v199);
            let _ = ((l.v348.wrapping_add(0_i64)), l.v190);
            return Some(if (l.v367 != 0_i64) { 267 } else { 269 });
        }
        267 => {
            return Some(231);
        }
        268 => {
            return Some(269);
        }
        269 => {
            return Some(270);
        }
        270 => {
            return Some(258);
        }
        271 => {
            return Some(272);
        }
        272 => {
            l.v393 = (l.v347.wrapping_add(0_i64));
            let _ = (0_i64, (l.v347.wrapping_add(1_i64)));
            l.v202 = ((l.v347.wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_mul(l.v190))));
            l.v30 = (0_i64 as u64);
            l.v392 = (l.v347.wrapping_add(1_i64));
            l.v66 = l.v327;
            l.v203 = (l.v327.wrapping_add(57_i64));
            l.v363 = l.v202;
            return Some(273);
        }
        273 => {
            return Some(if (2_i64 != 0_i64) { 274 } else { 550 });
        }
        274 => {
            l.v204 = ((0_i64.wrapping_add(4_i64)) as u64);
            l.v205 = ((l.v66.wrapping_add(33_i64)).wrapping_add(1_i64));
            return Some(if ((((l.v66.wrapping_add(34_i64)).wrapping_add(0_i64)) <= (l.v204 as i64)) || ((l.v205 == 0_i64) || ((l.v205.wrapping_add(((120_i64.wrapping_mul((l.v204 as i64))).wrapping_add(112_i64)))) != 0_i64))) { 275 } else { 277 });
        }
        275 => {
            return Some(545);
        }
        276 => {
            return Some(277);
        }
        277 => {
            l.v346 = (0_i64 as i32);
            l.v360 = ((l.v204 as i64) as u64);
            l.v370 = (120_i64.wrapping_mul((l.v204 as i64)));
            let _ = sub_12937c0(&[0_i64, ((0_i64.wrapping_mul((l.v204 as i64))).wrapping_add(l.v205)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v342 = (l.v347.wrapping_add(1_i64));
            l.v207 = (l.v348.wrapping_add(0_i64));
            l.v355 = ((l.v350 as i64).wrapping_add(1_i64));
            l.v358 = (l.v350 as i64);
            l.v365 = ((l.v351 as i64).wrapping_add(1_i64));
            l.v357 = (l.v351 as i64);
            l.v364 = l.v352;
            l.v387 = l.v353;
            l.v388 = (((l.v354 as i64).wrapping_add(0_i64)) as i32);
            l.v341 = (((((l.v341 as i64) >> 16) << 16) | ((((l.v354 as i64).wrapping_add(2_i64)) as u16) as i64)));
            let _ = (((l.v361 as i64).wrapping_add(0_i64)), ((l.v354 as i64).wrapping_add(7_i64)));
            l.v208 = (32_i64.wrapping_mul((l.v348.wrapping_add(0_i64))));
            l.v359 = 0_i64;
            l.v331 = (l.v348.wrapping_add(0_i64));
            l.ptra = (32_i64.wrapping_mul((l.v348.wrapping_add(0_i64))));
            l.v366 = ((l.v349 as i64).wrapping_add(0_i64));
            l.v369 = (l.v348.wrapping_add(1_i64));
            l.v368 = (l.v347.wrapping_add(0_i64));
            l.v386 = ((l.v354 as i64).wrapping_add(1_i64));
            l.v333 = (((l.v354 as i64).wrapping_add(6_i64)) as i8);
            l.v385 = ((l.v349 as i64).wrapping_add(1_i64));
            return Some(if ((l.v348.wrapping_add(0_i64)) == 0_i64) { 278 } else { 280 });
        }
        278 => {
            let _ = ((l.v344.wrapping_add(0_i64)), 0_i64);
            return Some(319);
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/19 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12ff720_part7(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1dc630 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            l.v209 = malloc(&[(0_i64.wrapping_mul((l.v348.wrapping_add(0_i64))))]);
            l.v210 = l.v208;
            return Some(if (l.v209 == 0_i64) { 281 } else { 283 });
        }
        281 => {
            return Some(711);
        }
        282 => {
            return Some(283);
        }
        283 => {
            l.v66 = 0_i64;
            l.v211 = l.v342;
            let _ = ((l.v344.wrapping_add(0_i64)), l.v209);
            return Some(284);
        }
        284 => {
            return Some(if (l.v210 == l.v66) { 285 } else { 287 });
        }
        285 => {
            return Some(294);
        }
        286 => {
            return Some(287);
        }
        287 => {
            l.v71 = (l.v211.wrapping_add(2_i64));
            return Some(if (l.v71 != 0_i64) { 288 } else { 292 });
        }
        288 => {
            l.v30 = ((l.v211.wrapping_add(1_i64)) as u64);
            l.v213 = malloc(&[(0_i64.wrapping_add(2_i64))]);
            return Some(if (l.v213 == 0_i64) { 289 } else { 291 });
        }
        289 => {
            return Some(706);
        }
        290 => {
            return Some(291);
        }
        291 => {
            let _ = (0_i64, l.v213);
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v209 = (l.v344.wrapping_add(0_i64));
            l.v210 = l.ptra;
            return Some(293);
        }
        292 => {
            let _ = (0_i64, 1_i64);
            return Some(293);
        }
        293 => {
            l.v207 = (l.v207 as i64).wrapping_sub(1_i64) as i64;
            l.v212 = ((l.v211.wrapping_add(24_i64)) as i8);
            l.v211 = (l.v211 as i64).wrapping_add(4_i64);
            let _ = ((l.v66.wrapping_add(l.v209)), l.v71);
            let _ = (((l.v66.wrapping_add(1_i64)).wrapping_add(l.v209)), 0_i64);
            let _ = (((l.v66.wrapping_add(1_i64)).wrapping_add(l.v209)), l.v71);
            let _ = (((l.v66.wrapping_add(1_i64)).wrapping_add((l.v209.wrapping_add(8_i64)))), (l.v212 as i64));
            l.v66 = (l.v66 as i64).wrapping_add(2_i64);
            return Some(if (l.v207 != 0_i64) { 284 } else { 294 });
        }
        294 => {
            l.v214 = l.v210;
            l.v215 = l.v342;
            l.v66 = l.v327;
            l.v203 = (l.v327.wrapping_add(57_i64));
            return Some(295);
        }
        295 => {
            l.v216 = (l.v215.wrapping_add(1_i64));
            l.v217 = (l.v215.wrapping_add(2_i64));
            return Some(match l.v217 {
                5_i64 => 297, /* unrecovered variant at 0x12ff720 */
                6_i64 => 302, /* unrecovered variant at 0x12ff720 */
                16_i64 => 307, /* unrecovered variant at 0x12ff720 */
                _ => 312, /* unrecovered default arm at 0x12ff720 */
            });
        }
        296 => {
            return Some(297);
        }
        297 => {
            return Some(if (bcmp(&[({ let _ = (0_i64, [(l.v215.wrapping_add(1_i64))]); 0_i64 }), 0_i64, 0_i64]) != 0_i64) { 298 } else { 300 });
        }
        298 => {
            return Some(317);
        }
        299 => {
            return Some(300);
        }
        300 => {
            return Some(314);
        }
        301 => {
            return Some(302);
        }
        302 => {
            return Some(if ((bcmp(&[({ let _ = (0_i64, [(l.v215.wrapping_add(1_i64))]); 0_i64 }), 0_i64, 0_i64]) != 0_i64) && (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64)) { 303 } else { 305 });
        }
        303 => {
            return Some(317);
        }
        304 => {
            return Some(305);
        }
        305 => {
            return Some(314);
        }
        306 => {
            return Some(307);
        }
        307 => {
            l.v187 = (_mm_cmpeq_epi8(&[_mm_loadu_si128(&[l.v216]), 0_i64]) as i128);
            return Some(if (_mm_movemask_epi8(&[(l.v187 as i64)]) != 65535_i64) { 308 } else { 310 });
        }
        308 => {
            return Some(317);
        }
        309 => {
            return Some(310);
        }
        310 => {
            return Some(314);
        }
        311 => {
            return Some(312);
        }
        312 => {
            return Some(317);
        }
        313 => {
            return Some(314);
        }
        314 => {
            return Some(if ((l.v215.wrapping_sub(l.v217)) <= 2_i64) { 315 } else { 316 });
        }
        315 => {
            let _ = sub_1dc630(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v216 = (l.v215.wrapping_add(1_i64));
            l.v217 = (l.v215.wrapping_add(2_i64));
            return Some(316);
        }
        316 => {
            let _ = ((l.v216.wrapping_add((l.v217.wrapping_add(2_i64)))), 114_i64);
            let _ = ((l.v216.wrapping_add(l.v217)), 19232_i64);
            let _ = ((l.v215.wrapping_add(2_i64)), (l.v217.wrapping_add(3_i64)));
            return Some(317);
        }
        317 => {
            l.v215 = (l.v215 as i64).wrapping_add(32_i64);
            l.v214 = (l.v214 as i64).wrapping_sub(2_i64);
            return Some(if (l.v214 != 0_i64) { 295 } else { 318 });
        }
        318 => {
            l.v30 = (0_i64 as u64);
            l.v207 = l.v331;
            return Some(319);
        }
        319 => {
            l.v218 = ((l.v66.wrapping_add(33_i64)).wrapping_add(1_i64));
            return Some(if ((((l.v66.wrapping_add(34_i64)).wrapping_add(0_i64)) <= (l.v360 as i64)) || (l.v218 == 0_i64)) { 320 } else { 322 });
        }
        _ => None,
    }
}

// split-helper 9/19 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12ff720_part8(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let close = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1302460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13ba520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182dc20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18406f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bff20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3cdc60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(356);
        }
        321 => {
            return Some(322);
        }
        322 => {
            return Some(if ((l.v218.wrapping_add((l.v370.wrapping_add(112_i64)))) != (l.v346 as i64)) { 323 } else { 325 });
        }
        323 => {
            return Some(356);
        }
        324 => {
            return Some(325);
        }
        325 => {
            l.v219 = (l.v370.wrapping_add(l.v218));
            let _ = sub_3cdc60(&[0_i64, (0_i64.wrapping_add(48_i64))]);
            l.v221 = (l.v347.wrapping_add(0_i64));
            return Some(if ((l.v347.wrapping_add(0_i64)) == -1_i64) { 326 } else { 328 });
        }
        326 => {
            return Some(356);
        }
        327 => {
            return Some(328);
        }
        328 => {
            l.v222 = ((l.v219.wrapping_add(96_i64)) as u32);
            l.v223 = (l.v348.wrapping_add(0_i64));
            l.v224 = (((l.v347.wrapping_add(0_i64)) ^ -9223372036854775808_i64) as u64);
            return Some(if ((l.v347.wrapping_add(0_i64)) >= 0_i64) { 329 } else { 330 });
        }
        329 => {
            l.v224 = (2_i64 as u64);
            return Some(330);
        }
        330 => {
            return Some(if ((l.v224 as i64) == 0_i64) { 331 } else { 335 });
        }
        331 => {
            l.v226 = (l.v347.wrapping_add(1_i64));
            l.v227 = ((0_i64.wrapping_add(1_i64)).wrapping_add((((((l.v348.wrapping_add(0_i64)).wrapping_add(2_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64))));
            l.v228 = (sub_1302460(&[0_i64, 0_i64]) as i8);
            l.v229 = l.v226;
            l.v230 = ((l.v228 as i64) as i8);
            l.v232 = ((l.v231 as i64) as i8);
            return Some(if (_InterlockedDecrement64(&[l.v229]) == 0_i64) { 332 } else { 333 });
        }
        332 => {
            let _ = sub_19bff20(&[0_i64]);
            return Some(333);
        }
        333 => {
            return Some(394);
        }
        334 => {
            return Some(335);
        }
        335 => {
            let _ = ((l.addr.wrapping_add(0_i64)), (l.v347.wrapping_add(1_i64)));
            l.v225 = (l.v348.wrapping_add(1_i64));
            return Some(if ((l.v224 as i64) != 1_i64) { 336 } else { 342 });
        }
        336 => {
            l.v233 = ({ let _ = ((0_i64.wrapping_add(1_i64)).wrapping_add(((((((l.v349 as i64).wrapping_add(0_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); ({ let _ = 0_i64; (0_i64.wrapping_add(1_i64)) }) });
            l.v328 = (sub_1302460(&[0_i64, 0_i64]) as i8);
            l.v235 = ((l.v234 as i64) as i8);
            return Some(if (l.v221 != 0_i64) { 337 } else { 338 });
        }
        337 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(338);
        }
        338 => {
            return Some(if (_InterlockedDecrement64(&[l.v225]) == 0_i64) { 339 } else { 340 });
        }
        339 => {
            let _ = sub_19bff20(&[0_i64]);
            return Some(340);
        }
        340 => {
            l.v30 = (0_i64 as u64);
            l.v207 = l.v331;
            l.v232 = ((l.v235 as i64) as i8);
            l.v230 = ((l.v328 as i64) as i8);
            return Some(394);
        }
        341 => {
            return Some(342);
        }
        342 => {
            let _ = ((l.v347.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v347.wrapping_add(0_i64)), 1881195675648_i64);
            let _ = sub_18406f0(&[0_i64, 0_i64, (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
            return Some(if ((((l.fd.wrapping_add(0_i64)) as u8) as i64) != 0_i64) { 343 } else { 347 });
        }
        343 => {
            l.v30 = (0_i64 as u64);
            l.v207 = l.v331;
            return Some(if ((((l.v374 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v374 & 3_i64) != 0_i64)) { 344 } else { 345 });
        }
        344 => {
            let _ = (0_i64.wrapping_sub(1_i64));
            return Some(345);
        }
        345 => {
            return Some(352);
        }
        346 => {
            return Some(347);
        }
        347 => {
            l.v238 = ((l.fd.wrapping_add(1_i64)) as i32);
            l.v30 = (0_i64 as u64);
            l.v207 = l.v331;
            return Some(if ((sub_13ba520(&[(0_i64.wrapping_add(1_i64))]) & 1_i64) != 0_i64) { 348 } else { 358 });
        }
        348 => {
            return Some(349);
        }
        349 => {
            return Some(if ((((l.v239 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v239 & 3_i64) != 0_i64)) { 350 } else { 351 });
        }
        350 => {
            let _ = (0_i64.wrapping_sub(1_i64));
            return Some(351);
        }
        351 => {
            let _ = close(&[0_i64]);
            return Some(352);
        }
        352 => {
            l.v236 = (l.v341 as i16);
            l.v237 = (((l.v361 as i64).wrapping_add(0_i64)) as i32);
            return Some(if ((l.addr.wrapping_add(0_i64)) == 0_i64) { 353 } else { 355 });
        }
        353 => {
            return Some(405);
        }
        354 => {
            return Some(355);
        }
        355 => {
            let _ = free(&[0_i64]);
            return Some(356);
        }
        356 => {
            l.v236 = (l.v341 as i16);
            l.v237 = (((l.v361 as i64).wrapping_add(0_i64)) as i32);
            return Some(405);
        }
        357 => {
            return Some(358);
        }
        358 => {
            return Some(if (l.v239 < 0_i64) { 359 } else { 361 });
        }
        359 => {
            l.v239 = sub_182dc20(&[0_i64, 0_i64, 0_i64]);
            return Some(349);
        }
        _ => None,
    }
}

// split-helper 10/19 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12ff720_part9(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __errno_location = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let close = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let mmap64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let munmap = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1302460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sysconf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(361);
        }
        361 => {
            l.v329 = ((l.v238 as i64) as i32);
            return Some(if (0_i64 == 0_i64) { 362 } else { 366 });
        }
        362 => {
            l.v240 = l.v239;
            l.v241 = sysconf(&[0_i64]);
            l.v239 = l.v240;
            let _ = (0_i64, l.v241);
            return Some(if (l.v241 == 0_i64) { 363 } else { 365 });
        }
        363 => {
            return Some(713);
        }
        364 => {
            return Some(365);
        }
        365 => {
            return Some(366);
        }
        366 => {
            l.v242 = l.v239;
            l.v243 = mmap64(&[0_i64, (({ let _ = (0_i64, [(if (l.v239 == 0_i64) { 1_i64 } else { 0_i64 })]); 0_i64 }).wrapping_add(l.v239)), 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (l.v243 == -1_i64) { 367 } else { 371 });
        }
        367 => {
            l.v249 = __errno_location(&[]);
            return Some(if (0_i64 != 0_i64) { 368 } else { 369 });
        }
        368 => {
            let _ = (0_i64, 0_i64);
            return Some(369);
        }
        369 => {
            l.v239 = ((l.v249.wrapping_shl((32_i64 as u32))) | 2_i64);
            l.v238 = ((l.v329 as i64) as i32);
            return Some(349);
        }
        370 => {
            return Some(371);
        }
        371 => {
            l.v345 = (l.v243 as u64);
            l.v391 = l.v242;
            l.v230 = (sub_1302460(&[0_i64, 0_i64]) as i8);
            l.v356 = ((l.v244 as i64) as i32);
            l.v245 = (0_i64 as u64);
            return Some(if (0_i64 == 0_i64) { 372 } else { 376 });
        }
        372 => {
            l.v245 = (sysconf(&[0_i64]) as u64);
            let _ = (0_i64, (l.v245 as i64));
            return Some(if ((l.v245 as i64) == 0_i64) { 373 } else { 375 });
        }
        373 => {
            return Some(170);
        }
        374 => {
            return Some(375);
        }
        375 => {
            return Some(376);
        }
        376 => {
            l.v246 = ((l.v345 as i64) as u64);
            l.v247 = ((l.v329 as i64) as i32);
            return Some(if ((((l.v245 as i64) | (l.v345 as i64)).wrapping_shr((32_i64 as u32))) != 0_i64) { 377 } else { 378 });
        }
        377 => {
            l.v248 = (({ let _d = (l.v245 as i64); if _d == 0 { 0_i64 } else { (l.v345 as i64).wrapping_rem(_d) } }) as u64);
            return Some(379);
        }
        378 => {
            l.v248 = (({ let _d = (l.v245 as i64); if _d == 0 { 0_i64 } else { (l.v345 as i64).wrapping_rem(_d) } }) as u64);
            return Some(379);
        }
        379 => {
            l.v299 = ((l.v391.wrapping_add((l.v248 as i64))) as u64);
            return Some(if ((l.v299 as i64) == 0_i64) { 380 } else { 382 });
        }
        380 => {
            l.v299 = (1_i64 as u64);
            return Some(391);
        }
        381 => {
            return Some(382);
        }
        382 => {
            l.v300 = (0_i64 as u64);
            return Some(if (0_i64 == 0_i64) { 383 } else { 387 });
        }
        383 => {
            l.v301 = ((l.v299 as i64) as u64);
            l.v302 = sysconf(&[0_i64]);
            l.v299 = ((l.v301 as i64) as u64);
            l.v246 = ((l.v345 as i64) as u64);
            l.v247 = ((l.v329 as i64) as i32);
            l.v300 = (l.v302 as u64);
            let _ = (0_i64, l.v302);
            return Some(if (l.v302 == 0_i64) { 384 } else { 386 });
        }
        384 => {
            return Some(179);
        }
        385 => {
            return Some(386);
        }
        386 => {
            return Some(387);
        }
        387 => {
            return Some(if ((((l.v300 as i64) | (l.v246 as i64)).wrapping_shr((32_i64 as u32))) != 0_i64) { 388 } else { 389 });
        }
        388 => {
            l.v303 = (({ let _d = (l.v300 as i64); if _d == 0 { 0_i64 } else { (l.v246 as i64).wrapping_rem(_d) } }) as u64);
            return Some(390);
        }
        389 => {
            l.v303 = (({ let _d = (l.v300 as i64); if _d == 0 { 0_i64 } else { (l.v246 as i64).wrapping_rem(_d) } }) as u64);
            return Some(390);
        }
        390 => {
            l.v246 = ((l.v246 as i64).wrapping_sub((l.v303 as i64)) as u64);
            return Some(391);
        }
        391 => {
            let _ = munmap(&[0_i64, 0_i64]);
            let _ = close(&[0_i64]);
            return Some(if ((l.addr.wrapping_add(0_i64)) != 0_i64) { 392 } else { 393 });
        }
        392 => {
            let _ = free(&[0_i64]);
            return Some(393);
        }
        393 => {
            l.v232 = ((l.v356 as i64) as i8);
            return Some(394);
        }
        394 => {
            l.v236 = (l.v341 as i16);
            l.v237 = (((l.v361 as i64).wrapping_add(0_i64)) as i32);
            return Some(if (((l.v230 as i64) & 1_i64) != 0_i64) { 395 } else { 404 });
        }
        395 => {
            l.v236 = (l.v341 as i16);
            return Some(if (l.v341 == 400_i64) { 396 } else { 397 });
        }
        396 => {
            l.v236 = (700_i64 as i16);
            return Some(397);
        }
        397 => {
            return Some(if (((l.v232 as i64) & 1_i64) == 0_i64) { 398 } else { 399 });
        }
        398 => {
            l.v236 = (l.v341 as i16);
            return Some(399);
        }
        399 => {
            l.v237 = (((l.v361 as i64).wrapping_add(0_i64)) as i32);
            return Some(if (((l.v361 as i64).wrapping_add(0_i64)) == 0_i64) { 400 } else { 401 });
        }
        _ => None,
    }
}

// split-helper 11/19 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12ff720_part10(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            l.v237 = (1_i64 as i32);
            return Some(401);
        }
        401 => {
            return Some(if (((l.v232 as i64) & 2_i64) == 0_i64) { 402 } else { 403 });
        }
        402 => {
            l.v237 = (((l.v361 as i64).wrapping_add(0_i64)) as i32);
            return Some(403);
        }
        403 => {
            return Some(404);
        }
        404 => {
            return Some(405);
        }
        405 => {
            l.v330 = ((l.v236 as i64) as i16);
            l.v345 = ((((((l.v345 as i64) >> 32) << 32) | (((l.v237 as i64) as u32) as i64))) as u64);
            return Some(if (l.v207 == 0_i64) { 406 } else { 456 });
        }
        406 => {
            l.v263 = 0_i64;
            l.v66 = l.v327;
            let _ = (0_i64, l.v359);
            return Some(if (l.v341 != (l.v236 as i64)) { 407 } else { 409 });
        }
        407 => {
            return Some(488);
        }
        408 => {
            return Some(409);
        }
        409 => {
            return Some(410);
        }
        410 => {
            return Some(if (((l.v361 as i64).wrapping_add(0_i64)) != (l.v237 as i64)) { 411 } else { 413 });
        }
        411 => {
            return Some(488);
        }
        412 => {
            return Some(413);
        }
        413 => {
            return Some(if (l.v207 != 0_i64) { 414 } else { 425 });
        }
        414 => {
            l.v264 = l.v263;
            l.v265 = (l.v263.wrapping_add(1_i64));
            l.m = 0_i64;
            return Some(415);
        }
        415 => {
            return Some(if (l.m != l.v207) { 416 } else { 420 });
        }
        416 => {
            return Some(if ((l.v265.wrapping_sub(1_i64)) != 0_i64) { 418 } else { 419 });
        }
        417 => {
            l.m = (l.m as i64).wrapping_add(1_i64) as i64;
            return Some(415);
        }
        418 => {
            let _ = free(&[0_i64]);
            return Some(419);
        }
        419 => {
            l.v265 = (l.v265 as i64).wrapping_add(4_i64);
            return Some(415);
        }
        420 => {
            let _ = free(&[0_i64]);
            l.v267 = ((l.v344.wrapping_add(0_i64)).wrapping_add(8_i64));
            l.v268 = l.v207;
            l.v203 = (l.v327.wrapping_add(57_i64));
            return Some(421);
        }
        421 => {
            return Some(if ((l.v267.wrapping_sub(1_i64)) != 0_i64) { 422 } else { 423 });
        }
        422 => {
            let _ = free(&[0_i64]);
            return Some(423);
        }
        423 => {
            l.v267 = (l.v267 as i64).wrapping_add(4_i64);
            l.v268 = (l.v268 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v268 != 0_i64) { 421 } else { 424 });
        }
        424 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            let _ = (0_i64, l.v359);
            return Some(425);
        }
        425 => {
            l.v269 = ((l.v358 ^ -9223372036854775808_i64) as u64);
            return Some(if (l.v358 >= 0_i64) { 426 } else { 427 });
        }
        426 => {
            l.v269 = (2_i64 as u64);
            return Some(427);
        }
        427 => {
            return Some(if ((l.v269 as i64) != 0_i64) { 428 } else { 439 });
        }
        428 => {
            return Some(if ((l.v269 as i64) == 1_i64) { 429 } else { 433 });
        }
        429 => {
            return Some(if (l.v355 != 0_i64) { 430 } else { 431 });
        }
        430 => {
            let _ = free(&[0_i64]);
            return Some(431);
        }
        431 => {
            return Some(441);
        }
        432 => {
            return Some(433);
        }
        433 => {
            return Some(if (l.v358 != 0_i64) { 434 } else { 435 });
        }
        434 => {
            let _ = free(&[0_i64]);
            return Some(435);
        }
        435 => {
            l.v270 = l.v365;
            return Some(if (_InterlockedDecrement64(&[l.v365]) != 0_i64) { 436 } else { 438 });
        }
        436 => {
            return Some(441);
        }
        437 => {
            return Some(438);
        }
        438 => {
            return Some(454);
        }
        439 => {
            l.v270 = l.v355;
            return Some(if (_InterlockedDecrement64(&[l.v355]) != 0_i64) { 440 } else { 453 });
        }
        _ => None,
    }
}

// split-helper 12/19 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12ff720_part11(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bff20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(441);
        }
        441 => {
            return Some(if (l.v207 != 0_i64) { 442 } else { 447 });
        }
        442 => {
            l.v271 = (l.v342.wrapping_add(8_i64));
            return Some(443);
        }
        443 => {
            return Some(if ((l.v271.wrapping_sub(1_i64)) != 0_i64) { 444 } else { 445 });
        }
        444 => {
            let _ = free(&[0_i64]);
            return Some(445);
        }
        445 => {
            l.v271 = (l.v271 as i64).wrapping_add(4_i64);
            l.v207 = (l.v207 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v207 != 0_i64) { 443 } else { 446 });
        }
        446 => {
            return Some(447);
        }
        447 => {
            return Some(if (l.v368 != 0_i64) { 448 } else { 449 });
        }
        448 => {
            let _ = free(&[0_i64]);
            return Some(449);
        }
        449 => {
            l.v202 = l.v363;
            return Some(if (l.v369 != 0_i64) { 450 } else { 451 });
        }
        450 => {
            let _ = free(&[0_i64]);
            return Some(451);
        }
        451 => {
            return Some(545);
        }
        452 => {
            return Some(453);
        }
        453 => {
            return Some(454);
        }
        454 => {
            let _ = sub_19bff20(&[0_i64]);
            return Some(441);
        }
        455 => {
            return Some(456);
        }
        456 => {
            l.v30 = (l.ptra as u64);
            let _ = ((l.addr.wrapping_add(0_i64)), malloc(&[0_i64]));
            return Some(if ((l.addr.wrapping_add(0_i64)) == 0_i64) { 457 } else { 459 });
        }
        457 => {
            return Some(712);
        }
        458 => {
            return Some(459);
        }
        459 => {
            l.v250 = 0_i64;
            l.v251 = l.v342;
            l.v252 = 0_i64;
            return Some(460);
        }
        460 => {
            return Some(if ((l.v30 as i64) == l.v250) { 461 } else { 463 });
        }
        461 => {
            return Some(470);
        }
        462 => {
            return Some(463);
        }
        463 => {
            let _ = (0_i64, (l.v251.wrapping_add(2_i64)));
            return Some(if (0_i64 != 0_i64) { 464 } else { 468 });
        }
        464 => {
            l.v256 = (l.v251.wrapping_add(1_i64));
            l.v257 = malloc(&[(0_i64.wrapping_add(2_i64))]);
            return Some(if (l.v257 == 0_i64) { 465 } else { 467 });
        }
        465 => {
            return Some(587);
        }
        466 => {
            return Some(467);
        }
        467 => {
            l.v253 = l.v257;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v30 = (l.ptra as u64);
            return Some(469);
        }
        468 => {
            l.v253 = 1_i64;
            return Some(469);
        }
        469 => {
            l.v252 = (l.v252 as i64).wrapping_add(1_i64) as i64;
            l.v254 = ((l.v251.wrapping_add(24_i64)) as i8);
            l.v251 = (l.v251 as i64).wrapping_add(4_i64);
            l.v255 = (l.addr.wrapping_add(0_i64));
            let _ = (((l.addr.wrapping_add(0_i64)).wrapping_add(l.v250)), 0_i64);
            let _ = ((l.v255.wrapping_add((l.v250.wrapping_add(8_i64)))), l.v253);
            let _ = ((l.v255.wrapping_add((l.v250.wrapping_add(16_i64)))), 0_i64);
            let _ = ((l.v255.wrapping_add((l.v250.wrapping_add(24_i64)))), (l.v254 as i64));
            l.v250 = (l.v250 as i64).wrapping_add(32_i64);
            l.v207 = l.v331;
            return Some(if (l.v331 != l.v252) { 460 } else { 470 });
        }
        470 => {
            return Some(if (l.v207 == 0_i64) { 471 } else { 476 });
        }
        471 => {
            l.v66 = l.v327;
            l.v203 = (l.v327.wrapping_add(57_i64));
            l.v30 = (0_i64 as u64);
            l.v237 = ((((((l.v237 as i64) >> 8) << 8) | (((l.v345 as i64) as u8) as i64))) as i32);
            l.v263 = (l.addr.wrapping_add(0_i64));
            let _ = (0_i64, l.v359);
            return Some(if (l.v341 != (l.v330 as i64)) { 472 } else { 474 });
        }
        472 => {
            return Some(488);
        }
        473 => {
            return Some(474);
        }
        474 => {
            return Some(410);
        }
        475 => {
            return Some(476);
        }
        476 => {
            l.v258 = 24_i64;
            l.v259 = l.v207;
            l.v66 = l.v327;
            return Some(477);
        }
        477 => {
            l.v260 = (l.v344.wrapping_add(0_i64));
            l.v261 = (((l.v344.wrapping_add(0_i64)).wrapping_add((l.v258.wrapping_sub(8_i64)))) as u64);
            l.v262 = (l.addr.wrapping_add(0_i64));
            return Some(if (((l.v261 as i64) != ((l.addr.wrapping_add(0_i64)).wrapping_add((l.v258.wrapping_sub(8_i64))))) || (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v344.wrapping_add(0_i64)).wrapping_add((l.v258.wrapping_sub(16_i64))))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.addr.wrapping_add(0_i64)).wrapping_add((l.v258.wrapping_sub(16_i64))))]); 0_i64 }), 0_i64]) != 0_i64)) { 478 } else { 480 });
        }
        478 => {
            l.v203 = (l.v327.wrapping_add(57_i64));
            l.v263 = l.v262;
            return Some(488);
        }
        479 => {
            return Some(480);
        }
        _ => None,
    }
}

// split-helper 13/19 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12ff720_part12(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bff20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_383d30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            return Some(if ((l.v260.wrapping_add(l.v258)) != (((l.v262.wrapping_add(({ let _d = 8_i64; if _d == 0 { 0_i64 } else { l.v258.wrapping_div(_d) } }))) as u8) as i64)) { 481 } else { 483 });
        }
        481 => {
            l.v203 = (l.v327.wrapping_add(57_i64));
            l.v263 = (l.addr.wrapping_add(0_i64));
            return Some(488);
        }
        482 => {
            return Some(483);
        }
        483 => {
            l.v258 = (l.v258 as i64).wrapping_add(32_i64);
            l.v259 = (l.v259 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v259 != 0_i64) { 477 } else { 484 });
        }
        484 => {
            l.v203 = (l.v327.wrapping_add(57_i64));
            l.v237 = ((((((l.v237 as i64) >> 8) << 8) | (((l.v345 as i64) as u8) as i64))) as i32);
            l.v263 = (l.addr.wrapping_add(0_i64));
            l.v30 = (0_i64 as u64);
            let _ = (0_i64, l.v359);
            return Some(if (l.v341 == (l.v330 as i64)) { 485 } else { 487 });
        }
        485 => {
            return Some(410);
        }
        486 => {
            return Some(487);
        }
        487 => {
            return Some(488);
        }
        488 => {
            return Some(if (l.v207 != 0_i64) { 489 } else { 496 });
        }
        489 => {
            l.v272 = l.v263;
            l.v273 = (l.v263.wrapping_add(1_i64));
            l.n = l.v207;
            return Some(490);
        }
        490 => {
            return Some(if (l.n != 0_i64) { 491 } else { 495 });
        }
        491 => {
            return Some(if ((l.v273.wrapping_sub(1_i64)) != 0_i64) { 493 } else { 494 });
        }
        492 => {
            l.n = (l.n as i64).wrapping_sub(1_i64) as i64;
            return Some(490);
        }
        493 => {
            let _ = free(&[0_i64]);
            return Some(494);
        }
        494 => {
            l.v273 = (l.v273 as i64).wrapping_add(4_i64);
            return Some(490);
        }
        495 => {
            let _ = free(&[0_i64]);
            l.v203 = (l.v327.wrapping_add(57_i64));
            return Some(496);
        }
        496 => {
            let _ = sub_383d30(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v280 = ((l.v360 as i64) as i32);
            l.v281 = ((l.v66.wrapping_add(33_i64)).wrapping_add(1_i64));
            return Some(if ((((l.v66.wrapping_add(34_i64)).wrapping_add(0_i64)) > (l.v360 as i64)) && ((l.v281 != 0_i64) && ((l.v281.wrapping_add((l.v370.wrapping_add(112_i64)))) == (l.v346 as i64)))) { 497 } else { 529 });
        }
        497 => {
            l.v282 = (l.v370.wrapping_add(l.v281));
            l.v283 = l.v282;
            l.ptra = (l.v282.wrapping_add(8_i64));
            l.v284 = (l.v282.wrapping_add(16_i64));
            let _ = ((l.addr.wrapping_add(0_i64)), (l.v282.wrapping_add(24_i64)));
            l.v341 = (l.v282.wrapping_add(32_i64));
            l.v285 = (l.v282.wrapping_add(48_i64));
            l.v286 = (l.v282.wrapping_add(56_i64));
            l.v287 = (l.v282.wrapping_add(64_i64));
            l.v288 = (l.v282.wrapping_add(72_i64));
            let _ = (l.v282, ((l.v66.wrapping_add(34_i64)).wrapping_add(2_i64)));
            let _ = (((l.v66.wrapping_add(34_i64)).wrapping_add(2_i64)), (l.v280 as i64));
            let _ = ((((l.v66.wrapping_add(34_i64)).wrapping_add(3_i64)).wrapping_neg()).wrapping_neg());
            let _ = ((l.v282.wrapping_add(112_i64)), ((l.v346 as i64).wrapping_add(1_i64)));
            return Some(if (l.v283 != -1_i64) { 498 } else { 528 });
        }
        498 => {
            l.v289 = ((l.v285 ^ -9223372036854775808_i64) as u64);
            return Some(if (l.v285 >= 0_i64) { 499 } else { 500 });
        }
        499 => {
            l.v289 = (2_i64 as u64);
            return Some(500);
        }
        500 => {
            return Some(if ((l.v289 as i64) == 0_i64) { 501 } else { 506 });
        }
        501 => {
            return Some(if (_InterlockedDecrement64(&[l.v286]) != 0_i64) { 502 } else { 504 });
        }
        502 => {
            return Some(517);
        }
        503 => {
            return Some(504);
        }
        504 => {
            return Some(515);
        }
        505 => {
            return Some(506);
        }
        506 => {
            return Some(if ((l.v289 as i64) == 1_i64) { 507 } else { 511 });
        }
        507 => {
            return Some(if (l.v286 != 0_i64) { 508 } else { 509 });
        }
        508 => {
            let _ = free(&[0_i64]);
            return Some(509);
        }
        509 => {
            return Some(517);
        }
        510 => {
            return Some(511);
        }
        511 => {
            return Some(if (l.v285 != 0_i64) { 512 } else { 513 });
        }
        512 => {
            let _ = free(&[0_i64]);
            return Some(513);
        }
        513 => {
            return Some(if (_InterlockedDecrement64(&[l.v288]) == 0_i64) { 514 } else { 516 });
        }
        514 => {
            l.v286 = l.v288;
            return Some(515);
        }
        515 => {
            let _ = sub_19bff20(&[0_i64]);
            return Some(516);
        }
        516 => {
            return Some(517);
        }
        517 => {
            return Some(if (l.v284 != 0_i64) { 518 } else { 523 });
        }
        518 => {
            l.v290 = (l.ptra.wrapping_add(1_i64));
            return Some(519);
        }
        519 => {
            return Some(if ((l.v290.wrapping_sub(1_i64)) != 0_i64) { 520 } else { 521 });
        }
        _ => None,
    }
}

// split-helper 14/19 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12ff720_part13(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_178980 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_383d30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            let _ = free(&[0_i64]);
            return Some(521);
        }
        521 => {
            l.v290 = (l.v290 as i64).wrapping_add(4_i64);
            l.v284 = (l.v284 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v284 != 0_i64) { 519 } else { 522 });
        }
        522 => {
            return Some(523);
        }
        523 => {
            return Some(if (l.v283 != 0_i64) { 524 } else { 525 });
        }
        524 => {
            let _ = free(&[0_i64]);
            return Some(525);
        }
        525 => {
            l.v66 = l.v327;
            return Some(if ((l.addr.wrapping_add(0_i64)) != 0_i64) { 526 } else { 527 });
        }
        526 => {
            let _ = free(&[0_i64]);
            return Some(527);
        }
        527 => {
            return Some(528);
        }
        528 => {
            return Some(529);
        }
        529 => {
            let _ = sub_383d30(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v291 = (((l.v66.wrapping_add(34_i64)).wrapping_add(0_i64)) as u64);
            l.v292 = (((l.v66.wrapping_add(34_i64)).wrapping_add(2_i64)) as u64);
            return Some(if ((l.v291 as i64) > (l.v292 as i64)) { 530 } else { 532 });
        }
        530 => {
            l.v293 = ((l.v66.wrapping_add(33_i64)).wrapping_add(1_i64));
            l.v294 = (120_i64.wrapping_mul((l.v292 as i64)));
            l.v295 = ((l.v293.wrapping_add(((120_i64.wrapping_mul((l.v292 as i64))).wrapping_add(112_i64)))) as i32);
            let _ = (((l.v66.wrapping_add(34_i64)).wrapping_add(2_i64)), (l.v293.wrapping_add((120_i64.wrapping_mul((l.v292 as i64))))));
            let _ = ((l.v293.wrapping_add(l.v294)), l.v368);
            let _ = ((l.v293.wrapping_add((l.v294.wrapping_add(8_i64)))), l.v342);
            let _ = (0_i64, l.v331);
            let _ = ((l.v293.wrapping_add((l.v294.wrapping_add(16_i64)))), l.v331);
            let _ = ((l.v293.wrapping_add((l.v294.wrapping_add(24_i64)))), l.v369);
            let _ = ((l.v293.wrapping_add((l.v294.wrapping_add(32_i64)))), l.v366);
            let _ = ((l.v293.wrapping_add((l.v294.wrapping_add(40_i64)))), l.v385);
            let _ = ((l.v293.wrapping_add((l.v294.wrapping_add(48_i64)))), l.v358);
            let _ = ((l.v293.wrapping_add((l.v294.wrapping_add(56_i64)))), l.v355);
            let _ = ((l.v293.wrapping_add((l.v294.wrapping_add(64_i64)))), l.v357);
            let _ = ((l.v293.wrapping_add((l.v294.wrapping_add(72_i64)))), l.v365);
            let _ = ((l.v293.wrapping_add((l.v294.wrapping_add(80_i64)))), l.v364);
            l.v295 = (((l.v295 as i64) | 1_i64) as i32);
            let _ = ((l.v293.wrapping_add((l.v294.wrapping_add(88_i64)))), (l.v295 as i64));
            let _ = ((l.v293.wrapping_add((l.v294.wrapping_add(92_i64)))), (l.v292 as i64));
            let _ = ((l.v293.wrapping_add((l.v294.wrapping_add(96_i64)))), (l.v388 as i64));
            let _ = ((l.v293.wrapping_add((l.v294.wrapping_add(100_i64)))), (l.v330 as i64));
            let _ = ((l.v293.wrapping_add((l.v294.wrapping_add(102_i64)))), (l.v333 as i64));
            let _ = ((l.v293.wrapping_add((l.v294.wrapping_add(103_i64)))), (l.v345 as i64));
            let _ = ((l.v293.wrapping_add((l.v294.wrapping_add(104_i64)))), l.v386);
            let _ = ((l.v293.wrapping_add((l.v294.wrapping_add(112_i64)))), (l.v295 as i64));
            l.v30 = (0_i64 as u64);
            let _ = (0_i64, l.v359);
            return Some(538);
        }
        531 => {
            return Some(532);
        }
        532 => {
            let _ = (0_i64, l.v359);
            let _ = (0_i64, l.v331);
            return Some(if ((l.v291 as i64) > 4294967294_i64) { 533 } else { 535 });
        }
        533 => {
            return Some(148);
        }
        534 => {
            return Some(535);
        }
        535 => {
            return Some(if ((l.v291 as i64) == ((l.v66.wrapping_add(33_i64)).wrapping_add(0_i64))) { 536 } else { 537 });
        }
        536 => {
            let _ = sub_178980(&[(0_i64.wrapping_add(33_i64))]);
            return Some(537);
        }
        537 => {
            l.v296 = ((l.v66.wrapping_add(33_i64)).wrapping_add(1_i64));
            l.v297 = (120_i64.wrapping_mul((l.v291 as i64)));
            let _ = ((l.v296.wrapping_add(l.v297)), l.v368);
            let _ = ((l.v296.wrapping_add((l.v297.wrapping_add(8_i64)))), l.v342);
            let _ = ((l.v296.wrapping_add((l.v297.wrapping_add(16_i64)))), l.v331);
            let _ = ((l.v296.wrapping_add((l.v297.wrapping_add(24_i64)))), l.v369);
            let _ = ((l.v296.wrapping_add((l.v297.wrapping_add(32_i64)))), l.v366);
            let _ = ((l.v296.wrapping_add((l.v297.wrapping_add(40_i64)))), l.v385);
            let _ = ((l.v296.wrapping_add((l.v297.wrapping_add(48_i64)))), l.v358);
            let _ = ((l.v296.wrapping_add((l.v297.wrapping_add(56_i64)))), l.v355);
            let _ = ((l.v296.wrapping_add((l.v297.wrapping_add(64_i64)))), l.v357);
            let _ = ((l.v296.wrapping_add((l.v297.wrapping_add(72_i64)))), l.v365);
            let _ = ((l.v296.wrapping_add((l.v297.wrapping_add(80_i64)))), l.v364);
            let _ = ((l.v296.wrapping_add((l.v297.wrapping_add(88_i64)))), 1_i64);
            let _ = ((l.v296.wrapping_add((l.v297.wrapping_add(92_i64)))), (l.v291 as i64));
            let _ = ((l.v296.wrapping_add((l.v297.wrapping_add(96_i64)))), (l.v388 as i64));
            let _ = ((l.v296.wrapping_add((l.v297.wrapping_add(100_i64)))), (l.v330 as i64));
            let _ = ((l.v296.wrapping_add((l.v297.wrapping_add(102_i64)))), (l.v333 as i64));
            let _ = ((l.v296.wrapping_add((l.v297.wrapping_add(103_i64)))), (l.v345 as i64));
            let _ = ((l.v296.wrapping_add((l.v297.wrapping_add(104_i64)))), l.v386);
            let _ = ((l.v296.wrapping_add((l.v297.wrapping_add(112_i64)))), 1_i64);
            let _ = (((l.v66.wrapping_add(34_i64)).wrapping_add(0_i64)), ((l.v291 as i64).wrapping_add(1_i64)));
            let _ = (((l.v66.wrapping_add(34_i64)).wrapping_add(2_i64)), ((l.v291 as i64).wrapping_add(1_i64)));
            l.v30 = (0_i64 as u64);
            return Some(538);
        }
        538 => {
            let _ = ((0_i64.wrapping_add(34_i64)).wrapping_add(3_i64));
            l.v202 = l.v363;
            return Some(if (0_i64 != 0_i64) { 539 } else { 544 });
        }
        539 => {
            l.v298 = ((l.v344.wrapping_add(0_i64)).wrapping_add(8_i64));
            return Some(540);
        }
        540 => {
            return Some(if ((l.v298.wrapping_sub(1_i64)) != 0_i64) { 541 } else { 542 });
        }
        541 => {
            let _ = free(&[0_i64]);
            return Some(542);
        }
        542 => {
            l.v298 = (l.v298 as i64).wrapping_add(4_i64);
            let _ = ((0_i64.wrapping_neg()).wrapping_neg());
            return Some(if (0_i64 != 0_i64) { 540 } else { 543 });
        }
        543 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            l.v202 = l.v363;
            return Some(544);
        }
        544 => {
            return Some(545);
        }
        545 => {
            let _ = (0_i64, 8_i64);
            return Some(if (0_i64 != l.v202) { 546 } else { 548 });
        }
        546 => {
            return Some(273);
        }
        547 => {
            return Some(548);
        }
        548 => {
            return Some(550);
        }
        549 => {
            return Some(273);
        }
        550 => {
            return Some(if (l.v393 != 0_i64) { 551 } else { 552 });
        }
        551 => {
            let _ = free(&[0_i64]);
            return Some(552);
        }
        552 => {
            return Some(553);
        }
        553 => {
            let _ = ((l.v347.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v347.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v348.wrapping_add(0_i64)), 0_i64);
            l.v304 = ((l.v66.wrapping_add(33_i64)).wrapping_add(1_i64));
            l.v305 = ((l.v66.wrapping_add(34_i64)).wrapping_add(0_i64));
            l.v306 = (l.v304.wrapping_add((120_i64.wrapping_mul(l.v305))));
            l.v307 = 120_i64;
            return Some(if (l.v305 == 0_i64) { 554 } else { 555 });
        }
        554 => {
            l.v307 = 0_i64;
            return Some(555);
        }
        555 => {
            l.v308 = (l.v304.wrapping_add(l.v307));
            l.v309 = 0_i64;
            l.v30 = (0_i64 as u64);
            let _ = (0_i64, 0_i64);
            l.ptrb = (l.v304.wrapping_add((120_i64.wrapping_mul(l.v305))));
            return Some(556);
        }
        556 => {
            let _ = ((l.addr.wrapping_add(0_i64)), (l.v30 as i64));
            return Some(557);
        }
        557 => {
            return Some(if (l.v367 != 0_i64) { 558 } else { 603 });
        }
        558 => {
            return Some(559);
        }
        559 => {
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/19 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12ff720_part14(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            return Some(if (l.v308 == l.v306) { 561 } else { 563 });
        }
        561 => {
            return Some(610);
        }
        562 => {
            return Some(563);
        }
        563 => {
            l.v310 = l.v308;
            l.v308 = (l.v308 as i64).wrapping_add(120_i64);
            return Some(if (((l.v310.wrapping_add(112_i64)) & 1_i64) == 0_i64) { 559 } else { 564 });
        }
        564 => {
            l.v319 = (({ let _ = (0_i64, [({ let _ = (-1065810590584100411_i64.wrapping_mul(((l.v310.wrapping_add(23_i64)) | ((l.v310.wrapping_add(22_i64)).wrapping_shl((32_i64 as u32)))))); 26_i64 })]); 0_i64 }) as u64);
            l.v321 = (_mm_cvtsi32_si128(&[((l.v319 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v322 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v321 as i64), (l.v321 as i64)]), 0_i64]), 68_i64]) as i128);
            l.ii = 0_i64;
            return Some(565);
        }
        565 => {
            return Some(if true { 566 } else { 578 });
        }
        566 => {
            l.v315 = (((l.v343 as i64) & (l.v319 as i64)) as u64);
            l.v316 = (_mm_loadu_si128(&[(((l.v362 as i64).wrapping_add(0_i64)).wrapping_add((l.v315 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v316 as i64), (l.v322 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 568 } else { 574 });
        }
        567 => {
            l.ii = (l.ii as i64).wrapping_add(16_i64);
            return Some(565);
        }
        568 => {
            return Some(569);
        }
        569 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (8_i64.wrapping_mul(((l.v343 as i64) & ((l.v315 as i64).wrapping_add(0_i64))))));
            return Some(if ((l.v310.wrapping_add(11_i64)) == (((l.v362 as i64).wrapping_add(0_i64)).wrapping_sub((0_i64.wrapping_sub(8_i64))))) { 570 } else { 572 });
        }
        570 => {
            return Some(560);
        }
        571 => {
            return Some(572);
        }
        572 => {
            l.v318 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v318 = ((((((l.v318 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v318 as i64));
            return Some(if ((l.v318 as i64) != 0_i64) { 569 } else { 573 });
        }
        573 => {
            return Some(574);
        }
        574 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v316 as i64), -1_i64])]) != 0_i64) { 575 } else { 577 });
        }
        575 => {
            return Some(578);
        }
        576 => {
            return Some(577);
        }
        577 => {
            l.v319 = ((l.ii.wrapping_add(((l.v315 as i64).wrapping_add(16_i64)))) as u64);
            return Some(565);
        }
        578 => {
            return Some(579);
        }
        579 => {
            return Some(if ((l.v310.wrapping_add(2_i64)) != 0_i64) { 580 } else { 602 });
        }
        580 => {
            l.v311 = (l.v310.wrapping_add(1_i64));
            l.v312 = ((l.v30 as i64) as u64);
            l.v313 = (l.v311.wrapping_add(8_i64));
            let _ = (0_i64, (l.v311.wrapping_add(16_i64)));
            return Some(if ((l.v312 as i64) == 0_i64) { 581 } else { 595 });
        }
        581 => {
            return Some(582);
        }
        582 => {
            return Some(if (0_i64 != 0_i64) { 583 } else { 590 });
        }
        583 => {
            l.v323 = malloc(&[0_i64]);
            return Some(if (l.v323 != 0_i64) { 584 } else { 586 });
        }
        584 => {
            l.v331 = l.v323;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(591);
        }
        585 => {
            return Some(586);
        }
        586 => {
            return Some(587);
        }
        587 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(588);
        }
        588 => {
            l.v10 = l.v327;
            l.v11 = ((((l.v327.wrapping_add(1_i64)).wrapping_add(0_i64)).wrapping_sub(1_i64)) as u64);
            return Some(42);
        }
        589 => {
            return Some(590);
        }
        590 => {
            l.v331 = (0_i64.wrapping_add(1_i64));
            return Some(591);
        }
        591 => {
            l.v66 = l.v327;
            l.v324 = (l.addr.wrapping_add(0_i64));
            return Some(if ((l.addr.wrapping_add(0_i64)) == (l.v347.wrapping_add(0_i64))) { 592 } else { 593 });
        }
        592 => {
            let _ = sub_224400(&[0_i64]);
            l.v309 = (l.v347.wrapping_add(1_i64));
            return Some(593);
        }
        593 => {
            l.v325 = (3_i64.wrapping_mul(l.v324));
            let _ = ((l.v309.wrapping_add(l.v325)), 0_i64);
            let _ = ((l.v309.wrapping_add((l.v325.wrapping_add(1_i64)))), l.v331);
            let _ = ((l.v309.wrapping_add((l.v325.wrapping_add(2_i64)))), 0_i64);
            l.v30 = ((l.v324.wrapping_add(1_i64)) as u64);
            let _ = ((l.v348.wrapping_add(0_i64)), (l.v30 as i64));
            let _ = (0_i64, 24_i64);
            l.v306 = l.ptrb;
            return Some(556);
        }
        594 => {
            return Some(595);
        }
        595 => {
            l.v314 = (0_i64 as u64);
            return Some(596);
        }
        596 => {
            return Some(if (((l.v309.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v314 as i64).wrapping_div(_d) } }).wrapping_add(2_i64)))) != 0_i64) || (bcmp(&[(0_i64.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v314 as i64).wrapping_div(_d) } }).wrapping_add(1_i64)))), 0_i64, 0_i64]) != 0_i64)) { 597 } else { 601 });
        }
        597 => {
            l.v314 = ((l.v314 as i64).wrapping_add(24_i64) as u64);
            return Some(if (0_i64 == (l.v314 as i64)) { 598 } else { 600 });
        }
        598 => {
            return Some(582);
        }
        599 => {
            return Some(600);
        }
        _ => None,
    }
}

// split-helper 16/19 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12ff720_part15(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            return Some(596);
        }
        601 => {
            l.v66 = l.v327;
            l.v30 = ((l.addr.wrapping_add(0_i64)) as u64);
            l.v306 = l.ptrb;
            return Some(602);
        }
        602 => {
            return Some(557);
        }
        603 => {
            return Some(604);
        }
        604 => {
            return Some(if (l.v308 != l.v306) { 605 } else { 609 });
        }
        605 => {
            l.v310 = l.v308;
            l.v308 = (l.v308 as i64).wrapping_add(120_i64);
            return Some(if (((l.v310.wrapping_add(112_i64)) & 1_i64) != 0_i64) { 606 } else { 608 });
        }
        606 => {
            return Some(579);
        }
        607 => {
            return Some(608);
        }
        608 => {
            return Some(604);
        }
        609 => {
            return Some(610);
        }
        610 => {
            l.v331 = (l.v347.wrapping_add(0_i64));
            l.ptra = (l.v347.wrapping_add(1_i64));
            return Some(if ((l.v343 as i64) == 0_i64) { 611 } else { 613 });
        }
        611 => {
            let _ = (0_i64, l.size);
            return Some(617);
        }
        612 => {
            return Some(613);
        }
        613 => {
            l.v94 = (((8_i64.wrapping_mul((l.v343 as i64))) & -16_i64) as u64);
            let _ = (0_i64, l.size);
            l.v30 = (((l.v362 as i64).wrapping_add(0_i64)) as u64);
            return Some(if (((l.v94 as i64).wrapping_add((l.v343 as i64))) != -33_i64) { 614 } else { 616 });
        }
        614 => {
            return Some(615);
        }
        615 => {
            l.v30 = (((l.v30 as i64).wrapping_sub(((l.v94 as i64).wrapping_sub(16_i64)))) as u64);
            let _ = free(&[0_i64]);
            return Some(616);
        }
        616 => {
            return Some(617);
        }
        617 => {
            return Some(if (0_i64 == 0_i64) { 618 } else { 623 });
        }
        618 => {
            l.v337 = (0_i64.wrapping_add(1_i64));
            l.v96 = (l.addr.wrapping_add(0_i64));
            return Some(if ((l.addr.wrapping_add(0_i64)) != 0_i64) { 619 } else { 621 });
        }
        619 => {
            return Some(631);
        }
        620 => {
            return Some(621);
        }
        621 => {
            return Some(628);
        }
        622 => {
            return Some(623);
        }
        623 => {
            l.v95 = malloc(&[0_i64]);
            l.v96 = (l.addr.wrapping_add(0_i64));
            return Some(if (l.v95 == 0_i64) { 624 } else { 626 });
        }
        624 => {
            return Some(587);
        }
        625 => {
            return Some(626);
        }
        626 => {
            l.v337 = l.v95;
            let _ = memcpy(&[0_i64, l.src, 0_i64]);
            return Some(if (l.v96 == 0_i64) { 627 } else { 630 });
        }
        627 => {
            return Some(628);
        }
        628 => {
            l.src = 0_i64;
            let _ = ((l.addr.wrapping_add(0_i64)), 0_i64);
            return Some(646);
        }
        629 => {
            return Some(630);
        }
        630 => {
            return Some(631);
        }
        631 => {
            let _ = ((l.v344.wrapping_add(0_i64)), (24_i64.wrapping_mul(l.v96)));
            l.src = malloc(&[(0_i64.wrapping_mul(l.v96))]);
            return Some(if (l.src == 0_i64) { 632 } else { 634 });
        }
        632 => {
            return Some(710);
        }
        633 => {
            return Some(634);
        }
        634 => {
            l.v66 = 0_i64;
            l.v97 = l.ptra;
            l.v71 = 0_i64;
            return Some(635);
        }
        635 => {
            return Some(if ((l.v344.wrapping_add(0_i64)) == l.v66) { 636 } else { 638 });
        }
        636 => {
            return Some(645);
        }
        637 => {
            return Some(638);
        }
        638 => {
            let _ = (0_i64, (l.v97.wrapping_add(2_i64)));
            return Some(if (0_i64 != 0_i64) { 639 } else { 643 });
        }
        639 => {
            let _ = (0_i64, (l.v97.wrapping_add(1_i64)));
            l.v99 = malloc(&[(0_i64.wrapping_add(2_i64))]);
            return Some(if (l.v99 == 0_i64) { 640 } else { 642 });
        }
        _ => None,
    }
}

// split-helper 17/19 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12ff720_part16(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let WORD4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1302180 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1cd190 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(706);
        }
        641 => {
            return Some(642);
        }
        642 => {
            l.v30 = (l.v99 as u64);
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(644);
        }
        643 => {
            l.v30 = (1_i64 as u64);
            return Some(644);
        }
        644 => {
            l.v71 = (l.v71 as i64).wrapping_add(1_i64) as i64;
            l.v97 = (l.v97 as i64).wrapping_add(3_i64);
            l.v98 = l.src;
            let _ = ((l.v66.wrapping_add(l.src)), 0_i64);
            let _ = (((l.v66.wrapping_add(1_i64)).wrapping_add(l.v98)), (l.v30 as i64));
            let _ = (((l.v66.wrapping_add(1_i64)).wrapping_add(l.v98)), 0_i64);
            l.v66 = (l.v66.wrapping_add(24_i64));
            return Some(if ((l.addr.wrapping_add(0_i64)) != l.v71) { 635 } else { 645 });
        }
        645 => {
            l.v66 = l.v327;
            let _ = (0_i64, l.size);
            return Some(646);
        }
        646 => {
            l.v101 = l.v337;
            return Some(647);
        }
        647 => {
            let _ = ((l.v347.wrapping_add(0_i64)), 0_i64);
            let _ = sub_109d230(&[0_i64, 0_i64, 0_i64]);
            l.v102 = ((((l.v347.wrapping_add(0_i64)) as u64).rotate_left(26_i64 as u32) as i64) as u64);
            return Some(if (((l.v66.wrapping_add(67_i64)).wrapping_add(0_i64)) == 0_i64) { 648 } else { 649 });
        }
        648 => {
            let _ = sub_1cd190(&[(0_i64.wrapping_add(66_i64)), (0_i64.wrapping_add(68_i64))]);
            return Some(649);
        }
        649 => {
            l.v338 = l.v101;
            let _ = (0_i64, ((l.v66.wrapping_add(66_i64)).wrapping_add(0_i64)));
            l.v104 = ((l.v66.wrapping_add(66_i64)).wrapping_add(1_i64));
            l.v105 = ((l.v102 as i64).wrapping_shr((57_i64 as u32)));
            l.v106 = (_mm_cvtsi32_si128(&[((l.v102 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v107 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v106 as i64), (l.v106 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v108 = 0_i64;
            l.v109 = (-1_i64 as i128);
            let _ = (0_i64, l.v347);
            l.v110 = 0_i64;
            l.v111 = (0_i64 as i128);
            return Some(650);
        }
        650 => {
            return Some(if (2_i64 != 0_i64) { 651 } else { 669 });
        }
        651 => {
            l.v112 = ((l.v104 & (l.v102 as i64)) as u64);
            l.v113 = (_mm_loadu_si128(&[(0_i64.wrapping_add((l.v112 as i64)))]) as i128);
            l.v114 = (_mm_cmpeq_epi8(&[(l.v113 as i64), (l.v107 as i64)]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v114 as i64)]));
            return Some(if (0_i64 == 0_i64) { 652 } else { 667 });
        }
        652 => {
            return Some(653);
        }
        653 => {
            return Some(if (l.v108 != 1_i64) { 654 } else { 659 });
        }
        654 => {
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v113 as i64)]));
            return Some(if (0_i64 == 0_i64) { 655 } else { 658 });
        }
        655 => {
            l.v108 = 0_i64;
            return Some(656);
        }
        656 => {
            l.v102 = ((l.v110.wrapping_add(((l.v112 as i64).wrapping_add(16_i64)))) as u64);
            l.v110 = (l.v110 as i64).wrapping_add(16_i64);
            return Some(650);
        }
        657 => {
            return Some(658);
        }
        658 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (l.v104 & ((l.v112 as i64).wrapping_add(0_i64))));
            return Some(659);
        }
        659 => {
            l.v125 = l.v338;
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v113 as i64), (l.v109 as i64)])]) != 0_i64) { 660 } else { 665 });
        }
        660 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) < 0_i64) { 661 } else { 663 });
        }
        661 => {
            return Some(150);
        }
        662 => {
            return Some(663);
        }
        663 => {
            return Some(149);
        }
        664 => {
            return Some(665);
        }
        665 => {
            l.v108 = 1_i64;
            return Some(656);
        }
        666 => {
            return Some(667);
        }
        667 => {
            return Some(669);
        }
        668 => {
            return Some(650);
        }
        669 => {
            let _ = ((l.v344.wrapping_add(0_i64)), 0_i64);
            l.v343 = (l.v104 as u64);
            l.v362 = ((l.v107 as i64) as i128);
            l.v342 = l.v105;
            l.v341 = l.v110;
            l.v360 = (l.v108 as u64);
            l.v361 = ((l.v113 as i64) as i128);
            return Some(670);
        }
        670 => {
            return Some(if true { 671 } else { 681 });
        }
        671 => {
            return Some(if (l.size != 0_i64) { 672 } else { 673 });
        }
        672 => {
            l.v116 = l.v338;
            l.v117 = ((if (l.v338 == 47_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(674);
        }
        673 => {
            l.v117 = (0_i64 != 0_i64);
            l.v116 = l.v338;
            return Some(674);
        }
        674 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v118 = (-48_i64.wrapping_mul((l.v104 & (0_i64.wrapping_add((l.v112 as i64))))));
            l.v119 = ((l.v327.wrapping_add(66_i64)).wrapping_add(0_i64));
            l.v120 = (l.v119.wrapping_add((l.v118.wrapping_sub(40_i64))));
            l.v121 = (l.v119.wrapping_add((l.v118.wrapping_sub(32_i64))));
            let _ = (l.fd, l.v116);
            l.v374 = l.size;
            l.v375 = (((((l.v375 as i64) >> 8) << 8) | ((-1_i64 as u8) as i64)));
            let _ = (((((l.v380 as u64) >> 16) as u8) as i64), (l.v117 as i64));
            l.v380 = (((((l.v380 as i64) >> 16) << 16) | ((513_i64 as u16) as i64)));
            l.v122 = ((if ((l.v121 != 0_i64) && (l.v120 == 47_i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = ((l.v347.wrapping_add(0_i64)), l.v120);
            let _ = ((l.v347.wrapping_add(1_i64)), l.v121);
            let _ = ((((l.v348.wrapping_add(0_i64)) as u8) as i64), -1_i64);
            let _ = (BYTE10(&[(l.v350 as i64)]), (l.v122 as i64));
            let _ = (WORD4(&[(l.v350 as i64)]), 513_i64);
            return Some(if (sub_1302180(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 675 } else { 677 });
        }
        675 => {
            return Some(681);
        }
        676 => {
            return Some(677);
        }
        677 => {
            l.v123 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v123 = ((((((l.v123 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            l.v12 = ((if ((l.v123 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (0_i64, (l.v123 as i64));
            l.v66 = l.v327;
            l.v111 = (0_i64 as i128);
            let _ = (0_i64, (l.v344.wrapping_add(0_i64)));
            l.v104 = (l.v343 as i64);
            l.v107 = (_mm_load_si128(&[(l.v362 as i64)]) as i128);
            l.v109 = (-1_i64 as i128);
            l.v105 = l.v342;
            l.v110 = l.v341;
            l.v108 = (l.v360 as i64);
            l.v113 = (_mm_load_si128(&[(l.v361 as i64)]) as i128);
            return Some(if ((l.v12 as i64) != 0_i64) { 678 } else { 680 });
        }
        678 => {
            return Some(653);
        }
        679 => {
            return Some(680);
        }
        _ => None,
    }
}

// split-helper 18/19 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12ff720_part17(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1294f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15ef448 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172890 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            return Some(670);
        }
        681 => {
            l.v126 = ((l.v327.wrapping_add(66_i64)).wrapping_add(0_i64));
            let _ = (0_i64, (l.v126.wrapping_add((l.v118.wrapping_sub(24_i64)))));
            l.v127 = (l.v126.wrapping_add((l.v118.wrapping_sub(16_i64))));
            l.v128 = (l.v126.wrapping_add((l.v118.wrapping_sub(8_i64))));
            l.v30 = ((l.addr.wrapping_add(0_i64)) as u64);
            let _ = ((l.v126.wrapping_add((l.v118.wrapping_sub(24_i64)))), (l.addr.wrapping_add(0_i64)));
            let _ = ((l.v126.wrapping_add((l.v118.wrapping_sub(16_i64)))), l.src);
            let _ = ((l.v126.wrapping_add((l.v118.wrapping_sub(8_i64)))), (l.v30 as i64));
            return Some(if (l.size != 0_i64) { 682 } else { 683 });
        }
        682 => {
            let _ = free(&[0_i64]);
            return Some(683);
        }
        683 => {
            return Some(if (0_i64 == -1_i64) { 684 } else { 688 });
        }
        684 => {
            let _ = ((0_i64.wrapping_add(1_i64)).wrapping_add(0_i64));
            return Some(if ((l.v30 as i64) == 0_i64) { 685 } else { 687 });
        }
        685 => {
            return Some(154);
        }
        686 => {
            return Some(687);
        }
        687 => {
            return Some(700);
        }
        688 => {
            return Some(if (l.v128 != 0_i64) { 689 } else { 694 });
        }
        689 => {
            l.v129 = (l.v127.wrapping_add(1_i64));
            return Some(690);
        }
        690 => {
            return Some(if ((l.v129.wrapping_sub(1_i64)) != 0_i64) { 691 } else { 692 });
        }
        691 => {
            let _ = free(&[0_i64]);
            return Some(692);
        }
        692 => {
            l.v129 = (l.v129 as i64).wrapping_add(3_i64);
            l.v128 = (l.v128 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v128 != 0_i64) { 690 } else { 693 });
        }
        693 => {
            return Some(694);
        }
        694 => {
            return Some(if (0_i64 != 0_i64) { 695 } else { 696 });
        }
        695 => {
            let _ = free(&[0_i64]);
            return Some(696);
        }
        696 => {
            l.v30 = ((l.addr.wrapping_add(0_i64)) as u64);
            let _ = ((0_i64.wrapping_add(1_i64)).wrapping_add(0_i64));
            return Some(if ((l.v30 as i64) == 0_i64) { 697 } else { 699 });
        }
        697 => {
            return Some(154);
        }
        698 => {
            return Some(699);
        }
        699 => {
            return Some(700);
        }
        700 => {
            return Some(701);
        }
        701 => {
            l.v66 = l.ptra;
            l.v71 = (l.ptra.wrapping_add(2_i64));
            return Some(if (l.v71 != 0_i64) { 702 } else { 714 });
        }
        702 => {
            l.v72 = (l.ptra.wrapping_add(1_i64));
            l.v73 = malloc(&[(0_i64.wrapping_add(2_i64))]);
            return Some(if (l.v73 != 0_i64) { 703 } else { 705 });
        }
        703 => {
            l.v74 = l.v73;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(715);
        }
        704 => {
            return Some(705);
        }
        705 => {
            return Some(706);
        }
        706 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(707);
        }
        707 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(708);
        }
        708 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(709);
        }
        709 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(710);
        }
        710 => {
            let _ = sub_16c973(&[0_i64, (0_i64.wrapping_add(0_i64))]);
            return Some(711);
        }
        711 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(712);
        }
        712 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(713);
        }
        713 => {
            let _ = sub_172890(&[0_i64, 0_i64]);
            return Some(714);
        }
        714 => {
            l.v74 = (0_i64.wrapping_add(1_i64));
            return Some(715);
        }
        715 => {
            let _ = ((l.v347.wrapping_add(0_i64)), l.v71);
            let _ = ((l.v347.wrapping_add(1_i64)), l.v74);
            let _ = ((l.v348.wrapping_add(0_i64)), l.v71);
            let _ = (l.fd, sub_1294f20(&[0_i64, 0_i64, 0_i64, 0_i64]));
            l.v374 = l.v75;
            return Some(if (_InterlockedDecrement64(&[l.fd]) == 0_i64) { 716 } else { 717 });
        }
        716 => {
            let _ = sub_15ef448(&[0_i64]);
            return Some(717);
        }
        717 => {
            let _ = (0_i64, (16_i64.wrapping_mul((l.v30 as i64))));
            l.v76 = malloc(&[(0_i64.wrapping_mul((l.v30 as i64)))]);
            return Some(if (l.v76 == 0_i64) { 718 } else { 720 });
        }
        718 => {
            return Some(707);
        }
        719 => {
            return Some(720);
        }
        _ => None,
    }
}

// split-helper 19/19 | addr=0x12ff720 | source=crates/kr-ui/src/text.rs:454 | blocks=720..734
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_12ff720_part18(l: &mut Locals12FF720, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            l.src = l.v76;
            l.v77 = (l.v76.wrapping_add(1_i64));
            l.v78 = (l.ptra.wrapping_add(2_i64));
            l.v79 = 0_i64;
            let _ = ((l.addr.wrapping_add(0_i64)), (l.v30 as i64));
            return Some(721);
        }
        721 => {
            l.v80 = (l.v78 as u64);
            return Some(if (l.v78 > 9223372036854775784_i64) { 722 } else { 723 });
        }
        722 => {
            let _ = sub_1724b0(&[0_i64, 0_i64, 0_i64]);
            return Some(723);
        }
        723 => {
            l.v81 = (l.v78.wrapping_sub(1_i64));
            l.v82 = malloc(&[(({ let _ = (0_i64, [((l.v80 as i64).wrapping_add(23_i64))]); 0_i64 }) & 9223372036854775800_i64)]);
            return Some(if (l.v82 == 0_i64) { 724 } else { 725 });
        }
        724 => {
            let _ = sub_16c986(&[0_i64, (({ let _ = (0_i64, [((l.v80 as i64).wrapping_add(23_i64))]); 0_i64 }) & 9223372036854775800_i64)]);
            return Some(725);
        }
        725 => {
            l.v83 = l.v82;
            let _ = (l.v82, 1_i64);
            let _ = ((l.v82.wrapping_add(1_i64)), 1_i64);
            let _ = memcpy(&[(0_i64.wrapping_add(2_i64)), 0_i64, 0_i64]);
            let _ = ((l.v77.wrapping_sub(1_i64)), l.v83);
            let _ = (l.v77, (l.v80 as i64));
            l.v79 = (l.v79 as i64).wrapping_add(1_i64) as i64;
            l.v77 = (l.v77 as i64).wrapping_add(2_i64);
            l.v78 = (l.v78 as i64).wrapping_add(3_i64);
            l.v84 = (l.addr.wrapping_add(0_i64));
            return Some(if ((l.addr.wrapping_add(0_i64)) != l.v79) { 721 } else { 726 });
        }
        726 => {
            l.v85 = l.v371;
            let _ = (l.v371, (l.addr.wrapping_add(0_i64)));
            let _ = ((l.v85.wrapping_add(1_i64)), l.src);
            let _ = ((l.v85.wrapping_add(2_i64)), l.v84);
            l.v86 = l.ptra;
            l.v87 = (l.ptra.wrapping_add(1_i64));
            return Some(727);
        }
        727 => {
            return Some(if ((l.v87.wrapping_sub(1_i64)) != 0_i64) { 728 } else { 729 });
        }
        728 => {
            let _ = free(&[0_i64]);
            return Some(729);
        }
        729 => {
            l.v87 = (l.v87 as i64).wrapping_add(3_i64);
            l.v84 = (l.v84 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v84 != 0_i64) { 727 } else { 730 });
        }
        730 => {
            return Some(if (l.v331 != 0_i64) { 731 } else { 733 });
        }
        731 => {
            return Some(732);
        }
        732 => {
            let _ = free(&[0_i64]);
            return Some(733);
        }
        733 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x12ff720 | size=10841B | source=crates/kr-ui/src/text.rs:454
// attributed_module=kr_ui::text | attr_crate=kr-ui | attr_source=crates/kr-ui/src/text.rs:454 | confidence=low (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_12ff720(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64, mut a7: f64, mut si128: i128, mut a9: i128) {
    let mut l = Locals12FF720 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a9,
        addr: 0_i64,
        fd: 0_i64,
        i: 0_i64,
        ii: 0_i64,
        j: 0_i64,
        k: 0_i64,
        m: 0_i64,
        n: 0_i64,
        ptr: 0_i64,
        ptra: 0_i64,
        ptrb: 0_i64,
        si128,
        size: 0_i64,
        src: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_u64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i128,
        v107: 0_i128,
        v108: 0_i64,
        v109: 0_i128,
        v11: 0_u64,
        v110: 0_i64,
        v111: 0_i128,
        v112: 0_u64,
        v113: 0_i128,
        v114: 0_i128,
        v116: 0_i64,
        v117: false,
        v118: 0_i64,
        v119: 0_i64,
        v12: false,
        v120: 0_i64,
        v121: 0_i64,
        v122: false,
        v123: 0_i32,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_u64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_u32,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_u32,
        v137: 0_u32,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i32,
        v141: 0_i128,
        v142: 0_i128,
        v143: 0_i128,
        v144: 0_i64,
        v145: 0_u64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i128,
        v149: 0_i128,
        v15: 0_u64,
        v150: 0_i128,
        v151: 0_u32,
        v152: 0_i64,
        v154: 0_i64,
        v155: 0_u64,
        v156: 0_i64,
        v157: 0_u64,
        v158: 0_i64,
        v159: 0_u64,
        v16: 0_i128,
        v160: 0_u64,
        v161: 0_u64,
        v162: 0_u64,
        v163: 0_i64,
        v164: 0_u64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i64,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_u64,
        v173: 0_i128,
        v175: 0_i32,
        v176: 0_u64,
        v178: 0_i64,
        v179: 0_u32,
        v18: 0_u64,
        v180: 0_i64,
        v181: 0_i128,
        v182: 0_i128,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i64,
        v187: 0_i128,
        v188: 0_i128,
        v189: 0_i128,
        v19: 0_i128,
        v190: 0_i64,
        v191: 0_i128,
        v192: 0_u64,
        v194: 0_i32,
        v195: 0_u64,
        v197: 0_i64,
        v198: 0_u32,
        v199: 0_i64,
        v20: 0_i128,
        v200: 0_i128,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_u64,
        v205: 0_i64,
        v206: 0.0_f64,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0_i64,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_i8,
        v213: 0_i64,
        v214: 0_i64,
        v215: 0_i64,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_i64,
        v221: 0_i64,
        v222: 0_u32,
        v223: 0_i64,
        v224: 0_u64,
        v225: 0_i64,
        v226: 0_i64,
        v227: 0_i64,
        v228: 0_i8,
        v229: 0_i64,
        v23: false,
        v230: 0_i8,
        v231: 0_i8,
        v232: 0_i8,
        v233: 0_i64,
        v234: 0_i8,
        v235: 0_i8,
        v236: 0_i16,
        v237: 0_i32,
        v238: 0_i32,
        v239: 0_i64,
        v24: 0_i64,
        v240: 0_i64,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_i32,
        v245: 0_u64,
        v246: 0_u64,
        v247: 0_i32,
        v248: 0_u64,
        v249: 0_i64,
        v25: 0_i64,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i64,
        v254: 0_i8,
        v255: 0_i64,
        v256: 0_i64,
        v257: 0_i64,
        v258: 0_i64,
        v259: 0_i64,
        v26: 0_i64,
        v260: 0_i64,
        v261: 0_u64,
        v262: 0_i64,
        v263: 0_i64,
        v264: 0_i64,
        v265: 0_i64,
        v267: 0_i64,
        v268: 0_i64,
        v269: 0_u64,
        v27: false,
        v270: 0_i64,
        v271: 0_i64,
        v272: 0_i64,
        v273: 0_i64,
        v275: 0.0_f64,
        v276: 0.0_f64,
        v277: 0.0_f64,
        v278: 0.0_f64,
        v279: 0.0_f64,
        v28: 0_u32,
        v280: 0_i32,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_i64,
        v284: 0_i64,
        v285: 0_i64,
        v286: 0_i64,
        v287: 0_i64,
        v288: 0_i64,
        v289: 0_u64,
        v29: 0_i64,
        v290: 0_i64,
        v291: 0_u64,
        v292: 0_u64,
        v293: 0_i64,
        v294: 0_i64,
        v295: 0_i32,
        v296: 0_i64,
        v297: 0_i64,
        v298: 0_i64,
        v299: 0_u64,
        v30: 0_u64,
        v300: 0_u64,
        v301: 0_u64,
        v302: 0_i64,
        v303: 0_u64,
        v304: 0_i64,
        v305: 0_i64,
        v306: 0_i64,
        v307: 0_i64,
        v308: 0_i64,
        v309: 0_i64,
        v31: 0_i64,
        v310: 0_i64,
        v311: 0_i64,
        v312: 0_u64,
        v313: 0_i64,
        v314: 0_u64,
        v315: 0_u64,
        v316: 0_i128,
        v318: 0_i32,
        v319: 0_u64,
        v32: 0_u64,
        v321: 0_i128,
        v322: 0_i128,
        v323: 0_i64,
        v324: 0_i64,
        v325: 0_i64,
        v327: 0_i64,
        v328: 0_i8,
        v329: 0_i32,
        v33: 0_i64,
        v330: 0_i16,
        v331: 0_i64,
        v333: 0_i8,
        v337: 0_i64,
        v338: 0_i64,
        v34: 0_i64,
        v341: 0_i64,
        v342: 0_i64,
        v343: 0_u64,
        v344: 0_i64,
        v345: 0_u64,
        v346: 0_i32,
        v347: 0_i64,
        v348: 0_i64,
        v349: 0_i128,
        v35: 0_i64,
        v350: 0_i128,
        v351: 0_i128,
        v352: 0_i64,
        v353: 0_i64,
        v354: 0_i128,
        v355: 0_i64,
        v356: 0_i32,
        v357: 0_i64,
        v358: 0_i64,
        v359: 0_i64,
        v36: 0_i64,
        v360: 0_u64,
        v361: 0_i128,
        v362: 0_i128,
        v363: 0_i64,
        v364: 0_i64,
        v365: 0_i64,
        v366: 0_i64,
        v367: 0_i64,
        v368: 0_i64,
        v369: 0_i64,
        v370: 0_i64,
        v371: 0_i64,
        v372: 0_i32,
        v374: 0_i64,
        v375: 0_i64,
        v376: 0_i64,
        v377: 0_i64,
        v378: 0_i64,
        v379: 0_i64,
        v38: 0_i64,
        v380: 0_i64,
        v381: 0_i64,
        v382: 0_i64,
        v383: 0_i64,
        v384: 0_i64,
        v385: 0_i64,
        v386: 0_i64,
        v387: 0_i64,
        v388: 0_i32,
        v389: 0_i64,
        v39: 0_i64,
        v390: 0_i64,
        v391: 0_i64,
        v392: 0_i64,
        v393: 0_i64,
        v394: 0_i64,
        v395: 0_i64,
        v396: 0_i64,
        v397: 0_i64,
        v398: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i128,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i128,
        v46: 0_i128,
        v47: 0_i64,
        v49: 0_i32,
        v50: 0_i64,
        v51: 0_u64,
        v53: 0_i8,
        v54: 0_u64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v60: 0_i32,
        v61: 0_i64,
        v62: 0_u64,
        v63: 0_i128,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_u64,
        v68: 0_i8,
        v69: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v80: 0_u64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_u64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0_i64,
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
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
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

// evidence=native-neighbor | addr=0x10cf500 | size=341B | source=crates/kr-ui/src/text.rs:? | panic_locs=0
pub fn sub_10cf500() {
    todo!()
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

// evidence=native-neighbor | addr=0x1294ee0 | size=60B | source=crates/kr-ui/src/text.rs:? | panic_locs=0
pub fn sub_1294ee0() {
    todo!()
}
