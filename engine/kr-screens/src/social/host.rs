// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-screens/src/social/host.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

thread_local! {
    static TLS_DIRTY_BYTE: core::cell::Cell<u8> = const { core::cell::Cell::new(0) };
}

fn panic_borrow_172700(_loc: usize) -> ! {
    panic!("already mutably borrowed: BorrowError");
}

// evidence=ida-playable | addr=0xd42414 | size=33B | source=crates/kr-screens/src/social/host.rs:212
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_d42414(a1: i64) -> i8 {
    use self::panic_borrow_172700 as sub_172700;
    unsafe {
        let borrow = ((a1 as *const u8).add(16) as *const u64).read_unaligned();
        if borrow >= 0x7FFF_FFFF_FFFF_FFFF_u64 {
            sub_172700(0);
        }
        *((a1 as *const u8).add(24)) as i8
    }
}

// evidence=native-exact | addr=0xd42435 | size=343B | source=crates/kr-screens/src/social/host.rs:212 | panic_locs=1
pub fn sub_d42435() {
    todo!()
}

// evidence=retdec-exact | addr=0xd4dd61 | size=298B | source=crates/kr-screens/src/social/host.rs:212
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d4dd61(a1: i64, a2: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: u64 = 0_u64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i128 = 0_i128;
    v2 = v1;
    // function_ceab3e(function_cec863(a1), function_cd27c1(1, 0, v1, v2), &g332, v2);
    // *(char *)(a1 + (int64_t)&g18) = 1;
    v3 = (a2.wrapping_add(16_i64));
    v4 = (0_i64 as u64);
    if ((v4 as i64) >= 9223372036854775807_i64) {
        return 0_i64;
    }
    // *v3 = v4 + 1;
    v5 = (a2.wrapping_add(24_i64));
    if (0_i64 != -2_i64) {
        // function_d4de8b(&v6, v5);
        v8 = v6;
        // *v3 = *v3 - 1;
        v7 = 18_i64;
        if (v8 != -2_i64) {
            v10 = 0_i64;
            v7 = 18_i64;
            if (v8 != -1_i64) {
                v6 = v8;
                // __asm_movups_97(v9, __asm_movaps_98((int128_t)v10));
                v11 = 0_i64;
                // function_cdd717(&v6);
                v6 = 18_i64;
                result = 0_i64;
                v7 = 16_i64;
                if (v11 == 0_i64) {
                    return result;
                }
            }
        }
    } else {
        // *v3 = v4;
        v7 = 18_i64;
    }
    v6 = v7;
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xcfe028 | size=95B | source=crates/kr-screens/src/social/host.rs:218
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_cfe028(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i128 = 0_i128;
    v1 = a3;
    v2 = (a1.wrapping_add(16_i64));
    if (0_i64 != 0_i64) {
        return 0_i64;
    }
    // *v2 = -1;
    v3 = (a1.wrapping_add(24_i64));
    result = 0_i64;
    v4 = (0_i64 as i128);
    // __asm_movups(*(int128_t *)(a1 + 40), __asm_movups_97(*(int128_t *)(a3 + 16)));
    // __asm_movups(*(int128_t *)v3, v4);
    // *v2 = *v2 + 1;
    // __writefsbyte(-1912, 1);
    return result;
    0_i64
}

// evidence=retdec-exact | addr=0xcfea92 | size=80B | source=crates/kr-screens/src/social/host.rs:218
// attributed_module=kr_screens::social::host | attr_crate=kr-screens | attr_source=crates/kr-screens/src/social/host.rs:218 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_cfea92(a1: i64, a2: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    v1 = a2;
    v2 = (a1.wrapping_add(16_i64));
    if (0_i64 != 0_i64) {
        return 0_i64;
    }
    // *v2 = -1;
    v3 = (a1.wrapping_add(24_i64));
    // function_cfe2c5(v3);
    result = 0_i64;
    // *(int64_t *)(a1 + 40) = result;
    // __asm_movups(*(int128_t *)v3, __asm_movups_97(*(int128_t *)&v1));
    // *v2 = *v2 + 1;
    // __writefsbyte(-1912, 1);
    return result;
    0_i64
}

