// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-screens/src/store/common.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=retdec-exact | addr=0xcea0b1 | size=175B | source=crates/kr-screens/src/store/common.rs:357
// attributed_module=kr_screens::store::common | attr_crate=kr-screens | attr_source=crates/kr-screens/src/store/common.rs:357 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_cea0b1(a1: i64, a2: i64, a3: i64, a4: i64) -> i64 {
    let mut v1: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i128 = 0_i128;
    let mut v5: i64 = 0_i64;
    let mut v6: i128 = 0_i128;
    let mut v7: i64 = 0_i64;
    let mut v8: i8 = 0_i8;
    let mut v9: i64 = 0_i64;
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v1 = 0_i64;
                _pc = match 0_i64 {
                    _ => 7, /* unrecovered default arm at 0xcea0b1 */
                };
            }
            1 => {
                v2 = (a1.wrapping_add(24_i64));
                _pc = 7;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                panic!("runtime panic");
                _pc = 4;
            }
            4 => {
                // *(int64_t *)(a1 + 40) = *(int64_t *)(a1 + 16);
                v4 = (0_i64 as i128);
                v5 = (a1.wrapping_add(24_i64));
                // __asm_movups(*(int128_t *)v5, v4);
                // *(char *)(a1 + (int64_t)&g545) = 0;
                v2 = v5;
                _pc = 7;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                _pc = 7;
            }
            7 => {
                v7 = 0_i64;
                v8 = (3_i64 as i8);
                _pc = if ((v6 as i64) != -1_i64) { 8 } else { 9 };
            }
            8 => {
                v9 = 0_i64;
                // function_cd6894(v2);
                v7 = 0_i64;
                // __writefsbyte(-1912, 1);
                v8 = (1_i64 as i8);
                _pc = 9;
            }
            9 => {
                // *v1 = v8;
                return 0_i64;
            }
            10 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}
