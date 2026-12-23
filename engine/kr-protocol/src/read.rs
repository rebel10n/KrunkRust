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

// split-locals | addr=0xb77720 | source=crates/kr-protocol/src/read.rs:121 | blocks=161 | chunks=5
#[allow(dead_code)]
struct LocalsB77720 {
    a1: i64,
    a2: i64,
    result: i8,
    v10: u64,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: u64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i8,
    v2: u64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: u64,
    v26: i32,
    v27: i64,
    v28: i64,
    v29: i32,
    v3: u64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: u64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i32,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v6: u64,
    v8: i64,
    v9: i64,
    _ret: i8,
}

// split-helper 1/5 | addr=0xb77720 | source=crates/kr-protocol/src/read.rs:121 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b77720_part0(l: &mut LocalsB77720, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_b781b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b78210 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b78270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            return Some(if ((l.a2.wrapping_add(24_i64)) == 1_i64) { 1 } else { 4 });
        }
        1 => {
            l.v2 = ((l.a2.wrapping_add(1_i64)) as u64);
            return Some(2);
        }
        2 => {
            // field: DemoFrame::payload_len (usize @ +24)
            let _ = ((l.a2.wrapping_add(24_i64)), 1_i64);
            let _ = ((l.a2.wrapping_add(2_i64)), (l.v2 as i64));
            l.result = (0_i64 as i8);
            return Some(159);
        }
        3 => {
            return Some(4);
        }
        4 => {
            l.v2 = ((l.a2.wrapping_add(1_i64)) as u64);
            l.v3 = ((l.a2.wrapping_add(2_i64)) as u64);
            return Some(if ((l.v3 as i64) >= (l.v2 as i64)) { 5 } else { 7 });
        }
        5 => {
            return Some(2);
        }
        6 => {
            return Some(7);
        }
        7 => {
            l.v4 = (((l.v3 as i64).wrapping_add(1_i64)) as u64);
            l.v5 = l.a2;
            let _ = ((l.a2.wrapping_add(2_i64)), ((l.v3 as i64).wrapping_add(1_i64)));
            l.v6 = ((l.v5.wrapping_add((l.v3 as i64))) as u64);
            return Some(if (((l.v6 as i64) & 128_i64) == 0_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(79);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(if ((l.v6 as i64) < 144_i64) { 11 } else { 13 });
        }
        11 => {
            let _ = ((l.a1.wrapping_add(4_i64)), ((l.v6 as i64) & 15_i64));
            l.result = (9_i64 as i8);
            return Some(159);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(if ((l.v6 as i64) < 160_i64) { 14 } else { 16 });
        }
        14 => {
            let _ = ((l.a1.wrapping_add(4_i64)), ((l.v6 as i64) & 15_i64));
            l.result = (8_i64 as i8);
            return Some(159);
        }
        15 => {
            return Some(16);
        }
        16 => {
            l.v8 = l.a1;
            return Some(if ((l.v6 as i64) >= 192_i64) { 17 } else { 157 });
        }
        17 => {
            l.v13 = ((l.v6 as i64).wrapping_sub(192_i64));
            return Some(match (l.v6 as i64) {
                192_i64 => 19, /* unrecovered variant at 0xb77720 */
                194_i64 => 21, /* unrecovered variant at 0xb77720 */
                195_i64 => 23, /* unrecovered variant at 0xb77720 */
                196_i64 => 25, /* unrecovered variant at 0xb77720 */
                197_i64 => 30, /* unrecovered variant at 0xb77720 */
                198_i64 => 32, /* unrecovered variant at 0xb77720 */
                199_i64 => 35, /* unrecovered variant at 0xb77720 */
                200_i64 => 43, /* unrecovered variant at 0xb77720 */
                201_i64 => 45, /* unrecovered variant at 0xb77720 */
                202_i64 => 51, /* unrecovered variant at 0xb77720 */
                203_i64 => 53, /* unrecovered variant at 0xb77720 */
                204_i64 => 62, /* unrecovered variant at 0xb77720 */
                205_i64 => 67, /* unrecovered variant at 0xb77720 */
                206_i64 => 69, /* unrecovered variant at 0xb77720 */
                207_i64 => 72, /* unrecovered variant at 0xb77720 */
                208_i64 => 84, /* unrecovered variant at 0xb77720 */
                209_i64 => 89, /* unrecovered variant at 0xb77720 */
                210_i64 => 91, /* unrecovered variant at 0xb77720 */
                211_i64 => 93, /* unrecovered variant at 0xb77720 */
                212_i64 => 103, /* unrecovered variant at 0xb77720 */
                213_i64 => 108, /* unrecovered variant at 0xb77720 */
                214_i64 => 113, /* unrecovered variant at 0xb77720 */
                215_i64 => 118, /* unrecovered variant at 0xb77720 */
                216_i64 => 123, /* unrecovered variant at 0xb77720 */
                217_i64 => 130, /* unrecovered variant at 0xb77720 */
                218_i64 => 135, /* unrecovered variant at 0xb77720 */
                219_i64 => 137, /* unrecovered variant at 0xb77720 */
                220_i64 => 140, /* unrecovered variant at 0xb77720 */
                221_i64 => 142, /* unrecovered variant at 0xb77720 */
                222_i64 => 145, /* unrecovered variant at 0xb77720 */
                223_i64 => 147, /* unrecovered variant at 0xb77720 */
                _ => 150, /* unrecovered default arm at 0xb77720 */
            });
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(154);
        }
        20 => {
            return Some(21);
        }
        21 => {
            let _ = ((l.a1.wrapping_add(1_i64)), 0_i64);
            l.result = (1_i64 as i8);
            return Some(159);
        }
        22 => {
            return Some(23);
        }
        23 => {
            let _ = ((l.a1.wrapping_add(1_i64)), 1_i64);
            l.result = (1_i64 as i8);
            return Some(159);
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v30 = l.a2;
            l.v46 = sub_b781b0(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v31 != 0_i64) { 26 } else { 27 });
        }
        26 => {
            l.v32 = l.v46;
            return Some(28);
        }
        27 => {
            l.v32 = 0_i64;
            return Some(28);
        }
        28 => {
            return Some(33);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v30 = l.a2;
            l.v32 = sub_b78210(&[0_i64]);
            return Some(33);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v30 = l.a2;
            l.v32 = sub_b78270(&[0_i64, l.a2, 0_i64]);
            return Some(33);
        }
        33 => {
            l.v52 = sub_b781b0(&[0_i64, 0_i64, 0_i64]);
            l.a1 = l.v8;
            let _ = ((l.v8.wrapping_add(8_i64)), l.v52);
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            let _ = ((l.v8.wrapping_add(16_i64)), l.v53);
            l.result = (7_i64 as i8);
            return Some(159);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v37 = sub_b781b0(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v38 != 0_i64) { 36 } else { 37 });
        }
        36 => {
            l.v39 = l.v37;
            return Some(38);
        }
        37 => {
            l.v39 = 0_i64;
            return Some(38);
        }
        38 => {
            l.v51 = sub_b781b0(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v18 != 0_i64) { 39 } else { 40 });
        }
        39 => {
            l.v19 = (l.v51 as i8);
            return Some(41);
        }
        _ => None,
    }
}

