// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-services/src/missions.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED TYPES BEGIN (from _meta/rust-types.json) ---
use kr_platform::abi::Unresolved;

/// Recovered `DailyMissions` (`kr-services::missions`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xed3506
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 3 serde fields from 0xed3506
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct DailyMissions {
    pub missions: Unresolved, // serde field name recovered; type unknown
    pub updatedAt: Unresolved, // serde field name recovered; type unknown
    pub dailyMissions: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `Mission` (`kr-services::missions`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xed3fde
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 8 serde fields from 0xed3fde
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct Mission {
    pub completed: Unresolved, // serde field name recovered; type unknown
    pub progress: f64, // serde field recovered from IDA visit_map
    pub details: Unresolved, // serde field name recovered; type unknown
    pub rewards: Unresolved, // serde field name recovered; type unknown
    pub requiredValue: f64, // serde field recovered from IDA visit_map
    pub discordQuestId: Unresolved, // serde field name recovered; type unknown
    pub discordQuestSkuId: Unresolved, // serde field name recovered; type unknown
    pub weight: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `PlayerMission` (`kr-services::missions`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xed3fde
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 8 serde fields from 0xed3fde
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct PlayerMission {
    pub completed: Unresolved, // serde field name recovered; type unknown
    pub progress: f64, // serde field recovered from IDA visit_map
    pub details: Unresolved, // serde field name recovered; type unknown
    pub rewards: Unresolved, // serde field name recovered; type unknown
    pub requiredValue: f64, // serde field recovered from IDA visit_map
    pub discordQuestId: Unresolved, // serde field name recovered; type unknown
    pub discordQuestSkuId: Unresolved, // serde field name recovered; type unknown
    pub weight: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `PlayerMissionsResponse` (`kr-services::missions`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xed3506
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 3 serde fields from 0xed3506
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct PlayerMissionsResponse {
    pub missions: Unresolved, // serde field name recovered; type unknown
    pub updatedAt: Unresolved, // serde field name recovered; type unknown
    pub dailyMissions: Unresolved, // serde field name recovered; type unknown
}

// --- GENERATED TYPES END ---

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xef9256 | size=1752B | source=crates/kr-services/src/missions.rs:106
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_ef9256(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut ptr: i64 = 0_i64;
    let mut v10: i128 = 0_i128;
    let mut v11: i128 = 0_i128;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i128 = 0_i128;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: f64 = 0.0_f64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i8 = 0_i8;
    let mut v36: i128 = 0_i128;
    let mut v37: f64 = 0.0_f64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i128 = 0_i128;
    let mut v43: i64 = 0_i64;
    let mut v44: i64 = 0_i64;
    let mut v45: i64 = 0_i64;
    let mut v46: i64 = 0_i64;
    let mut v47: i128 = 0_i128;
    let mut v48: i64 = 0_i64;
    let mut v49: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v50: i128 = 0_i128;
    let mut v51: i64 = 0_i64;
    let mut v52: i64 = 0_i64;
    let mut v53: i64 = 0_i64;
    let mut v55: i64 = 0_i64;
    let mut v56: i64 = 0_i64;
    let mut v57: i64 = 0_i64;
    let mut v58: i64 = 0_i64;
    let mut v59: i64 = 0_i64;
    let mut v60: i64 = 0_i64;
    let mut v61: i128 = 0_i128;
    let mut v62: i64 = 0_i64;
    let mut v63: i64 = 0_i64;
    let mut v64: i64 = 0_i64;
    let mut v65: i64 = 0_i64;
    let mut v66: i64 = 0_i64;
    let mut v67: i64 = 0_i64;
    let mut v68: i128 = 0_i128;
    let mut v69: i128 = 0_i128;
    let mut v7: i64 = 0_i64;
    let mut v70: i128 = 0_i128;
    let mut v71: i128 = 0_i128;
    let mut v72: i128 = 0_i128;
    let mut v73: i64 = 0_i64;
    let mut v74: i128 = 0_i128;
    let mut v75: i64 = 0_i64;
    let mut v76: i64 = 0_i64;
    let mut v78: i128 = 0_i128;
    let mut v79: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v80: i64 = 0_i64;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a06f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a50180 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a53c60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a59270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a70e60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd5624 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd564e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ced1b5 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5215 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf6ddb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d00bc3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d09f8b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9142 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eacd58 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ed33d3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd1a4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee675e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee893f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eef81c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef992e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef9e66 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef9e8e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef9e9b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // core::panic::Location *v77;
                v5 = a3;
                v7 = (a1.wrapping_add(1_i64));
                v56 = a1;
                let _ = ((v63.wrapping_add(0_i64)), v56);
                v55 = v7;
                let _ = ((v63.wrapping_add(1_i64)), v7);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ({ let _ = 0_i64; 0_i64 });
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[(v74 as i64)]), 0_i64])]) == 65535_i64) { 1 } else { 48 };
            }
            1 => {
                v8 = (v5.wrapping_add(8_i64));
                _pc = if (v5 != -1_i64) { 2 } else { 44 };
            }
            2 => {
                v67 = v5;
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                v9 = ((v5.wrapping_add(24_i64)) as i128);
                v68 = (v8 as i128);
                v69 = ((v9 as i64) as i128);
                v10 = ((v5.wrapping_add(56_i64)) as i128);
                v11 = ((v5.wrapping_add(72_i64)) as i128);
                v70 = ((v5.wrapping_add(40_i64)) as i128);
                v71 = ((v10 as i64) as i128);
                v72 = ((v11 as i64) as i128);
                ptr = v5;
                v73 = (v5.wrapping_add(11_i64));
                let _ = ((a2.wrapping_add(4009_i64)), 1_i64);
                v12 = a2;
                v13 = ((v68 as i64).wrapping_add(0_i64));
                v58 = (((v68 as i64).wrapping_add(0_i64)).wrapping_add((440_i64.wrapping_mul(((v68 as i64).wrapping_add(1_i64))))));
                v14 = (v71 as i64);
                v57 = ((v71 as i64).wrapping_add((440_i64.wrapping_mul(((v71 as i64).wrapping_add(1_i64))))));
                let _ = (((v15 as i64).wrapping_add(0_i64)), sub_ea9142(&[((0_i64.wrapping_add(1_i64)).wrapping_add(((v71 as i64).wrapping_add(1_i64)))), 0_i64, 0_i64]));
                v47 = ((v15 as i64) as i128);
                v48 = 0_i64;
                let _ = (((v15 as i64).wrapping_add(0_i64)), (v12.wrapping_add(3984_i64)));
                v53 = v12;
                v16 = (v12.wrapping_add(3992_i64));
                v52 = ((v15 as i64).wrapping_add(0_i64));
                v60 = (((v15 as i64).wrapping_add(0_i64)).wrapping_sub(472_i64));
                v51 = v16;
                v59 = (472_i64.wrapping_mul(v16));
                v17 = (v74 as i64);
                _pc = 3;
            }
            3 => {
                _pc = if true { 4 } else { 43 };
            }
            4 => {
                _pc = if ((v13 == 0_i64) || (v13 == v58)) { 5 } else { 9 };
            }
            5 => {
                _pc = if (v14 == v57) { 6 } else { 8 };
            }
            6 => {
                v41 = v52;
                let _ = sub_ef9e9b(&[0_i64, 0_i64]);
                a2 = v53;
                let _ = sub_ef9e8e(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v53.wrapping_add(3976_i64))]); 0_i64 }), 0_i64]);
                let _ = ((a2.wrapping_add(3992_i64)), v48);
                let _ = ((a2.wrapping_add(3976_i64)), _mm_loadu_si128(&[(v47 as i64)]));
                let _ = (((v74 as i64).wrapping_add(0_i64)), -9223372036854775805_i64);
                let _ = sub_eef81c(&[0_i64, 0_i64]);
                let _ = sub_ed33d3(&[0_i64]);
                v5 = ptr;
                _pc = 47;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                v46 = (v14.wrapping_add(440_i64));
                v45 = 0_i64;
                v13 = v14;
                _pc = 10;
            }
            9 => {
                v45 = (v13.wrapping_add(440_i64));
                v46 = v14;
                _pc = 10;
            }
            10 => {
                v18 = sub_edd1a4(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v13.wrapping_add(368_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v13.wrapping_add(376_i64))]); 0_i64 }), 0_i64, 0_i64]);
                _pc = if ((v18 != 0_i64) && (({ let _ = ({ v19 = v18; (v19 as i64) }); (sub_cf6ddb(&[0_i64]) != 0_i64) }) && ({ let _ = ({ v20 = sub_177ccd0(&[0_i64, 0_i64]); (v20 as i64) }); (sub_d00bc3(&[0_i64]) != 0_i64) }))) { 11 } else { 15 };
            }
            11 => {
                v21 = sub_ced1b5(&[0_i64]);
                _pc = if (v21 != 0_i64) { 12 } else { 13 };
            }
            12 => {
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                _pc = 14;
            }
            13 => {
                let _ = sub_a06f70(&[0_i64, 0_i64]);
                _pc = 14;
            }
            14 => {
                _pc = 30;
            }
            15 => {
                _pc = if (sub_cf5215(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v13.wrapping_add(176_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v13.wrapping_add(184_i64))]); 0_i64 }), (0_i64.wrapping_add(170_i64)), 0_i64]) != 0_i64) { 16 } else { 28 };
            }
            16 => {
                v23 = 0_i64;
                v24 = 0_i64;
                v25 = 1_i64;
                _pc = if (v13 != 0_i64) { 17 } else { 27 };
            }
            17 => {
                v26 = ((v13.wrapping_add(8_i64)) as f64);
                v27 = (v26 as i64);
                _pc = if ((v26 as i64) < ((0.0_f64).to_bits() as i64)) { 18 } else { 19 };
            }
            18 => {
                v27 = 0_i64;
                _pc = 19;
            }
            19 => {
                _pc = if ((v26 as i64) > ((1.844674407370955e19_f64).to_bits() as i64)) { 20 } else { 21 };
            }
            20 => {
                v27 = -1_i64;
                _pc = 21;
            }
            21 => {
                v28 = sub_a70e60(&[0_i64]);
                v25 = 1_i64;
                v23 = 0_i64;
                v24 = 0_i64;
                _pc = if (v28 != 0_i64) { 22 } else { 26 };
            }
            22 => {
                v49 = (v28.wrapping_add(1920_i64));
                let _ = (((v50 as i64).wrapping_add(0_i64)), 0_i64);
                let _ = sub_eacd58(&[0_i64, 0_i64]);
                v23 = ((v74 as i64).wrapping_add(0_i64));
                _pc = if (((v74 as i64).wrapping_add(0_i64)) == -1_i64) { 23 } else { 24 };
            }
            23 => {
                v25 = 1_i64;
                v23 = 0_i64;
                v24 = 0_i64;
                _pc = 25;
            }
            24 => {
                v25 = ((v74 as i64).wrapping_add(1_i64));
                v24 = v75;
                _pc = 25;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                _pc = 29;
            }
            28 => {
                v23 = 0_i64;
                v24 = 0_i64;
                v25 = 1_i64;
                _pc = 29;
            }
            29 => {
                v43 = v23;
                let _ = (((v74 as i64).wrapping_add(0_i64)), (v13.wrapping_add(192_i64)));
                let _ = (((v74 as i64).wrapping_add(1_i64)), 0_i64);
                let _ = sub_eacd58(&[0_i64, 0_i64]);
                let _ = sub_a53c60(&[0_i64]);
                let _ = sub_a59270(&[]);
                let _ = sub_cd5624(&[0_i64]);
                v29 = v65;
                v30 = v17;
                v31 = ((v50 as i64).wrapping_add(0_i64));
                v74 = ((v50 as i64) as i128);
                v75 = v25;
                v76 = v24;
                let _ = sub_a50180(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                v32 = v31;
                v17 = v30;
                let _ = sub_3f795d(&[0_i64, 0_i64]);
                let _ = sub_3f795d(&[0_i64, 0_i64]);
                let _ = sub_3f795d(&[0_i64, 0_i64]);
                let _ = sub_cd564e(&[0_i64]);
                _pc = 30;
            }
            30 => {
                v33 = v59;
                v34 = v60;
                _pc = 31;
            }
            31 => {
                _pc = if (v33 != 0_i64) { 32 } else { 36 };
            }
            32 => {
                v35 = (sub_d09f8b(&[(0_i64.wrapping_add(78_i64)), (0_i64.wrapping_add(79_i64)), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v13.wrapping_add(152_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v13.wrapping_add(160_i64))]); 0_i64 })]) as i8);
                v34 = (v34 as i64).wrapping_add(59_i64);
                v33 = (v33 as i64).wrapping_sub(472_i64);
                _pc = if ((v35 as i64) != 0_i64) { 33 } else { 35 };
            }
            33 => {
                _pc = 37;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                _pc = 31;
            }
            36 => {
                v34 = 0_i64;
                _pc = 37;
            }
            37 => {
                let _ = sub_ef992e(&[0_i64, 0_i64]);
                v36 = ((v13.wrapping_add(360_i64)) as i128);
                v37 = ((_mm_cmpunord_sd(&[(v36 as i64), (v36 as i64)]).wrapping_add(0_i64)) as f64);
                let _ = ((v80.wrapping_add(50_i64)), (((!(v37 as i64)) & fmin(&[(v13.wrapping_add(400_i64)), ((v36 as i64).wrapping_add(0_i64))])) | ((v37 as i64) & (v13.wrapping_add(400_i64)))));
                _pc = if (v34 != 0_i64) { 38 } else { 39 };
            }
            38 => {
                v38 = (v34.wrapping_add(50_i64));
                _pc = 40;
            }
            39 => {
                v38 = (v13.wrapping_add(400_i64));
                _pc = 40;
            }
            40 => {
                let _ = qmemcpy(&[v17, v80, 440_i64]);
                v79 = v62;
                v78 = ((v61 as i64) as i128);
                v39 = v48;
                _pc = if (v48 == ((v47 as i64).wrapping_add(0_i64))) { 41 } else { 42 };
            }
            41 => {
                v44 = v38;
                let _ = sub_ef9e66(&[0_i64]);
                v38 = v44;
                _pc = 42;
            }
            42 => {
                v40 = ((v47 as i64).wrapping_add(1_i64));
                let _ = qmemcpy(&[(((v47 as i64).wrapping_add(1_i64)).wrapping_add((472_i64.wrapping_mul(v39)))), v17, 464_i64]);
                let _ = ((v40.wrapping_add(((472_i64.wrapping_mul(v39)).wrapping_add(464_i64)))), v38);
                v48 = (v39.wrapping_add(1_i64));
                v13 = v45;
                v14 = v46;
                _pc = 3;
            }
            43 => {
                _pc = 44;
            }
            44 => {
                v42 = (_mm_loadu_si128(&[v8]) as i128);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v80.wrapping_add(2_i64)), (v5.wrapping_add(24_i64)));
                let _ = (v80, (v42 as i64));
                _pc = if (0_i64 != 0_i64) { 45 } else { 46 };
            }
            45 => {
                v67 = v80;
                let _ = (((v68 as i64).wrapping_add(0_i64)), 0_i64);
                let _ = (((v74 as i64).wrapping_add(0_i64)), 0_i64);
                let _ = (((v74 as i64).wrapping_add(1_i64)), 21_i64);
                v75 = 0_i64;
                v76 = 21_i64;
                let _ = (0_i64, 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                _pc = 46;
            }
            46 => {
                let _ = sub_cd545e(&[0_i64]);
                _pc = 47;
            }
            47 => {
                let _ = sub_ee893f(&[0_i64, 0_i64, 0_i64]);
                let _ = free(&[0_i64]);
                _pc = 49;
            }
            48 => {
                let _ = sub_cfd355(&[0_i64]);
                let _ = sub_ee675e(&[0_i64]);
                _pc = 49;
            }
            49 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}