fn panic_borrow_mut_1726d0(_loc: usize) -> ! {
    panic!("already borrowed: BorrowMutError");
}

fn mark_tls_dirty_byte(offset: u64, val: u8) {
    TLS_DIRTY_BYTE.with(|cell| {
        if offset == 0xffff_f888 {
            cell.set(val);
        }
    });
}

// evidence=ida-playable | addr=0xd00bd6 | size=34B | source=crates/kr-screens/src/social/host.rs:218
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_d00bd6(a1: i64, a2: i8) {
    use self::mark_tls_dirty_byte as __writefsbyte;
    use self::panic_borrow_mut_1726d0 as sub_1726d0;
    unsafe {
        let borrow = (a1 as *const u8).add(16) as *const i64;
        if borrow.read_unaligned() != 0 {
            sub_1726d0(0);
        }
        *((a1 as *mut u8).add(24)) = a2 as u8;
        __writefsbyte(0xFFFFF888, 1);
    }
}

// evidence=retdec-exact | addr=0xd0d141 | size=80B | source=crates/kr-screens/src/social/host.rs:218
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d0d141(a1: i64, a2: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    v1 = a2;
    v2 = (a1.wrapping_add(16_i64));
    if (0_i64 != 0_i64) {
        return 0_i64;
    }
    // *v2 = -1;
    v3 = (a1.wrapping_add(24_i64));
    // function_cff69e(v3);
    result = 0_i64;
    // *(int64_t *)(a1 + 40) = result;
    // __asm_movups_92(*(int128_t *)v3, __asm_movups(*(int128_t *)&v1));
    // *v2 = *v2 + 1;
    // __writefsbyte(-1912, 1);
    return result;
    0_i64
}

