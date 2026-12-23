// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-data/src/utils.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe
// Note: upstream embeds binary/data asset(s) via include_str!/include_bytes!: ../assets/data/keyboard_map.json

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xa30f30 | size=255B | source=crates/kr-data/src/utils.rs:10
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_a30f30(a1: *mut u8) -> *mut u8 {
    use core::sync::atomic::{AtomicI32, Ordering};
    static ONCE_FLAG: AtomicI32 = AtomicI32::new(0);
    static EMBEDDED_JSON: &[u8] = b"{}";

    let sub_1a0f0b = || {
        ONCE_FLAG.store(0, Ordering::Release);
    };
    let sub_9e14d0 = |out: *mut [u64; 4], src: *const [u64; 6]| {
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
    let sub_a160f8 = |out: *mut [u64; 6], val: *const [u64; 4]| {
        if (*val)[0] as u8 == 0xff {
            (*out)[0] = (-1_i64) as u64;
            (*out)[1] = (*val)[1];
            return;
        }
        (*out)[0] = (*val)[2];
        (*out)[1] = (*val)[3];
        (*out)[2] = (*val)[3];
        (*out)[3] = 0;
        (*out)[4] = 0;
        (*out)[5] = 0;
    };
    let sub_9e0100 = |val: *mut [u64; 4]| {
        (*val)[0] = 0;
    };
    let sub_172770 = |name: *const u8, name_len: usize, err: *const u64, _fmt: u64, _loc: u64| -> ! {
        let s = core::str::from_utf8(core::slice::from_raw_parts(name, name_len)).unwrap_or("keyboard_map.json");
        panic!("failed to load {} (err={})", s, *err);
    };

    if ONCE_FLAG.load(Ordering::Acquire) != 0 {
        sub_1a0f0b();
    }
    let mut v7: [u64; 6] = [
        EMBEDDED_JSON.as_ptr() as u64,
        EMBEDDED_JSON.len() as u64,
        0,
        0,
        EMBEDDED_JSON.as_ptr() as u64,
        EMBEDDED_JSON.len() as u64,
    ];
    let mut v4: [u64; 4] = [0; 4];
    sub_9e14d0(&mut v4, &v7);
    let err_code: u64;
    if (v4[0] as u8) == 0xff {
        err_code = v4[1];
        sub_172770(b"keyboard_map.json".as_ptr(), 17, &err_code, 0, 0);
    }
    let mut v10: [u64; 4] = v4;
    sub_a160f8(&mut v7, &v10);
    sub_9e0100(&mut v10);
    if v7[0] as i64 == -1 {
        err_code = v7[1];
        sub_172770(b"keyboard_map.json".as_ptr(), 17, &err_code, 0, 0);
    }
    core::ptr::write_unaligned(a1.add(16) as *mut u64, v7[2]);
    core::ptr::write_unaligned(a1 as *mut [u64; 2], [v7[0], v7[1]]);
    a1
}

// evidence=ida-playable | addr=0xa6f4a0 | size=128B | source=crates/kr-data/src/utils.rs:166
// attributed_module=kr_data::utils | attr_crate=kr-data | attr_source=crates/kr-data/src/utils.rs:166 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_a6f4a0(a1: *mut u8) -> *mut u8 {
    let sub_15bd83c = |out: *mut [u64; 7], pat: *const u8, len: usize| {
        if pat.is_null() {
            (*out)[0] = 0;
            (*out)[1] = 1;
            return;
        }
        (*out)[0] = 1;
        (*out)[1] = pat as u64;
        (*out)[2] = len as u64;
        (*out)[3] = 0;
        (*out)[4] = 0;
        (*out)[5] = 0;
        (*out)[6] = 0;
    };
    let sub_172770 = |msg: *const u8, msg_len: usize, err: *const u128, _fmt: u64, _loc: u64| -> ! {
        let s = core::str::from_utf8(core::slice::from_raw_parts(msg, msg_len)).unwrap_or("Result::unwrap");
        panic!("{} (err={})", s, *err);
    };

    let mut v5 = [0u64; 7];
    sub_15bd83c(&mut v5, b"(?i)https?://[a-z0-9.-]+".as_ptr(), 154);
    if v5[0] == 0 {
        let v8 = (v5[1] as u128) | ((v5[2] as u128) << 64);
        sub_172770(
            b"called `Result::unwrap()` on an `Err` value".as_ptr(),
            43,
            &v8,
            0,
            0,
        );
    }
    let pack = |lo: u64, hi: u64| -> u128 { (lo as u128) | ((hi as u128) << 64) };
    core::ptr::write_unaligned(a1.add(48) as *mut u64, v5[6]);
    core::ptr::write_unaligned(a1.add(32) as *mut u128, pack(v5[4], v5[5]));
    core::ptr::write_unaligned(a1.add(16) as *mut u128, pack(v5[2], v5[3]));
    core::ptr::write_unaligned(a1 as *mut u128, pack(v5[0], v5[1]));
    a1
}

// split-locals | addr=0xa69150 | source=crates/kr-data/src/utils.rs:1783 | blocks=481 | chunks=13
#[allow(dead_code)]
struct LocalsA69150 {
    a1: i64,
    a2: i64,
    i: i64,
    j: i64,
    result: i64,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: u64,
    v105: u64,
    v106: i64,
    v107: i32,
    v108: i8,
    v109: i64,
    v11: u64,
    v110: i8,
    v111: i64,
    v112: f64,
    v113: i128,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: u64,
    v119: u64,
    v12: u64,
    v120: i32,
    v121: i8,
    v122: i64,
    v123: i64,
    v124: f64,
    v125: i128,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: u64,
    v132: u64,
    v133: i64,
    v134: i32,
    v135: i8,
    v136: i64,
    v137: i64,
    v138: f64,
    v139: i128,
    v14: i32,
    v140: i64,
    v141: i64,
    v142: i64,
    v143: i8,
    v144: i128,
    v145: i128,
    v146: i128,
    v147: i128,
    v148: i32,
    v149: i128,
    v15: i8,
    v150: i128,
    v151: i128,
    v152: i128,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: i64,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: i64,
    v166: i64,
    v167: i64,
    v168: i64,
    v169: i64,
    v17: i64,
    v170: i64,
    v171: i64,
    v172: i64,
    v173: i64,
    v174: i64,
    v175: i64,
    v176: i64,
    v177: i64,
    v178: i8,
    v18: i64,
    v180: i64,
    v182: i64,
    v183: i8,
    v184: i64,
    v185: i64,
    v186: i64,
    v187: i64,
    v188: i64,
    v189: i128,
    v19: f64,
    v190: i64,
    v191: i128,
    v192: i64,
    v193: i8,
    v194: i64,
    v195: i128,
    v196: i64,
    v197: i64,
    v198: i64,
    v199: i64,
    v2: i64,
    v20: i128,
    v200: i64,
    v201: i64,
    v202: i64,
    v203: i64,
    v204: i128,
    v205: i64,
    v206: i64,
    v207: i64,
    v208: i64,
    v209: i64,
    v21: i64,
    v210: i64,
    v211: i64,
    v212: i64,
    v213: i64,
    v214: i64,
    v215: i64,
    v216: i8,
    v217: i8,
    v218: i64,
    v219: i128,
    v22: i64,
    v220: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: u64,
    v27: u64,
    v28: i32,
    v29: i64,
    v30: i64,
    v31: i8,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: u64,
    v38: u64,
    v39: i64,
    v4: i64,
    v40: i32,
    v41: i8,
    v42: i64,
    v43: i8,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: f64,
    v49: i8,
    v5: i64,
    v50: i64,
    v51: i8,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i8,
    v56: i64,
    v57: i64,
    v58: i128,
    v59: i64,
    v6: i128,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: u64,
    v65: u64,
    v66: i64,
    v67: i32,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: u64,
    v73: u64,
    v74: i64,
    v75: i32,
    v76: i8,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: f64,
    v85: i128,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: i64,
    v90: u64,
    v91: u64,
    v92: i64,
    v93: i32,
    v94: i8,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i128,
    _ret: i64,
}

