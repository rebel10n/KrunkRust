// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-services/src/spin_wheels.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED TYPES BEGIN (from _meta/rust-types.json) ---
use kr_platform::abi::Unresolved;

/// Recovered `PoolWeight` (`kr-services::spin_wheels`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xb09c80
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 3 serde fields from 0xb09c80
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct PoolWeight {
    pub weight: Unresolved, // serde field name recovered; type unknown
    pub r#type: Unresolved, // serde field name recovered; type unknown
    pub feature: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `SpinResult` (`kr-services::spin_wheels`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xce53b3
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 6 serde fields from 0xce53b3
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct SpinResult {
    pub heroicSpinsTriggered: Unresolved, // serde field name recovered; type unknown
    pub goldenSpinCount: Unresolved, // serde field name recovered; type unknown
    pub rewards: Unresolved, // serde field name recovered; type unknown
    pub rand: Unresolved, // serde field name recovered; type unknown
    pub poolWeight: Unresolved, // serde field name recovered; type unknown
    pub poolId: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `SpinResultReward` (`kr-services::spin_wheels`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xce53b3
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 6 serde fields from 0xce53b3
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct SpinResultReward {
    pub heroicSpinsTriggered: Unresolved, // serde field name recovered; type unknown
    pub goldenSpinCount: Unresolved, // serde field name recovered; type unknown
    pub rewards: Unresolved, // serde field name recovered; type unknown
    pub rand: Unresolved, // serde field name recovered; type unknown
    pub poolWeight: Unresolved, // serde field name recovered; type unknown
    pub poolId: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `SpinWheelDetails` (`kr-services::spin_wheels`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xebf32e
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 18 serde fields from 0xebf32e
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct SpinWheelDetails {
    pub _id: Unresolved, // serde field name recovered; type unknown
    pub price: Unresolved, // serde field name recovered; type unknown
    pub rewards: Unresolved, // serde field name recovered; type unknown
    pub poolName: Unresolved, // serde field name recovered; type unknown
    pub textColor: Unresolved, // serde field name recovered; type unknown
    pub guaranteedIfSpinCountIs: Unresolved, // serde field name recovered; type unknown
    pub nameKey: Unresolved, // serde field name recovered; type unknown
    pub hideInShop: Option<bool>, // serde field recovered from IDA visit_map
    pub buttonColor: Unresolved, // serde field name recovered; type unknown
    pub lastSpinTime: Unresolved, // serde field name recovered; type unknown
    pub timeBetweenSpins: Unresolved, // serde field name recovered; type unknown
    pub requiresRewardedAd: Option<bool>, // serde field recovered from IDA visit_map
    pub maxAccumulatedSpins: Unresolved, // serde field name recovered; type unknown
    pub heroicSpinTriggerChance: Unresolved, // serde field name recovered; type unknown
    pub currency: Unresolved, // serde field name recovered; type unknown
    pub amount: Unresolved, // serde field name recovered; type unknown
    pub items: Unresolved, // serde field name recovered; type unknown
    pub r#type: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `SpinWheelDetailsReward` (`kr-services::spin_wheels`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xebf32e
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 18 serde fields from 0xebf32e
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct SpinWheelDetailsReward {
    pub _id: Unresolved, // serde field name recovered; type unknown
    pub price: Unresolved, // serde field name recovered; type unknown
    pub rewards: Unresolved, // serde field name recovered; type unknown
    pub poolName: Unresolved, // serde field name recovered; type unknown
    pub textColor: Unresolved, // serde field name recovered; type unknown
    pub guaranteedIfSpinCountIs: Unresolved, // serde field name recovered; type unknown
    pub nameKey: Unresolved, // serde field name recovered; type unknown
    pub hideInShop: Option<bool>, // serde field recovered from IDA visit_map
    pub buttonColor: Unresolved, // serde field name recovered; type unknown
    pub lastSpinTime: Unresolved, // serde field name recovered; type unknown
    pub timeBetweenSpins: Unresolved, // serde field name recovered; type unknown
    pub requiresRewardedAd: Option<bool>, // serde field recovered from IDA visit_map
    pub maxAccumulatedSpins: Unresolved, // serde field name recovered; type unknown
    pub heroicSpinTriggerChance: Unresolved, // serde field name recovered; type unknown
    pub currency: Unresolved, // serde field name recovered; type unknown
    pub amount: Unresolved, // serde field name recovered; type unknown
    pub items: Unresolved, // serde field name recovered; type unknown
    pub r#type: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `SpinWheelListItem` (`kr-services::spin_wheels`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xb127f0
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 1 serde fields from 0xb127f0
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct SpinWheelListItem {
    pub r#type: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `SpinWheels` (`kr-services::spin_wheels`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct SpinWheels {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `WheelPrice` (`kr-services::spin_wheels`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xb14410
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 1 serde fields from 0xb14410
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct WheelPrice {
    pub amount: Unresolved, // serde field name recovered; type unknown
}

// --- GENERATED TYPES END ---

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xd0d1b2 | size=412B | source=crates/kr-services/src/spin_wheels.rs:222
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d0d1b2(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cff6a9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0cccf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0d114 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0d191 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eef81c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // __m256i v9;
    // core::panic::Location *v14;
    v6 = a1;
    v7 = (a1.wrapping_add(1_i64));
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = 0_i64; 0_i64 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[(v11 as i64)]), 0_i64])]) == 65535_i64) {
        if (a3 == -1_i64) {
            v8 = (a3.wrapping_add(16_i64));
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((0_i64.wrapping_add(3_i64)), (a3.wrapping_add(24_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), (a3.wrapping_add(8_i64)));
            let _ = sub_d0cccf(&[0_i64, 0_i64, (0_i64.wrapping_add(3_i64))]);
            let _ = sub_cff6a9(&[(0_i64.wrapping_add(23_i64))]);
            let _ = (((a2.wrapping_add(24_i64)).wrapping_add(0_i64)), v12);
            let _ = ((a2.wrapping_add(23_i64)), _mm_loadu_si128(&[(v11 as i64)]));
            let _ = (((v11 as i64).wrapping_add(0_i64)), -9223372036854775798_i64);
            let _ = sub_eef81c(&[0_i64, 0_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), a2);
            let _ = sub_d0d114(&[0_i64, 0_i64, (0_i64.wrapping_add(1_i64))]);
        } else {
            let _ = ((0_i64.wrapping_add(2_i64)), (a3.wrapping_add(16_i64)));
            let _ = (0_i64, _mm_loadu_si128(&[a3]));
            if (0_i64 != 0_i64) {
                let _ = ((v10.wrapping_add(0_i64)), 0_i64);
                let _ = ((v10.wrapping_add(1_i64)), 0_i64);
                let _ = (((v11 as i64).wrapping_add(0_i64)), 0_i64);
                let _ = (((v11 as i64).wrapping_add(1_i64)), 24_i64);
                v12 = 0_i64;
                v13 = 24_i64;
                let _ = (0_i64, 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
            }
            let _ = (((v11 as i64).wrapping_add(0_i64)), a2);
            let _ = (((v11 as i64).wrapping_add(1_i64)), -1_i64);
            let _ = sub_d0d114(&[0_i64, 0_i64, (0_i64.wrapping_add(1_i64))]);
            let _ = sub_cd545e(&[0_i64]);
        }
        let _ = free(&[0_i64]);
    } else {
        let _ = sub_cfd355(&[0_i64]);
        let _ = sub_d0d191(&[0_i64, 0_i64]);
    }
}

// evidence=ida-playable | addr=0xd0d391 | size=398B | source=crates/kr-services/src/spin_wheels.rs:222
// attributed_module=kr_services::spin_wheels | attr_crate=kr-services | attr_source=crates/kr-services/src/spin_wheels.rs:222 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d0d391(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i128 = 0_i128;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cff6a9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0032d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0cccf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0d34e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eef81c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // __m256i v8;
    // core::panic::Location *v13;
    v6 = a1;
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = 0_i64; 0_i64 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[(v10 as i64)]), 0_i64])]) == 65535_i64) {
        if (a3 == -1_i64) {
            v7 = (a3.wrapping_add(16_i64));
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((0_i64.wrapping_add(3_i64)), (a3.wrapping_add(24_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), (a3.wrapping_add(8_i64)));
            let _ = sub_d0cccf(&[0_i64, 0_i64, (0_i64.wrapping_add(3_i64))]);
            let _ = sub_cff6a9(&[(0_i64.wrapping_add(23_i64))]);
            let _ = (((a2.wrapping_add(24_i64)).wrapping_add(0_i64)), v11);
            let _ = ((a2.wrapping_add(23_i64)), _mm_loadu_si128(&[(v10 as i64)]));
            let _ = (((v10 as i64).wrapping_add(0_i64)), -9223372036854775798_i64);
            let _ = sub_eef81c(&[0_i64, 0_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), a2);
            let _ = sub_d0d34e(&[0_i64, (0_i64.wrapping_add(1_i64))]);
        } else {
            let _ = ((0_i64.wrapping_add(2_i64)), (a3.wrapping_add(16_i64)));
            let _ = (0_i64, _mm_loadu_si128(&[a3]));
            if (0_i64 != 0_i64) {
                let _ = ((v9.wrapping_add(0_i64)), 0_i64);
                let _ = ((v9.wrapping_add(1_i64)), 0_i64);
                let _ = (((v10 as i64).wrapping_add(0_i64)), 0_i64);
                let _ = (((v10 as i64).wrapping_add(1_i64)), 24_i64);
                v11 = 0_i64;
                v12 = 24_i64;
                let _ = (0_i64, 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
            }
            let _ = (((v10 as i64).wrapping_add(0_i64)), a2);
            let _ = (((v10 as i64).wrapping_add(1_i64)), -1_i64);
            let _ = sub_d0d34e(&[0_i64, (0_i64.wrapping_add(1_i64))]);
            let _ = sub_cd545e(&[0_i64]);
        }
        let _ = free(&[0_i64]);
    } else {
        let _ = sub_cfd355(&[0_i64]);
        let _ = sub_d0032d(&[0_i64]);
    }
}

// evidence=ida-playable | addr=0xd0d51f | size=1153B | source=crates/kr-services/src/spin_wheels.rs:256
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d0d51f(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i128 = 0_i128;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i128 = 0_i128;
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
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i128 = 0_i128;
    let mut v44: i64 = 0_i64;
    let mut v45: i64 = 0_i64;
    let mut v46: i64 = 0_i64;
    let mut v6: f64 = 0.0_f64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176ed0d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd27c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54bf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cea3ff = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0d9a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba28f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef0428 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef0d90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                let _ = sub_b68290(&[]);
                _pc = if (((a1.wrapping_add(392_i64)) == -1_i64) || ((a1.wrapping_add(352_i64)) == 0_i64)) { 1 } else { 2 };
            }
            1 => {
                v7 = (a2.wrapping_add(16_i64));
                _pc = 6;
            }
            2 => {
                v7 = (a2.wrapping_add(16_i64));
                _pc = if (((a1.wrapping_add(408_i64)) == v7) && (((v6 as i64).wrapping_sub((a1.wrapping_add(360_i64)))) <= ((300000.0_f64).to_bits() as i64))) { 3 } else { 5 };
            }
            3 => {
                let _ = sub_ef0428(&[(0_i64.wrapping_add(1_i64)), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(400_i64))]); 0_i64 })]);
                let _ = ((v42.wrapping_add(0_i64)), a1);
                let _ = sub_d0d9a0(&[0_i64, 0_i64, (0_i64.wrapping_add(1_i64))]);
                return sub_176ed0d(&[0_i64]);
            }
            4 => {
                _pc = 5;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                v41 = a2;
                v8 = (a2.wrapping_add(8_i64));
                let _ = ((v9 as i64), sub_cd54bf(&[0_i64, 0_i64]));
                v43 = ((v9 as i64) as i128);
                v44 = 0_i64;
                let _ = sub_ef0d90(&[0_i64, 0_i64]);
                v10 = v44;
                _pc = if (v7 != 0_i64) { 7 } else { 12 };
            }
            7 => {
                v38 = a3;
                v35 = v44;
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                v11 = (((v43 as i64).wrapping_add(1_i64)).wrapping_add((32_i64.wrapping_mul(v44))));
                v12 = (v7.wrapping_neg());
                v13 = (v8.wrapping_add(16_i64));
                v14 = 0_i64;
                _pc = 8;
            }
            8 => {
                let _ = sub_eba28f(&[0_i64, ({ let _ = (0_i64, [(v13.wrapping_sub(1_i64))]); 0_i64 }), 0_i64]);
                _pc = if ((((v42.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 9 } else { 10 };
            }
            9 => {
                let _ = ((v45.wrapping_add(0_i64)), (v42.wrapping_add(1_i64)));
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 10;
            }
            10 => {
                v15 = (v42 as i128);
                let _ = qmemcpy(&[v45, v42, 0_i64]);
                let _ = ((v11.wrapping_add(1_i64)), (v42.wrapping_add(2_i64)));
                let _ = (v11, (v15 as i64));
                v14 = (v14 as i64).wrapping_sub(1_i64) as i64;
                v11 = (v11 as i64).wrapping_add(2_i64);
                v13 = (v13 as i64).wrapping_add(3_i64);
                _pc = if (v12 != v14) { 8 } else { 11 };
            }
            11 => {
                v10 = (v35.wrapping_sub(v14));
                a3 = v38;
                _pc = 12;
            }
            12 => {
                let _ = (v46, (v43 as i64));
                let _ = ((v46.wrapping_add(2_i64)), v10);
                v16 = (a1.wrapping_add(936_i64));
                let _ = ((a1.wrapping_add(936_i64)), (v16.wrapping_add(1_i64)));
                v17 = sub_cd27c1(&[0_i64, 0_i64]);
                v18 = ((a3.wrapping_add(16_i64)) as i128);
                let _ = (v17, a3);
                let _ = ((v17.wrapping_add(16_i64)), (v18 as i64));
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v17.wrapping_add(32_i64)), (a3.wrapping_add(32_i64)));
                v19 = sub_ee5a44(&[(0_i64.wrapping_add(840_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_cea3ff(&[0_i64]);
                v20 = sub_ee5b80(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(752_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(760_i64))]); 0_i64 })]);
                v22 = v21;
                let _ = sub_b56ba0(&[]);
                v23 = 0_i64;
                v24 = 0_i64;
                _pc = 13;
            }
            13 => {
                v25 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v25 == 0_i64) { 13 } else { 14 };
            }
            14 => {
                v26 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v23 != 1_i64) { 15 } else { 24 };
            }
            15 => {
                _pc = if (v26 >= 0_i64) { 16 } else { 22 };
            }
            16 => {
                v40 = sub_cd279b(&[0_i64]);
                v37 = v31;
                v28 = sub_cd27c1(&[0_i64, 0_i64]);
                let _ = (v28, 204_i64);
                let _ = ((v28.wrapping_add(8_i64)), 0_i64);
                let _ = ((v28.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v28.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v28.wrapping_add(32_i64)), v24);
                let _ = ((v28.wrapping_add(40_i64)), v25);
                let _ = ((v28.wrapping_add(48_i64)), 0_i64);
                let _ = ((v28.wrapping_add(56_i64)), v20);
                let _ = ((v28.wrapping_add(64_i64)), v22);
                let _ = qmemcpy(&[(v28.wrapping_add(72_i64)), v46, 2200_i64]);
                let _ = ((v28.wrapping_add(2272_i64)), 0_i64);
                let _ = ((v28.wrapping_add(2280_i64)), v16);
                let _ = ((v28.wrapping_add(4496_i64)), 0_i64);
                let _ = ((v28.wrapping_add(4520_i64)), 0_i64);
                let _ = ((v28.wrapping_add(4504_i64)), 0_i64);
                let _ = ((v28.wrapping_add(4536_i64)), v40);
                let _ = ((v28.wrapping_add(4544_i64)), v37);
                v32 = sub_15fc719(&[(0_i64.wrapping_add(39_i64)), 0_i64, 0_i64]);
                let _ = ((v42.wrapping_add(0_i64)), v25);
                v33 = (v24.wrapping_add(64_i64));
                _pc = if (v33 != 0_i64) { 17 } else { 18 };
            }
            17 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v24.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 18;
            }
            18 => {
                a2 = v41;
                _pc = if (v32 != 0_i64) { 19 } else { 20 };
            }
            19 => {
                let _ = sub_19d4920(&[0_i64, 0_i64]);
                _pc = 20;
            }
            20 => {
                _pc = 30;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                let _ = BUG(&[]);
                _pc = 24;
            }
            24 => {
                _pc = if (v26 < 0_i64) { 25 } else { 27 };
            }
            25 => {
                _pc = 23;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                v39 = sub_cd6176(&[0_i64]);
                v36 = v27;
                v28 = sub_cd27c1(&[0_i64, 0_i64]);
                let _ = (v28, 204_i64);
                let _ = ((v28.wrapping_add(8_i64)), 0_i64);
                let _ = ((v28.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v28.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v28.wrapping_add(32_i64)), v24);
                let _ = ((v28.wrapping_add(40_i64)), v25);
                let _ = ((v28.wrapping_add(48_i64)), 0_i64);
                let _ = ((v28.wrapping_add(56_i64)), v20);
                let _ = ((v28.wrapping_add(64_i64)), v22);
                let _ = qmemcpy(&[(v28.wrapping_add(72_i64)), v46, 2200_i64]);
                let _ = ((v28.wrapping_add(2272_i64)), 0_i64);
                let _ = ((v28.wrapping_add(2280_i64)), v16);
                let _ = ((v28.wrapping_add(4496_i64)), 0_i64);
                let _ = ((v28.wrapping_add(4520_i64)), 0_i64);
                let _ = ((v28.wrapping_add(4504_i64)), 0_i64);
                let _ = ((v28.wrapping_add(4536_i64)), v39);
                let _ = ((v28.wrapping_add(4544_i64)), v36);
                v29 = sub_15fc719(&[(0_i64.wrapping_add(62_i64)), 0_i64, 0_i64]);
                let _ = ((v42.wrapping_add(0_i64)), v25);
                v30 = (v24.wrapping_add(96_i64));
                _pc = if (v30 != 0_i64) { 28 } else { 29 };
            }
            28 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v24.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 29;
            }
            29 => {
                let _ = sub_19d2520(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
                a2 = v41;
                _pc = 30;
            }
            30 => {
                _pc = if (_InterlockedCompareExchange64(&[v28, 132_i64, 204_i64]) != 204_i64) { 31 } else { 32 };
            }
            31 => {
                // field: EntrypointRequest::payload_arg (u64 @ +32) | (*(void (__fastcall **)(__int64))(*(_QWORD *)(v28 + 16) + 32LL))(a1: v28);
                _pc = 32;
            }
            32 => {
                return sub_176ed0d(&[0_i64]);
            }
            33 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xeeffcd | size=1115B | source=crates/kr-services/src/spin_wheels.rs:256
// attributed_module=kr_services::spin_wheels | attr_crate=kr-services | attr_source=crates/kr-services/src/spin_wheels.rs:256 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_eeffcd(mut a1: i64, mut a2: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i128 = 0_i128;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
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
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v4: f64 = 0.0_f64;
    let mut v40: i128 = 0_i128;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i128 = 0_i128;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9142 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb3f19 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b51 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef0428 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef04db = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef0d90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v2 = a2;
                v4 = (sub_b68290(&[a1, a2]) as f64);
                _pc = if (((a1.wrapping_add(392_i64)) == -1_i64) || ((a1.wrapping_add(352_i64)) == 0_i64)) { 1 } else { 2 };
            }
            1 => {
                v5 = (v2.wrapping_add(16_i64));
                _pc = 6;
            }
            2 => {
                v5 = (v2.wrapping_add(16_i64));
                _pc = if (((a1.wrapping_add(408_i64)) == v5) && (((v4 as i64).wrapping_sub((a1.wrapping_add(360_i64)))) <= ((300000.0_f64).to_bits() as i64))) { 3 } else { 5 };
            }
            3 => {
                let _ = sub_ef0428(&[(0_i64.wrapping_add(1_i64)), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(400_i64))]); 0_i64 })]);
                let _ = ((v39.wrapping_add(0_i64)), a1);
                let _ = sub_ef04db(&[a1, (0_i64.wrapping_add(1_i64))]);
                return sub_eb3f19(&[0_i64]);
            }
            4 => {
                _pc = 5;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                v38 = v2;
                v6 = (v2.wrapping_add(8_i64));
                let _ = ((v7 as i64), sub_ea9142(&[0_i64, 0_i64, 0_i64]));
                v40 = ((v7 as i64) as i128);
                v41 = 0_i64;
                let _ = sub_ef0d90(&[0_i64, 0_i64]);
                v8 = v41;
                _pc = if (v5 != 0_i64) { 7 } else { 12 };
            }
            7 => {
                v33 = v41;
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                v9 = (((v40 as i64).wrapping_add(1_i64)).wrapping_add((32_i64.wrapping_mul(v41))));
                v10 = (v5.wrapping_neg());
                v11 = (v6.wrapping_add(16_i64));
                v12 = 0_i64;
                _pc = 8;
            }
            8 => {
                let _ = sub_eba294(&[0_i64, ({ let _ = (0_i64, [(v11.wrapping_sub(1_i64))]); 0_i64 }), 0_i64]);
                _pc = if ((((v39.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 9 } else { 10 };
            }
            9 => {
                let _ = ((v42.wrapping_add(0_i64)), (v39.wrapping_add(1_i64)));
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 10;
            }
            10 => {
                v13 = (v39 as i128);
                let _ = qmemcpy(&[v42, v39, 0_i64]);
                let _ = ((v9.wrapping_add(1_i64)), (v39.wrapping_add(2_i64)));
                let _ = (v9, (v13 as i64));
                v12 = (v12 as i64).wrapping_sub(1_i64) as i64;
                v9 = (v9 as i64).wrapping_add(2_i64);
                v11 = (v11 as i64).wrapping_add(3_i64);
                _pc = if (v10 != v12) { 8 } else { 11 };
            }
            11 => {
                v8 = (v33.wrapping_sub(v12));
                _pc = 12;
            }
            12 => {
                let _ = (v43, (v40 as i64));
                let _ = ((v43.wrapping_add(2_i64)), v8);
                v14 = (a1.wrapping_add(936_i64));
                let _ = ((a1.wrapping_add(936_i64)), (v14.wrapping_add(1_i64)));
                v15 = sub_ea9107(&[0_i64, 0_i64]);
                v16 = sub_ee5a44(&[(0_i64.wrapping_add(840_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_ee5b51(&[0_i64, 0_i64]);
                v18 = sub_ee5b80(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(752_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(760_i64))]); 0_i64 })]);
                v20 = v19;
                let _ = sub_b56ba0(&[]);
                v21 = 0_i64;
                v22 = 0_i64;
                _pc = 13;
            }
            13 => {
                v23 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v23 == 0_i64) { 13 } else { 14 };
            }
            14 => {
                v24 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v21 != 1_i64) { 15 } else { 24 };
            }
            15 => {
                _pc = if (v24 >= 0_i64) { 16 } else { 22 };
            }
            16 => {
                v35 = sub_cd279b(&[0_i64]);
                v37 = v29;
                v26 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v26, 204_i64);
                let _ = ((v26.wrapping_add(8_i64)), 0_i64);
                let _ = ((v26.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v26.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v26.wrapping_add(32_i64)), v22);
                let _ = ((v26.wrapping_add(40_i64)), v23);
                let _ = ((v26.wrapping_add(48_i64)), 0_i64);
                let _ = ((v26.wrapping_add(56_i64)), v18);
                let _ = ((v26.wrapping_add(64_i64)), v20);
                let _ = qmemcpy(&[(v26.wrapping_add(72_i64)), v43, 2200_i64]);
                let _ = ((v26.wrapping_add(2272_i64)), 0_i64);
                let _ = ((v26.wrapping_add(2280_i64)), v14);
                let _ = ((v26.wrapping_add(4496_i64)), 0_i64);
                let _ = ((v26.wrapping_add(4520_i64)), 0_i64);
                let _ = ((v26.wrapping_add(4504_i64)), 0_i64);
                let _ = ((v26.wrapping_add(4536_i64)), v35);
                let _ = ((v26.wrapping_add(4544_i64)), v37);
                v30 = sub_15fc719(&[(0_i64.wrapping_add(39_i64)), 0_i64, 0_i64]);
                let _ = ((v39.wrapping_add(0_i64)), v23);
                v31 = (v22.wrapping_add(64_i64));
                _pc = if (v31 != 0_i64) { 17 } else { 18 };
            }
            17 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v22.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 18;
            }
            18 => {
                v2 = v38;
                _pc = if (v30 != 0_i64) { 19 } else { 20 };
            }
            19 => {
                let _ = sub_19d4920(&[0_i64, 0_i64]);
                _pc = 20;
            }
            20 => {
                _pc = 30;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                let _ = BUG(&[]);
                _pc = 24;
            }
            24 => {
                _pc = if (v24 < 0_i64) { 25 } else { 27 };
            }
            25 => {
                _pc = 23;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                v34 = sub_cd6176(&[0_i64]);
                v36 = v25;
                v26 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v26, 204_i64);
                let _ = ((v26.wrapping_add(8_i64)), 0_i64);
                let _ = ((v26.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v26.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v26.wrapping_add(32_i64)), v22);
                let _ = ((v26.wrapping_add(40_i64)), v23);
                let _ = ((v26.wrapping_add(48_i64)), 0_i64);
                let _ = ((v26.wrapping_add(56_i64)), v18);
                let _ = ((v26.wrapping_add(64_i64)), v20);
                let _ = qmemcpy(&[(v26.wrapping_add(72_i64)), v43, 2200_i64]);
                let _ = ((v26.wrapping_add(2272_i64)), 0_i64);
                let _ = ((v26.wrapping_add(2280_i64)), v14);
                let _ = ((v26.wrapping_add(4496_i64)), 0_i64);
                let _ = ((v26.wrapping_add(4520_i64)), 0_i64);
                let _ = ((v26.wrapping_add(4504_i64)), 0_i64);
                let _ = ((v26.wrapping_add(4536_i64)), v34);
                let _ = ((v26.wrapping_add(4544_i64)), v36);
                v27 = sub_15fc719(&[(0_i64.wrapping_add(62_i64)), 0_i64, 0_i64]);
                let _ = ((v39.wrapping_add(0_i64)), v23);
                v28 = (v22.wrapping_add(96_i64));
                _pc = if (v28 != 0_i64) { 28 } else { 29 };
            }
            28 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v22.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 29;
            }
            29 => {
                let _ = sub_19d2520(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
                v2 = v38;
                _pc = 30;
            }
            30 => {
                _pc = if (_InterlockedCompareExchange64(&[v26, 132_i64, 204_i64]) != 204_i64) { 31 } else { 32 };
            }
            31 => {
                // field: EntrypointRequest::payload_arg (u64 @ +32) | (*(void (__fastcall **)(__int64))(*(_QWORD *)(v26 + 16) + 32LL))(a1: v26);
                _pc = 32;
            }
            32 => {
                return sub_eb3f19(&[0_i64]);
            }
            33 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xd0de25 | size=465B | source=crates/kr-services/src/spin_wheels.rs:267
// attributed_module=kr_services::spin_wheels | attr_crate=kr-services | attr_source=crates/kr-services/src/spin_wheels.rs:267 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d0de25(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: f64 = 0.0_f64;
    let mut v11: i128 = 0_i128;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i128 = 0_i128;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cdd173 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0d9a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0dff6 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eef81c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef0428 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // core::panic::Location *v19;
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = 0_i64; 0_i64 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v17]), 0_i64])]) == 65535_i64) {
        v7 = a3;
        v12 = (a3.wrapping_add(3_i64));
        v11 = ((a3.wrapping_add(8_i64)) as i128);
        if (v7 == -1_i64) {
            let _ = sub_ef0428(&[0_i64, ({ let _ = (0_i64, [(a3.wrapping_add(2_i64))]); 0_i64 })]);
            if ((a2.wrapping_add(392_i64)) != -1_i64) {
                let _ = sub_cdd173(&[(0_i64.wrapping_add(392_i64))]);
            }
            let _ = qmemcpy(&[(a2.wrapping_add(392_i64)), v17, 24_i64]);
            v10 = (sub_b68290(&[0_i64, 0_i64]) as f64);
            let _ = ((a2.wrapping_add(352_i64)), 1_i64);
            let _ = ((a2.wrapping_add(360_i64)), (v10 as i64));
            let _ = ((v17.wrapping_add(0_i64)), -9223372036854775798_i64);
            let _ = sub_eef81c(&[0_i64, 0_i64]);
            v18 = v12;
            let _ = ((v17.wrapping_add(1_i64)), _mm_load_si128(&[(v11 as i64)]));
            let _ = ((v17.wrapping_add(0_i64)), a2);
            let _ = sub_d0d9a0(&[a1, a2, (0_i64.wrapping_add(1_i64))]);
        } else {
            v13 = v7;
            v14 = (_mm_loadu_si128(&[(a3.wrapping_add(8_i64))]) as i128);
            v15 = (a3.wrapping_add(3_i64));
            if (0_i64 != 0_i64) {
                let _ = ((v16.wrapping_add(0_i64)), v13);
                let _ = ((v16.wrapping_add(1_i64)), 0_i64);
                let _ = ((v17.wrapping_add(0_i64)), 0_i64);
                let _ = ((v17.wrapping_add(1_i64)), 24_i64);
                let _ = ((v17.wrapping_add(2_i64)), 0_i64);
                v18 = 24_i64;
                let _ = (0_i64, 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
            }
            let _ = ((v17.wrapping_add(0_i64)), a2);
            let _ = ((v17.wrapping_add(1_i64)), -1_i64);
            let _ = sub_d0d9a0(&[a1, a2, (0_i64.wrapping_add(1_i64))]);
            let _ = sub_cd545e(&[0_i64]);
        }
        let _ = free(&[0_i64]);
    } else {
        let _ = sub_cfd355(&[0_i64]);
        let _ = sub_d0dff6(&[a1]);
    }
}

