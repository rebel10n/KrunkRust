// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-protocol/src/read.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

#[inline(never)]
fn panic_slice_bounds_172550(start: u64, end: u64, len: u64, _loc: usize) -> ! {
    panic!(
        "slice index {}..{} out of range for slice of length {}",
        start, end, len
    );
}

#[inline(always)]
fn rol2_u16(val: u16, shift: u32) -> u16 {
    val.rotate_left(shift)
}

#[inline(always)]
fn byteswap_u32(val: u32) -> u32 {
    val.swap_bytes()
}

// evidence=ida-playable | addr=0xb781b0 | size=87B | source=crates/kr-protocol/src/read.rs:79
// attributed_module=kr_protocol::read | attr_crate=kr-protocol | attr_source=crates/kr-protocol/src/read.rs:79 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_b781b0(mut a1: i64, mut a2: u64) -> i64 {
    use self::panic_slice_bounds_172550 as sub_172550;
    unsafe {
        let base = a1 as *mut u8;
        let v2: u64 = (base.add(8) as *const u64).read_unaligned();
        let mut v3: u64 = 0;
        if *base.add(24) != 0 || {
            v3 = (base.add(16) as *const u64).read_unaligned();
            v2.wrapping_sub(v3) < a2
        } {
            *base.add(24) = 1;
            (base.add(16) as *mut u64).write_unaligned(v2);
            return 1;
        } else {
            let (v5, overflow) = a2.overflowing_add(v3);
            if overflow || v5 > v2 {
                sub_172550(v3, a2.wrapping_add(v3), v2, 0);
            }
            let data_ptr: u64 = (base as *const u64).read_unaligned();
            let result: i64 = data_ptr.wrapping_add(v3) as i64;
            (base.add(16) as *mut u64).write_unaligned(v5);
            result
        }
    }
}

// evidence=ida-playable | addr=0xb78210 | size=84B | source=crates/kr-protocol/src/read.rs:79
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_b78210(mut a1: i64) -> i16 {
    use self::panic_slice_bounds_172550 as sub_172550;
    use self::rol2_u16 as __ROL2__;
    unsafe {
        let words = a1 as *mut u64;
        let bytes = a1 as *mut u8;
        let v1: u64 = words.add(1).read_unaligned();
        let mut v2: u64 = 0;
        if *bytes.add(24) != 0 || {
            v2 = words.add(2).read_unaligned();
            v1.wrapping_sub(v2) <= 1
        } {
            *bytes.add(24) = 1;
            words.add(2).write_unaligned(v1);
            return 0;
        } else {
            let v4: u64 = v2.wrapping_add(2);
            if v2 > 0xFFFF_FFFF_FFFF_FFFD_u64 || v4 > v1 {
                sub_172550(v2, v4, v1, 0);
            }
            let v5: u64 = words.read_unaligned();
            words.add(2).write_unaligned(v4);
            let raw: u16 = ((v5 as *const u8).add(v2 as usize) as *const u16).read_unaligned();
            __ROL2__(raw, 8) as i16
        }
    }
}

// evidence=ida-playable | addr=0xb78270 | size=81B | source=crates/kr-protocol/src/read.rs:79
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_b78270(mut a1: i64) -> i64 {
    use self::byteswap_u32 as _byteswap_ulong;
    use self::panic_slice_bounds_172550 as sub_172550;
    unsafe {
        let words = a1 as *mut u64;
        let bytes = a1 as *mut u8;
        let v1: u64 = words.add(1).read_unaligned();
        let mut v2: u64 = 0;
        if *bytes.add(24) != 0 || {
            v2 = words.add(2).read_unaligned();
            v1.wrapping_sub(v2) <= 3
        } {
            *bytes.add(24) = 1;
            words.add(2).write_unaligned(v1);
            return 0;
        } else {
            let v4: u64 = v2.wrapping_add(4);
            if v2 > 0xFFFF_FFFF_FFFF_FFFB_u64 || v4 > v1 {
                sub_172550(v2, v4, v1, 0);
            }
            let v5: u64 = words.read_unaligned();
            words.add(2).write_unaligned(v4);
            let raw: u32 = ((v5 as *const u8).add(v2 as usize) as *const u32).read_unaligned();
            _byteswap_ulong(raw) as i64
        }
    }
}

#[inline(never)]
fn panic_try_from_slice_b77720(expected: u64, actual: u64, _loc: usize) -> ! {
    panic!("try_from_slice failed: expected {}, got {}", expected, actual);
}

#[inline(always)]
fn byteswap_u64(val: u64) -> u64 {
    val.swap_bytes()
}

#[inline(always)]
unsafe fn read_slice_pair(reader: i64, len: u64) -> (i64, u64) {
    let base = reader as *const u8;
    let prev_eof = *base.add(24);
    let total = (base.add(8) as *const u64).read_unaligned();
    let prev_pos = (base.add(16) as *const u64).read_unaligned();
    let ptr = sub_b781b0(reader, len);
    let new_eof = *base.add(24);
    let out_len = if prev_eof == 0 && new_eof == 0 && total.wrapping_sub(prev_pos) >= len {
        len
    } else {
        0
    };
    (ptr, out_len)
}

