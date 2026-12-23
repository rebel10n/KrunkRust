// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-sim/src/world/ai.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0x103aa40 | size=525B | source=crates/kr-sim/src/world/ai.rs:626
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_103aa40(mut a1: i64, mut a2: f64) -> i64 {
    let mut dest: i64 = 0_i64;
    let mut result: i64 = 0_i64;
    let mut v10: u64 = 0_u64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: u64 = 0_u64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: u64 = 0_u64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: u64 = 0_u64;
    let mut v6: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16cbb7 = |_a: &[i64]| -> i64 { panic!("slice index out of bounds") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1c93d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f56000 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v2 = (a1.wrapping_add(2_i64));
                _pc = if (v2 != 0_i64) { 1 } else { 18 };
            }
            1 => {
                v3 = (v2.wrapping_neg());
                v4 = (832_i64.wrapping_mul(v2));
                v5 = ((v2.wrapping_sub(1_i64)) as u64);
                v6 = (v4.wrapping_sub(832_i64));
                result = 0_i64;
                v19 = (a1.wrapping_add(6_i64));
                v15 = a1;
                _pc = 2;
            }
            2 => {
                v10 = ((a1.wrapping_add(2_i64)) as u64);
                _pc = if ((v5 as i64) >= (v10 as i64)) { 3 } else { 4 };
            }
            3 => {
                let _ = sub_172658(&[(v5 as i64), (v10 as i64), 0_i64]);
                _pc = 4;
            }
            4 => {
                v11 = (a1.wrapping_add(1_i64));
                _pc = if ((v11.wrapping_add((v6.wrapping_add(568_i64)))) == (a2 as i64)) { 5 } else { 16 };
            }
            5 => {
                v18 = v3;
                _pc = if ((v11.wrapping_add((v6.wrapping_add(48_i64)))) != 2_i64) { 6 } else { 11 };
            }
            6 => {
                _pc = if ((v11.wrapping_add((v6.wrapping_add(112_i64)))) != 0_i64) { 7 } else { 8 };
            }
            7 => {
                let _ = free(&[(v11.wrapping_add((v6.wrapping_add(120_i64))))]);
                _pc = 8;
            }
            8 => {
                _pc = if ((v11.wrapping_add((v6.wrapping_add(136_i64)))) > 0_i64) { 9 } else { 10 };
            }
            9 => {
                let _ = free(&[(v11.wrapping_add((v6.wrapping_add(144_i64))))]);
                _pc = 10;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                v16 = ((v5 as i64) as u64);
                let _ = ((v11.wrapping_add((v6.wrapping_add(48_i64)))), 2_i64);
                let _ = ((v11.wrapping_add((v6.wrapping_add(820_i64)))), 0_i64);
                v12 = (v11.wrapping_add(v6));
                let _ = memcpy(&[dest, (v11.wrapping_add((v6.wrapping_add(8_i64)))), 0_i64]);
                let _ = memmove(&[(v11.wrapping_add(v6)), (v11.wrapping_add((v6.wrapping_add(832_i64)))), (832_i64.wrapping_mul(((v10 as i64).wrapping_add(v18))))]);
                v13 = (((v10 as i64).wrapping_sub(1_i64)) as u64);
                let _ = ((v15.wrapping_add(2_i64)), (v13 as i64));
                _pc = if (v12 == 2_i64) { 12 } else { 13 };
            }
            12 => {
                let _ = sub_16cbb7(&[(v16 as i64), (v13 as i64), 0_i64]);
                _pc = 13;
            }
            13 => {
                v21 = v12;
                let _ = memcpy(&[v22, dest, 824_i64]);
                let _ = sub_f56000(&[v21]);
                v14 = (v15.wrapping_add(8_i64));
                a1 = v15;
                _pc = if (v14 == (v15.wrapping_add(6_i64))) { 14 } else { 15 };
            }
            14 => {
                let _ = sub_1c93d0(&[v19]);
                a1 = v15;
                _pc = 15;
            }
            15 => {
                v8 = (a1.wrapping_add(7_i64));
                v9 = (9_i64.wrapping_mul(v14));
                let _ = ((v8.wrapping_add((8_i64.wrapping_mul(v9)))), 1_i64);
                let _ = ((v8.wrapping_add(((8_i64.wrapping_mul(v9)).wrapping_add(8_i64)))), (a2 as i64));
                let _ = ((a1.wrapping_add(8_i64)), (v14.wrapping_add(1_i64)));
                v5 = ((v16 as i64) as u64);
                result = 0_i64;
                v3 = v18;
                _pc = 16;
            }
            16 => {
                v5 = (v5 as i64).wrapping_sub(1_i64) as u64;
                v6 = (v6 as i64).wrapping_sub(832_i64);
                v3 = (v3 as i64).wrapping_add(1_i64) as i64;
                _pc = if (v3 != 0_i64) { 2 } else { 17 };
            }
            17 => {
                _pc = 18;
            }
            18 => {
                return result;
            }
            19 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}
