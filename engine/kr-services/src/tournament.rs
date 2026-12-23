// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-services/src/tournament.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED TYPES BEGIN (from _meta/rust-types.json) ---
use kr_platform::abi::Unresolved;

/// Recovered `HostedTournament` (`kr-services::tournament`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xee9eaa
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 3 serde fields from 0xee9eaa
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct HostedTournament {
    pub leaderboardId: Unresolved, // serde field name recovered; type unknown
    pub endTime: f64, // serde field recovered from IDA visit_map
    pub _id: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `HostedTournamentAbsoluteRewards` (`kr-services::tournament`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct HostedTournamentAbsoluteRewards {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `HostedTournamentColorRewards` (`kr-services::tournament`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct HostedTournamentColorRewards {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

// --- GENERATED TYPES END ---

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xf29cd2 | size=336B | source=crates/kr-services/src/tournament.rs:294
// attributed_module=kr_services::tournament | attr_crate=kr-services | attr_source=crates/kr-services/src/tournament.rs:294 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f29cd2(mut a1: i64, mut a2: i64) -> i64 {
    let mut v5: i128 = 0_i128;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee893f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eef81c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = ((v5 as i64), 0_i64);
    let _ = ((a2.wrapping_add(656_i64)), 1_i64);
    v6 = 0_i64;
    let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
    let _ = sub_eba294(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(8_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(16_i64))]); 0_i64 })]);
    if ((((v9.wrapping_add(0_i64)) as u8) as i64) == 255_i64) {
        let _ = ((v8.wrapping_add(0_i64)), (v9.wrapping_add(1_i64)));
        let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
    }
    let _ = qmemcpy(&[v8, v9, 0_i64]);
    let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
    let _ = sub_cd7806(&[0_i64]);
    let _ = ((v9.wrapping_add(1_i64)), (v5 as i64));
    let _ = ((v9.wrapping_add(3_i64)), v6);
    let _ = ((((v9.wrapping_add(0_i64)) as u8) as i64), 5_i64);
    let _ = sub_ef8e70(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(5624_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
    if ((a1.wrapping_add(40_i64)) == 1_i64) {
        let _ = ((v9.wrapping_add(0_i64)), -2_i64);
        let _ = sub_eef81c(&[0_i64, 0_i64]);
    }
    let _ = ((v9.wrapping_add(0_i64)), -9223372036854775800_i64);
    let _ = sub_eef81c(&[0_i64, 0_i64]);
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = sub_ee893f(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(24_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(32_i64))]); 0_i64 }), 0_i64]);
    return sub_3f795d(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(8_i64))]); 0_i64 })]);
    0_i64
}

// evidence=ida-playable | addr=0xf05311 | size=301B | source=crates/kr-services/src/tournament.rs:449
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f05311(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i128 = 0_i128;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i128 = 0_i128;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ebd512 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee675e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee893f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f0543e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v6 = a1;
    v7 = (a1.wrapping_add(1_i64));
    let _ = ((v9.wrapping_add(0_i64)), a1);
    let _ = ((v9.wrapping_add(1_i64)), v7);
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = 0_i64; 0_i64 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v10]), 0_i64])]) == 65535_i64) {
        if (a3 == -1_i64) {
            let _ = sub_f0543e(&[0_i64, 0_i64, 0_i64]);
        } else {
            v10 = a3;
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            v8 = ((a3.wrapping_add(24_i64)) as i128);
            v11 = (_mm_loadu_si128(&[(a3.wrapping_add(8_i64))]) as i128);
            v12 = ((v8 as i64) as i128);
            v13 = (a3.wrapping_add(5_i64));
            if (0_i64 != 0_i64) {
                let _ = ((v14.wrapping_add(0_i64)), v10);
                let _ = ((v14.wrapping_add(1_i64)), 0_i64);
                let _ = ((v14.wrapping_add(2_i64)), 0_i64);
                let _ = ((v14.wrapping_add(3_i64)), 23_i64);
                let _ = ((v14.wrapping_add(4_i64)), 0_i64);
                let _ = ((v14.wrapping_add(5_i64)), 23_i64);
                let _ = ((v14.wrapping_add(6_i64)), 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
            }
            let _ = sub_ee893f(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_ebd512(&[0_i64]);
        }
        let _ = free(&[0_i64]);
    } else {
        let _ = sub_cfd355(&[0_i64]);
        let _ = sub_ee675e(&[0_i64]);
    }
}
