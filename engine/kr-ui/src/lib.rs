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
pub mod text_layout;
pub mod viewstack;
pub mod widgets;

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0x1318b20 | size=573B | source=crates/kr-ui/src/lib.rs:810
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_1318b20(mut a1: i64) -> i64 {
    let mut si128: i128 = 0_i128;
    let mut v11: u64 = 0_u64;
    let mut v12: i32 = 0_i32;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v22: i8 = 0_i8;
    let mut v23: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v6: i128 = 0_i128;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1d4110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v2 = ((a1.wrapping_add(95_i64)).wrapping_add(0_i64));
                v3 = ((a1.wrapping_add(95_i64)).wrapping_add(1_i64));
                v4 = 0_i64;
                si128 = (_mm_load_si128(&[0_i64]) as i128);
                let _ = (((v6 as i64).wrapping_add(0_i64)), -1_i64);
                v7 = 5812823516962758725_i64;
                _pc = 1;
            }
            1 => {
                _pc = if true { 2 } else { 19 };
            }
            2 => {
                v8 = (v3 & v7);
                v9 = (_mm_loadu_si128(&[(v2.wrapping_add(v8))]) as i128);
                let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(v9 as i64), (si128 as i64)])]));
                _pc = if (0_i64 != 0_i64) { 3 } else { 14 };
            }
            3 => {
                _pc = 4;
            }
            4 => {
                _pc = if true { 5 } else { 12 };
            }
            5 => {
                let _ = ({ let _ = 0_i64; 0_i64 });
                v11 = ((v2.wrapping_sub((32_i64.wrapping_mul((v3 & (v8.wrapping_add(0_i64))))))) as u64);
                let _ = (0_i64, (((v11 as i64).wrapping_sub(24_i64)) ^ -3750727459723385883_i64));
                _pc = if ((0_i64 | (((v11 as i64).wrapping_sub(32_i64)) ^ -1877437449264239375_i64)) == 0_i64) { 6 } else { 8 };
            }
            6 => {
                _pc = 12;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                v12 = ((0_i64.wrapping_sub(1_i64)) as i32);
                v12 = ((((((v12 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
                let _ = (0_i64, (v12 as i64));
                _pc = if ((v12 as i64) == 0_i64) { 9 } else { 11 };
            }
            9 => {
                _pc = 15;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                _pc = 4;
            }
            12 => {
                v13 = ((v11 as i64).wrapping_sub(16_i64));
                v14 = ((v11 as i64).wrapping_sub(8_i64));
                _pc = 36;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(v9 as i64), -1_i64])]) != 0_i64) { 16 } else { 18 };
            }
            16 => {
                _pc = 19;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                v7 = (v4.wrapping_add((v8.wrapping_add(16_i64))));
                v4 = (v4 as i64).wrapping_add(16_i64);
                _pc = 1;
            }
            19 => {
                _pc = if (((a1.wrapping_add(96_i64)).wrapping_add(0_i64)) != 0_i64) { 20 } else { 25 };
            }
            20 => {
                v16 = malloc(&[0_i64]);
                _pc = if (v16 != 0_i64) { 21 } else { 23 };
            }
            21 => {
                _pc = 29;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                let _ = sub_16c986(&[0_i64, 0_i64]);
                _pc = 25;
            }
            25 => {
                let _ = sub_1d4110(&[(0_i64.wrapping_add(95_i64)), (0_i64.wrapping_add(97_i64)), 0_i64, 0_i64, 0_i64]);
                v16 = malloc(&[0_i64]);
                _pc = if (v16 == 0_i64) { 26 } else { 28 };
            }
            26 => {
                _pc = 24;
            }
            27 => {
                _pc = 28;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                v13 = v16;
                let _ = (v16, 0_i64);
                let _ = ((v16.wrapping_add(2_i64)), -2_i64);
                v17 = ((a1.wrapping_add(95_i64)).wrapping_add(0_i64));
                v18 = ((a1.wrapping_add(95_i64)).wrapping_add(1_i64));
                v19 = (v18 & 5812823516962758725_i64);
                let _ = (0_i64, _mm_movemask_epi8(&[_mm_loadu_si128(&[(v17.wrapping_add((v18 & 5812823516962758725_i64)))])]));
                _pc = if (0_i64 == 0_i64) { 30 } else { 33 };
            }
            30 => {
                v25 = 16_i64;
                _pc = 31;
            }
            31 => {
                v19 = (v18 & (v25.wrapping_add(v19)));
                let _ = (0_i64, _mm_movemask_epi8(&[_mm_loadu_si128(&[(v17.wrapping_add(v19))])]));
                v25 = (v25 as i64).wrapping_add(16_i64);
                _pc = if (0_i64 == 0_i64) { 31 } else { 32 };
            }
            32 => {
                _pc = 33;
            }
            33 => {
                let _ = ({ let _ = 0_i64; 0_i64 });
                let _ = (0_i64, (v18 & (v19.wrapping_add(0_i64))));
                v22 = ((v17.wrapping_add(0_i64)) as i8);
                _pc = if ((v22 as i64) >= 0_i64) { 34 } else { 35 };
            }
            34 => {
                let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[v17])]));
                let _ = ({ let _ = 0_i64; 0_i64 });
                v22 = ((v17.wrapping_add(0_i64)) as i8);
                _pc = 35;
            }
            35 => {
                let _ = ((v17.wrapping_add(0_i64)), 40_i64);
                let _ = (((v17.wrapping_add(1_i64)).wrapping_add((v18 & (0_i64.wrapping_sub(16_i64))))), 40_i64);
                v23 = (v17.wrapping_add((-2_i64.wrapping_mul(0_i64))));
                let _ = (((v23.wrapping_add(-2_i64)).wrapping_add(0_i64)), -1877437449264239375_i64);
                let _ = (((v23.wrapping_add(-2_i64)).wrapping_add(1_i64)), -3750727459723385883_i64);
                let _ = (((v23.wrapping_add(-1_i64)).wrapping_add(0_i64)), v16);
                v14 = 0_i64;
                let _ = (((v23.wrapping_add(-1_i64)).wrapping_add(1_i64)), 0_i64);
                v4 = ((v22 as i64) & 1_i64);
                v6 = (_mm_shuffle_pd(&[_mm_cvtsi32_si128(&[v4]), 0_i64, 2_i64]) as i128);
                si128 = (_mm_sub_epi64(&[_mm_load_si128(&[(a1.wrapping_add(96_i64))]), (v6 as i64)]) as i128);
                let _ = ((a1.wrapping_add(96_i64)), (si128 as i64));
                _pc = 36;
            }
            36 => {
                let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) }) });
                _pc = if ((((v26.wrapping_add(1_i64)) ^ -3750727459723385883_i64) | ((v26.wrapping_add(0_i64)) ^ -1877437449264239375_i64)) != 0_i64) { 37 } else { 38 };
            }
            37 => {
                let _ = sub_1726b0(&[0_i64]);
                _pc = 38;
            }
            38 => {
                return v13;
            }
            39 => {
                break 'cfg;
            }
            _ => break 'cfg,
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