// evidence=ida-playable | addr=0xb77720 | size=1242B | source=crates/kr-protocol/src/read.rs:121
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_b77720(mut a1: i64, mut a2: i64) -> i8 {
    use self::byteswap_u64 as _byteswap_uint64;
    use self::panic_try_from_slice_b77720 as sub_172930;
    use self::read_slice_pair as sub_B781B0;
    use self::sub_b78210 as sub_B78210;
    use self::sub_b78270 as sub_B78270;
    unsafe {
        let out = a1 as *mut u8;
        let reader_bytes = a2 as *mut u8;
        let result: i8;
        if *reader_bytes.add(24) == 1 {
            let v2 = (reader_bytes.add(8) as *const u64).read_unaligned();
            *reader_bytes.add(24) = 1;
            (reader_bytes.add(16) as *mut u64).write_unaligned(v2);
            result = 0;
            *out = result as u8;
            return result;
        }
        let v2 = (reader_bytes.add(8) as *const u64).read_unaligned();
        let v3 = (reader_bytes.add(16) as *const u64).read_unaligned();
        if v3 >= v2 {
            *reader_bytes.add(24) = 1;
            (reader_bytes.add(16) as *mut u64).write_unaligned(v2);
            result = 0;
            *out = result as u8;
            return result;
        }
        let v5 = (reader_bytes as *const u64).read_unaligned();
        (reader_bytes.add(16) as *mut u64).write_unaligned(v3.wrapping_add(1));
        let v6 = *((v5 as *const u8).add(v3 as usize)) as u64;
        if (v6 & 0x80_u64) == 0 {
            (out.add(8) as *mut u64).write_unaligned(v6);
            result = 3;
            *out = result as u8;
            return result;
        }
        if (v6 as u8) < 0x90_u8 {
            (out.add(4) as *mut u32).write_unaligned((v6 & 0x0f_u64) as u32);
            result = 9;
            *out = result as u8;
            return result;
        }
        if (v6 as u8) < 0xa0_u8 {
            (out.add(4) as *mut u32).write_unaligned((v6 & 0x0f_u64) as u32);
            result = 8;
            *out = result as u8;
            return result;
        }
        if (v6 as u8) < 0xc0_u8 {
            let v10 = v6 & 0x1f_u64;
            let (v11, v12) = sub_B781B0(a2, v10);
            (out.add(8) as *mut i64).write_unaligned(v11);
            (out.add(16) as *mut u64).write_unaligned(v12);
            result = 6;
            *out = result as u8;
            return result;
        }
        let _v13 = v6.wrapping_sub(192);
        let tag = v6 as i32;
        if tag == 192 {
            result = 0;
        } else if tag == 194 {
            *out.add(1) = 0;
            result = 1;
        } else if tag == 195 {
            *out.add(1) = 1;
            result = 1;
        } else if tag == 196 {
            let (v46, v31) = sub_B781B0(a2, 1);
            let v32 = if v31 != 0 { *(v46 as *const u8) as u64 } else { 0 };
            let (v52, v53) = sub_B781B0(a2, v32);
            (out.add(8) as *mut i64).write_unaligned(v52);
            (out.add(16) as *mut u64).write_unaligned(v53);
            result = 7;
        } else if tag == 197 {
            let v32 = sub_B78210(a2) as u16 as u64;
            let (v52, v53) = sub_B781B0(a2, v32);
            (out.add(8) as *mut i64).write_unaligned(v52);
            (out.add(16) as *mut u64).write_unaligned(v53);
            result = 7;
        } else if tag == 198 {
            let v32 = sub_B78270(a2) as u32 as u64;
            let (v52, v53) = sub_B781B0(a2, v32);
            (out.add(8) as *mut i64).write_unaligned(v52);
            (out.add(16) as *mut u64).write_unaligned(v53);
            result = 7;
        } else if tag == 199 {
            let (v37, v38) = sub_B781B0(a2, 1);
            let v20 = if v38 != 0 { *(v37 as *const u8) as u64 } else { 0 };
            let (v51, v18) = sub_B781B0(a2, 1);
            let v19 = if v18 != 0 { *(v51 as *const u8) as i8 } else { 0 };
            let (v54, v55) = sub_B781B0(a2, v20);
            *out.add(1) = v19 as u8;
            (out.add(8) as *mut i64).write_unaligned(v54);
            (out.add(16) as *mut u64).write_unaligned(v55);
            result = 10;
        } else if tag == 200 {
            let v20 = sub_B78210(a2) as u16 as u64;
            let (v48, v18) = sub_B781B0(a2, 1);
            let v19 = if v18 != 0 { *(v48 as *const u8) as i8 } else { 0 };
            let (v54, v55) = sub_B781B0(a2, v20);
            *out.add(1) = v19 as u8;
            (out.add(8) as *mut i64).write_unaligned(v54);
            (out.add(16) as *mut u64).write_unaligned(v55);
            result = 10;
        } else if tag == 201 {
            let v20 = sub_B78270(a2) as u32 as u64;
            let (v48, v18) = sub_B781B0(a2, 1);
            let v19 = if v18 != 0 { *(v48 as *const u8) as i8 } else { 0 };
            let (v54, v55) = sub_B781B0(a2, v20);
            *out.add(1) = v19 as u8;
            (out.add(8) as *mut i64).write_unaligned(v54);
            (out.add(16) as *mut u64).write_unaligned(v55);
            result = 10;
        } else if tag == 202 {
            let v47 = sub_B78270(a2) as i32;
            (out.add(4) as *mut i32).write_unaligned(v47);
            result = 4;
        } else if tag == 203 {
            let (v24, v15) = sub_B781B0(a2, 8);
            let v25 = if v15 < 8 {
                0
            } else if v15 == 8 {
                _byteswap_uint64((v24 as *const u64).read_unaligned())
            } else {
                sub_172930(8, v15, 0)
            };
            (out.add(8) as *mut u64).write_unaligned(v25);
            result = 5;
        } else if tag == 204 {
            let (v33, v34) = sub_B781B0(a2, 1);
            let val = if v34 == 0 { 0 } else { *(v33 as *const u8) as u64 };
            (out.add(8) as *mut u64).write_unaligned(val);
            result = 3;
        } else if tag == 205 {
            let v21 = sub_B78210(a2) as u16 as u64;
            (out.add(8) as *mut u64).write_unaligned(v21);
            result = 3;
        } else if tag == 206 {
            let v21 = sub_B78270(a2) as u32 as u64;
            (out.add(8) as *mut u64).write_unaligned(v21);
            result = 3;
        } else if tag == 207 {
            let (v43, v15) = sub_B781B0(a2, 8);
            let val = if v15 < 8 {
                0
            } else if v15 == 8 {
                _byteswap_uint64((v43 as *const u64).read_unaligned())
            } else {
                sub_172930(8, v15, 0)
            };
            (out.add(8) as *mut u64).write_unaligned(val);
            result = 3;
        } else if tag == 208 {
            let (v44, v45) = sub_B781B0(a2, 1);
            let val = if v45 == 0 { 0 } else { *(v44 as *const i8) as i64 };
            (out.add(8) as *mut i64).write_unaligned(val);
            result = 2;
        } else if tag == 209 {
            let val = sub_B78210(a2) as i64;
            (out.add(8) as *mut i64).write_unaligned(val);
            result = 2;
        } else if tag == 210 {
            let val = sub_B78270(a2) as i32 as i64;
            (out.add(8) as *mut i64).write_unaligned(val);
            result = 2;
        } else if tag == 211 {
            let (v14, v15) = sub_B781B0(a2, 8);
            let val = if v15 < 8 {
                0
            } else if v15 == 8 {
                _byteswap_uint64((v14 as *const u64).read_unaligned())
            } else {
                sub_172930(8, v15, 0)
            };
            (out.add(8) as *mut u64).write_unaligned(val);
            result = 2;
        } else if tag == 212 {
            let (v28, v18) = sub_B781B0(a2, 1);
            let v19 = if v18 != 0 { *(v28 as *const i8) } else { 0 };
            let (v54, v55) = sub_B781B0(a2, 1);
            *out.add(1) = v19 as u8;
            (out.add(8) as *mut i64).write_unaligned(v54);
            (out.add(16) as *mut u64).write_unaligned(v55);
            result = 10;
        } else if tag == 213 {
            let (v49, v18) = sub_B781B0(a2, 1);
            let v19 = if v18 != 0 { *(v49 as *const i8) } else { 0 };
            let (v54, v55) = sub_B781B0(a2, 2);
            *out.add(1) = v19 as u8;
            (out.add(8) as *mut i64).write_unaligned(v54);
            (out.add(16) as *mut u64).write_unaligned(v55);
            result = 10;
        } else if tag == 214 {
            let (v17, v18) = sub_B781B0(a2, 1);
            let v19 = if v18 != 0 { *(v17 as *const i8) } else { 0 };
            let (v54, v55) = sub_B781B0(a2, 4);
            *out.add(1) = v19 as u8;
            (out.add(8) as *mut i64).write_unaligned(v54);
            (out.add(16) as *mut u64).write_unaligned(v55);
            result = 10;
        } else if tag == 215 {
            let (v27, v18) = sub_B781B0(a2, 1);
            let v19 = if v18 != 0 { *(v27 as *const i8) } else { 0 };
            let (v54, v55) = sub_B781B0(a2, 8);
            *out.add(1) = v19 as u8;
            (out.add(8) as *mut i64).write_unaligned(v54);
            (out.add(16) as *mut u64).write_unaligned(v55);
            result = 10;
        } else if tag == 216 {
            let (v23, v18) = sub_B781B0(a2, 1);
            let v19 = if v18 != 0 { *(v23 as *const i8) } else { 0 };
            let (v54, v55) = sub_B781B0(a2, 16);
            *out.add(1) = v19 as u8;
            (out.add(8) as *mut i64).write_unaligned(v54);
            (out.add(16) as *mut u64).write_unaligned(v55);
            result = 10;
        } else if tag == 217 {
            let (v35, v4) = sub_B781B0(a2, 1);
            let v10 = if v4 != 0 { *(v35 as *const u8) as u64 } else { 0 };
            let (v11, v12) = sub_B781B0(a2, v10);
            (out.add(8) as *mut i64).write_unaligned(v11);
            (out.add(16) as *mut u64).write_unaligned(v12);
            result = 6;
        } else if tag == 218 {
            let v10 = sub_B78210(a2) as u16 as u64;
            let (v11, v12) = sub_B781B0(a2, v10);
            (out.add(8) as *mut i64).write_unaligned(v11);
            (out.add(16) as *mut u64).write_unaligned(v12);
            result = 6;
        } else if tag == 219 {
            let v10 = sub_B78270(a2) as u32 as u64;
            let (v11, v12) = sub_B781B0(a2, v10);
            (out.add(8) as *mut i64).write_unaligned(v11);
            (out.add(16) as *mut u64).write_unaligned(v12);
            result = 6;
        } else if tag == 220 {
            let v26 = sub_B78210(a2) as u16 as u32;
            (out.add(4) as *mut u32).write_unaligned(v26);
            result = 8;
        } else if tag == 221 {
            let v26 = sub_B78270(a2) as u32;
            (out.add(4) as *mut u32).write_unaligned(v26);
            result = 8;
        } else if tag == 222 {
            let v29 = sub_B78210(a2) as u16 as u32;
            (out.add(4) as *mut u32).write_unaligned(v29);
            result = 9;
        } else if tag == 223 {
            let v29 = sub_B78270(a2) as u32;
            (out.add(4) as *mut u32).write_unaligned(v29);
            result = 9;
        } else if (v6 as u8) > 0xdf_u8 {
            let val = (v6 as u8 as i8) as i64;
            (out.add(8) as *mut i64).write_unaligned(val);
            result = 2;
        } else {
            *reader_bytes.add(24) = 1;
            (reader_bytes.add(16) as *mut u64).write_unaligned(v2);
            result = 0;
        }
        *out = result as u8;
        result
    }
}

