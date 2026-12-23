// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-audio/src/output.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0x197f90 | size=592B | source=crates/kr-audio/src/output.rs:164
// attributed_module=kr_audio::output | attr_crate=kr-audio | attr_source=crates/kr-audio/src/output.rs:164 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_197f90() {
    let mut ptr: i64 = 0_i64;
    let mut v0: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v20: u8 = 0_u8;
    let mut v21: u8 = 0_u8;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i8 = 0_i8;
    let mut v25: i128 = 0_i128;
    let mut v26: i128 = 0_i128;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i128 = 0_i128;
    let mut v32: i128 = 0_i128;
    let mut v33: i64 = 0_i64;
    let mut v34: i128 = 0_i128;
    let mut v35: i128 = 0_i128;
    let mut v36: i64 = 0_i64;
    let mut v37: i32 = 0_i32;
    let mut v4: i64 = 0_i64;
    let mut v6: i32 = 0_i32;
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
                v9 = (0_i64.wrapping_neg());
                // else
                v26 = (({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) }) }) }) }) as i128);
                v22 = ({ let _ = ({ let _ = (0_i64, [v23]); 0_i64 }); 0_i64 });
                v21 = (({ let _ = 0_i64; 0_i64 }) as u8);
                let _ = ((v19.wrapping_add(1_i64)), ({ let _ = (0_i64.wrapping_add(2_i64)); ({ let _ = (0_i64.wrapping_add(3_i64)); ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) }) }));
                _pc = 1;
            }
            1 => {
                _pc = 2;
            }
            2 => {
                // sub_1846510(a1: 2, a2: 0); /*0x1980ff*/ }
                _pc = 3;
            }
            3 => {
                // return; /*0x198044*/ }
                _pc = 4;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}
