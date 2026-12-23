// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-screens/src/progression/mod.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

pub mod battlepass;
pub mod class_selection;
pub mod customize;
pub mod defs;
pub mod dye;
pub mod inspect;
pub mod item_selection;
pub mod reg;
pub mod track;
pub mod viewer;

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=retdec-exact | addr=0xdd3c3b | size=52B | source=crates/kr-screens/src/progression/mod.rs:86
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_dd3c3b(a1: i64, a2: i64, a3: i64) -> i64 {
    // function_dd2eca(function_cf6d5f(a1 + 16, (char (**)[42])&g377), (int64_t)a2);
    // *(int64_t *)a3 = a3 + 1;
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0xdcfa51 | size=113B | source=crates/kr-screens/src/progression/mod.rs:167
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_dcfa51(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut result2: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: u64 = 0_u64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Labdcfab6,
        Labdcfac2,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                v1 = 0_i64;
                if (0_i64 >= 9223372036854775807_i64) {
                    // function_172700((char (**)[40])&g502);
                    { _block = CfgBlock::Labdcfab6; continue; }
                } else {
                    v3 = 9223372036854775807_i64;
                    v5 = 0_i64;
                    if (0_i64 != 0_i64) {
                        { _block = CfgBlock::Labdcfac2; continue; }
                    } else {
                        v7 = 0_i64;
                        v8 = (v7.wrapping_add(16_i64));
                        v9 = (0_i64 as u64);
                        v4 = v7;
                        v2 = (v9 as i64);
                        if ((v9 as i64) >= 9223372036854775807_i64) {
                            { _block = CfgBlock::Labdcfab6; continue; }
                        } else {
                            // *v8 = v9 + 1;
                            result = 0_i64;
                            // *v8 = v9;
                            v3 = result;
                            v5 = 0_i64;
                            if (result == 0_i64) {
                                return result;
                            }
                            { _block = CfgBlock::Labdcfac2; continue; }
                        }
                    }
                }
                _block = CfgBlock::Labdcfab6;
                continue;
            }
            CfgBlock::Labdcfab6 => {
                v3 = 0_i64;
                v10 = v4;
                v5 = 0_i64;
                v12 = v2;
                { _block = CfgBlock::Labdcfac2; continue; }
                _block = CfgBlock::Labdcfac2;
                continue;
            }
            CfgBlock::Labdcfac2 => {
                v13 = v5;
                // *(int64_t *)(v13 - 8) = v12;
                // *(int64_t *)(v13 - 16) = v10;
                // *(int64_t *)(v13 - 24) = v3;
                v14 = 0_i64;
                if (v14 == 0_i64) {
                    return 0_i64;
                }
                v15 = 0_i64;
                // *(int64_t *)(v13 - 32) = 1;
                v16 = 0_i64;
                result2 = 0_i64;
                // *(int64_t *)a3 = (int64_t)&g434 + 1;
                // __writefsbyte(-1912, 1);
                return result2;
                break;
            }
        }
    }
    0_i64
}

// evidence=retdec-exact | addr=0xde04bb | size=79B | source=crates/kr-screens/src/progression/mod.rs:223
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_de04bb(a1: i64, a2: i32, a3: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut result2: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i8 = 0_i8;
    v1 = (a1.wrapping_add(131_i64));
    // unsigned char v2 = *v1;
    result = 0_i64;
    v4 = ((a2 as i64) as i8);
    if (0_i64 == (v4 as i64)) {
        return result;
    }
    result2 = result;
    if (0_i64 != 2_i64) {
        // function_dd309e(function_cf6d5f(*(int64_t *)(a1 + 80) + 16, (char (**)[42])&g376));
        // *(int64_t *)a3 = a3 + 1;
        result2 = 0_i64;
        // *(char *)(result2 + 16) = 1;
    }
    // *v1 = v4;
    return result2;
    0_i64
}
