// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-data/src/weapons.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe
// Note: upstream embeds binary/data asset(s) via include_str!/include_bytes!: ../assets/data/weapons.json, ../assets/data/upgrade_weapons.json

// --- GENERATED TYPES BEGIN (from _meta/rust-types.json) ---
use kr_platform::abi::Unresolved;

/// Recovered `WeaponTable` (`kr-data::weapons`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct WeaponTable {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

// --- GENERATED TYPES END ---

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xa309f0 | size=311B | source=crates/kr-data/src/weapons.rs:19
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_a309f0(a1: *mut u128) -> *mut u128 {
    use core::sync::atomic::{AtomicI32, Ordering};
    static ONCE_FLAG: AtomicI32 = AtomicI32::new(0);
    static EMBEDDED_JSON: &[u8] = b"{}";

    let sub_1a0e69 = || {
        ONCE_FLAG.store(0, Ordering::Release);
    };
    let sub_9e14d0 = |out: *mut [u64; 4], src: *const [u64; 12]| {
        let ptr = (*src)[0] as *const u8;
        let len = (*src)[1] as usize;
        if ptr.is_null() {
            (*out)[0] = 0xff;
            (*out)[1] = 1;
            return;
        }
        let slice = core::slice::from_raw_parts(ptr, len);
        match core::str::from_utf8(slice) {
            Ok(_) => {
                (*out)[0] = 4;
                (*out)[1] = 0;
                (*out)[2] = ptr as u64;
                (*out)[3] = len as u64;
            }
            Err(_) => {
                (*out)[0] = 0xff;
                (*out)[1] = 2;
            }
        }
    };
    let sub_a23f60 = |out: *mut [u64; 12], val: *const [u64; 4]| {
        if (*val)[0] as u8 == 0xff {
            (*out)[0] = (-1_i64) as u64;
            (*out)[1] = (*val)[1];
            return;
        }
        (*out)[0] = (*val)[2];
        (*out)[1] = (*val)[3];
        (*out)[2] = (*val)[3];
    };
    let sub_9e0100 = |val: *mut [u64; 4]| {
        (*val)[0] = 0;
    };
    let sub_172770 = |name: *const u8, name_len: usize, err: *const u64, _fmt: u64, _loc: u64| -> ! {
        let s = core::str::from_utf8(core::slice::from_raw_parts(name, name_len)).unwrap_or("weapons.json");
        panic!("failed to load {} (err={})", s, *err);
    };

    if ONCE_FLAG.load(Ordering::Acquire) != 0 {
        sub_1a0e69();
    }
    let mut v12: [u64; 12] = [0; 12];
    v12[0] = EMBEDDED_JSON.as_ptr() as u64;
    v12[1] = EMBEDDED_JSON.len() as u64;
    v12[4] = EMBEDDED_JSON.as_ptr() as u64;
    v12[5] = EMBEDDED_JSON.len() as u64;
    let mut v7: [u64; 4] = [0; 4];
    sub_9e14d0(&mut v7, &v12);
    let err_code: u64;
    if (v7[0] as u8) == 0xff {
        err_code = v7[1];
        sub_172770(b"weapons.json".as_ptr(), 12, &err_code, 0, 0);
    }
    let mut v10: [u64; 4] = v7;
    sub_a23f60(&mut v12, &v10);
    sub_9e0100(&mut v10);
    if v12[0] as i64 == -1 {
        err_code = v12[1];
        sub_172770(b"weapons.json".as_ptr(), 12, &err_code, 0, 0);
    }
    let pack = |lo: u64, hi: u64| -> u128 { (lo as u128) | ((hi as u128) << 64) };
    core::ptr::write_unaligned(a1.add(5), pack(v12[10], v12[11]));
    core::ptr::write_unaligned(a1.add(4), pack(v12[8], v12[9]));
    core::ptr::write_unaligned(a1.add(3), pack(v12[6], v12[7]));
    core::ptr::write_unaligned(a1.add(2), pack(v12[4], v12[5]));
    core::ptr::write_unaligned(a1.add(1), pack(v12[2], v12[3]));
    core::ptr::write_unaligned(a1, pack(v12[0], v12[1]));
    a1
}