// evidence=ida-playable | addr=0xef0bfa | size=406B | source=crates/kr-services/src/spin_wheels.rs:267
// attributed_module=kr_services::spin_wheels | attr_crate=kr-services | attr_source=crates/kr-services/src/spin_wheels.rs:267 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_ef0bfa(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v11: i64 = 0_i64;
    let mut v12: i128 = 0_i128;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: f64 = 0.0_f64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eef81c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef0428 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef04db = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef0530 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // __m256i v10;
    // core::panic::Location *v15;
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = 0_i64; 0_i64 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[(v12 as i64)]), 0_i64])]) == 65535_i64) {
        if (a3 == -1_i64) {
            v6 = (a3.wrapping_add(16_i64));
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((0_i64.wrapping_add(3_i64)), (a3.wrapping_add(24_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), (a3.wrapping_add(8_i64)));
            let _ = sub_ef0428(&[0_i64, 0_i64]);
            let _ = sub_ef0530(&[(0_i64.wrapping_add(392_i64))]);
            let _ = ((a2.wrapping_add(408_i64)), v13);
            let _ = ((a2.wrapping_add(392_i64)), _mm_loadu_si128(&[(v12 as i64)]));
            v9 = (sub_b68290(&[0_i64, 0_i64]) as f64);
            let _ = ((a2.wrapping_add(352_i64)), 1_i64);
            let _ = ((a2.wrapping_add(360_i64)), (v9 as i64));
            let _ = (((v12 as i64).wrapping_add(0_i64)), -9223372036854775798_i64);
            let _ = sub_eef81c(&[0_i64, 0_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), a2);
            let _ = sub_ef04db(&[0_i64, (0_i64.wrapping_add(1_i64))]);
        } else {
            let _ = ((0_i64.wrapping_add(2_i64)), (a3.wrapping_add(16_i64)));
            let _ = (0_i64, _mm_loadu_si128(&[a3]));
            if (0_i64 != 0_i64) {
                let _ = ((v11.wrapping_add(0_i64)), 0_i64);
                let _ = ((v11.wrapping_add(1_i64)), 0_i64);
                let _ = (((v12 as i64).wrapping_add(0_i64)), 0_i64);
                let _ = (((v12 as i64).wrapping_add(1_i64)), 24_i64);
                v13 = 0_i64;
                v14 = 24_i64;
                let _ = (0_i64, 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
            }
            let _ = (((v12 as i64).wrapping_add(0_i64)), a2);
            let _ = (((v12 as i64).wrapping_add(1_i64)), -1_i64);
            let _ = sub_ef04db(&[0_i64, (0_i64.wrapping_add(1_i64))]);
            let _ = sub_cd545e(&[0_i64]);
        }
        let _ = free(&[0_i64]);
    } else {
        let _ = sub_cfd355(&[0_i64]);
    }
}

// split-locals | addr=0xd8b0a3 | source=crates/kr-services/src/spin_wheels.rs:314 | blocks=63 | chunks=2
#[allow(dead_code)]
struct LocalsD8B0A3 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: u8,
    a7: f64,
    v12: i64,
    v13: i64,
    v14: u8,
    v15: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: f64,
    v26: i8,
    v27: i64,
    v28: i64,
    v29: i8,
    v30: i64,
    v31: i64,
    v32: i128,
    v33: i128,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v52: i64,
    v53: i8,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v61: f64,
    v62: i64,
    v63: i64,
    v64: i128,
    v65: i64,
    v66: i64,
    v67: i128,
    v68: i64,
    v69: i128,
    v70: i64,
    v71: i128,
    v72: i64,
    v73: i64,
    v74: i128,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i128,
    v80: i128,
    v81: i128,
    v82: i64,
    v83: f64,
    v84: i8,
    v85: i8,
    v86: i8,
    v87: i128,
    v88: i64,
    v89: i128,
    v90: i128,
    v91: i64,
    v92: i64,
    v93: i64,
}