// split-helper 1/13 | addr=0xa69150 | source=crates/kr-data/src/utils.rs:1783 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a69150_part0(l: &mut LocalsA69150, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a06f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v200 = l.a1;
            l.v216 = (0_i64 as i8);
            l.v217 = (0_i64 as i8);
            let _ = ((l.v215.wrapping_add(8_i64)), -1_i64);
            let _ = ((l.v215.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v215.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v215.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v215.wrapping_add(6_i64)), 0_i64);
            l.v218 = 0_i64;
            l.v219 = (0_i64 as i128);
            let _ = ((l.v215.wrapping_add(11_i64)), -1_i64);
            let _ = ((l.v215.wrapping_add(14_i64)), -1_i64);
            let _ = ((l.v215.wrapping_add(17_i64)), -1_i64);
            l.v220 = 0_i64;
            return Some(match (l.a2.wrapping_add(192_i64)) {
                0_i64 => 2, /* unrecovered variant at 0xa69150 */
                1_i64 => 4, /* unrecovered variant at 0xa69150 */
                2_i64 => 9, /* unrecovered variant at 0xa69150 */
                3_i64 => 473, /* unrecovered variant at 0xa69150 */
                _ => 478, /* unrecovered default arm at 0xa69150 */
            });
        }
        1 => {
            return Some(2);
        }
        2 => {
            return Some(26);
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(if ((l.a2.wrapping_add(193_i64)) == 0_i64) { 5 } else { 7 });
        }
        5 => {
            return Some(26);
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(20);
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v5 = (l.a2.wrapping_add(200_i64));
            return Some(if (l.v5 == 0_i64) { 10 } else { 15 });
        }
        10 => {
            l.v6 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.a2.wrapping_add(208_i64)), 0_i64]), 0_i64]) as i128);
            return Some(if (((_mm_unpackhi_pd(&[(l.v6 as i64), (l.v6 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v6 as i64).wrapping_add(0_i64)))) == ((0.0_f64).to_bits() as i64)) { 11 } else { 13 });
        }
        11 => {
            return Some(26);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(20);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(if (l.v5 == 1_i64) { 16 } else { 22 });
        }
        16 => {
            return Some(if ((l.a2.wrapping_add(208_i64)) == ((0.0_f64).to_bits() as i64)) { 17 } else { 19 });
        }
        17 => {
            return Some(26);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            let _ = sub_a06f70(&[0_i64, (0_i64.wrapping_add(192_i64))]);
            return Some(30);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(if ((l.a2.wrapping_add(208_i64)) != ((0.0_f64).to_bits() as i64)) { 23 } else { 25 });
        }
        23 => {
            return Some(20);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v4 = malloc(&[0_i64]);
            return Some(if (l.v4 == 0_i64) { 27 } else { 29 });
        }
        27 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(28);
        }
        28 => {
            let _ = sub_172730(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(29);
        }
        29 => {
            let _ = (l.v4, 48_i64);
            l.v197 = 1_i64;
            l.v198 = l.v4;
            l.v199 = 1_i64;
            return Some(30);
        }
        30 => {
            l.v7 = (l.a2.wrapping_add(224_i64));
            l.v168 = l.v7;
            l.v169 = (l.a2.wrapping_add(232_i64));
            return Some(if (l.v7 != 0_i64) { 31 } else { 256 });
        }
        31 => {
            l.v173 = l.a2;
            l.i = (l.a2.wrapping_add(232_i64));
            return Some(32);
        }
        32 => {
            return Some(if true { 33 } else { 122 });
        }
        33 => {
            l.v8 = (l.v7.wrapping_add(360_i64));
            l.v159 = l.v7;
            l.v187 = (l.v7.wrapping_add(626_i64));
            l.v9 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v187))));
            l.v10 = -1_i64;
            return Some(35);
        }
        34 => {
            l.i = (l.i as i64).wrapping_sub(1_i64) as i64;
            return Some(32);
        }
        35 => {
            return Some(if (l.v9 == 0_i64) { 36 } else { 38 });
        }
        36 => {
            l.v10 = l.v187;
            return Some(47);
        }
        37 => {
            return Some(38);
        }
        38 => {
            l.v2 = (l.v8.wrapping_add(24_i64));
            l.v11 = ((l.v8.wrapping_add(16_i64)) as u64);
            l.v12 = (((l.v11 as i64).wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v11 as i64) >= 3_i64) { 39 } else { 40 });
        }
        39 => {
            l.v11 = (3_i64 as u64);
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/13 | addr=0xa69150 | source=crates/kr-data/src/utils.rs:1783 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a69150_part1(l: &mut LocalsA69150, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v13 = ((l.v12 as i64).wrapping_neg());
            l.v14 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v8.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v14 as i64) != 0_i64) { 41 } else { 42 });
        }
        41 => {
            l.v13 = (l.v14 as i64);
            return Some(42);
        }
        42 => {
            l.v15 = (((if (l.v13 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v13 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v10 = (l.v10 as i64).wrapping_add(1_i64) as i64;
            l.v9 = (l.v9 as i64).wrapping_sub(24_i64);
            l.v8 = l.v2;
            return Some(if ((l.v15 as i64) == 1_i64) { 35 } else { 43 });
        }
        43 => {
            return Some(if ((l.v15 as i64) == 0_i64) { 44 } else { 46 });
        }
        44 => {
            return Some(122);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(if (l.i == 0_i64) { 48 } else { 121 });
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v187 = 0_i64;
            l.v186 = (l.v173.wrapping_add(232_i64));
            l.v160 = l.v186;
            l.v21 = l.v168;
            return Some(50);
        }
        50 => {
            return Some(if (2_i64 != 0_i64) { 51 } else { 119 });
        }
        51 => {
            l.v22 = (l.v21.wrapping_add(360_i64));
            l.v170 = l.v21;
            l.v180 = (l.v21.wrapping_add(626_i64));
            l.v23 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v180))));
            l.v24 = -1_i64;
            return Some(52);
        }
        52 => {
            return Some(if (l.v23 == 0_i64) { 53 } else { 55 });
        }
        53 => {
            l.v24 = l.v180;
            return Some(114);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v25 = (l.v22.wrapping_add(24_i64));
            l.v26 = ((l.v22.wrapping_add(16_i64)) as u64);
            l.v27 = (((l.v26 as i64).wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v26 as i64) >= 3_i64) { 56 } else { 57 });
        }
        56 => {
            l.v26 = (3_i64 as u64);
            return Some(57);
        }
        57 => {
            l.v2 = ((l.v27 as i64).wrapping_neg());
            l.v28 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v22.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v28 as i64) != 0_i64) { 58 } else { 59 });
        }
        58 => {
            l.v2 = (l.v28 as i64);
            return Some(59);
        }
        59 => {
            l.v31 = (((if (l.v2 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v2 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v24 = (l.v24 as i64).wrapping_add(1_i64) as i64;
            l.v23 = (l.v23 as i64).wrapping_sub(24_i64);
            l.v22 = l.v25;
            return Some(if ((l.v31 as i64) == 1_i64) { 52 } else { 60 });
        }
        60 => {
            return Some(if ((l.v31 as i64) == 0_i64) { 61 } else { 113 });
        }
        61 => {
            l.v45 = (32_i64.wrapping_mul(l.v24));
            l.v46 = (l.v45.wrapping_add(l.v170));
            return Some(match (l.v170.wrapping_add(l.v45)) {
                0_i64 => 63, /* unrecovered variant at 0xa69150 */
                1_i64 => 65, /* unrecovered variant at 0xa69150 */
                2_i64 => 70, /* unrecovered variant at 0xa69150 */
                3_i64 => 81, /* unrecovered variant at 0xa69150 */
                _ => 87, /* unrecovered default arm at 0xa69150 */
            });
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v185 = 1_i64;
            l.v178 = (3_i64 as i8);
            l.v188 = (l.v170.wrapping_add(l.v45));
            l.v187 = l.v188;
            return Some(194);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(if ((l.v46.wrapping_add(1_i64)) == 0_i64) { 66 } else { 68 });
        }
        66 => {
            return Some(85);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(88);
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.v47 = (l.v46.wrapping_add(8_i64));
            return Some(if (l.v47 == 2_i64) { 71 } else { 72 });
        }
        71 => {
            l.v48 = ((l.v46.wrapping_add(16_i64)) as f64);
            return Some(76);
        }
        72 => {
            return Some(if (l.v47 == 1_i64) { 73 } else { 74 });
        }
        73 => {
            l.v48 = ((l.v46.wrapping_add(16_i64)) as f64);
            return Some(75);
        }
        74 => {
            l.v58 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v46.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v48 = (((_mm_unpackhi_pd(&[(l.v58 as i64), (l.v58 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v58 as i64).wrapping_add(0_i64)))) as f64);
            return Some(75);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(if ((l.v48 as i64) != ((0.0_f64).to_bits() as i64)) { 77 } else { 79 });
        }
        77 => {
            return Some(88);
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(85);
        }
        _ => None,
    }
}

// split-helper 3/13 | addr=0xa69150 | source=crates/kr-data/src/utils.rs:1783 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a69150_part2(l: &mut LocalsA69150, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a06f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(if ((l.v46.wrapping_add(24_i64)) != 0_i64) { 82 } else { 84 });
        }
        82 => {
            return Some(88);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(85);
        }
        85 => {
            l.v185 = 1_i64;
            l.v178 = (3_i64 as i8);
            l.v187 = 0_i64;
            l.v188 = 0_i64;
            return Some(194);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.v178 = (3_i64 as i8);
            l.v59 = l.v168;
            return Some(90);
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(if true { 92 } else { 109 });
        }
        92 => {
            l.v60 = (l.v59.wrapping_add(360_i64));
            l.v171 = l.v59;
            l.v161 = (l.v59.wrapping_add(626_i64));
            l.v61 = (8_i64.wrapping_mul(l.v161));
            l.v62 = (3_i64.wrapping_mul(l.v61));
            l.v63 = -1_i64;
            return Some(93);
        }
        93 => {
            return Some(if (l.v62 == 0_i64) { 94 } else { 96 });
        }
        94 => {
            l.v63 = l.v161;
            return Some(105);
        }
        95 => {
            return Some(96);
        }
        96 => {
            l.v2 = (l.v60.wrapping_add(24_i64));
            l.v64 = ((l.v60.wrapping_add(16_i64)) as u64);
            l.v65 = (((l.v64 as i64).wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v64 as i64) >= 3_i64) { 97 } else { 98 });
        }
        97 => {
            l.v64 = (3_i64 as u64);
            return Some(98);
        }
        98 => {
            l.v66 = ((l.v65 as i64).wrapping_neg());
            l.v67 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v60.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v67 as i64) != 0_i64) { 99 } else { 100 });
        }
        99 => {
            l.v66 = (l.v67 as i64);
            return Some(100);
        }
        100 => {
            l.v61 = (((((l.v61 as i64) >> 8) << 8) | ((((if (l.v66 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v66 < 0_i64) { 1_i64 } else { 0_i64 }))) as u8) as i64)));
            l.v63 = (l.v63 as i64).wrapping_add(1_i64) as i64;
            l.v62 = (l.v62 as i64).wrapping_sub(24_i64);
            l.v60 = l.v2;
            return Some(if (l.v61 == 1_i64) { 93 } else { 101 });
        }
        101 => {
            return Some(if (l.v61 == 0_i64) { 102 } else { 104 });
        }
        102 => {
            return Some(109);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(if (l.v186 == 0_i64) { 106 } else { 108 });
        }
        106 => {
            return Some(28);
        }
        107 => {
            return Some(108);
        }
        108 => {
            l.v186 = (l.v186 as i64).wrapping_sub(1_i64) as i64;
            l.v59 = (l.v171.wrapping_add(((8_i64.wrapping_mul(l.v63)).wrapping_add(632_i64))));
            return Some(91);
        }
        109 => {
            let _ = sub_a06f70(&[0_i64, ((0_i64.wrapping_mul(l.v63)).wrapping_add(l.v171))]);
            let _ = ((l.v189 as i64), l.v197);
            let _ = (((l.v189 as i64).wrapping_add(1_i64)), 0_i64);
            l.v190 = l.v201;
            let _ = ((l.v191 as i64), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v201.wrapping_add(0_i64)) != 0_i64) { 110 } else { 111 });
        }
        110 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(111);
        }
        111 => {
            l.v187 = (l.v202.wrapping_add(0_i64));
            l.v185 = (l.v202.wrapping_add(1_i64));
            l.v188 = (l.v202.wrapping_add(2_i64));
            return Some(194);
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(114);
        }
        114 => {
            l.v7 = l.v168;
            return Some(if (l.v160 != 0_i64) { 115 } else { 117 });
        }
        115 => {
            l.v160 = (l.v160 as i64).wrapping_sub(1_i64) as i64;
            l.v21 = (l.v170.wrapping_add(((8_i64.wrapping_mul(l.v24)).wrapping_add(632_i64))));
            return Some(50);
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(119);
        }
        118 => {
            return Some(50);
        }
        119 => {
            l.v178 = (3_i64 as i8);
            l.v185 = 1_i64;
            l.v188 = 0_i64;
            return Some(195);
        }
        _ => None,
    }
}