// evidence=ida-playable | addr=0xa701f0 | size=311B | source=crates/kr-data/src/weapons.rs:20
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_a701f0(a1: *mut u128) -> *mut u128 {
    use core::sync::atomic::{AtomicI32, Ordering};
    static ONCE_FLAG: AtomicI32 = AtomicI32::new(0);
    static EMBEDDED_JSON: &[u8] = b"{}";

    let sub_1a333f = || {
        ONCE_FLAG.store(0, Ordering::Release);
    };
    let sub_9e14d0 = |out: *mut [u64; 4], src: *const [u64; 12]| {
        let ptr = (*src)[0] as *const u8;
        let len = (*src)[1] as usize;
        if ptr.is_null() {
            (*out)[0] = 0xff;
            (*out)[1] = 1;
            return;
        }
        let slice = core::slice::from_raw_parts(ptr, len);
        match core::str::from_utf8(slice) {
            Ok(_) => {
                (*out)[0] = 4;
                (*out)[1] = 0;
                (*out)[2] = ptr as u64;
                (*out)[3] = len as u64;
            }
            Err(_) => {
                (*out)[0] = 0xff;
                (*out)[1] = 2;
            }
        }
    };
    let sub_a23f60 = |out: *mut [u64; 12], val: *const [u64; 4]| {
        if (*val)[0] as u8 == 0xff {
            (*out)[0] = (-1_i64) as u64;
            (*out)[1] = (*val)[1];
            return;
        }
        (*out)[0] = (*val)[2];
        (*out)[1] = (*val)[3];
        (*out)[2] = (*val)[3];
    };
    let sub_9e0100 = |val: *mut [u64; 4]| {
        (*val)[0] = 0;
    };
    let sub_172770 = |name: *const u8, name_len: usize, err: *const u64, _fmt: u64, _loc: u64| -> ! {
        let s = core::str::from_utf8(core::slice::from_raw_parts(name, name_len)).unwrap_or("upgrade_weapons.json");
        panic!("failed to load {} (err={})", s, *err);
    };

    if ONCE_FLAG.load(Ordering::Acquire) != 0 {
        sub_1a333f();
    }
    let mut v12: [u64; 12] = [0; 12];
    v12[0] = EMBEDDED_JSON.as_ptr() as u64;
    v12[1] = EMBEDDED_JSON.len() as u64;
    v12[4] = EMBEDDED_JSON.as_ptr() as u64;
    v12[5] = EMBEDDED_JSON.len() as u64;
    let mut v7: [u64; 4] = [0; 4];
    sub_9e14d0(&mut v7, &v12);
    let err_code: u64;
    if (v7[0] as u8) == 0xff {
        err_code = v7[1];
        sub_172770(b"upgrade_weapons.json".as_ptr(), 20, &err_code, 0, 0);
    }
    let mut v10: [u64; 4] = v7;
    sub_a23f60(&mut v12, &v10);
    sub_9e0100(&mut v10);
    if v12[0] as i64 == -1 {
        err_code = v12[1];
        sub_172770(b"upgrade_weapons.json".as_ptr(), 20, &err_code, 0, 0);
    }
    let pack = |lo: u64, hi: u64| -> u128 { (lo as u128) | ((hi as u128) << 64) };
    core::ptr::write_unaligned(a1.add(5), pack(v12[10], v12[11]));
    core::ptr::write_unaligned(a1.add(4), pack(v12[8], v12[9]));
    core::ptr::write_unaligned(a1.add(3), pack(v12[6], v12[7]));
    core::ptr::write_unaligned(a1.add(2), pack(v12[4], v12[5]));
    core::ptr::write_unaligned(a1.add(1), pack(v12[2], v12[3]));
    core::ptr::write_unaligned(a1, pack(v12[0], v12[1]));
    a1
}

// split-locals | addr=0xa70a30 | source=crates/kr-data/src/weapons.rs:95 | blocks=82 | chunks=3
#[allow(dead_code)]
struct LocalsA70A30 {
    a1: i64,
    v10: i64,
    v11: i32,
    v12: i8,
    v13: i64,
    v14: i64,
    v15: i64,
    v17: i64,
    v18: i8,
    v19: i64,
    v2: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i128,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: i64,
    v30: i64,
    v31: i64,
    v33: i128,
    v34: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: i64,
    v5: i64,
    v6: i64,
    v7: i64,
    v8: u64,
    v9: u64,
    _ret: i64,
}