// evidence=retdec-exact | addr=0xcfda3a | size=281B | source=crates/kr-screens/src/social/host.rs:231
// attributed_module=kr_screens::social::host | attr_crate=kr-screens | attr_source=crates/kr-screens/src/social/host.rs:231 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_cfda3a(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut v1: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: bool = false;
    let mut v12: i64 = 0_i64;
    let mut v13: i128 = 0_i128;
    let mut v14: i128 = 0_i128;
    let mut v15: i64 = 0_i64;
    let mut v16: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
    let mut v18: i128 = 0_i128;
    let mut v19: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    v1 = a3;
    v2 = v1;
    v3 = a1;
    v4 = v3;
    if (a3 == 0_i64) {
        return 0_i64;
    }
    v5 = 0_i64;
    v6 = (v5.wrapping_add(16_i64));
    if (0_i64 != 0_i64) {
        return 0_i64;
    }
    // *v6 = -1;
    v7 = (v5.wrapping_add(24_i64));
    v8 = v7;
    v9 = 0_i64;
    if (v9 == -1_i64) {
        // *v8 = 0;
        // *(int64_t *)(v5 + 32) = 8;
        // *(int64_t *)(v5 + 40) = 0;
        v11 = (0_i64 != 0_i64);
        v10 = 0_i64;
    } else {
        v12 = 0_i64;
        v11 = (0_i64 != 0_i64);
        v10 = v12;
    }
    v13 = (0_i64 as i128);
    v14 = (0_i64 as i128);
    v15 = (v13 as i64);
    v16 = (0_i64 as i128);
    v17 = (0_i64 as i128);
    // __asm_movups(v18, __asm_movups_97(*(int128_t *)(v15 + 48)));
    // __asm_movups(v18, v17);
    // __asm_movups(v18, v16);
    // __asm_movups(v18, v14);
    v19 = 0_i64;
    if (0_i64 != 0_i64) {
        v4 = v7;
        // function_1630247(v7);
    }
    v20 = 0_i64;
    // __asm_rep_movsb_memcpy((char *)(v20 + 88 * v10), (char *)&v19, 88);
    // *(int64_t *)(v5 + 40) = v10 + 1;
    // *v6 = *v6 + 1;
    // __writefsbyte(-1912, 1);
    v19 = 0_i64;
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xd65680 | size=216B | source=crates/kr-screens/src/social/host.rs:231
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d65680(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i128 = 0_i128;
    let mut v15: i128 = 0_i128;
    let mut v16: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
    let mut v18: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Labd656ee,
        Labd656f9,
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
                if (a2 == 0_i64) {
                    return 0_i64;
                }
                v3 = 0_i64;
                v4 = v3;
                v5 = 0_i64;
                if (v5 == -1_i64) {
                    // *v4 = 0;
                    // *(int64_t *)(v3 + 8) = 8;
                    v10 = (v3.wrapping_add(16_i64));
                    // *v10 = 0;
                    v6 = v10;
                    v9 = 0_i64;
                    { _block = CfgBlock::Labd656ee; continue; }
                } else {
                    v11 = (v3.wrapping_add(16_i64));
                    v12 = 0_i64;
                    v6 = v11;
                    v9 = v5;
                    v7 = v11;
                    v8 = v12;
                    if (v12 == v5) {
                        { _block = CfgBlock::Labd656ee; continue; }
                    } else {
                        { _block = CfgBlock::Labd656f9; continue; }
                    }
                }
                _block = CfgBlock::Labd656ee;
                continue;
            }
            CfgBlock::Labd656ee => {
                // function_d65905(v3);
                v7 = v6;
                v8 = v9;
                { _block = CfgBlock::Labd656f9; continue; }
                _block = CfgBlock::Labd656f9;
                continue;
            }
            CfgBlock::Labd656f9 => {
                v13 = 0_i64;
                v14 = (0_i64 as i128);
                v15 = (0_i64 as i128);
                v16 = (0_i64 as i128);
                v17 = (0_i64 as i128);
                v18 = 0_i64;
                // __asm_movups_97(*(int128_t *)(v18 + 48), v17);
                // __asm_movups_97(*(int128_t *)(v18 + 32), v16);
                // __asm_movups_97(*(int128_t *)(v18 + 16), v15);
                // __asm_movups_97(*(int128_t *)v18, v14);
                result = (v8.wrapping_add(1_i64));
                // *v7 = result;
                // *(int64_t *)a3 = v13 | 1;
                // __writefsbyte(-1912, 1);
                return result;
                break;
            }
        }
    }
    0_i64
}

#[cfg(test)]
mod lifted_social_host_tests {
    use super::{sub_d00bd6, sub_d42414, TLS_DIRTY_BYTE};

    #[test]
    fn test_d42414_reads_flag_when_not_mut_borrowed() {
        let mut cell = [0u8; 32];
        cell[16..24].copy_from_slice(&0_u64.to_le_bytes());
        cell[24] = 1;
        assert_eq!(sub_d42414(cell.as_ptr() as i64), 1);
        cell[24] = 0;
        assert_eq!(sub_d42414(cell.as_ptr() as i64), 0);
    }

    #[test]
    #[should_panic(expected = "already mutably borrowed")]
    fn test_d42414_panics_on_borrow_overflow() {
        let mut cell = [0u8; 32];
        cell[16..24].copy_from_slice(&0x7FFF_FFFF_FFFF_FFFF_u64.to_le_bytes());
        let _ = sub_d42414(cell.as_ptr() as i64);
    }

    #[test]
    fn test_d00bd6_writes_flag_and_marks_tls_dirty() {
        let mut cell = [0u8; 32];
        TLS_DIRTY_BYTE.with(|c| c.set(0));
        sub_d00bd6(cell.as_mut_ptr() as i64, 1);
        assert_eq!(cell[24], 1);
        assert_eq!(TLS_DIRTY_BYTE.with(|c| c.get()), 1);
    }

    #[test]
    #[should_panic(expected = "already borrowed")]
    fn test_d00bd6_panics_when_borrowed() {
        let mut cell = [0u8; 32];
        cell[16..24].copy_from_slice(&1_i64.to_le_bytes());
        sub_d00bd6(cell.as_mut_ptr() as i64, 1);
    }
}