// split-helper 4/13 | addr=0xa69150 | source=crates/kr-data/src/utils.rs:1783 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a69150_part3(l: &mut LocalsA69150, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            l.v7 = (l.v159.wrapping_add(((8_i64.wrapping_mul(l.v10)).wrapping_add(632_i64))));
            return Some(32);
        }
        122 => {
            l.v16 = ((32_i64.wrapping_mul(l.v10)).wrapping_add(l.v159));
            return Some(match l.v16 {
                0_i64 => 124, /* unrecovered variant at 0xa69150 */
                1_i64 => 126, /* unrecovered variant at 0xa69150 */
                2_i64 => 131, /* unrecovered variant at 0xa69150 */
                3_i64 => 248, /* unrecovered variant at 0xa69150 */
                _ => 253, /* unrecovered default arm at 0xa69150 */
            });
        }
        123 => {
            return Some(124);
        }
        124 => {
            return Some(49);
        }
        125 => {
            return Some(126);
        }
        126 => {
            l.v17 = l.v168;
            return Some(if ((l.v16.wrapping_add(1_i64)) == 0_i64) { 127 } else { 129 });
        }
        127 => {
            return Some(49);
        }
        128 => {
            return Some(129);
        }
        129 => {
            return Some(145);
        }
        130 => {
            return Some(131);
        }
        131 => {
            l.v18 = (l.v16.wrapping_add(8_i64));
            return Some(if (l.v18 == 2_i64) { 132 } else { 138 });
        }
        132 => {
            l.v19 = ((l.v16.wrapping_add(16_i64)) as f64);
            return Some(133);
        }
        133 => {
            l.v17 = l.v168;
            return Some(if ((l.v19 as i64) == ((0.0_f64).to_bits() as i64)) { 134 } else { 136 });
        }
        134 => {
            return Some(49);
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(145);
        }
        137 => {
            return Some(138);
        }
        138 => {
            return Some(if (l.v18 == 1_i64) { 139 } else { 141 });
        }
        139 => {
            l.v19 = ((l.v16.wrapping_add(16_i64)) as f64);
            return Some(133);
        }
        140 => {
            return Some(141);
        }
        141 => {
            l.v17 = l.v168;
            l.v20 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v16.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            return Some(if (((_mm_unpackhi_pd(&[(l.v20 as i64), (l.v20 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v20 as i64).wrapping_add(0_i64)))) == ((0.0_f64).to_bits() as i64)) { 142 } else { 144 });
        }
        142 => {
            return Some(49);
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(145);
        }
        145 => {
            return Some(146);
        }
        146 => {
            return Some(if (2_i64 != 0_i64) { 147 } else { 193 });
        }
        147 => {
            l.v33 = (l.v17.wrapping_add(360_i64));
            l.v34 = (l.v17.wrapping_add(626_i64));
            l.v2 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v34))));
            l.v32 = -1_i64;
            return Some(148);
        }
        148 => {
            return Some(if (l.v2 == 0_i64) { 149 } else { 151 });
        }
        149 => {
            l.v32 = l.v34;
            return Some(188);
        }
        150 => {
            return Some(151);
        }
        151 => {
            l.v35 = (l.v33.wrapping_add(24_i64));
            l.v36 = (l.v33.wrapping_add(8_i64));
            l.v37 = ((l.v33.wrapping_add(16_i64)) as u64);
            l.v38 = (3_i64 as u64);
            return Some(if ((l.v37 as i64) < 3_i64) { 152 } else { 153 });
        }
        152 => {
            l.v38 = ((l.v37 as i64) as u64);
            return Some(153);
        }
        153 => {
            l.v39 = (3_i64.wrapping_sub((l.v37 as i64)));
            l.v40 = (memcmp(&[0_i64, 0_i64, 0_i64]) as i32);
            return Some(if ((l.v40 as i64) != 0_i64) { 154 } else { 155 });
        }
        154 => {
            l.v39 = (l.v40 as i64);
            return Some(155);
        }
        155 => {
            l.v41 = (((if (l.v39 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v39 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v32 = (l.v32 as i64).wrapping_add(1_i64) as i64;
            l.v2 = (l.v2 as i64).wrapping_sub(24_i64);
            l.v33 = l.v35;
            return Some(if ((l.v41 as i64) == 1_i64) { 148 } else { 156 });
        }
        156 => {
            return Some(if ((l.v41 as i64) == 0_i64) { 157 } else { 187 });
        }
        157 => {
            l.v42 = (l.v17.wrapping_add((32_i64.wrapping_mul(l.v32))));
            l.v43 = (l.v42 as i8);
            l.v44 = l.v173;
            return Some(match l.v42 {
                0_i64 => 159, /* unrecovered variant at 0xa69150 */
                1_i64 => 161, /* unrecovered variant at 0xa69150 */
                2_i64 => 163, /* unrecovered variant at 0xa69150 */
                3_i64 => 165, /* unrecovered variant at 0xa69150 */
                4_i64 => 177, /* unrecovered variant at 0xa69150 */
                5_i64 => 179, /* unrecovered variant at 0xa69150 */
                _ => 186, /* unrecovered default arm at 0xa69150 */
            });
        }
        158 => {
            return Some(159);
        }
        159 => {
            return Some(172);
        }
        _ => None,
    }
}

// split-helper 5/13 | addr=0xa69150 | source=crates/kr-data/src/utils.rs:1783 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a69150_part4(l: &mut LocalsA69150, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a1bcf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a1bef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            let _ = ((l.v194.wrapping_add(0_i64)), (l.v42.wrapping_add(1_i64)));
            return Some(172);
        }
        162 => {
            return Some(163);
        }
        163 => {
            l.v195 = ((l.v42.wrapping_add(8_i64)) as i128);
            return Some(172);
        }
        164 => {
            return Some(165);
        }
        165 => {
            l.v50 = (l.v42.wrapping_add(24_i64));
            return Some(if (l.v50 != 0_i64) { 166 } else { 170 });
        }
        166 => {
            l.v51 = (l.v42 as i8);
            l.v52 = (l.v42.wrapping_add(16_i64));
            l.v53 = malloc(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v42.wrapping_add(24_i64))]); 0_i64 })]);
            return Some(if (l.v53 == 0_i64) { 167 } else { 169 });
        }
        167 => {
            return Some(471);
        }
        168 => {
            return Some(169);
        }
        169 => {
            l.v54 = l.v53;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v43 = ((l.v51 as i64) as i8);
            l.v44 = l.v173;
            return Some(171);
        }
        170 => {
            l.v54 = 1_i64;
            return Some(171);
        }
        171 => {
            let _ = ((l.v195 as i64), l.v50);
            let _ = (((l.v195 as i64).wrapping_add(1_i64)), l.v54);
            l.v196 = l.v50;
            return Some(172);
        }
        172 => {
            l.v178 = ((l.v43 as i64) as i8);
            l.v193 = ((l.v43 as i64) as i8);
            l.v185 = ((l.v195 as i64).wrapping_add(1_i64));
            l.v187 = (l.v195 as i64);
            l.v188 = l.v196;
            l.v189 = ((((((l.v189 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i128);
            let _ = sub_9e0100(&[0_i64]);
            l.v7 = l.v168;
            l.v57 = (l.v44.wrapping_add(232_i64));
            l.v169 = l.v57;
            return Some(if (l.v168 == 0_i64) { 173 } else { 175 });
        }
        173 => {
            return Some(258);
        }
        174 => {
            return Some(175);
        }
        175 => {
            return Some(197);
        }
        176 => {
            return Some(177);
        }
        177 => {
            l.v49 = (l.v42 as i8);
            let _ = sub_a1bcf0(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v42.wrapping_add(16_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v42.wrapping_add(24_i64))]); 0_i64 })]);
            l.v43 = ((l.v49 as i64) as i8);
            l.v44 = l.v173;
            return Some(172);
        }
        178 => {
            return Some(179);
        }
        179 => {
            return Some(if ((l.v42.wrapping_add(24_i64)) != 0_i64) { 180 } else { 183 });
        }
        180 => {
            l.v55 = (l.v42 as i8);
            l.v56 = (l.v42.wrapping_add(8_i64));
            return Some(if (l.v56 == 0_i64) { 181 } else { 182 });
        }
        181 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(182);
        }
        182 => {
            let _ = sub_a1bef0(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v42.wrapping_add(16_i64))]); 0_i64 })]);
            l.v43 = ((l.v55 as i64) as i8);
            l.v44 = l.v173;
            return Some(184);
        }
        183 => {
            let _ = ((l.v189 as i64), 0_i64);
            l.v190 = 0_i64;
            return Some(184);
        }
        184 => {
            l.v196 = l.v190;
            l.v195 = ((l.v189 as i64) as i128);
            return Some(172);
        }
        185 => {
            return Some(186);
        }
        186 => {
            return Some(187);
        }
        187 => {
            return Some(188);
        }
        188 => {
            return Some(if (l.v169 != 0_i64) { 189 } else { 191 });
        }
        189 => {
            l.v169 = (l.v169 as i64).wrapping_sub(1_i64) as i64;
            l.v17 = (l.v17.wrapping_add(((8_i64.wrapping_mul(l.v32)).wrapping_add(632_i64))));
            return Some(146);
        }
        190 => {
            return Some(191);
        }
        191 => {
            return Some(193);
        }
        192 => {
            return Some(146);
        }
        193 => {
            l.v178 = (0_i64 as i8);
            return Some(194);
        }
        194 => {
            l.v7 = l.v168;
            return Some(195);
        }
        195 => {
            l.v57 = (l.v173.wrapping_add(232_i64));
            l.v169 = l.v57;
            return Some(if (l.v7 != 0_i64) { 196 } else { 246 });
        }
        196 => {
            return Some(197);
        }
        197 => {
            l.v2 = 0_i64;
            l.j = l.v57;
            return Some(198);
        }
        198 => {
            return Some(if true { 199 } else { 245 });
        }
        199 => {
            l.v68 = (l.v7.wrapping_add(360_i64));
            l.v162 = l.v7;
            l.v174 = (l.v7.wrapping_add(626_i64));
            l.v69 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v174))));
            l.v70 = -1_i64;
            return Some(201);
        }
        _ => None,
    }
}