// split-locals | addr=0xb77c00 | source=crates/kr-protocol/src/read.rs:? | blocks=109 | chunks=3
#[allow(dead_code)]
struct LocalsB77C00 {
    a1: i64,
    a2: i64,
    a3: i64,
    dest: i64,
    n: u64,
    result: i64,
    src: i64,
    v10: i64,
    v11: i64,
    v12: u64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i8,
    v22: i64,
    v23: i64,
    v24: u64,
    v25: u64,
    v26: u64,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: i64,
    v30: i64,
    v31: i128,
    v32: i128,
    v33: i128,
    v34: i64,
    v35: i64,
    v36: i128,
    v37: i64,
    v38: f64,
    v39: u32,
    v40: u32,
    v41: i64,
    v42: i64,
    v43: u64,
    v44: i64,
    v45: i64,
    v46: u64,
    v47: i64,
    v48: i64,
    v49: i64,
    v50: i64,
    v51: u64,
    v52: i64,
    v55: i128,
    v57: i64,
    v6: u64,
    v7: u64,
    v8: bool,
    v9: u64,
    _ret: i64,
}

// split-helper 1/3 | addr=0xb77c00 | source=crates/kr-protocol/src/read.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b77c00_part0(l: &mut LocalsB77C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_140b770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30b8b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            return Some(match l.a3 {
                0_i64 => 2, /* unrecovered variant at 0xb77c00 */
                1_i64 => 4, /* unrecovered variant at 0xb77c00 */
                2_i64 => 6, /* unrecovered variant at 0xb77c00 */
                3_i64 => 8, /* unrecovered variant at 0xb77c00 */
                4_i64 => 11, /* unrecovered variant at 0xb77c00 */
                5_i64 => 13, /* unrecovered variant at 0xb77c00 */
                6_i64 => 15, /* unrecovered variant at 0xb77c00 */
                7_i64 => 43, /* unrecovered variant at 0xb77c00 */
                8_i64 => 54, /* unrecovered variant at 0xb77c00 */
                9_i64 => 75, /* unrecovered variant at 0xb77c00 */
                10_i64 => 96, /* unrecovered variant at 0xb77c00 */
                _ => 108, /* unrecovered default arm at 0xb77c00 */
            });
        }
        1 => {
            return Some(2);
        }
        2 => {
            l.result = -9223372036854775808_i64;
            return Some(106);
        }
        3 => {
            return Some(4);
        }
        4 => {
            let _ = ((l.a1.wrapping_add(8_i64)), (l.a3.wrapping_add(1_i64)));
            l.result = -9223372036854775807_i64;
            return Some(106);
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v12 = ((l.a3.wrapping_add(8_i64)) as u64);
            let _ = ((l.a1.wrapping_add(8_i64)), ((l.v12 as i64).wrapping_shr((63_i64 as u32))));
            return Some(9);
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v12 = ((l.a3.wrapping_add(8_i64)) as u64);
            let _ = ((l.a1.wrapping_add(8_i64)), 0_i64);
            return Some(9);
        }
        9 => {
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v12 as i64));
            l.result = -9223372036854775806_i64;
            return Some(106);
        }
        10 => {
            return Some(11);
        }
        11 => {
            let _ = ((l.a1.wrapping_add(8_i64)), (l.a3.wrapping_add(4_i64)));
            l.result = -9223372036854775805_i64;
            return Some(106);
        }
        12 => {
            return Some(13);
        }
        13 => {
            let _ = ((l.a1.wrapping_add(8_i64)), (l.a3.wrapping_add(8_i64)));
            l.result = -9223372036854775804_i64;
            return Some(106);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v16 = l.a1;
            l.v17 = (l.a3.wrapping_add(8_i64));
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            l.v18 = (l.a3.wrapping_add(16_i64));
            l.result = sub_34ea90(&[l.v52, l.v17, l.v18]);
            return Some(if ((l.v52.wrapping_add(0_i64)) == 0_i64) { 16 } else { 27 });
        }
        16 => {
            l.v13 = (l.n as i64);
            return Some(if (((l.n as i64) & -9223372036854775808_i64) != 0_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(18);
        }
        18 => {
            let _ = sub_16c9a0(&[l.a1, l.a2, l.a3]);
            return Some(19);
        }
        19 => {
            return Some(if ((l.n as i64) != 0_i64) { 20 } else { 25 });
        }
        20 => {
            l.v7 = (l.src as u64);
            l.v37 = sub_308640(&[(l.n as i64), 1_i64]);
            return Some(if (l.v37 == 0_i64) { 21 } else { 23 });
        }
        21 => {
            return Some(39);
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v20 = l.v37;
            l.result = memcpy(&[l.v37, (l.v7 as i64), l.v13]);
            l.v7 = (l.v13 as u64);
            return Some(29);
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v20 = (0_i64.wrapping_add(1_i64));
            l.v13 = 0_i64;
            return Some(36);
        }
        26 => {
            return Some(27);
        }
        27 => {
            l.result = sub_30b8b0(&[l.v49, l.v17, l.v18, l.v19]);
            l.v13 = l.v49;
            l.v3 = l.v50;
            l.v7 = ((l.v51 as i64) as u64);
            return Some(if (l.v49 != -1_i64) { 28 } else { 31 });
        }
        28 => {
            l.v20 = l.v50;
            return Some(29);
        }
        29 => {
            let _ = (l.v16, -1_i64);
            let _ = ((l.v16.wrapping_add(1_i64)), l.v13);
            let _ = ((l.v16.wrapping_add(2_i64)), l.v20);
            let _ = ((l.v16.wrapping_add(3_i64)), (l.v7 as i64));
            l._ret = l.result;
            return None;
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.result = sub_140b770(&[(l.v55 as i64), (l.v51 as i64)]);
            l.v13 = ((l.v55 as i64).wrapping_add(1_i64));
            return Some(if ((l.v55 as i64) != 1_i64) { 32 } else { 38 });
        }
        32 => {
            l.v20 = (l.dest.wrapping_add(0_i64));
            return Some(if ((l.v7 as i64) != 0_i64) { 33 } else { 35 });
        }
        33 => {
            l.result = memcpy(&[(l.dest.wrapping_add(0_i64)), l.v3, (l.v7 as i64)]);
            return Some(29);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v7 = (0_i64 as u64);
            return Some(29);
        }
        37 => {
            return Some(38);
        }
        38 => {
            let _ = sub_16c973(&[((l.v55 as i64).wrapping_add(1_i64)), (l.dest.wrapping_add(0_i64))]);
            return Some(39);
        }
        39 => {
            let _ = sub_16c973(&[1_i64, l.v13]);
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xb77c00 | source=crates/kr-protocol/src/read.rs:? | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b77c00_part1(l: &mut LocalsB77C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1abb30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b77720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b77c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b781b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = sub_16c973(&[8_i64, l.v3]);
            return Some(41);
        }
        41 => {
            l.v38 = (sub_16c973(&[8_i64, (l.v7 as i64)]) as f64);
            l._ret = sub_b781b0(&[(l.v38 as i64)]);
            return None;
        }
        42 => {
            return Some(43);
        }
        43 => {
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            l.v13 = (l.a3.wrapping_add(16_i64));
            return Some(if (l.v13 < 0_i64) { 44 } else { 46 });
        }
        44 => {
            return Some(18);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(if (l.v13 != 0_i64) { 47 } else { 51 });
        }
        47 => {
            l.v3 = l.a1;
            l.v7 = ((l.a3.wrapping_add(8_i64)) as u64);
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            l.v14 = malloc(&[(l.a3.wrapping_add(16_i64))]);
            return Some(if (l.v14 == 0_i64) { 48 } else { 50 });
        }
        48 => {
            return Some(39);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v15 = l.v14;
            let _ = memcpy(&[l.v14, (l.v7 as i64), l.v13]);
            l.a1 = l.v3;
            return Some(52);
        }
        51 => {
            l.v15 = 1_i64;
            return Some(52);
        }
        52 => {
            let _ = ((l.a1.wrapping_add(8_i64)), l.v13);
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            let _ = ((l.a1.wrapping_add(16_i64)), l.v15);
            // field: DemoFrame::payload_len (usize @ +24)
            let _ = ((l.a1.wrapping_add(24_i64)), l.v13);
            l.result = -9223372036854775802_i64;
            return Some(106);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v42 = l.a1;
            l.v24 = ((l.a2.wrapping_add(8_i64)) as u64);
            l.v25 = (0_i64 as u64);
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            l.v8 = ((if ((l.v24 as i64) < (l.a2.wrapping_add(16_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            l.v26 = (((l.v24 as i64).wrapping_sub((l.a2.wrapping_add(16_i64)))) as u64);
            return Some(if (!((l.v8 as i64) != 0_i64)) { 55 } else { 56 });
        }
        55 => {
            l.v25 = ((l.v26 as i64) as u64);
            return Some(56);
        }
        56 => {
            l.v40 = ((l.a3.wrapping_add(4_i64)) as u32);
            return Some(if ((l.v25 as i64) >= (l.v40 as i64)) { 57 } else { 58 });
        }
        57 => {
            l.v25 = ((l.a3.wrapping_add(4_i64)) as u64);
            return Some(58);
        }
        58 => {
            return Some(if ((l.v25 as i64) != 0_i64) { 59 } else { 63 });
        }
        59 => {
            l.v7 = ((40_i64.wrapping_mul((l.v25 as i64))) as u64);
            l.v27 = malloc(&[(40_i64.wrapping_mul((l.v25 as i64)))]);
            return Some(if (l.v27 == 0_i64) { 60 } else { 62 });
        }
        60 => {
            return Some(41);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v28 = l.v27;
            return Some(64);
        }
        63 => {
            l.v28 = 8_i64;
            return Some(64);
        }
        64 => {
            l.v43 = ((l.v25 as i64) as u64);
            l.v44 = l.v28;
            l.v45 = 0_i64;
            return Some(if (((l.v40 as i64) != 0_i64) && ((l.a2.wrapping_add(24_i64)) == 0_i64)) { 65 } else { 73 });
        }
        65 => {
            l.v34 = 1_i64;
            l.v35 = 0_i64;
            return Some(66);
        }
        66 => {
            let _ = sub_b77720(&[l.v49, l.a2]);
            let _ = sub_b77c00(&[(l.v55 as i64), l.a2, l.v49]);
            return Some(if ((l.v34.wrapping_sub(1_i64)) == (l.v43 as i64)) { 67 } else { 68 });
        }
        67 => {
            let _ = sub_1abb30(&[(l.v43 as i64)]);
            l.v28 = l.v44;
            return Some(68);
        }
        68 => {
            // field: DemoFrame::events_cap (usize @ +32)
            let _ = ((l.v28.wrapping_add((l.v35.wrapping_add(32_i64)))), (l.v57.wrapping_add(0_i64)));
            l.v36 = ((l.v55 as i64) as i128);
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            let _ = ((l.v28.wrapping_add((l.v35.wrapping_add(16_i64)))), l.dest);
            let _ = ((l.v28.wrapping_add(l.v35)), (l.v36 as i64));
            l.v45 = l.v34;
            return Some(if ((l.v40 as i64) <= l.v34) { 69 } else { 71 });
        }
        69 => {
            return Some(72);
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v34 = (l.v34 as i64).wrapping_add(1_i64) as i64;
            l.v35 = (l.v35 as i64).wrapping_add(40_i64);
            return Some(if ((l.a2.wrapping_add(24_i64)) == 0_i64) { 66 } else { 72 });
        }
        72 => {
            return Some(73);
        }
        73 => {
            let _ = ((l.v42.wrapping_add(3_i64)), l.v45);
            let _ = ((l.v42.wrapping_add(1_i64)), (l.v43 as i64));
            let _ = ((l.v42.wrapping_add(2_i64)), l.v44);
            let _ = (l.v42, -9223372036854775801_i64);
            l._ret = -9223372036854775801_i64;
            return None;
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v41 = l.a1;
            l.v6 = ((l.a2.wrapping_add(8_i64)) as u64);
            l.v7 = (0_i64 as u64);
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            l.v8 = ((if ((l.v6 as i64) < (l.a2.wrapping_add(16_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            l.v9 = (((l.v6 as i64).wrapping_sub((l.a2.wrapping_add(16_i64)))) as u64);
            return Some(if (!((l.v8 as i64) != 0_i64)) { 76 } else { 77 });
        }
        76 => {
            l.v7 = ((l.v9 as i64) as u64);
            return Some(77);
        }
        77 => {
            l.v39 = ((l.a3.wrapping_add(4_i64)) as u32);
            return Some(if ((l.v7 as i64) >= (l.v39 as i64)) { 78 } else { 79 });
        }
        78 => {
            l.v7 = ((l.a3.wrapping_add(4_i64)) as u64);
            return Some(79);
        }
        79 => {
            return Some(if ((l.v7 as i64) != 0_i64) { 80 } else { 84 });
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xb77c00 | source=crates/kr-protocol/src/read.rs:? | blocks=80..109
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b77c00_part2(l: &mut LocalsB77C00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1abba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b77720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b77c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v3 = (80_i64.wrapping_mul((l.v7 as i64)));
            l.v10 = malloc(&[(80_i64.wrapping_mul((l.v7 as i64)))]);
            return Some(if (l.v10 == 0_i64) { 81 } else { 83 });
        }
        81 => {
            return Some(40);
        }
        82 => {
            return Some(83);
        }
        83 => {
            l.v11 = l.v10;
            return Some(85);
        }
        84 => {
            l.v11 = 8_i64;
            return Some(85);
        }
        85 => {
            l.v46 = ((l.v7 as i64) as u64);
            l.v47 = l.v11;
            l.v48 = 0_i64;
            return Some(if (((l.v39 as i64) != 0_i64) && ((l.a2.wrapping_add(24_i64)) == 0_i64)) { 86 } else { 94 });
        }
        86 => {
            l.v29 = 1_i64;
            l.v30 = 0_i64;
            return Some(87);
        }
        87 => {
            let _ = sub_b77720(&[l.v52, l.a2]);
            let _ = sub_b77c00(&[(l.v55 as i64), l.a2, l.v52]);
            let _ = sub_b77720(&[l.v49, l.a2]);
            let _ = sub_b77c00(&[(l.v57.wrapping_add(1_i64)), l.a2, l.v49]);
            return Some(if ((l.v29.wrapping_sub(1_i64)) == (l.v46 as i64)) { 88 } else { 89 });
        }
        88 => {
            let _ = sub_1abba0(&[(l.v46 as i64)]);
            l.v11 = l.v47;
            return Some(89);
        }
        89 => {
            // field: DemoFrame::delta_time (f64 @ +64)
            let _ = ((l.v11.wrapping_add((l.v30.wrapping_add(64_i64)))), (l.v57.wrapping_add(4_i64)));
            l.v31 = ((l.v55 as i64) as i128);
            l.v32 = (l.dest as i128);
            l.v33 = (l.v57 as i128);
            // field: DemoFrame::events_len (usize @ +48)
            let _ = ((l.v11.wrapping_add((l.v30.wrapping_add(48_i64)))), (l.v57.wrapping_add(2_i64)));
            // field: DemoFrame::events_cap (usize @ +32)
            let _ = ((l.v11.wrapping_add((l.v30.wrapping_add(32_i64)))), (l.v33 as i64));
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            let _ = ((l.v11.wrapping_add((l.v30.wrapping_add(16_i64)))), (l.v32 as i64));
            let _ = ((l.v11.wrapping_add(l.v30)), (l.v31 as i64));
            l.v48 = l.v29;
            return Some(if ((l.v39 as i64) <= l.v29) { 90 } else { 92 });
        }
        90 => {
            return Some(93);
        }
        91 => {
            return Some(92);
        }
        92 => {
            l.v29 = (l.v29 as i64).wrapping_add(1_i64) as i64;
            l.v30 = (l.v30 as i64).wrapping_add(80_i64);
            return Some(if ((l.a2.wrapping_add(24_i64)) == 0_i64) { 87 } else { 93 });
        }
        93 => {
            return Some(94);
        }
        94 => {
            let _ = ((l.v41.wrapping_add(3_i64)), l.v48);
            let _ = ((l.v41.wrapping_add(1_i64)), (l.v46 as i64));
            let _ = ((l.v41.wrapping_add(2_i64)), l.v47);
            let _ = (l.v41, -9223372036854775800_i64);
            l._ret = -9223372036854775800_i64;
            return None;
        }
        95 => {
            return Some(96);
        }
        96 => {
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            l.v13 = (l.a3.wrapping_add(16_i64));
            return Some(if (l.v13 < 0_i64) { 97 } else { 99 });
        }
        97 => {
            return Some(18);
        }
        98 => {
            return Some(99);
        }
        99 => {
            l.v21 = ((l.a3.wrapping_add(1_i64)) as i8);
            return Some(if (l.v13 != 0_i64) { 100 } else { 104 });
        }
        100 => {
            l.v3 = l.a1;
            l.v7 = ((l.a3.wrapping_add(8_i64)) as u64);
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            l.v22 = malloc(&[(l.a3.wrapping_add(16_i64))]);
            return Some(if (l.v22 == 0_i64) { 101 } else { 103 });
        }
        101 => {
            return Some(39);
        }
        102 => {
            return Some(103);
        }
        103 => {
            l.v23 = l.v22;
            let _ = memcpy(&[l.v22, (l.v7 as i64), l.v13]);
            l.a1 = l.v3;
            return Some(105);
        }
        104 => {
            l.v23 = 1_i64;
            return Some(105);
        }
        105 => {
            // field: DemoFrame::events_cap (usize @ +32)
            let _ = ((l.a1.wrapping_add(32_i64)), (l.v21 as i64));
            let _ = ((l.a1.wrapping_add(8_i64)), l.v13);
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            let _ = ((l.a1.wrapping_add(16_i64)), l.v23);
            // field: DemoFrame::payload_len (usize @ +24)
            let _ = ((l.a1.wrapping_add(24_i64)), l.v13);
            l.result = -9223372036854775799_i64;
            return Some(106);
        }
        106 => {
            let _ = (l.a1, l.result);
            l._ret = l.result;
            return None;
        }
        107 => {
            return Some(108);
        }
        108 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xb77c00 | size=1448B | source=crates/kr-protocol/src/read.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_b77c00(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut l = LocalsB77C00 {
        a1,
        a2,
        a3,
        dest: 0_i64,
        n: 0_u64,
        result: 0_i64,
        src: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_u64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i8,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_u64,
        v25: 0_u64,
        v26: 0_u64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i128,
        v32: 0_i128,
        v33: 0_i128,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i128,
        v37: 0_i64,
        v38: 0.0_f64,
        v39: 0_u32,
        v40: 0_u32,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_u64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_u64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v50: 0_i64,
        v51: 0_u64,
        v52: 0_i64,
        v55: 0_i128,
        v57: 0_i64,
        v6: 0_u64,
        v7: 0_u64,
        v8: false,
        v9: 0_u64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_b77c00_part0(&mut l, _pc),
            1 => sub_b77c00_part1(&mut l, _pc),
            2 => sub_b77c00_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

#[cfg(test)]
mod lifted_read_tests {
    use super::{sub_b77720, sub_b781b0, sub_b78210, sub_b78270};

    #[repr(C)]
    struct RawReader {
        ptr: *const u8,
        len: usize,
        pos: usize,
        eof: u8,
    }

    #[test]
    fn test_b781b0_reads_slice_and_handles_eof() {
        let buf = [0x11u8, 0x22, 0x33, 0x44, 0x55];
        let mut r = RawReader {
            ptr: buf.as_ptr(),
            len: buf.len(),
            pos: 0,
            eof: 0,
        };
        let p1 = sub_b781b0(&mut r as *mut RawReader as i64, 2);
        assert_eq!(p1, buf.as_ptr() as i64);
        assert_eq!(r.pos, 2);
        assert_eq!(r.eof, 0);

        let p2 = sub_b781b0(&mut r as *mut RawReader as i64, 3);
        assert_eq!(p2, unsafe { buf.as_ptr().add(2) } as i64);
        assert_eq!(r.pos, 5);
        assert_eq!(r.eof, 0);

        // Request past end sets eof=1, pos=len, returns 1
        let p3 = sub_b781b0(&mut r as *mut RawReader as i64, 1);
        assert_eq!(p3, 1);
        assert_eq!(r.pos, 5);
        assert_eq!(r.eof, 1);
    }

    #[test]
    fn test_b78210_reads_u16_be_and_eof() {
        let buf = [0x12u8, 0x34, 0xAB, 0xCD, 0xEF];
        let mut r = RawReader {
            ptr: buf.as_ptr(),
            len: buf.len(),
            pos: 0,
            eof: 0,
        };
        assert_eq!(sub_b78210(&mut r as *mut RawReader as i64) as u16, 0x1234);
        assert_eq!(r.pos, 2);
        assert_eq!(sub_b78210(&mut r as *mut RawReader as i64) as u16, 0xABCD);
        assert_eq!(r.pos, 4);
        // Only 1 byte left -> eof=1, pos=len, returns 0
        assert_eq!(sub_b78210(&mut r as *mut RawReader as i64), 0);
        assert_eq!(r.pos, 5);
        assert_eq!(r.eof, 1);
    }

    #[test]
    fn test_b78270_reads_u32_be_and_eof() {
        let buf = [0xDEu8, 0xAD, 0xBE, 0xEF, 0x01, 0x02];
        let mut r = RawReader {
            ptr: buf.as_ptr(),
            len: buf.len(),
            pos: 0,
            eof: 0,
        };
        assert_eq!(sub_b78270(&mut r as *mut RawReader as i64), 0xDEAD_BEEF_i64);
        assert_eq!(r.pos, 4);
        assert_eq!(r.eof, 0);
        // Only 2 bytes left -> eof=1, pos=len, returns 0
        assert_eq!(sub_b78270(&mut r as *mut RawReader as i64), 0);
        assert_eq!(r.pos, 6);
        assert_eq!(r.eof, 1);
    }

    #[test]
    fn test_b77720_decodes_msgpack_scalars_and_containers() {
        let buf: &[u8] = &[
            0x2a, // pos fixint 42 -> tag 3
            0xe0, // neg fixint -32 -> tag 2
            0xc0, // nil -> tag 0
            0xc2, // false -> tag 1
            0xc3, // true -> tag 1
            0x83, // fixmap(3) -> tag 9
            0x94, // fixarray(4) -> tag 8
            0xa3, b'a', b'b', b'c', // fixstr("abc") -> tag 6
            0xcc, 0xfe, // uint8 254 -> tag 3
            0xcd, 0x12, 0x34, // uint16 0x1234 -> tag 3
            0xd0, 0xfe, // int8 -2 -> tag 2
            0xca, 0x3f, 0x80, 0x00, 0x00, // f32 1.0 -> tag 4
            0xcb, 0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // f64 2.0 -> tag 5
            0xc4, 0x02, 0xaa, 0xbb, // bin8 len 2 -> tag 7
            0xd4, 0x05, 0x99, // fixext1 type 5 -> tag 10
        ];
        let mut r = RawReader {
            ptr: buf.as_ptr(),
            len: buf.len(),
            pos: 0,
            eof: 0,
        };
        let rptr = &mut r as *mut RawReader as i64;
        let mut out = [0u8; 24];
        let optr = out.as_mut_ptr() as i64;

        let read_u64 = |b: &[u8]| u64::from_le_bytes(b[8..16].try_into().unwrap());
        let read_i64 = |b: &[u8]| i64::from_le_bytes(b[8..16].try_into().unwrap());
        let read_u32 = |b: &[u8]| u32::from_le_bytes(b[4..8].try_into().unwrap());
        let read_len = |b: &[u8]| u64::from_le_bytes(b[16..24].try_into().unwrap());

        assert_eq!(sub_b77720(optr, rptr), 3);
        assert_eq!(read_u64(&out), 42);

        assert_eq!(sub_b77720(optr, rptr), 2);
        assert_eq!(read_i64(&out), -32);

        assert_eq!(sub_b77720(optr, rptr), 0);

        assert_eq!(sub_b77720(optr, rptr), 1);
        assert_eq!(out[1], 0);
        assert_eq!(sub_b77720(optr, rptr), 1);
        assert_eq!(out[1], 1);

        assert_eq!(sub_b77720(optr, rptr), 9);
        assert_eq!(read_u32(&out), 3);

        assert_eq!(sub_b77720(optr, rptr), 8);
        assert_eq!(read_u32(&out), 4);

        assert_eq!(sub_b77720(optr, rptr), 6);
        assert_eq!(read_len(&out), 3);
        let s_ptr = read_u64(&out) as *const u8;
        assert_eq!(unsafe { core::slice::from_raw_parts(s_ptr, 3) }, b"abc");

        assert_eq!(sub_b77720(optr, rptr), 3);
        assert_eq!(read_u64(&out), 0xfe);

        assert_eq!(sub_b77720(optr, rptr), 3);
        assert_eq!(read_u64(&out), 0x1234);

        assert_eq!(sub_b77720(optr, rptr), 2);
        assert_eq!(read_i64(&out), -2);

        assert_eq!(sub_b77720(optr, rptr), 4);
        assert_eq!(f32::from_bits(read_u32(&out)), 1.0f32);

        assert_eq!(sub_b77720(optr, rptr), 5);
        assert_eq!(f64::from_bits(read_u64(&out)), 2.0f64);

        assert_eq!(sub_b77720(optr, rptr), 7);
        assert_eq!(read_len(&out), 2);
        let b_ptr = read_u64(&out) as *const u8;
        assert_eq!(unsafe { core::slice::from_raw_parts(b_ptr, 2) }, &[0xaa, 0xbb]);

        assert_eq!(sub_b77720(optr, rptr), 10);
        assert_eq!(out[1], 5);
        assert_eq!(read_len(&out), 1);

        // Past end sets eof=1 and returns nil (0)
        assert_eq!(sub_b77720(optr, rptr), 0);
        assert_eq!(r.eof, 1);
    }
}