// split-helper 2/5 | addr=0xb77720 | source=crates/kr-protocol/src/read.rs:121 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b77720_part1(l: &mut LocalsB77720, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _byteswap_uint64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b781b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b78210 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b78270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v19 = (0_i64 as i8);
            return Some(41);
        }
        41 => {
            l.v50 = l.a2;
            l.v20 = l.v39;
            return Some(128);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v40 = l.a2;
            l.v42 = sub_b78210(&[0_i64]);
            return Some(46);
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v40 = l.a2;
            l.v42 = sub_b78270(&[0_i64, l.a2, 0_i64]);
            return Some(46);
        }
        46 => {
            l.v48 = sub_b781b0(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v18 != 0_i64) { 47 } else { 48 });
        }
        47 => {
            l.v19 = (l.v48 as i8);
            return Some(49);
        }
        48 => {
            l.v19 = (0_i64 as i8);
            return Some(49);
        }
        49 => {
            l.v50 = l.v40;
            l.v20 = l.v42;
            return Some(128);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v47 = (sub_b78270(&[0_i64, l.a2, 0_i64]) as i32);
            l.a1 = l.v8;
            let _ = ((l.v8.wrapping_add(4_i64)), (l.v47 as i64));
            l.result = (4_i64 as i8);
            return Some(159);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v24 = sub_b781b0(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v15 as i64) < 8_i64) { 54 } else { 57 });
        }
        54 => {
            l.v25 = (0_i64 as u64);
            l.a1 = l.v8;
            return Some(55);
        }
        55 => {
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v25 as i64));
            l.result = (5_i64 as i8);
            return Some(159);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(if ((l.v15 as i64) == 8_i64) { 58 } else { 60 });
        }
        58 => {
            l.a1 = l.v8;
            l.v25 = (_byteswap_uint64(&[l.v24]) as u64);
            return Some(55);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(99);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v33 = sub_b781b0(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v34 == 0_i64) { 63 } else { 65 });
        }
        63 => {
            return Some(74);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v6 = (l.v33 as u64);
            return Some(75);
        }
        66 => {
            return Some(67);
        }
        67 => {
            l.v21 = sub_b78210(&[0_i64]);
            return Some(70);
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v21 = sub_b78270(&[0_i64, l.a2, 0_i64]);
            return Some(70);
        }
        70 => {
            l.a1 = l.v8;
            let _ = ((l.v8.wrapping_add(8_i64)), l.v21);
            return Some(80);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v43 = sub_b781b0(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v15 as i64) < 8_i64) { 73 } else { 77 });
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v6 = (0_i64 as u64);
            return Some(75);
        }
        75 => {
            l.a1 = l.v8;
            return Some(79);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(if ((l.v15 as i64) == 8_i64) { 78 } else { 82 });
        }
        78 => {
            l.a1 = l.v8;
            l.v6 = (_byteswap_uint64(&[l.v43]) as u64);
            return Some(79);
        }
        79 => {
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v6 as i64));
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/5 | addr=0xb77720 | source=crates/kr-protocol/src/read.rs:121 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b77720_part2(l: &mut LocalsB77720, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _byteswap_uint64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b781b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b78210 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b78270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.result = (3_i64 as i8);
            return Some(159);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(99);
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v44 = sub_b781b0(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v45 == 0_i64) { 85 } else { 87 });
        }
        85 => {
            return Some(95);
        }
        86 => {
            return Some(87);
        }
        87 => {
            l.v6 = (l.v44 as u64);
            return Some(96);
        }
        88 => {
            return Some(89);
        }
        89 => {
            l.v6 = (sub_b78210(&[0_i64]) as u64);
            return Some(96);
        }
        90 => {
            return Some(91);
        }
        91 => {
            l.v6 = (sub_b78270(&[0_i64, l.a2, 0_i64]) as u64);
            return Some(96);
        }
        92 => {
            return Some(93);
        }
        93 => {
            l.v14 = sub_b781b0(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v15 as i64) < 8_i64) { 94 } else { 97 });
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v6 = (0_i64 as u64);
            return Some(96);
        }
        96 => {
            l.a1 = l.v8;
            return Some(101);
        }
        97 => {
            return Some(if ((l.v15 as i64) != 8_i64) { 98 } else { 100 });
        }
        98 => {
            return Some(99);
        }
        99 => {
            let _ = sub_172930(&[0_i64, 0_i64, 0_i64]);
            return Some(100);
        }
        100 => {
            l.a1 = l.v8;
            l.v6 = (_byteswap_uint64(&[l.v14]) as u64);
            return Some(101);
        }
        101 => {
            let _ = ((l.v8.wrapping_add(8_i64)), (l.v6 as i64));
            l.result = (2_i64 as i8);
            return Some(159);
        }
        102 => {
            return Some(103);
        }
        103 => {
            l.v16 = l.a2;
            l.v28 = sub_b781b0(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v18 != 0_i64) { 104 } else { 105 });
        }
        104 => {
            l.v19 = (l.v28 as i8);
            return Some(106);
        }
        105 => {
            l.v19 = (0_i64 as i8);
            return Some(106);
        }
        106 => {
            l.v20 = 1_i64;
            return Some(127);
        }
        107 => {
            return Some(108);
        }
        108 => {
            l.v16 = l.a2;
            l.v49 = sub_b781b0(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v18 != 0_i64) { 109 } else { 110 });
        }
        109 => {
            l.v19 = (l.v49 as i8);
            return Some(111);
        }
        110 => {
            l.v19 = (0_i64 as i8);
            return Some(111);
        }
        111 => {
            l.v20 = 2_i64;
            return Some(127);
        }
        112 => {
            return Some(113);
        }
        113 => {
            l.v16 = l.a2;
            l.v17 = sub_b781b0(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v18 != 0_i64) { 114 } else { 115 });
        }
        114 => {
            l.v19 = (l.v17 as i8);
            return Some(116);
        }
        115 => {
            l.v19 = (0_i64 as i8);
            return Some(116);
        }
        116 => {
            l.v20 = 4_i64;
            return Some(127);
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.v16 = l.a2;
            l.v27 = sub_b781b0(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v18 != 0_i64) { 119 } else { 120 });
        }
        119 => {
            l.v19 = (l.v27 as i8);
            return Some(121);
        }
        _ => None,
    }
}