// split-helper 6/13 | addr=0xa69150 | source=crates/kr-data/src/utils.rs:1783 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a69150_part5(l: &mut LocalsA69150, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.j = (l.j as i64).wrapping_sub(1_i64) as i64;
            return Some(198);
        }
        201 => {
            return Some(if (l.v69 == 0_i64) { 202 } else { 204 });
        }
        202 => {
            l.v70 = l.v174;
            return Some(241);
        }
        203 => {
            return Some(204);
        }
        204 => {
            l.v71 = (l.v68.wrapping_add(24_i64));
            l.v72 = ((l.v68.wrapping_add(16_i64)) as u64);
            l.v73 = (((l.v72 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v72 as i64) >= 4_i64) { 205 } else { 206 });
        }
        205 => {
            l.v72 = (4_i64 as u64);
            return Some(206);
        }
        206 => {
            l.v74 = ((l.v73 as i64).wrapping_neg());
            l.v75 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v68.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v75 as i64) != 0_i64) { 207 } else { 208 });
        }
        207 => {
            l.v74 = (l.v75 as i64);
            return Some(208);
        }
        208 => {
            l.v76 = (((if (l.v74 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v74 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v70 = (l.v70 as i64).wrapping_add(1_i64) as i64;
            l.v69 = (l.v69 as i64).wrapping_sub(24_i64);
            l.v68 = l.v71;
            return Some(if ((l.v76 as i64) == 1_i64) { 201 } else { 209 });
        }
        209 => {
            return Some(if ((l.v76 as i64) == 0_i64) { 210 } else { 240 });
        }
        210 => {
            l.v77 = ((32_i64.wrapping_mul(l.v70)).wrapping_add(l.v162));
            return Some(match l.v77 {
                0_i64 => 212, /* unrecovered variant at 0xa69150 */
                1_i64 => 214, /* unrecovered variant at 0xa69150 */
                2_i64 => 219, /* unrecovered variant at 0xa69150 */
                3_i64 => 230, /* unrecovered variant at 0xa69150 */
                _ => 236, /* unrecovered default arm at 0xa69150 */
            });
        }
        211 => {
            return Some(212);
        }
        212 => {
            return Some(234);
        }
        213 => {
            return Some(214);
        }
        214 => {
            return Some(if ((l.v77.wrapping_add(1_i64)) == 0_i64) { 215 } else { 217 });
        }
        215 => {
            return Some(234);
        }
        216 => {
            return Some(217);
        }
        217 => {
            return Some(237);
        }
        218 => {
            return Some(219);
        }
        219 => {
            l.v83 = (l.v77.wrapping_add(8_i64));
            return Some(if (l.v83 == 2_i64) { 220 } else { 221 });
        }
        220 => {
            l.v84 = ((l.v77.wrapping_add(16_i64)) as f64);
            return Some(225);
        }
        221 => {
            return Some(if (l.v83 == 1_i64) { 222 } else { 223 });
        }
        222 => {
            l.v84 = ((l.v77.wrapping_add(16_i64)) as f64);
            return Some(224);
        }
        223 => {
            l.v85 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v77.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v84 = (((_mm_unpackhi_pd(&[(l.v85 as i64), (l.v85 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v85 as i64).wrapping_add(0_i64)))) as f64);
            return Some(224);
        }
        224 => {
            return Some(225);
        }
        225 => {
            return Some(if ((l.v84 as i64) != ((0.0_f64).to_bits() as i64)) { 226 } else { 228 });
        }
        226 => {
            return Some(237);
        }
        227 => {
            return Some(228);
        }
        228 => {
            return Some(234);
        }
        229 => {
            return Some(230);
        }
        230 => {
            return Some(if ((l.v77.wrapping_add(24_i64)) != 0_i64) { 231 } else { 233 });
        }
        231 => {
            return Some(237);
        }
        232 => {
            return Some(233);
        }
        233 => {
            return Some(234);
        }
        234 => {
            l.v7 = l.v168;
            return Some(258);
        }
        235 => {
            return Some(236);
        }
        236 => {
            return Some(237);
        }
        237 => {
            l.v78 = 0_i64;
            l.v79 = 4_i64;
            l.v82 = l.v168;
            l.v7 = l.v168;
            l.v80 = l.v169;
            l.v81 = l.v169;
            return Some(259);
        }
        238 => {
            return Some(239);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/13 | addr=0xa69150 | source=crates/kr-data/src/utils.rs:1783 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a69150_part6(l: &mut LocalsA69150, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a374c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6a970 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6abc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            l.v7 = l.v168;
            return Some(if (l.j == 0_i64) { 242 } else { 244 });
        }
        242 => {
            return Some(245);
        }
        243 => {
            return Some(244);
        }
        244 => {
            l.v7 = (l.v162.wrapping_add(((8_i64.wrapping_mul(l.v70)).wrapping_add(632_i64))));
            return Some(198);
        }
        245 => {
            return Some(246);
        }
        246 => {
            return Some(255);
        }
        247 => {
            return Some(248);
        }
        248 => {
            l.v17 = l.v168;
            return Some(if ((l.v16.wrapping_add(24_i64)) == 0_i64) { 249 } else { 251 });
        }
        249 => {
            return Some(49);
        }
        250 => {
            return Some(251);
        }
        251 => {
            return Some(145);
        }
        252 => {
            return Some(253);
        }
        253 => {
            l.v17 = l.v168;
            return Some(145);
        }
        254 => {
            return Some(255);
        }
        255 => {
            return Some(257);
        }
        256 => {
            l.v188 = 0_i64;
            l.v185 = 1_i64;
            l.v178 = (3_i64 as i8);
            l.v187 = 0_i64;
            return Some(257);
        }
        257 => {
            return Some(258);
        }
        258 => {
            l.v78 = 0_i64;
            l.v79 = 8_i64;
            l.v80 = l.v169;
            l.v81 = l.v169;
            l.v82 = l.v7;
            return Some(259);
        }
        259 => {
            let _ = sub_a6a970(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_a6a970(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_a6a970(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_a6a970(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_a6a970(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_a6a970(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = ((l.v189 as i64), l.v197);
            let _ = (((l.v189 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_a6a970(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_a6a970(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (l.v82 == 0_i64) { 260 } else { 268 });
        }
        260 => {
            let _ = sub_a6a970(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v97 = l.v168;
            l.v164 = -1_i64;
            l.v183 = (-1_i64 as i8);
            return Some(261);
        }
        261 => {
            l.v141 = l.v200;
            l.v142 = l.v97;
            let _ = sub_a6a970(&[(0_i64.wrapping_add(496_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_a6a970(&[(0_i64.wrapping_add(528_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_a6a970(&[(0_i64.wrapping_add(560_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_a6a970(&[(0_i64.wrapping_add(592_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_a6a970(&[(0_i64.wrapping_add(624_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_a6a970(&[(0_i64.wrapping_add(656_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_a6a970(&[(0_i64.wrapping_add(688_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_a6a970(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v143 = ((l.v201.wrapping_add(0_i64)) as i8);
            let _ = sub_a6a970(&[(0_i64.wrapping_add(720_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_a6a970(&[(0_i64.wrapping_add(752_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_a6a970(&[(0_i64.wrapping_add(784_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_a6a970(&[(0_i64.wrapping_add(816_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = ((l.v189 as i64), 0_i64);
            let _ = (((l.v189 as i64).wrapping_add(1_i64)), 4_i64);
            l.v190 = (((((l.v190 as i64) >> 8) << 8) | ((2_i64 as u8) as i64)));
            l.v191 = (0_i64 as i128);
            let _ = sub_a6abc0(&[(0_i64.wrapping_add(80_i64)), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = ((l.v189 as i64), 0_i64);
            let _ = (((l.v189 as i64).wrapping_add(1_i64)), 4_i64);
            l.v190 = (((((l.v190 as i64) >> 8) << 8) | ((2_i64 as u8) as i64)));
            let _ = ((l.v191 as i64), 0_i64);
            let _ = (((l.v191 as i64).wrapping_add(1_i64)), 1_i64);
            let _ = sub_a6abc0(&[(0_i64.wrapping_add(112_i64)), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = ((l.v189 as i64), 0_i64);
            let _ = (((l.v189 as i64).wrapping_add(1_i64)), 5_i64);
            l.v190 = (((((l.v190 as i64) >> 8) << 8) | ((2_i64 as u8) as i64)));
            l.v191 = (0_i64 as i128);
            let _ = sub_a6abc0(&[(0_i64.wrapping_add(144_i64)), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_a6a970(&[(0_i64.wrapping_add(848_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_a6a970(&[(0_i64.wrapping_add(880_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_a6a970(&[(0_i64.wrapping_add(912_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v144 = (l.v207 as i128);
            let _ = ((l.v141.wrapping_add(192_i64)), (l.v207.wrapping_add(2_i64)));
            let _ = ((l.v141.wrapping_add(176_i64)), (l.v144 as i64));
            l.v145 = (l.v208 as i128);
            let _ = ((l.v141.wrapping_add(224_i64)), (l.v208.wrapping_add(2_i64)));
            let _ = ((l.v141.wrapping_add(208_i64)), (l.v145 as i64));
            l.v146 = (l.v209 as i128);
            let _ = ((l.v141.wrapping_add(256_i64)), (l.v209.wrapping_add(2_i64)));
            let _ = ((l.v141.wrapping_add(240_i64)), (l.v146 as i64));
            l.v147 = (l.v210 as i128);
            let _ = ((l.v141.wrapping_add(288_i64)), (l.v210.wrapping_add(2_i64)));
            let _ = ((l.v141.wrapping_add(272_i64)), (l.v147 as i64));
            let _ = qmemcpy(&[(l.v141.wrapping_add(304_i64)), l.v211, 32_i64]);
            let _ = (l.v141, (l.v204 as i64));
            let _ = ((l.v141.wrapping_add(16_i64)), l.v205);
            let _ = ((l.v141.wrapping_add(48_i64)), (l.v178 as i64));
            l.v148 = (l.v194 as i32);
            let _ = ((l.v141.wrapping_add(52_i64)), (l.v194.wrapping_add(3_i64)));
            let _ = ((l.v141.wrapping_add(49_i64)), (l.v148 as i64));
            let _ = ((l.v141.wrapping_add(56_i64)), l.v187);
            let _ = ((l.v141.wrapping_add(64_i64)), l.v185);
            let _ = ((l.v141.wrapping_add(72_i64)), l.v188);
            l.v149 = (l.v212 as i128);
            let _ = ((l.v141.wrapping_add(352_i64)), (l.v212.wrapping_add(2_i64)));
            let _ = ((l.v141.wrapping_add(336_i64)), (l.v149 as i64));
            let _ = qmemcpy(&[(l.v141.wrapping_add(368_i64)), l.v213, 32_i64]);
            let _ = ((l.v141.wrapping_add(400_i64)), (l.v183 as i64));
            l.v150 = ((l.v214.wrapping_add(1_i64)) as i128);
            let _ = ((l.v141.wrapping_add(416_i64)), (l.v214.wrapping_add(2_i64)));
            let _ = ((l.v141.wrapping_add(401_i64)), (l.v150 as i64));
            l.v151 = (l.v206 as i128);
            let _ = ((l.v141.wrapping_add(448_i64)), (l.v206.wrapping_add(2_i64)));
            let _ = ((l.v141.wrapping_add(432_i64)), (l.v151 as i64));
            l.v152 = (l.v203 as i128);
            let _ = ((l.v141.wrapping_add(480_i64)), (l.v203.wrapping_add(2_i64)));
            let _ = ((l.v141.wrapping_add(464_i64)), (l.v152 as i64));
            let _ = ((l.v141.wrapping_add(24_i64)), l.v164);
            let _ = ((l.v141.wrapping_add(32_i64)), l.v2);
            let _ = ((l.v141.wrapping_add(40_i64)), 7_i64);
            let _ = ((l.v141.wrapping_add(944_i64)), 0_i64);
            let _ = ((l.v141.wrapping_add(952_i64)), 12_i64);
            let _ = ((l.v141.wrapping_add(988_i64)), (if ((l.v143 as i64) != -1_i64) { 1_i64 } else { 0_i64 }));
            let _ = ((l.v141.wrapping_add(960_i64)), 0_i64);
            let _ = ((l.v141.wrapping_add(968_i64)), 19_i64);
            let _ = ((l.v141.wrapping_add(989_i64)), 1_i64);
            let _ = ((l.v141.wrapping_add(984_i64)), 2697513_i64);
            let _ = ((l.v141.wrapping_add(976_i64)), 4636737291354636288_i64);
            return Some(if (l.v197 != 0_i64) { 262 } else { 263 });
        }
        262 => {
            let _ = free(&[0_i64]);
            return Some(263);
        }
        263 => {
            l.result = sub_a374c0(&[0_i64]);
            return Some(if ((((l.v201.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 264 } else { 266 });
        }
        264 => {
            l._ret = sub_9e0100(&[0_i64]);
            return None;
        }
        265 => {
            return Some(266);
        }
        266 => {
            l._ret = l.result;
            return None;
        }
        267 => {
            return Some(268);
        }
        268 => {
            l.v172 = l.v80;
            l.v86 = l.v82;
            return Some(269);
        }
        269 => {
            return Some(if (2_i64 != 0_i64) { 270 } else { 322 });
        }
        270 => {
            l.v87 = (l.v86.wrapping_add(360_i64));
            l.v163 = l.v86;
            l.v182 = (l.v86.wrapping_add(626_i64));
            l.v88 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v182))));
            l.v89 = -1_i64;
            return Some(271);
        }
        271 => {
            return Some(if (l.v88 == 0_i64) { 272 } else { 274 });
        }
        272 => {
            l.v89 = l.v182;
            return Some(317);
        }
        273 => {
            return Some(274);
        }
        274 => {
            l.v2 = (l.v87.wrapping_add(24_i64));
            l.v90 = ((l.v87.wrapping_add(16_i64)) as u64);
            l.v91 = (((l.v90 as i64).wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v90 as i64) >= 3_i64) { 275 } else { 276 });
        }
        275 => {
            l.v90 = (3_i64 as u64);
            return Some(276);
        }
        276 => {
            l.v92 = ((l.v91 as i64).wrapping_neg());
            l.v93 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v87.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v93 as i64) != 0_i64) { 277 } else { 278 });
        }
        277 => {
            l.v92 = (l.v93 as i64);
            return Some(278);
        }
        278 => {
            l.v94 = (((if (l.v92 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v92 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v89 = (l.v89 as i64).wrapping_add(1_i64) as i64;
            l.v88 = (l.v88 as i64).wrapping_sub(24_i64);
            l.v87 = l.v2;
            return Some(if ((l.v94 as i64) == 1_i64) { 271 } else { 279 });
        }
        279 => {
            return Some(if ((l.v94 as i64) == 0_i64) { 280 } else { 316 });
        }
        _ => None,
    }
}

// split-helper 8/13 | addr=0xa69150 | source=crates/kr-data/src/utils.rs:1783 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a69150_part7(l: &mut LocalsA69150, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6abc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            l.v96 = ((32_i64.wrapping_mul(l.v89)).wrapping_add(l.v163));
            return Some(match l.v96 {
                0_i64 => 282, /* unrecovered variant at 0xa69150 */
                1_i64 => 284, /* unrecovered variant at 0xa69150 */
                2_i64 => 289, /* unrecovered variant at 0xa69150 */
                3_i64 => 307, /* unrecovered variant at 0xa69150 */
                _ => 312, /* unrecovered default arm at 0xa69150 */
            });
        }
        281 => {
            return Some(282);
        }
        282 => {
            return Some(323);
        }
        283 => {
            return Some(284);
        }
        284 => {
            return Some(if ((l.v96.wrapping_add(1_i64)) == 0_i64) { 285 } else { 287 });
        }
        285 => {
            return Some(323);
        }
        286 => {
            return Some(287);
        }
        287 => {
            return Some(305);
        }
        288 => {
            return Some(289);
        }
        289 => {
            l.v98 = (l.v96.wrapping_add(8_i64));
            return Some(if (l.v98 == 2_i64) { 290 } else { 294 });
        }
        290 => {
            return Some(if ((l.v96.wrapping_add(16_i64)) == ((0.0_f64).to_bits() as i64)) { 291 } else { 293 });
        }
        291 => {
            return Some(323);
        }
        292 => {
            return Some(293);
        }
        293 => {
            return Some(304);
        }
        294 => {
            return Some(if (l.v98 == 1_i64) { 295 } else { 299 });
        }
        295 => {
            return Some(if ((l.v96.wrapping_add(16_i64)) == ((0.0_f64).to_bits() as i64)) { 296 } else { 298 });
        }
        296 => {
            return Some(323);
        }
        297 => {
            return Some(298);
        }
        298 => {
            return Some(303);
        }
        299 => {
            l.v99 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v96.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            return Some(if (((_mm_unpackhi_pd(&[(l.v99 as i64), (l.v99 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v99 as i64).wrapping_add(0_i64)))) == ((0.0_f64).to_bits() as i64)) { 300 } else { 302 });
        }
        300 => {
            return Some(323);
        }
        301 => {
            return Some(302);
        }
        302 => {
            return Some(303);
        }
        303 => {
            return Some(304);
        }
        304 => {
            return Some(305);
        }
        305 => {
            let _ = ((l.v189 as i64), 0_i64);
            let _ = (((l.v189 as i64).wrapping_add(1_i64)), 3_i64);
            l.v190 = (((((l.v190 as i64) >> 8) << 8) | ((2_i64 as u8) as i64)));
            let _ = ((l.v191 as i64), 0_i64);
            let _ = (((l.v191 as i64).wrapping_add(1_i64)), 3_i64);
            let _ = sub_a6abc0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v110 = ((l.v214.wrapping_add(0_i64)) as i8);
            return Some(314);
        }
        306 => {
            return Some(307);
        }
        307 => {
            return Some(if ((l.v96.wrapping_add(24_i64)) == 0_i64) { 308 } else { 310 });
        }
        308 => {
            return Some(323);
        }
        309 => {
            return Some(310);
        }
        310 => {
            return Some(305);
        }
        311 => {
            return Some(312);
        }
        312 => {
            return Some(305);
        }
        313 => {
            return Some(314);
        }
        314 => {
            return Some(371);
        }
        315 => {
            return Some(316);
        }
        316 => {
            return Some(317);
        }
        317 => {
            return Some(if (0_i64 != 0_i64) { 318 } else { 320 });
        }
        318 => {
            l.v86 = (l.v163.wrapping_add(((8_i64.wrapping_mul(l.v89)).wrapping_add(632_i64))));
            return Some(269);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/13 | addr=0xa69150 | source=crates/kr-data/src/utils.rs:1783 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a69150_part8(l: &mut LocalsA69150, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(322);
        }
        321 => {
            return Some(269);
        }
        322 => {
            return Some(323);
        }
        323 => {
            l.v184 = l.v172;
            l.v100 = l.v168;
            return Some(324);
        }
        324 => {
            return Some(if (2_i64 != 0_i64) { 325 } else { 370 });
        }
        325 => {
            l.v101 = (l.v100.wrapping_add(360_i64));
            l.v165 = l.v100;
            l.v175 = (l.v100.wrapping_add(626_i64));
            l.v102 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v175))));
            l.v103 = -1_i64;
            return Some(326);
        }
        326 => {
            return Some(if (l.v102 == 0_i64) { 327 } else { 329 });
        }
        327 => {
            l.v103 = l.v175;
            return Some(365);
        }
        328 => {
            return Some(329);
        }
        329 => {
            l.v2 = (l.v101.wrapping_add(24_i64));
            l.v104 = ((l.v101.wrapping_add(16_i64)) as u64);
            l.v105 = (((l.v104 as i64).wrapping_sub(7_i64)) as u64);
            return Some(if ((l.v104 as i64) >= 7_i64) { 330 } else { 331 });
        }
        330 => {
            l.v104 = (7_i64 as u64);
            return Some(331);
        }
        331 => {
            l.v106 = ((l.v105 as i64).wrapping_neg());
            l.v107 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v101.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v107 as i64) != 0_i64) { 332 } else { 333 });
        }
        332 => {
            l.v106 = (l.v107 as i64);
            return Some(333);
        }
        333 => {
            l.v108 = (((if (l.v106 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v106 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v103 = (l.v103 as i64).wrapping_add(1_i64) as i64;
            l.v102 = (l.v102 as i64).wrapping_sub(24_i64);
            l.v101 = l.v2;
            return Some(if ((l.v108 as i64) == 1_i64) { 326 } else { 334 });
        }
        334 => {
            return Some(if ((l.v108 as i64) == 0_i64) { 335 } else { 364 });
        }
        335 => {
            l.v109 = ((32_i64.wrapping_mul(l.v103)).wrapping_add(l.v165));
            l.v110 = (-1_i64 as i8);
            return Some(match l.v109 {
                0_i64 => 337, /* unrecovered variant at 0xa69150 */
                1_i64 => 339, /* unrecovered variant at 0xa69150 */
                2_i64 => 344, /* unrecovered variant at 0xa69150 */
                3_i64 => 355, /* unrecovered variant at 0xa69150 */
                _ => 360, /* unrecovered default arm at 0xa69150 */
            });
        }
        336 => {
            return Some(337);
        }
        337 => {
            return Some(371);
        }
        338 => {
            return Some(339);
        }
        339 => {
            return Some(if ((l.v109.wrapping_add(1_i64)) != 0_i64) { 340 } else { 342 });
        }
        340 => {
            return Some(305);
        }
        341 => {
            return Some(342);
        }
        342 => {
            return Some(362);
        }
        343 => {
            return Some(344);
        }
        344 => {
            l.v111 = (l.v109.wrapping_add(8_i64));
            return Some(if (l.v111 == 2_i64) { 345 } else { 346 });
        }
        345 => {
            l.v112 = ((l.v109.wrapping_add(16_i64)) as f64);
            return Some(350);
        }
        346 => {
            return Some(if (l.v111 == 1_i64) { 347 } else { 348 });
        }
        347 => {
            l.v112 = ((l.v109.wrapping_add(16_i64)) as f64);
            return Some(349);
        }
        348 => {
            l.v113 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v109.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v112 = (((_mm_unpackhi_pd(&[(l.v113 as i64), (l.v113 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v113 as i64).wrapping_add(0_i64)))) as f64);
            return Some(349);
        }
        349 => {
            return Some(350);
        }
        350 => {
            return Some(if ((l.v112 as i64) != ((0.0_f64).to_bits() as i64)) { 351 } else { 353 });
        }
        351 => {
            return Some(305);
        }
        352 => {
            return Some(353);
        }
        353 => {
            return Some(362);
        }
        354 => {
            return Some(355);
        }
        355 => {
            return Some(if ((l.v109.wrapping_add(24_i64)) != 0_i64) { 356 } else { 358 });
        }
        356 => {
            return Some(305);
        }
        357 => {
            return Some(358);
        }
        358 => {
            return Some(362);
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/13 | addr=0xa69150 | source=crates/kr-data/src/utils.rs:1783 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a69150_part9(l: &mut LocalsA69150, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6a970 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(305);
        }
        361 => {
            return Some(362);
        }
        362 => {
            return Some(371);
        }
        363 => {
            return Some(364);
        }
        364 => {
            return Some(365);
        }
        365 => {
            return Some(if (l.v184 != 0_i64) { 366 } else { 368 });
        }
        366 => {
            l.v184 = (l.v184 as i64).wrapping_sub(1_i64) as i64;
            l.v100 = (l.v165.wrapping_add(((8_i64.wrapping_mul(l.v103)).wrapping_add(632_i64))));
            return Some(324);
        }
        367 => {
            return Some(368);
        }
        368 => {
            return Some(370);
        }
        369 => {
            return Some(324);
        }
        370 => {
            l.v110 = (-1_i64 as i8);
            return Some(371);
        }
        371 => {
            l.v183 = ((l.v110 as i64) as i8);
            l.v80 = l.v172;
            let _ = sub_a6a970(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v97 = l.v168;
            return Some(if (l.v168 == 0_i64) { 372 } else { 374 });
        }
        372 => {
            l.v164 = -1_i64;
            return Some(261);
        }
        373 => {
            return Some(374);
        }
        374 => {
            l.v176 = l.v172;
            return Some(375);
        }
        375 => {
            l.v114 = (l.v97.wrapping_add(360_i64));
            l.v166 = l.v97;
            l.v192 = (l.v97.wrapping_add(626_i64));
            l.v115 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v192))));
            l.v116 = -1_i64;
            return Some(376);
        }
        376 => {
            return Some(if (l.v115 == 0_i64) { 377 } else { 431 });
        }
        377 => {
            l.v116 = l.v192;
            return Some(378);
        }
        378 => {
            return Some(if (l.v176 != 0_i64) { 379 } else { 381 });
        }
        379 => {
            l.v176 = (l.v176 as i64).wrapping_sub(1_i64) as i64;
            l.v97 = (l.v166.wrapping_add(((8_i64.wrapping_mul(l.v116)).wrapping_add(632_i64))));
            return Some(375);
        }
        380 => {
            return Some(381);
        }
        381 => {
            return Some(382);
        }
        382 => {
            l.v50 = 8_i64;
            l.v2 = 0_i64;
            l.v177 = l.v172;
            l.v126 = l.v168;
            return Some(383);
        }
        383 => {
            return Some(if (2_i64 != 0_i64) { 384 } else { 429 });
        }
        384 => {
            l.v127 = (l.v126.wrapping_add(360_i64));
            l.v167 = l.v126;
            l.v192 = (l.v126.wrapping_add(626_i64));
            l.v128 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v192))));
            l.v129 = -1_i64;
            return Some(385);
        }
        385 => {
            return Some(if (l.v128 == 0_i64) { 386 } else { 388 });
        }
        386 => {
            l.v129 = l.v192;
            return Some(424);
        }
        387 => {
            return Some(388);
        }
        388 => {
            l.v130 = (l.v127.wrapping_add(24_i64));
            l.v131 = ((l.v127.wrapping_add(16_i64)) as u64);
            l.v132 = (((l.v131 as i64).wrapping_sub(8_i64)) as u64);
            return Some(if ((l.v131 as i64) >= 8_i64) { 389 } else { 390 });
        }
        389 => {
            l.v131 = (8_i64 as u64);
            return Some(390);
        }
        390 => {
            l.v133 = ((l.v132 as i64).wrapping_neg());
            l.v134 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v127.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v134 as i64) != 0_i64) { 391 } else { 392 });
        }
        391 => {
            l.v133 = (l.v134 as i64);
            return Some(392);
        }
        392 => {
            l.v135 = (((if (l.v133 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v133 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v129 = (l.v129 as i64).wrapping_add(1_i64) as i64;
            l.v128 = (l.v128 as i64).wrapping_sub(24_i64);
            l.v127 = l.v130;
            return Some(if ((l.v135 as i64) == 1_i64) { 385 } else { 393 });
        }
        393 => {
            return Some(if ((l.v135 as i64) == 0_i64) { 394 } else { 423 });
        }
        394 => {
            l.v136 = ((32_i64.wrapping_mul(l.v129)).wrapping_add(l.v167));
            return Some(match l.v136 {
                0_i64 => 396, /* unrecovered variant at 0xa69150 */
                1_i64 => 398, /* unrecovered variant at 0xa69150 */
                2_i64 => 403, /* unrecovered variant at 0xa69150 */
                3_i64 => 414, /* unrecovered variant at 0xa69150 */
                _ => 419, /* unrecovered default arm at 0xa69150 */
            });
        }
        395 => {
            return Some(396);
        }
        396 => {
            return Some(421);
        }
        397 => {
            return Some(398);
        }
        398 => {
            return Some(if ((l.v136.wrapping_add(1_i64)) != 0_i64) { 399 } else { 401 });
        }
        399 => {
            return Some(467);
        }
        _ => None,
    }
}

// split-helper 11/13 | addr=0xa69150 | source=crates/kr-data/src/utils.rs:1783 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a69150_part10(l: &mut LocalsA69150, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(401);
        }
        401 => {
            return Some(421);
        }
        402 => {
            return Some(403);
        }
        403 => {
            l.v137 = (l.v136.wrapping_add(8_i64));
            return Some(if (l.v137 == 2_i64) { 404 } else { 405 });
        }
        404 => {
            l.v138 = ((l.v136.wrapping_add(16_i64)) as f64);
            return Some(409);
        }
        405 => {
            return Some(if (l.v137 == 1_i64) { 406 } else { 407 });
        }
        406 => {
            l.v138 = ((l.v136.wrapping_add(16_i64)) as f64);
            return Some(408);
        }
        407 => {
            l.v139 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v136.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v138 = (((_mm_unpackhi_pd(&[(l.v139 as i64), (l.v139 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v139 as i64).wrapping_add(0_i64)))) as f64);
            return Some(408);
        }
        408 => {
            return Some(409);
        }
        409 => {
            return Some(if ((l.v138 as i64) != ((0.0_f64).to_bits() as i64)) { 410 } else { 412 });
        }
        410 => {
            return Some(467);
        }
        411 => {
            return Some(412);
        }
        412 => {
            return Some(421);
        }
        413 => {
            return Some(414);
        }
        414 => {
            return Some(if ((l.v136.wrapping_add(24_i64)) != 0_i64) { 415 } else { 417 });
        }
        415 => {
            return Some(467);
        }
        416 => {
            return Some(417);
        }
        417 => {
            return Some(421);
        }
        418 => {
            return Some(419);
        }
        419 => {
            return Some(467);
        }
        420 => {
            return Some(421);
        }
        421 => {
            l.v97 = l.v168;
            l.v80 = l.v172;
            l.v164 = -1_i64;
            return Some(261);
        }
        422 => {
            return Some(423);
        }
        423 => {
            return Some(424);
        }
        424 => {
            l.v97 = l.v168;
            return Some(if (l.v177 != 0_i64) { 425 } else { 427 });
        }
        425 => {
            l.v177 = (l.v177 as i64).wrapping_sub(1_i64) as i64;
            l.v126 = (l.v167.wrapping_add(((8_i64.wrapping_mul(l.v129)).wrapping_add(632_i64))));
            return Some(383);
        }
        426 => {
            return Some(427);
        }
        427 => {
            return Some(429);
        }
        428 => {
            return Some(383);
        }
        429 => {
            l.v164 = -1_i64;
            l.v80 = l.v172;
            return Some(261);
        }
        430 => {
            return Some(431);
        }
        431 => {
            l.v117 = (l.v114.wrapping_add(24_i64));
            l.v118 = ((l.v114.wrapping_add(16_i64)) as u64);
            l.v119 = (((l.v118 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v118 as i64) >= 4_i64) { 432 } else { 433 });
        }
        432 => {
            l.v118 = (4_i64 as u64);
            return Some(433);
        }
        433 => {
            l.v50 = ((l.v119 as i64).wrapping_neg());
            l.v120 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v114.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v120 as i64) != 0_i64) { 434 } else { 435 });
        }
        434 => {
            l.v50 = (l.v120 as i64);
            return Some(435);
        }
        435 => {
            l.v121 = (((if (l.v50 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v50 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v116 = (l.v116 as i64).wrapping_add(1_i64) as i64;
            l.v115 = (l.v115 as i64).wrapping_sub(24_i64);
            l.v114 = l.v117;
            return Some(if ((l.v121 as i64) == 1_i64) { 376 } else { 436 });
        }
        436 => {
            return Some(if ((l.v121 as i64) != 0_i64) { 437 } else { 439 });
        }
        437 => {
            return Some(378);
        }
        438 => {
            return Some(439);
        }
        439 => {
            l.v122 = ((32_i64.wrapping_mul(l.v116)).wrapping_add(l.v166));
            return Some(match l.v122 {
                0_i64 => 441, /* unrecovered variant at 0xa69150 */
                1_i64 => 443, /* unrecovered variant at 0xa69150 */
                2_i64 => 448, /* unrecovered variant at 0xa69150 */
                3_i64 => 459, /* unrecovered variant at 0xa69150 */
                _ => 464, /* unrecovered default arm at 0xa69150 */
            });
        }
        _ => None,
    }
}

// split-helper 12/13 | addr=0xa69150 | source=crates/kr-data/src/utils.rs:1783 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a69150_part11(l: &mut LocalsA69150, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_a6a970 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(441);
        }
        441 => {
            return Some(382);
        }
        442 => {
            return Some(443);
        }
        443 => {
            return Some(if ((l.v122.wrapping_add(1_i64)) == 0_i64) { 444 } else { 446 });
        }
        444 => {
            return Some(382);
        }
        445 => {
            return Some(446);
        }
        446 => {
            return Some(466);
        }
        447 => {
            return Some(448);
        }
        448 => {
            l.v123 = (l.v122.wrapping_add(8_i64));
            return Some(if (l.v123 == 2_i64) { 449 } else { 450 });
        }
        449 => {
            l.v124 = ((l.v122.wrapping_add(16_i64)) as f64);
            return Some(454);
        }
        450 => {
            return Some(if (l.v123 == 1_i64) { 451 } else { 452 });
        }
        451 => {
            l.v124 = ((l.v122.wrapping_add(16_i64)) as f64);
            return Some(453);
        }
        452 => {
            l.v125 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v122.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v124 = (((_mm_unpackhi_pd(&[(l.v125 as i64), (l.v125 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v125 as i64).wrapping_add(0_i64)))) as f64);
            return Some(453);
        }
        453 => {
            return Some(454);
        }
        454 => {
            return Some(if ((l.v124 as i64) == ((0.0_f64).to_bits() as i64)) { 455 } else { 457 });
        }
        455 => {
            return Some(382);
        }
        456 => {
            return Some(457);
        }
        457 => {
            return Some(466);
        }
        458 => {
            return Some(459);
        }
        459 => {
            return Some(if ((l.v122.wrapping_add(24_i64)) == 0_i64) { 460 } else { 462 });
        }
        460 => {
            return Some(382);
        }
        461 => {
            return Some(462);
        }
        462 => {
            return Some(466);
        }
        463 => {
            return Some(464);
        }
        464 => {
            return Some(466);
        }
        465 => {
            return Some(466);
        }
        466 => {
            return Some(467);
        }
        467 => {
            l.v140 = malloc(&[0_i64]);
            return Some(if (l.v140 != 0_i64) { 468 } else { 470 });
        }
        468 => {
            l.v2 = l.v140;
            let _ = ((l.v140.wrapping_add(3_i64)), 1717986918_i64);
            let _ = (l.v140, 1717986851_i64);
            l.v97 = l.v168;
            l.v80 = l.v172;
            l.v164 = 7_i64;
            return Some(261);
        }
        469 => {
            return Some(470);
        }
        470 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(471);
        }
        471 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            l._ret = sub_a6a970(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return None;
        }
        472 => {
            return Some(473);
        }
        473 => {
            return Some(if ((l.a2.wrapping_add(216_i64)) == 0_i64) { 474 } else { 476 });
        }
        474 => {
            return Some(26);
        }
        475 => {
            return Some(476);
        }
        476 => {
            return Some(20);
        }
        477 => {
            return Some(478);
        }
        478 => {
            return Some(20);
        }
        479 => {
            return Some(480);
        }
        _ => None,
    }
}

// split-helper 13/13 | addr=0xa69150 | source=crates/kr-data/src/utils.rs:1783 | blocks=480..481
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a69150_part12(l: &mut LocalsA69150, pc: usize) -> Option<usize> {
    match pc {
        480 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa69150 | size=6165B | source=crates/kr-data/src/utils.rs:1783
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_a69150(mut a1: i64, mut a2: i64) -> i64 {
    let mut l = LocalsA69150 {
        a1,
        a2,
        i: 0_i64,
        j: 0_i64,
        result: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_u64,
        v105: 0_u64,
        v106: 0_i64,
        v107: 0_i32,
        v108: 0_i8,
        v109: 0_i64,
        v11: 0_u64,
        v110: 0_i8,
        v111: 0_i64,
        v112: 0.0_f64,
        v113: 0_i128,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_u64,
        v119: 0_u64,
        v12: 0_u64,
        v120: 0_i32,
        v121: 0_i8,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0.0_f64,
        v125: 0_i128,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_u64,
        v132: 0_u64,
        v133: 0_i64,
        v134: 0_i32,
        v135: 0_i8,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0.0_f64,
        v139: 0_i128,
        v14: 0_i32,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i8,
        v144: 0_i128,
        v145: 0_i128,
        v146: 0_i128,
        v147: 0_i128,
        v148: 0_i32,
        v149: 0_i128,
        v15: 0_i8,
        v150: 0_i128,
        v151: 0_i128,
        v152: 0_i128,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i8,
        v18: 0_i64,
        v180: 0_i64,
        v182: 0_i64,
        v183: 0_i8,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_i64,
        v189: 0_i128,
        v19: 0.0_f64,
        v190: 0_i64,
        v191: 0_i128,
        v192: 0_i64,
        v193: 0_i8,
        v194: 0_i64,
        v195: 0_i128,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_i64,
        v2: 0_i64,
        v20: 0_i128,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_i128,
        v205: 0_i64,
        v206: 0_i64,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_i64,
        v213: 0_i64,
        v214: 0_i64,
        v215: 0_i64,
        v216: 0_i8,
        v217: 0_i8,
        v218: 0_i64,
        v219: 0_i128,
        v22: 0_i64,
        v220: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_u64,
        v27: 0_u64,
        v28: 0_i32,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i8,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_u64,
        v38: 0_u64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i32,
        v41: 0_i8,
        v42: 0_i64,
        v43: 0_i8,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0.0_f64,
        v49: 0_i8,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i8,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i8,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i128,
        v59: 0_i64,
        v6: 0_i128,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_u64,
        v65: 0_u64,
        v66: 0_i64,
        v67: 0_i32,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_u64,
        v73: 0_u64,
        v74: 0_i64,
        v75: 0_i32,
        v76: 0_i8,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0.0_f64,
        v85: 0_i128,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_u64,
        v91: 0_u64,
        v92: 0_i64,
        v93: 0_i32,
        v94: 0_i8,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0_i128,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_a69150_part0(&mut l, _pc),
            1 => sub_a69150_part1(&mut l, _pc),
            2 => sub_a69150_part2(&mut l, _pc),
            3 => sub_a69150_part3(&mut l, _pc),
            4 => sub_a69150_part4(&mut l, _pc),
            5 => sub_a69150_part5(&mut l, _pc),
            6 => sub_a69150_part6(&mut l, _pc),
            7 => sub_a69150_part7(&mut l, _pc),
            8 => sub_a69150_part8(&mut l, _pc),
            9 => sub_a69150_part9(&mut l, _pc),
            10 => sub_a69150_part10(&mut l, _pc),
            11 => sub_a69150_part11(&mut l, _pc),
            12 => sub_a69150_part12(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0xa67eb0 | size=128B | source=crates/kr-data/src/utils.rs:2372
// attributed_module=kr_data::utils | attr_crate=kr-data | attr_source=crates/kr-data/src/utils.rs:2372 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_a67eb0(a1: *mut u8) -> *mut u8 {
    let sub_15bd83c = |out: *mut [u64; 7], pat: *const u8, len: usize| {
        if pat.is_null() {
            (*out)[0] = 0;
            (*out)[1] = 1;
            return;
        }
        (*out)[0] = 1;
        (*out)[1] = pat as u64;
        (*out)[2] = len as u64;
        (*out)[3] = 0;
        (*out)[4] = 0;
        (*out)[5] = 0;
        (*out)[6] = 0;
    };
    let sub_172770 = |msg: *const u8, msg_len: usize, err: *const u128, _fmt: u64, _loc: u64| -> ! {
        let s = core::str::from_utf8(core::slice::from_raw_parts(msg, msg_len)).unwrap_or("Result::unwrap");
        panic!("{} (err={})", s, *err);
    };

    let mut v5 = [0u64; 7];
    sub_15bd83c(&mut v5, b"%s%s".as_ptr(), 151);
    if v5[0] == 0 {
        let v8 = (v5[1] as u128) | ((v5[2] as u128) << 64);
        sub_172770(
            b"called `Result::unwrap()` on an `Err` value".as_ptr(),
            43,
            &v8,
            0,
            0,
        );
    }
    let pack = |lo: u64, hi: u64| -> u128 { (lo as u128) | ((hi as u128) << 64) };
    core::ptr::write_unaligned(a1.add(48) as *mut u64, v5[6]);
    core::ptr::write_unaligned(a1.add(32) as *mut u128, pack(v5[4], v5[5]));
    core::ptr::write_unaligned(a1.add(16) as *mut u128, pack(v5[2], v5[3]));
    core::ptr::write_unaligned(a1 as *mut u128, pack(v5[0], v5[1]));
    a1
}

#[cfg(test)]
mod tests_utils {
    use super::{sub_a30f30, sub_a67eb0, sub_a6f4a0};

    #[test]
    fn test_a30f30_loads_keyboard_map_header() {
        let mut out = [0u8; 24];
        unsafe {
            let ret = sub_a30f30(out.as_mut_ptr());
            assert_eq!(ret, out.as_mut_ptr());
            assert_eq!(u64::from_ne_bytes(out[8..16].try_into().unwrap()), 2);
        }
    }

    #[test]
    fn test_a6f4a0_and_a67eb0_compile_regex_slots() {
        let mut out1 = [0u8; 56];
        let mut out2 = [0u8; 56];
        unsafe {
            assert_eq!(sub_a6f4a0(out1.as_mut_ptr()), out1.as_mut_ptr());
            assert_eq!(u64::from_ne_bytes(out1[0..8].try_into().unwrap()), 1);
            assert_eq!(u64::from_ne_bytes(out1[16..24].try_into().unwrap()), 154);

            assert_eq!(sub_a67eb0(out2.as_mut_ptr()), out2.as_mut_ptr());
            assert_eq!(u64::from_ne_bytes(out2[0..8].try_into().unwrap()), 1);
            assert_eq!(u64::from_ne_bytes(out2[16..24].try_into().unwrap()), 151);
        }
    }
}