// split-helper 1/2 | addr=0xd8b0a3 | source=crates/kr-services/src/spin_wheels.rs:314 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_d8b0a3_part0(l: &mut LocalsD8B0A3, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177cc50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30bae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3b7aa5 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6e790 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6f9e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd27c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd549c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ce8667 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cea3ff = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d8a3bb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d8e086 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba28f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eec73d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f32ac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // core::panic::Location *v50;
            return Some(if ((l.a2.wrapping_add(3968_i64)) == 1_i64) { 1 } else { 62 });
        }
        1 => {
            l.v12 = sub_d8a3bb(&[l.a1, 0_i64, 0_i64, 0_i64]);
            return Some(if (l.v12 != 0_i64) { 2 } else { 61 });
        }
        2 => {
            l.v13 = l.v12;
            l.v57 = l.a2;
            let _ = sub_d8e086(&[0_i64, 0_i64]);
            return Some(if ((((l.v92.wrapping_add(0_i64)) as u32) as i64) != 2_i64) { 3 } else { 60 });
        }
        3 => {
            let _ = qmemcpy(&[l.v93, l.v92, 328_i64]);
            return Some(if (((l.v13.wrapping_add(2754_i64)) != 0_i64) || ((l.v13.wrapping_add(2755_i64)) == 0_i64)) { 4 } else { 7 });
        }
        4 => {
            return Some(5);
        }
        5 => {
            let _ = sub_ce8667(&[0_i64]);
            return None;
        }
        6 => {
            return Some(7);
        }
        7 => {
            l.v14 = ((l.v13.wrapping_add(2753_i64)) as u8);
            let _ = ((l.v13.wrapping_add(1377_i64)), 1_i64);
            let _ = ((l.v13.wrapping_add(2756_i64)), 1_i64);
            let _ = ((l.v92.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v92.wrapping_add(2_i64)), 5_i64);
            let _ = ((l.v92.wrapping_add(0_i64)), 4453159312402939904_i64);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = sub_3b7aa5(&[(0_i64.wrapping_add(24_i64)), 0_i64]);
            let _ = sub_f32ac0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v15 = (l.a1.wrapping_add(176_i64));
            return Some(if (0_i64 == -1_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(56);
        }
        9 => {
            return Some(10);
        }
        10 => {
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = (((l.v90 as i64).wrapping_add(1_i64)), l.v15);
            l.v91 = l.a3;
            l.v17 = l.v77;
            l.v18 = l.v78;
            let _ = sub_a6e790(&[0_i64, 0_i64, 0_i64]);
            let _ = ((l.v87 as i64), 0_i64);
            l.v88 = 0_i64;
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_30bae0(&[0_i64, 0_i64, 0_i64]);
            let _ = ((l.v66.wrapping_add(0_i64)), l.v92);
            let _ = ((l.v66.wrapping_add(1_i64)), 0_i64);
            let _ = sub_cd549c(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
            l.v19 = (l.v63.wrapping_add(1_i64));
            let _ = sub_eba294(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(if ((((l.v92.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 11 } else { 13 });
        }
        11 => {
            let _ = ((l.v66.wrapping_add(0_i64)), (l.v92.wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            return Some(33);
        }
        12 => {
            return Some(13);
        }
        13 => {
            let _ = qmemcpy(&[l.v66, l.v92, 32_i64]);
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), 0_i64]);
            let _ = ((l.v92.wrapping_add(1_i64)), (l.v87 as i64));
            let _ = ((l.v92.wrapping_add(3_i64)), l.v88);
            let _ = ((((l.v92.wrapping_add(0_i64)) as u8) as i64), 5_i64);
            l.v20 = (l.v57.wrapping_add(702_i64));
            l.v21 = (l.v57.wrapping_add(703_i64));
            let _ = sub_ef8e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v85 as i64) != 0_i64) { 14 } else { 15 });
        }
        14 => {
            let _ = sub_eec73d(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v25 = ((l.v83 as i64) as f64);
            return Some(22);
        }
        15 => {
            l.v25 = ((l.v83 as i64) as f64);
            return Some(if ((l.v83 as i64) == ((1.0_f64).to_bits() as i64)) { 16 } else { 18 });
        }
        16 => {
            let _ = sub_eec73d(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(58);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(if ((l.v83 as i64) == ((10.0_f64).to_bits() as i64)) { 19 } else { 21 });
        }
        19 => {
            let _ = sub_eec73d(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(24);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(if ((l.v25 as i64) > ((1.0_f64).to_bits() as i64)) { 23 } else { 57 });
        }
        23 => {
            return Some(24);
        }
        24 => {
            let _ = sub_a6f9e0(&[0_i64]);
            return Some(if ((l.v67 as i64) != -1_i64) { 25 } else { 34 });
        }
        25 => {
            let _ = ((l.v64 as i64), 0_i64);
            l.v65 = 0_i64;
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_eba294(&[0_i64, ({ let _ = (0_i64, [((l.v69 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64]);
            return Some(if ((((l.v92.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 26 } else { 32 });
        }
        26 => {
            let _ = qmemcpy(&[l.v66, l.v92, 32_i64]);
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_eba28f(&[0_i64, ({ let _ = (0_i64, [((l.v67 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64]);
            return Some(if ((((l.v92.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 27 } else { 31 });
        }
        27 => {
            let _ = qmemcpy(&[l.v66, l.v92, 32_i64]);
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_177cc50(&[0_i64, 0_i64]);
            return Some(if ((((l.v92.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 28 } else { 30 });
        }
        28 => {
            let _ = qmemcpy(&[l.v66, l.v92, 32_i64]);
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = ((l.v92.wrapping_add(1_i64)), (l.v64 as i64));
            let _ = ((l.v92.wrapping_add(3_i64)), l.v65);
            let _ = ((((l.v92.wrapping_add(0_i64)) as u8) as i64), 5_i64);
            let _ = sub_ef8e70(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(35);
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
            let _ = ((l.v66.wrapping_add(0_i64)), (l.v92.wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            return Some(33);
        }
        33 => {
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(34);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v62 = l.v17;
            let _ = sub_30da80(&[0_i64, ({ let _ = (0_i64, [((l.v74 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64]);
            l.v61 = ((l.v83 as i64) as f64);
            l.v26 = ((l.v84 as i64) as i8);
            l.v27 = (l.v73.wrapping_add(0_i64));
            l.v52 = (l.v73.wrapping_add(1_i64));
            l.v28 = (l.v73.wrapping_add(2_i64));
            l.v54 = (l.v73.wrapping_add(3_i64));
            l.v29 = ((l.v86 as i64) as i8);
            l.v30 = (l.v57.wrapping_add(117_i64));
            let _ = ((l.v57.wrapping_add(117_i64)), (l.v30.wrapping_add(1_i64)));
            l.v31 = sub_cd27c1(&[0_i64, 0_i64]);
            let _ = (l.v31, l.v27);
            let _ = ((l.v31.wrapping_add(8_i64)), l.v52);
            let _ = ((l.v31.wrapping_add(16_i64)), l.v28);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((l.v31.wrapping_add(24_i64)), l.v54);
            let _ = ((l.v31.wrapping_add(48_i64)), l.v75);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = ((l.v31.wrapping_add(32_i64)), (l.v74 as i64));
            let _ = ((l.v31.wrapping_add(72_i64)), l.v70);
            let _ = ((l.v31.wrapping_add(56_i64)), (l.v69 as i64));
            let _ = ((l.v31.wrapping_add(112_i64)), l.v91);
            l.v32 = ((l.v89 as i64) as i128);
            let _ = ((l.v31.wrapping_add(96_i64)), (l.v90 as i64));
            let _ = ((l.v31.wrapping_add(80_i64)), (l.v32 as i64));
            l.v33 = ((l.v79 as i64) as i128);
            let _ = ((l.v31.wrapping_add(136_i64)), (l.v80 as i64));
            let _ = ((l.v31.wrapping_add(120_i64)), (l.v33 as i64));
            let _ = ((l.v31.wrapping_add(168_i64)), l.v82);
            let _ = ((l.v31.wrapping_add(152_i64)), (l.v81 as i64));
            let _ = ((l.v31.wrapping_add(192_i64)), l.v68);
            let _ = ((l.v31.wrapping_add(176_i64)), (l.v67 as i64));
            let _ = ((l.v31.wrapping_add(200_i64)), (l.v61 as i64));
            l.v53 = ((l.v26 as i64) as i8);
            let _ = ((l.v31.wrapping_add(208_i64)), (l.v26 as i64));
            let _ = ((l.v31.wrapping_add(209_i64)), (l.v29 as i64));
            l.v34 = sub_ee5a44(&[(0_i64.wrapping_add(105_i64)), 0_i64, 0_i64, 0_i64]);
            let _ = sub_cea3ff(&[0_i64]);
            l.v35 = sub_ee5b80(&[(0_i64.wrapping_add(94_i64)), (0_i64.wrapping_add(95_i64))]);
            l.v37 = l.v36;
            let _ = sub_b56ba0(&[]);
            l.v38 = 0_i64;
            l.v39 = 0_i64;
            return Some(36);
        }
        36 => {
            l.v40 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
            return Some(if (l.v40 == 0_i64) { 36 } else { 37 });
        }
        37 => {
            l.v41 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
            return Some(if (l.v38 == 1_i64) { 38 } else { 47 });
        }
        38 => {
            return Some(if (l.v41 >= 0_i64) { 39 } else { 46 });
        }
        39 => {
            l.v58 = sub_cd6176(&[0_i64]);
            l.v55 = l.v42;
            l.v43 = sub_cd27c1(&[0_i64, 0_i64]);
            let _ = (l.v43, 204_i64);
            let _ = ((l.v43.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v43.wrapping_add(16_i64)), 0_i64);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((l.v43.wrapping_add(24_i64)), 0_i64);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = ((l.v43.wrapping_add(32_i64)), l.v39);
            let _ = ((l.v43.wrapping_add(40_i64)), l.v40);
            let _ = ((l.v43.wrapping_add(48_i64)), 0_i64);
            let _ = ((l.v43.wrapping_add(56_i64)), l.v35);
            let _ = ((l.v43.wrapping_add(64_i64)), l.v37);
            let _ = ((l.v43.wrapping_add(72_i64)), (l.v71 as i64));
            let _ = ((l.v43.wrapping_add(88_i64)), l.v72);
            let _ = ((l.v43.wrapping_add(96_i64)), (l.v61 as i64));
            let _ = ((l.v43.wrapping_add(2328_i64)), (l.v53 as i64));
            let _ = ((l.v43.wrapping_add(2329_i64)), 0_i64);
            let _ = ((l.v43.wrapping_add(2336_i64)), l.v30);
            let _ = ((l.v43.wrapping_add(4608_i64)), 0_i64);
            let _ = ((l.v43.wrapping_add(4632_i64)), 0_i64);
            let _ = ((l.v43.wrapping_add(4616_i64)), 0_i64);
            let _ = ((l.v43.wrapping_add(4648_i64)), l.v58);
            let _ = ((l.v43.wrapping_add(4656_i64)), l.v55);
            l.v44 = sub_15fc719(&[(0_i64.wrapping_add(62_i64)), 0_i64, 0_i64]);
            let _ = ((l.v92.wrapping_add(0_i64)), l.v40);
            l.v45 = (l.v39.wrapping_add(96_i64));
            return Some(if (l.v45 != 0_i64) { 40 } else { 41 });
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0xd8b0a3 | source=crates/kr-services/src/spin_wheels.rs:314 | blocks=40..63
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_d8b0a3_part1(l: &mut LocalsD8B0A3, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd27c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = ({ let _ = (0_i64.wrapping_add((((((l.v39.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
            return Some(41);
        }
        41 => {
            let _ = sub_19d2520(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
            l.v46 = l.v62;
            return Some(42);
        }
        42 => {
            return Some(if (_InterlockedCompareExchange64(&[l.v43, 132_i64, 204_i64]) != 204_i64) { 43 } else { 44 });
        }
        43 => {
            // field: EntrypointRequest::payload_arg (u64 @ +32) | (*(void (__fastcall **)(__int64))(*(_QWORD *)(v43 + 16) + 32LL))(a1: v43);
            return Some(44);
        }
        44 => {
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            return Some(5);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(55);
        }
        47 => {
            return Some(if (l.v41 >= 0_i64) { 48 } else { 54 });
        }
        48 => {
            l.v59 = sub_cd279b(&[0_i64]);
            l.v56 = l.v47;
            l.v43 = sub_cd27c1(&[0_i64, 0_i64]);
            let _ = (l.v43, 204_i64);
            let _ = ((l.v43.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v43.wrapping_add(16_i64)), 0_i64);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((l.v43.wrapping_add(24_i64)), 0_i64);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = ((l.v43.wrapping_add(32_i64)), l.v39);
            let _ = ((l.v43.wrapping_add(40_i64)), l.v40);
            let _ = ((l.v43.wrapping_add(48_i64)), 0_i64);
            let _ = ((l.v43.wrapping_add(56_i64)), l.v35);
            let _ = ((l.v43.wrapping_add(64_i64)), l.v37);
            let _ = ((l.v43.wrapping_add(72_i64)), (l.v71 as i64));
            let _ = ((l.v43.wrapping_add(88_i64)), l.v72);
            let _ = ((l.v43.wrapping_add(96_i64)), (l.v61 as i64));
            let _ = ((l.v43.wrapping_add(2328_i64)), (l.v53 as i64));
            let _ = ((l.v43.wrapping_add(2329_i64)), 0_i64);
            let _ = ((l.v43.wrapping_add(2336_i64)), l.v30);
            let _ = ((l.v43.wrapping_add(4608_i64)), 0_i64);
            let _ = ((l.v43.wrapping_add(4632_i64)), 0_i64);
            let _ = ((l.v43.wrapping_add(4616_i64)), 0_i64);
            let _ = ((l.v43.wrapping_add(4648_i64)), l.v59);
            let _ = ((l.v43.wrapping_add(4656_i64)), l.v56);
            l.v48 = sub_15fc719(&[(0_i64.wrapping_add(39_i64)), 0_i64, 0_i64]);
            let _ = ((l.v92.wrapping_add(0_i64)), l.v40);
            l.v49 = (l.v39.wrapping_add(64_i64));
            return Some(if (l.v49 != 0_i64) { 49 } else { 50 });
        }
        49 => {
            let _ = ({ let _ = (0_i64.wrapping_add((((((l.v39.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
            return Some(50);
        }
        50 => {
            l.v46 = l.v62;
            return Some(if (l.v48 != 0_i64) { 51 } else { 52 });
        }
        51 => {
            let _ = sub_19d4920(&[0_i64, 0_i64]);
            return Some(52);
        }
        52 => {
            return Some(42);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(56);
        }
        56 => {
            let _ = BUG(&[]);
            return Some(57);
        }
        57 => {
            return Some(58);
        }
        58 => {
            let _ = ((l.v67 as i64), -1_i64);
            return Some(35);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xd8b0a3 | size=2506B | source=crates/kr-services/src/spin_wheels.rs:314
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d8b0a3(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: u8, mut a7: f64) {
    let mut l = LocalsD8B0A3 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_u8,
        v15: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0.0_f64,
        v26: 0_i8,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i8,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i128,
        v33: 0_i128,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v52: 0_i64,
        v53: 0_i8,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v61: 0.0_f64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i128,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i128,
        v68: 0_i64,
        v69: 0_i128,
        v70: 0_i64,
        v71: 0_i128,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i128,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i128,
        v80: 0_i128,
        v81: 0_i128,
        v82: 0_i64,
        v83: 0.0_f64,
        v84: 0_i8,
        v85: 0_i8,
        v86: 0_i8,
        v87: 0_i128,
        v88: 0_i64,
        v89: 0_i128,
        v90: 0_i128,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_d8b0a3_part0(&mut l, _pc),
            1 => sub_d8b0a3_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0xd8ba6d | source=crates/kr-services/src/spin_wheels.rs:314 | blocks=68 | chunks=2
#[allow(dead_code)]
struct LocalsD8BA6D {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: f64,
    result: i64,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: f64,
    v16: i8,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i128,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: i8,
    v43: i64,
    v44: i64,
    v46: f64,
    v47: i64,
    v48: i8,
    v49: i64,
    v50: i64,
    v51: i128,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i128,
    v56: i64,
    v57: i128,
    v58: i64,
    v59: i128,
    v60: i64,
    v61: i64,
    v62: i128,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i128,
    v68: i128,
    v69: i128,
    v70: i64,
    v71: f64,
    v72: i8,
    v73: i8,
    v74: i8,
    v75: i64,
    v76: i128,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i64,
    v9: u8,
    _ret: i64,
}

// split-helper 1/2 | addr=0xd8ba6d | source=crates/kr-services/src/spin_wheels.rs:314 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_d8ba6d_part0(l: &mut LocalsD8BA6D, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177cc50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30bae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3b7aa5 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6e790 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6f9e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd549c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2c461 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d8e086 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d8e097 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba28f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eec73d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f32ac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // core::panic::Location *v38;
            l.v75 = l.a3;
            l.result = sub_d2c461(&[(l.a1.wrapping_add(184_i64))]);
            return Some(if (l.result == 0_i64) { 1 } else { 3 });
        }
        1 => {
            l._ret = l.result;
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v8 = l.result;
            return Some(if ((l.result.wrapping_add(16_i64)) != 4_i64) { 4 } else { 6 });
        }
        4 => {
            l._ret = l.result;
            return None;
        }
        5 => {
            return Some(6);
        }
        6 => {
            return Some(if ((l.result.wrapping_add(706_i64)) != 0_i64) { 7 } else { 9 });
        }
        7 => {
            l._ret = l.result;
            return None;
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(if ((l.result.wrapping_add(708_i64)) != 1_i64) { 10 } else { 12 });
        }
        10 => {
            l._ret = l.result;
            return None;
        }
        11 => {
            return Some(12);
        }
        12 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.result = sub_d8e086(&[l.v78, (l.result.wrapping_add(24_i64))]);
            return Some(if ((((l.v78.wrapping_add(0_i64)) as u32) as i64) == 2_i64) { 13 } else { 15 });
        }
        13 => {
            l._ret = l.result;
            return None;
        }
        14 => {
            return Some(15);
        }
        15 => {
            let _ = qmemcpy(&[l.v79, l.v78, 328_i64]);
            l.v9 = (sub_d8e097(&[(l.v78.wrapping_add(13_i64))]) as u8);
            let _ = ((l.v8.wrapping_add(706_i64)), 257_i64);
            let _ = ((l.v8.wrapping_add(708_i64)), 0_i64);
            let _ = ((l.v78.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v78.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v78.wrapping_add(0_i64)), 4453159312402939904_i64);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = sub_3b7aa5(&[(l.a1.wrapping_add(24_i64)), l.v78]);
            let _ = sub_f32ac0(&[l.v61, l.v79, 0_i64, (l.v9 as i64), 0_i64, (l.a4 as i64)]);
            l.v47 = (l.a1.wrapping_add(176_i64));
            return Some(if (0_i64 == -1_i64) { 16 } else { 18 });
        }
        16 => {
            return Some(57);
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v11 = l.v65;
            let _ = sub_a6e790(&[(l.v57 as i64), l.v65, l.v66]);
            let _ = ((l.v76 as i64), 0_i64);
            l.v77 = 0_i64;
            let _ = sub_cd54fd(&[(l.v51 as i64), 0_i64, 9_i64]);
            let _ = sub_30bae0(&[l.v78, l.v11]);
            let _ = ((l.v53.wrapping_add(0_i64)), l.v78);
            let _ = ((l.v53.wrapping_add(1_i64)), 0_i64);
            let _ = sub_cd549c(&[l.v50, 0_i64, l.v53]);
            let _ = sub_3f795d(&[(l.v78.wrapping_add(0_i64)), (l.v78.wrapping_add(1_i64))]);
            l.v12 = (l.v50.wrapping_add(1_i64));
            let _ = sub_eba294(&[l.v78, (l.v50.wrapping_add(1_i64)), (l.v50.wrapping_add(2_i64))]);
            return Some(if ((((l.v78.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 19 } else { 21 });
        }
        19 => {
            let _ = ((l.v53.wrapping_add(0_i64)), (l.v78.wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            return Some(44);
        }
        20 => {
            return Some(21);
        }
        21 => {
            let _ = qmemcpy(&[l.v53, l.v78, 0_i64]);
            let _ = sub_eadb57(&[l.v78, (l.v76 as i64), (l.v51 as i64)]);
            let _ = sub_cd7806(&[l.v78]);
            let _ = sub_3f795d(&[(l.v50.wrapping_add(0_i64)), l.v12]);
            let _ = ((l.v78.wrapping_add(1_i64)), (l.v76 as i64));
            let _ = ((l.v78.wrapping_add(3_i64)), l.v77);
            let _ = ((((l.v78.wrapping_add(0_i64)) as u8) as i64), 5_i64);
            l.v13 = (l.a2.wrapping_add(702_i64));
            l.v14 = (l.a2.wrapping_add(703_i64));
            let _ = sub_ef8e70(&[l.v13, l.v14, 0_i64, 10_i64, l.v78]);
            l.v49 = l.v11;
            return Some(if ((l.v73 as i64) != 0_i64) { 22 } else { 23 });
        }
        22 => {
            let _ = sub_eec73d(&[l.v13, l.v14, 56_i64]);
            l.v15 = ((l.v71 as i64) as f64);
            return Some(30);
        }
        23 => {
            l.v15 = ((l.v71 as i64) as f64);
            return Some(if ((l.v71 as i64) == ((1.0_f64).to_bits() as i64)) { 24 } else { 26 });
        }
        24 => {
            let _ = sub_eec73d(&[l.v13, l.v14, 22_i64]);
            return Some(32);
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(if ((l.v71 as i64) == ((10.0_f64).to_bits() as i64)) { 27 } else { 29 });
        }
        27 => {
            let _ = sub_eec73d(&[l.v13, l.v14, 64_i64]);
            return Some(35);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(if ((l.v15 as i64) <= ((1.0_f64).to_bits() as i64)) { 31 } else { 34 });
        }
        31 => {
            return Some(32);
        }
        32 => {
            let _ = ((l.v55 as i64), -1_i64);
            return Some(46);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(35);
        }
        35 => {
            let _ = sub_a6f9e0(&[(l.v55 as i64)]);
            return Some(if ((l.v55 as i64) != -1_i64) { 36 } else { 45 });
        }
        36 => {
            let _ = ((l.v51 as i64), 0_i64);
            l.v52 = 0_i64;
            let _ = sub_cd54fd(&[l.v50, 0_i64, 4_i64]);
            let _ = sub_eba294(&[l.v78, ((l.v57 as i64).wrapping_add(1_i64)), l.v58]);
            return Some(if ((((l.v78.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 37 } else { 43 });
        }
        37 => {
            let _ = qmemcpy(&[l.v53, l.v78, 0_i64]);
            let _ = sub_eadb57(&[l.v78, (l.v51 as i64), l.v50]);
            let _ = sub_cd7806(&[l.v78]);
            let _ = sub_cd54fd(&[l.v50, 0_i64, 5_i64]);
            let _ = sub_eba28f(&[l.v78, ((l.v55 as i64).wrapping_add(1_i64)), l.v56]);
            return Some(if ((((l.v78.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 38 } else { 42 });
        }
        38 => {
            let _ = qmemcpy(&[l.v53, l.v78, 0_i64]);
            let _ = sub_eadb57(&[l.v78, (l.v51 as i64), l.v50]);
            let _ = sub_cd7806(&[l.v78]);
            let _ = sub_cd54fd(&[l.v50, 0_i64, 5_i64]);
            let _ = sub_177cc50(&[l.v78, (l.v71 as i64)]);
            return Some(if ((((l.v78.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 39 } else { 41 });
        }
        39 => {
            let _ = qmemcpy(&[l.v53, l.v78, 0_i64]);
            let _ = sub_eadb57(&[l.v78, (l.v51 as i64), l.v50]);
            let _ = sub_cd7806(&[l.v78]);
            let _ = ((l.v78.wrapping_add(1_i64)), (l.v51 as i64));
            let _ = ((l.v78.wrapping_add(3_i64)), l.v52);
            let _ = ((((l.v78.wrapping_add(0_i64)) as u8) as i64), 5_i64);
            let _ = sub_ef8e70(&[l.v13, l.v14, 0_i64, 13_i64, l.v78]);
            return Some(46);
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0xd8ba6d | source=crates/kr-services/src/spin_wheels.rs:314 | blocks=40..68
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_d8ba6d_part1(l: &mut LocalsD8BA6D, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd27c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ce8667 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cea3ff = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(43);
        }
        43 => {
            let _ = ((l.v53.wrapping_add(0_i64)), (l.v78.wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            return Some(44);
        }
        44 => {
            let _ = sub_172770(&[0_i64, 43_i64, l.v53, 0_i64, 0_i64]);
            return Some(45);
        }
        45 => {
            return Some(46);
        }
        46 => {
            let _ = sub_30da80(&[(l.v59 as i64), ((l.v62 as i64).wrapping_add(1_i64)), l.v63]);
            l.v46 = ((l.v71 as i64) as f64);
            l.v16 = ((l.v72 as i64) as i8);
            l.v17 = (l.v61.wrapping_add(0_i64));
            l.v39 = (l.v61.wrapping_add(1_i64));
            l.v18 = (l.v61.wrapping_add(2_i64));
            l.v54 = (l.v61.wrapping_add(3_i64));
            l.v42 = ((l.v74 as i64) as i8);
            l.v19 = (l.a2.wrapping_add(117_i64));
            let _ = ((l.a2.wrapping_add(117_i64)), (l.v19.wrapping_add(1_i64)));
            l.v20 = sub_cd27c1(&[8_i64, 192_i64]);
            let _ = (l.v20, l.v17);
            let _ = ((l.v20.wrapping_add(8_i64)), l.v39);
            let _ = ((l.v20.wrapping_add(16_i64)), l.v18);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((l.v20.wrapping_add(24_i64)), l.v54);
            let _ = ((l.v20.wrapping_add(48_i64)), l.v63);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = ((l.v20.wrapping_add(32_i64)), (l.v62 as i64));
            let _ = ((l.v20.wrapping_add(72_i64)), l.v58);
            let _ = ((l.v20.wrapping_add(56_i64)), (l.v57 as i64));
            l.v21 = ((l.v67 as i64) as i128);
            let _ = ((l.v20.wrapping_add(96_i64)), (l.v68 as i64));
            let _ = ((l.v20.wrapping_add(80_i64)), (l.v21 as i64));
            let _ = ((l.v20.wrapping_add(112_i64)), (l.v69 as i64));
            let _ = ((l.v20.wrapping_add(128_i64)), l.v70);
            let _ = ((l.v20.wrapping_add(136_i64)), (l.v55 as i64));
            let _ = ((l.v20.wrapping_add(152_i64)), l.v56);
            let _ = ((l.v20.wrapping_add(160_i64)), l.v47);
            let _ = ((l.v20.wrapping_add(168_i64)), l.a3);
            let _ = ((l.v20.wrapping_add(176_i64)), (l.v46 as i64));
            l.v48 = ((l.v16 as i64) as i8);
            let _ = ((l.v20.wrapping_add(184_i64)), (l.v16 as i64));
            let _ = ((l.v20.wrapping_add(185_i64)), (l.v42 as i64));
            l.v22 = sub_ee5a44(&[(l.a2.wrapping_add(105_i64)), l.v19, l.v20, 0_i64]);
            let _ = sub_cea3ff(&[l.v22]);
            l.v23 = sub_ee5b80(&[(l.a2.wrapping_add(94_i64)), (l.a2.wrapping_add(95_i64))]);
            l.v25 = l.v24;
            let _ = sub_b56ba0(&[]);
            l.v26 = 0_i64;
            l.v27 = 0_i64;
            return Some(47);
        }
        47 => {
            l.v28 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
            return Some(if (l.v28 == 0_i64) { 47 } else { 48 });
        }
        48 => {
            l.v29 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
            return Some(if (l.v26 != 1_i64) { 49 } else { 58 });
        }
        49 => {
            return Some(if (l.v29 >= 0_i64) { 50 } else { 56 });
        }
        50 => {
            l.v44 = sub_cd279b(&[l.v27]);
            l.v41 = l.v35;
            l.v31 = sub_cd27c1(&[128_i64, 4736_i64]);
            let _ = (l.v31, 204_i64);
            let _ = ((l.v31.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v31.wrapping_add(16_i64)), 0_i64);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((l.v31.wrapping_add(24_i64)), 0_i64);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = ((l.v31.wrapping_add(32_i64)), l.v27);
            let _ = ((l.v31.wrapping_add(40_i64)), l.v28);
            let _ = ((l.v31.wrapping_add(48_i64)), 0_i64);
            let _ = ((l.v31.wrapping_add(56_i64)), l.v23);
            let _ = ((l.v31.wrapping_add(64_i64)), l.v25);
            let _ = ((l.v31.wrapping_add(72_i64)), (l.v59 as i64));
            let _ = ((l.v31.wrapping_add(88_i64)), l.v60);
            let _ = ((l.v31.wrapping_add(96_i64)), (l.v46 as i64));
            let _ = ((l.v31.wrapping_add(2328_i64)), (l.v48 as i64));
            let _ = ((l.v31.wrapping_add(2329_i64)), 0_i64);
            let _ = ((l.v31.wrapping_add(2336_i64)), l.v19);
            let _ = ((l.v31.wrapping_add(4608_i64)), 0_i64);
            let _ = ((l.v31.wrapping_add(4632_i64)), 0_i64);
            let _ = ((l.v31.wrapping_add(4616_i64)), 0_i64);
            let _ = ((l.v31.wrapping_add(4648_i64)), l.v44);
            let _ = ((l.v31.wrapping_add(4656_i64)), l.v41);
            l.v36 = sub_15fc719(&[(l.v27.wrapping_add(39_i64)), l.v31, l.v31]);
            let _ = ((l.v78.wrapping_add(0_i64)), l.v28);
            l.v37 = (l.v27.wrapping_add(64_i64));
            return Some(if (l.v37 != 0_i64) { 51 } else { 52 });
        }
        51 => {
            let _ = ({ let _ = (l.v37.wrapping_add((((((l.v27.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); l.v78 });
            return Some(52);
        }
        52 => {
            l.v34 = l.v49;
            return Some(if (l.v36 != 0_i64) { 53 } else { 54 });
        }
        53 => {
            let _ = sub_19d4920(&[l.v27, l.v36]);
            return Some(54);
        }
        54 => {
            return Some(64);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(57);
        }
        57 => {
            let _ = BUG(&[]);
            return Some(58);
        }
        58 => {
            return Some(if (l.v29 < 0_i64) { 59 } else { 61 });
        }
        59 => {
            return Some(57);
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v43 = sub_cd6176(&[l.v27]);
            l.v40 = l.v30;
            l.v31 = sub_cd27c1(&[128_i64, 4736_i64]);
            let _ = (l.v31, 204_i64);
            let _ = ((l.v31.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v31.wrapping_add(16_i64)), 0_i64);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((l.v31.wrapping_add(24_i64)), 0_i64);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = ((l.v31.wrapping_add(32_i64)), l.v27);
            let _ = ((l.v31.wrapping_add(40_i64)), l.v28);
            let _ = ((l.v31.wrapping_add(48_i64)), 0_i64);
            let _ = ((l.v31.wrapping_add(56_i64)), l.v23);
            let _ = ((l.v31.wrapping_add(64_i64)), l.v25);
            let _ = ((l.v31.wrapping_add(72_i64)), (l.v59 as i64));
            let _ = ((l.v31.wrapping_add(88_i64)), l.v60);
            let _ = ((l.v31.wrapping_add(96_i64)), (l.v46 as i64));
            let _ = ((l.v31.wrapping_add(2328_i64)), (l.v48 as i64));
            let _ = ((l.v31.wrapping_add(2329_i64)), 0_i64);
            let _ = ((l.v31.wrapping_add(2336_i64)), l.v19);
            let _ = ((l.v31.wrapping_add(4608_i64)), 0_i64);
            let _ = ((l.v31.wrapping_add(4632_i64)), 0_i64);
            let _ = ((l.v31.wrapping_add(4616_i64)), 0_i64);
            let _ = ((l.v31.wrapping_add(4648_i64)), l.v43);
            let _ = ((l.v31.wrapping_add(4656_i64)), l.v40);
            l.v32 = sub_15fc719(&[(l.v27.wrapping_add(62_i64)), l.v31, l.v31]);
            let _ = ((l.v78.wrapping_add(0_i64)), l.v28);
            l.v33 = (l.v27.wrapping_add(96_i64));
            return Some(if (l.v33 != 0_i64) { 62 } else { 63 });
        }
        62 => {
            let _ = ({ let _ = (l.v33.wrapping_add((((((l.v27.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); l.v78 });
            return Some(63);
        }
        63 => {
            let _ = sub_19d2520(&[(l.v27.wrapping_add(16_i64)), l.v32]);
            l.v34 = l.v49;
            return Some(64);
        }
        64 => {
            return Some(if (_InterlockedCompareExchange64(&[l.v31, 132_i64, 204_i64]) != 204_i64) { 65 } else { 66 });
        }
        65 => {
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = l.v31;
            return Some(66);
        }
        66 => {
            let _ = sub_3f795d(&[l.v64, l.v34]);
            l._ret = sub_ce8667(&[l.v79]);
            return None;
        }
        67 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xd8ba6d | size=2452B | source=crates/kr-services/src/spin_wheels.rs:314
// attributed_module=kr_services::spin_wheels | attr_crate=kr-services | attr_source=crates/kr-services/src/spin_wheels.rs:314 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d8ba6d(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: f64) -> i64 {
    let mut l = LocalsD8BA6D {
        a1,
        a2,
        a3,
        a4,
        result: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0.0_f64,
        v16: 0_i8,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i128,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i8,
        v43: 0_i64,
        v44: 0_i64,
        v46: 0.0_f64,
        v47: 0_i64,
        v48: 0_i8,
        v49: 0_i64,
        v50: 0_i64,
        v51: 0_i128,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i128,
        v56: 0_i64,
        v57: 0_i128,
        v58: 0_i64,
        v59: 0_i128,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i128,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i128,
        v68: 0_i128,
        v69: 0_i128,
        v70: 0_i64,
        v71: 0.0_f64,
        v72: 0_i8,
        v73: 0_i8,
        v74: 0_i8,
        v75: 0_i64,
        v76: 0_i128,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v9: 0_u8,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_d8ba6d_part0(&mut l, _pc),
            1 => sub_d8ba6d_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xd0a4ed | source=crates/kr-services/src/spin_wheels.rs:361 | blocks=108 | chunks=3
#[allow(dead_code)]
struct LocalsD0A4ED {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    n: u64,
    ptr: i64,
    v10: i64,
    v11: u8,
    v12: u8,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i128,
    v17: i128,
    v18: i128,
    v19: f64,
    v20: f64,
    v21: i128,
    v22: i64,
    v23: i64,
    v24: f64,
    v25: i64,
    v26: i64,
    v27: i128,
    v28: i64,
    v29: i64,
    v30: f64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: f64,
    v39: i64,
    v4: i64,
    v40: u64,
    v41: i64,
    v42: i64,
    v43: f64,
    v44: i64,
    v45: i128,
    v46: i64,
    v47: i32,
    v48: i64,
    v49: i64,
    v50: i128,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v6: f64,
    v60: i64,
    v61: f64,
    v62: f64,
    v64: i128,
    v66: i64,
    v67: i64,
    v68: i128,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v75: i64,
    v76: i128,
    v77: i128,
    v78: i128,
    v79: i64,
    v8: i128,
    v80: i64,
    v81: i64,
    v9: i64,
}

// split-helper 1/3 | addr=0xd0a4ed | source=crates/kr-services/src/spin_wheels.rs:361 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_d0a4ed_part0(l: &mut LocalsD0A4ED, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1778620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2f07 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54bf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf4d10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5215 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5237 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0b8a7 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0b903 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba28f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eed064 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef7e6c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e62 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f249b1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f2e760 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f34ba8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // core::panic::Location *v57;
            // __m256i v59;
            // __m256i v63;
            l.v4 = l.a3;
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ({ let _ = 0_i64; 0_i64 });
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[l.v81]), 0_i64])]) != 65535_i64) { 1 } else { 3 });
        }
        1 => {
            let _ = sub_cfd355(&[0_i64]);
            let _ = sub_d0b903(&[l.a1]);
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            let _ = qmemcpy(&[l.v80, l.a1, 0_i64]);
            l.v6 = (l.v4 as f64);
            l.v7 = (l.v4.wrapping_add(1_i64));
            return Some(if (l.v4 == 2_i64) { 4 } else { 27 });
        }
        4 => {
            l.v8 = (l.v7 as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v4.wrapping_add(3_i64)));
            let _ = (0_i64, (l.v8 as i64));
            l.v9 = 13_i64;
            return Some(if ((l.v8 as i64) != 3_i64) { 5 } else { 6 });
        }
        5 => {
            l.v9 = (0_i64.wrapping_add(3_i64));
            return Some(6);
        }
        6 => {
            l.v10 = 0_i64;
            return Some(if ((l.v8 as i64) != 3_i64) { 7 } else { 8 });
        }
        7 => {
            l.v10 = (0_i64.wrapping_add(2_i64));
            return Some(8);
        }
        8 => {
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = ((l.v64 as i64), 0_i64);
            l.v11 = (sub_cf5215(&[(0_i64.wrapping_add(1_i64)), 0_i64, 0_i64, 0_i64]) as u8);
            l.n = (0_i64 as u64);
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_eba294(&[0_i64, (0_i64.wrapping_add(64_i64)), (0_i64.wrapping_add(72_i64))]);
            return Some(if (((l.v81.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 9 } else { 11 });
        }
        9 => {
            return Some(15);
        }
        10 => {
            return Some(11);
        }
        11 => {
            l.v12 = ((l.v11 as i64) as u8);
            l.v13 = ((5_i64.wrapping_mul((l.v11 as i64))).wrapping_add(5_i64));
            l.v14 = 0_i64;
            return Some(if ((l.v12 as i64) != 0_i64) { 12 } else { 13 });
        }
        12 => {
            l.v14 = 0_i64;
            return Some(13);
        }
        13 => {
            let _ = (l.v75, (l.v81.wrapping_add(0_i64)));
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
            return Some(if (((l.v81.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 14 } else { 16 });
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v56 = l.v75;
            let _ = ((l.v75.wrapping_add(0_i64)), ((l.v81.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            return Some(25);
        }
        16 => {
            let _ = (l.v75, (l.v81.wrapping_add(0_i64)));
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v64 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), (l.n as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
            return Some(if ((l.v80.wrapping_add(176_i64)) == -1_i64) { 17 } else { 21 });
        }
        17 => {
            return Some(18);
        }
        18 => {
            let _ = ((l.v81.wrapping_add(0_i64)), 0_i64);
            let _ = sub_ef8e70(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(5624_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
            let _ = sub_f34ba8(&[0_i64]);
            let _ = qmemcpy(&[l.v75, (l.v80.wrapping_add(80_i64)), 0_i64]);
            let _ = (((l.v81.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v69);
            let _ = (((l.v81.wrapping_add(0_i64)).wrapping_add(2_i64)), _mm_loadu_si128(&[(l.v68 as i64)]));
            let _ = (((l.v81.wrapping_add(0_i64)).wrapping_add(0_i64)), l.a2);
            let _ = (((l.v81.wrapping_add(0_i64)).wrapping_add(1_i64)), 2_i64);
            let _ = sub_d0b8a7(&[0_i64, ((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64))]);
            let _ = sub_cd545e(&[0_i64]);
            return Some(19);
        }
        19 => {
            let _ = sub_3f795d(&[(0_i64.wrapping_add(32_i64)), (0_i64.wrapping_add(40_i64))]);
            let _ = sub_cd2f07(&[(0_i64.wrapping_add(120_i64)), (0_i64.wrapping_add(128_i64))]);
            let _ = sub_cf5237(&[(0_i64.wrapping_add(152_i64)), (0_i64.wrapping_add(160_i64))]);
            l.v54 = (l.v80.wrapping_add(56_i64));
            l.v55 = (l.v80.wrapping_add(64_i64));
            return Some(107);
        }
        20 => {
            return Some(21);
        }
        21 => {
            let _ = sub_eba28f(&[0_i64, (0_i64.wrapping_add(184_i64)), (0_i64.wrapping_add(192_i64))]);
            return Some(if (((l.v81.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 22 } else { 24 });
        }
        22 => {
            let _ = (l.v75, (l.v81.wrapping_add(0_i64)));
            l.v15 = sub_1778620(&[0_i64, 0_i64]);
            let _ = sub_cd6a26(&[0_i64]);
            l.v16 = (l.v75 as i128);
            let _ = ((l.v15.wrapping_add(1_i64)), (l.v75.wrapping_add(2_i64)));
            let _ = (l.v15, (l.v16 as i64));
            return Some(18);
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v56 = l.v75;
            let _ = ((l.v75.wrapping_add(0_i64)), ((l.v81.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            return Some(25);
        }
        25 => {
            return Some(26);
        }
        26 => {
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(27);
        }
        27 => {
            l.v71 = l.v4;
            let _ = ((l.v75.wrapping_add(0_i64)), (l.v6 as i64));
            l.v17 = ((l.v4.wrapping_add(3_i64)) as i128);
            let _ = ((l.v75.wrapping_add(1_i64)), l.v7);
            let _ = ((l.v75.wrapping_add(3_i64)), (l.v17 as i64));
            l.v18 = ((l.v4.wrapping_add(7_i64)) as i128);
            l.v76 = ((l.v4.wrapping_add(5_i64)) as i128);
            l.v77 = ((l.v18 as i64) as i128);
            let _ = ((l.a2.wrapping_add(464_i64)), 1_i64);
            l.v19 = ((l.v75.wrapping_add(3_i64)) as f64);
            l.v20 = ((l.v75.wrapping_add(4_i64)) as f64);
            let _ = ((l.v21 as i64), sub_cd54bf(&[(0_i64.wrapping_add(4_i64)), 0_i64]));
            let _ = (0_i64, (l.v21 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = sub_f2e760(&[0_i64, (0_i64.wrapping_add(4_i64))]);
            l.v22 = (0_i64.wrapping_add(2_i64));
            l.ptr = l.v4;
            l.v67 = (0_i64.wrapping_add(1_i64));
            return Some(if ((l.v20 as i64) != ((0.0_f64).to_bits() as i64)) { 28 } else { 31 });
        }
        28 => {
            l.v66 = (0_i64.wrapping_add(2_i64));
            l.v23 = ((0_i64.wrapping_add(1_i64)).wrapping_add((344_i64.wrapping_mul((0_i64.wrapping_add(2_i64))))));
            l.v24 = ((l.v19 as i64) as f64);
            l.v25 = 0_i64;
            l.v61 = ((l.v19 as i64) as f64);
            return Some(29);
        }
        29 => {
            let _ = sub_cf4d10(&[0_i64, 0_i64]);
            let _ = qmemcpy(&[l.v23, l.v81, 344_i64]);
            l.v25 = (l.v25 as i64).wrapping_sub(1_i64) as i64;
            l.v23 = (l.v23.wrapping_add(344_i64));
            let _ = ((l.v24 as i64), 408_i64);
            return Some(if (((l.v20 as i64).wrapping_neg()) != l.v25) { 29 } else { 30 });
        }
        30 => {
            l.v22 = (l.v66.wrapping_sub(l.v25));
            l.v19 = ((l.v61 as i64) as f64);
            return Some(31);
        }
        31 => {
            l.v26 = (0_i64.wrapping_add(0_i64));
            l.v70 = 0_i64;
            return Some(if (((l.v80.wrapping_add(209_i64)) == 0_i64) && (sub_eed064(&[0_i64, 0_i64]) != 0_i64)) { 32 } else { 33 });
        }
        32 => {
            l.v70 = (l.v76 as i64);
            return Some(33);
        }
        33 => {
            return Some(if (((l.v80.wrapping_add(209_i64)) == 1_i64) && ((l.a2.wrapping_add(3936_i64)) == 5_i64)) { 34 } else { 38 });
        }
        34 => {
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_ef8e62(&[0_i64, 0_i64, (0_i64.wrapping_add(1_i64))]);
            return Some(if (((l.v81.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 35 } else { 37 });
        }
        35 => {
            l.v56 = 0_i64;
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v81.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            return Some(26);
        }
        36 => {
            return Some(37);
        }
        37 => {
            let _ = (0_i64, (l.v81.wrapping_add(0_i64)));
            let _ = sub_eadb57(&[0_i64, (0_i64.wrapping_add(3944_i64)), 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            return Some(38);
        }
        38 => {
            l.v72 = l.v26;
            let _ = sub_ef7e6c(&[0_i64, 0_i64, 0_i64]);
            let _ = ((l.v27 as i64), sub_cd54bf(&[0_i64, 0_i64]));
            l.v78 = ((l.v27 as i64) as i128);
            l.v79 = 0_i64;
            let _ = sub_f249b1(&[0_i64, 0_i64]);
            l.v28 = l.v79;
            l.v66 = l.v22;
            return Some(if ((l.v20 as i64) != ((0.0_f64).to_bits() as i64)) { 39 } else { 42 });
        }
        39 => {
            l.v29 = (((l.v78 as i64).wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_mul(l.v79))));
            l.v30 = ((l.v19 as i64) as f64);
            l.v31 = ((l.v19 as i64).wrapping_add(376_i64));
            l.v32 = 0_i64;
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xd0a4ed | source=crates/kr-services/src/spin_wheels.rs:361 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_d0a4ed_part1(l: &mut LocalsD0A4ED, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1778520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177cc50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a53c60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6eb60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd549c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ce526a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0a0ab = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0b7d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0b96e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd1a4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eef81c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8a5c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef91a9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f181dc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f34daa = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = ((l.v29.wrapping_add((8_i64.wrapping_mul(l.v32)))), sub_d0b96e(&[0_i64, 0_i64]));
            l.v32 = (l.v32 as i64).wrapping_add(1_i64) as i64;
            l.v31 = (l.v31 as i64).wrapping_add(51_i64);
            return Some(if ((l.v20 as i64) != l.v32) { 40 } else { 41 });
        }
        41 => {
            l.v28 = (l.v28 as i64).wrapping_add(l.v32);
            l.v19 = ((l.v30 as i64) as f64);
            return Some(42);
        }
        42 => {
            l.v79 = l.v28;
            return Some(if ((l.v80.wrapping_add(120_i64)) != -1_i64) { 43 } else { 65 });
        }
        43 => {
            l.v33 = (l.a2.wrapping_add(3936_i64));
            l.v62 = (((l.v80.wrapping_add(144_i64)).wrapping_mul((l.v80.wrapping_add(200_i64)))) as f64);
            return Some(if (((l.v80.wrapping_add(209_i64)) == 1_i64) && ((l.v80.wrapping_add(208_i64)) != 0_i64)) { 44 } else { 45 });
        }
        44 => {
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            return Some(46);
        }
        45 => {
            let _ = sub_30da80(&[0_i64, (0_i64.wrapping_add(128_i64)), (0_i64.wrapping_add(136_i64))]);
            return Some(46);
        }
        46 => {
            return Some(if (l.v33 == 5_i64) { 47 } else { 60 });
        }
        47 => {
            return Some(if (sub_edd1a4(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(3944_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(3952_i64))]); 0_i64 }), 0_i64, 0_i64]) != 0_i64) { 48 } else { 49 });
        }
        48 => {
            l.v34 = sub_1778520(&[({ let _ = (0_i64, [((l.v64 as i64).wrapping_add(1_i64))]); 0_i64 }), (l.n as i64)]);
            return Some(50);
        }
        49 => {
            l.v34 = 0_i64;
            return Some(50);
        }
        50 => {
            return Some(if ((sub_d0a0ab(&[0_i64]) & 1_i64) == 0_i64) { 51 } else { 52 });
        }
        51 => {
            let _ = (l.v35, 0_i64);
            return Some(52);
        }
        52 => {
            l.v61 = (l.v35 as f64);
            l.v36 = sub_ef91a9(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(3944_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(3952_i64))]); 0_i64 }), 0_i64, 0_i64]);
            return Some(if (l.v36 != 0_i64) { 53 } else { 59 });
        }
        53 => {
            l.v37 = l.v36;
            return Some(if (l.v36 == 5_i64) { 54 } else { 58 });
        }
        54 => {
            let _ = sub_30da80(&[0_i64, ({ let _ = (0_i64, [((l.v64 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64]);
            let _ = sub_177cc50(&[0_i64, (0_i64.wrapping_sub((l.v62 as i64)))]);
            return Some(if (((l.v81.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 55 } else { 57 });
        }
        55 => {
            l.v56 = 0_i64;
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v81.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            return Some(26);
        }
        56 => {
            return Some(57);
        }
        57 => {
            let _ = (0_i64, (l.v81.wrapping_add(0_i64)));
            let _ = sub_eadb57(&[0_i64, (0_i64.wrapping_add(8_i64)), 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            l.v19 = ((l.v75.wrapping_add(3_i64)) as f64);
            l.v20 = ((l.v75.wrapping_add(4_i64)) as f64);
            return Some(58);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(60);
        }
        60 => {
            let _ = (((l.v81.wrapping_add(0_i64)).wrapping_add(0_i64)), -9223372036854775808_i64);
            let _ = sub_eef81c(&[0_i64, 0_i64]);
            return Some(if ((l.a2.wrapping_add(3936_i64)) == 255_i64) { 61 } else { 62 });
        }
        61 => {
            l.v33 = 0_i64;
            return Some(62);
        }
        62 => {
            l.v61 = (sub_a6eb60(&[0_i64]) as f64);
            l.v38 = ((l.v62 as i64) as f64);
            return Some(if ((l.v62 as i64) == ((0.0_f64).to_bits() as i64)) { 63 } else { 64 });
        }
        63 => {
            l.v38 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(64);
        }
        64 => {
            l.v62 = ((l.v38 as i64) as f64);
            l.v39 = ((l.v64 as i64).wrapping_add(1_i64));
            l.v40 = ((l.n as i64) as u64);
            let _ = sub_a53c60(&[0_i64]);
            let _ = (((l.v81.wrapping_add(0_i64)).wrapping_add(0_i64)), (l.v80.wrapping_add(56_i64)));
            let _ = (((l.v81.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v81.wrapping_add(0_i64)).wrapping_add(2_i64)), 0_i64);
            let _ = (((l.v81.wrapping_add(0_i64)).wrapping_add(3_i64)), 0_i64);
            let _ = sub_cd549c(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
            l.v41 = (0_i64.wrapping_add(1_i64));
            let _ = sub_f181dc(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(5624_i64))]); 0_i64 }), 0_i64, 0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64]);
            let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), 0_i64]);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            return Some(65);
        }
        65 => {
            l.v42 = (408_i64.wrapping_mul((l.v20 as i64)));
            l.v73 = ((408_i64.wrapping_mul((l.v20 as i64))).wrapping_add((l.v19 as i64)));
            l.v61 = ((l.v19 as i64) as f64);
            l.v62 = ((l.v19 as i64) as f64);
            return Some(66);
        }
        66 => {
            return Some(if true { 67 } else { 94 });
        }
        67 => {
            return Some(if (l.v42 == 0_i64) { 68 } else { 78 });
        }
        68 => {
            let _ = sub_d0b7d0(&[0_i64, 0_i64, 0_i64]);
            l.v46 = l.v66;
            let _ = sub_ef8a5c(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v4 = l.ptr;
            return Some(if ((l.v80.wrapping_add(209_i64)) == 0_i64) { 69 } else { 73 });
        }
        69 => {
            let _ = ((l.v64 as i64), 0_i64);
            l.n = (0_i64 as u64);
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_177cc50(&[0_i64, 0_i64]);
            return Some(if (((l.v81.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 70 } else { 72 });
        }
        70 => {
            l.v56 = 0_i64;
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v81.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            return Some(26);
        }
        71 => {
            return Some(72);
        }
        72 => {
            let _ = (0_i64, (l.v81.wrapping_add(0_i64)));
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = (((l.v81.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.v64 as i64));
            let _ = (((l.v81.wrapping_add(0_i64)).wrapping_add(3_i64)), (l.n as i64));
            let _ = (((l.v81.wrapping_add(0_i64)).wrapping_add(0_i64)), 5_i64);
            let _ = sub_ef8e70(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(5624_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
            return Some(73);
        }
        73 => {
            return Some(if ((l.v80.wrapping_add(152_i64)) == -1_i64) { 74 } else { 75 });
        }
        74 => {
            l.v47 = (0_i64 as i32);
            return Some(76);
        }
        75 => {
            l.v47 = ((l.v80.wrapping_add(160_i64)) as i32);
            return Some(76);
        }
        76 => {
            let _ = sub_f34daa(&[(0_i64.wrapping_add(3_i64)), l.a2, (0_i64.wrapping_add(40_i64)), (0_i64.wrapping_add(48_i64)), 0_i64, (0_i64.wrapping_add(168_i64)), 0_i64, (0_i64.wrapping_add(16_i64))]);
            l.v60 = (l.v80.wrapping_add(112_i64));
            let _ = (0_i64, (l.v80.wrapping_add(80_i64)));
            let _ = (((l.v81.wrapping_add(0_i64)).wrapping_add(3_i64)), l.v72);
            let _ = (((l.v81.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v67);
            let _ = (((l.v81.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v46);
            let _ = (((l.v81.wrapping_add(1_i64)).wrapping_add(2_i64)), (l.v68 as i64));
            let _ = (((l.v81.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v69);
            let _ = (((l.v81.wrapping_add(2_i64)).wrapping_add(1_i64)), (l.v78 as i64));
            let _ = (((l.v81.wrapping_add(2_i64)).wrapping_add(3_i64)), l.v79);
            let _ = (((l.v81.wrapping_add(0_i64)).wrapping_add(0_i64)), l.a2);
            let _ = (((l.v81.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v71);
            let _ = (((l.v81.wrapping_add(0_i64)).wrapping_add(2_i64)), (l.v75.wrapping_add(1_i64)));
            let _ = (((l.v81.wrapping_add(3_i64)).wrapping_add(3_i64)), l.v70);
            // ((void (*)(void))sub_D0B8A7)();
            let _ = sub_ce526a(&[0_i64]);
            return Some(19);
        }
        77 => {
            return Some(78);
        }
        78 => {
            return Some(if (((l.v62 as i64).wrapping_add(64_i64)) == 2_i64) { 79 } else { 81 });
        }
        79 => {
            return Some(94);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xd0a4ed | source=crates/kr-services/src/spin_wheels.rs:361 | blocks=80..108
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_d0a4ed_part2(l: &mut LocalsD0A4ED, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1778620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2f07 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ce526a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5237 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0b7d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba28f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef6369 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f05d0a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f34ba8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            let _ = (((l.v68 as i64).wrapping_add(0_i64)), 0_i64);
            l.v69 = 0_i64;
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_eba294(&[0_i64, (0_i64.wrapping_add(64_i64)), (0_i64.wrapping_add(72_i64))]);
            return Some(if (((l.v81.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 82 } else { 84 });
        }
        82 => {
            return Some(86);
        }
        83 => {
            return Some(84);
        }
        84 => {
            let _ = (0_i64, (l.v81.wrapping_add(0_i64)));
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            l.v43 = ((l.v62 as i64) as f64);
            let _ = sub_eba294(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v62 as i64).wrapping_add(352_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v62 as i64).wrapping_add(360_i64))]); 0_i64 })]);
            return Some(if ((((l.v81.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) || ({ let _ = ({ let _ = 0_i64; (l.v81.wrapping_add(0_i64)) }); ({ let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]); ({ let _ = sub_cd7806(&[0_i64]); ({ let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]); ({ let _ = sub_ef6369(&[0_i64, (0_i64.wrapping_add(104_i64))]); (((l.v81.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) }) }) }) }) })) { 85 } else { 88 });
        }
        85 => {
            return Some(86);
        }
        86 => {
            l.v56 = 0_i64;
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v81.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            return Some(26);
        }
        87 => {
            return Some(88);
        }
        88 => {
            let _ = (0_i64, (l.v81.wrapping_add(0_i64)));
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = ((0_i64.wrapping_add(3_i64)), l.v69);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v68 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
            return Some(if ((l.v80.wrapping_add(176_i64)) != -1_i64) { 89 } else { 93 });
        }
        89 => {
            let _ = sub_eba28f(&[0_i64, (0_i64.wrapping_add(184_i64)), (0_i64.wrapping_add(192_i64))]);
            return Some(if (((l.v81.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 90 } else { 92 });
        }
        90 => {
            l.v56 = 0_i64;
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v81.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            return Some(26);
        }
        91 => {
            return Some(92);
        }
        92 => {
            let _ = (0_i64, (l.v81.wrapping_add(0_i64)));
            l.v44 = sub_1778620(&[0_i64, 0_i64]);
            let _ = sub_cd6a26(&[0_i64]);
            l.v45 = (0_i64 as i128);
            let _ = ((l.v44.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (l.v44, (l.v45 as i64));
            return Some(93);
        }
        93 => {
            let _ = ((l.v62 as i64), 408_i64);
            let _ = ((l.v81.wrapping_add(0_i64)), 0_i64);
            let _ = sub_ef8e70(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(5624_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
            l.v42 = (l.v42 as i64).wrapping_sub(408_i64);
            return Some(66);
        }
        94 => {
            let _ = sub_d0b7d0(&[0_i64, 0_i64, 0_i64]);
            let _ = ((l.v64 as i64), 0_i64);
            l.n = (0_i64 as u64);
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_eba294(&[0_i64, (0_i64.wrapping_add(64_i64)), (0_i64.wrapping_add(72_i64))]);
            return Some(if ((((l.v81.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) || ({ let _ = ({ let _ = 0_i64; (l.v81.wrapping_add(0_i64)) }); ({ let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]); ({ let _ = sub_cd7806(&[0_i64]); ({ let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]); ({ let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]); ({ let _ = ({ l.v4 = l.ptr; (l.v4 as i64) }); ({ let _ = ({ l.v48 = l.v66; (l.v48 as i64) }); (((l.v81.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) }) }) }) }) }) }) })) { 95 } else { 97 });
        }
        95 => {
            l.v56 = 0_i64;
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v81.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            return Some(26);
        }
        96 => {
            return Some(97);
        }
        97 => {
            let _ = (0_i64, (l.v81.wrapping_add(0_i64)));
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v64 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), (l.n as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
            return Some(if ((l.v80.wrapping_add(176_i64)) != -1_i64) { 98 } else { 102 });
        }
        98 => {
            let _ = sub_eba28f(&[0_i64, (0_i64.wrapping_add(184_i64)), (0_i64.wrapping_add(192_i64))]);
            return Some(if (((l.v81.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 99 } else { 101 });
        }
        99 => {
            l.v56 = 0_i64;
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v81.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            return Some(26);
        }
        100 => {
            return Some(101);
        }
        101 => {
            let _ = (0_i64, (l.v81.wrapping_add(0_i64)));
            l.v49 = sub_1778620(&[0_i64, 0_i64]);
            let _ = sub_cd6a26(&[0_i64]);
            l.v50 = (0_i64 as i128);
            let _ = ((l.v49.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (l.v49, (l.v50 as i64));
            return Some(102);
        }
        102 => {
            let _ = ((l.v81.wrapping_add(0_i64)), 0_i64);
            let _ = sub_ef8e70(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(5624_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_f05d0a(&[0_i64, 0_i64]);
            let _ = sub_f34ba8(&[0_i64]);
            let _ = sub_cd7810(&[0_i64, (0_i64.wrapping_add(152_i64))]);
            l.v51 = ((l.v81.wrapping_add(0_i64)).wrapping_add(0_i64));
            l.v52 = 0_i64;
            return Some(if (((l.v81.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 103 } else { 104 });
        }
        103 => {
            l.v51 = 0_i64;
            return Some(104);
        }
        104 => {
            l.v53 = 1_i64;
            return Some(if (((l.v81.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 105 } else { 106 });
        }
        105 => {
            l.v52 = ((l.v81.wrapping_add(0_i64)).wrapping_add(2_i64));
            l.v53 = ((l.v81.wrapping_add(0_i64)).wrapping_add(1_i64));
            return Some(106);
        }
        106 => {
            l.v60 = (l.v80.wrapping_add(112_i64));
            let _ = (0_i64, (l.v80.wrapping_add(80_i64)));
            let _ = (((l.v81.wrapping_add(0_i64)).wrapping_add(3_i64)), l.v72);
            let _ = (((l.v81.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v67);
            let _ = (((l.v81.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v48);
            let _ = (((l.v81.wrapping_add(1_i64)).wrapping_add(2_i64)), (l.v68 as i64));
            let _ = (((l.v81.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v69);
            let _ = (((l.v81.wrapping_add(2_i64)).wrapping_add(1_i64)), (l.v78 as i64));
            let _ = (((l.v81.wrapping_add(2_i64)).wrapping_add(3_i64)), l.v79);
            let _ = (((l.v81.wrapping_add(0_i64)).wrapping_add(0_i64)), l.a2);
            let _ = (((l.v81.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v71);
            let _ = (((l.v81.wrapping_add(0_i64)).wrapping_add(2_i64)), (l.v75.wrapping_add(1_i64)));
            let _ = (((l.v81.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v51);
            let _ = (((l.v81.wrapping_add(3_i64)).wrapping_add(1_i64)), l.v53);
            let _ = (((l.v81.wrapping_add(3_i64)).wrapping_add(2_i64)), l.v52);
            let _ = (((l.v81.wrapping_add(3_i64)).wrapping_add(3_i64)), l.v70);
            // ((void (*)(void))sub_D0B8A7)();
            let _ = sub_ce526a(&[0_i64]);
            let _ = sub_3f795d(&[(0_i64.wrapping_add(32_i64)), (0_i64.wrapping_add(40_i64))]);
            let _ = sub_cd2f07(&[(0_i64.wrapping_add(120_i64)), (0_i64.wrapping_add(128_i64))]);
            let _ = sub_cf5237(&[(0_i64.wrapping_add(152_i64)), (0_i64.wrapping_add(160_i64))]);
            l.v54 = (l.v80.wrapping_add(56_i64));
            l.v55 = (l.v80.wrapping_add(64_i64));
            return Some(107);
        }
        107 => {
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            let _ = sub_cf5237(&[(0_i64.wrapping_add(176_i64)), (0_i64.wrapping_add(184_i64))]);
            let _ = free(&[0_i64]);
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xd0a4ed | size=4835B | source=crates/kr-services/src/spin_wheels.rs:361
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d0a4ed(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut l = LocalsD0A4ED {
        a1,
        a2,
        a3,
        a4,
        n: 0_u64,
        ptr: 0_i64,
        v10: 0_i64,
        v11: 0_u8,
        v12: 0_u8,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i128,
        v17: 0_i128,
        v18: 0_i128,
        v19: 0.0_f64,
        v20: 0.0_f64,
        v21: 0_i128,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0.0_f64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i128,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0.0_f64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0.0_f64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_u64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0.0_f64,
        v44: 0_i64,
        v45: 0_i128,
        v46: 0_i64,
        v47: 0_i32,
        v48: 0_i64,
        v49: 0_i64,
        v50: 0_i128,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v6: 0.0_f64,
        v60: 0_i64,
        v61: 0.0_f64,
        v62: 0.0_f64,
        v64: 0_i128,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i128,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v75: 0_i64,
        v76: 0_i128,
        v77: 0_i128,
        v78: 0_i128,
        v79: 0_i64,
        v8: 0_i128,
        v80: 0_i64,
        v81: 0_i64,
        v9: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_d0a4ed_part0(&mut l, _pc),
            1 => sub_d0a4ed_part1(&mut l, _pc),
            2 => sub_d0a4ed_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0xd0b9b3 | source=crates/kr-services/src/spin_wheels.rs:361 | blocks=110 | chunks=3
#[allow(dead_code)]
struct LocalsD0B9B3 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    i: i64,
    n: u64,
    ptr: i64,
    v10: i64,
    v11: u8,
    v12: u8,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i128,
    v17: i128,
    v18: i128,
    v19: f64,
    v20: i64,
    v21: i128,
    v22: i64,
    v23: i64,
    v24: f64,
    v25: i64,
    v26: i64,
    v27: i128,
    v28: i64,
    v29: i64,
    v30: f64,
    v31: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: f64,
    v39: i64,
    v4: i64,
    v40: u64,
    v41: i64,
    v42: i64,
    v43: f64,
    v44: i64,
    v45: i128,
    v46: i64,
    v47: i32,
    v48: i64,
    v49: i64,
    v50: i128,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v6: i64,
    v60: f64,
    v61: f64,
    v63: i128,
    v65: i64,
    v66: i64,
    v67: i128,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v74: i64,
    v75: i128,
    v76: i128,
    v77: i128,
    v78: i64,
    v79: i64,
    v8: i128,
    v80: i64,
    v9: i64,
}

// split-helper 1/3 | addr=0xd0b9b3 | source=crates/kr-services/src/spin_wheels.rs:361 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_d0b9b3_part0(l: &mut LocalsD0B9B3, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1778620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2f07 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54bf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf4d10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5215 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5237 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0cc32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0cc77 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba28f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eed064 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef7e6c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e62 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f249b1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f2e760 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f34ba8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // core::panic::Location *v57;
            // __m256i v59;
            // __m256i v62;
            l.v4 = l.a3;
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ({ let _ = 0_i64; 0_i64 });
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[l.v80]), 0_i64])]) != 65535_i64) { 1 } else { 3 });
        }
        1 => {
            let _ = sub_cfd355(&[0_i64]);
            let _ = sub_d0cc77(&[l.a1]);
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            let _ = qmemcpy(&[l.v79, l.a1, 0_i64]);
            l.v6 = l.v4;
            l.v7 = (l.v4.wrapping_add(1_i64));
            return Some(if (l.v4 == 2_i64) { 4 } else { 27 });
        }
        4 => {
            l.v8 = (l.v7 as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v4.wrapping_add(3_i64)));
            let _ = (0_i64, (l.v8 as i64));
            l.v9 = 13_i64;
            return Some(if ((l.v8 as i64) != 3_i64) { 5 } else { 6 });
        }
        5 => {
            l.v9 = (0_i64.wrapping_add(3_i64));
            return Some(6);
        }
        6 => {
            l.v10 = 0_i64;
            return Some(if ((l.v8 as i64) != 3_i64) { 7 } else { 8 });
        }
        7 => {
            l.v10 = (0_i64.wrapping_add(2_i64));
            return Some(8);
        }
        8 => {
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = ((l.v63 as i64), 0_i64);
            l.v11 = (sub_cf5215(&[(0_i64.wrapping_add(1_i64)), 0_i64, 0_i64, 0_i64]) as u8);
            l.n = (0_i64 as u64);
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_eba294(&[0_i64, (0_i64.wrapping_add(8_i64)), (0_i64.wrapping_add(9_i64))]);
            return Some(if (((l.v80.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 9 } else { 11 });
        }
        9 => {
            return Some(15);
        }
        10 => {
            return Some(11);
        }
        11 => {
            l.v12 = ((l.v11 as i64) as u8);
            l.v13 = ((5_i64.wrapping_mul((l.v11 as i64))).wrapping_add(5_i64));
            l.v14 = 0_i64;
            return Some(if ((l.v12 as i64) != 0_i64) { 12 } else { 13 });
        }
        12 => {
            l.v14 = 0_i64;
            return Some(13);
        }
        13 => {
            let _ = (l.v74, (l.v80.wrapping_add(0_i64)));
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
            return Some(if (((l.v80.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 14 } else { 16 });
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v56 = l.v74;
            let _ = (l.v74, ((l.v80.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            return Some(25);
        }
        16 => {
            let _ = (l.v74, (l.v80.wrapping_add(0_i64)));
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v63 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), (l.n as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
            return Some(if ((l.v79.wrapping_add(17_i64)) == -1_i64) { 17 } else { 21 });
        }
        17 => {
            return Some(18);
        }
        18 => {
            let _ = ((l.v80.wrapping_add(0_i64)), 0_i64);
            let _ = sub_ef8e70(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(5624_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
            let _ = sub_f34ba8(&[0_i64]);
            let _ = (((l.v80.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v68);
            let _ = (((l.v80.wrapping_add(0_i64)).wrapping_add(2_i64)), _mm_loadu_si128(&[(l.v67 as i64)]));
            let _ = (((l.v80.wrapping_add(0_i64)).wrapping_add(0_i64)), l.a2);
            let _ = (((l.v80.wrapping_add(0_i64)).wrapping_add(1_i64)), 2_i64);
            let _ = sub_d0cc32(&[(0_i64.wrapping_add(20_i64)), (0_i64.wrapping_add(21_i64))]);
            let _ = sub_cd545e(&[0_i64]);
            return Some(19);
        }
        19 => {
            let _ = sub_3f795d(&[(0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(5_i64))]);
            let _ = sub_cd2f07(&[(0_i64.wrapping_add(10_i64)), (0_i64.wrapping_add(11_i64))]);
            let _ = sub_cf5237(&[(0_i64.wrapping_add(14_i64)), (0_i64.wrapping_add(15_i64))]);
            l.v54 = (l.v79.wrapping_add(7_i64));
            l.v55 = (l.v79.wrapping_add(8_i64));
            return Some(109);
        }
        20 => {
            return Some(21);
        }
        21 => {
            let _ = sub_eba28f(&[0_i64, (0_i64.wrapping_add(18_i64)), (0_i64.wrapping_add(19_i64))]);
            return Some(if (((l.v80.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 22 } else { 24 });
        }
        22 => {
            let _ = (l.v74, (l.v80.wrapping_add(0_i64)));
            l.v15 = sub_1778620(&[0_i64, 0_i64]);
            let _ = sub_cd6a26(&[0_i64]);
            l.v16 = (l.v74 as i128);
            let _ = ((l.v15.wrapping_add(1_i64)), (l.v74.wrapping_add(16_i64)));
            let _ = (l.v15, (l.v16 as i64));
            return Some(18);
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v56 = l.v74;
            let _ = (l.v74, ((l.v80.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            return Some(25);
        }
        25 => {
            return Some(26);
        }
        26 => {
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(27);
        }
        27 => {
            l.v70 = l.v4;
            let _ = (l.v74, l.v6);
            l.v17 = ((l.v4.wrapping_add(3_i64)) as i128);
            let _ = ((l.v74.wrapping_add(8_i64)), l.v7);
            let _ = ((l.v74.wrapping_add(24_i64)), (l.v17 as i64));
            l.v18 = ((l.v4.wrapping_add(7_i64)) as i128);
            l.v75 = ((l.v4.wrapping_add(5_i64)) as i128);
            l.v76 = ((l.v18 as i64) as i128);
            let _ = ((l.a2.wrapping_add(464_i64)), 1_i64);
            l.v19 = ((l.v74.wrapping_add(24_i64)) as f64);
            l.v20 = (l.v74.wrapping_add(32_i64));
            let _ = ((l.v21 as i64), sub_cd54bf(&[(0_i64.wrapping_add(32_i64)), 0_i64]));
            let _ = (0_i64, (l.v21 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = sub_f2e760(&[0_i64, (0_i64.wrapping_add(32_i64))]);
            l.v22 = (0_i64.wrapping_add(2_i64));
            l.ptr = l.v4;
            l.v66 = (0_i64.wrapping_add(1_i64));
            return Some(if (l.v20 != 0_i64) { 28 } else { 31 });
        }
        28 => {
            l.v65 = (0_i64.wrapping_add(2_i64));
            l.v23 = ((0_i64.wrapping_add(1_i64)).wrapping_add((344_i64.wrapping_mul((0_i64.wrapping_add(2_i64))))));
            l.v24 = ((l.v19 as i64) as f64);
            l.v25 = 0_i64;
            l.v60 = ((l.v19 as i64) as f64);
            return Some(29);
        }
        29 => {
            let _ = sub_cf4d10(&[0_i64, 0_i64]);
            let _ = qmemcpy(&[l.v23, l.v80, 344_i64]);
            l.v25 = (l.v25 as i64).wrapping_sub(1_i64) as i64;
            l.v23 = (l.v23.wrapping_add(344_i64));
            let _ = ((l.v24 as i64), 408_i64);
            return Some(if ((l.v20.wrapping_neg()) != l.v25) { 29 } else { 30 });
        }
        30 => {
            l.v22 = (l.v65.wrapping_sub(l.v25));
            l.v19 = ((l.v60 as i64) as f64);
            return Some(31);
        }
        31 => {
            l.v26 = (0_i64.wrapping_add(0_i64));
            l.v69 = 0_i64;
            return Some(if (((((((l.v79.wrapping_add(23_i64)) as u64) >> 8) as u8) as i64) == 0_i64) && (sub_eed064(&[0_i64, 0_i64]) != 0_i64)) { 32 } else { 33 });
        }
        32 => {
            l.v69 = (l.v75 as i64);
            return Some(33);
        }
        33 => {
            return Some(if (((((((l.v79.wrapping_add(23_i64)) as u64) >> 8) as u8) as i64) == 1_i64) && ((l.a2.wrapping_add(3936_i64)) == 5_i64)) { 34 } else { 38 });
        }
        34 => {
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_ef8e62(&[0_i64, 0_i64, (0_i64.wrapping_add(8_i64))]);
            return Some(if (((l.v80.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 35 } else { 37 });
        }
        35 => {
            l.v56 = 0_i64;
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v80.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            return Some(26);
        }
        36 => {
            return Some(37);
        }
        37 => {
            let _ = (0_i64, (l.v80.wrapping_add(0_i64)));
            let _ = sub_eadb57(&[0_i64, (0_i64.wrapping_add(3944_i64)), 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            return Some(38);
        }
        38 => {
            l.v71 = l.v26;
            let _ = sub_ef7e6c(&[0_i64, 0_i64, 0_i64]);
            let _ = ((l.v27 as i64), sub_cd54bf(&[0_i64, 0_i64]));
            l.v77 = ((l.v27 as i64) as i128);
            l.v78 = 0_i64;
            let _ = sub_f249b1(&[0_i64, 0_i64]);
            l.v28 = l.v78;
            l.v65 = l.v22;
            return Some(if (l.v20 != 0_i64) { 39 } else { 44 });
        }
        39 => {
            l.v29 = (((l.v77 as i64).wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_mul(l.v78))));
            l.v30 = ((l.v19 as i64) as f64);
            l.v31 = ((l.v19 as i64).wrapping_add(376_i64));
            l.i = 0_i64;
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xd0b9b3 | source=crates/kr-services/src/spin_wheels.rs:361 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_d0b9b3_part1(l: &mut LocalsD0B9B3, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1778520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177cc50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a53c60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6eb60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd549c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ce526a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0a0ab = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0b7d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0b96e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0cc32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd1a4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eef81c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8a5c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef91a9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f181dc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f34daa = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if (l.i != l.v20) { 41 } else { 43 });
        }
        41 => {
            let _ = ((l.v29.wrapping_add((8_i64.wrapping_mul(l.i)))), sub_d0b96e(&[0_i64, 0_i64]));
            l.v31 = (l.v31 as i64).wrapping_add(51_i64);
            return Some(40);
        }
        42 => {
            l.i = (l.i as i64).wrapping_add(1_i64) as i64;
            return Some(40);
        }
        43 => {
            l.v28 = (l.v28 as i64).wrapping_add(l.i);
            l.v19 = ((l.v30 as i64) as f64);
            return Some(44);
        }
        44 => {
            l.v78 = l.v28;
            return Some(if ((l.v79.wrapping_add(10_i64)) != -1_i64) { 45 } else { 67 });
        }
        45 => {
            l.v33 = (l.a2.wrapping_add(3936_i64));
            l.v61 = (((l.v79.wrapping_add(13_i64)).wrapping_mul((l.v79.wrapping_add(22_i64)))) as f64);
            return Some(if (((((((l.v79.wrapping_add(23_i64)) as u64) >> 8) as u8) as i64) == 1_i64) && ((((l.v79.wrapping_add(23_i64)) as u8) as i64) != 0_i64)) { 46 } else { 47 });
        }
        46 => {
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            return Some(48);
        }
        47 => {
            let _ = sub_30da80(&[0_i64, (0_i64.wrapping_add(11_i64)), (0_i64.wrapping_add(12_i64))]);
            return Some(48);
        }
        48 => {
            return Some(if (l.v33 == 5_i64) { 49 } else { 62 });
        }
        49 => {
            return Some(if (sub_edd1a4(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(3944_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(3952_i64))]); 0_i64 }), 0_i64, 0_i64]) != 0_i64) { 50 } else { 51 });
        }
        50 => {
            l.v34 = sub_1778520(&[({ let _ = (0_i64, [((l.v63 as i64).wrapping_add(1_i64))]); 0_i64 }), (l.n as i64)]);
            return Some(52);
        }
        51 => {
            l.v34 = 0_i64;
            return Some(52);
        }
        52 => {
            return Some(if ((sub_d0a0ab(&[0_i64]) & 1_i64) == 0_i64) { 53 } else { 54 });
        }
        53 => {
            let _ = (l.v35, 0_i64);
            return Some(54);
        }
        54 => {
            l.v60 = (l.v35 as f64);
            l.v36 = sub_ef91a9(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(3944_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(3952_i64))]); 0_i64 }), 0_i64, 0_i64]);
            return Some(if (l.v36 != 0_i64) { 55 } else { 61 });
        }
        55 => {
            l.v37 = l.v36;
            return Some(if (l.v36 == 5_i64) { 56 } else { 60 });
        }
        56 => {
            let _ = sub_30da80(&[0_i64, ({ let _ = (0_i64, [((l.v63 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64]);
            let _ = sub_177cc50(&[0_i64, (0_i64.wrapping_sub((l.v61 as i64)))]);
            return Some(if (((l.v80.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 57 } else { 59 });
        }
        57 => {
            l.v56 = 0_i64;
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v80.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            return Some(26);
        }
        58 => {
            return Some(59);
        }
        59 => {
            let _ = (0_i64, (l.v80.wrapping_add(0_i64)));
            let _ = sub_eadb57(&[0_i64, (0_i64.wrapping_add(8_i64)), 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            l.v19 = ((l.v74.wrapping_add(24_i64)) as f64);
            l.v20 = (l.v74.wrapping_add(32_i64));
            return Some(60);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(62);
        }
        62 => {
            let _ = (((l.v80.wrapping_add(0_i64)).wrapping_add(0_i64)), -9223372036854775808_i64);
            let _ = sub_eef81c(&[0_i64, 0_i64]);
            return Some(if ((l.a2.wrapping_add(3936_i64)) == 255_i64) { 63 } else { 64 });
        }
        63 => {
            l.v33 = 0_i64;
            return Some(64);
        }
        64 => {
            l.v60 = (sub_a6eb60(&[0_i64]) as f64);
            l.v38 = ((l.v61 as i64) as f64);
            return Some(if ((l.v61 as i64) == ((0.0_f64).to_bits() as i64)) { 65 } else { 66 });
        }
        65 => {
            l.v38 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(66);
        }
        66 => {
            l.v61 = ((l.v38 as i64) as f64);
            l.v39 = ((l.v63 as i64).wrapping_add(1_i64));
            l.v40 = ((l.n as i64) as u64);
            let _ = sub_a53c60(&[0_i64]);
            let _ = (((l.v80.wrapping_add(0_i64)).wrapping_add(0_i64)), (l.v79.wrapping_add(7_i64)));
            let _ = (((l.v80.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v80.wrapping_add(0_i64)).wrapping_add(2_i64)), 0_i64);
            let _ = (((l.v80.wrapping_add(0_i64)).wrapping_add(3_i64)), 0_i64);
            let _ = sub_cd549c(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
            l.v41 = (0_i64.wrapping_add(1_i64));
            let _ = sub_f181dc(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(5624_i64))]); 0_i64 }), 0_i64, 0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64]);
            let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), 0_i64]);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            return Some(67);
        }
        67 => {
            l.v42 = (408_i64.wrapping_mul(l.v20));
            l.v72 = ((408_i64.wrapping_mul(l.v20)).wrapping_add((l.v19 as i64)));
            l.v60 = ((l.v19 as i64) as f64);
            l.v61 = ((l.v19 as i64) as f64);
            return Some(68);
        }
        68 => {
            return Some(if true { 69 } else { 96 });
        }
        69 => {
            return Some(if (l.v42 == 0_i64) { 70 } else { 80 });
        }
        70 => {
            let _ = sub_d0b7d0(&[0_i64, 0_i64, 0_i64]);
            l.v46 = l.v65;
            let _ = sub_ef8a5c(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v4 = l.ptr;
            return Some(if ((((((l.v79.wrapping_add(23_i64)) as u64) >> 8) as u8) as i64) == 0_i64) { 71 } else { 75 });
        }
        71 => {
            let _ = ((l.v63 as i64), 0_i64);
            l.n = (0_i64 as u64);
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_177cc50(&[0_i64, 0_i64]);
            return Some(if (((l.v80.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 72 } else { 74 });
        }
        72 => {
            l.v56 = 0_i64;
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v80.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            return Some(26);
        }
        73 => {
            return Some(74);
        }
        74 => {
            let _ = (0_i64, (l.v80.wrapping_add(0_i64)));
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = (((l.v80.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.v63 as i64));
            let _ = (((l.v80.wrapping_add(0_i64)).wrapping_add(3_i64)), (l.n as i64));
            let _ = (((l.v80.wrapping_add(0_i64)).wrapping_add(0_i64)), 5_i64);
            let _ = sub_ef8e70(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(5624_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
            return Some(75);
        }
        75 => {
            return Some(if ((l.v79.wrapping_add(14_i64)) == -1_i64) { 76 } else { 77 });
        }
        76 => {
            l.v47 = (0_i64 as i32);
            return Some(78);
        }
        77 => {
            l.v47 = ((l.v79.wrapping_add(15_i64)) as i32);
            return Some(78);
        }
        78 => {
            let _ = sub_f34daa(&[(0_i64.wrapping_add(3_i64)), l.a2, (0_i64.wrapping_add(5_i64)), (0_i64.wrapping_add(6_i64)), 0_i64, (0_i64.wrapping_add(16_i64)), (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(2_i64))]);
            let _ = (((l.v80.wrapping_add(0_i64)).wrapping_add(3_i64)), l.v71);
            let _ = (((l.v80.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v66);
            let _ = (((l.v80.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v46);
            let _ = (((l.v80.wrapping_add(1_i64)).wrapping_add(2_i64)), (l.v67 as i64));
            let _ = (((l.v80.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v68);
            let _ = (((l.v80.wrapping_add(2_i64)).wrapping_add(1_i64)), (l.v77 as i64));
            let _ = (((l.v80.wrapping_add(2_i64)).wrapping_add(3_i64)), l.v78);
            let _ = (((l.v80.wrapping_add(0_i64)).wrapping_add(0_i64)), l.a2);
            let _ = (((l.v80.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v70);
            let _ = (((l.v80.wrapping_add(0_i64)).wrapping_add(2_i64)), (l.v74.wrapping_add(8_i64)));
            let _ = (((l.v80.wrapping_add(3_i64)).wrapping_add(3_i64)), l.v69);
            let _ = sub_d0cc32(&[(0_i64.wrapping_add(20_i64)), (0_i64.wrapping_add(21_i64))]);
            let _ = sub_ce526a(&[0_i64]);
            return Some(19);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xd0b9b3 | source=crates/kr-services/src/spin_wheels.rs:361 | blocks=80..110
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_d0b9b3_part2(l: &mut LocalsD0B9B3, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1778620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2f07 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ce526a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5237 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0b7d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0cc32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba28f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef6369 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f05d0a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f34ba8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(if (((l.v61 as i64).wrapping_add(64_i64)) == 2_i64) { 81 } else { 83 });
        }
        81 => {
            return Some(96);
        }
        82 => {
            return Some(83);
        }
        83 => {
            let _ = (((l.v67 as i64).wrapping_add(0_i64)), 0_i64);
            l.v68 = 0_i64;
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_eba294(&[0_i64, (0_i64.wrapping_add(8_i64)), (0_i64.wrapping_add(9_i64))]);
            return Some(if (((l.v80.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 84 } else { 86 });
        }
        84 => {
            return Some(88);
        }
        85 => {
            return Some(86);
        }
        86 => {
            let _ = (0_i64, (l.v80.wrapping_add(0_i64)));
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            l.v43 = ((l.v61 as i64) as f64);
            let _ = sub_eba294(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v61 as i64).wrapping_add(352_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v61 as i64).wrapping_add(360_i64))]); 0_i64 })]);
            return Some(if ((((l.v80.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) || ({ let _ = ({ let _ = 0_i64; (l.v80.wrapping_add(0_i64)) }); ({ let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]); ({ let _ = sub_cd7806(&[0_i64]); ({ let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]); ({ let _ = sub_ef6369(&[0_i64, (0_i64.wrapping_add(104_i64))]); (((l.v80.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) }) }) }) }) })) { 87 } else { 90 });
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.v56 = 0_i64;
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v80.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            return Some(26);
        }
        89 => {
            return Some(90);
        }
        90 => {
            let _ = (0_i64, (l.v80.wrapping_add(0_i64)));
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = ((0_i64.wrapping_add(3_i64)), l.v68);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v67 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
            return Some(if ((l.v79.wrapping_add(17_i64)) != -1_i64) { 91 } else { 95 });
        }
        91 => {
            let _ = sub_eba28f(&[0_i64, (0_i64.wrapping_add(18_i64)), (0_i64.wrapping_add(19_i64))]);
            return Some(if (((l.v80.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 92 } else { 94 });
        }
        92 => {
            l.v56 = 0_i64;
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v80.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            return Some(26);
        }
        93 => {
            return Some(94);
        }
        94 => {
            let _ = (0_i64, (l.v80.wrapping_add(0_i64)));
            l.v44 = sub_1778620(&[0_i64, 0_i64]);
            let _ = sub_cd6a26(&[0_i64]);
            l.v45 = (0_i64 as i128);
            let _ = ((l.v44.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (l.v44, (l.v45 as i64));
            return Some(95);
        }
        95 => {
            let _ = ((l.v61 as i64), 408_i64);
            let _ = ((l.v80.wrapping_add(0_i64)), 0_i64);
            let _ = sub_ef8e70(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(5624_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
            l.v42 = (l.v42 as i64).wrapping_sub(408_i64);
            return Some(68);
        }
        96 => {
            let _ = sub_d0b7d0(&[0_i64, 0_i64, 0_i64]);
            let _ = ((l.v63 as i64), 0_i64);
            l.n = (0_i64 as u64);
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_eba294(&[0_i64, (0_i64.wrapping_add(8_i64)), (0_i64.wrapping_add(9_i64))]);
            return Some(if ((((l.v80.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) || ({ let _ = ({ let _ = 0_i64; (l.v80.wrapping_add(0_i64)) }); ({ let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]); ({ let _ = sub_cd7806(&[0_i64]); ({ let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]); ({ let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]); ({ let _ = ({ l.v4 = l.ptr; (l.v4 as i64) }); ({ let _ = ({ l.v48 = l.v65; (l.v48 as i64) }); (((l.v80.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) }) }) }) }) }) }) })) { 97 } else { 99 });
        }
        97 => {
            l.v56 = 0_i64;
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v80.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            return Some(26);
        }
        98 => {
            return Some(99);
        }
        99 => {
            let _ = (0_i64, (l.v80.wrapping_add(0_i64)));
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v63 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), (l.n as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
            return Some(if ((l.v79.wrapping_add(17_i64)) != -1_i64) { 100 } else { 104 });
        }
        100 => {
            let _ = sub_eba28f(&[0_i64, (0_i64.wrapping_add(18_i64)), (0_i64.wrapping_add(19_i64))]);
            return Some(if (((l.v80.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 101 } else { 103 });
        }
        101 => {
            l.v56 = 0_i64;
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v80.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            return Some(26);
        }
        102 => {
            return Some(103);
        }
        103 => {
            let _ = (0_i64, (l.v80.wrapping_add(0_i64)));
            l.v49 = sub_1778620(&[0_i64, 0_i64]);
            let _ = sub_cd6a26(&[0_i64]);
            l.v50 = (0_i64 as i128);
            let _ = ((l.v49.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (l.v49, (l.v50 as i64));
            return Some(104);
        }
        104 => {
            let _ = ((l.v80.wrapping_add(0_i64)), 0_i64);
            let _ = sub_ef8e70(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(5624_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_f05d0a(&[0_i64, 0_i64]);
            let _ = sub_f34ba8(&[0_i64]);
            let _ = sub_cd7810(&[0_i64, (0_i64.wrapping_add(14_i64))]);
            l.v51 = ((l.v80.wrapping_add(0_i64)).wrapping_add(0_i64));
            l.v52 = 0_i64;
            return Some(if (((l.v80.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 105 } else { 106 });
        }
        105 => {
            l.v51 = 0_i64;
            return Some(106);
        }
        106 => {
            l.v53 = 1_i64;
            return Some(if (((l.v80.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 107 } else { 108 });
        }
        107 => {
            l.v52 = ((l.v80.wrapping_add(0_i64)).wrapping_add(2_i64));
            l.v53 = ((l.v80.wrapping_add(0_i64)).wrapping_add(1_i64));
            return Some(108);
        }
        108 => {
            let _ = (((l.v80.wrapping_add(0_i64)).wrapping_add(3_i64)), l.v71);
            let _ = (((l.v80.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v66);
            let _ = (((l.v80.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v48);
            let _ = (((l.v80.wrapping_add(1_i64)).wrapping_add(2_i64)), (l.v67 as i64));
            let _ = (((l.v80.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v68);
            let _ = (((l.v80.wrapping_add(2_i64)).wrapping_add(1_i64)), (l.v77 as i64));
            let _ = (((l.v80.wrapping_add(2_i64)).wrapping_add(3_i64)), l.v78);
            let _ = (((l.v80.wrapping_add(0_i64)).wrapping_add(0_i64)), l.a2);
            let _ = (((l.v80.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v70);
            let _ = (((l.v80.wrapping_add(0_i64)).wrapping_add(2_i64)), (l.v74.wrapping_add(8_i64)));
            let _ = (((l.v80.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v51);
            let _ = (((l.v80.wrapping_add(3_i64)).wrapping_add(1_i64)), l.v53);
            let _ = (((l.v80.wrapping_add(3_i64)).wrapping_add(2_i64)), l.v52);
            let _ = (((l.v80.wrapping_add(3_i64)).wrapping_add(3_i64)), l.v69);
            let _ = sub_d0cc32(&[(0_i64.wrapping_add(20_i64)), (0_i64.wrapping_add(21_i64))]);
            let _ = sub_ce526a(&[0_i64]);
            let _ = sub_3f795d(&[(0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(5_i64))]);
            let _ = sub_cd2f07(&[(0_i64.wrapping_add(10_i64)), (0_i64.wrapping_add(11_i64))]);
            let _ = sub_cf5237(&[(0_i64.wrapping_add(14_i64)), (0_i64.wrapping_add(15_i64))]);
            l.v54 = (l.v79.wrapping_add(7_i64));
            l.v55 = (l.v79.wrapping_add(8_i64));
            return Some(109);
        }
        109 => {
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            let _ = sub_cf5237(&[(0_i64.wrapping_add(17_i64)), (0_i64.wrapping_add(18_i64))]);
            let _ = free(&[0_i64]);
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xd0b9b3 | size=4735B | source=crates/kr-services/src/spin_wheels.rs:361
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d0b9b3(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut l = LocalsD0B9B3 {
        a1,
        a2,
        a3,
        a4,
        i: 0_i64,
        n: 0_u64,
        ptr: 0_i64,
        v10: 0_i64,
        v11: 0_u8,
        v12: 0_u8,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i128,
        v17: 0_i128,
        v18: 0_i128,
        v19: 0.0_f64,
        v20: 0_i64,
        v21: 0_i128,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0.0_f64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i128,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0.0_f64,
        v31: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0.0_f64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_u64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0.0_f64,
        v44: 0_i64,
        v45: 0_i128,
        v46: 0_i64,
        v47: 0_i32,
        v48: 0_i64,
        v49: 0_i64,
        v50: 0_i128,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v6: 0_i64,
        v60: 0.0_f64,
        v61: 0.0_f64,
        v63: 0_i128,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i128,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v74: 0_i64,
        v75: 0_i128,
        v76: 0_i128,
        v77: 0_i128,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i128,
        v80: 0_i64,
        v9: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_d0b9b3_part0(&mut l, _pc),
            1 => sub_d0b9b3_part1(&mut l, _pc),
            2 => sub_d0b9b3_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xd0b7d0 | size=215B | source=crates/kr-services/src/spin_wheels.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d0b7d0(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i128 = 0_i128;
    let mut v16: i64 = 0_i64;
    let mut v17: i128 = 0_i128;
    let mut v18: i64 = 0_i64;
    let mut v6: u64 = 0_u64;
    let mut v7: i128 = 0_i128;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_184b37e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54bf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v6 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (a3.wrapping_sub(a2)).wrapping_div(_d) } }) as u64);
                let _ = ((v7 as i64), sub_cd54bf(&[(v6 as i64), 8_i64, 24_i64]));
                v15 = ((v7 as i64) as i128);
                v16 = 0_i64;
                result = sub_184b37e(&[(v15 as i64), (v6 as i64)]);
                v9 = v16;
                _pc = if (a3 != a2) { 1 } else { 4 };
            }
            1 => {
                v14 = a1;
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                v10 = (((v15 as i64).wrapping_add(1_i64)).wrapping_add((24_i64.wrapping_mul(v16))));
                v11 = ((v6 as i64).wrapping_neg());
                v12 = (a2.wrapping_add(360_i64));
                v13 = 0_i64;
                _pc = 2;
            }
            2 => {
                let _ = sub_30da80(&[(v17 as i64), (v12.wrapping_sub(1_i64)), v12]);
                result = v18;
                let _ = ((v10.wrapping_add(16_i64)), v18);
                let _ = (v10, (v17 as i64));
                v13 = (v13 as i64).wrapping_sub(1_i64) as i64;
                v10 = (v10 as i64).wrapping_add(24_i64);
                v12 = (v12 as i64).wrapping_add(51_i64);
                _pc = if (v11 != v13) { 2 } else { 3 };
            }
            3 => {
                v9 = (v9 as i64).wrapping_sub(v13);
                a1 = v14;
                _pc = 4;
            }
            4 => {
                let _ = ((a1.wrapping_add(16_i64)), v9);
                let _ = (a1, (v15 as i64));
                return result;
            }
            5 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xd0b8a7 | size=92B | source=crates/kr-services/src/spin_wheels.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d0b8a7(mut a1: i64, mut a2: i64) -> i64 {
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d002d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0032d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // field: EntrypointRequest::payload_arg (u64 @ +32)
    v2 = (a1.wrapping_add(32_i64));
    let _ = ((v5.wrapping_add(18_i64)), (a1.wrapping_add(16_i64)));
    let _ = ((v5.wrapping_add(16_i64)), a1);
    let _ = ((v5.wrapping_add(0_i64)), 10_i64);
    let _ = qmemcpy(&[(v5.wrapping_add(1_i64)), a2, 120_i64]);
    let _ = ((v5.wrapping_add(19_i64)), v2);
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    v3 = (a1.wrapping_add(24_i64));
    let _ = sub_d002d0(&[v3, v5]);
    return sub_d0032d(&[v3]);
    0_i64
}

// evidence=ida-playable | addr=0xd0b903 | size=107B | source=crates/kr-services/src/spin_wheels.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d0b903(mut a1: i64) -> i64 {
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2f07 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5237 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0032d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = sub_3f795d(&[(a1.wrapping_add(4_i64)), (a1.wrapping_add(5_i64))]);
    let _ = sub_cd2f07(&[(a1.wrapping_add(15_i64)), (a1.wrapping_add(16_i64))]);
    let _ = sub_cf5237(&[(a1.wrapping_add(19_i64)), (a1.wrapping_add(20_i64))]);
    let _ = sub_3f795d(&[(a1.wrapping_add(7_i64)), (a1.wrapping_add(8_i64))]);
    let _ = sub_cf5237(&[(a1.wrapping_add(22_i64)), (a1.wrapping_add(23_i64))]);
    let _ = sub_d0032d(&[(a1.wrapping_add(13_i64))]);
    return sub_3f795d(&[(a1.wrapping_add(10_i64)), (a1.wrapping_add(11_i64))]);
    0_i64
}

// evidence=ida-playable | addr=0xd0b96e | size=64B | source=crates/kr-services/src/spin_wheels.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_d0b96e(mut a1: i8, mut a2: f64) -> i64 {
    let result: f64;
    if (a1 & 1) != 0 {
        let mut v3: u128 = 0x402A_0000_0000_0000_u64 as u128;
        let _ = v3;
        let angle: f64 = (13.0_f64 - a2) * -6.283185307179586_f64 + 1.570796326794897_f64;
        v3 = angle.to_bits() as u128;
        return (v3 as u64) as i64;
    } else {
        result = (a2 + 13.0_f64) * 6.283185307179586_f64 + 1.570796326794897_f64;
    }
    result.to_bits() as i64
}

#[cfg(test)]
mod lifted_spin_wheels_tests {
    use super::sub_d0b96e;

    #[test]
    fn test_d0b96e_reverse_direction() {
        let bits = sub_d0b96e(1, 0.25) as u64;
        let got = f64::from_bits(bits);
        let expected = (13.0_f64 - 0.25_f64) * -6.283185307179586_f64 + 1.570796326794897_f64;
        assert_eq!(got.to_bits(), expected.to_bits());
    }

    #[test]
    fn test_d0b96e_forward_direction() {
        let bits = sub_d0b96e(0, 0.5) as u64;
        let got = f64::from_bits(bits);
        let expected = (0.5_f64 + 13.0_f64) * 6.283185307179586_f64 + 1.570796326794897_f64;
        assert_eq!(got.to_bits(), expected.to_bits());
    }
}

// evidence=ida-playable | addr=0xd0b9ae | size=5B | source=crates/kr-services/src/spin_wheels.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d0b9ae() -> i64 {
    #[allow(non_snake_case)] let sub_d0cc77 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    return sub_d0cc77(&[]);
    0_i64
}

// evidence=ida-playable | addr=0xd0d34e | size=59B | source=crates/kr-services/src/spin_wheels.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d0d34e(mut a1: i64, mut a2: i64) -> i64 {
    let mut v5: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_cff6a9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d002d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0032d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = ((v5.wrapping_add(0_i64)), 5_i64);
    let _ = sub_d002d0(&[a1, v5]);
    let _ = sub_cff6a9(&[a2]);
    return sub_d0032d(&[a1]);
    0_i64
}

// evidence=ida-playable | addr=0xd0d389 | size=8B | source=crates/kr-services/src/spin_wheels.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d0d389(mut a1: i64) -> i64 {
    #[allow(non_snake_case)] let sub_d0032d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    return sub_d0032d(&[a1]);
    0_i64
}

// evidence=ida-playable | addr=0xd0d9a0 | size=1152B | source=crates/kr-services/src/spin_wheels.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d0d9a0(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut v10: f64 = 0.0_f64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v14: i8 = 0_i8;
    let mut v15: i8 = 0_i8;
    let mut v16: i64 = 0_i64;
    let mut v18: f64 = 0.0_f64;
    let mut v19: f64 = 0.0_f64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i128 = 0_i128;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i128 = 0_i128;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cdd173 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d002d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0032d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eed064 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f34b6c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f37a8e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f37c9c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v5 = a1;
    if (a3 == -1_i64) {
        v7 = -1_i64;
    } else {
        v6 = a3;
        v15 = ((a2.wrapping_add(4120_i64)) as i8);
        let _ = ((v21.wrapping_add(1968_i64)), 0_i64);
        v14 = (sub_eed064(&[a2, 1_i64]) as i8);
        let _ = ((v21.wrapping_add(1976_i64)), 8_i64);
        let _ = ((v21.wrapping_add(1984_i64)), 0_i64);
        let _ = (v21, 2_i64);
        let _ = ((v21.wrapping_add(328_i64)), 2_i64);
        let _ = ((v21.wrapping_add(656_i64)), 2_i64);
        let _ = ((v21.wrapping_add(984_i64)), 2_i64);
        let _ = ((v21.wrapping_add(1312_i64)), 2_i64);
        let _ = ((v21.wrapping_add(1640_i64)), 2_i64);
        let _ = ((v21.wrapping_add(2000_i64)), 1_i64);
        v22 = 0_i64;
        let _ = ((v26.wrapping_add(1968_i64)), v6);
        let _ = ((v26.wrapping_add(1984_i64)), (v6.wrapping_add(2_i64)));
        let _ = qmemcpy(&[v26, v21, 1968_i64]);
        let _ = ((v27.wrapping_add(2_i64)), 0_i64);
        let _ = (v27, (v21.wrapping_add(1992_i64)));
        let _ = sub_cdd173(&[(v21.wrapping_add(1968_i64))]);
        if ((v15 as i64) != 0_i64) {
            let _ = sub_f37a8e(&[v21, v26, 0_i64, 13_i64]);
        } else {
            let _ = (v21, 2_i64);
        }
        let _ = sub_f37c9c(&[v26]);
        let _ = qmemcpy(&[v26, v21, 328_i64]);
        let _ = sub_f37a8e(&[v21, v26, 0_i64, 7_i64]);
        let _ = sub_f37c9c(&[(v26.wrapping_add(328_i64))]);
        let _ = qmemcpy(&[(v26.wrapping_add(328_i64)), v21, 328_i64]);
        let _ = sub_f37a8e(&[v21, v26, 0_i64, 4_i64]);
        let _ = sub_f37c9c(&[(v26.wrapping_add(656_i64))]);
        let _ = qmemcpy(&[(v26.wrapping_add(656_i64)), v21, 328_i64]);
        if ((v14 as i64) != 0_i64) {
            let _ = sub_f37a8e(&[v21, v26, 0_i64, 2_i64]);
            let _ = sub_f37c9c(&[(v26.wrapping_add(984_i64))]);
            let _ = qmemcpy(&[(v26.wrapping_add(984_i64)), v21, 328_i64]);
        }
        if ((v15 as i64) != 0_i64) {
            let _ = sub_f37a8e(&[v21, v26, 0_i64, 20_i64]);
        } else {
            let _ = (v21, 2_i64);
        }
        let _ = sub_f37c9c(&[(v26.wrapping_add(1312_i64))]);
        let _ = qmemcpy(&[(v26.wrapping_add(1312_i64)), v21, 328_i64]);
        let _ = sub_f37a8e(&[v21, v26, 0_i64, 11_i64]);
        let _ = sub_f37c9c(&[(v26.wrapping_add(1640_i64))]);
        let _ = qmemcpy(&[(v26.wrapping_add(1640_i64)), v21, 328_i64]);
        let _ = sub_ea90c1(&[v21, 0_i64, 7_i64]);
        let _ = sub_3f795d(&[(v27.wrapping_add(0_i64)), (v27.wrapping_add(1_i64))]);
        let _ = qmemcpy(&[v27, v21, 24_i64]);
        v16 = v26;
        v8 = (v21 as i128);
        v9 = sub_f34b6c(&[a2]);
        v19 = ((v10 as i64) as f64);
        if (((a2.wrapping_add(192_i64)).wrapping_add(488_i64)) == ((0.0_f64).to_bits() as i64)) {
            v18 = (((10.0_f64).to_bits() as i64) as f64);
        } else {
            v18 = (((a2.wrapping_add(192_i64)).wrapping_add(488_i64)) as f64);
        }
        let _ = sub_ea90c1(&[v21, 0_i64, 7_i64]);
        let _ = sub_3f795d(&[(v8 as i64), ((v8 as i64).wrapping_add(1_i64))]);
        v4 = v21;
        v3 = (v21.wrapping_add(8_i64));
        a3 = (v21.wrapping_add(16_i64));
        if ((v9 == 1_i64) && ((v19 as i64) >= (v18 as i64))) {
            let _ = sub_ea90c1(&[v21, 0_i64, 11_i64]);
            let _ = sub_3f795d(&[v4, v3]);
            v4 = v21;
            v3 = (v21.wrapping_add(8_i64));
            a3 = (v21.wrapping_add(16_i64));
        }
        v5 = a1;
        v7 = v16;
    }
    v11 = (v5.wrapping_add(4_i64));
    v24 = (v5.wrapping_add(2_i64));
    v23 = (v5 as i128);
    let _ = (v21, v7);
    let _ = qmemcpy(&[(v21.wrapping_add(8_i64)), (v26.wrapping_add(8_i64)), 1984_i64]);
    let _ = ((v21.wrapping_add(1992_i64)), v4);
    let _ = ((v21.wrapping_add(2000_i64)), v3);
    v22 = a3;
    v25 = v11;
    v12 = (v5.wrapping_add(3_i64));
    let _ = sub_d002d0(&[v12, v21]);
    return sub_d0032d(&[v12]);
    0_i64
}

// evidence=ida-playable | addr=0xd0de20 | size=5B | source=crates/kr-services/src/spin_wheels.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d0de20() -> i64 {
    #[allow(non_snake_case)] let sub_d0dff6 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    return sub_d0dff6(&[]);
    0_i64
}