// split-helper 1/3 | addr=0xa70a30 | source=crates/kr-data/src/weapons.rs:95 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a70a30_part0(l: &mut LocalsA70A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a33e1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e14d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a25b08 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __m256i v32;
            // __m256i v35;
            // __m256i v36;
            return Some(if (0_i64 != 0_i64) { 1 } else { 2 });
        }
        1 => {
            let _ = sub_1a33e1(&[]);
            return Some(2);
        }
        2 => {
            let _ = (0_i64, 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            l.v33 = (0_i64 as i128);
            let _ = sub_9e14d0(&[0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 3 } else { 5 });
        }
        3 => {
            l.v31 = (0_i64.wrapping_add(1_i64));
            return Some(8);
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v39 = l.a1;
            let _ = (0_i64, 0_i64);
            let _ = sub_a25b08(&[0_i64, 0_i64]);
            let _ = sub_9e0100(&[0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 6 } else { 9 });
        }
        6 => {
            return Some(7);
        }
        7 => {
            l.v31 = (0_i64.wrapping_add(1_i64));
            return Some(8);
        }
        8 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v31);
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(9);
        }
        9 => {
            let _ = (0_i64, 0_i64);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 5_i64) { 10 } else { 77 });
        }
        10 => {
            l.v2 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 11 } else { 76 });
        }
        11 => {
            l.v37 = (0_i64.wrapping_add(2_i64));
            l.v3 = 0_i64;
            return Some(12);
        }
        12 => {
            l.v4 = (l.v2.wrapping_add(360_i64));
            l.v34 = l.v2;
            l.v38 = (l.v2.wrapping_add(626_i64));
            l.v5 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v38))));
            l.v6 = -1_i64;
            return Some(13);
        }
        13 => {
            return Some(if (l.v5 == 0_i64) { 14 } else { 20 });
        }
        14 => {
            l.v6 = l.v38;
            return Some(15);
        }
        15 => {
            return Some(if (l.v37 == 0_i64) { 16 } else { 18 });
        }
        16 => {
            return Some(78);
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v37 = (l.v37 as i64).wrapping_sub(1_i64) as i64;
            l.v2 = (l.v34.wrapping_add(((8_i64.wrapping_mul(l.v6)).wrapping_add(632_i64))));
            return Some(12);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v7 = (l.v4.wrapping_add(24_i64));
            l.v8 = ((l.v4.wrapping_add(16_i64)) as u64);
            l.v9 = (((l.v8 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v8 as i64) >= 4_i64) { 21 } else { 22 });
        }
        21 => {
            l.v8 = (4_i64 as u64);
            return Some(22);
        }
        22 => {
            l.v10 = ((l.v9 as i64).wrapping_neg());
            l.v11 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v4.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v11 as i64) != 0_i64) { 23 } else { 24 });
        }
        23 => {
            l.v10 = (l.v11 as i64);
            return Some(24);
        }
        24 => {
            l.v12 = (((if (l.v10 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v10 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v6 = (l.v6 as i64).wrapping_add(1_i64) as i64;
            l.v5 = (l.v5 as i64).wrapping_sub(24_i64);
            l.v4 = l.v7;
            return Some(if ((l.v12 as i64) == 1_i64) { 13 } else { 25 });
        }
        25 => {
            return Some(if ((l.v12 as i64) != 0_i64) { 26 } else { 28 });
        }
        26 => {
            return Some(15);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v17 = (l.v34.wrapping_add((32_i64.wrapping_mul(l.v6))));
            l.v18 = (l.v17 as i8);
            return Some(match l.v17 {
                0_i64 => 30, /* unrecovered variant at 0xa70a30 */
                1_i64 => 32, /* unrecovered variant at 0xa70a30 */
                2_i64 => 35, /* unrecovered variant at 0xa70a30 */
                3_i64 => 37, /* unrecovered variant at 0xa70a30 */
                4_i64 => 47, /* unrecovered variant at 0xa70a30 */
                5_i64 => 66, /* unrecovered variant at 0xa70a30 */
                _ => 74, /* unrecovered default arm at 0xa70a30 */
            });
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(33);
        }
        31 => {
            return Some(32);
        }
        32 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v17.wrapping_add(1_i64)));
            return Some(33);
        }
        33 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v18 as i64));
            return Some(79);
        }
        34 => {
            return Some(35);
        }
        35 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v17.wrapping_add(8_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v18 as i64));
            return Some(79);
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.v3 = (l.v17.wrapping_add(24_i64));
            return Some(if (l.v3 == 0_i64) { 38 } else { 40 });
        }
        38 => {
            l.v29 = 1_i64;
            return Some(42);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xa70a30 | source=crates/kr-data/src/weapons.rs:95 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a70a30_part1(l: &mut LocalsA70A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a1bcf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a1bef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v27 = (l.v17.wrapping_add(16_i64));
            l.v28 = malloc(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v17.wrapping_add(24_i64))]); 0_i64 })]);
            return Some(if (l.v28 != 0_i64) { 41 } else { 44 });
        }
        41 => {
            l.v29 = l.v28;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(42);
        }
        42 => {
            let _ = ((0_i64.wrapping_add(1_i64)), l.v3);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v29);
            let _ = ((0_i64.wrapping_add(3_i64)), l.v3);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v18 as i64));
            return Some(79);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(45);
        }
        45 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(74);
        }
        46 => {
            return Some(47);
        }
        47 => {
            let _ = sub_a1bcf0(&[(0_i64.wrapping_add(1_i64)), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v17.wrapping_add(16_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v17.wrapping_add(24_i64))]); 0_i64 })]);
            let _ = ((0_i64.wrapping_add(0_i64)), 4_i64);
            l.v14 = (0_i64.wrapping_add(3_i64));
            return Some(if ((0_i64.wrapping_add(3_i64)) == 0_i64) { 48 } else { 50 });
        }
        48 => {
            return Some(79);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v19 = (0_i64.wrapping_add(2_i64));
            l.v20 = malloc(&[(0_i64.wrapping_mul((0_i64.wrapping_add(3_i64))))]);
            return Some(if (l.v20 != 0_i64) { 51 } else { 64 });
        }
        51 => {
            l.v13 = l.v20;
            l.v21 = (l.v20.wrapping_add(8_i64));
            l.v22 = (l.v19.wrapping_add(24_i64));
            l.v23 = 0_i64;
            return Some(52);
        }
        52 => {
            return Some(if true { 53 } else { 63 });
        }
        53 => {
            l.v25 = (0_i64 as i128);
            return Some(if (((l.v22.wrapping_sub(24_i64)) == 5_i64) && (l.v22 != 0_i64)) { 54 } else { 58 });
        }
        54 => {
            l.v26 = (l.v22.wrapping_sub(2_i64));
            return Some(if (l.v26 == 0_i64) { 55 } else { 57 });
        }
        55 => {
            return Some(69);
        }
        56 => {
            return Some(57);
        }
        57 => {
            let _ = sub_a1bef0(&[0_i64, 0_i64, ({ let _ = (0_i64, [(l.v22.wrapping_sub(1_i64))]); 0_i64 })]);
            l.v24 = (0_i64.wrapping_add(0_i64));
            l.v25 = ((0_i64.wrapping_add(1_i64)) as i128);
            return Some(59);
        }
        58 => {
            l.v24 = 0_i64;
            return Some(59);
        }
        59 => {
            let _ = ((l.v21.wrapping_sub(1_i64)), l.v24);
            let _ = (l.v21, (l.v25 as i64));
            l.v23 = (l.v23 as i64).wrapping_add(1_i64) as i64;
            l.v21 = (l.v21.wrapping_add(24_i64));
            l.v22 = (l.v22 as i64).wrapping_add(4_i64);
            return Some(if (l.v14 == l.v23) { 60 } else { 62 });
        }
        60 => {
            return Some(80);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(52);
        }
        63 => {
            return Some(64);
        }
        64 => {
            let _ = sub_16c973(&[0_i64, (0_i64.wrapping_mul(l.v14))]);
            return Some(45);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(if ((l.v17.wrapping_add(24_i64)) != 0_i64) { 67 } else { 71 });
        }
        67 => {
            l.v30 = (l.v17.wrapping_add(8_i64));
            return Some(if (l.v30 == 0_i64) { 68 } else { 70 });
        }
        68 => {
            return Some(69);
        }
        69 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(70);
        }
        70 => {
            let _ = sub_a1bef0(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v17.wrapping_add(16_i64))]); 0_i64 })]);
            return Some(72);
        }
        71 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            return Some(72);
        }
        72 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v18 as i64));
            return Some(79);
        }
        73 => {
            return Some(74);
        }
        74 => {
            return Some(7);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(78);
        }
        78 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            return Some(79);
        }
        79 => {
            l.v13 = 8_i64;
            l.v14 = 0_i64;
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xa70a30 | source=crates/kr-data/src/weapons.rs:95 | blocks=80..82
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a70a30_part2(l: &mut LocalsA70A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v15 = l.v39;
            let _ = (l.v39, l.v14);
            let _ = ((l.v15.wrapping_add(1_i64)), l.v13);
            let _ = ((l.v15.wrapping_add(2_i64)), l.v14);
            let _ = sub_9e0100(&[0_i64]);
            let _ = sub_9e0100(&[0_i64]);
            l._ret = l.v15;
            return None;
        }
        81 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa70a30 | size=1063B | source=crates/kr-data/src/weapons.rs:95
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_a70a30(mut a1: i64) -> i64 {
    let mut l = LocalsA70A30 {
        a1,
        v10: 0_i64,
        v11: 0_i32,
        v12: 0_i8,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v17: 0_i64,
        v18: 0_i8,
        v19: 0_i64,
        v2: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i128,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v33: 0_i128,
        v34: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v5: 0_i64,
        v6: 0_i64,
        v7: 0_i64,
        v8: 0_u64,
        v9: 0_u64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_a70a30_part0(&mut l, _pc),
            1 => sub_a70a30_part1(&mut l, _pc),
            2 => sub_a70a30_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xa70600 | source=crates/kr-data/src/weapons.rs:96 | blocks=82 | chunks=3
#[allow(dead_code)]
struct LocalsA70600 {
    a1: i64,
    v10: i64,
    v11: i32,
    v12: i8,
    v13: i64,
    v14: i64,
    v15: i64,
    v17: i64,
    v18: i8,
    v19: i64,
    v2: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i128,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: i64,
    v30: i64,
    v31: i64,
    v33: i128,
    v34: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: i64,
    v5: i64,
    v6: i64,
    v7: i64,
    v8: u64,
    v9: u64,
    _ret: i64,
}

// split-helper 1/3 | addr=0xa70600 | source=crates/kr-data/src/weapons.rs:96 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a70600_part0(l: &mut LocalsA70600, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a3390 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e14d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a25b08 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __m256i v32;
            // __m256i v35;
            // __m256i v36;
            return Some(if (0_i64 != 0_i64) { 1 } else { 2 });
        }
        1 => {
            let _ = sub_1a3390(&[]);
            return Some(2);
        }
        2 => {
            let _ = (0_i64, 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            l.v33 = (0_i64 as i128);
            let _ = sub_9e14d0(&[0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 3 } else { 5 });
        }
        3 => {
            l.v31 = (0_i64.wrapping_add(1_i64));
            return Some(8);
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v39 = l.a1;
            let _ = (0_i64, 0_i64);
            let _ = sub_a25b08(&[0_i64, 0_i64]);
            let _ = sub_9e0100(&[0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 6 } else { 9 });
        }
        6 => {
            return Some(7);
        }
        7 => {
            l.v31 = (0_i64.wrapping_add(1_i64));
            return Some(8);
        }
        8 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v31);
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(9);
        }
        9 => {
            let _ = (0_i64, 0_i64);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 5_i64) { 10 } else { 77 });
        }
        10 => {
            l.v2 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 11 } else { 76 });
        }
        11 => {
            l.v37 = (0_i64.wrapping_add(2_i64));
            l.v3 = 0_i64;
            return Some(12);
        }
        12 => {
            l.v4 = (l.v2.wrapping_add(360_i64));
            l.v34 = l.v2;
            l.v38 = (l.v2.wrapping_add(626_i64));
            l.v5 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v38))));
            l.v6 = -1_i64;
            return Some(13);
        }
        13 => {
            return Some(if (l.v5 == 0_i64) { 14 } else { 20 });
        }
        14 => {
            l.v6 = l.v38;
            return Some(15);
        }
        15 => {
            return Some(if (l.v37 == 0_i64) { 16 } else { 18 });
        }
        16 => {
            return Some(78);
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v37 = (l.v37 as i64).wrapping_sub(1_i64) as i64;
            l.v2 = (l.v34.wrapping_add(((8_i64.wrapping_mul(l.v6)).wrapping_add(632_i64))));
            return Some(12);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v7 = (l.v4.wrapping_add(24_i64));
            l.v8 = ((l.v4.wrapping_add(16_i64)) as u64);
            l.v9 = (((l.v8 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v8 as i64) >= 4_i64) { 21 } else { 22 });
        }
        21 => {
            l.v8 = (4_i64 as u64);
            return Some(22);
        }
        22 => {
            l.v10 = ((l.v9 as i64).wrapping_neg());
            l.v11 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v4.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v11 as i64) != 0_i64) { 23 } else { 24 });
        }
        23 => {
            l.v10 = (l.v11 as i64);
            return Some(24);
        }
        24 => {
            l.v12 = (((if (l.v10 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v10 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v6 = (l.v6 as i64).wrapping_add(1_i64) as i64;
            l.v5 = (l.v5 as i64).wrapping_sub(24_i64);
            l.v4 = l.v7;
            return Some(if ((l.v12 as i64) == 1_i64) { 13 } else { 25 });
        }
        25 => {
            return Some(if ((l.v12 as i64) != 0_i64) { 26 } else { 28 });
        }
        26 => {
            return Some(15);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v17 = (l.v34.wrapping_add((32_i64.wrapping_mul(l.v6))));
            l.v18 = (l.v17 as i8);
            return Some(match l.v17 {
                0_i64 => 30, /* unrecovered variant at 0xa70600 */
                1_i64 => 32, /* unrecovered variant at 0xa70600 */
                2_i64 => 35, /* unrecovered variant at 0xa70600 */
                3_i64 => 37, /* unrecovered variant at 0xa70600 */
                4_i64 => 47, /* unrecovered variant at 0xa70600 */
                5_i64 => 66, /* unrecovered variant at 0xa70600 */
                _ => 74, /* unrecovered default arm at 0xa70600 */
            });
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(33);
        }
        31 => {
            return Some(32);
        }
        32 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v17.wrapping_add(1_i64)));
            return Some(33);
        }
        33 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v18 as i64));
            return Some(79);
        }
        34 => {
            return Some(35);
        }
        35 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v17.wrapping_add(8_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v18 as i64));
            return Some(79);
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.v3 = (l.v17.wrapping_add(24_i64));
            return Some(if (l.v3 == 0_i64) { 38 } else { 40 });
        }
        38 => {
            l.v29 = 1_i64;
            return Some(42);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xa70600 | source=crates/kr-data/src/weapons.rs:96 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a70600_part1(l: &mut LocalsA70600, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a1bcf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a1bef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v27 = (l.v17.wrapping_add(16_i64));
            l.v28 = malloc(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v17.wrapping_add(24_i64))]); 0_i64 })]);
            return Some(if (l.v28 != 0_i64) { 41 } else { 44 });
        }
        41 => {
            l.v29 = l.v28;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(42);
        }
        42 => {
            let _ = ((0_i64.wrapping_add(1_i64)), l.v3);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v29);
            let _ = ((0_i64.wrapping_add(3_i64)), l.v3);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v18 as i64));
            return Some(79);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(45);
        }
        45 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(74);
        }
        46 => {
            return Some(47);
        }
        47 => {
            let _ = sub_a1bcf0(&[(0_i64.wrapping_add(1_i64)), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v17.wrapping_add(16_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v17.wrapping_add(24_i64))]); 0_i64 })]);
            let _ = ((0_i64.wrapping_add(0_i64)), 4_i64);
            l.v14 = (0_i64.wrapping_add(3_i64));
            return Some(if ((0_i64.wrapping_add(3_i64)) == 0_i64) { 48 } else { 50 });
        }
        48 => {
            return Some(79);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v19 = (0_i64.wrapping_add(2_i64));
            l.v20 = malloc(&[(0_i64.wrapping_mul((0_i64.wrapping_add(3_i64))))]);
            return Some(if (l.v20 != 0_i64) { 51 } else { 64 });
        }
        51 => {
            l.v13 = l.v20;
            l.v21 = (l.v20.wrapping_add(8_i64));
            l.v22 = (l.v19.wrapping_add(24_i64));
            l.v23 = 0_i64;
            return Some(52);
        }
        52 => {
            return Some(if true { 53 } else { 63 });
        }
        53 => {
            l.v25 = (0_i64 as i128);
            return Some(if (((l.v22.wrapping_sub(24_i64)) == 5_i64) && (l.v22 != 0_i64)) { 54 } else { 58 });
        }
        54 => {
            l.v26 = (l.v22.wrapping_sub(2_i64));
            return Some(if (l.v26 == 0_i64) { 55 } else { 57 });
        }
        55 => {
            return Some(69);
        }
        56 => {
            return Some(57);
        }
        57 => {
            let _ = sub_a1bef0(&[0_i64, 0_i64, ({ let _ = (0_i64, [(l.v22.wrapping_sub(1_i64))]); 0_i64 })]);
            l.v24 = (0_i64.wrapping_add(0_i64));
            l.v25 = ((0_i64.wrapping_add(1_i64)) as i128);
            return Some(59);
        }
        58 => {
            l.v24 = 0_i64;
            return Some(59);
        }
        59 => {
            let _ = ((l.v21.wrapping_sub(1_i64)), l.v24);
            let _ = (l.v21, (l.v25 as i64));
            l.v23 = (l.v23 as i64).wrapping_add(1_i64) as i64;
            l.v21 = (l.v21.wrapping_add(24_i64));
            l.v22 = (l.v22 as i64).wrapping_add(4_i64);
            return Some(if (l.v14 == l.v23) { 60 } else { 62 });
        }
        60 => {
            return Some(80);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(52);
        }
        63 => {
            return Some(64);
        }
        64 => {
            let _ = sub_16c973(&[0_i64, (0_i64.wrapping_mul(l.v14))]);
            return Some(45);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(if ((l.v17.wrapping_add(24_i64)) != 0_i64) { 67 } else { 71 });
        }
        67 => {
            l.v30 = (l.v17.wrapping_add(8_i64));
            return Some(if (l.v30 == 0_i64) { 68 } else { 70 });
        }
        68 => {
            return Some(69);
        }
        69 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(70);
        }
        70 => {
            let _ = sub_a1bef0(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v17.wrapping_add(16_i64))]); 0_i64 })]);
            return Some(72);
        }
        71 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            return Some(72);
        }
        72 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v18 as i64));
            return Some(79);
        }
        73 => {
            return Some(74);
        }
        74 => {
            return Some(7);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(78);
        }
        78 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            return Some(79);
        }
        79 => {
            l.v13 = 8_i64;
            l.v14 = 0_i64;
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xa70600 | source=crates/kr-data/src/weapons.rs:96 | blocks=80..82
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a70600_part2(l: &mut LocalsA70600, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v15 = l.v39;
            let _ = (l.v39, l.v14);
            let _ = ((l.v15.wrapping_add(1_i64)), l.v13);
            let _ = ((l.v15.wrapping_add(2_i64)), l.v14);
            let _ = sub_9e0100(&[0_i64]);
            let _ = sub_9e0100(&[0_i64]);
            l._ret = l.v15;
            return None;
        }
        81 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa70600 | size=1063B | source=crates/kr-data/src/weapons.rs:96
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_a70600(mut a1: i64) -> i64 {
    let mut l = LocalsA70600 {
        a1,
        v10: 0_i64,
        v11: 0_i32,
        v12: 0_i8,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v17: 0_i64,
        v18: 0_i8,
        v19: 0_i64,
        v2: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i128,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v33: 0_i128,
        v34: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v5: 0_i64,
        v6: 0_i64,
        v7: 0_i64,
        v8: 0_u64,
        v9: 0_u64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_a70600_part0(&mut l, _pc),
            1 => sub_a70600_part1(&mut l, _pc),
            2 => sub_a70600_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0xa70330 | size=127B | source=crates/kr-data/src/weapons.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_a70330(a1: *mut *mut *mut u64) -> u64 {
    let sub_1726b0 = |_loc: u64| -> ! {
        panic!("called Option::unwrap() on a None value");
    };
    let sub_b5ad10 = |_k: *const u8, _klen: usize, _s: *const u8, _slen: usize, _p: *const u8, _plen: usize| -> *const u8 {
        b"{}".as_ptr()
    };
    let sub_34ea90 = |out: *mut [u64; 3], ptr: *const u8, len: usize| {
        if ptr.is_null() {
            (*out)[0] = 1;
            return;
        }
        match core::str::from_utf8(core::slice::from_raw_parts(ptr, len)) {
            Ok(s) => {
                (*out)[0] = 0;
                (*out)[1] = s.as_ptr() as u64;
                (*out)[2] = s.len() as u64;
            }
            Err(_) => {
                (*out)[0] = 1;
            }
        }
    };

    let slot = *a1;
    let v1 = *slot;
    *slot = core::ptr::null_mut();
    if v1.is_null() {
        sub_1726b0(0);
    }
    let v2 = sub_b5ad10(
        b"data/upgrade_weapons.json".as_ptr(),
        25,
        b"crates/kr-data/src/weapons.rs".as_ptr(),
        29,
        b"../assets/data/upgrade_weapons.json".as_ptr(),
        35,
    );
    let mut v6 = [0u64; 3];
    sub_34ea90(&mut v6, v2, 2);
    let result = if (v6[0] as u8) == 0 { v6[2] } else { 0 };
    let v5 = if (v6[0] as u8) == 0 { v6[1] } else { 1 };
    *v1 = v5;
    *v1.add(1) = result;
    result
}

// evidence=ida-playable | addr=0xa703b0 | size=127B | source=crates/kr-data/src/weapons.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_a703b0(a1: *mut *mut *mut u64) -> u64 {
    let sub_1726b0 = |_loc: u64| -> ! {
        panic!("called Option::unwrap() on a None value");
    };
    let sub_b5ad10 = |_k: *const u8, _klen: usize, _s: *const u8, _slen: usize, _p: *const u8, _plen: usize| -> *const u8 {
        b"{}".as_ptr()
    };
    let sub_34ea90 = |out: *mut [u64; 3], ptr: *const u8, len: usize| {
        if ptr.is_null() {
            (*out)[0] = 1;
            return;
        }
        match core::str::from_utf8(core::slice::from_raw_parts(ptr, len)) {
            Ok(s) => {
                (*out)[0] = 0;
                (*out)[1] = s.as_ptr() as u64;
                (*out)[2] = s.len() as u64;
            }
            Err(_) => {
                (*out)[0] = 1;
            }
        }
    };

    let slot = *a1;
    let v1 = *slot;
    *slot = core::ptr::null_mut();
    if v1.is_null() {
        sub_1726b0(0);
    }
    let v2 = sub_b5ad10(
        b"data/upgrade_weapons.json".as_ptr(),
        25,
        b"crates/kr-data/src/weapons.rs".as_ptr(),
        29,
        b"../assets/data/upgrade_weapons.json".as_ptr(),
        35,
    );
    let mut v6 = [0u64; 3];
    sub_34ea90(&mut v6, v2, 2);
    let result = if (v6[0] as u8) == 0 { v6[2] } else { 0 };
    let v5 = if (v6[0] as u8) == 0 { v6[1] } else { 1 };
    *v1 = v5;
    *v1.add(1) = result;
    result
}

#[cfg(test)]
mod tests_weapons {
    use super::{sub_a309f0, sub_a701f0, sub_a70330, sub_a703b0};

    #[test]
    fn test_a309f0_loads_weapons_table() {
        let mut out = [0u128; 6];
        unsafe {
            let ret = sub_a309f0(out.as_mut_ptr());
            assert_eq!(ret, out.as_mut_ptr());
            assert_ne!(out[0] as u64, 0);
            assert_eq!((out[0] >> 64) as u64, 2);
        }
    }

    #[test]
    fn test_a701f0_loads_upgrade_weapons_table() {
        let mut out = [0u128; 6];
        unsafe {
            let ret = sub_a701f0(out.as_mut_ptr());
            assert_eq!(ret, out.as_mut_ptr());
            assert_ne!(out[0] as u64, 0);
            assert_eq!((out[0] >> 64) as u64, 2);
        }
    }

    #[test]
    fn test_a70330_and_a703b0_populate_slice_pair() {
        for f in [sub_a70330, sub_a703b0] {
            let mut dest = [0u64; 2];
            let mut ptr: *mut u64 = dest.as_mut_ptr();
            let mut p_ptr: *mut *mut u64 = &mut ptr;
            unsafe {
                let len = f(&mut p_ptr);
                assert!(ptr.is_null());
                assert_eq!(len, 2);
                assert_ne!(dest[0], 0);
                assert_eq!(dest[1], 2);
            }
        }
    }

    #[test]
    fn test_a70430_empty_tables_return_null() {
        unsafe {
            assert!(super::sub_a70430(0, 0).is_null());
            assert!(super::sub_a70430(0, 1).is_null());
        }
    }
}

// evidence=ida-playable | addr=0xa70430 | size=459B | source=crates/kr-data/src/weapons.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_a70430(a1: u64, a2: i32) -> *mut u8 {
    use core::sync::atomic::{AtomicI32, Ordering};
    extern "C" {
        fn memcmp(s1: *const core::ffi::c_void, s2: *const core::ffi::c_void, n: usize) -> i32;
    }
    static ONCE_UPGRADE: AtomicI32 = AtomicI32::new(0);
    static ONCE_BASE: AtomicI32 = AtomicI32::new(0);
    static mut UPGRADE_TABLE: (*const u8, u64) = (core::ptr::null(), 0);
    static mut BASE_TABLE: (*const u8, u64) = (core::ptr::null(), 0);
    let sub_225270 = |flag: *const AtomicI32, _v: i32, _ctx: u64, _a: u64, _b: u64| {
        (*flag).store(0, Ordering::Release);
    };

    let (table_ptr, table_len) = if a2 != 0 {
        if ONCE_UPGRADE.load(Ordering::Acquire) != 0 {
            sub_225270(&ONCE_UPGRADE, 1, 0, 0, 0);
        }
        (UPGRADE_TABLE.0, UPGRADE_TABLE.1)
    } else {
        if ONCE_BASE.load(Ordering::Acquire) != 0 {
            sub_225270(&ONCE_BASE, 1, 0, 0, 0);
        }
        (BASE_TABLE.0, BASE_TABLE.1)
    };
    if a1 >= table_len || table_ptr.is_null() {
        return core::ptr::null_mut();
    }
    let entry = table_ptr.add(24usize.wrapping_mul(a1 as usize));
    let mut node = core::ptr::read_unaligned(entry as *const *const u8);
    if node.is_null() {
        return core::ptr::null_mut();
    }
    let mut height = core::ptr::read_unaligned(table_ptr.add(24 * (a1 as usize) + 8) as *const u64);
    let target = b"altSkin";
    loop {
        let keys_base = node.add(360);
        let n_keys = core::ptr::read_unaligned(node.add(626) as *const u16) as usize;
        let mut remaining = 3isize * (8 * n_keys) as isize;
        let mut idx: isize = -1;
        let mut kcur = keys_base;
        let mut cmp: i8;
        let matched = loop {
            if remaining == 0 {
                idx = n_keys as isize;
                break false;
            }
            let next_k = kcur.add(24);
            let klen = core::ptr::read_unaligned(kcur.add(16) as *const u64);
            let diff = (klen as i64) - 7;
            let cmp_len = if klen >= 7 { 7usize } else { klen as usize };
            let mut order = -diff;
            let kptr = core::ptr::read_unaligned(kcur.add(8) as *const *const core::ffi::c_void);
            let mc = memcmp(target.as_ptr() as *const _, kptr, cmp_len);
            if mc != 0 {
                order = mc as i64;
            }
            cmp = ((order > 0) as i8) - ((order < 0) as i8);
            idx += 1;
            remaining -= 24;
            kcur = next_k;
            if cmp != 1 {
                break cmp == 0;
            }
        };
        if !matched {
            if height == 0 {
                return core::ptr::null_mut();
            }
            height -= 1;
            node = core::ptr::read_unaligned(node.add(8 * (idx as usize) + 632) as *const *const u8);
            if node.is_null() {
                return core::ptr::null_mut();
            }
            continue;
        }
        let val_off = 32 * (idx as usize);
        if *node.add(val_off) == 5 {
            return node.add(val_off + 8) as *mut u8;
        }
        return core::ptr::null_mut();
    }
}
