// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-services/src/progression.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED TYPES BEGIN (from _meta/rust-types.json) ---
use kr_platform::abi::Unresolved;

/// Recovered `AccountProgressionSlot` (`kr-services::progression`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct AccountProgressionSlot {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `AccountProgressionSlotOverride` (`kr-services::progression`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct AccountProgressionSlotOverride {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `ProgressionClaimResult` (`kr-services::progression`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xed7465
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 2 serde fields from 0xed7465
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct ProgressionClaimResult {
    pub progressionClaimedItems: Unresolved, // serde field name recovered; type unknown
    pub rewards: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `SpecialRewardInstance` (`kr-services::progression`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct SpecialRewardInstance {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

// --- GENERATED TYPES END ---

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0xd50eb8 | source=crates/kr-services/src/progression.rs:95 | blocks=91 | chunks=3
#[allow(dead_code)]
struct LocalsD50EB8 {
    a1: i64,
    a2: i64,
    i: i64,
    j: i64,
    k: i64,
    result: i64,
    v10: i64,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v28: i64,
    v29: i64,
    v3: i64,
    v30: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v4: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i128,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: f64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: i64,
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
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i128,
    v85: i128,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: i64,
    v90: i128,
    v91: i128,
    v92: i128,
    v93: i128,
    v94: i64,
    v95: i128,
    v96: i64,
    v97: i64,
    _ret: i64,
}

// split-helper 1/3 | addr=0xd50eb8 | source=crates/kr-services/src/progression.rs:95 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_d50eb8_part0(l: &mut LocalsD50EB8, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let WORD4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd27c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ce52ec = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cea3ff = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5215 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfe21d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfe284 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cff006 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f01b77 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f325bc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f3269f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            l.v3 = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(8_i64))]); 0_i64 });
            l.v60 = (l.a1 as f64);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = (WORD4(&[(l.v85 as i64)]), (l.a1.wrapping_add(24_i64)));
            let _ = ((l.v84 as i64), (l.v60 as i64));
            l.v4 = (l.a1.wrapping_add(8_i64));
            let _ = (((l.v84 as i64).wrapping_add(1_i64)), l.v4);
            l.v5 = (l.a1.wrapping_add(16_i64));
            let _ = ((l.v85 as i64), l.v5);
            return Some(if ((l.v60 as i64) > sub_f325bc(&[(0_i64.wrapping_add(24_i64))])) { 1 } else { 33 });
        }
        1 => {
            let _ = sub_cd54fd(&[(0_i64.wrapping_add(25_i64)), 0_i64, 0_i64]);
            let _ = sub_cd54fd(&[(0_i64.wrapping_add(31_i64)), 0_i64, 0_i64]);
            let _ = ((l.v97.wrapping_add(28_i64)), -1_i64);
            let _ = ((l.v97.wrapping_add(0_i64)), 1_i64);
            let _ = ((l.v97.wrapping_add(1_i64)), 4607182418800017408_i64);
            let _ = ((l.v97.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v97.wrapping_add(34_i64)), -1_i64);
            let _ = ((l.v97.wrapping_add(37_i64)), -1_i64);
            let _ = ((l.v97.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v97.wrapping_add(6_i64)), 0_i64);
            let _ = ((l.v97.wrapping_add(8_i64)), 2_i64);
            let _ = ((l.v97.wrapping_add(40_i64)), 0_i64);
            let _ = ((l.v97.wrapping_add(42_i64)), 0_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v6 = (l.v97.wrapping_add(26_i64));
            l.v7 = (l.v97.wrapping_add(27_i64));
            return Some(if ((sub_cf5215(&[(0_i64.wrapping_add(26_i64)), (0_i64.wrapping_add(27_i64)), 0_i64, 0_i64]) == 0_i64) && (sub_cf5215(&[0_i64, 0_i64, 0_i64, 0_i64]) == 0_i64)) { 2 } else { 4 });
        }
        2 => {
            let _ = sub_f01b77(&[(0_i64.wrapping_add(8_i64)), 0_i64, 0_i64, 0_i64]);
            let _ = (l.v96, l.v3);
            let _ = sub_cff006(&[0_i64, 0_i64, (0_i64.wrapping_add(8_i64))]);
            l._ret = sub_ce52ec(&[0_i64]);
            return None;
        }
        3 => {
            return Some(4);
        }
        4 => {
            let _ = sub_cd7810(&[0_i64, (0_i64.wrapping_add(28_i64))]);
            l.v65 = (l.v96.wrapping_add(8_i64));
            l.v8 = l.v96;
            l.v61 = (l.v96.wrapping_add(16_i64));
            let _ = qmemcpy(&[l.v96, l.v97, 344_i64]);
            let _ = ((l.v96.wrapping_add(360_i64)), (l.v85 as i64));
            let _ = ((l.v96.wrapping_add(344_i64)), (l.v84 as i64));
            l.v9 = (l.v3.wrapping_add(117_i64));
            let _ = ((l.v3.wrapping_add(117_i64)), (l.v9.wrapping_add(1_i64)));
            l.v10 = sub_cd27c1(&[0_i64, 0_i64]);
            let _ = qmemcpy(&[l.v10, l.v96, 376_i64]);
            l.v11 = sub_ee5a44(&[(0_i64.wrapping_add(105_i64)), 0_i64, 0_i64, 0_i64]);
            let _ = sub_cea3ff(&[0_i64]);
            l.v77 = sub_ee5b80(&[(0_i64.wrapping_add(94_i64)), (0_i64.wrapping_add(95_i64))]);
            l.v70 = l.v12;
            let _ = sub_b56ba0(&[]);
            l.v13 = 0_i64;
            l.v14 = 0_i64;
            return Some(5);
        }
        5 => {
            l.v15 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
            return Some(if (l.v15 == 0_i64) { 5 } else { 6 });
        }
        6 => {
            l.v16 = l.v61;
            return Some(if (l.v8 == -1_i64) { 7 } else { 8 });
        }
        7 => {
            l.v16 = 0_i64;
            return Some(8);
        }
        8 => {
            l.v62 = l.v16;
            l.v17 = l.v65;
            return Some(if (l.v8 == -1_i64) { 9 } else { 10 });
        }
        9 => {
            l.v17 = 1_i64;
            return Some(10);
        }
        10 => {
            l.v66 = l.v17;
            return Some(if (l.v8 == -1_i64) { 11 } else { 12 });
        }
        11 => {
            l.v8 = 0_i64;
            return Some(12);
        }
        12 => {
            l.v18 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
            return Some(if (l.v13 == 1_i64) { 13 } else { 23 });
        }
        13 => {
            return Some(if (l.v18 >= 0_i64) { 14 } else { 22 });
        }
        14 => {
            l.v74 = sub_cd6176(&[0_i64]);
            l.v79 = l.v19;
            l.v20 = sub_cd27c1(&[0_i64, 0_i64]);
            let _ = (l.v20, 204_i64);
            let _ = ((l.v20.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v20.wrapping_add(16_i64)), 0_i64);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((l.v20.wrapping_add(24_i64)), 0_i64);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = ((l.v20.wrapping_add(32_i64)), l.v14);
            let _ = ((l.v20.wrapping_add(40_i64)), l.v15);
            let _ = ((l.v20.wrapping_add(48_i64)), 0_i64);
            let _ = ((l.v20.wrapping_add(56_i64)), l.v77);
            let _ = ((l.v20.wrapping_add(64_i64)), l.v70);
            let _ = ((l.v20.wrapping_add(72_i64)), l.v8);
            let _ = ((l.v20.wrapping_add(80_i64)), l.v66);
            let _ = ((l.v20.wrapping_add(88_i64)), l.v62);
            let _ = ((l.v20.wrapping_add(120_i64)), 0_i64);
            let _ = ((l.v20.wrapping_add(2872_i64)), l.v9);
            let _ = ((l.v20.wrapping_add(5680_i64)), 0_i64);
            let _ = ((l.v20.wrapping_add(5704_i64)), 0_i64);
            let _ = ((l.v20.wrapping_add(5688_i64)), 0_i64);
            let _ = ((l.v20.wrapping_add(5720_i64)), l.v74);
            let _ = ((l.v20.wrapping_add(5728_i64)), l.v79);
            l.v21 = sub_15fc719(&[(0_i64.wrapping_add(62_i64)), 0_i64, 0_i64]);
            l.v81 = l.v15;
            l.v22 = (l.v14.wrapping_add(96_i64));
            return Some(if (l.v22 != 0_i64) { 15 } else { 16 });
        }
        15 => {
            let _ = ({ let _ = (0_i64.wrapping_add((((((l.v14.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
            return Some(16);
        }
        16 => {
            let _ = sub_19d2520(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
            return Some(17);
        }
        17 => {
            l.result = _InterlockedCompareExchange64(&[l.v20, 132_i64, 204_i64]);
            return Some(if (l.result != 204_i64) { 18 } else { 20 });
        }
        18 => {
            l._ret = 0_i64;
            return None;
        }
        19 => {
            return Some(20);
        }
        20 => {
            l._ret = l.result;
            return None;
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(31);
        }
        23 => {
            return Some(if (l.v18 >= 0_i64) { 24 } else { 30 });
        }
        24 => {
            l.v75 = sub_cd279b(&[0_i64]);
            l.v80 = l.v40;
            l.v20 = sub_cd27c1(&[0_i64, 0_i64]);
            let _ = (l.v20, 204_i64);
            let _ = ((l.v20.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v20.wrapping_add(16_i64)), 0_i64);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((l.v20.wrapping_add(24_i64)), 0_i64);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = ((l.v20.wrapping_add(32_i64)), l.v14);
            let _ = ((l.v20.wrapping_add(40_i64)), l.v15);
            let _ = ((l.v20.wrapping_add(48_i64)), 0_i64);
            let _ = ((l.v20.wrapping_add(56_i64)), l.v77);
            let _ = ((l.v20.wrapping_add(64_i64)), l.v70);
            let _ = ((l.v20.wrapping_add(72_i64)), l.v8);
            let _ = ((l.v20.wrapping_add(80_i64)), l.v66);
            let _ = ((l.v20.wrapping_add(88_i64)), l.v62);
            let _ = ((l.v20.wrapping_add(120_i64)), 0_i64);
            let _ = ((l.v20.wrapping_add(2872_i64)), l.v9);
            let _ = ((l.v20.wrapping_add(5680_i64)), 0_i64);
            let _ = ((l.v20.wrapping_add(5704_i64)), 0_i64);
            let _ = ((l.v20.wrapping_add(5688_i64)), 0_i64);
            let _ = ((l.v20.wrapping_add(5720_i64)), l.v75);
            let _ = ((l.v20.wrapping_add(5728_i64)), l.v80);
            l.v41 = sub_15fc719(&[(0_i64.wrapping_add(39_i64)), 0_i64, 0_i64]);
            l.v81 = l.v15;
            l.v42 = (l.v14.wrapping_add(64_i64));
            return Some(if (l.v42 != 0_i64) { 25 } else { 26 });
        }
        25 => {
            let _ = ({ let _ = (0_i64.wrapping_add((((((l.v14.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
            return Some(26);
        }
        26 => {
            return Some(if (l.v41 != 0_i64) { 27 } else { 28 });
        }
        27 => {
            let _ = sub_19d4920(&[0_i64, 0_i64]);
            return Some(28);
        }
        28 => {
            return Some(17);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(32);
        }
        32 => {
            let _ = BUG(&[]);
            return Some(33);
        }
        33 => {
            l.v67 = l.v3;
            let _ = sub_f3269f(&[0_i64, 0_i64, 0_i64]);
            l.v23 = (l.v94.wrapping_add(1_i64));
            l.v24 = ((l.v94.wrapping_add(1_i64)).wrapping_add((104_i64.wrapping_mul((l.v94.wrapping_add(2_i64))))));
            l.i = 0_i64;
            return Some(34);
        }
        34 => {
            return Some(if ((104_i64.wrapping_mul((l.v94.wrapping_add(2_i64)))) != l.i) { 35 } else { 42 });
        }
        35 => {
            return Some(if (((l.v94.wrapping_add(1_i64)).wrapping_add(l.i)) == -1_i64) { 37 } else { 41 });
        }
        36 => {
            l.i = (l.i as i64).wrapping_add(104_i64);
            return Some(34);
        }
        37 => {
            return Some(if (0_i64 != 0_i64) { 38 } else { 39 });
        }
        38 => {
            let _ = (l.v96, 0_i64);
            let _ = ((l.v96.wrapping_add(8_i64)), 24_i64);
            let _ = ((l.v96.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v96.wrapping_add(24_i64)), 24_i64);
            let _ = ((l.v96.wrapping_add(32_i64)), 0_i64);
            let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
            return Some(39);
        }
        39 => {
            let _ = sub_cfe21d(&[0_i64]);
            l._ret = sub_cfe284(&[0_i64, 0_i64]);
            return None;
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xd50eb8 | source=crates/kr-services/src/progression.rs:95 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_d50eb8_part1(l: &mut LocalsD50EB8, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_184b37e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd27c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54bf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cea3ff = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfe1f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfe246 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfef4d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f02757 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(34);
        }
        42 => {
            return Some(if (((l.v94.wrapping_add(2_i64)) == 0_i64) || (((l.v94.wrapping_add(1_i64)) == -1_i64) || ({ let _ = sub_cd7810(&[0_i64, ((0_i64.wrapping_add(1_i64)).wrapping_add(48_i64))]); (l.v96 == -1_i64) }))) { 43 } else { 44 });
        }
        43 => {
            l.v63 = -1_i64;
            return Some(48);
        }
        44 => {
            return Some(if ((l.v96.wrapping_add(16_i64)) != 0_i64) { 45 } else { 46 });
        }
        45 => {
            l.v92 = ((l.v96.wrapping_add(8_i64)) as i128);
            l.v63 = l.v96;
            return Some(47);
        }
        46 => {
            l.v63 = -1_i64;
            let _ = sub_3f795d(&[0_i64, (0_i64.wrapping_add(8_i64))]);
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v87 = 0_i64;
            l.v88 = 8_i64;
            l.v89 = 0_i64;
            let _ = ((l.v97.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v97.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v97.wrapping_add(4_i64)), l.v23);
            let _ = ((l.v97.wrapping_add(5_i64)), l.v24);
            return Some(49);
        }
        49 => {
            return Some(if true { 50 } else { 58 });
        }
        50 => {
            l.v28 = sub_cfe1f0(&[0_i64]);
            return Some(if (l.v28 == 0_i64) { 51 } else { 53 });
        }
        51 => {
            return Some(58);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v29 = l.v28;
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            l.v30 = (l.v28.wrapping_add(32_i64));
            l.j = (48_i64.wrapping_mul((l.v28.wrapping_add(40_i64))));
            return Some(54);
        }
        54 => {
            return Some(if (l.j != 0_i64) { 55 } else { 57 });
        }
        55 => {
            l.v32 = (l.v30.wrapping_add(48_i64));
            let _ = sub_f02757(&[0_i64, 0_i64]);
            let _ = ((l.v96.wrapping_add(344_i64)), (l.v29.wrapping_add(98_i64)));
            let _ = sub_cfe246(&[0_i64, 0_i64]);
            l.v30 = l.v32;
            return Some(54);
        }
        56 => {
            l.j = (l.j as i64).wrapping_sub(48_i64);
            return Some(54);
        }
        57 => {
            return Some(49);
        }
        58 => {
            l.v33 = l.v87;
            l.v34 = l.v88;
            l.v90 = ((l.v84 as i64) as i128);
            l.v91 = ((l.v85 as i64) as i128);
            l.v71 = l.v89;
            let _ = ((l.v93 as i64), l.v88);
            let _ = (((l.v93 as i64).wrapping_add(1_i64)), (l.v88.wrapping_add((352_i64.wrapping_mul(l.v89)))));
            let _ = sub_cfef4d(&[0_i64]);
            return Some(if ((l.v97.wrapping_add(0_i64)) == -1_i64) { 59 } else { 60 });
        }
        59 => {
            l.v78 = 8_i64;
            l.v76 = 0_i64;
            l.v38 = 0_i64;
            return Some(70);
        }
        60 => {
            l.v86 = l.v34;
            l.v35 = sub_cd54bf(&[0_i64, 0_i64]);
            l.v37 = l.v36;
            let _ = qmemcpy(&[l.v36, l.v97, 24_i64]);
            l.v81 = l.v35;
            l.v82 = l.v36;
            l.v83 = 1_i64;
            l.v95 = ((l.v93 as i64) as i128);
            l.v38 = 1_i64;
            l.k = 0_i64;
            return Some(61);
        }
        61 => {
            return Some(if true { 62 } else { 69 });
        }
        62 => {
            let _ = sub_cfef4d(&[0_i64]);
            return Some(if (l.v96 == -1_i64) { 64 } else { 66 });
        }
        63 => {
            l.k = (l.k as i64).wrapping_add(24_i64);
            return Some(61);
        }
        64 => {
            return Some(69);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(if (l.v38 == l.v81) { 67 } else { 68 });
        }
        67 => {
            let _ = sub_184b37e(&[0_i64, 0_i64]);
            l.v37 = l.v82;
            return Some(68);
        }
        68 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = qmemcpy(&[(l.v37.wrapping_add((l.k.wrapping_add(24_i64)))), l.v96, 24_i64]);
            l.v83 = 0_i64;
            return Some(61);
        }
        69 => {
            l.v76 = l.v81;
            l.v78 = l.v82;
            l.v34 = l.v86;
            return Some(70);
        }
        70 => {
            l.v43 = (l.v67.wrapping_add(117_i64));
            let _ = ((l.v67.wrapping_add(117_i64)), (l.v43.wrapping_add(1_i64)));
            l.v44 = sub_cd27c1(&[0_i64, 0_i64]);
            let _ = (l.v44, l.v33);
            let _ = ((l.v44.wrapping_add(8_i64)), l.v34);
            let _ = ((l.v44.wrapping_add(16_i64)), l.v71);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((l.v44.wrapping_add(24_i64)), l.v63);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = ((l.v44.wrapping_add(32_i64)), (l.v92 as i64));
            l.v45 = ((l.v90 as i64) as i128);
            let _ = ((l.v44.wrapping_add(64_i64)), (l.v91 as i64));
            let _ = ((l.v44.wrapping_add(48_i64)), (l.v45 as i64));
            l.v46 = sub_ee5a44(&[(0_i64.wrapping_add(105_i64)), 0_i64, 0_i64, 0_i64]);
            let _ = sub_cea3ff(&[0_i64]);
            l.v47 = sub_ee5b80(&[(0_i64.wrapping_add(94_i64)), (0_i64.wrapping_add(95_i64))]);
            l.v64 = l.v48;
            let _ = sub_b56ba0(&[]);
            l.v49 = 0_i64;
            l.v50 = 0_i64;
            return Some(71);
        }
        71 => {
            l.v51 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
            return Some(if (l.v51 == 0_i64) { 71 } else { 72 });
        }
        72 => {
            l.v52 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
            return Some(if (l.v49 == 1_i64) { 73 } else { 79 });
        }
        73 => {
            return Some(if (l.v52 < 0_i64) { 74 } else { 76 });
        }
        74 => {
            return Some(32);
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v68 = sub_cd6176(&[0_i64]);
            l.v72 = l.v53;
            l.v54 = sub_cd27c1(&[0_i64, 0_i64]);
            let _ = (l.v54, 204_i64);
            let _ = ((l.v54.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v54.wrapping_add(16_i64)), 0_i64);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((l.v54.wrapping_add(24_i64)), 0_i64);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = ((l.v54.wrapping_add(32_i64)), l.v50);
            let _ = ((l.v54.wrapping_add(40_i64)), l.v51);
            let _ = ((l.v54.wrapping_add(48_i64)), 0_i64);
            let _ = ((l.v54.wrapping_add(56_i64)), l.v47);
            let _ = ((l.v54.wrapping_add(64_i64)), l.v64);
            let _ = ((l.v54.wrapping_add(72_i64)), l.v76);
            let _ = ((l.v54.wrapping_add(80_i64)), l.v78);
            let _ = ((l.v54.wrapping_add(88_i64)), l.v38);
            let _ = ((l.v54.wrapping_add(2648_i64)), 0_i64);
            let _ = ((l.v54.wrapping_add(2656_i64)), l.v43);
            let _ = ((l.v54.wrapping_add(5248_i64)), 0_i64);
            let _ = ((l.v54.wrapping_add(5272_i64)), 0_i64);
            let _ = ((l.v54.wrapping_add(5256_i64)), 0_i64);
            let _ = ((l.v54.wrapping_add(5288_i64)), l.v68);
            let _ = ((l.v54.wrapping_add(5296_i64)), l.v72);
            l.v55 = sub_15fc719(&[(0_i64.wrapping_add(62_i64)), 0_i64, 0_i64]);
            let _ = (l.v96, l.v51);
            l.v56 = (l.v50.wrapping_add(96_i64));
            return Some(if (l.v56 != 0_i64) { 77 } else { 78 });
        }
        77 => {
            let _ = ({ let _ = (0_i64.wrapping_add((((((l.v50.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
            return Some(78);
        }
        78 => {
            let _ = sub_19d2520(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
            return Some(87);
        }
        79 => {
            return Some(if (l.v52 < 0_i64) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xd50eb8 | source=crates/kr-services/src/progression.rs:95 | blocks=80..91
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_d50eb8_part2(l: &mut LocalsD50EB8, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd27c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfe21d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(32);
        }
        81 => {
            return Some(82);
        }
        82 => {
            l.v69 = sub_cd279b(&[0_i64]);
            l.v73 = l.v57;
            l.v54 = sub_cd27c1(&[0_i64, 0_i64]);
            let _ = (l.v54, 204_i64);
            let _ = ((l.v54.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v54.wrapping_add(16_i64)), 0_i64);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((l.v54.wrapping_add(24_i64)), 0_i64);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = ((l.v54.wrapping_add(32_i64)), l.v50);
            let _ = ((l.v54.wrapping_add(40_i64)), l.v51);
            let _ = ((l.v54.wrapping_add(48_i64)), 0_i64);
            let _ = ((l.v54.wrapping_add(56_i64)), l.v47);
            let _ = ((l.v54.wrapping_add(64_i64)), l.v64);
            let _ = ((l.v54.wrapping_add(72_i64)), l.v76);
            let _ = ((l.v54.wrapping_add(80_i64)), l.v78);
            let _ = ((l.v54.wrapping_add(88_i64)), l.v38);
            let _ = ((l.v54.wrapping_add(2648_i64)), 0_i64);
            let _ = ((l.v54.wrapping_add(2656_i64)), l.v43);
            let _ = ((l.v54.wrapping_add(5248_i64)), 0_i64);
            let _ = ((l.v54.wrapping_add(5272_i64)), 0_i64);
            let _ = ((l.v54.wrapping_add(5256_i64)), 0_i64);
            let _ = ((l.v54.wrapping_add(5288_i64)), l.v69);
            let _ = ((l.v54.wrapping_add(5296_i64)), l.v73);
            l.v58 = sub_15fc719(&[(0_i64.wrapping_add(39_i64)), 0_i64, 0_i64]);
            let _ = (l.v96, l.v51);
            l.v59 = (l.v50.wrapping_add(64_i64));
            return Some(if (l.v59 != 0_i64) { 83 } else { 84 });
        }
        83 => {
            let _ = ({ let _ = (0_i64.wrapping_add((((((l.v50.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
            return Some(84);
        }
        84 => {
            return Some(if (l.v58 != 0_i64) { 85 } else { 86 });
        }
        85 => {
            let _ = sub_19d4920(&[0_i64, 0_i64]);
            return Some(86);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(if (_InterlockedCompareExchange64(&[l.v54, 132_i64, 204_i64]) != 204_i64) { 88 } else { 89 });
        }
        88 => {
            // field: EntrypointRequest::payload_arg (u64 @ +32) | (*(void (__fastcall **)(__int64))(*(_QWORD *)(v54 + 16) + 32LL))(a1: v54);
            return Some(89);
        }
        89 => {
            l._ret = sub_cfe21d(&[0_i64]);
            return None;
        }
        90 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xd50eb8 | size=2977B | source=crates/kr-services/src/progression.rs:95
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d50eb8(mut a1: i64, mut a2: i64) -> i64 {
    let mut l = LocalsD50EB8 {
        a1,
        a2,
        i: 0_i64,
        j: 0_i64,
        k: 0_i64,
        result: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i128,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0.0_f64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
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
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i128,
        v85: 0_i128,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_i128,
        v91: 0_i128,
        v92: 0_i128,
        v93: 0_i128,
        v94: 0_i64,
        v95: 0_i128,
        v96: 0_i64,
        v97: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_d50eb8_part0(&mut l, _pc),
            1 => sub_d50eb8_part1(&mut l, _pc),
            2 => sub_d50eb8_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xd565ed | source=crates/kr-services/src/progression.rs:95 | blocks=91 | chunks=3
#[allow(dead_code)]
struct LocalsD565ED {
    a1: i64,
    a2: i64,
    i: i64,
    j: i64,
    k: i64,
    result: i64,
    v10: i64,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v28: i64,
    v29: i64,
    v3: i64,
    v30: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v4: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i128,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: f64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: i64,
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
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i128,
    v85: i128,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: i64,
    v90: i128,
    v91: i128,
    v92: i128,
    v93: i128,
    v94: i64,
    v95: i128,
    v96: i64,
    v97: i64,
    _ret: i64,
}

// split-helper 1/3 | addr=0xd565ed | source=crates/kr-services/src/progression.rs:95 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_d565ed_part0(l: &mut LocalsD565ED, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let WORD4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd27c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ce52ec = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cea3ff = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5215 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfe21d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfe284 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cff006 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f01b77 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f325bc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f3269f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            l.v3 = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(8_i64))]); 0_i64 });
            l.v60 = (l.a1 as f64);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = (WORD4(&[(l.v85 as i64)]), (l.a1.wrapping_add(24_i64)));
            let _ = ((l.v84 as i64), (l.v60 as i64));
            l.v4 = (l.a1.wrapping_add(8_i64));
            let _ = (((l.v84 as i64).wrapping_add(1_i64)), l.v4);
            l.v5 = (l.a1.wrapping_add(16_i64));
            let _ = ((l.v85 as i64), l.v5);
            return Some(if ((l.v60 as i64) > sub_f325bc(&[(0_i64.wrapping_add(24_i64))])) { 1 } else { 33 });
        }
        1 => {
            let _ = sub_cd54fd(&[(0_i64.wrapping_add(25_i64)), 0_i64, 0_i64]);
            let _ = sub_cd54fd(&[(0_i64.wrapping_add(31_i64)), 0_i64, 0_i64]);
            let _ = ((l.v97.wrapping_add(28_i64)), -1_i64);
            let _ = ((l.v97.wrapping_add(0_i64)), 1_i64);
            let _ = ((l.v97.wrapping_add(1_i64)), 4607182418800017408_i64);
            let _ = ((l.v97.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v97.wrapping_add(34_i64)), -1_i64);
            let _ = ((l.v97.wrapping_add(37_i64)), -1_i64);
            let _ = ((l.v97.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v97.wrapping_add(6_i64)), 0_i64);
            let _ = ((l.v97.wrapping_add(8_i64)), 2_i64);
            let _ = ((l.v97.wrapping_add(40_i64)), 0_i64);
            let _ = ((l.v97.wrapping_add(42_i64)), 0_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v6 = (l.v97.wrapping_add(26_i64));
            l.v7 = (l.v97.wrapping_add(27_i64));
            return Some(if ((sub_cf5215(&[(0_i64.wrapping_add(26_i64)), (0_i64.wrapping_add(27_i64)), 0_i64, 0_i64]) == 0_i64) && (sub_cf5215(&[0_i64, 0_i64, 0_i64, 0_i64]) == 0_i64)) { 2 } else { 4 });
        }
        2 => {
            let _ = sub_f01b77(&[(0_i64.wrapping_add(8_i64)), 0_i64, 0_i64, 0_i64]);
            let _ = (l.v96, l.v3);
            let _ = sub_cff006(&[0_i64, 0_i64, (0_i64.wrapping_add(8_i64))]);
            l._ret = sub_ce52ec(&[0_i64]);
            return None;
        }
        3 => {
            return Some(4);
        }
        4 => {
            let _ = sub_cd7810(&[0_i64, (0_i64.wrapping_add(28_i64))]);
            l.v65 = (l.v96.wrapping_add(8_i64));
            l.v8 = l.v96;
            l.v61 = (l.v96.wrapping_add(16_i64));
            let _ = qmemcpy(&[l.v96, l.v97, 344_i64]);
            let _ = ((l.v96.wrapping_add(360_i64)), (l.v85 as i64));
            let _ = ((l.v96.wrapping_add(344_i64)), (l.v84 as i64));
            l.v9 = (l.v3.wrapping_add(117_i64));
            let _ = ((l.v3.wrapping_add(117_i64)), (l.v9.wrapping_add(1_i64)));
            l.v10 = sub_cd27c1(&[0_i64, 0_i64]);
            let _ = qmemcpy(&[l.v10, l.v96, 376_i64]);
            l.v11 = sub_ee5a44(&[(0_i64.wrapping_add(105_i64)), 0_i64, 0_i64, 0_i64]);
            let _ = sub_cea3ff(&[0_i64]);
            l.v77 = sub_ee5b80(&[(0_i64.wrapping_add(94_i64)), (0_i64.wrapping_add(95_i64))]);
            l.v70 = l.v12;
            let _ = sub_b56ba0(&[]);
            l.v13 = 0_i64;
            l.v14 = 0_i64;
            return Some(5);
        }
        5 => {
            l.v15 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
            return Some(if (l.v15 == 0_i64) { 5 } else { 6 });
        }
        6 => {
            l.v16 = l.v61;
            return Some(if (l.v8 == -1_i64) { 7 } else { 8 });
        }
        7 => {
            l.v16 = 0_i64;
            return Some(8);
        }
        8 => {
            l.v62 = l.v16;
            l.v17 = l.v65;
            return Some(if (l.v8 == -1_i64) { 9 } else { 10 });
        }
        9 => {
            l.v17 = 1_i64;
            return Some(10);
        }
        10 => {
            l.v66 = l.v17;
            return Some(if (l.v8 == -1_i64) { 11 } else { 12 });
        }
        11 => {
            l.v8 = 0_i64;
            return Some(12);
        }
        12 => {
            l.v18 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
            return Some(if (l.v13 == 1_i64) { 13 } else { 23 });
        }
        13 => {
            return Some(if (l.v18 >= 0_i64) { 14 } else { 22 });
        }
        14 => {
            l.v74 = sub_cd6176(&[0_i64]);
            l.v79 = l.v19;
            l.v20 = sub_cd27c1(&[0_i64, 0_i64]);
            let _ = (l.v20, 204_i64);
            let _ = ((l.v20.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v20.wrapping_add(16_i64)), 0_i64);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((l.v20.wrapping_add(24_i64)), 0_i64);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = ((l.v20.wrapping_add(32_i64)), l.v14);
            let _ = ((l.v20.wrapping_add(40_i64)), l.v15);
            let _ = ((l.v20.wrapping_add(48_i64)), 0_i64);
            let _ = ((l.v20.wrapping_add(56_i64)), l.v77);
            let _ = ((l.v20.wrapping_add(64_i64)), l.v70);
            let _ = ((l.v20.wrapping_add(72_i64)), l.v8);
            let _ = ((l.v20.wrapping_add(80_i64)), l.v66);
            let _ = ((l.v20.wrapping_add(88_i64)), l.v62);
            let _ = ((l.v20.wrapping_add(120_i64)), 0_i64);
            let _ = ((l.v20.wrapping_add(2872_i64)), l.v9);
            let _ = ((l.v20.wrapping_add(5680_i64)), 0_i64);
            let _ = ((l.v20.wrapping_add(5704_i64)), 0_i64);
            let _ = ((l.v20.wrapping_add(5688_i64)), 0_i64);
            let _ = ((l.v20.wrapping_add(5720_i64)), l.v74);
            let _ = ((l.v20.wrapping_add(5728_i64)), l.v79);
            l.v21 = sub_15fc719(&[(0_i64.wrapping_add(62_i64)), 0_i64, 0_i64]);
            l.v81 = l.v15;
            l.v22 = (l.v14.wrapping_add(96_i64));
            return Some(if (l.v22 != 0_i64) { 15 } else { 16 });
        }
        15 => {
            let _ = ({ let _ = (0_i64.wrapping_add((((((l.v14.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
            return Some(16);
        }
        16 => {
            let _ = sub_19d2520(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
            return Some(17);
        }
        17 => {
            l.result = _InterlockedCompareExchange64(&[l.v20, 132_i64, 204_i64]);
            return Some(if (l.result != 204_i64) { 18 } else { 20 });
        }
        18 => {
            l._ret = 0_i64;
            return None;
        }
        19 => {
            return Some(20);
        }
        20 => {
            l._ret = l.result;
            return None;
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(31);
        }
        23 => {
            return Some(if (l.v18 >= 0_i64) { 24 } else { 30 });
        }
        24 => {
            l.v75 = sub_cd279b(&[0_i64]);
            l.v80 = l.v40;
            l.v20 = sub_cd27c1(&[0_i64, 0_i64]);
            let _ = (l.v20, 204_i64);
            let _ = ((l.v20.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v20.wrapping_add(16_i64)), 0_i64);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((l.v20.wrapping_add(24_i64)), 0_i64);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = ((l.v20.wrapping_add(32_i64)), l.v14);
            let _ = ((l.v20.wrapping_add(40_i64)), l.v15);
            let _ = ((l.v20.wrapping_add(48_i64)), 0_i64);
            let _ = ((l.v20.wrapping_add(56_i64)), l.v77);
            let _ = ((l.v20.wrapping_add(64_i64)), l.v70);
            let _ = ((l.v20.wrapping_add(72_i64)), l.v8);
            let _ = ((l.v20.wrapping_add(80_i64)), l.v66);
            let _ = ((l.v20.wrapping_add(88_i64)), l.v62);
            let _ = ((l.v20.wrapping_add(120_i64)), 0_i64);
            let _ = ((l.v20.wrapping_add(2872_i64)), l.v9);
            let _ = ((l.v20.wrapping_add(5680_i64)), 0_i64);
            let _ = ((l.v20.wrapping_add(5704_i64)), 0_i64);
            let _ = ((l.v20.wrapping_add(5688_i64)), 0_i64);
            let _ = ((l.v20.wrapping_add(5720_i64)), l.v75);
            let _ = ((l.v20.wrapping_add(5728_i64)), l.v80);
            l.v41 = sub_15fc719(&[(0_i64.wrapping_add(39_i64)), 0_i64, 0_i64]);
            l.v81 = l.v15;
            l.v42 = (l.v14.wrapping_add(64_i64));
            return Some(if (l.v42 != 0_i64) { 25 } else { 26 });
        }
        25 => {
            let _ = ({ let _ = (0_i64.wrapping_add((((((l.v14.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
            return Some(26);
        }
        26 => {
            return Some(if (l.v41 != 0_i64) { 27 } else { 28 });
        }
        27 => {
            let _ = sub_19d4920(&[0_i64, 0_i64]);
            return Some(28);
        }
        28 => {
            return Some(17);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(32);
        }
        32 => {
            let _ = BUG(&[]);
            return Some(33);
        }
        33 => {
            l.v67 = l.v3;
            let _ = sub_f3269f(&[0_i64, 0_i64, 0_i64]);
            l.v23 = (l.v94.wrapping_add(1_i64));
            l.v24 = ((l.v94.wrapping_add(1_i64)).wrapping_add((104_i64.wrapping_mul((l.v94.wrapping_add(2_i64))))));
            l.i = 0_i64;
            return Some(34);
        }
        34 => {
            return Some(if ((104_i64.wrapping_mul((l.v94.wrapping_add(2_i64)))) != l.i) { 35 } else { 42 });
        }
        35 => {
            return Some(if (((l.v94.wrapping_add(1_i64)).wrapping_add(l.i)) == -1_i64) { 37 } else { 41 });
        }
        36 => {
            l.i = (l.i as i64).wrapping_add(104_i64);
            return Some(34);
        }
        37 => {
            return Some(if (0_i64 != 0_i64) { 38 } else { 39 });
        }
        38 => {
            let _ = (l.v96, 0_i64);
            let _ = ((l.v96.wrapping_add(8_i64)), 24_i64);
            let _ = ((l.v96.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v96.wrapping_add(24_i64)), 24_i64);
            let _ = ((l.v96.wrapping_add(32_i64)), 0_i64);
            let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
            return Some(39);
        }
        39 => {
            let _ = sub_cfe21d(&[0_i64]);
            l._ret = sub_cfe284(&[0_i64, 0_i64]);
            return None;
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xd565ed | source=crates/kr-services/src/progression.rs:95 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_d565ed_part1(l: &mut LocalsD565ED, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_184b37e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd27c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54bf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cea3ff = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfe1f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfe246 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfef4d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f02757 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(34);
        }
        42 => {
            return Some(if (((l.v94.wrapping_add(2_i64)) == 0_i64) || (((l.v94.wrapping_add(1_i64)) == -1_i64) || ({ let _ = sub_cd7810(&[0_i64, ((0_i64.wrapping_add(1_i64)).wrapping_add(48_i64))]); (l.v96 == -1_i64) }))) { 43 } else { 44 });
        }
        43 => {
            l.v63 = -1_i64;
            return Some(48);
        }
        44 => {
            return Some(if ((l.v96.wrapping_add(16_i64)) != 0_i64) { 45 } else { 46 });
        }
        45 => {
            l.v92 = ((l.v96.wrapping_add(8_i64)) as i128);
            l.v63 = l.v96;
            return Some(47);
        }
        46 => {
            l.v63 = -1_i64;
            let _ = sub_3f795d(&[0_i64, (0_i64.wrapping_add(8_i64))]);
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v87 = 0_i64;
            l.v88 = 8_i64;
            l.v89 = 0_i64;
            let _ = ((l.v97.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v97.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v97.wrapping_add(4_i64)), l.v23);
            let _ = ((l.v97.wrapping_add(5_i64)), l.v24);
            return Some(49);
        }
        49 => {
            return Some(if true { 50 } else { 58 });
        }
        50 => {
            l.v28 = sub_cfe1f0(&[0_i64]);
            return Some(if (l.v28 == 0_i64) { 51 } else { 53 });
        }
        51 => {
            return Some(58);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v29 = l.v28;
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            l.v30 = (l.v28.wrapping_add(32_i64));
            l.j = (48_i64.wrapping_mul((l.v28.wrapping_add(40_i64))));
            return Some(54);
        }
        54 => {
            return Some(if (l.j != 0_i64) { 55 } else { 57 });
        }
        55 => {
            l.v32 = (l.v30.wrapping_add(48_i64));
            let _ = sub_f02757(&[0_i64, 0_i64]);
            let _ = ((l.v96.wrapping_add(344_i64)), (l.v29.wrapping_add(98_i64)));
            let _ = sub_cfe246(&[0_i64, 0_i64]);
            l.v30 = l.v32;
            return Some(54);
        }
        56 => {
            l.j = (l.j as i64).wrapping_sub(48_i64);
            return Some(54);
        }
        57 => {
            return Some(49);
        }
        58 => {
            l.v33 = l.v87;
            l.v34 = l.v88;
            l.v90 = ((l.v84 as i64) as i128);
            l.v91 = ((l.v85 as i64) as i128);
            l.v71 = l.v89;
            let _ = ((l.v93 as i64), l.v88);
            let _ = (((l.v93 as i64).wrapping_add(1_i64)), (l.v88.wrapping_add((352_i64.wrapping_mul(l.v89)))));
            let _ = sub_cfef4d(&[0_i64]);
            return Some(if ((l.v97.wrapping_add(0_i64)) == -1_i64) { 59 } else { 60 });
        }
        59 => {
            l.v78 = 8_i64;
            l.v76 = 0_i64;
            l.v38 = 0_i64;
            return Some(70);
        }
        60 => {
            l.v86 = l.v34;
            l.v35 = sub_cd54bf(&[0_i64, 0_i64]);
            l.v37 = l.v36;
            let _ = qmemcpy(&[l.v36, l.v97, 24_i64]);
            l.v81 = l.v35;
            l.v82 = l.v36;
            l.v83 = 1_i64;
            l.v95 = ((l.v93 as i64) as i128);
            l.v38 = 1_i64;
            l.k = 0_i64;
            return Some(61);
        }
        61 => {
            return Some(if true { 62 } else { 69 });
        }
        62 => {
            let _ = sub_cfef4d(&[0_i64]);
            return Some(if (l.v96 == -1_i64) { 64 } else { 66 });
        }
        63 => {
            l.k = (l.k as i64).wrapping_add(24_i64);
            return Some(61);
        }
        64 => {
            return Some(69);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(if (l.v38 == l.v81) { 67 } else { 68 });
        }
        67 => {
            let _ = sub_184b37e(&[0_i64, 0_i64]);
            l.v37 = l.v82;
            return Some(68);
        }
        68 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = qmemcpy(&[(l.v37.wrapping_add((l.k.wrapping_add(24_i64)))), l.v96, 24_i64]);
            l.v83 = 0_i64;
            return Some(61);
        }
        69 => {
            l.v76 = l.v81;
            l.v78 = l.v82;
            l.v34 = l.v86;
            return Some(70);
        }
        70 => {
            l.v43 = (l.v67.wrapping_add(117_i64));
            let _ = ((l.v67.wrapping_add(117_i64)), (l.v43.wrapping_add(1_i64)));
            l.v44 = sub_cd27c1(&[0_i64, 0_i64]);
            let _ = (l.v44, l.v33);
            let _ = ((l.v44.wrapping_add(8_i64)), l.v34);
            let _ = ((l.v44.wrapping_add(16_i64)), l.v71);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((l.v44.wrapping_add(24_i64)), l.v63);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = ((l.v44.wrapping_add(32_i64)), (l.v92 as i64));
            l.v45 = ((l.v90 as i64) as i128);
            let _ = ((l.v44.wrapping_add(64_i64)), (l.v91 as i64));
            let _ = ((l.v44.wrapping_add(48_i64)), (l.v45 as i64));
            l.v46 = sub_ee5a44(&[(0_i64.wrapping_add(105_i64)), 0_i64, 0_i64, 0_i64]);
            let _ = sub_cea3ff(&[0_i64]);
            l.v47 = sub_ee5b80(&[(0_i64.wrapping_add(94_i64)), (0_i64.wrapping_add(95_i64))]);
            l.v64 = l.v48;
            let _ = sub_b56ba0(&[]);
            l.v49 = 0_i64;
            l.v50 = 0_i64;
            return Some(71);
        }
        71 => {
            l.v51 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
            return Some(if (l.v51 == 0_i64) { 71 } else { 72 });
        }
        72 => {
            l.v52 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
            return Some(if (l.v49 == 1_i64) { 73 } else { 79 });
        }
        73 => {
            return Some(if (l.v52 < 0_i64) { 74 } else { 76 });
        }
        74 => {
            return Some(32);
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v68 = sub_cd6176(&[0_i64]);
            l.v72 = l.v53;
            l.v54 = sub_cd27c1(&[0_i64, 0_i64]);
            let _ = (l.v54, 204_i64);
            let _ = ((l.v54.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v54.wrapping_add(16_i64)), 0_i64);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((l.v54.wrapping_add(24_i64)), 0_i64);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = ((l.v54.wrapping_add(32_i64)), l.v50);
            let _ = ((l.v54.wrapping_add(40_i64)), l.v51);
            let _ = ((l.v54.wrapping_add(48_i64)), 0_i64);
            let _ = ((l.v54.wrapping_add(56_i64)), l.v47);
            let _ = ((l.v54.wrapping_add(64_i64)), l.v64);
            let _ = ((l.v54.wrapping_add(72_i64)), l.v76);
            let _ = ((l.v54.wrapping_add(80_i64)), l.v78);
            let _ = ((l.v54.wrapping_add(88_i64)), l.v38);
            let _ = ((l.v54.wrapping_add(2648_i64)), 0_i64);
            let _ = ((l.v54.wrapping_add(2656_i64)), l.v43);
            let _ = ((l.v54.wrapping_add(5248_i64)), 0_i64);
            let _ = ((l.v54.wrapping_add(5272_i64)), 0_i64);
            let _ = ((l.v54.wrapping_add(5256_i64)), 0_i64);
            let _ = ((l.v54.wrapping_add(5288_i64)), l.v68);
            let _ = ((l.v54.wrapping_add(5296_i64)), l.v72);
            l.v55 = sub_15fc719(&[(0_i64.wrapping_add(62_i64)), 0_i64, 0_i64]);
            let _ = (l.v96, l.v51);
            l.v56 = (l.v50.wrapping_add(96_i64));
            return Some(if (l.v56 != 0_i64) { 77 } else { 78 });
        }
        77 => {
            let _ = ({ let _ = (0_i64.wrapping_add((((((l.v50.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
            return Some(78);
        }
        78 => {
            let _ = sub_19d2520(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
            return Some(87);
        }
        79 => {
            return Some(if (l.v52 < 0_i64) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xd565ed | source=crates/kr-services/src/progression.rs:95 | blocks=80..91
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_d565ed_part2(l: &mut LocalsD565ED, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd27c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfe21d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(32);
        }
        81 => {
            return Some(82);
        }
        82 => {
            l.v69 = sub_cd279b(&[0_i64]);
            l.v73 = l.v57;
            l.v54 = sub_cd27c1(&[0_i64, 0_i64]);
            let _ = (l.v54, 204_i64);
            let _ = ((l.v54.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v54.wrapping_add(16_i64)), 0_i64);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((l.v54.wrapping_add(24_i64)), 0_i64);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = ((l.v54.wrapping_add(32_i64)), l.v50);
            let _ = ((l.v54.wrapping_add(40_i64)), l.v51);
            let _ = ((l.v54.wrapping_add(48_i64)), 0_i64);
            let _ = ((l.v54.wrapping_add(56_i64)), l.v47);
            let _ = ((l.v54.wrapping_add(64_i64)), l.v64);
            let _ = ((l.v54.wrapping_add(72_i64)), l.v76);
            let _ = ((l.v54.wrapping_add(80_i64)), l.v78);
            let _ = ((l.v54.wrapping_add(88_i64)), l.v38);
            let _ = ((l.v54.wrapping_add(2648_i64)), 0_i64);
            let _ = ((l.v54.wrapping_add(2656_i64)), l.v43);
            let _ = ((l.v54.wrapping_add(5248_i64)), 0_i64);
            let _ = ((l.v54.wrapping_add(5272_i64)), 0_i64);
            let _ = ((l.v54.wrapping_add(5256_i64)), 0_i64);
            let _ = ((l.v54.wrapping_add(5288_i64)), l.v69);
            let _ = ((l.v54.wrapping_add(5296_i64)), l.v73);
            l.v58 = sub_15fc719(&[(0_i64.wrapping_add(39_i64)), 0_i64, 0_i64]);
            let _ = (l.v96, l.v51);
            l.v59 = (l.v50.wrapping_add(64_i64));
            return Some(if (l.v59 != 0_i64) { 83 } else { 84 });
        }
        83 => {
            let _ = ({ let _ = (0_i64.wrapping_add((((((l.v50.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
            return Some(84);
        }
        84 => {
            return Some(if (l.v58 != 0_i64) { 85 } else { 86 });
        }
        85 => {
            let _ = sub_19d4920(&[0_i64, 0_i64]);
            return Some(86);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(if (_InterlockedCompareExchange64(&[l.v54, 132_i64, 204_i64]) != 204_i64) { 88 } else { 89 });
        }
        88 => {
            // field: EntrypointRequest::payload_arg (u64 @ +32) | (*(void (__fastcall **)(__int64))(*(_QWORD *)(v54 + 16) + 32LL))(a1: v54);
            return Some(89);
        }
        89 => {
            l._ret = sub_cfe21d(&[0_i64]);
            return None;
        }
        90 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xd565ed | size=2977B | source=crates/kr-services/src/progression.rs:95
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d565ed(mut a1: i64, mut a2: i64) -> i64 {
    let mut l = LocalsD565ED {
        a1,
        a2,
        i: 0_i64,
        j: 0_i64,
        k: 0_i64,
        result: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i128,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0.0_f64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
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
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i128,
        v85: 0_i128,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_i128,
        v91: 0_i128,
        v92: 0_i128,
        v93: 0_i128,
        v94: 0_i64,
        v95: 0_i128,
        v96: 0_i64,
        v97: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_d565ed_part0(&mut l, _pc),
            1 => sub_d565ed_part1(&mut l, _pc),
            2 => sub_d565ed_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0xefa49f | size=119B | source=crates/kr-services/src/progression.rs:137
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_efa49f(mut a1: i64, mut a2: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_cf6d5f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee893f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef229e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efa489 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v3 = (a1.wrapping_add(1_i64));
    let _ = ((v10.wrapping_add(0_i64)), a1);
    let _ = ((v10.wrapping_add(1_i64)), v3);
    let _ = (((v10.wrapping_add(0_i64)).wrapping_add(16_i64)), 1_i64);
    let _ = ((v11.wrapping_add(0_i64)), 513_i64);
    let _ = sub_ef229e(&[0_i64, 0_i64]);
    v4 = sub_cf6d5f(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
    v6 = v5;
    v7 = v4;
    v8 = (v4.wrapping_add(1_i64));
    let _ = (v4, 0_i64);
    if (v7 != 0_i64) {
        let _ = sub_ee893f(&[0_i64, 0_i64, 0_i64]);
    }
    // ++*v6;
    return sub_efa489(&[0_i64, 0_i64]);
    0_i64
}

// evidence=ida-playable | addr=0xefa249 | size=95B | source=crates/kr-services/src/progression.rs:147
// attributed_module=kr_services::progression | attr_crate=kr-services | attr_source=crates/kr-services/src/progression.rs:147 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_efa249(mut a1: i64, mut a2: i64) -> i64 {
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_cf6d5f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee893f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efa233 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efa2a8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    if ((a1.wrapping_add(16_i64)) == 0_i64) {
        let _ = sub_efa2a8(&[0_i64, (0_i64.wrapping_add(2_i64))]);
        v4 = sub_cf6d5f(&[((0_i64.wrapping_add(1_i64)).wrapping_add(16_i64)), 0_i64]);
        v6 = v5;
        v7 = v4;
        v8 = (v4.wrapping_add(1_i64));
        let _ = (v4, 0_i64);
        if (v7 != 0_i64) {
            let _ = sub_ee893f(&[0_i64, 0_i64, 0_i64]);
        }
        // ++*v6;
    }
    return sub_efa233(&[a1]);
    0_i64
}

// evidence=ida-playable | addr=0xef3ec2 | size=1452B | source=crates/kr-services/src/progression.rs:175
// attributed_module=kr_services::progression | attr_crate=kr-services | attr_source=crates/kr-services/src/progression.rs:175 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_ef3ec2(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i8) -> i64 {
    let mut i: i64 = 0_i64;
    let mut j: i64 = 0_i64;
    let mut result: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i64 = 0_i64;
    let mut v44: i64 = 0_i64;
    let mut v45: i64 = 0_i64;
    let mut v46: i64 = 0_i64;
    let mut v47: i64 = 0_i64;
    let mut v48: i128 = 0_i128;
    let mut v49: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v50: i64 = 0_i64;
    let mut v52: i64 = 0_i64;
    let mut v53: i128 = 0_i128;
    let mut v54: i128 = 0_i128;
    let mut v55: i64 = 0_i64;
    let mut v56: i128 = 0_i128;
    let mut v57: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a47303 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9142 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b51 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee675e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee893f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef3e13 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef446e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef47dd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef7977 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // core::panic::Location *v51;
                v5 = a4;
                v7 = a1;
                let _ = ((v52.wrapping_add(0_i64)), a3);
                let _ = ((v52.wrapping_add(1_i64)), 0_i64);
                v8 = a2;
                _pc = if (a2 != -1_i64) { 1 } else { 52 };
            }
            1 => {
                _pc = if ((a2.wrapping_add(2_i64)) != 0_i64) { 2 } else { 51 };
            }
            2 => {
                let _ = qmemcpy(&[(v57.wrapping_add(1_i64)), (a2.wrapping_add(1_i64)), 96_i64]);
                let _ = ((v57.wrapping_add(0_i64)), v8);
                _pc = if (((v57.wrapping_add(12_i64)) & 256_i64) == 0_i64) { 3 } else { 5 };
            }
            3 => {
                let _ = sub_ef446e(&[a1, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                return v35;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                i = 0_i64;
                _pc = 6;
            }
            6 => {
                _pc = if ((48_i64.wrapping_mul((v57.wrapping_add(5_i64)))) != i) { 7 } else { 17 };
            }
            7 => {
                _pc = if (((v57.wrapping_add(4_i64)).wrapping_add(i)) != 2_i64) { 9 } else { 16 };
            }
            8 => {
                i = (i as i64).wrapping_add(48_i64);
                _pc = 6;
            }
            9 => {
                _pc = if (0_i64 != 0_i64) { 10 } else { 11 };
            }
            10 => {
                let _ = ((v48 as i64), 0_i64);
                let _ = (((v48 as i64).wrapping_add(1_i64)), 24_i64);
                v49 = 0_i64;
                v50 = 24_i64;
                let _ = (0_i64, 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                _pc = 11;
            }
            11 => {
                let _ = sub_ef47dd(&[0_i64, 0_i64]);
                result = sub_ef3e13(&[0_i64]);
                _pc = if (a3 != 0_i64) { 12 } else { 14 };
            }
            12 => {
                return sub_ee675e(&[0_i64]);
            }
            13 => {
                _pc = 14;
            }
            14 => {
                return result;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                _pc = 6;
            }
            17 => {
                let _ = ((v53 as i64), (v57.wrapping_add(4_i64)));
                let _ = (((v53 as i64).wrapping_add(1_i64)), ((v57.wrapping_add(4_i64)).wrapping_add((48_i64.wrapping_mul((v57.wrapping_add(5_i64)))))));
                let _ = sub_ef7977(&[0_i64]);
                _pc = if ((v54 as i64) == -1_i64) { 18 } else { 19 };
            }
            18 => {
                v44 = 8_i64;
                v16 = 0_i64;
                v43 = 0_i64;
                _pc = 29;
            }
            19 => {
                v38 = v5;
                v41 = v7;
                v13 = sub_ea9142(&[0_i64, 0_i64, 0_i64]);
                v15 = v14;
                let _ = (v14, (v54 as i64));
                let _ = ((v14.wrapping_add(16_i64)), v55);
                v45 = v13;
                v46 = v14;
                v47 = 1_i64;
                v56 = ((v53 as i64) as i128);
                v16 = 1_i64;
                j = 0_i64;
                _pc = 20;
            }
            20 => {
                _pc = if true { 21 } else { 28 };
            }
            21 => {
                let _ = sub_ef7977(&[0_i64]);
                _pc = if ((v48 as i64) == -1_i64) { 23 } else { 25 };
            }
            22 => {
                j = (j as i64).wrapping_add(24_i64);
                _pc = 20;
            }
            23 => {
                _pc = 28;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                _pc = if (v16 == v45) { 26 } else { 27 };
            }
            26 => {
                let _ = sub_1a47303(&[0_i64, 0_i64]);
                v15 = v46;
                _pc = 27;
            }
            27 => {
                let _ = ((j.wrapping_add((v15.wrapping_add(40_i64)))), v49);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((j.wrapping_add((v15.wrapping_add(24_i64)))), (v48 as i64));
                v47 = 0_i64;
                _pc = 20;
            }
            28 => {
                v43 = v45;
                v44 = v46;
                v7 = v41;
                v5 = v38;
                _pc = 29;
            }
            29 => {
                v18 = (v7.wrapping_add(117_i64));
                let _ = ((v7.wrapping_add(117_i64)), (v18.wrapping_add(1_i64)));
                v19 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = qmemcpy(&[v19, v57, 104_i64]);
                let _ = ((v19.wrapping_add(104_i64)), a3);
                let _ = ((v19.wrapping_add(112_i64)), 0_i64);
                let _ = ((v19.wrapping_add(120_i64)), v5);
                let _ = ((v19.wrapping_add(128_i64)), 0_i64);
                let _ = ((v19.wrapping_add(136_i64)), (a5 as i64));
                v20 = sub_ee5a44(&[(0_i64.wrapping_add(105_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_ee5b51(&[0_i64, 0_i64]);
                v22 = sub_ee5b80(&[(0_i64.wrapping_add(94_i64)), (0_i64.wrapping_add(95_i64))]);
                v42 = v23;
                let _ = sub_b56ba0(&[]);
                v24 = 0_i64;
                v25 = 0_i64;
                _pc = 30;
            }
            30 => {
                v26 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v26 == 0_i64) { 30 } else { 31 };
            }
            31 => {
                v27 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v24 == 1_i64) { 32 } else { 42 };
            }
            32 => {
                _pc = if (v27 >= 0_i64) { 33 } else { 41 };
            }
            33 => {
                v39 = sub_cd6176(&[0_i64]);
                v36 = v28;
                v29 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v29, 204_i64);
                let _ = ((v29.wrapping_add(8_i64)), 0_i64);
                let _ = ((v29.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v29.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v29.wrapping_add(32_i64)), v25);
                let _ = ((v29.wrapping_add(40_i64)), v26);
                let _ = ((v29.wrapping_add(48_i64)), 0_i64);
                let _ = ((v29.wrapping_add(56_i64)), v22);
                let _ = ((v29.wrapping_add(64_i64)), v42);
                let _ = ((v29.wrapping_add(72_i64)), v43);
                let _ = ((v29.wrapping_add(80_i64)), v44);
                let _ = ((v29.wrapping_add(88_i64)), v16);
                let _ = ((v29.wrapping_add(184_i64)), 0_i64);
                let _ = ((v29.wrapping_add(192_i64)), v18);
                let _ = ((v29.wrapping_add(320_i64)), 0_i64);
                let _ = ((v29.wrapping_add(344_i64)), 0_i64);
                let _ = ((v29.wrapping_add(328_i64)), 0_i64);
                let _ = ((v29.wrapping_add(360_i64)), v39);
                let _ = ((v29.wrapping_add(368_i64)), v36);
                v30 = sub_15fc719(&[(0_i64.wrapping_add(62_i64)), 0_i64, 0_i64]);
                let _ = ((v48 as i64), v26);
                v31 = (v25.wrapping_add(96_i64));
                _pc = if (v31 != 0_i64) { 34 } else { 35 };
            }
            34 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v25.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 35;
            }
            35 => {
                let _ = sub_19d2520(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
                _pc = 36;
            }
            36 => {
                result = _InterlockedCompareExchange64(&[v29, 132_i64, 204_i64]);
                _pc = if (result != 204_i64) { 37 } else { 39 };
            }
            37 => {
                return 0_i64;
            }
            38 => {
                _pc = 39;
            }
            39 => {
                return result;
            }
            40 => {
                _pc = 41;
            }
            41 => {
                _pc = 50;
            }
            42 => {
                _pc = if (v27 >= 0_i64) { 43 } else { 49 };
            }
            43 => {
                v40 = sub_cd279b(&[0_i64]);
                v37 = v32;
                v29 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v29, 204_i64);
                let _ = ((v29.wrapping_add(8_i64)), 0_i64);
                let _ = ((v29.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v29.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v29.wrapping_add(32_i64)), v25);
                let _ = ((v29.wrapping_add(40_i64)), v26);
                let _ = ((v29.wrapping_add(48_i64)), 0_i64);
                let _ = ((v29.wrapping_add(56_i64)), v22);
                let _ = ((v29.wrapping_add(64_i64)), v42);
                let _ = ((v29.wrapping_add(72_i64)), v43);
                let _ = ((v29.wrapping_add(80_i64)), v44);
                let _ = ((v29.wrapping_add(88_i64)), v16);
                let _ = ((v29.wrapping_add(184_i64)), 0_i64);
                let _ = ((v29.wrapping_add(192_i64)), v18);
                let _ = ((v29.wrapping_add(320_i64)), 0_i64);
                let _ = ((v29.wrapping_add(344_i64)), 0_i64);
                let _ = ((v29.wrapping_add(328_i64)), 0_i64);
                let _ = ((v29.wrapping_add(360_i64)), v40);
                let _ = ((v29.wrapping_add(368_i64)), v37);
                v33 = sub_15fc719(&[(0_i64.wrapping_add(39_i64)), 0_i64, 0_i64]);
                let _ = ((v48 as i64), v26);
                v34 = (v25.wrapping_add(64_i64));
                _pc = if (v34 != 0_i64) { 44 } else { 45 };
            }
            44 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v25.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 45;
            }
            45 => {
                _pc = if (v33 != 0_i64) { 46 } else { 47 };
            }
            46 => {
                let _ = sub_19d4920(&[0_i64, 0_i64]);
                _pc = 47;
            }
            47 => {
                _pc = 36;
            }
            48 => {
                _pc = 49;
            }
            49 => {
                _pc = 50;
            }
            50 => {
                let _ = BUG(&[]);
                _pc = 51;
            }
            51 => {
                let _ = sub_ef3e13(&[0_i64]);
                _pc = 52;
            }
            52 => {
                _pc = if (a3 != 0_i64) { 53 } else { 54 };
            }
            53 => {
                let _ = sub_ee893f(&[0_i64, 0_i64, 0_i64]);
                _pc = 54;
            }
            54 => {
                return sub_ef47dd(&[0_i64, 0_i64]);
            }
            55 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xef79d6 | size=1174B | source=crates/kr-services/src/progression.rs:226
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_ef79d6(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i128 = 0_i128;
    let mut v13: i128 = 0_i128;
    let mut v14: i64 = 0_i64;
    let mut v15: u8 = 0_u8;
    let mut v16: i128 = 0_i128;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i128 = 0_i128;
    let mut v22: i128 = 0_i128;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i128 = 0_i128;
    let mut v27: i128 = 0_i128;
    let mut v28: i128 = 0_i128;
    let mut v29: i128 = 0_i128;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i8 = 0_i8;
    let mut v7: i128 = 0_i128;
    let mut v8: i128 = 0_i128;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cecc96 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5215 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9a73 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb9683 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ed7446 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b51 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee675e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee893f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee8961 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eeeb1d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eef81c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef0763 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef6293 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef7e6c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8a5c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8dbb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8dd2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // __m256i v23;
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ({ let _ = 0_i64; 0_i64 });
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v32]), 0_i64])]) != 65535_i64) { 1 } else { 3 };
            }
            1 => {
                let _ = sub_cfd355(&[0_i64]);
                let _ = sub_ef8dd2(&[a1]);
                return;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v7 = (a1 as i128);
                v8 = ((a1.wrapping_add(1_i64)) as i128);
                v9 = ((a1.wrapping_add(2_i64)) as i128);
                let _ = ((0_i64.wrapping_add(2_i64)), (a1.wrapping_add(3_i64)));
                let _ = (0_i64, (v9 as i64));
                v22 = ((v8 as i64) as i128);
                v21 = ((v7 as i64) as i128);
                v10 = (a3.wrapping_add(1_i64));
                _pc = if (a3 == -1_i64) { 4 } else { 10 };
            }
            4 => {
                v13 = (v10 as i128);
                let _ = ((v31.wrapping_add(2_i64)), (a3.wrapping_add(3_i64)));
                let _ = (v31, (v13 as i64));
                _pc = if (0_i64 != 0_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = ((v30.wrapping_add(0_i64)), v31);
                let _ = ((v30.wrapping_add(1_i64)), 0_i64);
                let _ = (v32, 0_i64);
                let _ = ((v32.wrapping_add(8_i64)), 24_i64);
                let _ = ((v32.wrapping_add(16_i64)), 0_i64);
                let _ = ((v32.wrapping_add(24_i64)), 24_i64);
                let _ = ((v32.wrapping_add(32_i64)), 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                _pc = 6;
            }
            6 => {
                let _ = sub_ef8dbb(&[0_i64, ({ let _ = (0_i64, [((v22 as i64).wrapping_add(1_i64))]); 0_i64 }), (0_i64.wrapping_add(0_i64))]);
                let _ = sub_cd545e(&[0_i64]);
                let _ = sub_3f795d(&[0_i64, ({ let _ = (0_i64, [((v21 as i64).wrapping_add(1_i64))]); 0_i64 })]);
                _pc = if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 7 } else { 8 };
            }
            7 => {
                let _ = sub_ee675e(&[(0_i64.wrapping_add(1_i64))]);
                _pc = 8;
            }
            8 => {
                _pc = 37;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                v25 = a3;
                v11 = (v10 as i128);
                v27 = ((a3.wrapping_add(3_i64)) as i128);
                v26 = ((v11 as i64) as i128);
                v12 = ((a3.wrapping_add(5_i64)) as i128);
                v29 = ((a3.wrapping_add(7_i64)) as i128);
                v28 = ((v12 as i64) as i128);
                _pc = if ((a2.wrapping_add(3936_i64)) == 5_i64) { 11 } else { 17 };
            }
            11 => {
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                _pc = if ((v27 as i64) == -1_i64) { 12 } else { 13 };
            }
            12 => {
                let _ = ((v32.wrapping_add(0_i64)), 0_i64);
                _pc = 16;
            }
            13 => {
                let _ = sub_eb9683(&[0_i64, ({ let _ = (0_i64, [((v27 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64]);
                _pc = if ((v32.wrapping_add(0_i64)) == 255_i64) { 14 } else { 15 };
            }
            14 => {
                let _ = ((v31.wrapping_add(0_i64)), (v32.wrapping_add(8_i64)));
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 15;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                let _ = qmemcpy(&[v31, v32, 32_i64]);
                let _ = sub_eadb57(&[0_i64, (0_i64.wrapping_add(3944_i64)), 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                _pc = 17;
            }
            17 => {
                let _ = (v32, -9223372036854775808_i64);
                let _ = sub_eef81c(&[0_i64, 0_i64]);
                let _ = sub_ef7e6c(&[0_i64, 0_i64, ({ let _ = (0_i64, [((v26 as i64).wrapping_add(1_i64))]); 0_i64 })]);
                v24 = (v26 as i64);
                let _ = sub_ef8a5c(&[0_i64, 0_i64, ({ let _ = (0_i64, [((v26 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64, 0_i64]);
                let _ = sub_ef6293(&[0_i64, a2]);
                _pc = if (v32 == -1_i64) { 18 } else { 19 };
            }
            18 => {
                v14 = 0_i64;
                _pc = 20;
            }
            19 => {
                v14 = (v32.wrapping_add(8_i64));
                _pc = 20;
            }
            20 => {
                v15 = (sub_cecc96(&[0_i64, (0_i64.wrapping_add(16_i64)), 0_i64, 0_i64]) as u8);
                let _ = sub_ea9a73(&[0_i64]);
                _pc = if (sub_cf5215(&[({ let _ = (0_i64, [((v21 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]) != 0_i64) { 21 } else { 25 };
            }
            21 => {
                _pc = if ((v15 as i64) != 0_i64) { 22 } else { 24 };
            }
            22 => {
                _pc = 27;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                _pc = 32;
            }
            25 => {
                _pc = if ((sub_cf5215(&[({ let _ = (0_i64, [((v21 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]) & (v15 as i64)) != 0_i64) { 26 } else { 31 };
            }
            26 => {
                _pc = 27;
            }
            27 => {
                _pc = if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 28 } else { 29 };
            }
            28 => {
                let _ = sub_ee893f(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), 0_i64]);
                _pc = 29;
            }
            29 => {
                let _ = sub_ef8dbb(&[0_i64, ({ let _ = (0_i64, [((v22 as i64).wrapping_add(1_i64))]); 0_i64 }), (0_i64.wrapping_add(0_i64))]);
                let _ = sub_ed7446(&[0_i64]);
                v16 = ((v21 as i64) as i128);
                _pc = 36;
            }
            30 => {
                _pc = 31;
            }
            31 => {
                _pc = 32;
            }
            32 => {
                _pc = if (((sub_cf5215(&[({ let _ = (0_i64, [((v21 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]) != 0_i64) && (sub_eeeb1d(&[0_i64]) == ((2.0_f64).to_bits() as i64))) || ((0_i64.wrapping_add(24_i64)) != 0_i64)) { 33 } else { 35 };
            }
            33 => {
                _pc = 27;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                let _ = sub_ef0763(&[(0_i64.wrapping_add(1_i64)), 0_i64, ({ let _ = (0_i64, [((v26 as i64).wrapping_add(1_i64))]); 0_i64 })]);
                let _ = ((((((v31.wrapping_add(0_i64)) as u64) >> 16) as u8) as i64), 0_i64);
                let _ = ((((v31.wrapping_add(0_i64)) as u16) as i64), 2564_i64);
                v17 = (a2.wrapping_add(936_i64));
                let _ = ((a2.wrapping_add(936_i64)), (v17.wrapping_add(1_i64)));
                v18 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v18, (0_i64.wrapping_add(1_i64)));
                v19 = sub_ee5a44(&[(0_i64.wrapping_add(888_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_ee5b51(&[0_i64, 0_i64]);
                v33 = v17;
                let _ = qmemcpy(&[v32, v31, 0_i64]);
                v34 = (1_i64 as i8);
                let _ = sub_ee8961(&[(0_i64.wrapping_add(808_i64))]);
                let _ = sub_ef8dbb(&[0_i64, ({ let _ = (0_i64, [((v22 as i64).wrapping_add(1_i64))]); 0_i64 }), (0_i64.wrapping_add(0_i64))]);
                let _ = sub_ed7446(&[0_i64]);
                v16 = ((v21 as i64) as i128);
                _pc = 36;
            }
            36 => {
                let _ = sub_3f795d(&[0_i64, ({ let _ = (0_i64, [((v16 as i64).wrapping_add(1_i64))]); 0_i64 })]);
                _pc = 37;
            }
            37 => {
                let _ = free(&[0_i64]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xef3ce0 | size=259B | source=crates/kr-services/src/progression.rs:260
// attributed_module=kr_services::progression | attr_crate=kr-services | attr_source=crates/kr-services/src/progression.rs:260 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_ef3ce0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: u8) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16cbb7 = |_a: &[i64]| -> i64 { panic!("slice index out of bounds") };
    #[allow(non_snake_case)] let sub_d18677 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee893f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef3de3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v8 = (a2.wrapping_add(16_i64));
    if (v8 != 0_i64) {
        v10 = (a2.wrapping_add(8_i64));
        v11 = v10;
        let _ = qmemcpy(&[v16, (v10.wrapping_add(1_i64)), 0_i64]);
        let _ = memmove(&[0_i64, (0_i64.wrapping_add(13_i64)), ((0_i64.wrapping_mul(v8)).wrapping_sub(104_i64))]);
        v12 = (v8.wrapping_sub(1_i64));
        let _ = ((a2.wrapping_add(16_i64)), v12);
        if (v11 == -1_i64) {
            let _ = sub_16cbb7(&[0_i64, 0_i64, 0_i64]);
        }
        let _ = ((v17.wrapping_add(0_i64)), v11);
        let _ = qmemcpy(&[(v17.wrapping_add(1_i64)), v16, 96_i64]);
        v13 = sub_ea9107(&[0_i64, 0_i64]);
        let _ = (v13, a2);
        let _ = ((v13.wrapping_add(16_i64)), (a2.wrapping_add(16_i64)));
        // field: EntrypointRequest::payload_tag (u8 @ +24)
        let _ = ((v13.wrapping_add(24_i64)), a3);
        // field: EntrypointRequest::payload_arg (u64 @ +32)
        let _ = ((v13.wrapping_add(32_i64)), a4);
        let _ = ((v13.wrapping_add(40_i64)), (a5 as i64));
        return sub_ef3de3(&[a1, 0_i64, 0_i64, 0_i64]);
    } else {
        let _ = sub_ee893f(&[0_i64, 0_i64, 0_i64]);
        return sub_d18677(&[0_i64]);
    }
    0_i64
}