// split-helper 4/5 | addr=0xb77720 | source=crates/kr-protocol/src/read.rs:121 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b77720_part3(l: &mut LocalsB77720, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_b781b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b78210 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b78270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v19 = (0_i64 as i8);
            return Some(121);
        }
        121 => {
            l.v20 = 8_i64;
            return Some(127);
        }
        122 => {
            return Some(123);
        }
        123 => {
            l.v16 = l.a2;
            l.v23 = sub_b781b0(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v18 != 0_i64) { 124 } else { 125 });
        }
        124 => {
            l.v19 = (l.v23 as i8);
            return Some(126);
        }
        125 => {
            l.v19 = (0_i64 as i8);
            return Some(126);
        }
        126 => {
            l.v20 = 16_i64;
            return Some(127);
        }
        127 => {
            l.v50 = l.v16;
            return Some(128);
        }
        128 => {
            l.v54 = sub_b781b0(&[0_i64, 0_i64, 0_i64]);
            l.a1 = l.v8;
            let _ = ((l.v8.wrapping_add(1_i64)), (l.v19 as i64));
            let _ = ((l.v8.wrapping_add(8_i64)), l.v54);
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            let _ = ((l.v8.wrapping_add(16_i64)), l.v55);
            l.result = (10_i64 as i8);
            return Some(159);
        }
        129 => {
            return Some(130);
        }
        130 => {
            l.v22 = l.a2;
            l.v35 = sub_b781b0(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v4 as i64) != 0_i64) { 131 } else { 132 });
        }
        131 => {
            l.v10 = (l.v35 as u64);
            return Some(133);
        }
        132 => {
            l.v10 = (0_i64 as u64);
            return Some(133);
        }
        133 => {
            return Some(138);
        }
        134 => {
            return Some(135);
        }
        135 => {
            l.v22 = l.a2;
            l.v10 = (sub_b78210(&[0_i64]) as u64);
            return Some(138);
        }
        136 => {
            return Some(137);
        }
        137 => {
            l.v22 = l.a2;
            l.v10 = (sub_b78270(&[0_i64, l.a2, 0_i64]) as u64);
            return Some(138);
        }
        138 => {
            l.v9 = l.v22;
            return Some(158);
        }
        139 => {
            return Some(140);
        }
        140 => {
            l.v26 = (sub_b78210(&[0_i64]) as i32);
            return Some(143);
        }
        141 => {
            return Some(142);
        }
        142 => {
            l.v26 = (sub_b78270(&[0_i64, l.a2, 0_i64]) as i32);
            return Some(143);
        }
        143 => {
            l.a1 = l.v8;
            let _ = ((l.v8.wrapping_add(4_i64)), (l.v26 as i64));
            l.result = (8_i64 as i8);
            return Some(159);
        }
        144 => {
            return Some(145);
        }
        145 => {
            l.v29 = (sub_b78210(&[0_i64]) as i32);
            return Some(148);
        }
        146 => {
            return Some(147);
        }
        147 => {
            l.v29 = (sub_b78270(&[0_i64, l.a2, 0_i64]) as i32);
            return Some(148);
        }
        148 => {
            l.a1 = l.v8;
            let _ = ((l.v8.wrapping_add(4_i64)), (l.v29 as i64));
            l.result = (9_i64 as i8);
            return Some(159);
        }
        149 => {
            return Some(150);
        }
        150 => {
            return Some(if ((l.v6 as i64) > 223_i64) { 151 } else { 153 });
        }
        151 => {
            l.v6 = ((l.v6 as i64) as u64);
            return Some(96);
        }
        152 => {
            return Some(153);
        }
        153 => {
            // field: DemoFrame::payload_len (usize @ +24)
            let _ = ((l.a2.wrapping_add(24_i64)), 1_i64);
            let _ = ((l.a2.wrapping_add(2_i64)), (l.v2 as i64));
            return Some(154);
        }
        154 => {
            l.result = (0_i64 as i8);
            return Some(159);
        }
        155 => {
            return Some(156);
        }
        156 => {
            return Some(157);
        }
        157 => {
            l.v9 = l.a2;
            l.v10 = (((l.v6 as i64) & 31_i64) as u64);
            return Some(158);
        }
        158 => {
            l.v11 = sub_b781b0(&[0_i64, 0_i64, 0_i64]);
            l.a1 = l.v8;
            let _ = ((l.v8.wrapping_add(8_i64)), l.v11);
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            let _ = ((l.v8.wrapping_add(16_i64)), l.v12);
            l.result = (6_i64 as i8);
            return Some(159);
        }
        159 => {
            let _ = (l.a1, (l.result as i64));
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        _ => None,
    }
}

// split-helper 5/5 | addr=0xb77720 | source=crates/kr-protocol/src/read.rs:121 | blocks=160..161
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b77720_part4(l: &mut LocalsB77720, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xb77720 | size=1242B | source=crates/kr-protocol/src/read.rs:121
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_b77720(mut a1: i64, mut a2: i64) -> i8 {
    let mut l = LocalsB77720 {
        a1,
        a2,
        result: 0_i8,
        v10: 0_u64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_u64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i8,
        v2: 0_u64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_u64,
        v26: 0_i32,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i32,
        v3: 0_u64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_u64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i32,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v6: 0_u64,
        v8: 0_i64,
        v9: 0_i64,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_b77720_part0(&mut l, _pc),
            1 => sub_b77720_part1(&mut l, _pc),
            2 => sub_b77720_part2(&mut l, _pc),
            3 => sub_b77720_part3(&mut l, _pc),
            4 => sub_b77720_part4(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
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
    use super::{sub_b781b0, sub_b78210, sub_b78270};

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
}
