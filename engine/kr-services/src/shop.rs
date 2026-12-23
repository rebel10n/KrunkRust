// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-services/src/shop.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED TYPES BEGIN (from _meta/rust-types.json) ---
use kr_platform::abi::Unresolved;

/// Recovered `ActivateCondition` (`kr-services::shop`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xb09750
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 1 serde fields from 0xb09750
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct ActivateCondition {
    pub delayTime: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `PriceCondition` (`kr-services::shop`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct PriceCondition {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `ProductDefinition` (`kr-services::shop`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xb09c80
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 3 serde fields from 0xb09c80
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct ProductDefinition {
    pub weight: Unresolved, // serde field name recovered; type unknown
    pub r#type: Unresolved, // serde field name recovered; type unknown
    pub feature: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `ProductPrice` (`kr-services::shop`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xb0fe50
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 3 serde fields from 0xb0fe50
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct ProductPrice {
    pub r#type: Unresolved, // serde field name recovered; type unknown
    pub amount: Unresolved, // serde field name recovered; type unknown
    pub time: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `PurchaseResponse` (`kr-services::shop`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xed0828
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 1 serde fields from 0xed0828
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct PurchaseResponse {
    pub products: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `Reward` (`kr-services::shop`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xec21fc
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 9 serde fields from 0xec21fc
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct Reward {
    pub _id: Unresolved, // serde field name recovered; type unknown
    pub itemId: Unresolved, // serde field name recovered; type unknown
    pub classId: Unresolved, // serde field name recovered; type unknown
    pub amount: Unresolved, // serde field name recovered; type unknown
    pub currency: Unresolved, // serde field name recovered; type unknown
    pub itemDefId: Unresolved, // serde field name recovered; type unknown
    pub discountValue: Unresolved, // serde field name recovered; type unknown
    pub feature: Unresolved, // serde field name recovered; type unknown
    pub updatedAt: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `Shop` (`kr-services::shop`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xede39f
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 11 serde fields from 0xede39f
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct Shop {
    pub products: Unresolved, // serde field name recovered; type unknown
    pub front: Unresolved, // serde field name recovered; type unknown
    pub _id: Unresolved, // serde field name recovered; type unknown
    pub title: Unresolved, // serde field name recovered; type unknown
    pub active: Unresolved, // serde field name recovered; type unknown
    pub sections: Unresolved, // serde field name recovered; type unknown
    pub label: Unresolved, // serde field name recovered; type unknown
    pub color: Unresolved, // serde field name recovered; type unknown
    pub colorSelected: Unresolved, // serde field name recovered; type unknown
    pub backgroundImage: Unresolved, // serde field name recovered; type unknown
    pub content: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `ShopContent` (`kr-services::shop`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xb153b0
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 5 serde fields from 0xb153b0
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct ShopContent {
    pub productId: Unresolved, // serde field name recovered; type unknown
    pub boosters: Unresolved, // serde field name recovered; type unknown
    pub disclaimer: Unresolved, // serde field name recovered; type unknown
    pub imageUrl: Unresolved, // serde field name recovered; type unknown
    pub productRef: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `ShopFront` (`kr-services::shop`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xede39f
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 11 serde fields from 0xede39f
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct ShopFront {
    pub products: Unresolved, // serde field name recovered; type unknown
    pub front: Unresolved, // serde field name recovered; type unknown
    pub _id: Unresolved, // serde field name recovered; type unknown
    pub title: Unresolved, // serde field name recovered; type unknown
    pub active: Unresolved, // serde field name recovered; type unknown
    pub sections: Unresolved, // serde field name recovered; type unknown
    pub label: Unresolved, // serde field name recovered; type unknown
    pub color: Unresolved, // serde field name recovered; type unknown
    pub colorSelected: Unresolved, // serde field name recovered; type unknown
    pub backgroundImage: Unresolved, // serde field name recovered; type unknown
    pub content: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `ShopFrontSection` (`kr-services::shop`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct ShopFrontSection {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `ShopV2` (`kr-services::shop`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xede39f
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 11 serde fields from 0xede39f
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct ShopV2 {
    pub products: Unresolved, // serde field name recovered; type unknown
    pub front: Unresolved, // serde field name recovered; type unknown
    pub _id: Unresolved, // serde field name recovered; type unknown
    pub title: Unresolved, // serde field name recovered; type unknown
    pub active: Unresolved, // serde field name recovered; type unknown
    pub sections: Unresolved, // serde field name recovered; type unknown
    pub label: Unresolved, // serde field name recovered; type unknown
    pub color: Unresolved, // serde field name recovered; type unknown
    pub colorSelected: Unresolved, // serde field name recovered; type unknown
    pub backgroundImage: Unresolved, // serde field name recovered; type unknown
    pub content: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `ThingRef` (`kr-services::shop`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xee3293
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 3 serde fields from 0xee3293
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct ThingRef {
    pub spinWheelId: Unresolved, // serde field name recovered; type unknown
    pub productId: Unresolved, // serde field name recovered; type unknown
    pub r#type: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `RewardDefinition` (`kr-services::shop`, kind: `enum`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde internally tagged enum from WASM/ELF rodata; discriminant layout unknown; IDA check: 0 hits for 'RewardDefinition' in Linux ELF krunker.i64 .rodata (WASM-only serde enum)
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RewardDefinition {
    /// No variant names recovered from WASM/ELF rodata yet.
    Unknown = 0,
}

// --- GENERATED TYPES END ---

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0xeec79e | source=crates/kr-services/src/shop.rs:454 | blocks=91 | chunks=3
#[allow(dead_code)]
struct LocalsEEC79E {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i32,
    i: i64,
    v10: i64,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i64,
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
    v6: i64,
    v62: f64,
    v63: i64,
    v65: i64,
    v66: i64,
    v67: f64,
    v68: f64,
    v69: f64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i128,
    v74: i64,
    v75: i128,
    v76: i64,
    v8: i64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/3 | addr=0xeec79e | source=crates/kr-services/src/shop.rs:454 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_eec79e_part0(l: &mut LocalsEEC79E, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_b68290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54ad = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cecc96 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf6ddb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9142 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eecd69 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eecf9e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eed046 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v5 = (l.a3.wrapping_add(192_i64));
            l.v6 = (l.a3.wrapping_add(200_i64));
            l.v7 = (168_i64.wrapping_mul(l.v6));
            return Some(if ((l.a5 as i64) != 0_i64) { 1 } else { 14 });
        }
        1 => {
            l.v8 = l.a4;
            let _ = ((l.v75 as i64), (l.a3.wrapping_add(192_i64)));
            let _ = (((l.v75 as i64).wrapping_add(1_i64)), (l.v5.wrapping_add(l.v7)));
            l.v76 = l.a2;
            l.v9 = 0_i64;
            return Some(if (l.v9 == 0_i64) { 2 } else { 4 });
        }
        2 => {
            l.v19 = 8_i64;
            l.i = 0_i64;
            l.v66 = 0_i64;
            return Some(19);
        }
        3 => {
            return Some(4);
        }
        4 => {
            l.v11 = l.v9;
            l.v12 = sub_ea9142(&[0_i64, 0_i64, 0_i64]);
            l.v14 = l.v13;
            let _ = (l.v13, l.v11);
            l.v70 = l.v12;
            l.v71 = l.v13;
            l.v72 = 1_i64;
            l.v74 = l.v76;
            l.v73 = ((l.v75 as i64) as i128);
            l.i = 1_i64;
            return Some(5);
        }
        5 => {
            return Some(if true { 6 } else { 13 });
        }
        6 => {
            l.v16 = sub_eecf9e(&[0_i64]);
            return Some(if (l.v16 == 0_i64) { 8 } else { 10 });
        }
        7 => {
            l.v72 = l.i;
            return Some(5);
        }
        8 => {
            return Some(13);
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.v17 = l.v16;
            return Some(if (l.i == l.v70) { 11 } else { 12 });
        }
        11 => {
            let _ = sub_eed046(&[0_i64, 0_i64]);
            l.v14 = l.v71;
            return Some(12);
        }
        12 => {
            let _ = ((l.v14.wrapping_add(0_i64)), l.v17);
            return Some(5);
        }
        13 => {
            l.v66 = l.v70;
            l.v19 = l.v71;
            return Some(18);
        }
        14 => {
            let _ = ((l.v73 as i64), sub_ea9142(&[0_i64, 0_i64, 0_i64]));
            let _ = (((l.v73 as i64).wrapping_add(1_i64)), l.v18);
            l.v74 = 0_i64;
            let _ = sub_eed046(&[0_i64, 0_i64]);
            l.v19 = ((l.v73 as i64).wrapping_add(1_i64));
            l.i = l.v74;
            return Some(15);
        }
        15 => {
            return Some(if (l.v7 != 0_i64) { 16 } else { 17 });
        }
        16 => {
            let _ = ((l.v19.wrapping_add((8_i64.wrapping_mul(l.i)))), l.v5);
            l.v5 = (l.v5 as i64).wrapping_add(168_i64);
            l.i = (l.i as i64).wrapping_add(1_i64) as i64;
            l.v7 = (l.v7 as i64).wrapping_sub(168_i64);
            return Some(15);
        }
        17 => {
            l.v66 = (l.v73 as i64);
            return Some(18);
        }
        18 => {
            l.v8 = l.a4;
            return Some(19);
        }
        19 => {
            return Some(if ((l.v8 != 0_i64) && (sub_cf6ddb(&[0_i64]) != 0_i64)) { 20 } else { 77 });
        }
        20 => {
            l.v69 = (sub_b68290(&[0_i64, 0_i64]) as f64);
            l.v68 = ((l.v69 as i64) as f64);
            l.v22 = (8_i64.wrapping_mul(l.i));
            l.v23 = 0_i64;
            return Some(21);
        }
        21 => {
            return Some(if (l.v22 != l.v23) { 22 } else { 40 });
        }
        22 => {
            l.v24 = (l.v19.wrapping_add(l.v23));
            l.v25 = (l.v24.wrapping_add(80_i64));
            return Some(if (l.v25 != 0_i64) { 23 } else { 24 });
        }
        23 => {
            l.v26 = (l.v24.wrapping_add(72_i64));
            l.v27 = (l.v26.wrapping_add(40_i64));
            l.v21 = (l.v26.wrapping_add(48_i64));
            return Some(25);
        }
        24 => {
            l.v27 = 0_i64;
            return Some(25);
        }
        25 => {
            l.v23 = (l.v23 as i64).wrapping_add(8_i64);
            return Some(if (sub_cecc96(&[0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 26 } else { 39 });
        }
        26 => {
            return Some(if (l.v25 == 0_i64) { 27 } else { 28 });
        }
        27 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(28);
        }
        28 => {
            l.v28 = (l.v24.wrapping_add(72_i64));
            return Some(if (l.v28 != 0_i64) { 29 } else { 30 });
        }
        29 => {
            l.v29 = (l.v28.wrapping_add(8_i64));
            return Some(31);
        }
        30 => {
            let _ = (l.v29, 0_i64);
            return Some(31);
        }
        31 => {
            l.v67 = (l.v29 as f64);
            l.v37 = sub_cd54ad(&[(0_i64.wrapping_add(424_i64))]);
            return Some(if ((l.v37 != 0_i64) && (l.v38 != 0_i64)) { 32 } else { 33 });
        }
        32 => {
            l.v68 = (sub_eecd69(&[0_i64, 0_i64]) as f64);
            return Some(33);
        }
        33 => {
            return Some(if ((l.v68 as i64) > ((l.v69 as i64).wrapping_sub((l.v67 as i64)))) { 34 } else { 37 });
        }
        34 => {
            l.v36 = (l.v19.wrapping_add((l.v23.wrapping_sub(8_i64))));
            return Some(35);
        }
        35 => {
            l.v35 = l.a1;
            return Some(85);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(40);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(21);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xeec79e | source=crates/kr-services/src/shop.rs:454 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_eec79e_part1(l: &mut LocalsEEC79E, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f6ca1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54ad = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cecc96 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ced1b5 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5215 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eecc4f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eecd69 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v39 = (l.v19.wrapping_sub(8_i64));
            return Some(41);
        }
        41 => {
            return Some(if (l.v22 != 0_i64) { 42 } else { 55 });
        }
        42 => {
            l.v40 = (l.v39.wrapping_add(1_i64));
            return Some(if ((l.v40.wrapping_add(80_i64)) != 0_i64) { 43 } else { 44 });
        }
        43 => {
            l.v41 = (l.v40.wrapping_add(72_i64));
            l.v42 = (l.v41.wrapping_add(40_i64));
            l.v21 = (l.v41.wrapping_add(48_i64));
            return Some(45);
        }
        44 => {
            l.v42 = 0_i64;
            return Some(45);
        }
        45 => {
            l.v39 = (l.v39 as i64).wrapping_add(1_i64) as i64;
            l.v22 = (l.v22 as i64).wrapping_sub(8_i64);
            return Some(if (sub_cecc96(&[0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 46 } else { 54 });
        }
        46 => {
            l.v43 = sub_cd54ad(&[(0_i64.wrapping_add(496_i64))]);
            l.v62 = (sub_eecd69(&[0_i64, 0_i64]) as f64);
            l.v45 = sub_177ccd0(&[0_i64, 0_i64]);
            return Some(if (l.v45 != 0_i64) { 47 } else { 48 });
        }
        47 => {
            l.v47 = sub_ced1b5(&[0_i64]);
            l.v46 = l.v48;
            return Some(49);
        }
        48 => {
            l.v47 = 0_i64;
            return Some(49);
        }
        49 => {
            return Some(if (fmax(&[(l.v62 as i64), sub_eecd69(&[0_i64, 0_i64])]) > ((l.v69 as i64).wrapping_add(((-172800000.0_f64).to_bits() as i64)))) { 50 } else { 52 });
        }
        50 => {
            l.v36 = l.v39;
            return Some(35);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(55);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(41);
        }
        55 => {
            l.v49 = l.v19;
            l.v50 = l.v19;
            return Some(56);
        }
        56 => {
            return Some(if (l.v50 != (l.v49.wrapping_add((8_i64.wrapping_mul(l.i))))) { 57 } else { 67 });
        }
        57 => {
            l.v63 = (l.v50.wrapping_add(8_i64));
            l.v51 = (l.v50.wrapping_add(72_i64));
            l.v65 = l.v50;
            l.v52 = ((l.v50.wrapping_add(80_i64)).wrapping_shl((7_i64 as u32)));
            return Some(58);
        }
        58 => {
            return Some(if (l.v52 == 0_i64) { 59 } else { 61 });
        }
        59 => {
            l.v49 = l.v19;
            l.v50 = l.v63;
            return Some(56);
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v53 = (l.v51.wrapping_add(40_i64));
            l.v54 = (l.v51.wrapping_add(48_i64));
            return Some(if (sub_cf5215(&[0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 62 } else { 64 });
        }
        62 => {
            return Some(65);
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v51 = (l.v51 as i64).wrapping_add(128_i64);
            l.v52 = (l.v52 as i64).wrapping_sub(128_i64);
            return Some(if (sub_cf5215(&[0_i64, 0_i64, 0_i64, 0_i64]) == 0_i64) { 58 } else { 65 });
        }
        65 => {
            let _ = sub_eecc4f(&[l.a1, 0_i64]);
            l._ret = sub_3f6ca1(&[0_i64, 0_i64, 0_i64]);
            return None;
        }
        66 => {
            return Some(67);
        }
        67 => {
            l.v55 = (8_i64.wrapping_mul(l.i));
            l.v56 = 0_i64;
            return Some(68);
        }
        68 => {
            return Some(if (l.v55 != l.v56) { 69 } else { 76 });
        }
        69 => {
            l.v32 = (l.v19.wrapping_add(l.v56));
            return Some(if ((l.v32.wrapping_add(80_i64)) != 0_i64) { 70 } else { 71 });
        }
        70 => {
            l.v57 = (l.v32.wrapping_add(72_i64));
            l.v58 = (l.v57.wrapping_add(40_i64));
            l.v21 = (l.v57.wrapping_add(48_i64));
            return Some(72);
        }
        71 => {
            l.v58 = 0_i64;
            return Some(72);
        }
        72 => {
            l.v56 = (l.v56 as i64).wrapping_add(8_i64);
            return Some(if (sub_cecc96(&[0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 73 } else { 75 });
        }
        73 => {
            return Some(84);
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(68);
        }
        76 => {
            return Some(89);
        }
        77 => {
            l.v30 = (8_i64.wrapping_mul(l.i));
            l.v31 = 0_i64;
            return Some(78);
        }
        78 => {
            return Some(if (l.v30 != l.v31) { 79 } else { 88 });
        }
        79 => {
            l.v32 = (l.v19.wrapping_add(l.v31));
            return Some(if ((l.v32.wrapping_add(80_i64)) != 0_i64) { 80 } else { 81 });
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xeec79e | source=crates/kr-services/src/shop.rs:454 | blocks=80..91
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_eec79e_part2(l: &mut LocalsEEC79E, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_3f6ca1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cecc96 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eecc4f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v33 = (l.v32.wrapping_add(72_i64));
            l.v34 = (l.v33.wrapping_add(40_i64));
            l.v10 = (l.v33.wrapping_add(48_i64));
            return Some(82);
        }
        81 => {
            l.v34 = 0_i64;
            return Some(82);
        }
        82 => {
            l.v31 = (l.v31 as i64).wrapping_add(8_i64);
            return Some(if (sub_cecc96(&[0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 83 } else { 87 });
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v35 = l.a1;
            l.v36 = l.v32;
            return Some(85);
        }
        85 => {
            let _ = sub_eecc4f(&[0_i64, 0_i64]);
            l._ret = sub_3f6ca1(&[0_i64, 0_i64, 0_i64]);
            return None;
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(78);
        }
        88 => {
            return Some(89);
        }
        89 => {
            let _ = (l.a1, 2_i64);
            l._ret = sub_3f6ca1(&[0_i64, 0_i64, 0_i64]);
            return None;
        }
        90 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xeec79e | size=1201B | source=crates/kr-services/src/shop.rs:454
// attributed_module=kr_services::shop | attr_crate=kr-services | attr_source=crates/kr-services/src/shop.rs:454 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_eec79e(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i32) -> i64 {
    let mut l = LocalsEEC79E {
        a1,
        a2,
        a3,
        a4,
        a5,
        i: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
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
        v6: 0_i64,
        v62: 0.0_f64,
        v63: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0.0_f64,
        v68: 0.0_f64,
        v69: 0.0_f64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i128,
        v74: 0_i64,
        v75: 0_i128,
        v76: 0_i64,
        v8: 0_i64,
        v9: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_eec79e_part0(&mut l, _pc),
            1 => sub_eec79e_part1(&mut l, _pc),
            2 => sub_eec79e_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0xef186f | size=2157B | source=crates/kr-services/src/shop.rs:532
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_ef186f(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut i: i64 = 0_i64;
    let mut j: i64 = 0_i64;
    let mut ptr: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: bool = false;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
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
    let mut v47: i64 = 0_i64;
    let mut v49: i64 = 0_i64;
    let mut v50: i64 = 0_i64;
    let mut v51: i128 = 0_i128;
    let mut v52: i64 = 0_i64;
    let mut v53: i64 = 0_i64;
    let mut v54: i128 = 0_i128;
    let mut v55: i64 = 0_i64;
    let mut v57: i128 = 0_i128;
    let mut v58: i64 = 0_i64;
    let mut v59: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v60: i64 = 0_i64;
    let mut v61: i64 = 0_i64;
    let mut v62: i64 = 0_i64;
    let mut v63: i64 = 0_i64;
    let mut v64: i64 = 0_i64;
    let mut v65: i64 = 0_i64;
    let mut v66: i64 = 0_i64;
    let mut v68: i64 = 0_i64;
    let mut v69: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v70: i64 = 0_i64;
    let mut v71: i64 = 0_i64;
    let mut v74: i64 = 0_i64;
    let mut v75: i64 = 0_i64;
    let mut v76: i64 = 0_i64;
    let mut v77: i64 = 0_i64;
    let mut v78: i128 = 0_i128;
    let mut v79: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v80: i64 = 0_i64;
    let mut v81: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ced4cc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5215 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab653 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf3a8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ed176d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd2e8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee675e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee893f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eef57f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eef81c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eefba8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef20dc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // core::panic::Location *v46;
                // __m256i v48;
                // __m256i v56;
                // __m256i v72;
                // core::panic::Location *v73;
                v6 = a1;
                v7 = (a1.wrapping_add(1_i64));
                let _ = ((v71.wrapping_add(0_i64)), a1);
                let _ = ((v71.wrapping_add(1_i64)), v7);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ({ let _ = 0_i64; 0_i64 });
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[0_i64]), 0_i64])]) != 65535_i64) { 1 } else { 3 };
            }
            1 => {
                let _ = sub_cfd355(&[0_i64]);
                let _ = sub_ee675e(&[0_i64]);
                return;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v11 = a3;
                v12 = (a3.wrapping_add(1_i64));
                v13 = (a3.wrapping_add(2_i64));
                v14 = (a3.wrapping_add(3_i64));
                v15 = ((if (a3 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                ptr = a3;
                v66 = v6;
                v65 = v7;
                _pc = if ((v15 as i64) != 0_i64) { 4 } else { 8 };
            }
            4 => {
                let _ = ((0_i64.wrapping_add(0_i64)), v12);
                let _ = ((0_i64.wrapping_add(1_i64)), v13);
                let _ = ((0_i64.wrapping_add(2_i64)), _mm_loadu_si128(&[v14]));
                _pc = if (0_i64 != 0_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
                let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
                let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
                let _ = ((0_i64.wrapping_add(1_i64)), 17_i64);
                let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
                let _ = ((0_i64.wrapping_add(3_i64)), 17_i64);
                let _ = (0_i64, 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                _pc = 6;
            }
            6 => {
                let _ = sub_ef20dc(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(304_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64))]);
                let _ = ((a2.wrapping_add(304_i64)), 0_i64);
                let _ = sub_cd545e(&[0_i64]);
                _pc = 47;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                v61 = v11;
                v49 = v12;
                v79 = (a3.wrapping_add(5_i64));
                v78 = (v14 as i128);
                v16 = (a2.wrapping_add(5624_i64));
                v59 = (a2.wrapping_add(5616_i64));
                v60 = v16;
                // (*(void (__fastcall **)(__m256i *))(v16 + 288))(a1: &v72);
                _pc = if ((0_i64.wrapping_add(0_i64)) == 5_i64) { 9 } else { 10 };
            }
            9 => {
                v52 = (0_i64.wrapping_add(3_i64));
                v51 = ((0_i64.wrapping_add(1_i64)) as i128);
                _pc = 13;
            }
            10 => {
                let _ = ((v51 as i64), 0_i64);
                v52 = 0_i64;
                _pc = if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 11 } else { 12 };
            }
            11 => {
                let _ = sub_cd6a26(&[0_i64]);
                _pc = 12;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                v62 = v13;
                v50 = (576_i64.wrapping_mul(v13));
                v17 = (a2.wrapping_add(320_i64));
                v18 = (a2.wrapping_add(328_i64));
                v19 = v17;
                _pc = if (v17 != 0_i64) { 14 } else { 15 };
            }
            14 => {
                v19 = (a2.wrapping_add(336_i64));
                _pc = 15;
            }
            15 => {
                let _ = (0_i64, (if (v17 != 0_i64) { 1_i64 } else { 0_i64 }));
                v50 = (v50 as i64).wrapping_add(v49);
                let _ = ((0_i64.wrapping_add(2_i64)), v17);
                let _ = ((0_i64.wrapping_add(3_i64)), v18);
                let _ = (0_i64, ({ let _ = (0_i64, [(if (v17 != 0_i64) { 1_i64 } else { 0_i64 })]); 0_i64 }));
                v74 = 0_i64;
                v63 = a2;
                v20 = (a2.wrapping_add(320_i64));
                v64 = (a2.wrapping_add(320_i64));
                v75 = v17;
                v76 = v18;
                v77 = v19;
                _pc = 16;
            }
            16 => {
                _pc = if true { 17 } else { 21 };
            }
            17 => {
                v21 = sub_eaf3a8(&[0_i64, 0_i64, 0_i64]);
                _pc = if (v21 == 0_i64) { 18 } else { 20 };
            }
            18 => {
                _pc = 21;
            }
            19 => {
                _pc = 20;
            }
            20 => {
                v23 = v22;
                let _ = sub_30da80(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v21.wrapping_add(8_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v21.wrapping_add(16_i64))]); 0_i64 })]);
                let _ = sub_ced4cc(&[0_i64, 0_i64]);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                _pc = 16;
            }
            21 => {
                i = v49;
                _pc = 22;
            }
            22 => {
                _pc = if (i != v50) { 23 } else { 39 };
            }
            23 => {
                v68 = (i.wrapping_add(576_i64));
                v25 = (i.wrapping_add(192_i64));
                v26 = (v25.wrapping_add(88_i64));
                j = (168_i64.wrapping_mul((i.wrapping_add(200_i64))));
                _pc = 25;
            }
            24 => {
                i = v68;
                _pc = 22;
            }
            25 => {
                _pc = if (j != 0_i64) { 26 } else { 38 };
            }
            26 => {
                v70 = j;
                _pc = if (sub_cf5215(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v25.wrapping_add(48_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v25.wrapping_add(56_i64))]); 0_i64 }), 0_i64, 0_i64]) != 0_i64) { 28 } else { 37 };
            }
            27 => {
                j = (v70.wrapping_sub(168_i64));
                _pc = 25;
            }
            28 => {
                let _ = sub_cd7810(&[0_i64, 0_i64]);
                _pc = if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 29 } else { 30 };
            }
            29 => {
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                _pc = 31;
            }
            30 => {
                v58 = (0_i64.wrapping_add(2_i64));
                v57 = (0_i64 as i128);
                _pc = 31;
            }
            31 => {
                v28 = ((v57 as i64).wrapping_add(1_i64));
                v29 = v58;
                _pc = if (sub_eef57f(&[0_i64, ({ let _ = (0_i64, [((v51 as i64).wrapping_add(1_i64))]); 0_i64 }), ({ let _ = (0_i64, [((v57 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64]) == 0_i64) { 32 } else { 36 };
            }
            32 => {
                v69 = v26;
                let _ = sub_30da80(&[0_i64, 0_i64, 0_i64]);
                let _ = ((v54 as i64), 0_i64);
                v55 = 0_i64;
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
                _pc = if (((0_i64.wrapping_add(0_i64)) == -1_i64) || ({ let _ = ({ let _ = 0_i64; 0_i64 }); ({ let _ = ({ v53 = v28; (v53 as i64) }); ({ let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]); ({ let _ = sub_cd7806(&[0_i64]); ({ let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]); ({ let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]); ((0_i64.wrapping_add(0_i64)) == -1_i64) }) }) }) }) }) })) { 33 } else { 35 };
            }
            33 => {
                v45 = 0_i64;
                let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
                let _ = (0_i64, 0_i64);
                _pc = 42;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                let _ = (0_i64, 0_i64);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = ((0_i64.wrapping_add(3_i64)), v55);
                let _ = ((0_i64.wrapping_add(1_i64)), (v54 as i64));
                let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                v26 = v69;
                v28 = v53;
                _pc = 36;
            }
            36 => {
                let _ = sub_3f795d(&[0_i64, 0_i64]);
                _pc = 37;
            }
            37 => {
                v25 = (v25 as i64).wrapping_add(168_i64);
                v26 = (v26 as i64).wrapping_add(168_i64);
                _pc = 25;
            }
            38 => {
                _pc = 22;
            }
            39 => {
                let _ = sub_edd2e8(&[0_i64, 0_i64]);
                v30 = v64;
                let _ = sub_eab653(&[0_i64]);
                let _ = ((v30.wrapping_add(16_i64)), (0_i64.wrapping_add(2_i64)));
                let _ = ((v54 as i64), 0_i64);
                let _ = (v30, 0_i64);
                v55 = 0_i64;
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = ((0_i64.wrapping_add(3_i64)), v52);
                let _ = ((0_i64.wrapping_add(1_i64)), (v51 as i64));
                let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
                let _ = sub_ed176d(&[0_i64, 0_i64]);
                _pc = if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 40 } else { 43 };
            }
            40 => {
                v47 = (0_i64.wrapping_add(1_i64));
                v45 = 0_i64;
                _pc = 41;
            }
            41 => {
                let _ = ((v45.wrapping_add(0_i64)), v47);
                let _ = (0_i64, 0_i64);
                _pc = 42;
            }
            42 => {
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 43;
            }
            43 => {
                let _ = (0_i64, 0_i64);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = sub_cd6a26(&[0_i64]);
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_ed176d(&[0_i64, 0_i64]);
                _pc = if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 44 } else { 46 };
            }
            44 => {
                v47 = (0_i64.wrapping_add(1_i64));
                v45 = 0_i64;
                _pc = 41;
            }
            45 => {
                _pc = 46;
            }
            46 => {
                let _ = (0_i64, 0_i64);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = ((0_i64.wrapping_add(1_i64)), (v54 as i64));
                let _ = ((0_i64.wrapping_add(3_i64)), v55);
                let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
                let _ = ({ let _ = 0_i64; 0_i64 });
                let _ = sub_cd6a26(&[0_i64]);
                v31 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v31, 1_i64);
                let _ = ((v31.wrapping_add(8_i64)), 1_i64);
                let _ = ((v31.wrapping_add(16_i64)), v61);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v31.wrapping_add(24_i64)), v49);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v31.wrapping_add(32_i64)), v62);
                let _ = ((v31.wrapping_add(40_i64)), _mm_load_si128(&[(v78 as i64)]));
                let _ = ((v31.wrapping_add(56_i64)), v79);
                a2 = v63;
                let _ = sub_ef20dc(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v63.wrapping_add(304_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64))]);
                let _ = ((a2.wrapping_add(304_i64)), v31);
                _pc = 47;
            }
            47 => {
                let _ = ((a2.wrapping_add(344_i64)), 0_i64);
                v37 = a2;
                v38 = (a2.wrapping_add(232_i64));
                v39 = (a2.wrapping_add(240_i64));
                v40 = (a2.wrapping_add(248_i64));
                let _ = ((a2.wrapping_add(232_i64)), 0_i64);
                let _ = ((a2.wrapping_add(240_i64)), 8_i64);
                let _ = ((a2.wrapping_add(248_i64)), 0_i64);
                let _ = ((0_i64.wrapping_add(0_i64)), -9223372036854775804_i64);
                let _ = sub_eef81c(&[0_i64, 0_i64]);
                v41 = (2_i64.wrapping_mul(v40));
                v42 = (v39.wrapping_add(v41));
                let _ = ((0_i64.wrapping_add(0_i64)), v39);
                let _ = ((0_i64.wrapping_add(2_i64)), v38);
                v43 = v37;
                let _ = ((0_i64.wrapping_add(3_i64)), (v39.wrapping_add(v41)));
                v44 = v65;
                _pc = 48;
            }
            48 => {
                _pc = if (v41 != 0_i64) { 49 } else { 50 };
            }
            49 => {
                let _ = sub_ee893f(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64]);
                v41 = (v41 as i64).wrapping_sub(2_i64);
                v39 = (v39 as i64).wrapping_add(2_i64);
                _pc = 48;
            }
            50 => {
                let _ = ((0_i64.wrapping_add(1_i64)), v42);
                let _ = sub_eefba8(&[]);
                let _ = sub_ee893f(&[0_i64, 0_i64, 0_i64]);
                let _ = free(&[ptr]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xeeec2c | size=2387B | source=crates/kr-services/src/shop.rs:555
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_eeec2c(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut i: i64 = 0_i64;
    let mut j: i64 = 0_i64;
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
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i128 = 0_i128;
    let mut v33: i128 = 0_i128;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i64 = 0_i64;
    let mut v45: i64 = 0_i64;
    let mut v47: i64 = 0_i64;
    let mut v48: i128 = 0_i128;
    let mut v49: i64 = 0_i64;
    let mut v50: i64 = 0_i64;
    let mut v51: i64 = 0_i64;
    let mut v52: i64 = 0_i64;
    let mut v53: i64 = 0_i64;
    let mut v54: i128 = 0_i128;
    let mut v55: i64 = 0_i64;
    let mut v57: i128 = 0_i128;
    let mut v58: i64 = 0_i64;
    let mut v59: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v60: i64 = 0_i64;
    let mut v61: i64 = 0_i64;
    let mut v62: i64 = 0_i64;
    let mut v63: i64 = 0_i64;
    let mut v64: i64 = 0_i64;
    let mut v65: i64 = 0_i64;
    let mut v66: i64 = 0_i64;
    let mut v67: i64 = 0_i64;
    let mut v68: i64 = 0_i64;
    let mut v69: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v70: i64 = 0_i64;
    let mut v71: i64 = 0_i64;
    let mut v74: i64 = 0_i64;
    let mut v75: i64 = 0_i64;
    let mut v76: i64 = 0_i64;
    let mut v77: i64 = 0_i64;
    let mut v78: i128 = 0_i128;
    let mut v79: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v80: i64 = 0_i64;
    let mut v81: i128 = 0_i128;
    let mut v82: i128 = 0_i128;
    let mut v83: i128 = 0_i128;
    let mut v84: i64 = 0_i64;
    let mut v85: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ced4cc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5215 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab653 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf3a8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ed176d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd2e8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ede15a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee675e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee893f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eef57f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eef58d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eef7b5 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eef7bf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eef81c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eefba8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // core::panic::Location *v44;
                // __m256i v46;
                // __m256i v56;
                // __m256i v72;
                // core::panic::Location *v73;
                v4 = a3;
                v6 = a1;
                v7 = (a1.wrapping_add(1_i64));
                let _ = ((v71.wrapping_add(0_i64)), a1);
                let _ = ((v71.wrapping_add(1_i64)), v7);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ({ let _ = 0_i64; 0_i64 });
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[0_i64]), 0_i64])]) != 65535_i64) { 1 } else { 3 };
            }
            1 => {
                let _ = sub_cfd355(&[0_i64]);
                let _ = sub_ee675e(&[0_i64]);
                return;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v8 = v4;
                v83 = ((v4.wrapping_add(5_i64)) as i128);
                v82 = ((v4.wrapping_add(3_i64)) as i128);
                v81 = ((v4.wrapping_add(1_i64)) as i128);
                v9 = (v4.wrapping_add(7_i64));
                v10 = (v4.wrapping_add(8_i64));
                let _ = qmemcpy(&[(v84.wrapping_add(3_i64)), (v4.wrapping_add(9_i64)), 88_i64]);
                v12 = (v4.wrapping_add(20_i64));
                v11 = 0_i64;
                v13 = (v4.wrapping_add(20_i64));
                v51 = (v4.wrapping_add(21_i64));
                v79 = (v4.wrapping_add(24_i64));
                v78 = ((v4.wrapping_add(11_i64)) as i128);
                v68 = v6;
                v67 = v7;
                _pc = if (v8 == -1_i64) { 4 } else { 8 };
            }
            4 => {
                let _ = ((0_i64.wrapping_add(2_i64)), (v4.wrapping_add(3_i64)));
                let _ = (0_i64, _mm_loadu_si128(&[(v4.wrapping_add(1_i64))]));
                _pc = if (0_i64 != 0_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
                let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
                let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
                let _ = ((0_i64.wrapping_add(1_i64)), 17_i64);
                let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
                let _ = ((0_i64.wrapping_add(3_i64)), 17_i64);
                let _ = (0_i64, 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                _pc = 6;
            }
            6 => {
                let _ = sub_eef7b5(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(312_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64))]);
                let _ = ((a2.wrapping_add(312_i64)), 0_i64);
                let _ = sub_cd545e(&[0_i64]);
                _pc = 47;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                v61 = v10;
                v62 = v9;
                v63 = v8;
                v14 = (a2.wrapping_add(5624_i64));
                v59 = (a2.wrapping_add(5616_i64));
                v60 = v14;
                // (*(void (__fastcall **)(__m256i *))(v14 + 288))(a1: &v72);
                _pc = if ((0_i64.wrapping_add(0_i64)) == 5_i64) { 9 } else { 10 };
            }
            9 => {
                v49 = (0_i64.wrapping_add(3_i64));
                v48 = ((0_i64.wrapping_add(1_i64)) as i128);
                _pc = 13;
            }
            10 => {
                let _ = ((v48 as i64), 0_i64);
                v49 = 0_i64;
                _pc = if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 11 } else { 12 };
            }
            11 => {
                let _ = sub_cd6a26(&[0_i64]);
                _pc = 12;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                v65 = v4;
                v52 = (600_i64.wrapping_mul(v51));
                v15 = (a2.wrapping_add(320_i64));
                v16 = (a2.wrapping_add(328_i64));
                v17 = v15;
                _pc = if (v15 != 0_i64) { 14 } else { 15 };
            }
            14 => {
                v17 = (a2.wrapping_add(336_i64));
                _pc = 15;
            }
            15 => {
                let _ = (0_i64, (if (v15 != 0_i64) { 1_i64 } else { 0_i64 }));
                v50 = v13;
                v52 = (v52 as i64).wrapping_add(v13);
                let _ = ((0_i64.wrapping_add(2_i64)), v15);
                let _ = ((0_i64.wrapping_add(3_i64)), v16);
                let _ = (0_i64, ({ let _ = (0_i64, [(if (v15 != 0_i64) { 1_i64 } else { 0_i64 })]); 0_i64 }));
                v74 = 0_i64;
                v64 = a2;
                v18 = (a2.wrapping_add(320_i64));
                v66 = (a2.wrapping_add(320_i64));
                v75 = v15;
                v76 = v16;
                v77 = v17;
                _pc = 16;
            }
            16 => {
                _pc = if true { 17 } else { 21 };
            }
            17 => {
                v19 = sub_eaf3a8(&[0_i64, 0_i64, 0_i64]);
                _pc = if (v19 == 0_i64) { 18 } else { 20 };
            }
            18 => {
                _pc = 21;
            }
            19 => {
                _pc = 20;
            }
            20 => {
                v21 = v20;
                let _ = sub_30da80(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v19.wrapping_add(8_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v19.wrapping_add(16_i64))]); 0_i64 })]);
                let _ = sub_ced4cc(&[0_i64, 0_i64]);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                _pc = 16;
            }
            21 => {
                i = v50;
                _pc = 22;
            }
            22 => {
                _pc = if (i != v52) { 23 } else { 39 };
            }
            23 => {
                v69 = (i.wrapping_add(600_i64));
                v23 = (i.wrapping_add(216_i64));
                v24 = (v23.wrapping_add(88_i64));
                j = (168_i64.wrapping_mul((i.wrapping_add(224_i64))));
                _pc = 25;
            }
            24 => {
                i = v69;
                _pc = 22;
            }
            25 => {
                _pc = if (j != 0_i64) { 26 } else { 38 };
            }
            26 => {
                v47 = j;
                _pc = if (sub_cf5215(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v23.wrapping_add(48_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v23.wrapping_add(56_i64))]); 0_i64 }), 0_i64, 0_i64]) != 0_i64) { 28 } else { 37 };
            }
            27 => {
                j = (v47.wrapping_sub(168_i64));
                _pc = 25;
            }
            28 => {
                let _ = sub_cd7810(&[0_i64, 0_i64]);
                _pc = if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 29 } else { 30 };
            }
            29 => {
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                _pc = 31;
            }
            30 => {
                v58 = (0_i64.wrapping_add(2_i64));
                v57 = (0_i64 as i128);
                _pc = 31;
            }
            31 => {
                v26 = ((v57 as i64).wrapping_add(1_i64));
                v27 = v58;
                _pc = if (sub_eef57f(&[0_i64, ({ let _ = (0_i64, [((v48 as i64).wrapping_add(1_i64))]); 0_i64 }), ({ let _ = (0_i64, [((v57 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64]) == 0_i64) { 32 } else { 36 };
            }
            32 => {
                v70 = v24;
                let _ = sub_30da80(&[0_i64, 0_i64, 0_i64]);
                let _ = ((v54 as i64), 0_i64);
                v55 = 0_i64;
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
                _pc = if (((0_i64.wrapping_add(0_i64)) == -1_i64) || ({ let _ = ({ let _ = 0_i64; 0_i64 }); ({ let _ = ({ v53 = v26; (v53 as i64) }); ({ let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]); ({ let _ = sub_cd7806(&[0_i64]); ({ let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]); ({ let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]); ((0_i64.wrapping_add(0_i64)) == -1_i64) }) }) }) }) }) })) { 33 } else { 35 };
            }
            33 => {
                v43 = 0_i64;
                let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
                let _ = (0_i64, 0_i64);
                _pc = 42;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                let _ = (0_i64, 0_i64);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = ((0_i64.wrapping_add(3_i64)), v55);
                let _ = ((0_i64.wrapping_add(1_i64)), (v54 as i64));
                let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                v24 = v70;
                v26 = v53;
                _pc = 36;
            }
            36 => {
                let _ = sub_3f795d(&[0_i64, 0_i64]);
                _pc = 37;
            }
            37 => {
                v23 = (v23 as i64).wrapping_add(168_i64);
                v24 = (v24 as i64).wrapping_add(168_i64);
                _pc = 25;
            }
            38 => {
                _pc = 22;
            }
            39 => {
                let _ = sub_edd2e8(&[0_i64, 0_i64]);
                v28 = v66;
                let _ = sub_eab653(&[0_i64]);
                let _ = ((v28.wrapping_add(16_i64)), (0_i64.wrapping_add(2_i64)));
                let _ = ((v54 as i64), 0_i64);
                let _ = (v28, 0_i64);
                v55 = 0_i64;
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = ((0_i64.wrapping_add(3_i64)), v49);
                let _ = ((0_i64.wrapping_add(1_i64)), (v48 as i64));
                let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
                let _ = sub_ed176d(&[0_i64, 0_i64]);
                _pc = if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 40 } else { 43 };
            }
            40 => {
                v45 = (0_i64.wrapping_add(1_i64));
                v43 = 0_i64;
                _pc = 41;
            }
            41 => {
                let _ = ((v43.wrapping_add(0_i64)), v45);
                let _ = (0_i64, 0_i64);
                _pc = 42;
            }
            42 => {
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 43;
            }
            43 => {
                let _ = (0_i64, 0_i64);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = sub_cd6a26(&[0_i64]);
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_ed176d(&[0_i64, 0_i64]);
                _pc = if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 44 } else { 46 };
            }
            44 => {
                v45 = (0_i64.wrapping_add(1_i64));
                v43 = 0_i64;
                _pc = 41;
            }
            45 => {
                _pc = 46;
            }
            46 => {
                let _ = (0_i64, 0_i64);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = ((0_i64.wrapping_add(1_i64)), (v54 as i64));
                let _ = ((0_i64.wrapping_add(3_i64)), v55);
                let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
                let _ = ({ let _ = 0_i64; 0_i64 });
                let _ = sub_cd6a26(&[0_i64]);
                v29 = v62;
                v30 = v61;
                let _ = sub_eef58d(&[0_i64, 0_i64, 0_i64]);
                v31 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v31, 1_i64);
                let _ = ((v31.wrapping_add(8_i64)), 1_i64);
                let _ = ((v31.wrapping_add(16_i64)), v63);
                v32 = ((v82 as i64) as i128);
                v33 = ((v83 as i64) as i128);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v31.wrapping_add(24_i64)), (v81 as i64));
                let _ = ((v31.wrapping_add(40_i64)), (v32 as i64));
                let _ = ((v31.wrapping_add(56_i64)), (v33 as i64));
                let _ = ((v31.wrapping_add(72_i64)), v29);
                let _ = ((v31.wrapping_add(80_i64)), v30);
                let _ = qmemcpy(&[(v31.wrapping_add(88_i64)), (v84.wrapping_add(3_i64)), 88_i64]);
                let _ = ((v31.wrapping_add(176_i64)), v50);
                let _ = ((v31.wrapping_add(184_i64)), v51);
                let _ = ((v31.wrapping_add(192_i64)), _mm_load_si128(&[(v78 as i64)]));
                let _ = ((v31.wrapping_add(208_i64)), v79);
                a2 = v64;
                let _ = sub_eef7b5(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v64.wrapping_add(312_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64))]);
                let _ = ((a2.wrapping_add(312_i64)), v31);
                let _ = sub_eef7bf(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
                let _ = sub_ede15a(&[0_i64]);
                v4 = v65;
                _pc = 47;
            }
            47 => {
                let _ = ((a2.wrapping_add(345_i64)), 0_i64);
                v47 = (a2.wrapping_add(256_i64));
                v37 = a2;
                v38 = (a2.wrapping_add(264_i64));
                v39 = (v37.wrapping_add(34_i64));
                let _ = ((v37.wrapping_add(32_i64)), 0_i64);
                let _ = ((v37.wrapping_add(33_i64)), 8_i64);
                let _ = ((v37.wrapping_add(34_i64)), 0_i64);
                let _ = ((0_i64.wrapping_add(0_i64)), -9223372036854775804_i64);
                v40 = v37;
                let _ = sub_eef81c(&[0_i64, 0_i64]);
                v41 = (2_i64.wrapping_mul(v39));
                v42 = (v38.wrapping_add(v41));
                let _ = ((0_i64.wrapping_add(0_i64)), v38);
                let _ = ((0_i64.wrapping_add(2_i64)), v47);
                let _ = ((0_i64.wrapping_add(3_i64)), (v38.wrapping_add(v41)));
                _pc = 48;
            }
            48 => {
                _pc = if (v41 != 0_i64) { 49 } else { 50 };
            }
            49 => {
                let _ = sub_ee893f(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64]);
                v41 = (v41 as i64).wrapping_sub(2_i64);
                v38 = (v38 as i64).wrapping_add(2_i64);
                _pc = 48;
            }
            50 => {
                let _ = ((0_i64.wrapping_add(1_i64)), v42);
                let _ = sub_eefba8(&[]);
                let _ = sub_ee893f(&[0_i64, 0_i64, 0_i64]);
                let _ = free(&[0_i64]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xd2f6bc | size=1365B | source=crates/kr-services/src/shop.rs:694
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d2f6bc(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i8 = 0_i8;
    let mut v22: f64 = 0.0_f64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i128 = 0_i128;
    let mut v26: i128 = 0_i128;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i8 = 0_i8;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd27c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ce6e37 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cea3ff = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d00944 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2e45f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2e4c5 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2f59b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2fc11 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2fc49 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee8961 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef0763 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efcb4f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f05d0a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f14955 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f14b2c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f17d23 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ({ let _ = 0_i64; 0_i64 });
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v36]), 0_i64])]) != 65535_i64) { 1 } else { 3 };
            }
            1 => {
                let _ = sub_cfd355(&[0_i64]);
                let _ = sub_d2fc11(&[a1]);
                return;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                let _ = qmemcpy(&[v36, a1, 808_i64]);
                v7 = (a3.wrapping_add(1_i64));
                _pc = if (a3 == -1_i64) { 4 } else { 11 };
            }
            4 => {
                let _ = ((v31.wrapping_add(2_i64)), (a3.wrapping_add(3_i64)));
                let _ = (v31, _mm_loadu_si128(&[v7]));
                let _ = sub_f14955(&[0_i64]);
                _pc = if (0_i64 != 0_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = ((v34.wrapping_add(0_i64)), v31);
                let _ = ((v34.wrapping_add(1_i64)), 0_i64);
                let _ = ((v35.wrapping_add(0_i64)), 0_i64);
                let _ = ((v35.wrapping_add(1_i64)), 17_i64);
                let _ = ((v35.wrapping_add(2_i64)), 0_i64);
                let _ = ((v35.wrapping_add(3_i64)), 17_i64);
                let _ = ((v35.wrapping_add(4_i64)), 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                _pc = 6;
            }
            6 => {
                v14 = 13_i64;
                _pc = if ((v31.wrapping_add(0_i64)) != 3_i64) { 7 } else { 8 };
            }
            7 => {
                v14 = (v31.wrapping_add(3_i64));
                _pc = 8;
            }
            8 => {
                v15 = 0_i64;
                _pc = if ((v31.wrapping_add(0_i64)) != 3_i64) { 9 } else { 10 };
            }
            9 => {
                v15 = (v31.wrapping_add(2_i64));
                _pc = 10;
            }
            10 => {
                let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_f05d0a(&[0_i64, 0_i64]);
                let _ = ((((v35.wrapping_add(7_i64)) as u16) as i64), 0_i64);
                let _ = ((v35.wrapping_add(1_i64)), -1_i64);
                let _ = ((v35.wrapping_add(0_i64)), a2);
                let _ = sub_d2e45f(&[((0_i64.wrapping_add(49_i64)).wrapping_add(0_i64)), ((0_i64.wrapping_add(49_i64)).wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64))]);
                let _ = sub_cd545e(&[0_i64]);
                let _ = sub_d00944(&[0_i64]);
                v12 = ((v36.wrapping_add(47_i64)).wrapping_add(1_i64));
                v13 = ((v36.wrapping_add(48_i64)).wrapping_add(0_i64));
                _pc = 20;
            }
            11 => {
                v8 = (a3.wrapping_add(5_i64));
                v24 = a3;
                v9 = ((a3.wrapping_add(3_i64)) as i128);
                v25 = (v7 as i128);
                v26 = ((v9 as i64) as i128);
                v27 = v8;
                v10 = ((v36.wrapping_add(10_i64)).wrapping_add(1_i64));
                v11 = ((v36.wrapping_add(48_i64)) as i128);
                v22 = ((v36.wrapping_add(11_i64)) as f64);
                let _ = sub_f17d23(&[0_i64, a2, 0_i64, ((0_i64.wrapping_add(10_i64)).wrapping_add(1_i64)), ((0_i64.wrapping_add(48_i64)).wrapping_add(0_i64)), ((0_i64.wrapping_add(48_i64)).wrapping_add(1_i64))]);
                _pc = if ((v34.wrapping_add(0_i64)) == -1_i64) { 12 } else { 17 };
            }
            12 => {
                let _ = qmemcpy(&[v35, ((v36.wrapping_add(11_i64)).wrapping_add(1_i64)), 0_i64]);
                let _ = sub_f14b2c(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_d2f59b(&[0_i64, 0_i64]);
                let _ = ((v30.wrapping_add(6_i64)), (v36.wrapping_add(49_i64)));
                v21 = (((v36.wrapping_add(50_i64)).wrapping_add(0_i64)) as i8);
                let _ = sub_ef0763(&[0_i64, (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
                v16 = (v23.wrapping_add(1_i64));
                v17 = (v23.wrapping_add(2_i64));
                let _ = sub_efcb4f(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
                let _ = sub_f14955(&[0_i64]);
                _pc = if ((v21 as i64) != 0_i64) { 13 } else { 14 };
            }
            13 => {
                let _ = sub_ef0763(&[(0_i64.wrapping_add(8_i64)), 0_i64, 0_i64]);
                let _ = qmemcpy(&[v29, v23, 0_i64]);
                let _ = qmemcpy(&[v34, v30, 64_i64]);
                v18 = (a2.wrapping_add(936_i64));
                let _ = ((a2.wrapping_add(936_i64)), (v18.wrapping_add(1_i64)));
                v19 = sub_cd27c1(&[0_i64, 0_i64]);
                let _ = qmemcpy(&[v19, v34, 88_i64]);
                v20 = sub_ee5a44(&[(0_i64.wrapping_add(888_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_cea3ff(&[0_i64]);
                v32 = v18;
                let _ = ((((v31.wrapping_add(0_i64)) as u16) as i64), 2308_i64);
                let _ = ((((((v31.wrapping_add(0_i64)) as u64) >> 16) as u8) as i64), 0_i64);
                let _ = ((v31.wrapping_add(3_i64)), _mm_loadu_si128(&[v28]));
                let _ = ((v31.wrapping_add(2_i64)), (v29.wrapping_add(1_i64)));
                v33 = (1_i64 as i8);
                let _ = sub_ee8961(&[(0_i64.wrapping_add(808_i64))]);
                _pc = 15;
            }
            14 => {
                let _ = ((v31.wrapping_add(0_i64)), a2);
                let _ = ((v31.wrapping_add(1_i64)), _mm_loadu_si128(&[v23]));
                let _ = ((v31.wrapping_add(3_i64)), (v23.wrapping_add(2_i64)));
                let _ = sub_d2fc49(&[0_i64, a2]);
                _pc = 15;
            }
            15 => {
                let _ = sub_d2e4c5(&[0_i64]);
                let _ = sub_ce6e37(&[0_i64]);
                let _ = sub_d00944(&[0_i64]);
                let _ = sub_3f795d(&[((0_i64.wrapping_add(47_i64)).wrapping_add(1_i64)), (0_i64.wrapping_add(0_i64))]);
                _pc = 21;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                let _ = qmemcpy(&[v31, v34, 24_i64]);
                let _ = sub_f14955(&[0_i64]);
                _pc = if (0_i64 != 0_i64) { 18 } else { 19 };
            }
            18 => {
                let _ = ((v30.wrapping_add(0_i64)), v31);
                let _ = ((v30.wrapping_add(1_i64)), 0_i64);
                let _ = ((v35.wrapping_add(0_i64)), 0_i64);
                let _ = ((v35.wrapping_add(1_i64)), 17_i64);
                let _ = ((v35.wrapping_add(2_i64)), 0_i64);
                let _ = ((v35.wrapping_add(3_i64)), 17_i64);
                let _ = ((v35.wrapping_add(4_i64)), 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                _pc = 19;
            }
            19 => {
                let _ = ((v35.wrapping_add(2_i64)), (v31.wrapping_add(2_i64)));
                let _ = (v35, _mm_load_si128(&[v31]));
                let _ = sub_f05d0a(&[0_i64, 0_i64]);
                let _ = ((((v35.wrapping_add(7_i64)) as u16) as i64), 0_i64);
                let _ = ((v35.wrapping_add(1_i64)), -1_i64);
                let _ = ((v35.wrapping_add(0_i64)), a2);
                let _ = sub_d2e45f(&[((0_i64.wrapping_add(49_i64)).wrapping_add(0_i64)), ((0_i64.wrapping_add(49_i64)).wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64))]);
                let _ = sub_ce6e37(&[0_i64]);
                let _ = sub_d00944(&[0_i64]);
                v12 = ((v36.wrapping_add(47_i64)).wrapping_add(1_i64));
                v13 = ((v11 as i64).wrapping_add(0_i64));
                _pc = 20;
            }
            20 => {
                let _ = sub_3f795d(&[0_i64, 0_i64]);
                let _ = sub_d2e4c5(&[((0_i64.wrapping_add(11_i64)).wrapping_add(1_i64))]);
                _pc = 21;
            }
            21 => {
                let _ = free(&[0_i64]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xd31ba1 | size=1298B | source=crates/kr-services/src/shop.rs:694
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d31ba1(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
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
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i8 = 0_i8;
    let mut v23: f64 = 0.0_f64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i128 = 0_i128;
    let mut v27: i128 = 0_i128;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd27c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ce6e37 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cea3ff = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d00944 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2e4c5 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2f59b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d30b16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d320b3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d320eb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee8961 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef0763 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efcb4f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f05d0a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f14955 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f14b2c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f17d23 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ({ let _ = 0_i64; 0_i64 });
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v33]), 0_i64])]) != 65535_i64) { 1 } else { 3 };
            }
            1 => {
                let _ = sub_cfd355(&[0_i64]);
                let _ = sub_d320b3(&[a1]);
                return;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                let _ = qmemcpy(&[v35, a1, 896_i64]);
                v7 = (a3.wrapping_add(1_i64));
                _pc = if (a3 == -1_i64) { 4 } else { 11 };
            }
            4 => {
                let _ = ((v31.wrapping_add(1_i64)), (a3.wrapping_add(3_i64)));
                let _ = ((v31.wrapping_add(0_i64)), _mm_loadu_si128(&[v7]));
                let _ = sub_f14955(&[0_i64]);
                _pc = if (0_i64 != 0_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = ((v32.wrapping_add(0_i64)), v31);
                let _ = ((v32.wrapping_add(1_i64)), 0_i64);
                let _ = (((v33.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
                let _ = (((v33.wrapping_add(0_i64)).wrapping_add(1_i64)), 17_i64);
                let _ = (((v33.wrapping_add(1_i64)).wrapping_add(0_i64)), 0_i64);
                let _ = (((v33.wrapping_add(1_i64)).wrapping_add(1_i64)), 17_i64);
                let _ = (((v33.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                _pc = 6;
            }
            6 => {
                v15 = 13_i64;
                _pc = if (((v31.wrapping_add(0_i64)).wrapping_add(0_i64)) != 3_i64) { 7 } else { 8 };
            }
            7 => {
                v15 = ((v31.wrapping_add(1_i64)).wrapping_add(1_i64));
                _pc = 8;
            }
            8 => {
                v16 = 0_i64;
                _pc = if (((v31.wrapping_add(0_i64)).wrapping_add(0_i64)) != 3_i64) { 9 } else { 10 };
            }
            9 => {
                v16 = ((v31.wrapping_add(1_i64)).wrapping_add(0_i64));
                _pc = 10;
            }
            10 => {
                let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_f05d0a(&[0_i64, 0_i64]);
                let _ = (((v33.wrapping_add(3_i64)).wrapping_add(4_i64)), 0_i64);
                let _ = (((v33.wrapping_add(0_i64)).wrapping_add(1_i64)), -1_i64);
                let _ = (((v33.wrapping_add(0_i64)).wrapping_add(0_i64)), a2);
                let _ = sub_d30b16(&[(0_i64.wrapping_add(98_i64))]);
                let _ = sub_cd545e(&[0_i64]);
                let _ = sub_d00944(&[0_i64]);
                v13 = (v35.wrapping_add(95_i64));
                v14 = (v35.wrapping_add(96_i64));
                _pc = 20;
            }
            11 => {
                v8 = (a3.wrapping_add(5_i64));
                v25 = a3;
                v9 = ((a3.wrapping_add(3_i64)) as i128);
                v26 = (v7 as i128);
                v27 = ((v9 as i64) as i128);
                v28 = v8;
                v10 = (v35.wrapping_add(21_i64));
                v11 = (v35.wrapping_add(96_i64));
                v12 = (v35.wrapping_add(97_i64));
                v23 = ((v35.wrapping_add(22_i64)) as f64);
                let _ = sub_f17d23(&[0_i64, a2, 0_i64, (0_i64.wrapping_add(21_i64)), (0_i64.wrapping_add(96_i64)), (0_i64.wrapping_add(97_i64))]);
                _pc = if ((v32.wrapping_add(0_i64)) == -1_i64) { 12 } else { 17 };
            }
            12 => {
                let _ = qmemcpy(&[v33, (v35.wrapping_add(23_i64)), 0_i64]);
                let _ = sub_f14b2c(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_d2f59b(&[0_i64, 0_i64]);
                v22 = ((v35.wrapping_add(111_i64)) as i8);
                let _ = qmemcpy(&[(v32.wrapping_add(6_i64)), (v35.wrapping_add(98_i64)), 104_i64]);
                let _ = sub_ef0763(&[0_i64, (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
                v17 = (v24.wrapping_add(1_i64));
                v18 = (v24.wrapping_add(2_i64));
                let _ = sub_efcb4f(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64]);
                let _ = sub_f14955(&[0_i64]);
                _pc = if ((v22 as i64) != 0_i64) { 13 } else { 14 };
            }
            13 => {
                let _ = sub_ef0763(&[((0_i64.wrapping_add(9_i64)).wrapping_add(1_i64)), 0_i64, 0_i64]);
                let _ = qmemcpy(&[v30, v24, 0_i64]);
                let _ = qmemcpy(&[v31, v32, 152_i64]);
                v19 = (a2.wrapping_add(936_i64));
                let _ = ((a2.wrapping_add(936_i64)), (v19.wrapping_add(1_i64)));
                v20 = sub_cd27c1(&[0_i64, 0_i64]);
                let _ = qmemcpy(&[v20, v31, 176_i64]);
                v21 = sub_ee5a44(&[(0_i64.wrapping_add(888_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_cea3ff(&[0_i64]);
                let _ = ((v34.wrapping_add(120_i64)), v19);
                let _ = (v34, 2308_i64);
                let _ = ((v34.wrapping_add(2_i64)), 0_i64);
                let _ = ((v34.wrapping_add(3_i64)), _mm_loadu_si128(&[v29]));
                let _ = ((v34.wrapping_add(16_i64)), (v30.wrapping_add(1_i64)));
                let _ = ((v34.wrapping_add(128_i64)), 1_i64);
                let _ = sub_ee8961(&[(0_i64.wrapping_add(808_i64))]);
                _pc = 15;
            }
            14 => {
                let _ = (((v31.wrapping_add(0_i64)).wrapping_add(0_i64)), a2);
                let _ = ((v31.wrapping_add(8_i64)), _mm_loadu_si128(&[v24]));
                let _ = (((v31.wrapping_add(1_i64)).wrapping_add(1_i64)), (v24.wrapping_add(2_i64)));
                let _ = sub_d320eb(&[0_i64, a2]);
                _pc = 15;
            }
            15 => {
                let _ = sub_d2e4c5(&[0_i64]);
                let _ = sub_ce6e37(&[0_i64]);
                let _ = sub_d00944(&[0_i64]);
                let _ = sub_3f795d(&[(0_i64.wrapping_add(95_i64)), 0_i64]);
                _pc = 21;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                let _ = qmemcpy(&[v31, v32, 24_i64]);
                let _ = sub_f14955(&[0_i64]);
                _pc = if (0_i64 != 0_i64) { 18 } else { 19 };
            }
            18 => {
                let _ = (v34, v31);
                let _ = ((v34.wrapping_add(8_i64)), 0_i64);
                let _ = (((v33.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
                let _ = (((v33.wrapping_add(0_i64)).wrapping_add(1_i64)), 17_i64);
                let _ = (((v33.wrapping_add(1_i64)).wrapping_add(0_i64)), 0_i64);
                let _ = (((v33.wrapping_add(1_i64)).wrapping_add(1_i64)), 17_i64);
                let _ = (((v33.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                _pc = 19;
            }
            19 => {
                let _ = (((v33.wrapping_add(1_i64)).wrapping_add(0_i64)), ((v31.wrapping_add(1_i64)).wrapping_add(0_i64)));
                let _ = ((v33.wrapping_add(0_i64)), _mm_load_si128(&[v31]));
                let _ = sub_f05d0a(&[0_i64, 0_i64]);
                let _ = (((v33.wrapping_add(3_i64)).wrapping_add(4_i64)), 0_i64);
                let _ = (((v33.wrapping_add(0_i64)).wrapping_add(1_i64)), -1_i64);
                let _ = (((v33.wrapping_add(0_i64)).wrapping_add(0_i64)), a2);
                let _ = sub_d30b16(&[(0_i64.wrapping_add(98_i64))]);
                let _ = sub_ce6e37(&[0_i64]);
                let _ = sub_d00944(&[0_i64]);
                v13 = (v35.wrapping_add(95_i64));
                v14 = v11;
                _pc = 20;
            }
            20 => {
                let _ = sub_3f795d(&[0_i64, 0_i64]);
                let _ = sub_d2e4c5(&[(0_i64.wrapping_add(23_i64))]);
                _pc = 21;
            }
            21 => {
                let _ = free(&[0_i64]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xf177c6 | size=1373B | source=crates/kr-services/src/shop.rs:694
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f177c6(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i8 = 0_i8;
    let mut v23: f64 = 0.0_f64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i128 = 0_i128;
    let mut v27: i128 = 0_i128;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i8 = 0_i8;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ed045e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edc6b3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edc917 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b51 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee8961 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef0763 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efcb4f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f05d0a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f141d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f14924 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f14955 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f14b2c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f17d23 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f180f3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f1812b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ({ let _ = 0_i64; 0_i64 });
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v37]), 0_i64])]) != 65535_i64) { 1 } else { 3 };
            }
            1 => {
                let _ = sub_cfd355(&[0_i64]);
                let _ = sub_f180f3(&[a1]);
                return;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                let _ = qmemcpy(&[v37, a1, 808_i64]);
                v7 = (a3.wrapping_add(1_i64));
                _pc = if (a3 == -1_i64) { 4 } else { 11 };
            }
            4 => {
                let _ = ((v32.wrapping_add(2_i64)), (a3.wrapping_add(3_i64)));
                let _ = (v32, _mm_loadu_si128(&[v7]));
                let _ = sub_f14955(&[0_i64]);
                _pc = if (0_i64 != 0_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = ((v35.wrapping_add(0_i64)), v32);
                let _ = ((v35.wrapping_add(1_i64)), 0_i64);
                let _ = ((v36.wrapping_add(0_i64)), 0_i64);
                let _ = ((v36.wrapping_add(1_i64)), 17_i64);
                let _ = ((v36.wrapping_add(2_i64)), 0_i64);
                let _ = ((v36.wrapping_add(3_i64)), 17_i64);
                let _ = ((v36.wrapping_add(4_i64)), 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                _pc = 6;
            }
            6 => {
                v14 = 13_i64;
                _pc = if ((v32.wrapping_add(0_i64)) != 3_i64) { 7 } else { 8 };
            }
            7 => {
                v14 = (v32.wrapping_add(3_i64));
                _pc = 8;
            }
            8 => {
                v15 = 0_i64;
                _pc = if ((v32.wrapping_add(0_i64)) != 3_i64) { 9 } else { 10 };
            }
            9 => {
                v15 = (v32.wrapping_add(2_i64));
                _pc = 10;
            }
            10 => {
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_f05d0a(&[0_i64, 0_i64]);
                let _ = ((v36.wrapping_add(0_i64)), a2);
                let _ = ((v36.wrapping_add(1_i64)), -1_i64);
                let _ = ((((v36.wrapping_add(7_i64)) as u16) as i64), 0_i64);
                let _ = sub_f141d0(&[((0_i64.wrapping_add(49_i64)).wrapping_add(0_i64)), ((0_i64.wrapping_add(49_i64)).wrapping_add(1_i64)), 0_i64, (0_i64.wrapping_add(1_i64))]);
                let _ = sub_cd545e(&[0_i64]);
                let _ = sub_edc917(&[0_i64]);
                v12 = ((v37.wrapping_add(47_i64)).wrapping_add(1_i64));
                v13 = ((v37.wrapping_add(48_i64)).wrapping_add(0_i64));
                _pc = 20;
            }
            11 => {
                v8 = (a3.wrapping_add(5_i64));
                v25 = a3;
                v9 = ((a3.wrapping_add(3_i64)) as i128);
                v26 = (v7 as i128);
                v27 = ((v9 as i64) as i128);
                v28 = v8;
                v10 = ((v37.wrapping_add(10_i64)).wrapping_add(1_i64));
                v11 = ((v37.wrapping_add(48_i64)) as i128);
                v23 = ((v37.wrapping_add(11_i64)) as f64);
                let _ = sub_f17d23(&[0_i64, a2, 0_i64, ((0_i64.wrapping_add(10_i64)).wrapping_add(1_i64)), ((0_i64.wrapping_add(48_i64)).wrapping_add(0_i64)), ((0_i64.wrapping_add(48_i64)).wrapping_add(1_i64))]);
                _pc = if ((v35.wrapping_add(0_i64)) == -1_i64) { 12 } else { 17 };
            }
            12 => {
                let _ = qmemcpy(&[v36, ((v37.wrapping_add(11_i64)).wrapping_add(1_i64)), 0_i64]);
                let _ = sub_f14b2c(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_f14924(&[0_i64, 0_i64]);
                let _ = ((v31.wrapping_add(6_i64)), (v37.wrapping_add(49_i64)));
                v22 = (((v37.wrapping_add(50_i64)).wrapping_add(0_i64)) as i8);
                let _ = sub_ef0763(&[0_i64, (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
                v16 = (v24.wrapping_add(1_i64));
                v17 = (v24.wrapping_add(2_i64));
                let _ = sub_efcb4f(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
                let _ = sub_f14955(&[0_i64]);
                _pc = if ((v22 as i64) != 0_i64) { 13 } else { 14 };
            }
            13 => {
                let _ = sub_ef0763(&[(0_i64.wrapping_add(8_i64)), 0_i64, 0_i64]);
                let _ = qmemcpy(&[v30, v24, 0_i64]);
                let _ = qmemcpy(&[v35, v31, 64_i64]);
                v18 = (a2.wrapping_add(936_i64));
                let _ = ((a2.wrapping_add(936_i64)), (v18.wrapping_add(1_i64)));
                v19 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = qmemcpy(&[v19, v35, 88_i64]);
                v20 = sub_ee5a44(&[(0_i64.wrapping_add(888_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_ee5b51(&[0_i64, 0_i64]);
                v33 = v18;
                let _ = ((((v32.wrapping_add(0_i64)) as u16) as i64), 2308_i64);
                let _ = ((((((v32.wrapping_add(0_i64)) as u64) >> 16) as u8) as i64), 0_i64);
                let _ = ((v32.wrapping_add(3_i64)), _mm_loadu_si128(&[v29]));
                let _ = ((v32.wrapping_add(2_i64)), (v30.wrapping_add(1_i64)));
                v34 = (1_i64 as i8);
                let _ = sub_ee8961(&[(0_i64.wrapping_add(808_i64))]);
                _pc = 15;
            }
            14 => {
                let _ = ((v32.wrapping_add(0_i64)), a2);
                let _ = ((v32.wrapping_add(1_i64)), _mm_loadu_si128(&[v24]));
                let _ = ((v32.wrapping_add(3_i64)), (v24.wrapping_add(2_i64)));
                let _ = sub_f1812b(&[0_i64, a2]);
                _pc = 15;
            }
            15 => {
                let _ = sub_edc6b3(&[0_i64]);
                let _ = sub_ed045e(&[0_i64]);
                let _ = sub_edc917(&[0_i64]);
                let _ = sub_3f795d(&[((0_i64.wrapping_add(47_i64)).wrapping_add(1_i64)), (0_i64.wrapping_add(0_i64))]);
                _pc = 21;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                let _ = qmemcpy(&[v32, v35, 24_i64]);
                let _ = sub_f14955(&[0_i64]);
                _pc = if (0_i64 != 0_i64) { 18 } else { 19 };
            }
            18 => {
                let _ = ((v31.wrapping_add(0_i64)), v32);
                let _ = ((v31.wrapping_add(1_i64)), 0_i64);
                let _ = ((v36.wrapping_add(0_i64)), 0_i64);
                let _ = ((v36.wrapping_add(1_i64)), 17_i64);
                let _ = ((v36.wrapping_add(2_i64)), 0_i64);
                let _ = ((v36.wrapping_add(3_i64)), 17_i64);
                let _ = ((v36.wrapping_add(4_i64)), 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                _pc = 19;
            }
            19 => {
                let _ = ((v36.wrapping_add(2_i64)), (v32.wrapping_add(2_i64)));
                let _ = (v36, _mm_load_si128(&[v32]));
                let _ = sub_f05d0a(&[0_i64, 0_i64]);
                let _ = ((v36.wrapping_add(0_i64)), a2);
                let _ = ((v36.wrapping_add(1_i64)), -1_i64);
                let _ = ((((v36.wrapping_add(7_i64)) as u16) as i64), 0_i64);
                let _ = sub_f141d0(&[((0_i64.wrapping_add(49_i64)).wrapping_add(0_i64)), ((0_i64.wrapping_add(49_i64)).wrapping_add(1_i64)), 0_i64, (0_i64.wrapping_add(1_i64))]);
                let _ = sub_ed045e(&[0_i64]);
                let _ = sub_edc917(&[0_i64]);
                v12 = ((v37.wrapping_add(47_i64)).wrapping_add(1_i64));
                v13 = ((v11 as i64).wrapping_add(0_i64));
                _pc = 20;
            }
            20 => {
                let _ = sub_3f795d(&[0_i64, 0_i64]);
                let _ = sub_edc6b3(&[((0_i64.wrapping_add(11_i64)).wrapping_add(1_i64))]);
                _pc = 21;
            }
            21 => {
                let _ = free(&[0_i64]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xd2e993 | size=1356B | source=crates/kr-services/src/shop.rs:724
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d2e993(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut ptr: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i8 = 0_i8;
    let mut v15: i64 = 0_i64;
    let mut v16: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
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
    let mut v43: i64 = 0_i64;
    let mut v44: i64 = 0_i64;
    let mut v45: i64 = 0_i64;
    let mut v46: i64 = 0_i64;
    let mut v47: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a50180 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a59270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd27c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd5624 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd564e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cea3ff = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ced4cc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2e45f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2ef4a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eca3cf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f05d0a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f14955 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ({ let _ = 0_i64; 0_i64 });
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v46]), 0_i64])]) != 65535_i64) { 1 } else { 3 };
            }
            1 => {
                let _ = sub_cfd355(&[0_i64]);
                let _ = sub_d2ef4a(&[a1]);
                return;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v7 = a1;
                v8 = (a1.wrapping_add(1_i64));
                v9 = (a1.wrapping_add(3_i64));
                v10 = a3;
                v11 = (a1.wrapping_add(4_i64));
                v12 = (v10.wrapping_add(0_i64));
                v13 = (v10.wrapping_add(1_i64));
                ptr = v10;
                _pc = if ((v10.wrapping_add(0_i64)) == -1_i64) { 4 } else { 10 };
            }
            4 => {
                v33 = (a1.wrapping_add(4_i64));
                let _ = ((v45.wrapping_add(2_i64)), ((v10.wrapping_add(1_i64)).wrapping_add(1_i64)));
                let _ = (v45, _mm_loadu_si128(&[v13]));
                let _ = sub_f14955(&[0_i64]);
                _pc = if (!(__OFSUB__(&[0_i64, (v45.wrapping_add(0_i64))]) != 0_i64)) { 5 } else { 8 };
            }
            5 => {
                _pc = if (0_i64 != 0_i64) { 6 } else { 7 };
            }
            6 => {
                let _ = ((v43.wrapping_add(0_i64)), v45);
                let _ = ((v43.wrapping_add(1_i64)), 0_i64);
                let _ = (((v46.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
                let _ = (((v46.wrapping_add(0_i64)).wrapping_add(1_i64)), 17_i64);
                let _ = (((v46.wrapping_add(1_i64)).wrapping_add(0_i64)), 0_i64);
                let _ = (((v46.wrapping_add(1_i64)).wrapping_add(1_i64)), 17_i64);
                let _ = (((v46.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                _pc = 7;
            }
            7 => {
                let _ = sub_a59270(&[]);
                let _ = sub_cd5624(&[0_i64]);
                let _ = sub_a50180(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd564e(&[0_i64]);
                let _ = sub_f05d0a(&[0_i64, 0_i64]);
                _pc = 8;
            }
            8 => {
                let _ = (((v46.wrapping_add(0_i64)).wrapping_add(0_i64)), a2);
                let _ = (((v46.wrapping_add(0_i64)).wrapping_add(1_i64)), -1_i64);
                let _ = (((v46.wrapping_add(3_i64)).wrapping_add(4_i64)), 256_i64);
                let _ = sub_d2e45f(&[0_i64, 0_i64, ((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64))]);
                let _ = sub_eca3cf(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
                v32 = ptr;
                _pc = 31;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                v44 = a1;
                v14 = ((a1.wrapping_add(40_i64)) as i8);
                v15 = (a1.wrapping_add(2_i64));
                let _ = ((v45.wrapping_add(0_i64)), v12);
                let _ = ((v45.wrapping_add(1_i64)), v13);
                let _ = ((v45.wrapping_add(3_i64)), ((v10.wrapping_add(1_i64)).wrapping_add(1_i64)));
                v16 = ((v10.wrapping_add(3_i64)) as i128);
                v17 = ((v10.wrapping_add(4_i64)) as i128);
                let _ = ((v45.wrapping_add(4_i64)), _mm_loadu_si128(&[(v10.wrapping_add(2_i64))]));
                let _ = ((v45.wrapping_add(6_i64)), (v16 as i64));
                let _ = ((v45.wrapping_add(8_i64)), (v17 as i64));
                v37 = v8;
                let _ = sub_cd54fd(&[(0_i64.wrapping_add(5_i64)), 0_i64, 0_i64]);
                let _ = sub_ced4cc(&[0_i64, (0_i64.wrapping_add(6_i64))]);
                let _ = ((v47.wrapping_add(2232_i64)), 0_i64);
                let _ = qmemcpy(&[v46, v45, 80_i64]);
                let _ = (((v46.wrapping_add(6_i64)).wrapping_add(1_i64)), v9);
                let _ = (((v46.wrapping_add(7_i64)).wrapping_add(0_i64)), v11);
                let _ = (((v46.wrapping_add(7_i64)).wrapping_add(8_i64)), (v14 as i64));
                v18 = (a2.wrapping_add(117_i64));
                let _ = ((a2.wrapping_add(117_i64)), (v18.wrapping_add(1_i64)));
                v19 = sub_cd27c1(&[0_i64, 0_i64]);
                let _ = qmemcpy(&[v19, v46, 128_i64]);
                v20 = sub_ee5a44(&[(0_i64.wrapping_add(105_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_cea3ff(&[0_i64]);
                v21 = sub_ee5b80(&[(0_i64.wrapping_add(94_i64)), (0_i64.wrapping_add(95_i64))]);
                v23 = v22;
                let _ = sub_b56ba0(&[]);
                v24 = 0_i64;
                v25 = 0_i64;
                _pc = 11;
            }
            11 => {
                v26 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v26 == 0_i64) { 11 } else { 12 };
            }
            12 => {
                v27 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v24 != 1_i64) { 13 } else { 22 };
            }
            13 => {
                _pc = if (v27 >= 0_i64) { 14 } else { 20 };
            }
            14 => {
                v41 = sub_cd279b(&[0_i64]);
                v39 = v34;
                v29 = sub_cd27c1(&[0_i64, 0_i64]);
                let _ = (v29, 204_i64);
                let _ = ((v29.wrapping_add(8_i64)), 0_i64);
                let _ = ((v29.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v29.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v29.wrapping_add(32_i64)), v25);
                let _ = ((v29.wrapping_add(40_i64)), v26);
                let _ = ((v29.wrapping_add(48_i64)), 0_i64);
                let _ = ((v29.wrapping_add(56_i64)), v21);
                let _ = ((v29.wrapping_add(64_i64)), v23);
                let _ = qmemcpy(&[(v29.wrapping_add(72_i64)), v47, 2240_i64]);
                let _ = ((v29.wrapping_add(2312_i64)), v18);
                let _ = ((v29.wrapping_add(4560_i64)), 0_i64);
                let _ = ((v29.wrapping_add(4584_i64)), 0_i64);
                let _ = ((v29.wrapping_add(4568_i64)), 0_i64);
                let _ = ((v29.wrapping_add(4600_i64)), v41);
                let _ = ((v29.wrapping_add(4608_i64)), v39);
                v35 = sub_15fc719(&[(0_i64.wrapping_add(39_i64)), 0_i64, 0_i64]);
                let _ = ((v43.wrapping_add(0_i64)), v26);
                v36 = (v25.wrapping_add(64_i64));
                _pc = if (v36 != 0_i64) { 15 } else { 16 };
            }
            15 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v25.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 16;
            }
            16 => {
                v8 = v37;
                v32 = ptr;
                _pc = if (v35 != 0_i64) { 17 } else { 18 };
            }
            17 => {
                let _ = sub_19d4920(&[0_i64, 0_i64]);
                _pc = 18;
            }
            18 => {
                _pc = 28;
            }
            19 => {
                _pc = 20;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                let _ = BUG(&[]);
                _pc = 22;
            }
            22 => {
                _pc = if (v27 < 0_i64) { 23 } else { 25 };
            }
            23 => {
                _pc = 21;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                v40 = sub_cd6176(&[0_i64]);
                v38 = v28;
                v29 = sub_cd27c1(&[0_i64, 0_i64]);
                let _ = (v29, 204_i64);
                let _ = ((v29.wrapping_add(8_i64)), 0_i64);
                let _ = ((v29.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v29.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v29.wrapping_add(32_i64)), v25);
                let _ = ((v29.wrapping_add(40_i64)), v26);
                let _ = ((v29.wrapping_add(48_i64)), 0_i64);
                let _ = ((v29.wrapping_add(56_i64)), v21);
                let _ = ((v29.wrapping_add(64_i64)), v23);
                let _ = qmemcpy(&[(v29.wrapping_add(72_i64)), v47, 2240_i64]);
                let _ = ((v29.wrapping_add(2312_i64)), v18);
                let _ = ((v29.wrapping_add(4560_i64)), 0_i64);
                let _ = ((v29.wrapping_add(4584_i64)), 0_i64);
                let _ = ((v29.wrapping_add(4568_i64)), 0_i64);
                let _ = ((v29.wrapping_add(4600_i64)), v40);
                let _ = ((v29.wrapping_add(4608_i64)), v38);
                v30 = sub_15fc719(&[(0_i64.wrapping_add(62_i64)), 0_i64, 0_i64]);
                let _ = ((v43.wrapping_add(0_i64)), v26);
                v31 = (v25.wrapping_add(96_i64));
                _pc = if (v31 != 0_i64) { 26 } else { 27 };
            }
            26 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v25.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 27;
            }
            27 => {
                let _ = sub_19d2520(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
                v8 = v37;
                v32 = ptr;
                _pc = 28;
            }
            28 => {
                _pc = if (_InterlockedCompareExchange64(&[v29, 132_i64, 204_i64]) != 204_i64) { 29 } else { 30 };
            }
            29 => {
                // field: EntrypointRequest::payload_arg (u64 @ +32) | (*(void (__fastcall **)(__int64))(*(_QWORD *)(v29 + 16) + 32LL))(a1: v29);
                _pc = 30;
            }
            30 => {
                v7 = v44;
                _pc = 31;
            }
            31 => {
                let _ = sub_3f795d(&[0_i64, 0_i64]);
                let _ = free(&[0_i64]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xd30f4a | size=1391B | source=crates/kr-services/src/shop.rs:724
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d30f4a(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i8 = 0_i8;
    let mut v13: i128 = 0_i128;
    let mut v14: i128 = 0_i128;
    let mut v15: i64 = 0_i64;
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
    let mut v36: i128 = 0_i128;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a50180 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a59270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd27c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd5624 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd564e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cea3ff = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ced4cc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d30b16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d314b9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eca3cf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f05d0a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f14955 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ({ let _ = 0_i64; 0_i64 });
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v41]), 0_i64])]) != 65535_i64) { 1 } else { 3 };
            }
            1 => {
                let _ = sub_cfd355(&[0_i64]);
                let _ = sub_d314b9(&[a1]);
                return;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v7 = a1;
                v8 = (a1.wrapping_add(1_i64));
                v9 = (a1.wrapping_add(2_i64));
                let _ = qmemcpy(&[v42, (a1.wrapping_add(3_i64)), 0_i64]);
                v10 = a3;
                v11 = (a3.wrapping_add(1_i64));
                _pc = if (a3 == -1_i64) { 4 } else { 10 };
            }
            4 => {
                v37 = (a3.wrapping_add(3_i64));
                v36 = (_mm_loadu_si128(&[v11]) as i128);
                let _ = sub_f14955(&[0_i64]);
                _pc = if (!(__OFSUB__(&[0_i64, ((v36 as i64).wrapping_add(0_i64))]) != 0_i64)) { 5 } else { 8 };
            }
            5 => {
                _pc = if (0_i64 != 0_i64) { 6 } else { 7 };
            }
            6 => {
                let _ = ((v40.wrapping_add(0_i64)), (v36 as i64));
                let _ = ((v40.wrapping_add(1_i64)), 0_i64);
                let _ = (((v41.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
                let _ = (((v41.wrapping_add(0_i64)).wrapping_add(1_i64)), 17_i64);
                let _ = (((v41.wrapping_add(1_i64)).wrapping_add(0_i64)), 0_i64);
                let _ = (((v41.wrapping_add(1_i64)).wrapping_add(1_i64)), 17_i64);
                let _ = (((v41.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                _pc = 7;
            }
            7 => {
                let _ = sub_a59270(&[]);
                let _ = sub_cd5624(&[0_i64]);
                let _ = sub_a50180(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd564e(&[0_i64]);
                let _ = sub_f05d0a(&[0_i64, 0_i64]);
                _pc = 8;
            }
            8 => {
                let _ = qmemcpy(&[v41, (a1.wrapping_add(3_i64)), 104_i64]);
                let _ = ((v40.wrapping_add(0_i64)), a2);
                let _ = ((v40.wrapping_add(1_i64)), -1_i64);
                let _ = ((((v40.wrapping_add(7_i64)) as u16) as i64), 256_i64);
                let _ = sub_d30b16(&[0_i64]);
                let _ = sub_eca3cf(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
                _pc = 31;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                v39 = v7;
                v12 = ((a1.wrapping_add(128_i64)) as i8);
                let _ = ((v40.wrapping_add(0_i64)), v10);
                let _ = ((v40.wrapping_add(1_i64)), v11);
                let _ = ((v40.wrapping_add(3_i64)), (a3.wrapping_add(3_i64)));
                v13 = ((a3.wrapping_add(3_i64)) as i128);
                v14 = ((a3.wrapping_add(4_i64)) as i128);
                let _ = ((v40.wrapping_add(4_i64)), _mm_loadu_si128(&[(a3.wrapping_add(2_i64))]));
                let _ = ((v40.wrapping_add(6_i64)), (v13 as i64));
                let _ = ((v40.wrapping_add(8_i64)), (v14 as i64));
                v31 = v8;
                let _ = sub_cd54fd(&[(0_i64.wrapping_add(5_i64)), 0_i64, 0_i64]);
                let _ = sub_ced4cc(&[0_i64, (0_i64.wrapping_add(6_i64))]);
                let _ = ((v43.wrapping_add(2232_i64)), 0_i64);
                let _ = qmemcpy(&[v41, v40, 80_i64]);
                let _ = qmemcpy(&[((v41.wrapping_add(6_i64)).wrapping_add(1_i64)), v42, 104_i64]);
                let _ = (((v41.wrapping_add(13_i64)).wrapping_add(0_i64)), (v12 as i64));
                v15 = (a2.wrapping_add(117_i64));
                let _ = ((a2.wrapping_add(117_i64)), (v15.wrapping_add(1_i64)));
                v16 = sub_cd27c1(&[0_i64, 0_i64]);
                let _ = qmemcpy(&[v16, v41, 216_i64]);
                v17 = sub_ee5a44(&[(0_i64.wrapping_add(105_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_cea3ff(&[0_i64]);
                v18 = sub_ee5b80(&[(0_i64.wrapping_add(94_i64)), (0_i64.wrapping_add(95_i64))]);
                v38 = v19;
                let _ = sub_b56ba0(&[]);
                v20 = 0_i64;
                v21 = 0_i64;
                _pc = 11;
            }
            11 => {
                v22 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v22 == 0_i64) { 11 } else { 12 };
            }
            12 => {
                v23 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v20 != 1_i64) { 13 } else { 22 };
            }
            13 => {
                _pc = if (v23 >= 0_i64) { 14 } else { 20 };
            }
            14 => {
                v35 = sub_cd279b(&[0_i64]);
                v33 = v28;
                v25 = sub_cd27c1(&[0_i64, 0_i64]);
                let _ = (v25, 204_i64);
                let _ = ((v25.wrapping_add(8_i64)), 0_i64);
                let _ = ((v25.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v25.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v25.wrapping_add(32_i64)), v21);
                let _ = ((v25.wrapping_add(40_i64)), v22);
                let _ = ((v25.wrapping_add(48_i64)), 0_i64);
                let _ = ((v25.wrapping_add(56_i64)), v18);
                let _ = ((v25.wrapping_add(64_i64)), v38);
                let _ = qmemcpy(&[(v25.wrapping_add(72_i64)), v43, 2240_i64]);
                let _ = ((v25.wrapping_add(2312_i64)), v15);
                let _ = ((v25.wrapping_add(4560_i64)), 0_i64);
                let _ = ((v25.wrapping_add(4584_i64)), 0_i64);
                let _ = ((v25.wrapping_add(4568_i64)), 0_i64);
                let _ = ((v25.wrapping_add(4600_i64)), v35);
                let _ = ((v25.wrapping_add(4608_i64)), v33);
                v29 = sub_15fc719(&[(0_i64.wrapping_add(39_i64)), 0_i64, 0_i64]);
                let _ = (((v36 as i64).wrapping_add(0_i64)), v22);
                v30 = (v21.wrapping_add(64_i64));
                _pc = if (v30 != 0_i64) { 15 } else { 16 };
            }
            15 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v21.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 16;
            }
            16 => {
                v7 = v39;
                v8 = v31;
                _pc = if (v29 != 0_i64) { 17 } else { 18 };
            }
            17 => {
                let _ = sub_19d4920(&[0_i64, 0_i64]);
                _pc = 18;
            }
            18 => {
                _pc = 28;
            }
            19 => {
                _pc = 20;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                let _ = BUG(&[]);
                _pc = 22;
            }
            22 => {
                _pc = if (v23 < 0_i64) { 23 } else { 25 };
            }
            23 => {
                _pc = 21;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                v34 = sub_cd6176(&[0_i64]);
                v32 = v24;
                v25 = sub_cd27c1(&[0_i64, 0_i64]);
                let _ = (v25, 204_i64);
                let _ = ((v25.wrapping_add(8_i64)), 0_i64);
                let _ = ((v25.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v25.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v25.wrapping_add(32_i64)), v21);
                let _ = ((v25.wrapping_add(40_i64)), v22);
                let _ = ((v25.wrapping_add(48_i64)), 0_i64);
                let _ = ((v25.wrapping_add(56_i64)), v18);
                let _ = ((v25.wrapping_add(64_i64)), v38);
                let _ = qmemcpy(&[(v25.wrapping_add(72_i64)), v43, 2240_i64]);
                let _ = ((v25.wrapping_add(2312_i64)), v15);
                let _ = ((v25.wrapping_add(4560_i64)), 0_i64);
                let _ = ((v25.wrapping_add(4584_i64)), 0_i64);
                let _ = ((v25.wrapping_add(4568_i64)), 0_i64);
                let _ = ((v25.wrapping_add(4600_i64)), v34);
                let _ = ((v25.wrapping_add(4608_i64)), v32);
                v26 = sub_15fc719(&[(0_i64.wrapping_add(62_i64)), 0_i64, 0_i64]);
                let _ = (((v36 as i64).wrapping_add(0_i64)), v22);
                v27 = (v21.wrapping_add(96_i64));
                _pc = if (v27 != 0_i64) { 26 } else { 27 };
            }
            26 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v21.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 27;
            }
            27 => {
                let _ = sub_19d2520(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
                v7 = v39;
                v8 = v31;
                _pc = 28;
            }
            28 => {
                _pc = if (_InterlockedCompareExchange64(&[v25, 132_i64, 204_i64]) != 204_i64) { 29 } else { 30 };
            }
            29 => {
                // field: EntrypointRequest::payload_arg (u64 @ +32) | (*(void (__fastcall **)(__int64))(*(_QWORD *)(v25 + 16) + 32LL))(a1: v25);
                _pc = 30;
            }
            30 => {
                _pc = 31;
            }
            31 => {
                let _ = sub_3f795d(&[0_i64, 0_i64]);
                let _ = free(&[0_i64]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xf15639 | size=1359B | source=crates/kr-services/src/shop.rs:724
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f15639(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut ptr: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i8 = 0_i8;
    let mut v15: i64 = 0_i64;
    let mut v16: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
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
    let mut v43: i64 = 0_i64;
    let mut v44: i64 = 0_i64;
    let mut v45: i64 = 0_i64;
    let mut v46: i64 = 0_i64;
    let mut v47: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a50180 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a59270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd5624 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd564e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ced4cc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eca3cf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b51 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f05d0a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f141d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f14955 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f15b88 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ({ let _ = 0_i64; 0_i64 });
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v46]), 0_i64])]) != 65535_i64) { 1 } else { 3 };
            }
            1 => {
                let _ = sub_cfd355(&[0_i64]);
                let _ = sub_f15b88(&[a1]);
                return;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v7 = a1;
                v8 = (a1.wrapping_add(1_i64));
                v9 = (a1.wrapping_add(3_i64));
                v10 = a3;
                v11 = (a1.wrapping_add(4_i64));
                v12 = (v10.wrapping_add(0_i64));
                v13 = (v10.wrapping_add(1_i64));
                ptr = v10;
                _pc = if ((v10.wrapping_add(0_i64)) == -1_i64) { 4 } else { 10 };
            }
            4 => {
                let _ = ((v45.wrapping_add(2_i64)), ((v10.wrapping_add(1_i64)).wrapping_add(1_i64)));
                let _ = (v45, _mm_loadu_si128(&[v13]));
                let _ = sub_f14955(&[0_i64]);
                _pc = if (!(__OFSUB__(&[0_i64, (v45.wrapping_add(0_i64))]) != 0_i64)) { 5 } else { 8 };
            }
            5 => {
                _pc = if (0_i64 != 0_i64) { 6 } else { 7 };
            }
            6 => {
                let _ = ((v43.wrapping_add(0_i64)), v45);
                let _ = ((v43.wrapping_add(1_i64)), 0_i64);
                let _ = (((v46.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
                let _ = (((v46.wrapping_add(0_i64)).wrapping_add(1_i64)), 17_i64);
                let _ = (((v46.wrapping_add(1_i64)).wrapping_add(0_i64)), 0_i64);
                let _ = (((v46.wrapping_add(1_i64)).wrapping_add(1_i64)), 17_i64);
                let _ = (((v46.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                _pc = 7;
            }
            7 => {
                let _ = sub_a59270(&[]);
                let _ = sub_cd5624(&[0_i64]);
                let _ = sub_a50180(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd564e(&[0_i64]);
                let _ = sub_f05d0a(&[0_i64, 0_i64]);
                _pc = 8;
            }
            8 => {
                let _ = (((v46.wrapping_add(0_i64)).wrapping_add(0_i64)), a2);
                let _ = (((v46.wrapping_add(0_i64)).wrapping_add(1_i64)), -1_i64);
                let _ = (((v46.wrapping_add(3_i64)).wrapping_add(4_i64)), 256_i64);
                let _ = sub_f141d0(&[0_i64, 0_i64, 0_i64, ((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64))]);
                let _ = sub_eca3cf(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
                v33 = ptr;
                _pc = 31;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                v44 = a1;
                v14 = ((a1.wrapping_add(40_i64)) as i8);
                v15 = (a1.wrapping_add(2_i64));
                let _ = ((v45.wrapping_add(0_i64)), v12);
                let _ = ((v45.wrapping_add(1_i64)), v13);
                let _ = ((v45.wrapping_add(3_i64)), ((v10.wrapping_add(1_i64)).wrapping_add(1_i64)));
                v16 = ((v10.wrapping_add(3_i64)) as i128);
                v17 = ((v10.wrapping_add(4_i64)) as i128);
                let _ = ((v45.wrapping_add(4_i64)), _mm_loadu_si128(&[(v10.wrapping_add(2_i64))]));
                let _ = ((v45.wrapping_add(6_i64)), (v16 as i64));
                let _ = ((v45.wrapping_add(8_i64)), (v17 as i64));
                v37 = v8;
                let _ = sub_ea90c1(&[(0_i64.wrapping_add(5_i64)), 0_i64, 0_i64]);
                let _ = sub_ced4cc(&[0_i64, (0_i64.wrapping_add(6_i64))]);
                let _ = ((v47.wrapping_add(2232_i64)), 0_i64);
                let _ = qmemcpy(&[v46, v45, 80_i64]);
                let _ = (((v46.wrapping_add(6_i64)).wrapping_add(1_i64)), v9);
                let _ = (((v46.wrapping_add(7_i64)).wrapping_add(0_i64)), v11);
                let _ = (((v46.wrapping_add(7_i64)).wrapping_add(8_i64)), (v14 as i64));
                v18 = (a2.wrapping_add(117_i64));
                let _ = ((a2.wrapping_add(117_i64)), (v18.wrapping_add(1_i64)));
                v19 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = qmemcpy(&[v19, v46, 128_i64]);
                v20 = sub_ee5a44(&[(0_i64.wrapping_add(105_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_ee5b51(&[0_i64, 0_i64]);
                v22 = sub_ee5b80(&[(0_i64.wrapping_add(94_i64)), (0_i64.wrapping_add(95_i64))]);
                v24 = v23;
                let _ = sub_b56ba0(&[]);
                v25 = 0_i64;
                v26 = 0_i64;
                _pc = 11;
            }
            11 => {
                v27 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v27 == 0_i64) { 11 } else { 12 };
            }
            12 => {
                v28 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v25 != 1_i64) { 13 } else { 22 };
            }
            13 => {
                _pc = if (v28 >= 0_i64) { 14 } else { 20 };
            }
            14 => {
                v41 = sub_cd279b(&[0_i64]);
                v39 = v34;
                v30 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v30, 204_i64);
                let _ = ((v30.wrapping_add(8_i64)), 0_i64);
                let _ = ((v30.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v30.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v30.wrapping_add(32_i64)), v26);
                let _ = ((v30.wrapping_add(40_i64)), v27);
                let _ = ((v30.wrapping_add(48_i64)), 0_i64);
                let _ = ((v30.wrapping_add(56_i64)), v22);
                let _ = ((v30.wrapping_add(64_i64)), v24);
                let _ = qmemcpy(&[(v30.wrapping_add(72_i64)), v47, 2240_i64]);
                let _ = ((v30.wrapping_add(2312_i64)), v18);
                let _ = ((v30.wrapping_add(4560_i64)), 0_i64);
                let _ = ((v30.wrapping_add(4584_i64)), 0_i64);
                let _ = ((v30.wrapping_add(4568_i64)), 0_i64);
                let _ = ((v30.wrapping_add(4600_i64)), v41);
                let _ = ((v30.wrapping_add(4608_i64)), v39);
                v35 = sub_15fc719(&[(0_i64.wrapping_add(39_i64)), 0_i64, 0_i64]);
                let _ = ((v43.wrapping_add(0_i64)), v27);
                v36 = (v26.wrapping_add(64_i64));
                _pc = if (v36 != 0_i64) { 15 } else { 16 };
            }
            15 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v26.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 16;
            }
            16 => {
                v8 = v37;
                v33 = ptr;
                _pc = if (v35 != 0_i64) { 17 } else { 18 };
            }
            17 => {
                let _ = sub_19d4920(&[0_i64, 0_i64]);
                _pc = 18;
            }
            18 => {
                _pc = 28;
            }
            19 => {
                _pc = 20;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                let _ = BUG(&[]);
                _pc = 22;
            }
            22 => {
                _pc = if (v28 < 0_i64) { 23 } else { 25 };
            }
            23 => {
                _pc = 21;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                v40 = sub_cd6176(&[0_i64]);
                v38 = v29;
                v30 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v30, 204_i64);
                let _ = ((v30.wrapping_add(8_i64)), 0_i64);
                let _ = ((v30.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v30.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v30.wrapping_add(32_i64)), v26);
                let _ = ((v30.wrapping_add(40_i64)), v27);
                let _ = ((v30.wrapping_add(48_i64)), 0_i64);
                let _ = ((v30.wrapping_add(56_i64)), v22);
                let _ = ((v30.wrapping_add(64_i64)), v24);
                let _ = qmemcpy(&[(v30.wrapping_add(72_i64)), v47, 2240_i64]);
                let _ = ((v30.wrapping_add(2312_i64)), v18);
                let _ = ((v30.wrapping_add(4560_i64)), 0_i64);
                let _ = ((v30.wrapping_add(4584_i64)), 0_i64);
                let _ = ((v30.wrapping_add(4568_i64)), 0_i64);
                let _ = ((v30.wrapping_add(4600_i64)), v40);
                let _ = ((v30.wrapping_add(4608_i64)), v38);
                v31 = sub_15fc719(&[(0_i64.wrapping_add(62_i64)), 0_i64, 0_i64]);
                let _ = ((v43.wrapping_add(0_i64)), v27);
                v32 = (v26.wrapping_add(96_i64));
                _pc = if (v32 != 0_i64) { 26 } else { 27 };
            }
            26 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v26.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 27;
            }
            27 => {
                let _ = sub_19d2520(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
                v8 = v37;
                v33 = ptr;
                _pc = 28;
            }
            28 => {
                _pc = if (_InterlockedCompareExchange64(&[v30, 132_i64, 204_i64]) != 204_i64) { 29 } else { 30 };
            }
            29 => {
                // field: EntrypointRequest::payload_arg (u64 @ +32) | (*(void (__fastcall **)(__int64))(*(_QWORD *)(v30 + 16) + 32LL))(a1: v30);
                _pc = 30;
            }
            30 => {
                v7 = v44;
                _pc = 31;
            }
            31 => {
                let _ = sub_3f795d(&[0_i64, 0_i64]);
                let _ = free(&[0_i64]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xd2e641 | size=726B | source=crates/kr-services/src/shop.rs:753
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d2e641(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i8 = 0_i8;
    let mut v13: i128 = 0_i128;
    let mut v14: i32 = 0_i32;
    let mut v15: i32 = 0_i32;
    let mut v16: i64 = 0_i64;
    let mut v17: i128 = 0_i128;
    let mut v18: i128 = 0_i128;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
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
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd27c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cdc6bd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d00944 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2e45f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2e4c5 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2e917 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f05b56 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f13dd2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f13e35 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ({ let _ = 0_i64; 0_i64 });
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v21]), 0_i64])]) != 65535_i64) { 1 } else { 3 };
            }
            1 => {
                let _ = sub_cfd355(&[0_i64]);
                let _ = sub_d2e917(&[a1]);
                return;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                let _ = qmemcpy(&[v21, a1, 0_i64]);
                v10 = (a1.wrapping_add(808_i64));
                v11 = a3;
                v12 = ((a3.wrapping_add(8_i64)) as i8);
                _pc = if (a3 != -1_i64) { 4 } else { 9 };
            }
            4 => {
                let _ = ((v20.wrapping_add(0_i64)), a3);
                let _ = ((((v20.wrapping_add(1_i64)) as u8) as i64), (v12 as i64));
                // field: EntrypointRequest::payload_flags (u8 @ +25)
                v13 = ((a3.wrapping_add(25_i64)) as i128);
                let _ = (((v20.wrapping_add(1_i64)).wrapping_add(1_i64)), _mm_loadu_si128(&[(a3.wrapping_add(9_i64))]));
                let _ = (((v20.wrapping_add(3_i64)).wrapping_add(1_i64)), (v13 as i64));
                let _ = ((v20.wrapping_add(5_i64)), (a3.wrapping_add(5_i64)));
                _pc = if (0_i64 != 0_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = ((v19.wrapping_add(0_i64)), v20);
                let _ = ((v19.wrapping_add(1_i64)), 0_i64);
                let _ = ((v22.wrapping_add(0_i64)), 0_i64);
                let _ = ((v22.wrapping_add(1_i64)), 17_i64);
                let _ = ((v22.wrapping_add(2_i64)), 0_i64);
                let _ = ((v22.wrapping_add(3_i64)), 17_i64);
                let _ = ((v22.wrapping_add(4_i64)), 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                _pc = 6;
            }
            6 => {
                let _ = sub_f05b56(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = ((((v22.wrapping_add(7_i64)) as u16) as i64), 0_i64);
                let _ = ((v22.wrapping_add(1_i64)), -1_i64);
                let _ = ((v22.wrapping_add(0_i64)), a2);
                let _ = sub_d2e45f(&[(0_i64.wrapping_add(784_i64)), (0_i64.wrapping_add(792_i64)), (0_i64.wrapping_add(1_i64))]);
                let _ = sub_cdc6bd(&[0_i64]);
                _pc = 7;
            }
            7 => {
                let _ = sub_d2e4c5(&[0_i64]);
                let _ = sub_d00944(&[(0_i64.wrapping_add(576_i64))]);
                let _ = sub_3f795d(&[(0_i64.wrapping_add(760_i64)), (0_i64.wrapping_add(768_i64))]);
                _pc = 18;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                _pc = if ((v12 as i64) != 0_i64) { 10 } else { 17 };
            }
            10 => {
                _pc = if ((v12 as i64) == 1_i64) { 11 } else { 12 };
            }
            11 => {
                let _ = sub_f05bb0(&[0_i64]);
                _pc = 15;
            }
            12 => {
                _pc = if (0_i64 != 0_i64) { 13 } else { 14 };
            }
            13 => {
                let _ = ((v22.wrapping_add(0_i64)), 0_i64);
                let _ = ((v22.wrapping_add(1_i64)), 17_i64);
                let _ = ((v22.wrapping_add(2_i64)), 0_i64);
                let _ = ((v22.wrapping_add(3_i64)), 17_i64);
                let _ = ((v22.wrapping_add(4_i64)), 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                _pc = 14;
            }
            14 => {
                let _ = sub_f05b56(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 15;
            }
            15 => {
                let _ = ((((v22.wrapping_add(7_i64)) as u16) as i64), 0_i64);
                let _ = ((v22.wrapping_add(1_i64)), -1_i64);
                let _ = ((v22.wrapping_add(0_i64)), a2);
                let _ = sub_d2e45f(&[(0_i64.wrapping_add(784_i64)), (0_i64.wrapping_add(792_i64)), (0_i64.wrapping_add(1_i64))]);
                _pc = 7;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                let _ = sub_f13dd2(&[0_i64, 0_i64]);
                let _ = qmemcpy(&[v22, a1, 576_i64]);
                let _ = qmemcpy(&[v20, (a1.wrapping_add(576_i64)), 0_i64]);
                v14 = ((v21.wrapping_add(744_i64)) as i32);
                v15 = ((v21.wrapping_add(800_i64)) as i32);
                v18 = ((v21.wrapping_add(784_i64)) as i128);
                v16 = sub_cd27c1(&[0_i64, 0_i64]);
                let _ = (v16, (v18 as i64));
                let _ = (((v17 as i64).wrapping_add(1_i64)), 0_i64);
                let _ = ((v17 as i64), v16);
                let _ = sub_f13e35(&[0_i64, 0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(760_i64)), 0_i64, 0_i64]);
                _pc = 18;
            }
            18 => {
                let _ = free(&[0_i64]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xd30ba8 | size=782B | source=crates/kr-services/src/shop.rs:753
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d30ba8(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i8 = 0_i8;
    let mut v13: i128 = 0_i128;
    let mut v14: i64 = 0_i64;
    let mut v15: i32 = 0_i32;
    let mut v16: i64 = 0_i64;
    let mut v17: i128 = 0_i128;
    let mut v18: i32 = 0_i32;
    let mut v19: i64 = 0_i64;
    let mut v20: i8 = 0_i8;
    let mut v21: i128 = 0_i128;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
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
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd27c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cdc6bd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d00944 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2e4c5 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d30b16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d30eb6 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f05b56 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f13dd2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f13e35 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ({ let _ = 0_i64; 0_i64 });
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v24]), 0_i64])]) != 65535_i64) { 1 } else { 3 };
            }
            1 => {
                let _ = sub_cfd355(&[0_i64]);
                let _ = sub_d30eb6(&[a1]);
                return;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                let _ = qmemcpy(&[v25, a1, 896_i64]);
                v10 = (a1.wrapping_add(896_i64));
                v11 = a3;
                v12 = ((a3.wrapping_add(8_i64)) as i8);
                _pc = if (a3 != -1_i64) { 4 } else { 9 };
            }
            4 => {
                v19 = a3;
                v20 = ((v12 as i64) as i8);
                // field: EntrypointRequest::payload_flags (u8 @ +25)
                v13 = ((a3.wrapping_add(25_i64)) as i128);
                v21 = (_mm_loadu_si128(&[(a3.wrapping_add(9_i64))]) as i128);
                let _ = (v22, (v13 as i64));
                let _ = ((v22.wrapping_add(15_i64)), (a3.wrapping_add(5_i64)));
                _pc = if (0_i64 != 0_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = ((v23.wrapping_add(0_i64)), v19);
                let _ = ((v23.wrapping_add(1_i64)), 0_i64);
                let _ = (((v24.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
                let _ = (((v24.wrapping_add(0_i64)).wrapping_add(1_i64)), 17_i64);
                let _ = (((v24.wrapping_add(1_i64)).wrapping_add(0_i64)), 0_i64);
                let _ = (((v24.wrapping_add(1_i64)).wrapping_add(1_i64)), 17_i64);
                let _ = (((v24.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                _pc = 6;
            }
            6 => {
                let _ = sub_f05b56(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = qmemcpy(&[v24, (a1.wrapping_add(784_i64)), 104_i64]);
                let _ = ((((v23.wrapping_add(7_i64)) as u16) as i64), 0_i64);
                let _ = ((v23.wrapping_add(1_i64)), -1_i64);
                let _ = ((v23.wrapping_add(0_i64)), a2);
                let _ = sub_d30b16(&[0_i64]);
                let _ = sub_cdc6bd(&[0_i64]);
                _pc = 7;
            }
            7 => {
                let _ = sub_d2e4c5(&[0_i64]);
                let _ = sub_d00944(&[(0_i64.wrapping_add(72_i64))]);
                let _ = sub_3f795d(&[(0_i64.wrapping_add(95_i64)), (0_i64.wrapping_add(96_i64))]);
                _pc = 18;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                _pc = if ((v12 as i64) != 0_i64) { 10 } else { 17 };
            }
            10 => {
                _pc = if ((v12 as i64) == 1_i64) { 11 } else { 12 };
            }
            11 => {
                let _ = sub_f05bb0(&[0_i64]);
                let _ = qmemcpy(&[v24, (a1.wrapping_add(784_i64)), 104_i64]);
                let _ = ((((v23.wrapping_add(7_i64)) as u16) as i64), 0_i64);
                let _ = ((v23.wrapping_add(1_i64)), -1_i64);
                let _ = ((v23.wrapping_add(0_i64)), a2);
                v14 = v24;
                _pc = 15;
            }
            12 => {
                _pc = if (0_i64 != 0_i64) { 13 } else { 14 };
            }
            13 => {
                let _ = (((v24.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
                let _ = (((v24.wrapping_add(0_i64)).wrapping_add(1_i64)), 17_i64);
                let _ = (((v24.wrapping_add(1_i64)).wrapping_add(0_i64)), 0_i64);
                let _ = (((v24.wrapping_add(1_i64)).wrapping_add(1_i64)), 17_i64);
                let _ = (((v24.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                _pc = 14;
            }
            14 => {
                let _ = sub_f05b56(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                v14 = (v25.wrapping_add(98_i64));
                let _ = (((v24.wrapping_add(3_i64)).wrapping_add(4_i64)), 0_i64);
                let _ = (((v24.wrapping_add(0_i64)).wrapping_add(1_i64)), -1_i64);
                let _ = (((v24.wrapping_add(0_i64)).wrapping_add(0_i64)), a2);
                _pc = 15;
            }
            15 => {
                let _ = sub_d30b16(&[0_i64]);
                _pc = 7;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                let _ = sub_f13dd2(&[0_i64, 0_i64]);
                let _ = qmemcpy(&[v24, a1, 0_i64]);
                let _ = qmemcpy(&[v23, (a1.wrapping_add(576_i64)), 0_i64]);
                v15 = ((v25.wrapping_add(93_i64)) as i32);
                v18 = ((((v25.wrapping_add(111_i64)) as u8) as i64) as i32);
                v16 = sub_cd27c1(&[0_i64, 0_i64]);
                let _ = qmemcpy(&[v16, (a1.wrapping_add(784_i64)), 104_i64]);
                let _ = (((v17 as i64).wrapping_add(1_i64)), 0_i64);
                let _ = ((v17 as i64), v16);
                let _ = sub_f13e35(&[0_i64, 0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(95_i64)), 0_i64, 0_i64]);
                _pc = 18;
            }
            18 => {
                let _ = free(&[0_i64]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xf14233 | size=720B | source=crates/kr-services/src/shop.rs:753
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f14233(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i8 = 0_i8;
    let mut v13: i128 = 0_i128;
    let mut v14: i32 = 0_i32;
    let mut v15: i32 = 0_i32;
    let mut v16: i64 = 0_i64;
    let mut v17: i128 = 0_i128;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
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
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ebd512 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edc6b3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edc917 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f05b56 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f13dd2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f13e35 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f141d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f14503 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ({ let _ = 0_i64; 0_i64 });
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v20]), 0_i64])]) != 65535_i64) { 1 } else { 3 };
            }
            1 => {
                let _ = sub_cfd355(&[0_i64]);
                let _ = sub_f14503(&[a1]);
                return;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                let _ = qmemcpy(&[v20, a1, 0_i64]);
                v10 = (a1.wrapping_add(808_i64));
                v11 = a3;
                v12 = ((a3.wrapping_add(8_i64)) as i8);
                _pc = if (a3 != -1_i64) { 4 } else { 9 };
            }
            4 => {
                let _ = ((v19.wrapping_add(0_i64)), a3);
                let _ = ((((v19.wrapping_add(1_i64)) as u8) as i64), (v12 as i64));
                // field: EntrypointRequest::payload_flags (u8 @ +25)
                v13 = ((a3.wrapping_add(25_i64)) as i128);
                let _ = (((v19.wrapping_add(1_i64)).wrapping_add(1_i64)), _mm_loadu_si128(&[(a3.wrapping_add(9_i64))]));
                let _ = (((v19.wrapping_add(3_i64)).wrapping_add(1_i64)), (v13 as i64));
                let _ = ((v19.wrapping_add(5_i64)), (a3.wrapping_add(5_i64)));
                _pc = if (0_i64 != 0_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = ((v18.wrapping_add(0_i64)), v19);
                let _ = ((v18.wrapping_add(1_i64)), 0_i64);
                let _ = ((v21.wrapping_add(0_i64)), 0_i64);
                let _ = ((v21.wrapping_add(1_i64)), 17_i64);
                let _ = ((v21.wrapping_add(2_i64)), 0_i64);
                let _ = ((v21.wrapping_add(3_i64)), 17_i64);
                let _ = ((v21.wrapping_add(4_i64)), 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                _pc = 6;
            }
            6 => {
                let _ = sub_f05b56(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = ((v21.wrapping_add(0_i64)), a2);
                let _ = ((v21.wrapping_add(1_i64)), -1_i64);
                let _ = ((((v21.wrapping_add(7_i64)) as u16) as i64), 0_i64);
                let _ = sub_f141d0(&[(0_i64.wrapping_add(784_i64)), (0_i64.wrapping_add(792_i64)), 0_i64, (0_i64.wrapping_add(1_i64))]);
                let _ = sub_ebd512(&[0_i64]);
                _pc = 7;
            }
            7 => {
                let _ = sub_edc6b3(&[0_i64]);
                let _ = sub_edc917(&[(0_i64.wrapping_add(576_i64))]);
                let _ = sub_3f795d(&[(0_i64.wrapping_add(760_i64)), (0_i64.wrapping_add(768_i64))]);
                _pc = 18;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                _pc = if ((v12 as i64) != 0_i64) { 10 } else { 17 };
            }
            10 => {
                _pc = if ((v12 as i64) == 1_i64) { 11 } else { 12 };
            }
            11 => {
                let _ = sub_f05bb0(&[0_i64]);
                _pc = 15;
            }
            12 => {
                _pc = if (0_i64 != 0_i64) { 13 } else { 14 };
            }
            13 => {
                let _ = ((v21.wrapping_add(0_i64)), 0_i64);
                let _ = ((v21.wrapping_add(1_i64)), 17_i64);
                let _ = ((v21.wrapping_add(2_i64)), 0_i64);
                let _ = ((v21.wrapping_add(3_i64)), 17_i64);
                let _ = ((v21.wrapping_add(4_i64)), 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                _pc = 14;
            }
            14 => {
                let _ = sub_f05b56(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 15;
            }
            15 => {
                let _ = ((v21.wrapping_add(0_i64)), a2);
                let _ = ((v21.wrapping_add(1_i64)), -1_i64);
                let _ = ((((v21.wrapping_add(7_i64)) as u16) as i64), 0_i64);
                let _ = sub_f141d0(&[(0_i64.wrapping_add(784_i64)), (0_i64.wrapping_add(792_i64)), 0_i64, (0_i64.wrapping_add(1_i64))]);
                _pc = 7;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                let _ = sub_f13dd2(&[0_i64, 0_i64]);
                let _ = qmemcpy(&[v21, a1, 576_i64]);
                let _ = qmemcpy(&[v19, (a1.wrapping_add(576_i64)), 0_i64]);
                v14 = ((v20.wrapping_add(744_i64)) as i32);
                v15 = ((v20.wrapping_add(800_i64)) as i32);
                v16 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v16, (v20.wrapping_add(784_i64)));
                let _ = (((v17 as i64).wrapping_add(1_i64)), 0_i64);
                let _ = ((v17 as i64), v16);
                let _ = sub_f13e35(&[0_i64, 0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(760_i64)), 0_i64, 0_i64]);
                _pc = 18;
            }
            18 => {
                let _ = free(&[0_i64]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xf1454b | size=985B | source=crates/kr-services/src/shop.rs:784
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f1454b(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i128 = 0_i128;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i8 = 0_i8;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i128 = 0_i128;
    let mut v27: i128 = 0_i128;
    let mut v28: i128 = 0_i128;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v7: i128 = 0_i128;
    let mut v8: i128 = 0_i128;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ed045e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edc6b3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b51 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee8961 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef0763 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efcb4f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f05d0a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f14924 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f14955 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f1496b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f149bb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f14a17 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = 0_i64; 0_i64 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v32]), 0_i64])]) == 65535_i64) {
        let _ = qmemcpy(&[v33, a1, 640_i64]);
        v7 = ((a3.wrapping_add(1_i64)) as i128);
        v8 = ((a3.wrapping_add(2_i64)) as i128);
        v26 = (a3 as i128);
        v28 = ((v8 as i64) as i128);
        v27 = ((v7 as i64) as i128);
        v25 = a2;
        if ((v26 as i64) == -1_i64) {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((v31.wrapping_add(2_i64)), (a3.wrapping_add(24_i64)));
            let _ = (v31, _mm_loadu_si128(&[(a3.wrapping_add(8_i64))]));
            let _ = sub_f14955(&[0_i64]);
            if (0_i64 != 0_i64) {
                let _ = (v30, v31);
                let _ = ((v30.wrapping_add(8_i64)), 0_i64);
                let _ = (v32, 0_i64);
                let _ = ((v32.wrapping_add(4_i64)), 17_i64);
                let _ = ((v32.wrapping_add(8_i64)), 0_i64);
                let _ = ((v32.wrapping_add(12_i64)), 17_i64);
                let _ = ((v32.wrapping_add(16_i64)), 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
            }
            v19 = 13_i64;
            if ((v31.wrapping_add(0_i64)) != 3_i64) {
                v19 = (v31.wrapping_add(3_i64));
            }
            v20 = 0_i64;
            if ((v31.wrapping_add(0_i64)) != 3_i64) {
                v20 = (v31.wrapping_add(2_i64));
            }
            let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_f05d0a(&[0_i64, 0_i64]);
            let _ = (v32, a2);
            let _ = ((v32.wrapping_add(4_i64)), -1_i64);
            let _ = ((v32.wrapping_add(28_i64)), 0_i64);
            let _ = sub_f1496b(&[(0_i64.wrapping_add(77_i64)), (0_i64.wrapping_add(78_i64)), 0_i64, (0_i64.wrapping_add(4_i64))]);
            let _ = sub_cd545e(&[0_i64]);
            let _ = sub_3f795d(&[(0_i64.wrapping_add(74_i64)), (0_i64.wrapping_add(75_i64))]);
            let _ = sub_edc6b3(&[0_i64]);
        } else {
            v9 = (a3 as i128);
            v10 = ((a3.wrapping_add(1_i64)) as i128);
            let _ = ((v29.wrapping_add(4_i64)), (a3.wrapping_add(2_i64)));
            let _ = ((v29.wrapping_add(2_i64)), (v10 as i64));
            let _ = (v29, (v9 as i64));
            let _ = sub_f14924(&[(0_i64.wrapping_add(74_i64)), 0_i64]);
            v11 = (v33.wrapping_add(75_i64));
            v12 = (v33.wrapping_add(76_i64));
            v21 = ((v33.wrapping_add(79_i64)) as i8);
            let _ = qmemcpy(&[v31, v33, 592_i64]);
            let _ = ((v31.wrapping_add(80_i64)), (v33.wrapping_add(77_i64)));
            let _ = sub_ef0763(&[0_i64, ({ let _ = (0_i64, [((v26 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64]);
            v13 = (v22.wrapping_add(1_i64));
            v14 = (v22.wrapping_add(2_i64));
            let _ = sub_efcb4f(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64]);
            let _ = sub_f14955(&[0_i64]);
            if ((v21 as i64) != 0_i64) {
                let _ = sub_ef0763(&[(0_i64.wrapping_add(328_i64)), 0_i64, 0_i64]);
                let _ = qmemcpy(&[v24, v22, 0_i64]);
                let _ = qmemcpy(&[v32, v31, 656_i64]);
                v15 = (a2.wrapping_add(936_i64));
                let _ = ((a2.wrapping_add(936_i64)), (v15.wrapping_add(1_i64)));
                v16 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = qmemcpy(&[v16, v32, 680_i64]);
                v17 = sub_ee5a44(&[(0_i64.wrapping_add(888_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_ee5b51(&[0_i64, 0_i64]);
                let _ = ((v30.wrapping_add(120_i64)), v15);
                let _ = (v30, 2308_i64);
                let _ = ((v30.wrapping_add(2_i64)), 0_i64);
                let _ = ((v30.wrapping_add(3_i64)), _mm_loadu_si128(&[v23]));
                let _ = ((v30.wrapping_add(16_i64)), (v24.wrapping_add(1_i64)));
                let _ = ((v30.wrapping_add(128_i64)), 1_i64);
                let _ = sub_ee8961(&[(0_i64.wrapping_add(808_i64))]);
            } else {
                let _ = (v32, a2);
                let _ = ((v32.wrapping_add(4_i64)), _mm_loadu_si128(&[v22]));
                let _ = ((v32.wrapping_add(12_i64)), (v22.wrapping_add(2_i64)));
                let _ = sub_f14a17(&[0_i64, a2]);
            }
            let _ = sub_ed045e(&[0_i64]);
            let _ = sub_3f795d(&[(0_i64.wrapping_add(74_i64)), 0_i64]);
        }
        let _ = free(&[0_i64]);
    } else {
        let _ = sub_cfd355(&[0_i64]);
        let _ = sub_f149bb(&[a1]);
    }
}

// evidence=ida-playable | addr=0xf17d23 | size=976B | source=crates/kr-services/src/shop.rs:804
// attributed_module=kr_services::shop | attr_crate=kr-services | attr_source=crates/kr-services/src/shop.rs:804 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f17d23(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i8, mut a5: i64, mut a6: i64, mut a7: i128) -> i64 {
    let mut n: u64 = 0_u64;
    let mut s1: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i8 = 0_i8;
    let mut v13: i64 = 0_i64;
    let mut v14: i128 = 0_i128;
    let mut v15: i128 = 0_i128;
    let mut v16: i64 = 0_i64;
    let mut v17: bool = false;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: f64 = 0.0_f64;
    let mut v23: i64 = 0_i64;
    let mut v24: i128 = 0_i128;
    let mut v25: u64 = 0_u64;
    let mut v26: f64 = 0.0_f64;
    let mut v28: f64 = 0.0_f64;
    let mut v29: f64 = 0.0_f64;
    let mut v32: i128 = 0_i128;
    let mut v33: i64 = 0_i64;
    let mut v34: i128 = 0_i128;
    let mut v35: i128 = 0_i128;
    let mut v36: i64 = 0_i64;
    let mut v37: i128 = 0_i128;
    let mut v38: i128 = 0_i128;
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmplt_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1778520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177cc50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0a0ab = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eacd58 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd1a4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eef81c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f08412 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f181c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f181dc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if (((a7 as i64).wrapping_add(0_i64)) == ((0.0_f64).to_bits() as i64)) { 1 } else { 2 };
            }
            1 => {
                a7 = (0_i64 as i128);
                _pc = 2;
            }
            2 => {
                _pc = if (((a4 as i64) & 1_i64) == 0_i64) { 3 } else { 4 };
            }
            3 => {
                a7 = (0_i64 as i128);
                _pc = 4;
            }
            4 => {
                v17 = ((if (a3 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                v32 = ((a7 as i64) as i128);
                _pc = if ((v17 as i64) != 0_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = (v11, 0_i64);
                _pc = 7;
            }
            6 => {
                v11 = (a3.wrapping_add(8_i64));
                _pc = 7;
            }
            7 => {
                v28 = (v11 as f64);
                let _ = sub_cd7810(&[0_i64, (0_i64.wrapping_add(112_i64))]);
                _pc = if ((v37 as i64) == -1_i64) { 8 } else { 9 };
            }
            8 => {
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                _pc = 10;
            }
            9 => {
                n = ((v38 as i64) as u64);
                let _ = (s1, (v37 as i64));
                _pc = 10;
            }
            10 => {
                v12 = ((a2.wrapping_add(3936_i64)) as i8);
                _pc = if ((v12 as i64) == -1_i64) { 11 } else { 14 };
            }
            11 => {
                v19 = 9_i64;
                v18 = 0_i64;
                _pc = 12;
            }
            12 => {
                let _ = ((v34 as i64), v18);
                let _ = (((v34 as i64).wrapping_add(1_i64)), v19);
                let _ = ((v37 as i64), (v34 as i64));
                let _ = (((v37 as i64).wrapping_add(1_i64)), 0_i64);
                let _ = ((v38 as i64), s1);
                let _ = (((v38 as i64).wrapping_add(1_i64)), 0_i64);
                let _ = sub_eacd58(&[a1, 0_i64]);
                v20 = (s1.wrapping_add(1_i64));
                return sub_3f795d(&[(0_i64.wrapping_add(0_i64)), 0_i64]);
            }
            13 => {
                _pc = 14;
            }
            14 => {
                v13 = sub_177ccd0(&[0_i64, 0_i64]);
                _pc = if ((v13 == 0_i64) || (v13 == 0_i64)) { 15 } else { 19 };
            }
            15 => {
                v17 = ((if (sub_177ccd0(&[0_i64, 0_i64]) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                v18 = 0_i64;
                _pc = if ((v17 as i64) != 0_i64) { 16 } else { 17 };
            }
            16 => {
                v18 = 0_i64;
                _pc = 17;
            }
            17 => {
                v19 = ((5_i64.wrapping_mul((v17 as i64))).wrapping_add(4_i64));
                _pc = 12;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                v14 = (_mm_cmplt_sd(&[0_i64, (v32 as i64)]) as i128);
                v15 = (_mm_or_pd(&[_mm_andn_pd(&[(v14 as i64), 0_i64]), _mm_and_pd(&[(v32 as i64), (v14 as i64)])]) as i128);
                let _ = (((v15 as i64).wrapping_add(0_i64)), (((v15 as i64).wrapping_add(0_i64)).wrapping_mul((v28 as i64))));
                v32 = ((v15 as i64) as i128);
                _pc = if ((v12 as i64) == 5_i64) { 20 } else { 30 };
            }
            20 => {
                v16 = (if (sub_edd1a4(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(3944_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(3952_i64))]); 0_i64 }), 0_i64, 0_i64]) != 0_i64) { sub_1778520(&[(0_i64.wrapping_add(1_i64)), (n as i64)]) } else { 0_i64 });
                v21 = sub_d0a0ab(&[0_i64]);
                v29 = ((v22 as i64) as f64);
                let _ = sub_f08412(&[0_i64, (0_i64.wrapping_add(3944_i64))]);
                _pc = if ((v37 as i64) == -1_i64) { 21 } else { 22 };
            }
            21 => {
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                v23 = (((v37 as i64).wrapping_add(1_i64)).wrapping_add((32_i64.wrapping_mul(((v38 as i64).wrapping_add(1_i64))))));
                _pc = 23;
            }
            22 => {
                let _ = ((v36.wrapping_add(1_i64)), 0_i64);
                let _ = ((v36.wrapping_add(3_i64)), 0_i64);
                let _ = ((((v36.wrapping_add(0_i64)) as u8) as i64), 5_i64);
                v33 = v21;
                let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                v23 = ((v34 as i64).wrapping_add((32_i64.wrapping_mul((v35 as i64)))));
                v21 = (((((v21 as i64) >> 8) << 8) | ((v33 as u8) as i64)));
                _pc = 23;
            }
            23 => {
                _pc = if (v23 == 5_i64) { 24 } else { 29 };
            }
            24 => {
                _pc = if ((v21 & 1_i64) == 0_i64) { 25 } else { 26 };
            }
            25 => {
                v29 = (0_i64 as f64);
                _pc = 26;
            }
            26 => {
                let _ = sub_30da80(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64]);
                let _ = sub_177cc50(&[0_i64, (0_i64.wrapping_sub(((v32 as i64).wrapping_add(0_i64))))]);
                _pc = if ((v37 as i64) == 255_i64) { 27 } else { 28 };
            }
            27 => {
                let _ = ((v34 as i64), ((v37 as i64).wrapping_add(1_i64)));
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 28;
            }
            28 => {
                v35 = ((v38 as i64) as i128);
                v34 = ((v37 as i64) as i128);
                let _ = sub_eadb57(&[0_i64, (0_i64.wrapping_add(8_i64)), 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                _pc = 29;
            }
            29 => {
                _pc = 30;
            }
            30 => {
                let _ = ((v37 as i64), -9223372036854775808_i64);
                let _ = sub_eef81c(&[0_i64, 0_i64]);
                v24 = ((v32 as i64) as i128);
                _pc = if (((v32 as i64).wrapping_add(0_i64)) == ((0.0_f64).to_bits() as i64)) { 31 } else { 32 };
            }
            31 => {
                v24 = (0_i64 as i128);
                _pc = 32;
            }
            32 => {
                v32 = ((v24 as i64) as i128);
                v20 = (s1.wrapping_add(1_i64));
                v25 = ((n as i64) as u64);
                v26 = (sub_f181c0(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64]) as f64);
                let _ = sub_f181dc(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(5624_i64))]); 0_i64 }), 0_i64, 0_i64, a5, a6, (0_i64.wrapping_add(0_i64)), 0_i64]);
                let _ = (a1, -1_i64);
                return sub_3f795d(&[(0_i64.wrapping_add(0_i64)), 0_i64]);
            }
            33 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xf1665d | size=1092B | source=crates/kr-services/src/shop.rs:861
// attributed_module=kr_services::shop | attr_crate=kr-services | attr_source=crates/kr-services/src/shop.rs:861 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f1665d(mut a1: i64) {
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
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16cbb7 = |_a: &[i64]| -> i64 { panic!("slice index out of bounds") };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ced4cc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d00bc3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab653 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ebaa55 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b51 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef17c2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f16b45 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v2 = (a1.wrapping_add(35_i64));
                _pc = 1;
            }
            1 => {
                _pc = if true { 2 } else { 14 };
            }
            2 => {
                _pc = if (v2 == -1_i64) { 3 } else { 5 };
            }
            3 => {
                return;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                v3 = (a1.wrapping_add(37_i64));
                _pc = if (v3 == 0_i64) { 6 } else { 8 };
            }
            6 => {
                return;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                v4 = (a1.wrapping_add(36_i64));
                v5 = v4;
                let _ = qmemcpy(&[v33, (v4.wrapping_add(1_i64)), 72_i64]);
                let _ = memmove(&[0_i64, (0_i64.wrapping_add(10_i64)), ((0_i64.wrapping_mul(v3)).wrapping_sub(80_i64))]);
                v6 = (v3.wrapping_sub(1_i64));
                let _ = ((a1.wrapping_add(37_i64)), v6);
                _pc = if (v5 == -1_i64) { 9 } else { 10 };
            }
            9 => {
                let _ = sub_16cbb7(&[0_i64, 0_i64, 0_i64]);
                _pc = 10;
            }
            10 => {
                let _ = ((v32.wrapping_add(0_i64)), v5);
                let _ = qmemcpy(&[(v32.wrapping_add(1_i64)), v33, 72_i64]);
                let _ = sub_f16b45(&[0_i64]);
                v7 = sub_ef17c2(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
                _pc = if ((sub_d00bc3(&[0_i64]) & 1_i64) == 0_i64) { 11 } else { 13 };
            }
            11 => {
                _pc = 14;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                let _ = sub_eab653(&[0_i64]);
                let _ = sub_ebaa55(&[0_i64]);
                _pc = 1;
            }
            14 => {
                let _ = qmemcpy(&[v34, v32, 0_i64]);
                let _ = sub_ea90c1(&[(0_i64.wrapping_add(80_i64)), 0_i64, 0_i64]);
                let _ = sub_ced4cc(&[0_i64, (0_i64.wrapping_add(48_i64))]);
                let _ = ((v35.wrapping_add(2232_i64)), 0_i64);
                let _ = qmemcpy(&[v33, v32, 80_i64]);
                let _ = ((v33.wrapping_add(104_i64)), 1_i64);
                v8 = (a1.wrapping_add(117_i64));
                let _ = ((a1.wrapping_add(117_i64)), (v8.wrapping_add(1_i64)));
                v9 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = qmemcpy(&[v9, v33, 112_i64]);
                v10 = sub_ee5a44(&[(0_i64.wrapping_add(105_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_ee5b51(&[0_i64, 0_i64]);
                v12 = sub_ee5b80(&[(0_i64.wrapping_add(94_i64)), (0_i64.wrapping_add(95_i64))]);
                v14 = v13;
                let _ = sub_b56ba0(&[]);
                v15 = 0_i64;
                v16 = 0_i64;
                _pc = 15;
            }
            15 => {
                v17 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v17 == 0_i64) { 15 } else { 16 };
            }
            16 => {
                v18 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v15 != 1_i64) { 17 } else { 26 };
            }
            17 => {
                _pc = if (v18 >= 0_i64) { 18 } else { 24 };
            }
            18 => {
                v29 = sub_cd279b(&[0_i64]);
                v27 = v23;
                v20 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v20, 204_i64);
                let _ = ((v20.wrapping_add(8_i64)), 0_i64);
                let _ = ((v20.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v20.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v20.wrapping_add(32_i64)), v16);
                let _ = ((v20.wrapping_add(40_i64)), v17);
                let _ = ((v20.wrapping_add(48_i64)), 0_i64);
                let _ = ((v20.wrapping_add(56_i64)), v12);
                let _ = ((v20.wrapping_add(64_i64)), v14);
                let _ = qmemcpy(&[(v20.wrapping_add(72_i64)), v35, 2240_i64]);
                let _ = ((v20.wrapping_add(2312_i64)), v8);
                let _ = ((v20.wrapping_add(4560_i64)), 0_i64);
                let _ = ((v20.wrapping_add(4584_i64)), 0_i64);
                let _ = ((v20.wrapping_add(4568_i64)), 0_i64);
                let _ = ((v20.wrapping_add(4600_i64)), v29);
                let _ = ((v20.wrapping_add(4608_i64)), v27);
                v24 = sub_15fc719(&[(0_i64.wrapping_add(39_i64)), 0_i64, 0_i64]);
                v30 = v17;
                v25 = (v16.wrapping_add(64_i64));
                _pc = if (v25 != 0_i64) { 19 } else { 20 };
            }
            19 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v16.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 20;
            }
            20 => {
                _pc = if (v24 != 0_i64) { 21 } else { 22 };
            }
            21 => {
                let _ = sub_19d4920(&[0_i64, 0_i64]);
                _pc = 22;
            }
            22 => {
                _pc = 32;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                let _ = BUG(&[]);
                _pc = 26;
            }
            26 => {
                _pc = if (v18 < 0_i64) { 27 } else { 29 };
            }
            27 => {
                _pc = 25;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                v28 = sub_cd6176(&[0_i64]);
                v26 = v19;
                v20 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v20, 204_i64);
                let _ = ((v20.wrapping_add(8_i64)), 0_i64);
                let _ = ((v20.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v20.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v20.wrapping_add(32_i64)), v16);
                let _ = ((v20.wrapping_add(40_i64)), v17);
                let _ = ((v20.wrapping_add(48_i64)), 0_i64);
                let _ = ((v20.wrapping_add(56_i64)), v12);
                let _ = ((v20.wrapping_add(64_i64)), v14);
                let _ = qmemcpy(&[(v20.wrapping_add(72_i64)), v35, 2240_i64]);
                let _ = ((v20.wrapping_add(2312_i64)), v8);
                let _ = ((v20.wrapping_add(4560_i64)), 0_i64);
                let _ = ((v20.wrapping_add(4584_i64)), 0_i64);
                let _ = ((v20.wrapping_add(4568_i64)), 0_i64);
                let _ = ((v20.wrapping_add(4600_i64)), v28);
                let _ = ((v20.wrapping_add(4608_i64)), v26);
                v21 = sub_15fc719(&[(0_i64.wrapping_add(62_i64)), 0_i64, 0_i64]);
                v30 = v17;
                v22 = (v16.wrapping_add(96_i64));
                _pc = if (v22 != 0_i64) { 30 } else { 31 };
            }
            30 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v16.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 31;
            }
            31 => {
                let _ = sub_19d2520(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
                _pc = 32;
            }
            32 => {
                _pc = if (_InterlockedCompareExchange64(&[v20, 132_i64, 204_i64]) != 204_i64) { 33 } else { 34 };
            }
            33 => {
                // field: EntrypointRequest::payload_arg (u64 @ +32) | (*(void (__fastcall **)(__int64))(*(_QWORD *)(v20 + 16) + 32LL))(a1: v20);
                _pc = 34;
            }
            34 => {
                let _ = sub_eab653(&[0_i64]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xd2ef69 | size=1586B | source=crates/kr-services/src/shop.rs:910
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d2ef69(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut ptr: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i128 = 0_i128;
    let mut v15: i128 = 0_i128;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i8 = 0_i8;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i128 = 0_i128;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v34: i128 = 0_i128;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: i128 = 0_i128;
    let mut v38: i64 = 0_i64;
    let mut v39: i128 = 0_i128;
    let mut v4: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i128 = 0_i128;
    let mut v43: i128 = 0_i128;
    let mut v44: i64 = 0_i64;
    let mut v45: i64 = 0_i64;
    let mut v46: i64 = 0_i64;
    let mut v47: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15bb968 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a50180 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a59270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd27c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd5624 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd564e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ce6e37 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cea3ff = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2f59b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2f5cd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2f61d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ebaa55 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee8961 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eeeb9d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eeebd7 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eeebf2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef0763 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efcb4f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f14955 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f16208 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f162c2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f17715 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v4 = a3;
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = 0_i64; 0_i64 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v47]), 0_i64])]) == 65535_i64) {
        let _ = qmemcpy(&[v46, a1, 0_i64]);
        v7 = (v4.wrapping_add(8_i64));
        if (v4 == -1_i64) {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((v45.wrapping_add(1_i64)), (v4.wrapping_add(24_i64)));
            let _ = ((v45.wrapping_add(0_i64)), _mm_loadu_si128(&[v7]));
            let _ = sub_f14955(&[0_i64]);
            v25 = 13_i64;
            if (((v45.wrapping_add(0_i64)).wrapping_add(0_i64)) != 3_i64) {
                v25 = ((v45.wrapping_add(1_i64)).wrapping_add(1_i64));
            }
            v26 = 0_i64;
            if (((v45.wrapping_add(0_i64)).wrapping_add(0_i64)) != 3_i64) {
                v26 = ((v45.wrapping_add(1_i64)).wrapping_add(0_i64));
            }
            if (sub_15bb968(&[0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) {
                let _ = sub_f16208(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
                let _ = ({ let _ = (0_i64.wrapping_add(702_i64)); 0_i64 });
                let _ = sub_f162c2(&[0_i64]);
            } else {
                if (0_i64 != 0_i64) {
                    v41 = v45;
                    let _ = (((v42 as i64).wrapping_add(0_i64)), 0_i64);
                    let _ = (((v47.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
                    let _ = (((v47.wrapping_add(0_i64)).wrapping_add(1_i64)), 17_i64);
                    let _ = (((v47.wrapping_add(1_i64)).wrapping_add(0_i64)), 0_i64);
                    let _ = (((v47.wrapping_add(1_i64)).wrapping_add(1_i64)), 17_i64);
                    let _ = (((v47.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
                    let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                }
            }
            let _ = (((v47.wrapping_add(0_i64)).wrapping_add(0_i64)), a2);
            let _ = (((v47.wrapping_add(0_i64)).wrapping_add(1_i64)), -1_i64);
            let _ = sub_d2f5cd(&[(0_i64.wrapping_add(13_i64)), (0_i64.wrapping_add(14_i64)), 0_i64, ((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64))]);
            let _ = sub_cd545e(&[0_i64]);
        } else {
            v8 = (v4.wrapping_add(5_i64));
            v41 = v4;
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            v9 = ((v4.wrapping_add(24_i64)) as i128);
            v42 = (v7 as i128);
            v43 = ((v9 as i64) as i128);
            v44 = v8;
            v10 = (a2.wrapping_add(702_i64));
            v11 = (a2.wrapping_add(703_i64));
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = (0_i64.wrapping_add(4_i64)); (0_i64.wrapping_add(5_i64)) }) }) });
            ptr = v4;
            if ((((v45.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) || ({ let _ = qmemcpy(&[v47, v45, 136_i64]); ({ let _ = ({ v12 = ((v45.wrapping_add(1_i64)).wrapping_add(1_i64)); (v12 as i64) }); ({ let _ = ({ let _ = v38; (v45.wrapping_add(2_i64)) }); ({ let _ = sub_3f795d(&[((0_i64.wrapping_add(0_i64)).wrapping_add(0_i64)), ((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64))]); ({ let _ = sub_3f795d(&[((0_i64.wrapping_add(3_i64)).wrapping_add(0_i64)), ((0_i64.wrapping_add(3_i64)).wrapping_add(1_i64))]); ({ let _ = sub_3f795d(&[((0_i64.wrapping_add(4_i64)).wrapping_add(1_i64)), ((0_i64.wrapping_add(5_i64)).wrapping_add(0_i64))]); ({ let _ = sub_cd6a26(&[(0_i64.wrapping_add(6_i64))]); (v12 == -1_i64) }) }) }) }) }) }) })) {
                let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            } else {
                v36 = v12;
                v37 = (v38 as i128);
            }
            let _ = sub_d2f59b(&[0_i64, 0_i64]);
            v34 = ((v46.wrapping_add(13_i64)) as i128);
            v13 = sub_cd27c1(&[0_i64, 0_i64]);
            v14 = ((v47.wrapping_add(1_i64)) as i128);
            v15 = ((v47.wrapping_add(2_i64)) as i128);
            let _ = (v13, (v47.wrapping_add(0_i64)));
            let _ = ((v13.wrapping_add(16_i64)), (v14 as i64));
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = ((v13.wrapping_add(32_i64)), (v15 as i64));
            let _ = ((v13.wrapping_add(48_i64)), (v34 as i64));
            v35 = sub_eeeb9d(&[0_i64, 0_i64, 0_i64]);
            v31 = sub_eeebd7(&[0_i64]);
            v16 = (v46.wrapping_add(11_i64));
            v17 = (v46.wrapping_add(12_i64));
            v18 = ((v46.wrapping_add(15_i64)) as i8);
            let _ = sub_ef0763(&[0_i64, (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
            v19 = ((v39 as i64).wrapping_add(1_i64));
            v20 = v40;
            let _ = sub_efcb4f(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64, 0_i64]);
            let _ = sub_f14955(&[0_i64]);
            if ((v18 as i64) != 0_i64) {
                let _ = sub_ef0763(&[0_i64, 0_i64, 0_i64]);
                let _ = (((v38.wrapping_add(2_i64)).wrapping_add(5_i64)), v40);
                let _ = ((v38.wrapping_add(5_i64)), (v39 as i64));
                let _ = (((v45.wrapping_add(1_i64)).wrapping_add(1_i64)), v31);
                let _ = (((v45.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
                v21 = (a2.wrapping_add(117_i64));
                let _ = ((a2.wrapping_add(117_i64)), (v21.wrapping_add(1_i64)));
                v22 = sub_cd27c1(&[0_i64, 0_i64]);
                v23 = ((v45.wrapping_add(1_i64)) as i128);
                let _ = (v22, (v45.wrapping_add(0_i64)));
                let _ = ((v22.wrapping_add(16_i64)), (v23 as i64));
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v22.wrapping_add(32_i64)), ((v45.wrapping_add(2_i64)).wrapping_add(0_i64)));
                v24 = sub_ee5a44(&[(0_i64.wrapping_add(111_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_cea3ff(&[0_i64]);
                let _ = (((v47.wrapping_add(7_i64)).wrapping_add(1_i64)), v21);
                let _ = (((v47.wrapping_add(0_i64)).wrapping_add(0_i64)), 2308_i64);
                let _ = (((v47.wrapping_add(0_i64)).wrapping_add(2_i64)), 0_i64);
                let _ = qmemcpy(&[((v47.wrapping_add(0_i64)).wrapping_add(3_i64)), v38, 29_i64]);
                let _ = (((v47.wrapping_add(8_i64)).wrapping_add(0_i64)), 1_i64);
                let _ = sub_ee8961(&[(0_i64.wrapping_add(101_i64))]);
            } else {
                let _ = (((v47.wrapping_add(0_i64)).wrapping_add(0_i64)), a2);
                let _ = ((v47.wrapping_add(8_i64)), (v39 as i64));
                let _ = (((v47.wrapping_add(1_i64)).wrapping_add(1_i64)), v40);
                let _ = sub_f17715(&[0_i64, 0_i64, 0_i64]);
            }
            v4 = ptr;
            let _ = sub_f14955(&[0_i64]);
            let _ = sub_a59270(&[]);
            let _ = sub_cd5624(&[0_i64]);
            v32 = ((v37 as i64).wrapping_add(0_i64));
            let _ = ((v47.wrapping_add(0_i64)), (v37 as i64));
            let _ = sub_a50180(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd564e(&[0_i64]);
            v27 = sub_eeebd7(&[0_i64]);
            let _ = qmemcpy(&[((v45.wrapping_add(0_i64)).wrapping_add(3_i64)), v38, 24_i64]);
            v28 = (a2.wrapping_add(117_i64));
            let _ = ((a2.wrapping_add(117_i64)), (v28.wrapping_add(1_i64)));
            v29 = sub_cd27c1(&[0_i64, 0_i64]);
            let _ = (v29, v27);
            let _ = ((v29.wrapping_add(1_i64)), 0_i64);
            v30 = sub_ee5a44(&[(0_i64.wrapping_add(111_i64)), 0_i64, 0_i64, 0_i64]);
            let _ = sub_cea3ff(&[0_i64]);
            let _ = (((v47.wrapping_add(7_i64)).wrapping_add(1_i64)), v28);
            let _ = (((v47.wrapping_add(0_i64)).wrapping_add(0_i64)), 264_i64);
            let _ = ((v47.wrapping_add(2_i64)), _mm_loadu_si128(&[v45]));
            let _ = ((v47.wrapping_add(1_i64)), (v45.wrapping_add(14_i64)));
            let _ = (((v47.wrapping_add(2_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = (((v47.wrapping_add(3_i64)).wrapping_add(1_i64)), -1_i64);
            let _ = (((v47.wrapping_add(5_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = (((v47.wrapping_add(6_i64)).wrapping_add(4_i64)), 256_i64);
            let _ = (((v47.wrapping_add(8_i64)).wrapping_add(0_i64)), 1_i64);
            let _ = sub_ee8961(&[(0_i64.wrapping_add(101_i64))]);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            let _ = sub_eeebf2(&[0_i64]);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            let _ = sub_ce6e37(&[0_i64]);
        }
        let _ = sub_ebaa55(&[0_i64]);
        let _ = sub_3f795d(&[(0_i64.wrapping_add(10_i64)), (0_i64.wrapping_add(11_i64))]);
        let _ = free(&[0_i64]);
    } else {
        let _ = sub_cfd355(&[0_i64]);
        let _ = sub_d2f61d(&[a1]);
    }
}

// evidence=ida-playable | addr=0xd314db | size=1543B | source=crates/kr-services/src/shop.rs:910
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d314db(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut ptr: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i8 = 0_i8;
    let mut v17: i64 = 0_i64;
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
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i128 = 0_i128;
    let mut v34: i64 = 0_i64;
    let mut v35: i128 = 0_i128;
    let mut v36: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v38: i128 = 0_i128;
    let mut v39: i128 = 0_i128;
    let mut v4: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15bb968 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a50180 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a59270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd27c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd5624 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd564e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ce6e37 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cea3ff = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2f59b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d31ae2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d31b32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ebaa55 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee8961 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eeeb9d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eeebd7 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eeebf2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef0763 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efcb4f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f14955 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f16208 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f162c2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f17715 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v4 = a3;
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = 0_i64; 0_i64 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v43]), 0_i64])]) == 65535_i64) {
        let _ = qmemcpy(&[v43, a1, 216_i64]);
        v7 = (v4.wrapping_add(8_i64));
        if (v4 == -1_i64) {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((v41.wrapping_add(8_i64)), (v4.wrapping_add(24_i64)));
            let _ = (v41, _mm_loadu_si128(&[v7]));
            let _ = sub_f14955(&[0_i64]);
            v22 = 13_i64;
            if (v41 != 3_i64) {
                v22 = (v41.wrapping_add(12_i64));
            }
            v23 = 0_i64;
            if (v41 != 3_i64) {
                v23 = (v41.wrapping_add(8_i64));
            }
            if (sub_15bb968(&[0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) {
                let _ = sub_f16208(&[((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64)), ((0_i64.wrapping_add(1_i64)).wrapping_add(0_i64))]);
                let _ = ({ let _ = (0_i64.wrapping_add(702_i64)); 0_i64 });
                let _ = sub_f162c2(&[0_i64]);
            } else {
                if (0_i64 != 0_i64) {
                    v37 = v41;
                    let _ = (((v38 as i64).wrapping_add(0_i64)), 0_i64);
                    let _ = (v42, 0_i64);
                    let _ = ((v42.wrapping_add(8_i64)), 17_i64);
                    let _ = ((v42.wrapping_add(16_i64)), 0_i64);
                    let _ = ((v42.wrapping_add(24_i64)), 17_i64);
                    let _ = ((v42.wrapping_add(32_i64)), 0_i64);
                    let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                }
            }
            let _ = (v42, a2);
            let _ = ((v42.wrapping_add(8_i64)), -1_i64);
            let _ = sub_d31ae2(&[((0_i64.wrapping_add(6_i64)).wrapping_add(1_i64)), a2, (0_i64.wrapping_add(8_i64))]);
            let _ = sub_cd545e(&[0_i64]);
        } else {
            v8 = (v4.wrapping_add(5_i64));
            v37 = v4;
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            v9 = ((v4.wrapping_add(24_i64)) as i128);
            v38 = (v7 as i128);
            v39 = ((v9 as i64) as i128);
            v40 = v8;
            v10 = (a2.wrapping_add(702_i64));
            v11 = (a2.wrapping_add(703_i64));
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = ((0_i64.wrapping_add(2_i64)).wrapping_add(0_i64)); ((0_i64.wrapping_add(2_i64)).wrapping_add(1_i64)) }) }) });
            ptr = v4;
            if ((v41 == -1_i64) || ({ let _ = qmemcpy(&[v42, v41, 136_i64]); ({ let _ = ({ v12 = (v41.wrapping_add(12_i64)); (v12 as i64) }); ({ let _ = ({ let _ = v34; (v41.wrapping_add(16_i64)) }); ({ let _ = sub_3f795d(&[0_i64, (0_i64.wrapping_add(8_i64))]); ({ let _ = sub_3f795d(&[(0_i64.wrapping_add(48_i64)), (0_i64.wrapping_add(56_i64))]); ({ let _ = sub_3f795d(&[(0_i64.wrapping_add(72_i64)), (0_i64.wrapping_add(80_i64))]); ({ let _ = sub_cd6a26(&[(0_i64.wrapping_add(96_i64))]); (v12 == -1_i64) }) }) }) }) }) }) })) {
                let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            } else {
                v32 = v12;
                v33 = (v34 as i128);
            }
            let _ = sub_d2f59b(&[0_i64, 0_i64]);
            let _ = qmemcpy(&[(v42.wrapping_add(48_i64)), ((v43.wrapping_add(6_i64)).wrapping_add(1_i64)), 104_i64]);
            v13 = sub_cd27c1(&[0_i64, 0_i64]);
            let _ = qmemcpy(&[v13, v42, 152_i64]);
            v31 = sub_eeeb9d(&[0_i64, 0_i64, 0_i64]);
            v28 = sub_eeebd7(&[0_i64]);
            v14 = ((v43.wrapping_add(5_i64)).wrapping_add(1_i64));
            v15 = ((v43.wrapping_add(6_i64)).wrapping_add(0_i64));
            v16 = (((v43.wrapping_add(13_i64)).wrapping_add(0_i64)) as i8);
            let _ = sub_ef0763(&[0_i64, (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
            v17 = ((v35 as i64).wrapping_add(1_i64));
            v18 = v36;
            let _ = sub_efcb4f(&[0_i64, ({ let _ = (0_i64, [((v35 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
            let _ = sub_f14955(&[0_i64]);
            if ((v16 as i64) != 0_i64) {
                let _ = sub_ef0763(&[0_i64, 0_i64, 0_i64]);
                let _ = (((v34.wrapping_add(2_i64)).wrapping_add(5_i64)), v36);
                let _ = ((v34.wrapping_add(5_i64)), (v35 as i64));
                let _ = ((v41.wrapping_add(12_i64)), v28);
                let _ = ((v41.wrapping_add(16_i64)), 0_i64);
                v19 = (a2.wrapping_add(117_i64));
                let _ = ((a2.wrapping_add(117_i64)), (v19.wrapping_add(1_i64)));
                v20 = sub_cd27c1(&[0_i64, 0_i64]);
                let _ = qmemcpy(&[v20, v41, 40_i64]);
                v21 = sub_ee5a44(&[(0_i64.wrapping_add(111_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_cea3ff(&[0_i64]);
                let _ = ((v42.wrapping_add(120_i64)), v19);
                let _ = (v42, 2308_i64);
                let _ = ((v42.wrapping_add(2_i64)), 0_i64);
                let _ = qmemcpy(&[(v42.wrapping_add(3_i64)), v34, 29_i64]);
                let _ = ((v42.wrapping_add(128_i64)), 1_i64);
                let _ = sub_ee8961(&[(0_i64.wrapping_add(101_i64))]);
            } else {
                let _ = (v42, a2);
                let _ = ((v42.wrapping_add(8_i64)), (v35 as i64));
                let _ = ((v42.wrapping_add(24_i64)), v36);
                let _ = sub_f17715(&[0_i64, 0_i64, 0_i64]);
            }
            v4 = ptr;
            let _ = sub_f14955(&[0_i64]);
            let _ = sub_a59270(&[]);
            let _ = sub_cd5624(&[0_i64]);
            v29 = (v33 as i64);
            let _ = (v42, (v33 as i64));
            let _ = sub_a50180(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd564e(&[0_i64]);
            v24 = sub_eeebd7(&[0_i64]);
            let _ = qmemcpy(&[(v41.wrapping_add(3_i64)), v34, 24_i64]);
            v25 = (a2.wrapping_add(117_i64));
            let _ = ((a2.wrapping_add(117_i64)), (v25.wrapping_add(1_i64)));
            v26 = sub_cd27c1(&[0_i64, 0_i64]);
            let _ = (v26, v24);
            let _ = ((v26.wrapping_add(1_i64)), 0_i64);
            v27 = sub_ee5a44(&[(0_i64.wrapping_add(111_i64)), 0_i64, 0_i64, 0_i64]);
            let _ = sub_cea3ff(&[0_i64]);
            let _ = ((v42.wrapping_add(120_i64)), v25);
            let _ = (v42, 264_i64);
            let _ = ((v42.wrapping_add(2_i64)), _mm_loadu_si128(&[v41]));
            let _ = ((v42.wrapping_add(16_i64)), (v41.wrapping_add(7_i64)));
            let _ = ((v42.wrapping_add(32_i64)), -1_i64);
            let _ = ((v42.wrapping_add(56_i64)), -1_i64);
            let _ = ((v42.wrapping_add(80_i64)), -1_i64);
            let _ = ((v42.wrapping_add(104_i64)), 256_i64);
            let _ = ((v42.wrapping_add(128_i64)), 1_i64);
            let _ = sub_ee8961(&[(0_i64.wrapping_add(101_i64))]);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            let _ = sub_eeebf2(&[0_i64]);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            let _ = sub_ce6e37(&[0_i64]);
        }
        let _ = sub_ebaa55(&[0_i64]);
        let _ = sub_3f795d(&[((0_i64.wrapping_add(5_i64)).wrapping_add(0_i64)), ((0_i64.wrapping_add(5_i64)).wrapping_add(1_i64))]);
        let _ = free(&[0_i64]);
    } else {
        let _ = sub_cfd355(&[0_i64]);
        let _ = sub_d31b32(&[a1]);
    }
}

// evidence=ida-playable | addr=0xf15baa | size=1630B | source=crates/kr-services/src/shop.rs:910
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f15baa(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut ptr: i64 = 0_i64;
    let mut v10: i128 = 0_i128;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i128 = 0_i128;
    let mut v16: i128 = 0_i128;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i8 = 0_i8;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i128 = 0_i128;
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
    let mut v37: i128 = 0_i128;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v40: i128 = 0_i128;
    let mut v41: i64 = 0_i64;
    let mut v42: i128 = 0_i128;
    let mut v43: i64 = 0_i64;
    let mut v44: i64 = 0_i64;
    let mut v45: i128 = 0_i128;
    let mut v46: i128 = 0_i128;
    let mut v47: i128 = 0_i128;
    let mut v48: i64 = 0_i64;
    let mut v49: i64 = 0_i64;
    let mut v50: i64 = 0_i64;
    let mut v51: i64 = 0_i64;
    let mut v7: i128 = 0_i128;
    let mut v8: i128 = 0_i128;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15bb968 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a50180 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a59270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd5624 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd564e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ebaa55 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ed045e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b51 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee8961 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eeeb9d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eeebd7 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eeebf2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef0763 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efcb4f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f14924 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f14955 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f16208 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f162c2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f165ed = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f1663d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f17715 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v4 = a3;
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = 0_i64; 0_i64 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v51]), 0_i64])]) == 65535_i64) {
        let _ = qmemcpy(&[v50, a1, 0_i64]);
        v7 = ((v4.wrapping_add(1_i64)) as i128);
        v8 = ((v4.wrapping_add(2_i64)) as i128);
        v45 = (v4 as i128);
        v47 = ((v8 as i64) as i128);
        v46 = ((v7 as i64) as i128);
        v44 = a2;
        if ((v45 as i64) == -1_i64) {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((v49.wrapping_add(1_i64)), (v4.wrapping_add(24_i64)));
            let _ = ((v49.wrapping_add(0_i64)), _mm_loadu_si128(&[(v4.wrapping_add(8_i64))]));
            let _ = sub_f14955(&[0_i64]);
            v27 = 13_i64;
            if (((v49.wrapping_add(0_i64)).wrapping_add(0_i64)) != 3_i64) {
                v27 = ((v49.wrapping_add(1_i64)).wrapping_add(1_i64));
            }
            v28 = 0_i64;
            if (((v49.wrapping_add(0_i64)).wrapping_add(0_i64)) != 3_i64) {
                v28 = ((v49.wrapping_add(1_i64)).wrapping_add(0_i64));
            }
            if (sub_15bb968(&[0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) {
                let _ = sub_f16208(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
                let _ = ({ let _ = (0_i64.wrapping_add(702_i64)); 0_i64 });
                let _ = sub_f162c2(&[0_i64]);
            } else {
                if (0_i64 != 0_i64) {
                    let _ = ((v48.wrapping_add(0_i64)), v49);
                    let _ = ((v48.wrapping_add(1_i64)), 0_i64);
                    let _ = (((v51.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
                    let _ = (((v51.wrapping_add(0_i64)).wrapping_add(1_i64)), 17_i64);
                    let _ = (((v51.wrapping_add(1_i64)).wrapping_add(0_i64)), 0_i64);
                    let _ = (((v51.wrapping_add(1_i64)).wrapping_add(1_i64)), 17_i64);
                    let _ = (((v51.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
                    let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                }
            }
            let _ = (((v51.wrapping_add(0_i64)).wrapping_add(0_i64)), a2);
            let _ = (((v51.wrapping_add(0_i64)).wrapping_add(1_i64)), -1_i64);
            let _ = sub_f165ed(&[(0_i64.wrapping_add(13_i64)), (0_i64.wrapping_add(14_i64)), 0_i64, ((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64))]);
            let _ = sub_cd545e(&[0_i64]);
        } else {
            v9 = (v4 as i128);
            v10 = ((v4.wrapping_add(1_i64)) as i128);
            let _ = ((v48.wrapping_add(4_i64)), (v4.wrapping_add(2_i64)));
            let _ = ((v48.wrapping_add(2_i64)), (v10 as i64));
            let _ = (v48, (v9 as i64));
            v11 = (a2.wrapping_add(702_i64));
            v12 = (a2.wrapping_add(703_i64));
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = (0_i64.wrapping_add(4_i64)); (0_i64.wrapping_add(5_i64)) }) }) });
            ptr = v4;
            if ((((v49.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) || ({ let _ = qmemcpy(&[v51, v49, 136_i64]); ({ let _ = ({ v13 = ((v49.wrapping_add(1_i64)).wrapping_add(1_i64)); (v13 as i64) }); ({ let _ = ({ let _ = v41; (v49.wrapping_add(2_i64)) }); ({ let _ = sub_3f795d(&[((0_i64.wrapping_add(0_i64)).wrapping_add(0_i64)), ((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64))]); ({ let _ = sub_3f795d(&[((0_i64.wrapping_add(3_i64)).wrapping_add(0_i64)), ((0_i64.wrapping_add(3_i64)).wrapping_add(1_i64))]); ({ let _ = sub_3f795d(&[((0_i64.wrapping_add(4_i64)).wrapping_add(1_i64)), ((0_i64.wrapping_add(5_i64)).wrapping_add(0_i64))]); ({ let _ = sub_cd6a26(&[(0_i64.wrapping_add(6_i64))]); (v13 == -1_i64) }) }) }) }) }) }) })) {
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
            } else {
                v39 = v13;
                v40 = (v41 as i128);
            }
            let _ = sub_f14924(&[0_i64, 0_i64]);
            v37 = ((v50.wrapping_add(13_i64)) as i128);
            v14 = sub_ea9107(&[0_i64, 0_i64]);
            v15 = ((v51.wrapping_add(1_i64)) as i128);
            v16 = ((v51.wrapping_add(2_i64)) as i128);
            let _ = (v14, (v51.wrapping_add(0_i64)));
            let _ = ((v14.wrapping_add(16_i64)), (v15 as i64));
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = ((v14.wrapping_add(32_i64)), (v16 as i64));
            let _ = ((v14.wrapping_add(48_i64)), (v37 as i64));
            v38 = sub_eeeb9d(&[0_i64, 0_i64, 0_i64]);
            v34 = sub_eeebd7(&[0_i64]);
            v17 = (v50.wrapping_add(11_i64));
            v18 = (v50.wrapping_add(12_i64));
            v19 = ((v50.wrapping_add(15_i64)) as i8);
            let _ = sub_ef0763(&[0_i64, ({ let _ = (0_i64, [((v45 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64]);
            v20 = ((v42 as i64).wrapping_add(1_i64));
            v21 = v43;
            let _ = sub_efcb4f(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64, 0_i64]);
            let _ = sub_f14955(&[0_i64]);
            if ((v19 as i64) != 0_i64) {
                let _ = sub_ef0763(&[0_i64, 0_i64, 0_i64]);
                let _ = (((v41.wrapping_add(2_i64)).wrapping_add(5_i64)), v43);
                let _ = ((v41.wrapping_add(5_i64)), (v42 as i64));
                let _ = (((v49.wrapping_add(1_i64)).wrapping_add(1_i64)), v34);
                let _ = (((v49.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
                v22 = (a2.wrapping_add(117_i64));
                let _ = ((a2.wrapping_add(117_i64)), (v22.wrapping_add(1_i64)));
                v23 = sub_ea9107(&[0_i64, 0_i64]);
                v24 = ((v49.wrapping_add(1_i64)) as i128);
                let _ = (v23, (v49.wrapping_add(0_i64)));
                let _ = ((v23.wrapping_add(16_i64)), (v24 as i64));
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v23.wrapping_add(32_i64)), ((v49.wrapping_add(2_i64)).wrapping_add(0_i64)));
                v25 = sub_ee5a44(&[(0_i64.wrapping_add(111_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_ee5b51(&[0_i64, 0_i64]);
                let _ = (((v51.wrapping_add(7_i64)).wrapping_add(1_i64)), v22);
                let _ = (((v51.wrapping_add(0_i64)).wrapping_add(0_i64)), 2308_i64);
                let _ = (((v51.wrapping_add(0_i64)).wrapping_add(2_i64)), 0_i64);
                let _ = qmemcpy(&[((v51.wrapping_add(0_i64)).wrapping_add(3_i64)), v41, 29_i64]);
                let _ = (((v51.wrapping_add(8_i64)).wrapping_add(0_i64)), 1_i64);
                let _ = sub_ee8961(&[(0_i64.wrapping_add(101_i64))]);
            } else {
                let _ = (((v51.wrapping_add(0_i64)).wrapping_add(0_i64)), a2);
                let _ = ((v51.wrapping_add(8_i64)), (v42 as i64));
                let _ = (((v51.wrapping_add(1_i64)).wrapping_add(1_i64)), v43);
                let _ = sub_f17715(&[0_i64, 0_i64, 0_i64]);
            }
            v4 = ptr;
            let _ = sub_f14955(&[0_i64]);
            let _ = sub_a59270(&[]);
            let _ = sub_cd5624(&[0_i64]);
            v35 = ((v40 as i64).wrapping_add(0_i64));
            let _ = ((v51.wrapping_add(0_i64)), (v40 as i64));
            let _ = sub_a50180(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd564e(&[0_i64]);
            v29 = sub_eeebd7(&[0_i64]);
            let _ = qmemcpy(&[((v49.wrapping_add(0_i64)).wrapping_add(3_i64)), v41, 24_i64]);
            v30 = (a2.wrapping_add(117_i64));
            let _ = ((a2.wrapping_add(117_i64)), (v30.wrapping_add(1_i64)));
            v31 = sub_ea9107(&[0_i64, 0_i64]);
            let _ = (v31, v29);
            let _ = ((v31.wrapping_add(1_i64)), 0_i64);
            v32 = sub_ee5a44(&[(0_i64.wrapping_add(111_i64)), 0_i64, 0_i64, 0_i64]);
            let _ = sub_ee5b51(&[0_i64, 0_i64]);
            let _ = (((v51.wrapping_add(7_i64)).wrapping_add(1_i64)), v30);
            let _ = (((v51.wrapping_add(0_i64)).wrapping_add(0_i64)), 264_i64);
            let _ = ((v51.wrapping_add(2_i64)), _mm_loadu_si128(&[v49]));
            let _ = ((v51.wrapping_add(1_i64)), (v49.wrapping_add(14_i64)));
            let _ = (((v51.wrapping_add(2_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = (((v51.wrapping_add(3_i64)).wrapping_add(1_i64)), -1_i64);
            let _ = (((v51.wrapping_add(5_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = (((v51.wrapping_add(6_i64)).wrapping_add(4_i64)), 256_i64);
            let _ = (((v51.wrapping_add(8_i64)).wrapping_add(0_i64)), 1_i64);
            let _ = sub_ee8961(&[(0_i64.wrapping_add(101_i64))]);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            let _ = sub_eeebf2(&[0_i64]);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            let _ = sub_ed045e(&[0_i64]);
        }
        let _ = sub_ebaa55(&[0_i64]);
        let _ = sub_3f795d(&[(0_i64.wrapping_add(10_i64)), (0_i64.wrapping_add(11_i64))]);
        let _ = free(&[0_i64]);
    } else {
        let _ = sub_cfd355(&[0_i64]);
        let _ = sub_f1663d(&[a1]);
    }
}

// evidence=ida-playable | addr=0xf16c20 | size=1575B | source=crates/kr-services/src/shop.rs:910
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f16c20(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut ptr: i64 = 0_i64;
    let mut v10: i128 = 0_i128;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i8 = 0_i8;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i128 = 0_i128;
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
    let mut v37: i128 = 0_i128;
    let mut v38: i64 = 0_i64;
    let mut v39: i128 = 0_i128;
    let mut v4: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i128 = 0_i128;
    let mut v43: i128 = 0_i128;
    let mut v44: i128 = 0_i128;
    let mut v45: i64 = 0_i64;
    let mut v46: i64 = 0_i64;
    let mut v47: i64 = 0_i64;
    let mut v48: i64 = 0_i64;
    let mut v7: i128 = 0_i128;
    let mut v8: i128 = 0_i128;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15bb968 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a50180 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a59270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd5624 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd564e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ebaa55 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ed045e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b51 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee8961 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eeeb9d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eeebd7 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eeebf2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef0763 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efcb4f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f1453b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f14924 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f14955 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f16208 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f162c2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f17247 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f17715 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v4 = a3;
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = 0_i64; 0_i64 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v47]), 0_i64])]) == 65535_i64) {
        let _ = qmemcpy(&[v48, a1, 112_i64]);
        v7 = ((v4.wrapping_add(1_i64)) as i128);
        v8 = ((v4.wrapping_add(2_i64)) as i128);
        v42 = (v4 as i128);
        v44 = ((v8 as i64) as i128);
        v43 = ((v7 as i64) as i128);
        v41 = a2;
        if ((v42 as i64) == -1_i64) {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((v46.wrapping_add(1_i64)), (v4.wrapping_add(24_i64)));
            let _ = ((v46.wrapping_add(0_i64)), _mm_loadu_si128(&[(v4.wrapping_add(8_i64))]));
            let _ = sub_f14955(&[0_i64]);
            v25 = 13_i64;
            if (((v46.wrapping_add(0_i64)).wrapping_add(0_i64)) != 3_i64) {
                v25 = ((v46.wrapping_add(1_i64)).wrapping_add(1_i64));
            }
            v26 = 0_i64;
            if (((v46.wrapping_add(0_i64)).wrapping_add(0_i64)) != 3_i64) {
                v26 = ((v46.wrapping_add(1_i64)).wrapping_add(0_i64));
            }
            if (sub_15bb968(&[0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) {
                let _ = sub_f16208(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
                let _ = ({ let _ = (0_i64.wrapping_add(702_i64)); 0_i64 });
                let _ = sub_f162c2(&[0_i64]);
            } else {
                if (0_i64 != 0_i64) {
                    let _ = ((v45.wrapping_add(0_i64)), v46);
                    let _ = ((v45.wrapping_add(1_i64)), 0_i64);
                    let _ = (v47, 0_i64);
                    let _ = ((v47.wrapping_add(8_i64)), 17_i64);
                    let _ = ((v47.wrapping_add(16_i64)), 0_i64);
                    let _ = ((v47.wrapping_add(24_i64)), 17_i64);
                    let _ = ((v47.wrapping_add(32_i64)), 0_i64);
                    let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                }
            }
            let _ = (v47, a2);
            let _ = ((v47.wrapping_add(8_i64)), -1_i64);
            let _ = sub_f1453b(&[(0_i64.wrapping_add(8_i64))]);
            let _ = sub_cd545e(&[0_i64]);
        } else {
            v9 = (v4 as i128);
            v10 = ((v4.wrapping_add(1_i64)) as i128);
            let _ = ((v45.wrapping_add(4_i64)), (v4.wrapping_add(2_i64)));
            let _ = ((v45.wrapping_add(2_i64)), (v10 as i64));
            let _ = (v45, (v9 as i64));
            v11 = (a2.wrapping_add(702_i64));
            v12 = (a2.wrapping_add(703_i64));
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = (0_i64.wrapping_add(4_i64)); (0_i64.wrapping_add(5_i64)) }) }) });
            ptr = v4;
            if ((((v46.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) || ({ let _ = qmemcpy(&[v47, v46, 0_i64]); ({ let _ = ({ v13 = ((v46.wrapping_add(1_i64)).wrapping_add(1_i64)); (v13 as i64) }); ({ let _ = ({ let _ = v38; (v46.wrapping_add(2_i64)) }); ({ let _ = sub_3f795d(&[0_i64, (0_i64.wrapping_add(8_i64))]); ({ let _ = sub_3f795d(&[(0_i64.wrapping_add(48_i64)), (0_i64.wrapping_add(56_i64))]); ({ let _ = sub_3f795d(&[(0_i64.wrapping_add(72_i64)), (0_i64.wrapping_add(80_i64))]); ({ let _ = sub_cd6a26(&[(0_i64.wrapping_add(96_i64))]); (v13 == -1_i64) }) }) }) }) }) }) })) {
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
            } else {
                v36 = v13;
                v37 = (v38 as i128);
            }
            let _ = sub_f14924(&[0_i64, 0_i64]);
            v14 = sub_ea9107(&[0_i64, 0_i64]);
            let _ = qmemcpy(&[v14, v47, 48_i64]);
            v35 = sub_eeeb9d(&[0_i64, 0_i64, 0_i64]);
            v32 = sub_eeebd7(&[0_i64]);
            v15 = (v48.wrapping_add(11_i64));
            v16 = (v48.wrapping_add(12_i64));
            v17 = ((v48.wrapping_add(13_i64)) as i8);
            let _ = sub_ef0763(&[0_i64, ({ let _ = (0_i64, [((v42 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64]);
            v18 = ((v39 as i64).wrapping_add(1_i64));
            v19 = v40;
            let _ = sub_efcb4f(&[0_i64, ({ let _ = (0_i64, [((v39 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
            let _ = sub_f14955(&[0_i64]);
            if ((v17 as i64) != 0_i64) {
                let _ = sub_ef0763(&[0_i64, 0_i64, 0_i64]);
                let _ = (((v38.wrapping_add(2_i64)).wrapping_add(5_i64)), v40);
                let _ = ((v38.wrapping_add(5_i64)), (v39 as i64));
                let _ = (((v46.wrapping_add(1_i64)).wrapping_add(1_i64)), v32);
                let _ = (((v46.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
                v20 = (a2.wrapping_add(117_i64));
                let _ = ((a2.wrapping_add(117_i64)), (v20.wrapping_add(1_i64)));
                v21 = sub_ea9107(&[0_i64, 0_i64]);
                v22 = ((v46.wrapping_add(1_i64)) as i128);
                let _ = (v21, (v46.wrapping_add(0_i64)));
                let _ = ((v21.wrapping_add(16_i64)), (v22 as i64));
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v21.wrapping_add(32_i64)), ((v46.wrapping_add(2_i64)).wrapping_add(0_i64)));
                v23 = sub_ee5a44(&[(0_i64.wrapping_add(111_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_ee5b51(&[0_i64, 0_i64]);
                let _ = ((v47.wrapping_add(120_i64)), v20);
                let _ = (v47, 2308_i64);
                let _ = ((v47.wrapping_add(2_i64)), 0_i64);
                let _ = qmemcpy(&[(v47.wrapping_add(3_i64)), v38, 29_i64]);
                let _ = ((v47.wrapping_add(128_i64)), 1_i64);
                let _ = sub_ee8961(&[(0_i64.wrapping_add(101_i64))]);
            } else {
                let _ = (v47, a2);
                let _ = ((v47.wrapping_add(8_i64)), (v39 as i64));
                let _ = ((v47.wrapping_add(24_i64)), v40);
                let _ = sub_f17715(&[0_i64, 0_i64, 0_i64]);
            }
            v4 = ptr;
            let _ = sub_f14955(&[0_i64]);
            let _ = sub_a59270(&[]);
            let _ = sub_cd5624(&[0_i64]);
            v33 = (v37 as i64);
            let _ = (v47, (v37 as i64));
            let _ = sub_a50180(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd564e(&[0_i64]);
            v27 = sub_eeebd7(&[0_i64]);
            let _ = qmemcpy(&[((v46.wrapping_add(0_i64)).wrapping_add(3_i64)), v38, 24_i64]);
            v28 = (a2.wrapping_add(117_i64));
            let _ = ((a2.wrapping_add(117_i64)), (v28.wrapping_add(1_i64)));
            v29 = sub_ea9107(&[0_i64, 0_i64]);
            let _ = (v29, v27);
            let _ = ((v29.wrapping_add(1_i64)), 0_i64);
            v30 = sub_ee5a44(&[(0_i64.wrapping_add(111_i64)), 0_i64, 0_i64, 0_i64]);
            let _ = sub_ee5b51(&[0_i64, 0_i64]);
            let _ = ((v47.wrapping_add(120_i64)), v28);
            let _ = (v47, 264_i64);
            let _ = ((v47.wrapping_add(2_i64)), _mm_loadu_si128(&[v46]));
            let _ = ((v47.wrapping_add(16_i64)), (v46.wrapping_add(14_i64)));
            let _ = ((v47.wrapping_add(32_i64)), -1_i64);
            let _ = ((v47.wrapping_add(56_i64)), -1_i64);
            let _ = ((v47.wrapping_add(80_i64)), -1_i64);
            let _ = ((v47.wrapping_add(104_i64)), 256_i64);
            let _ = ((v47.wrapping_add(128_i64)), 1_i64);
            let _ = sub_ee8961(&[(0_i64.wrapping_add(101_i64))]);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            let _ = sub_eeebf2(&[0_i64]);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            let _ = sub_ed045e(&[0_i64]);
        }
        let _ = sub_ebaa55(&[0_i64]);
        let _ = sub_3f795d(&[(0_i64.wrapping_add(10_i64)), (0_i64.wrapping_add(11_i64))]);
        let _ = free(&[0_i64]);
    } else {
        let _ = sub_cfd355(&[0_i64]);
        let _ = sub_f17247(&[a1]);
    }
}

// evidence=ida-playable | addr=0xf1cecd | size=421B | source=crates/kr-services/src/shop.rs:1053
// attributed_module=kr_services::shop | attr_crate=kr-services | attr_source=crates/kr-services/src/shop.rs:1053 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f1cecd(mut a1: i64, mut a2: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i8 = 0_i8;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: bool = false;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i32 = 0_i32;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_cd54ad = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cecc96 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5215 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0a2b7 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d817e1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edc917 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eec79e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v3 = a2;
    v4 = (a2.wrapping_add(1_i64));
    v25 = (a2.wrapping_add(2_i64));
    v24 = (a2.wrapping_add(3_i64));
    v23 = (a2.wrapping_add(4_i64));
    v22 = (a2.wrapping_add(5_i64));
    v5 = (v26 as i64);
    while (v3 != v4) {
        v6 = v3;
        v3 = (v3 as i64).wrapping_add(576_i64);
        let _ = (a2, v3);
        if ((v6.wrapping_add(224_i64)) == 1_i64) {
            v7 = v5;
            v8 = (v6.wrapping_add(216_i64));
            let _ = sub_d0a2b7(&[0_i64, 0_i64, 0_i64]);
            v9 = (v8.wrapping_add(72_i64));
            v10 = (v8.wrapping_add(80_i64));
            v5 = v7;
            if (sub_cf5215(&[0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) {
                v11 = (v6.wrapping_add(216_i64));
                let _ = sub_d0a2b7(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v6.wrapping_add(224_i64))]); 0_i64 }), 0_i64]);
                v12 = (v11.wrapping_add(112_i64));
                v5 = v7;
                v13 = sub_cd54ad(&[0_i64]);
                if (sub_cecc96(&[0_i64, 0_i64, (0_i64.wrapping_add((0_i64.wrapping_add(v25)))), (0_i64.wrapping_add(v25))]) != 0_i64) {
                    v15 = 0_i64;
                    if (v23 != 255_i64) {
                        v15 = v23;
                    }
                    let _ = sub_eec79e(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                    if ((v26 as i64) != 2_i64) {
                        v16 = (sub_cf5215(&[0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(1_i64))]) as i8);
                        let _ = sub_edc917(&[0_i64]);
                        v19 = ((if ((v16 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                        v5 = v7;
                        if (!((v19 as i64) != 0_i64)) {
                            return sub_d817e1(&[a1, 0_i64, 0_i64, 0_i64]);
                        }
                    }
                }
            }
        }
    }
    let _ = (a1, 2_i64);
    return a1;
    0_i64
}

// evidence=ida-playable | addr=0xf084ca | size=113B | source=crates/kr-services/src/shop.rs:1072
// attributed_module=kr_services::shop | attr_crate=kr-services | attr_source=crates/kr-services/src/shop.rs:1072 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f084ca(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) -> bool {
    let mut v10: f64 = 0.0_f64;
    let mut v7: i64 = 0_i64;
    let mut v8: f64 = 0.0_f64;
    #[allow(non_snake_case)] let sub_d0a2b7 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = sub_d0a2b7(&[a1, a2, 0_i64]);
    v7 = 9221120237041090560_i64;
    if (a1 != 0_i64) {
        v7 = (a1.wrapping_add(8_i64));
    }
    v10 = (v7 as f64);
    let _ = sub_d0a2b7(&[0_i64, 0_i64, 0_i64]);
    if (a3 != 0_i64) {
        v8 = ((a3.wrapping_add(8_i64)) as f64);
    } else {
        v8 = (0_i64 as f64);
    }
    return ((if ((v8 as i64) > (v10 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
    false
}

// evidence=ida-playable | addr=0xf18940 | size=256B | source=crates/kr-services/src/shop.rs:1092
// attributed_module=kr_services::shop | attr_crate=kr-services | attr_source=crates/kr-services/src/shop.rs:1092 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f18940(mut a1: i64, mut a2: i64, mut a3: i64) -> f64 {
    let mut v10: f64 = 0.0_f64;
    let mut v12: f64 = 0.0_f64;
    let mut v13: f64 = 0.0_f64;
    let mut v14: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0a2b7 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eed421 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v6 = 1_i64;
    if (((a3.wrapping_add(25_i64)) == 0_i64) || ({ let _ = sub_cd7810(&[0_i64, ((0_i64.wrapping_add(24_i64)).wrapping_add(88_i64))]); ({ let _ = ({ v7 = (v14.wrapping_add(0_i64)); (v7 as i64) }); ((v14.wrapping_add(0_i64)) == -1_i64) }) })) {
        v7 = 0_i64;
        v8 = 0_i64;
    } else {
        v6 = (v14.wrapping_add(1_i64));
        v8 = (v14.wrapping_add(2_i64));
    }
    let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) });
    v12 = (0_i64 as f64);
    if ((v14.wrapping_add(0_i64)) != -1_i64) {
        v12 = ((v14.wrapping_add(16_i64)) as f64);
        let _ = sub_eed421(&[0_i64]);
    }
    v9 = (a3.wrapping_add(27_i64));
    let _ = sub_d0a2b7(&[0_i64, (0_i64.wrapping_add(28_i64)), 0_i64]);
    if (v9 != 0_i64) {
        v10 = ((v9.wrapping_add(8_i64)) as f64);
    } else {
        v10 = (0_i64 as f64);
    }
    v13 = (({ let _d = (v12 as i64); if _d == 0 { 0_i64 } else { (v10 as i64).wrapping_div(_d) } }) as f64);
    let _ = sub_3f795d(&[0_i64, 0_i64]);
    return ((v13 as i64) as f64);
    0.0_f64
}

// evidence=ida-playable | addr=0xf18a40 | size=972B | source=crates/kr-services/src/shop.rs:1109
// attributed_module=kr_services::shop | attr_crate=kr-services | attr_source=crates/kr-services/src/shop.rs:1109 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f18a40(mut a1: i64, mut a2: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v17: f64 = 0.0_f64;
    let mut v18: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: f64 = 0.0_f64;
    let mut v23: f64 = 0.0_f64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i128 = 0_i128;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: u128 = 0_u128;
    #[allow(non_snake_case)] let __PAIR128__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a376e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6ee70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0a2b7 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_da710d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eacd58 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edc917 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eec79e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eed421 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f18940 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f18e0c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f18e27 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
                let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
                v2 = a2;
                v3 = a2;
                v4 = (a2.wrapping_add(8_i64));
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                v5 = (a2.wrapping_add(24_i64));
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                v6 = (a2.wrapping_add(32_i64));
                v26 = (a2.wrapping_add(40_i64));
                v25 = (a2.wrapping_add(48_i64));
                v7 = (a2.wrapping_add(16_i64));
                v24 = (a2.wrapping_add(56_i64));
                v30 = v5;
                v28 = v4;
                v27 = v6;
                _pc = 1;
            }
            1 => {
                _pc = if true { 2 } else { 20 };
            }
            2 => {
                _pc = if (v3 == v4) { 3 } else { 5 };
            }
            3 => {
                v15 = -1_i64;
                result = a1;
                _pc = 23;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                v31 = (v3.wrapping_add(72_i64));
                let _ = (v2, (v3.wrapping_add(72_i64)));
                v20 = v7;
                v32 = v7;
                v8 = 0_i64;
                _pc = if (v6 != 255_i64) { 6 } else { 7 };
            }
            6 => {
                v8 = v6;
                _pc = 7;
            }
            7 => {
                let _ = sub_eec79e(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = if ((v38.wrapping_add(0_i64)) != 2_i64) { 8 } else { 19 };
            }
            8 => {
                let _ = qmemcpy(&[v41, v38, 0_i64]);
                let _ = sub_cd7810(&[0_i64, (0_i64.wrapping_add(11_i64))]);
                v9 = (v38 as u128);
                _pc = if ((v38.wrapping_add(0_i64)) == -1_i64) { 9 } else { 10 };
            }
            9 => {
                v9 = (__PAIR128__(&[1_i64, 0_i64]) as u128);
                _pc = 10;
            }
            10 => {
                v10 = (v38.wrapping_add(2_i64));
                _pc = if ((v38.wrapping_add(0_i64)) == -1_i64) { 11 } else { 12 };
            }
            11 => {
                v10 = 0_i64;
                _pc = 12;
            }
            12 => {
                let _ = ({ let _ = 0_i64; ({ let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v5.wrapping_add(5616_i64))]); 0_i64 }); ({ let _ = ({ let _ = (0_i64, [((v9 as i64).wrapping_add(1_i64))]); 0_i64 }); 0_i64 }) }) });
                _pc = if ((v42.wrapping_add(0_i64)) == -1_i64) { 13 } else { 14 };
            }
            13 => {
                let _ = sub_f18e27(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 15;
            }
            14 => {
                let _ = sub_f18e0c(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_eed421(&[0_i64]);
                _pc = 15;
            }
            15 => {
                v33 = v32;
                let _ = (0_i64, 0_i64);
                let _ = sub_eacd58(&[0_i64, 0_i64]);
                v11 = (v38.wrapping_add(1_i64));
                let _ = sub_a376e0(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64]);
                let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), 0_i64]);
                v23 = (sub_f18940(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64]) as f64);
                v22 = (v25 as f64);
                let _ = sub_30da80(&[0_i64, (0_i64.wrapping_add(21_i64)), (0_i64.wrapping_add(22_i64))]);
                let _ = sub_30da80(&[(0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64)), (0_i64.wrapping_add(4_i64))]);
                v12 = (v3.wrapping_add(27_i64));
                let _ = sub_d0a2b7(&[0_i64, (0_i64.wrapping_add(28_i64)), 0_i64]);
                v13 = v12;
                v21 = (v12.wrapping_add(1_i64));
                let _ = sub_a6ee70(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v24.wrapping_add(8_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v24.wrapping_add(16_i64))]); 0_i64 })]);
                let _ = (0_i64, 0_i64);
                let _ = sub_a6ee70(&[(0_i64.wrapping_add(3_i64)), 0_i64, 0_i64]);
                let _ = ((v40.wrapping_add(7_i64)), v37);
                let _ = ((v40.wrapping_add(5_i64)), (v36 as i64));
                let _ = qmemcpy(&[(v40.wrapping_add(8_i64)), v38, 48_i64]);
                v15 = v39;
                let _ = sub_3f795d(&[0_i64, 0_i64]);
                let _ = sub_3f795d(&[0_i64, ({ let _ = (0_i64, [((v9 as i64).wrapping_add(1_i64))]); 0_i64 })]);
                let _ = sub_edc917(&[0_i64]);
                v2 = a2;
                v4 = v28;
                v6 = v27;
                _pc = if (v15 != -1_i64) { 16 } else { 18 };
            }
            16 => {
                _pc = 20;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                v7 = (v20.wrapping_add(1_i64));
                let _ = ((v2.wrapping_add(2_i64)), (v20.wrapping_add(1_i64)));
                v3 = v31;
                v5 = v30;
                _pc = 1;
            }
            20 => {
                v17 = (sub_da710d(&[(({ let _ = (0_i64, [(({ let _d = (v22 as i64); if _d == 0 { 0_i64 } else { (v23 as i64).wrapping_div(_d) } }).wrapping_add(((-1.0_f64).to_bits() as i64)))]); 0_i64 }).wrapping_mul(((100.0_f64).to_bits() as i64)))]) as f64);
                v18 = v21;
                _pc = if (v13 == 0_i64) { 21 } else { 22 };
            }
            21 => {
                v18 = 0_i64;
                _pc = 22;
            }
            22 => {
                result = a1;
                let _ = qmemcpy(&[(a1.wrapping_add(8_i64)), v40, 112_i64]);
                let _ = ((a1.wrapping_add(120_i64)), v18);
                let _ = ((a1.wrapping_add(128_i64)), (v17 as i64));
                let _ = ((a2.wrapping_add(16_i64)), (v20.wrapping_add(1_i64)));
                _pc = 23;
            }
            23 => {
                let _ = (result, v15);
                return result;
            }
            24 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xf252ad | size=439B | source=crates/kr-services/src/shop.rs:1201
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f252ad(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: bool = false;
    let mut v15: i128 = 0_i128;
    let mut v16: i128 = 0_i128;
    let mut v17: i64 = 0_i64;
    let mut v18: i128 = 0_i128;
    let mut v19: i128 = 0_i128;
    let mut v21: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ced1b5 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9a73 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee675e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee893f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // core::panic::Location *v20;
    v6 = a1;
    v7 = (a1.wrapping_add(1_i64));
    let _ = ((v17.wrapping_add(0_i64)), a1);
    let _ = ((v17.wrapping_add(1_i64)), v7);
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = 0_i64; 0_i64 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[(v18 as i64)]), 0_i64])]) == 65535_i64) {
        v8 = (a3.wrapping_add(8_i64));
        if ((a3 & 1_i64) != 0_i64) {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            v16 = ((a3.wrapping_add(24_i64)) as i128);
            v15 = (_mm_loadu_si128(&[v8]) as i128);
            if (0_i64 > 1_i64) {
                let _ = ((v21.wrapping_add(0_i64)), (v15 as i64));
                let _ = ((v21.wrapping_add(1_i64)), 0_i64);
                let _ = (((v18 as i64).wrapping_add(0_i64)), 0_i64);
                let _ = (((v18 as i64).wrapping_add(1_i64)), 17_i64);
                let _ = ((v19 as i64), 0_i64);
                let _ = (((v19 as i64).wrapping_add(1_i64)), 17_i64);
                let _ = (0_i64, 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
            }
            let _ = sub_cd545e(&[0_i64]);
        } else {
            v9 = (v8 as i128);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            v19 = ((a3.wrapping_add(24_i64)) as i128);
            v18 = ((v9 as i64) as i128);
            v10 = sub_177ccd0(&[0_i64, 0_i64]);
            if ((v10 != 0_i64) && (({ v11 = sub_ced1b5(&[0_i64]); (v11 as i64) }) != 0_i64)) {
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
            } else {
                let _ = (((v15 as i64).wrapping_add(0_i64)), -1_i64);
            }
            let _ = sub_ea9a73(&[(0_i64.wrapping_add(319_i64))]);
            let _ = (((a2.wrapping_add(320_i64)).wrapping_add(0_i64)), (v16 as i64));
            let _ = ((a2.wrapping_add(319_i64)), _mm_loadu_si128(&[(v15 as i64)]));
            v13 = sub_177ccd0(&[0_i64, 0_i64]);
            v14 = ((if ((v13 != 0_i64) && (v13 == 0_i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (((a2.wrapping_add(320_i64)).wrapping_add(8_i64)), (v14 as i64));
            let _ = sub_cd6a26(&[0_i64]);
        }
        let _ = sub_ee893f(&[0_i64, 0_i64, 0_i64]);
        let _ = free(&[0_i64]);
    } else {
        let _ = sub_cfd355(&[0_i64]);
        let _ = sub_ee675e(&[0_i64]);
    }
}

// evidence=ida-playable | addr=0xd2e917 | size=53B | source=crates/kr-services/src/shop.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d2e917(mut a1: i64) -> i64 {
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0032d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d00944 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2e4c5 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = sub_d2e4c5(&[]);
    let _ = sub_d00944(&[(a1.wrapping_add(72_i64))]);
    let _ = sub_3f795d(&[(a1.wrapping_add(95_i64)), (a1.wrapping_add(96_i64))]);
    return sub_d0032d(&[(a1.wrapping_add(98_i64))]);
    0_i64
}

// evidence=ida-playable | addr=0xd2e94c | size=66B | source=crates/kr-services/src/shop.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d2e94c(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut v3: i128 = 0_i128;
    let mut v4: i128 = 0_i128;
    let mut v6: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_d2e45f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v3 = ((a3.wrapping_add(16_i64)) as i128);
    // field: EntrypointRequest::payload_arg (u64 @ +32)
    v4 = ((a3.wrapping_add(32_i64)) as i128);
    let _ = (v6, a3);
    let _ = ((v6.wrapping_add(2_i64)), (v3 as i64));
    let _ = ((v6.wrapping_add(4_i64)), (v4 as i64));
    let _ = ((v6.wrapping_add(6_i64)), (a3.wrapping_add(48_i64)));
    return sub_d2e45f(&[a1, (a1.wrapping_add(1_i64)), v6]);
    0_i64
}

// evidence=ida-playable | addr=0xd2e98e | size=5B | source=crates/kr-services/src/shop.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_d2e98e(mut a1: i64) -> i64 {
    sub_d2ef4a(a1)
}

// evidence=ida-playable | addr=0xd2eedf | size=107B | source=crates/kr-services/src/shop.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d2eedf(mut a1: i64, mut a2: i64) -> i64 {
    let mut v2: u64 = 0_u64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_34d8c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v2 = (1_i64 as u64);
    if (a1 < 0_i64) {
        v2 = ((a1 ^ -9223372036854775808_i64) as u64);
    }
    if ((v2 as i64) != 0_i64) {
        if ((v2 as i64) == 1_i64) {
            v7 = a1;
            return sub_34d8c0(&[a2, 0_i64, 6_i64, v7, 0_i64]);
        }
        v4 = a2;
        v5 = (a2.wrapping_add(1_i64));
        v6 = 0_i64;
        v7 = 7_i64;
    } else {
        v4 = a2;
        v5 = (a2.wrapping_add(1_i64));
        v6 = 0_i64;
        v7 = 15_i64;
    }
    return ({ let _ = v4; ({ let _ = v6; v7 }) });
    0_i64
}

// evidence=ida-playable | addr=0xd2ef4a | size=26B | source=crates/kr-services/src/shop.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d2ef4a(mut a1: i64) -> i64 {
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0032d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = sub_3f795d(&[a1, (a1.wrapping_add(1_i64))]);
    return sub_d0032d(&[(a1.wrapping_add(3_i64))]);
    0_i64
}

// evidence=ida-playable | addr=0xd2ef64 | size=5B | source=crates/kr-services/src/shop.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d2ef64() -> i64 {
    #[allow(non_snake_case)] let sub_d2f61d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    return sub_d2f61d(&[]);
    0_i64
}

// evidence=ida-playable | addr=0xd30eb6 | size=56B | source=crates/kr-services/src/shop.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d30eb6(mut a1: i64) -> i64 {
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d00944 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2e4c5 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d30eee = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = sub_d2e4c5(&[]);
    let _ = sub_d00944(&[(a1.wrapping_add(576_i64))]);
    let _ = sub_3f795d(&[(a1.wrapping_add(760_i64)), (a1.wrapping_add(768_i64))]);
    return sub_d30eee(&[(a1.wrapping_add(784_i64))]);
    0_i64
}

// evidence=ida-playable | addr=0xd30eee | size=31B | source=crates/kr-services/src/shop.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d30eee(mut a1: i64) -> i64 {
    #[allow(non_snake_case)] let sub_d0032d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d00583 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d005cc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = sub_d0032d(&[(a1.wrapping_add(88_i64))]);
    let _ = sub_d00583(&[(a1.wrapping_add(56_i64))]);
    return sub_d005cc(&[a1]);
    0_i64
}

// evidence=ida-playable | addr=0xd30f0d | size=56B | source=crates/kr-services/src/shop.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d30f0d(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut v3: i128 = 0_i128;
    let mut v4: i128 = 0_i128;
    let mut v6: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_d30b16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v3 = ((a3.wrapping_add(16_i64)) as i128);
    // field: EntrypointRequest::payload_arg (u64 @ +32)
    v4 = ((a3.wrapping_add(32_i64)) as i128);
    let _ = (v6, a3);
    let _ = ((v6.wrapping_add(2_i64)), (v3 as i64));
    let _ = ((v6.wrapping_add(4_i64)), (v4 as i64));
    let _ = ((v6.wrapping_add(6_i64)), (a3.wrapping_add(48_i64)));
    return sub_d30b16(&[a1, v6]);
    0_i64
}

// evidence=ida-playable | addr=0xd30f45 | size=5B | source=crates/kr-services/src/shop.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_d30f45(mut a1: i64) -> i64 {
    sub_d314b9(a1)
}

// evidence=ida-playable | addr=0xd314b9 | size=29B | source=crates/kr-services/src/shop.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_d314b9(mut a1: i64) -> i64 {
    use crate::dealloc_bytes_raw as sub_3f795d;
    unsafe {
        let base = a1 as *const i64;
        sub_3f795d(base.read_unaligned(), base.add(1).read_unaligned());
        sub_d30eee(base.add(3) as i64)
    }
}

// evidence=ida-playable | addr=0xd314d6 | size=5B | source=crates/kr-services/src/shop.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_d314d6(mut a1: i64) -> i64 {
    sub_d31b32(a1)
}

// evidence=ida-playable | addr=0xd31ae2 | size=80B | source=crates/kr-services/src/shop.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d31ae2(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut v3: i128 = 0_i128;
    let mut v4: i128 = 0_i128;
    let mut v6: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_d30b16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    if (a3 == -1_i64) {
        let _ = ((v6.wrapping_add(24_i64)), 0_i64);
        let _ = (v6, -1_i64);
    } else {
        v3 = ((a3.wrapping_add(1_i64)) as i128);
        v4 = ((a3.wrapping_add(2_i64)) as i128);
        let _ = (v6, a3);
        let _ = ((v6.wrapping_add(8_i64)), (v3 as i64));
        let _ = ((v6.wrapping_add(16_i64)), (v4 as i64));
        let _ = ((v6.wrapping_add(24_i64)), 1_i64);
    }
    return sub_d30b16(&[a1, v6]);
    0_i64
}

// evidence=ida-playable | addr=0xd31b32 | size=32B | source=crates/kr-services/src/shop.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d31b32(mut a1: i64) -> i64 {
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d30eee = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ebaa55 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = sub_ebaa55(&[]);
    let _ = sub_d30eee(&[(a1.wrapping_add(104_i64))]);
    return sub_3f795d(&[(a1.wrapping_add(80_i64)), (a1.wrapping_add(88_i64))]);
    0_i64
}

// evidence=ida-playable | addr=0xd31b52 | size=22B | source=crates/kr-services/src/shop.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d31b52(mut a1: i64) -> i64 {
    #[allow(non_snake_case)] let sub_ce6e37 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d30eee = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = sub_d30eee(&[(a1.wrapping_add(48_i64))]);
    return sub_ce6e37(&[a1]);
    0_i64
}

// evidence=ida-playable | addr=0xd31b68 | size=52B | source=crates/kr-services/src/shop.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_d31b68(mut a1: i64, mut a2: i64) -> i64 {
    unsafe {
        let src = a1 as *const u128;
        let v2: u128 = src.add(1).read_unaligned();
        let v3: u128 = src.add(2).read_unaligned();
        let mut v5: [u128; 3] = [0; 3];
        v5[0] = src.read_unaligned();
        v5[1] = v2;
        v5[2] = v3;
        sub_d31ae2(src.add(3) as i64, a2, v5.as_mut_ptr() as i64)
    }
}

#[cfg(test)]
mod lifted_shop_tests {
    use super::{sub_d2e98e, sub_d30f45, sub_d314b9, sub_d314d6, sub_d31b68, sub_f15ba5};

    #[test]
    fn test_d31b68_copies_three_owords_and_forwards() {
        let buf: [u128; 4] = [0x11, 0x22, 0x33, 0x44];
        let _res = sub_d31b68(buf.as_ptr() as i64, 0);
    }

    #[test]
    fn test_d2e98e_thunk_forwards_to_d2ef4a() {
        let _res = sub_d2e98e(0);
    }

    #[test]
    fn test_d30f45_and_d314b9_dealloc_and_forward() {
        let layout = std::alloc::Layout::from_size_align(16, 1).unwrap();
        let ptr = unsafe { std::alloc::alloc(layout) };
        assert!(!ptr.is_null());
        let data: [i64; 16] = [16, ptr as i64, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        let _res = sub_d314b9(data.as_ptr() as i64);

        let ptr2 = unsafe { std::alloc::alloc(layout) };
        assert!(!ptr2.is_null());
        let data2: [i64; 16] = [16, ptr2 as i64, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        let _res2 = sub_d30f45(data2.as_ptr() as i64);
    }

    #[test]
    fn test_d314d6_thunk_forwards_to_d31b32() {
        let _res = sub_d314d6(0);
    }

    #[test]
    fn test_f15ba5_thunk_forwards_to_f1663d() {
        let _res = sub_f15ba5(0);
    }
}

// evidence=ida-playable | addr=0xd31b9c | size=5B | source=crates/kr-services/src/shop.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_d31b9c() -> i64 {
    #[allow(non_snake_case)] let sub_d320b3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    return sub_d320b3(&[]);
    0_i64
}

// evidence=ida-playable | addr=0xf14503 | size=56B | source=crates/kr-services/src/shop.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f14503(mut a1: i64) -> i64 {
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edc6b3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edc917 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee675e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = sub_edc6b3(&[]);
    let _ = sub_edc917(&[(a1.wrapping_add(576_i64))]);
    let _ = sub_3f795d(&[(a1.wrapping_add(760_i64)), (a1.wrapping_add(768_i64))]);
    return sub_ee675e(&[(a1.wrapping_add(784_i64))]);
    0_i64
}

// evidence=ida-playable | addr=0xf1453b | size=11B | source=crates/kr-services/src/shop.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f1453b(mut a1: i64) -> i64 {
    let mut result: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_ed045e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    if (a1 != -1_i64) {
        return sub_ed045e(&[]);
    }
    return result;
    0_i64
}

// evidence=ida-playable | addr=0xf14546 | size=5B | source=crates/kr-services/src/shop.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f14546() -> i64 {
    #[allow(non_snake_case)] let sub_f149bb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    return sub_f149bb(&[]);
    0_i64
}

// evidence=ida-playable | addr=0xf15b88 | size=29B | source=crates/kr-services/src/shop.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f15b88(mut a1: i64) -> i64 {
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee675e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = sub_3f795d(&[a1, (a1.wrapping_add(1_i64))]);
    return sub_ee675e(&[(a1.wrapping_add(3_i64))]);
    0_i64
}

// evidence=ida-playable | addr=0xf15ba5 | size=5B | source=crates/kr-services/src/shop.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_f15ba5(mut a1: i64) -> i64 {
    sub_f1663d(a1)
}

// evidence=ida-playable | addr=0xf16208 | size=186B | source=crates/kr-services/src/shop.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f16208(mut a1: i64, mut a2: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i16 = 0_i16;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6f5a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f0e0de = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f16b45 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = sub_f16b45(&[v9]);
    let _ = sub_30da80(&[v10, a1, a2]);
    v7 = (257_i64 as i16);
    let _ = sub_eadb57(&[v6, v9, v10]);
    let _ = sub_cd7806(&[v6]);
    let _ = qmemcpy(&[v8, v9, 0_i64]);
    v7 = ((((((v7 as i64) >> 8) << 8) | ((5_i64 as u8) as i64))) as i16);
    let _ = sub_f0e0de(&[v6, (v7 as i64)]);
    v4 = (v6.wrapping_add(1_i64));
    let _ = sub_a6f5a0(&[0_i64, 23_i64, (v6.wrapping_add(1_i64)), (v6.wrapping_add(2_i64))]);
    let _ = sub_3f795d(&[(v6.wrapping_add(0_i64)), v4]);
    return sub_cd6a26(&[(v7 as i64)]);
    0_i64
}

// evidence=ida-playable | addr=0xf162c2 | size=811B | source=crates/kr-services/src/shop.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f162c2(mut a1: i64) -> i64 {
    let mut result: i64 = 0_i64;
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
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b51 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f1665d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v2 = (a1.wrapping_add(5616_i64));
                v3 = (a1.wrapping_add(5624_i64));
                result = v2;
                _pc = if ((result != 0_i64) && ((a1.wrapping_add(3968_i64)) != 0_i64)) { 1 } else { 26 };
            }
            1 => {
                _pc = if (((a1.wrapping_add(280_i64)) != -1_i64) && ((a1.wrapping_add(296_i64)) != 0_i64)) { 2 } else { 4 };
            }
            2 => {
                return sub_f1665d(&[a1]);
            }
            3 => {
                _pc = 4;
            }
            4 => {
                v29 = v2;
                v30 = v5;
                v6 = (a1.wrapping_add(936_i64));
                let _ = ((a1.wrapping_add(936_i64)), (v6.wrapping_add(1_i64)));
                v7 = sub_ea9107(&[1_i64, 0_i64]);
                v8 = sub_ee5a44(&[(a1.wrapping_add(840_i64)), v6, v7, 0_i64]);
                let _ = sub_ee5b51(&[v8, v9]);
                v10 = sub_ee5b80(&[(a1.wrapping_add(752_i64)), (a1.wrapping_add(760_i64))]);
                v12 = v11;
                let _ = sub_b56ba0(&[]);
                v13 = 0_i64;
                v14 = 0_i64;
                _pc = 5;
            }
            5 => {
                v15 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v15 == 0_i64) { 5 } else { 6 };
            }
            6 => {
                v16 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v13 == 1_i64) { 7 } else { 17 };
            }
            7 => {
                _pc = if (v16 >= 0_i64) { 8 } else { 16 };
            }
            8 => {
                v26 = sub_cd6176(&[v14]);
                v24 = v17;
                v18 = sub_ea9107(&[128_i64, 256_i64]);
                let _ = (v18, 204_i64);
                let _ = ((v18.wrapping_add(8_i64)), 0_i64);
                let _ = ((v18.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v18.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v18.wrapping_add(32_i64)), v14);
                let _ = ((v18.wrapping_add(40_i64)), v15);
                let _ = ((v18.wrapping_add(48_i64)), 0_i64);
                let _ = ((v18.wrapping_add(56_i64)), v10);
                let _ = ((v18.wrapping_add(64_i64)), v12);
                let _ = ((v18.wrapping_add(72_i64)), v29);
                let _ = ((v18.wrapping_add(80_i64)), v30);
                let _ = ((v18.wrapping_add(88_i64)), v6);
                let _ = ((v18.wrapping_add(112_i64)), 0_i64);
                let _ = ((v18.wrapping_add(136_i64)), 0_i64);
                let _ = ((v18.wrapping_add(120_i64)), 0_i64);
                let _ = ((v18.wrapping_add(152_i64)), v26);
                let _ = ((v18.wrapping_add(160_i64)), v24);
                v19 = sub_15fc719(&[(v14.wrapping_add(62_i64)), v18, v18]);
                v28 = v15;
                v20 = (v14.wrapping_add(96_i64));
                _pc = if (v20 != 0_i64) { 9 } else { 10 };
            }
            9 => {
                let _ = ({ let _ = (v20.wrapping_add((((((v14.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); v28 });
                _pc = 10;
            }
            10 => {
                let _ = sub_19d2520(&[(v14.wrapping_add(16_i64)), v19]);
                _pc = 11;
            }
            11 => {
                result = _InterlockedCompareExchange64(&[v18, 132_i64, 204_i64]);
                _pc = if (result != 204_i64) { 12 } else { 14 };
            }
            12 => {
                return v18;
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
                _pc = 25;
            }
            17 => {
                _pc = if (v16 >= 0_i64) { 18 } else { 24 };
            }
            18 => {
                v27 = sub_cd279b(&[v14]);
                v25 = v21;
                v18 = sub_ea9107(&[128_i64, 256_i64]);
                let _ = (v18, 204_i64);
                let _ = ((v18.wrapping_add(8_i64)), 0_i64);
                let _ = ((v18.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v18.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v18.wrapping_add(32_i64)), v14);
                let _ = ((v18.wrapping_add(40_i64)), v15);
                let _ = ((v18.wrapping_add(48_i64)), 0_i64);
                let _ = ((v18.wrapping_add(56_i64)), v10);
                let _ = ((v18.wrapping_add(64_i64)), v12);
                let _ = ((v18.wrapping_add(72_i64)), v29);
                let _ = ((v18.wrapping_add(80_i64)), v30);
                let _ = ((v18.wrapping_add(88_i64)), v6);
                let _ = ((v18.wrapping_add(112_i64)), 0_i64);
                let _ = ((v18.wrapping_add(136_i64)), 0_i64);
                let _ = ((v18.wrapping_add(120_i64)), 0_i64);
                let _ = ((v18.wrapping_add(152_i64)), v27);
                let _ = ((v18.wrapping_add(160_i64)), v25);
                v22 = sub_15fc719(&[(v14.wrapping_add(39_i64)), v18, v18]);
                v28 = v15;
                v23 = (v14.wrapping_add(64_i64));
                _pc = if (v23 != 0_i64) { 19 } else { 20 };
            }
            19 => {
                let _ = ({ let _ = (v23.wrapping_add((((((v14.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); v28 });
                _pc = 20;
            }
            20 => {
                _pc = if (v22 != 0_i64) { 21 } else { 22 };
            }
            21 => {
                let _ = sub_19d4920(&[v14, v22]);
                _pc = 22;
            }
            22 => {
                _pc = 11;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                let _ = BUG(&[]);
                _pc = 26;
            }
            26 => {
                return result;
            }
            27 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xf165ed | size=80B | source=crates/kr-services/src/shop.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f165ed(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) -> i64 {
    let mut v4: i128 = 0_i128;
    let mut v5: i128 = 0_i128;
    let mut v7: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_f141d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    if (a4 == -1_i64) {
        let _ = (v7, -1_i64);
        let _ = ((v7.wrapping_add(24_i64)), 0_i64);
    } else {
        v4 = ((a4.wrapping_add(1_i64)) as i128);
        v5 = ((a4.wrapping_add(2_i64)) as i128);
        let _ = (v7, a4);
        let _ = ((v7.wrapping_add(8_i64)), (v4 as i64));
        let _ = ((v7.wrapping_add(16_i64)), (v5 as i64));
        let _ = ((v7.wrapping_add(24_i64)), 1_i64);
    }
    return sub_f141d0(&[a1, a2, a3, v7]);
    0_i64
}

// evidence=ida-playable | addr=0xf1663d | size=32B | source=crates/kr-services/src/shop.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f1663d(mut a1: i64) -> i64 {
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ebaa55 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee675e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = sub_ebaa55(&[]);
    let _ = sub_ee675e(&[(a1.wrapping_add(104_i64))]);
    return sub_3f795d(&[(a1.wrapping_add(80_i64)), (a1.wrapping_add(88_i64))]);
    0_i64
}

// evidence=ida-playable | addr=0xf16aa1 | size=153B | source=crates/kr-services/src/shop.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f16aa1(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v6: i128 = 0_i128;
    let mut v7: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f1665d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f16b3a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = (v6 as i64); a3 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[(v6 as i64)]), 0_i64])]) == 65535_i64) {
        v7 = ((a3.wrapping_add(1_i64)).wrapping_add(0_i64));
        v6 = (a3 as i128);
        let _ = sub_f16b3a(&[(a2.wrapping_add(280_i64))]);
        let _ = ((a2.wrapping_add(296_i64)), v7);
        let _ = ((a2.wrapping_add(280_i64)), _mm_load_si128(&[(v6 as i64)]));
        let _ = sub_f1665d(&[a2]);
        let _ = free(&[a3]);
    } else {
        let _ = sub_cfd355(&[a3]);
    }
}

// evidence=ida-playable | addr=0xf16b3a | size=11B | source=crates/kr-services/src/shop.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f16b3a(mut a1: i64) -> i64 {
    let mut result: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_ebaa01 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    if (a1 != -1_i64) {
        return sub_ebaa01(&[]);
    }
    return result;
    0_i64
}

// evidence=ida-playable | addr=0xf16b45 | size=214B | source=crates/kr-services/src/shop.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f16b45(mut a1: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v3: u64 = 0_u64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: u64 = 0_u64;
    let mut v7: i128 = 0_i128;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadc87 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f17697 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f176b6 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                result = sub_b70a60(&[(v6 as i64), 0_i64, 23_i64]);
                v3 = ((v6 as i64) as u64);
                _pc = if ((v6 as i64) == -1_i64) { 1 } else { 3 };
            }
            1 => {
                _pc = 10;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v4 = (v7 as i64);
                let _ = sub_eadc87(&[v9, (v7 as i64), ((v7 as i64).wrapping_add(1_i64))]);
                let _ = sub_f17697(&[v10, v9]);
                result = sub_3f795d(&[(v3 as i64), v4]);
                _pc = if ((v10.wrapping_add(0_i64)) == 255_i64) { 4 } else { 6 };
            }
            4 => {
                _pc = 10;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                let _ = qmemcpy(&[v9, v10, 0_i64]);
                v5 = 0_i64;
                _pc = if ((v10.wrapping_add(0_i64)) == 5_i64) { 7 } else { 8 };
            }
            7 => {
                v5 = (v9.wrapping_add(8_i64));
                _pc = 8;
            }
            8 => {
                let _ = sub_f176b6(&[(v6 as i64), v5]);
                result = sub_cd6a26(&[v10]);
                _pc = if ((v6 as i64) != 1_i64) { 9 } else { 11 };
            }
            9 => {
                _pc = 10;
            }
            10 => {
                let _ = (a1, 0_i64);
                let _ = ((a1.wrapping_add(2_i64)), 0_i64);
                _pc = 12;
            }
            11 => {
                result = v8;
                let _ = ((a1.wrapping_add(2_i64)), v8);
                let _ = (a1, (v7 as i64));
                _pc = 12;
            }
            12 => {
                return result;
            }
            13 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xf16c1b | size=5B | source=crates/kr-services/src/shop.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f16c1b() -> i64 {
    #[allow(non_snake_case)] let sub_f17247 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    return sub_f17247(&[]);
    0_i64
}
