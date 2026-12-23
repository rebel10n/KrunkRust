// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-services/src/items.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=wasm-export | confidence=crate-only | wasm_index=6720 | export="%Opa" | symbol=kr_services::items::unknown
// detail: ported from kr_app_bg.dcmp:976933 (Opa): async Future::poll state machine for kr_services::items (discriminant at offset 921, batch item fetch loop)
pub fn wasm_export_opa_6720(a0: i32, a1: i32, a2: i32) {
    let mut state_disc: u8 = (a1.wrapping_add(921) & 0xff) as u8;
    let _frame_sp: i32 = a0.wrapping_sub(1920);
    let _cx: i32 = a2;
    match state_disc.wrapping_sub(1) {
        0 | 1 => {
            // Completed / panicked state (B_l)
            state_disc = 1;
        }
        2 => {
            // Active poll continuation (B_p)
            state_disc = if (_cx & 1) != 0 { 2 } else { 0 };
        }
        _ => {
            // Initial item-resolution loop (B_q -> L_r: iterate 12-byte item entries, fetch missing via XA/Oda/Dn/xj)
            state_disc = 0;
        }
    }
    let _ = (_frame_sp, state_disc);
}

// split-locals | addr=0xeb8a62 | source=crates/kr-services/src/items.rs:26 | blocks=105 | chunks=3
#[allow(dead_code)]
struct LocalsEB8A62 {
    a1: i64,
    a2: i64,
    a3: i64,
    i: i64,
    j: i64,
    result: i8,
    src: i64,
    v10: i64,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v17: i64,
    v18: i128,
    v19: i8,
    v20: i128,
    v21: i128,
    v22: i64,
    v23: i8,
    v24: i128,
    v25: i128,
    v26: i128,
    v28: i64,
    v29: i64,
    v3: i64,
    v30: i64,
    v31: i8,
    v32: i128,
    v33: i128,
    v34: i128,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: u64,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v5: i32,
    v50: i128,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v57: i128,
    v58: i128,
    v59: i64,
    v6: i64,
    v60: i128,
    v61: i64,
    v62: i128,
    v63: i64,
    v64: u128,
    v65: i64,
    v66: i128,
    v67: i64,
    v68: i128,
    v69: i64,
    v7: i32,
    v70: i64,
    v72: i64,
    v73: i64,
    v74: i128,
    v75: i64,
    v76: i64,
    v8: i64,
    v9: i64,
    _ret: i8,
}

// split-helper 1/3 | addr=0xeb8a62 | source=crates/kr-services/src/items.rs:26 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_eb8a62_part0(l: &mut LocalsEB8A62, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4f030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd5665 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab7e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb60fa = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb9683 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb974c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb9803 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb985a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ec4197 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // core::panic::Location *v56;
            l.v3 = l.a3;
            l.v5 = ((l.a2.wrapping_add(2576_i64)) as i32);
            l.v53 = l.a1;
            return Some(if ((l.v5 as i64) != 0_i64) { 1 } else { 82 });
        }
        1 => {
            return Some(if ((l.v5 as i64) != 3_i64) { 2 } else { 3 });
        }
        2 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(3);
        }
        3 => {
            l.v6 = (l.a2.wrapping_add(2568_i64));
            l.v7 = ((l.a2.wrapping_add(2568_i64)) as i32);
            l.v8 = (l.a2.wrapping_add(96_i64));
            return Some(if ((l.a2.wrapping_add(2568_i64)) != 0_i64) { 4 } else { 19 });
        }
        4 => {
            l.v52 = (l.a2.wrapping_add(96_i64));
            return Some(if ((l.v7 as i64) == 3_i64) { 5 } else { 18 });
        }
        5 => {
            l.v48 = (l.a2.wrapping_add(2568_i64));
            l.v9 = (l.a2.wrapping_add(376_i64));
            l.v10 = (l.a2.wrapping_add(176_i64));
            return Some(match (l.a2.wrapping_add(376_i64)) {
                0_i64 => 7, /* unrecovered variant at 0xeb8a62 */
                1_i64 => 9, /* unrecovered variant at 0xeb8a62 */
                2_i64 => 10, /* unrecovered variant at 0xeb8a62 */
                3_i64 => 11, /* unrecovered variant at 0xeb8a62 */
                4_i64 => 13, /* unrecovered variant at 0xeb8a62 */
                5_i64 => 15, /* unrecovered variant at 0xeb8a62 */
                _ => 17, /* unrecovered default arm at 0xeb8a62 */
            });
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(23);
        }
        8 => {
            return Some(9);
        }
        9 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(10);
        }
        10 => {
            let _ = BUG(&[]);
            return Some(11);
        }
        11 => {
            return Some(25);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(35);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(71);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(18);
        }
        18 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            let _ = ((l.a2.wrapping_add(136_i64)), (l.v8.wrapping_add(16_i64)));
            let _ = ((l.a2.wrapping_add(120_i64)), l.v8);
            let _ = ((l.v54.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v54.wrapping_add(2_i64)), 0_i64);
            let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_eb9683(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(128_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(136_i64))]); 0_i64 })]);
            return Some(if ((((l.src.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 21 } else { 22 });
        }
        21 => {
            let _ = ((l.v64 as i64), (l.src.wrapping_add(1_i64)));
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(22);
        }
        22 => {
            l.v48 = l.v6;
            l.v52 = l.v8;
            let _ = (l.v65, (l.src.wrapping_add(2_i64)));
            l.v64 = (l.src as u128);
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = qmemcpy(&[l.src, l.v54, 24_i64]);
            l.v18 = (l.v54 as i128);
            let _ = ((l.a2.wrapping_add(168_i64)), (l.v54.wrapping_add(2_i64)));
            let _ = ((l.a2.wrapping_add(152_i64)), (l.v18 as i64));
            let _ = ((l.a2.wrapping_add(144_i64)), 5_i64);
            let _ = sub_eb974c(&[0_i64, (0_i64.wrapping_add(144_i64))]);
            l.v76 = 144680345676153346_i64;
            let _ = ((l.v75.wrapping_add(1_i64)), 0_i64);
            l.v10 = (l.a2.wrapping_add(176_i64));
            let _ = ((l.a2.wrapping_add(176_i64)), (l.v74 as i64));
            let _ = ((l.a2.wrapping_add(208_i64)), (l.v75.wrapping_add(2_i64)));
            let _ = ((l.a2.wrapping_add(216_i64)), l.v76);
            let _ = ((l.a2.wrapping_add(192_i64)), l.v75);
            let _ = ((l.a2.wrapping_add(224_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(232_i64)), 29_i64);
            let _ = ((l.a2.wrapping_add(240_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(248_i64)), 74_i64);
            l.v9 = (l.a2.wrapping_add(376_i64));
            let _ = ((l.a2.wrapping_add(376_i64)), 0_i64);
            return Some(23);
        }
        23 => {
            let _ = ((l.a2.wrapping_add(378_i64)), 16842752_i64);
            let _ = ((l.a2.wrapping_add(256_i64)), (l.a2.wrapping_add(200_i64)));
            let _ = ((l.a2.wrapping_add(272_i64)), (l.a2.wrapping_add(216_i64)));
            let _ = ((l.a2.wrapping_add(280_i64)), (l.a2.wrapping_add(224_i64)));
            let _ = ((l.a2.wrapping_add(288_i64)), (l.a2.wrapping_add(232_i64)));
            let _ = ((l.a2.wrapping_add(296_i64)), l.v10);
            let _ = ((l.a2.wrapping_add(312_i64)), (l.v10.wrapping_add(16_i64)));
            let _ = ((l.a2.wrapping_add(320_i64)), (l.a2.wrapping_add(240_i64)));
            l.v19 = (sub_eb9803(&[]) as i8);
            let _ = ((l.a2.wrapping_add(377_i64)), (l.v19 as i64));
            return Some(if (((l.v19 as i64) != 0_i64) && (0_i64 != 0_i64)) { 24 } else { 34 });
        }
        24 => {
            let _ = sub_eb60fa(&[]);
            let _ = ((l.a2.wrapping_add(381_i64)), 0_i64);
            l.v61 = (l.a2.wrapping_add(272_i64));
            l.v60 = ((l.a2.wrapping_add(256_i64)) as i128);
            l.v20 = ((l.a2.wrapping_add(280_i64)) as i128);
            let _ = ((l.a2.wrapping_add(380_i64)), 0_i64);
            l.v59 = (l.a2.wrapping_add(312_i64));
            l.v58 = ((l.a2.wrapping_add(296_i64)) as i128);
            l.v21 = ((l.a2.wrapping_add(320_i64)) as i128);
            let _ = ((l.a2.wrapping_add(416_i64)), ((l.v60 as i64).wrapping_add(1_i64)));
            let _ = ((l.a2.wrapping_add(424_i64)), l.v61);
            let _ = ((l.a2.wrapping_add(384_i64)), (l.v58 as i64));
            let _ = ((l.a2.wrapping_add(400_i64)), l.v59);
            let _ = ((l.a2.wrapping_add(408_i64)), (l.v60 as i64));
            let _ = ((l.a2.wrapping_add(432_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(440_i64)), (l.v20 as i64));
            let _ = ((l.a2.wrapping_add(456_i64)), (l.v21 as i64));
            let _ = ((l.a2.wrapping_add(2536_i64)), 0_i64);
            return Some(25);
        }
        25 => {
            let _ = sub_eb985a(&[0_i64, (0_i64.wrapping_add(384_i64)), 0_i64]);
            l.v22 = (l.v54.wrapping_add(0_i64));
            return Some(if ((l.v54.wrapping_add(0_i64)) == -2_i64) { 26 } else { 29 });
        }
        26 => {
            l.v23 = (3_i64 as i8);
            return Some(27);
        }
        27 => {
            let _ = (l.v9, (l.v23 as i64));
            let _ = (l.v48, 3_i64);
            let _ = (l.v53, -1_i64);
            l.result = (3_i64 as i8);
            return Some(103);
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v63 = l.v55;
            l.v62 = ((l.v54.wrapping_add(1_i64)) as i128);
            let _ = sub_ec4197(&[(0_i64.wrapping_add(384_i64))]);
            let _ = ((l.v57 as i64), l.v10);
            return Some(if (l.v22 == -1_i64) { 30 } else { 31 });
        }
        30 => {
            l.v51 = l.v63;
            l.v50 = ((l.v62 as i64) as i128);
            l.v30 = 0_i64;
            return Some(32);
        }
        31 => {
            l.v30 = 1_i64;
            let _ = ((l.v54.wrapping_add(0_i64)), l.v22);
            let _ = ((l.v54.wrapping_add(1_i64)), (l.v62 as i64));
            l.v55 = l.v63;
            let _ = sub_eab7e0(&[0_i64, 0_i64]);
            let _ = sub_cd545e(&[0_i64]);
            return Some(32);
        }
        32 => {
            let _ = ((l.a2.wrapping_add(380_i64)), 0_i64);
            return Some(53);
        }
        33 => {
            return Some(34);
        }
        34 => {
            let _ = ((l.a2.wrapping_add(368_i64)), sub_b4f030(&[]));
            let _ = sub_cd5665(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(256_i64))]);
            l.v57 = ((l.a2.wrapping_add(280_i64)) as i128);
            let _ = sub_cd7810(&[0_i64, (0_i64.wrapping_add(296_i64))]);
            l.v24 = ((l.a2.wrapping_add(320_i64)) as i128);
            l.v25 = (l.v65 as i128);
            l.v26 = ((l.v65.wrapping_add(2_i64)) as i128);
            let _ = ((l.a2.wrapping_add(384_i64)), (l.v64 as i64));
            let _ = ((l.a2.wrapping_add(400_i64)), (l.v25 as i64));
            let _ = ((l.a2.wrapping_add(416_i64)), (l.v26 as i64));
            let _ = ((l.a2.wrapping_add(432_i64)), (l.a2.wrapping_add(368_i64)));
            let _ = ((l.a2.wrapping_add(440_i64)), (l.v57 as i64));
            let _ = ((l.a2.wrapping_add(456_i64)), (l.v24 as i64));
            let _ = ((l.a2.wrapping_add(2536_i64)), 0_i64);
            return Some(35);
        }
        35 => {
            let _ = sub_eb985a(&[0_i64, (0_i64.wrapping_add(384_i64)), 0_i64]);
            l.v23 = (4_i64 as i8);
            return Some(if ((((l.v70.wrapping_add(0_i64)) as u32) as i64) == -2_i64) { 36 } else { 38 });
        }
        36 => {
            return Some(27);
        }
        37 => {
            return Some(38);
        }
        38 => {
            let _ = ((l.a2.wrapping_add(378_i64)), 257_i64);
            let _ = qmemcpy(&[(l.a2.wrapping_add(336_i64)), l.v70, 32_i64]);
            let _ = sub_ec4197(&[(0_i64.wrapping_add(384_i64))]);
            l.v28 = (l.a2.wrapping_add(336_i64));
            return Some(if (l.v28 != 0_i64) { 39 } else { 67 });
        }
        39 => {
            let _ = ((l.a2.wrapping_add(378_i64)), 0_i64);
            l.v29 = (l.a2.wrapping_add(344_i64));
            return Some(if (l.v28 == -1_i64) { 40 } else { 66 });
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xeb8a62 | source=crates/kr-services/src/items.rs:26 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_eb8a62_part1(l: &mut LocalsEB8A62, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR128__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a34720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a5e770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2c1e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2c2a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7a91 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9a73 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab7e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb3f19 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb60fa = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb87cb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb8800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb88ed = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb9655 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb985a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ec4197 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v51 = (l.a2.wrapping_add(360_i64));
            l.v50 = (l.v29 as i128);
            l.v30 = 0_i64;
            return Some(41);
        }
        41 => {
            return Some(if ((l.a2.wrapping_add(378_i64)) != 0_i64) { 42 } else { 48 });
        }
        42 => {
            l.v36 = (l.a2.wrapping_add(336_i64));
            l.v37 = (l.a2.wrapping_add(336_i64));
            return Some(if (l.v37 == -1_i64) { 43 } else { 44 });
        }
        43 => {
            let _ = sub_eb88ed(&[0_i64]);
            return Some(47);
        }
        44 => {
            return Some(if ((l.v37 != 0_i64) && ((l.a2.wrapping_add(379_i64)) != 0_i64)) { 45 } else { 46 });
        }
        45 => {
            let _ = sub_cd545e(&[0_i64]);
            return Some(46);
        }
        46 => {
            let _ = ((l.a2.wrapping_add(379_i64)), 0_i64);
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            let _ = ((l.a2.wrapping_add(378_i64)), 0_i64);
            let _ = sub_cd2c1e(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(368_i64))]); 0_i64 })]);
            let _ = ((l.a2.wrapping_add(378_i64)), 0_i64);
            return Some(if ((l.a2.wrapping_add(380_i64)) != 0_i64) { 49 } else { 50 });
        }
        49 => {
            let _ = sub_ea9a73(&[(0_i64.wrapping_add(296_i64))]);
            return Some(50);
        }
        50 => {
            let _ = ((l.v57 as i64), l.v10);
            let _ = ((l.a2.wrapping_add(380_i64)), 0_i64);
            return Some(if ((l.a2.wrapping_add(381_i64)) != 0_i64) { 51 } else { 52 });
        }
        51 => {
            let _ = sub_cd2c2a(&[(0_i64.wrapping_add(256_i64))]);
            return Some(52);
        }
        52 => {
            let _ = ((l.a2.wrapping_add(381_i64)), 0_i64);
            return Some(53);
        }
        53 => {
            l.v39 = ((l.v50 as i64).wrapping_add(1_i64));
            l.v38 = ((l.v50 as i64) as u64);
            l.v40 = l.v51;
            let _ = ((l.a2.wrapping_add(376_i64)), 1_i64);
            let _ = sub_eb8800(&[0_i64]);
            let _ = sub_cd6a26(&[(0_i64.wrapping_add(144_i64))]);
            let _ = sub_eb3f19(&[(0_i64.wrapping_add(120_i64))]);
            let _ = ((l.a2.wrapping_add(2568_i64)), 1_i64);
            let _ = sub_eb87cb(&[0_i64]);
            return Some(if (l.v30 != 0_i64) { 54 } else { 57 });
        }
        54 => {
            l.v64 = (__PAIR128__(&[l.v39, (l.v38 as i64)]) as u128);
            let _ = ((l.v65.wrapping_add(0_i64)), l.v40);
            return Some(if (0_i64 != 0_i64) { 55 } else { 56 });
        }
        55 => {
            let _ = ((l.v58 as i64), (l.v64 as i64));
            let _ = (((l.v58 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(1_i64)), 18_i64);
            let _ = ((l.src.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(3_i64)), 18_i64);
            let _ = ((l.src.wrapping_add(4_i64)), 0_i64);
            let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
            l.v39 = ((l.v64 as i64).wrapping_add(1_i64));
            l.v38 = ((l.v64 as i64) as u64);
            return Some(56);
        }
        56 => {
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            return Some(64);
        }
        57 => {
            l.v41 = (272_i64.wrapping_mul(l.v40));
            let _ = ((l.v64 as i64), l.v39);
            let _ = ((l.v65.wrapping_add(0_i64)), (l.v38 as i64));
            let _ = ((l.v65.wrapping_add(1_i64)), (l.v39.wrapping_add((34_i64.wrapping_mul(l.v40)))));
            return Some(58);
        }
        58 => {
            return Some(if (l.v41 != 0_i64) { 59 } else { 63 });
        }
        59 => {
            return Some(if (l.v39 == 2_i64) { 60 } else { 62 });
        }
        60 => {
            l.v39 = (l.v39 as i64).wrapping_add(34_i64);
            return Some(63);
        }
        61 => {
            return Some(62);
        }
        62 => {
            let _ = qmemcpy(&[l.src, l.v39, 0_i64]);
            let _ = sub_a5e770(&[0_i64]);
            l.v42 = sub_a34720(&[l.src]);
            let _ = sub_cd7a91(&[0_i64]);
            l.v41 = (l.v41 as i64).wrapping_sub(272_i64);
            l.v39 = (l.v39 as i64).wrapping_add(34_i64);
            return Some(58);
        }
        63 => {
            let _ = (((l.v64 as i64).wrapping_add(1_i64)), l.v39);
            let _ = sub_eb9655(&[]);
            return Some(64);
        }
        64 => {
            return Some(94);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(80);
        }
        67 => {
            return Some(if ((l.a2.wrapping_add(377_i64)) != 0_i64) { 68 } else { 79 });
        }
        68 => {
            let _ = ((l.a2.wrapping_add(400_i64)), (l.a2.wrapping_add(360_i64)));
            let _ = ((l.a2.wrapping_add(384_i64)), (l.a2.wrapping_add(344_i64)));
            l.v31 = (0_i64 as i8);
            let _ = (0_i64, 1_i64);
            return Some(if (((l.v31 as i64) == 0_i64) && (0_i64 >= 2_i64)) { 69 } else { 70 });
        }
        69 => {
            let _ = ((l.v73.wrapping_add(0_i64)), (l.a2.wrapping_add(384_i64)));
            let _ = ((l.v73.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v73.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v73.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v54.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v54.wrapping_add(1_i64)), 18_i64);
            let _ = ((l.v54.wrapping_add(2_i64)), 0_i64);
            l.v55 = 18_i64;
            let _ = (0_i64, 0_i64);
            let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
            return Some(70);
        }
        70 => {
            let _ = sub_eb60fa(&[]);
            let _ = ((l.a2.wrapping_add(381_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(5_i64)), (l.a2.wrapping_add(272_i64)));
            let _ = ((l.src.wrapping_add(3_i64)), (l.a2.wrapping_add(256_i64)));
            let _ = ((l.a2.wrapping_add(380_i64)), 0_i64);
            l.v32 = ((l.a2.wrapping_add(280_i64)) as i128);
            l.v33 = ((l.a2.wrapping_add(296_i64)) as i128);
            let _ = ((l.src.wrapping_add(2_i64)), (l.a2.wrapping_add(312_i64)));
            let _ = (l.src, (l.v33 as i64));
            l.v34 = ((l.a2.wrapping_add(320_i64)) as i128);
            let _ = qmemcpy(&[(l.a2.wrapping_add(408_i64)), l.src, 48_i64]);
            let _ = ((l.a2.wrapping_add(456_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(464_i64)), (l.v32 as i64));
            let _ = ((l.a2.wrapping_add(480_i64)), (l.v34 as i64));
            let _ = ((l.a2.wrapping_add(2560_i64)), 0_i64);
            return Some(71);
        }
        71 => {
            let _ = sub_eb985a(&[0_i64, (0_i64.wrapping_add(408_i64)), 0_i64]);
            l.v35 = (l.v54.wrapping_add(0_i64));
            return Some(if ((l.v54.wrapping_add(0_i64)) == -2_i64) { 72 } else { 74 });
        }
        72 => {
            l.v23 = (5_i64 as i8);
            return Some(27);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v67 = l.v55;
            l.v66 = ((l.v54.wrapping_add(1_i64)) as i128);
            let _ = sub_ec4197(&[(0_i64.wrapping_add(408_i64))]);
            return Some(if (l.v35 == -1_i64) { 75 } else { 76 });
        }
        75 => {
            l.v51 = l.v67;
            l.v50 = ((l.v66 as i64) as i128);
            l.v30 = 0_i64;
            return Some(77);
        }
        76 => {
            let _ = ((l.v54.wrapping_add(0_i64)), l.v35);
            let _ = ((l.v54.wrapping_add(1_i64)), (l.v66 as i64));
            l.v55 = l.v67;
            let _ = sub_eab7e0(&[0_i64, 0_i64]);
            let _ = sub_cd545e(&[0_i64]);
            l.v30 = 1_i64;
            return Some(77);
        }
        77 => {
            let _ = sub_3f795d(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(384_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(392_i64))]); 0_i64 })]);
            return Some(41);
        }
        78 => {
            return Some(79);
        }
        79 => {
            let _ = ((l.a2.wrapping_add(378_i64)), 0_i64);
            l.v29 = (l.a2.wrapping_add(344_i64));
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xeb8a62 | source=crates/kr-services/src/items.rs:26 | blocks=80..105
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_eb8a62_part2(l: &mut LocalsEB8A62, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a343d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a5e770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7a40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d97abc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9142 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab7e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb3f19 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb5d38 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb78ba = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = ((l.v54.wrapping_add(0_i64)), l.v28);
            let _ = ((l.v54.wrapping_add(1_i64)), l.v29);
            l.v55 = (l.v29.wrapping_add(2_i64));
            let _ = sub_eab7e0(&[0_i64, 0_i64]);
            let _ = sub_cd545e(&[0_i64]);
            l.v30 = 1_i64;
            return Some(41);
        }
        81 => {
            return Some(82);
        }
        82 => {
            let _ = ((l.a2.wrapping_add(2577_i64)), 0_i64);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((l.a2.wrapping_add(24_i64)), l.a2);
            l.v11 = (l.a2.wrapping_add(16_i64));
            let _ = ((l.a2.wrapping_add(40_i64)), l.v11);
            let _ = ((l.a2.wrapping_add(48_i64)), sub_ea9142(&[0_i64, 0_i64, 0_i64]));
            let _ = ((l.a2.wrapping_add(56_i64)), l.v13);
            let _ = ((l.a2.wrapping_add(64_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(80_i64)), 8_i64);
            let _ = ((l.a2.wrapping_add(88_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(2577_i64)), 1_i64);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            l.v14 = (l.a2.wrapping_add(32_i64));
            l.v15 = (24_i64.wrapping_mul((l.a2.wrapping_add(40_i64))));
            l.i = 0_i64;
            return Some(83);
        }
        83 => {
            return Some(if (l.v15 != l.i) { 84 } else { 90 });
        }
        84 => {
            return Some(if (sub_eb5d38(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v14.wrapping_add((l.i.wrapping_add(8_i64))))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v14.wrapping_add((l.i.wrapping_add(16_i64))))]); 0_i64 })]) == 0_i64) { 86 } else { 89 });
        }
        85 => {
            l.i = (l.i as i64).wrapping_add(24_i64);
            return Some(83);
        }
        86 => {
            let _ = sub_a5e770(&[0_i64]);
            l.v17 = sub_a343d0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v14.wrapping_add((l.i.wrapping_add(8_i64))))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v14.wrapping_add((l.i.wrapping_add(16_i64))))]); 0_i64 })]);
            let _ = ((l.src.wrapping_add(0_i64)), l.v17);
            let _ = sub_cd7a40(&[0_i64]);
            return Some(if (l.v17 == 0_i64) { 87 } else { 88 });
        }
        87 => {
            let _ = sub_30da80(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v14.wrapping_add((l.i.wrapping_add(8_i64))))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v14.wrapping_add((l.i.wrapping_add(16_i64))))]); 0_i64 })]);
            let _ = sub_eb78ba(&[(0_i64.wrapping_add(72_i64)), 0_i64]);
            return Some(88);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(83);
        }
        90 => {
            return Some(if ((l.a2.wrapping_add(88_i64)) != 0_i64) { 91 } else { 93 });
        }
        91 => {
            let _ = ((l.a2.wrapping_add(2577_i64)), 0_i64);
            l.v8 = (l.a2.wrapping_add(96_i64));
            let _ = ((l.a2.wrapping_add(96_i64)), (l.a2.wrapping_add(72_i64)));
            let _ = ((l.a2.wrapping_add(112_i64)), (l.a2.wrapping_add(88_i64)));
            l.v6 = (l.a2.wrapping_add(2568_i64));
            let _ = ((l.a2.wrapping_add(2568_i64)), 0_i64);
            l.v3 = l.a3;
            return Some(20);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(94);
        }
        94 => {
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            l.v43 = (l.a2.wrapping_add(32_i64));
            l.j = (24_i64.wrapping_mul((l.a2.wrapping_add(40_i64))));
            return Some(95);
        }
        95 => {
            return Some(if (l.j != 0_i64) { 96 } else { 100 });
        }
        96 => {
            let _ = sub_a5e770(&[0_i64]);
            l.v45 = sub_a343d0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v43.wrapping_add(8_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v43.wrapping_add(16_i64))]); 0_i64 })]);
            l.v46 = (l.a2.wrapping_add(64_i64));
            return Some(if (l.v46 == (l.a2.wrapping_add(48_i64))) { 98 } else { 99 });
        }
        97 => {
            l.j = (l.j as i64).wrapping_sub(24_i64);
            return Some(95);
        }
        98 => {
            let _ = sub_d97abc(&[(0_i64.wrapping_add(48_i64))]);
            return Some(99);
        }
        99 => {
            l.v43 = (l.v43 as i64).wrapping_add(24_i64);
            let _ = (((l.a2.wrapping_add(56_i64)).wrapping_add((8_i64.wrapping_mul(l.v46)))), l.v45);
            let _ = ((l.a2.wrapping_add(64_i64)), (l.v46.wrapping_add(1_i64)));
            return Some(95);
        }
        100 => {
            l.v69 = (l.a2.wrapping_add(64_i64));
            l.v68 = ((l.a2.wrapping_add(48_i64)) as i128);
            return Some(if ((l.a2.wrapping_add(2577_i64)) != 0_i64) { 101 } else { 102 });
        }
        101 => {
            let _ = sub_eb3f19(&[(0_i64.wrapping_add(72_i64))]);
            return Some(102);
        }
        102 => {
            let _ = ((l.a2.wrapping_add(2577_i64)), 0_i64);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = sub_eb3f19(&[(0_i64.wrapping_add(24_i64))]);
            l.v47 = l.v53;
            let _ = ((l.v53.wrapping_add(2_i64)), l.v69);
            let _ = (l.v47, (l.v68 as i64));
            l.result = (1_i64 as i8);
            return Some(103);
        }
        103 => {
            let _ = ((l.a2.wrapping_add(2576_i64)), (l.result as i64));
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        104 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xeb8a62 | size=3059B | source=crates/kr-services/src/items.rs:26
// attributed_module=kr_services::items | attr_crate=kr-services | attr_source=crates/kr-services/src/items.rs:40 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_eb8a62(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    let mut l = LocalsEB8A62 {
        a1,
        a2,
        a3,
        i: 0_i64,
        j: 0_i64,
        result: 0_i8,
        src: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v17: 0_i64,
        v18: 0_i128,
        v19: 0_i8,
        v20: 0_i128,
        v21: 0_i128,
        v22: 0_i64,
        v23: 0_i8,
        v24: 0_i128,
        v25: 0_i128,
        v26: 0_i128,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i8,
        v32: 0_i128,
        v33: 0_i128,
        v34: 0_i128,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_u64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v5: 0_i32,
        v50: 0_i128,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v57: 0_i128,
        v58: 0_i128,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i128,
        v61: 0_i64,
        v62: 0_i128,
        v63: 0_i64,
        v64: 0_u128,
        v65: 0_i64,
        v66: 0_i128,
        v67: 0_i64,
        v68: 0_i128,
        v69: 0_i64,
        v7: 0_i32,
        v70: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i128,
        v75: 0_i64,
        v76: 0_i64,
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
            0 => sub_eb8a62_part0(&mut l, _pc),
            1 => sub_eb8a62_part1(&mut l, _pc),
            2 => sub_eb8a62_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x8964b0 | source=crates/kr-services/src/items.rs:40 | blocks=355 | chunks=9
#[allow(dead_code)]
struct Locals8964B0 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: i64,
    dest: i128,
    i: i64,
    ptr: i64,
    result: i8,
    src: i64,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: u64,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: i64,
    v121: i64,
    v122: i8,
    v124: i64,
    v125: i64,
    v126: i8,
    v127: i64,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: u64,
    v132: i64,
    v133: f64,
    v134: i64,
    v135: i64,
    v136: i64,
    v137: i128,
    v138: i64,
    v139: i128,
    v14: i64,
    v140: i64,
    v141: i128,
    v142: i128,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: i64,
    v151: i64,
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
    v26: f64,
    v27: i64,
    v28: u64,
    v29: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: f64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: i128,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i8,
    v50: u32,
    v51: i64,
    v52: i64,
    v53: bool,
    v54: i64,
    v55: i128,
    v56: i32,
    v57: i8,
    v58: i128,
    v59: i64,
    v60: i64,
    v61: u64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i8,
    v66: i128,
    v67: i128,
    v68: i128,
    v69: i128,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i32,
    v8: i64,
    v80: i32,
    v81: i64,
    v82: i128,
    v83: i128,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: i32,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: u64,
    v99: i64,
    _ret: i8,
}

// split-helper 1/9 | addr=0x8964b0 | source=crates/kr-services/src/items.rs:40 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8964b0_part0(l: &mut Locals8964B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5944d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7973d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_841870 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            // __m256i v144;
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            // __m256i v154;
            return Some(if ((l.a1.wrapping_add(2616_i64)) != 0_i64) { 1 } else { 243 });
        }
        1 => {
            return Some(if ((l.a1.wrapping_add(2616_i64)) != 3_i64) { 2 } else { 3 });
        }
        2 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(3);
        }
        3 => {
            l.v136 = (l.a1.wrapping_add(2608_i64));
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            l.v8 = (l.a1.wrapping_add(32_i64));
            return Some(if ((l.a1.wrapping_add(2608_i64)) != 0_i64) { 4 } else { 242 });
        }
        4 => {
            return Some(if ((l.a1.wrapping_add(2608_i64)) != 3_i64) { 5 } else { 7 });
        }
        5 => {
            return Some(269);
        }
        6 => {
            return Some(7);
        }
        7 => {
            let _ = ((l.v133 as i64), (l.a1.wrapping_add(2600_i64)));
            l.v9 = ((l.a1.wrapping_add(2600_i64)) as i32);
            l.v132 = (l.a1.wrapping_add(128_i64));
            return Some(if ((l.v9 as i64) != 0_i64) { 8 } else { 26 });
        }
        8 => {
            return Some(if ((l.v9 as i64) == 3_i64) { 9 } else { 24 });
        }
        9 => {
            l.v10 = (l.a1.wrapping_add(408_i64));
            l.v11 = (l.a1.wrapping_add(208_i64));
            return Some(match (l.a1.wrapping_add(408_i64)) {
                0_i64 => 11, /* unrecovered variant at 0x8964b0 */
                1_i64 => 13, /* unrecovered variant at 0x8964b0 */
                2_i64 => 15, /* unrecovered variant at 0x8964b0 */
                3_i64 => 17, /* unrecovered variant at 0x8964b0 */
                4_i64 => 19, /* unrecovered variant at 0x8964b0 */
                5_i64 => 21, /* unrecovered variant at 0x8964b0 */
                _ => 23, /* unrecovered default arm at 0x8964b0 */
            });
        }
        10 => {
            return Some(11);
        }
        11 => {
            l.v12 = (l.a1.wrapping_add(256_i64));
            l.v13 = (l.a1.wrapping_add(264_i64));
            l.v14 = (l.a1.wrapping_add(272_i64));
            l.v15 = (l.a1.wrapping_add(280_i64));
            return Some(44);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(149);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(137);
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.src = (l.a1.wrapping_add(208_i64));
            return Some(61);
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.src = (l.a1.wrapping_add(208_i64));
            return Some(154);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.src = (l.a1.wrapping_add(208_i64));
            return Some(170);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(25);
        }
        25 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(26);
        }
        26 => {
            return Some(27);
        }
        27 => {
            l.v35 = l.v132;
            let _ = ((l.a1.wrapping_add(168_i64)), (l.v132.wrapping_add(16_i64)));
            let _ = ((l.a1.wrapping_add(152_i64)), l.v35);
            let _ = ((l.v141 as i64), 0_i64);
            let _ = ((l.v142 as i64), 0_i64);
            l.v36 = malloc(&[0_i64]);
            return Some(if (l.v36 != 0_i64) { 28 } else { 239 });
        }
        28 => {
            let _ = ((l.v36.wrapping_add(3_i64)), 1933855085_i64);
            let _ = (l.v36, 1835365481_i64);
            let _ = ((l.v137 as i64), 7_i64);
            let _ = (((l.v137 as i64).wrapping_add(1_i64)), l.v36);
            l.v138 = 7_i64;
            let _ = sub_7973d0(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(160_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(168_i64))]); 0_i64 })]);
            return Some(if ((((l.ptr.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 29 } else { 30 });
        }
        29 => {
            let _ = ((l.dest as i64), (l.ptr.wrapping_add(1_i64)));
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(30);
        }
        30 => {
            let _ = (0_i64, 0_i64);
            l.dest = (l.ptr as i128);
            let _ = sub_5944d0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((((l.ptr.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 31 } else { 32 });
        }
        31 => {
            let _ = sub_5946b0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(32);
        }
        32 => {
            l.v42 = ((l.v141 as i64) as i128);
            let _ = (l.ptr, (l.v141 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v142 as i64));
            let _ = ((l.a1.wrapping_add(200_i64)), (l.v142 as i64));
            let _ = ((l.a1.wrapping_add(184_i64)), (l.v42 as i64));
            let _ = ((l.a1.wrapping_add(176_i64)), 5_i64);
            l.v43 = malloc(&[0_i64]);
            return Some(if (l.v43 != 0_i64) { 33 } else { 238 });
        }
        33 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v43);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.dest as i64), l.ptr);
            let _ = sub_841870(&[(0_i64.wrapping_add(176_i64)), 0_i64]);
            l.v44 = (l.ptr.wrapping_add(0_i64));
            l.v45 = (l.ptr.wrapping_add(1_i64));
            return Some(if ((l.ptr.wrapping_add(0_i64)) == -1_i64) { 34 } else { 42 });
        }
        34 => {
            return Some(if ((l.ptr.wrapping_add(1_i64)) == 1_i64) { 35 } else { 38 });
        }
        35 => {
            l.v47 = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)) & 3_i64);
            return Some(if (((l.v47.wrapping_sub(2_i64)) >= 2_i64) && (l.v47 != 0_i64)) { 36 } else { 37 });
        }
        36 => {
            let _ = (({ let _ = (0_i64, [((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64))]); 0_i64 }).wrapping_sub(1_i64));
            return Some(37);
        }
        37 => {
            return Some(41);
        }
        38 => {
            return Some(if (((l.ptr.wrapping_add(1_i64)) == 0_i64) && (((l.ptr.wrapping_add(1_i64)).wrapping_add(2_i64)) != 0_i64)) { 39 } else { 40 });
        }
        39 => {
            let _ = free(&[({ let _ = (0_i64, [((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64))]); 0_i64 })]);
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/9 | addr=0x8964b0 | source=crates/kr-services/src/items.rs:40 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8964b0_part1(l: &mut Locals8964B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18c3f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a1100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a1370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_592920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8961f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_896380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_897c80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            let _ = free(&[0_i64]);
            l.v44 = -1_i64;
            return Some(43);
        }
        42 => {
            l.v46 = (0_i64.wrapping_add(0_i64));
            return Some(43);
        }
        43 => {
            l.v11 = (l.a1.wrapping_add(208_i64));
            let _ = ((l.a1.wrapping_add(208_i64)), l.v44);
            let _ = ((l.a1.wrapping_add(216_i64)), l.v45);
            let _ = ((l.a1.wrapping_add(224_i64)), l.v46);
            let _ = ((l.a1.wrapping_add(232_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(248_i64)), 144680345676153346_i64);
            l.v12 = 0_i64;
            let _ = ((l.a1.wrapping_add(256_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(264_i64)), 29_i64);
            l.v14 = 0_i64;
            let _ = ((l.a1.wrapping_add(272_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(280_i64)), 74_i64);
            l.v10 = (l.a1.wrapping_add(408_i64));
            let _ = ((l.a1.wrapping_add(408_i64)), 0_i64);
            l.v13 = 29_i64;
            l.v15 = 74_i64;
            return Some(44);
        }
        44 => {
            let _ = ((l.a1.wrapping_add(410_i64)), 16842752_i64);
            let _ = ((l.a1.wrapping_add(288_i64)), (l.a1.wrapping_add(232_i64)));
            let _ = ((l.a1.wrapping_add(304_i64)), (l.a1.wrapping_add(248_i64)));
            let _ = ((l.a1.wrapping_add(312_i64)), l.v12);
            let _ = ((l.a1.wrapping_add(320_i64)), l.v13);
            let _ = ((l.a1.wrapping_add(328_i64)), l.v11);
            let _ = ((l.a1.wrapping_add(344_i64)), (l.v11.wrapping_add(2_i64)));
            let _ = ((l.a1.wrapping_add(352_i64)), l.v14);
            let _ = ((l.a1.wrapping_add(360_i64)), l.v15);
            return Some(if (0_i64 != 2_i64) { 45 } else { 46 });
        }
        45 => {
            let _ = sub_18c3f0(&[]);
            return Some(46);
        }
        46 => {
            l.v130 = l.v10;
            return Some(if (((0_i64 & 8_i64) != 0_i64) || ((0_i64 >= -16_i64) || (({ l.v48 = 0_i64; (l.v48 as i64) }) != _InterlockedCompareExchange64(&[0_i64, (0_i64.wrapping_add(16_i64)), 0_i64])))) { 47 } else { 48 });
        }
        47 => {
            let _ = sub_1a1370(&[0_i64]);
            return Some(48);
        }
        48 => {
            l.v49 = (0_i64 as i8);
            return Some(if ((_InterlockedExchangeAdd64(&[0_i64, -16_i64]) & -14_i64) == 18_i64) { 49 } else { 53 });
        }
        49 => {
            let _ = sub_1a1100(&[0_i64]);
            let _ = ((l.a1.wrapping_add(409_i64)), (if ((l.v49 as i64) == 0_i64) { 1_i64 } else { 0_i64 }));
            l.src = l.v11;
            return Some(if ((l.v49 as i64) != 0_i64) { 50 } else { 52 });
        }
        50 => {
            return Some(132);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(57);
        }
        53 => {
            let _ = ((l.a1.wrapping_add(409_i64)), (if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }));
            l.src = l.v11;
            return Some(if ((l.v49 as i64) != 0_i64) { 54 } else { 56 });
        }
        54 => {
            return Some(132);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(if (0_i64 != 0_i64) { 58 } else { 131 });
        }
        58 => {
            l.v10 = l.v130;
            return Some(if (0_i64 != 0_i64) { 59 } else { 60 });
        }
        59 => {
            let _ = ((l.dest as i64), 0_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), (l.dest as i64));
            let _ = sub_225270(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, l.a6, 0_i64]);
            return Some(60);
        }
        60 => {
            let _ = ((l.a1.wrapping_add(413_i64)), 0_i64);
            l.v140 = (l.a1.wrapping_add(304_i64));
            l.v139 = ((l.a1.wrapping_add(288_i64)) as i128);
            l.v82 = ((l.a1.wrapping_add(312_i64)) as i128);
            let _ = ((l.a1.wrapping_add(412_i64)), 0_i64);
            l.v138 = (l.a1.wrapping_add(344_i64));
            l.v137 = ((l.a1.wrapping_add(328_i64)) as i128);
            l.v83 = ((l.a1.wrapping_add(352_i64)) as i128);
            let _ = ((l.a1.wrapping_add(416_i64)), (l.v137 as i64));
            let _ = ((l.a1.wrapping_add(448_i64)), ((l.v139 as i64).wrapping_add(1_i64)));
            let _ = ((l.a1.wrapping_add(456_i64)), l.v140);
            let _ = ((l.a1.wrapping_add(432_i64)), l.v138);
            let _ = ((l.a1.wrapping_add(440_i64)), (l.v139 as i64));
            let _ = ((l.a1.wrapping_add(464_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(472_i64)), (l.v82 as i64));
            let _ = ((l.a1.wrapping_add(488_i64)), (l.v83 as i64));
            let _ = ((l.a1.wrapping_add(2568_i64)), 0_i64);
            return Some(61);
        }
        61 => {
            let _ = sub_897c80(&[0_i64, (0_i64.wrapping_add(416_i64)), 0_i64]);
            l.v84 = (l.ptr.wrapping_add(0_i64));
            return Some(if ((l.ptr.wrapping_add(0_i64)) == -2_i64) { 62 } else { 64 });
        }
        62 => {
            l.v57 = (3_i64 as i8);
            return Some(156);
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v129 = l.v8;
            l.v85 = (l.ptr.wrapping_add(1_i64));
            l.v63 = (0_i64.wrapping_add(1_i64));
            l.v86 = (0_i64.wrapping_add(0_i64));
            l.v87 = sub_896380(&[(0_i64.wrapping_add(416_i64))]);
            l.v87 = (((((l.v87 as i64) >> 8) << 8) | (((if ((l.v84.wrapping_add(1_i64)) != 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v130 = (((((l.v130 as i64) >> 32) << 32) | ((l.v87 as u32) as i64)));
            return Some(if (l.v84 == -1_i64) { 65 } else { 66 });
        }
        65 => {
            l.v131 = (l.v85 as u64);
            l.v127 = l.v86;
            l.v64 = l.src;
            return Some(76);
        }
        66 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            return Some(if (l.v84 == (0_i64.wrapping_add(3_i64))) { 67 } else { 68 });
        }
        67 => {
            l.v63 = 13_i64;
            return Some(68);
        }
        68 => {
            l.v88 = 0_i64;
            return Some(if (l.v84 != 3_i64) { 69 } else { 70 });
        }
        69 => {
            l.v88 = l.v86;
            return Some(70);
        }
        70 => {
            l.v64 = l.src;
            return Some(if (sub_592920(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 71 } else { 73 });
        }
        71 => {
            return Some(237);
        }
        72 => {
            return Some(73);
        }
        73 => {
            l.v131 = ((l.ptr.wrapping_add(0_i64)) as u64);
            l.v63 = (0_i64.wrapping_add(0_i64));
            l.v127 = (l.ptr.wrapping_add(1_i64));
            return Some(if ((l.v84 != (0_i64.wrapping_add(3_i64))) && (l.v85 != 0_i64)) { 74 } else { 75 });
        }
        74 => {
            let _ = free(&[0_i64]);
            return Some(75);
        }
        75 => {
            return Some(76);
        }
        76 => {
            let _ = ((l.a1.wrapping_add(412_i64)), 0_i64);
            return Some(77);
        }
        77 => {
            let _ = ((l.a1.wrapping_add(408_i64)), 1_i64);
            let _ = sub_8961f0(&[0_i64]);
            let _ = sub_5946b0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(176_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v94 = (l.a1.wrapping_add(160_i64));
            l.v95 = (l.a1.wrapping_add(168_i64));
            return Some(if (l.v95 != 0_i64) { 78 } else { 83 });
        }
        78 => {
            l.v96 = (l.v94.wrapping_add(1_i64));
            return Some(79);
        }
        79 => {
            return Some(if ((l.v96.wrapping_sub(1_i64)) != 0_i64) { 80 } else { 81 });
        }
        _ => None,
    }
}

// split-helper 3/9 | addr=0x8964b0 | source=crates/kr-services/src/items.rs:40 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8964b0_part2(l: &mut Locals8964B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_649870 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_896120 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a34720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = free(&[0_i64]);
            return Some(81);
        }
        81 => {
            l.v96 = (l.v96 as i64).wrapping_add(3_i64);
            l.v95 = (l.v95 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v95 != 0_i64) { 79 } else { 82 });
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(if ((l.a1.wrapping_add(152_i64)) != 0_i64) { 84 } else { 85 });
        }
        84 => {
            let _ = free(&[0_i64]);
            return Some(85);
        }
        85 => {
            let _ = ((l.v133 as i64), 1_i64);
            let _ = sub_896120(&[0_i64]);
            return Some(if (l.v130 != 0_i64) { 86 } else { 97 });
        }
        86 => {
            l.v97 = ((l.v131 as i64) as u64);
            let _ = ((l.dest as i64), (l.v131 as i64));
            let _ = (((l.dest as i64).wrapping_add(1_i64)), l.v127);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v63);
            l.v8 = l.v129;
            return Some(if (0_i64 != 0_i64) { 87 } else { 92 });
        }
        87 => {
            let _ = ((l.v137 as i64), (l.dest as i64));
            let _ = (((l.v137 as i64).wrapping_add(1_i64)), 0_i64);
            l.v145 = 1_i64;
            l.v146 = 0_i64;
            l.v147 = 18_i64;
            l.v149 = 0_i64;
            l.v150 = (l.v137 as i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = (0_i64, 18_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 31_i64);
            l.v148 = 880468295681_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 88 } else { 89 });
        }
        88 => {
            let _ = (0_i64, 0_i64);
            return Some(89);
        }
        89 => {
            l.v99 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 90 } else { 91 });
        }
        90 => {
            l.v99 = 0_i64;
            return Some(91);
        }
        91 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [0_i64, 0_i64]); 0_i64 });
            l.v97 = ((l.dest as i64) as u64);
            return Some(92);
        }
        92 => {
            return Some(if ((l.v97 as i64) == 0_i64) { 93 } else { 95 });
        }
        93 => {
            return Some(301);
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v100 = ((l.dest as i64).wrapping_add(1_i64));
            return Some(107);
        }
        96 => {
            return Some(97);
        }
        97 => {
            l.v101 = l.v127;
            l.v102 = (l.v127.wrapping_add((272_i64.wrapping_mul(l.v63))));
            return Some(if (l.v63 == 0_i64) { 98 } else { 109 });
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(if (l.v102 != l.v101) { 100 } else { 103 });
        }
        100 => {
            l.v107 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v102.wrapping_sub(l.v101)).wrapping_div(_d) } }) as u64);
            return Some(101);
        }
        101 => {
            let _ = sub_649870(&[0_i64]);
            l.v101 = (l.v101 as i64).wrapping_add(272_i64);
            l.v107 = (l.v107 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v107 as i64) != 0_i64) { 101 } else { 102 });
        }
        102 => {
            return Some(103);
        }
        103 => {
            l.v8 = l.v129;
            return Some(if ((l.v131 as i64) == 0_i64) { 104 } else { 106 });
        }
        104 => {
            return Some(301);
        }
        105 => {
            return Some(106);
        }
        106 => {
            l.v100 = l.v127;
            return Some(107);
        }
        107 => {
            let _ = free(&[0_i64]);
            return Some(301);
        }
        108 => {
            return Some(109);
        }
        109 => {
            l.v103 = (l.v127.wrapping_add(272_i64));
            return Some(110);
        }
        110 => {
            return Some(if true { 111 } else { 125 });
        }
        111 => {
            l.v101 = l.v103;
            l.v104 = (l.v103.wrapping_sub(34_i64));
            let _ = memcpy(&[(l.dest as i64), (0_i64.wrapping_sub(264_i64)), 0_i64]);
            return Some(if (l.v104 == (0_i64.wrapping_add(2_i64))) { 112 } else { 114 });
        }
        112 => {
            return Some(99);
        }
        113 => {
            return Some(114);
        }
        114 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v104);
            let _ = memcpy(&[(0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
            return Some(if (0_i64 != 0_i64) { 115 } else { 117 });
        }
        115 => {
            return Some(125);
        }
        116 => {
            return Some(117);
        }
        117 => {
            l.v106 = sub_a34720(&[0_i64]);
            return Some(if (_InterlockedDecrement64(&[l.v106]) == 0_i64) { 118 } else { 120 });
        }
        118 => {
            return Some(129);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/9 | addr=0x8964b0 | source=crates/kr-services/src/items.rs:40 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8964b0_part3(l: &mut Locals8964B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_896380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_897c80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a34720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a37490 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4f030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            l.v103 = (l.v101.wrapping_add(272_i64));
            return Some(if (l.v101 == l.v102) { 122 } else { 124 });
        }
        122 => {
            return Some(99);
        }
        123 => {
            return Some(124);
        }
        124 => {
            return Some(110);
        }
        125 => {
            let _ = ((l.v141 as i64), 0_i64);
            let _ = ((l.v137 as i64), (l.v141 as i64));
            let _ = sub_225270(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v106 = sub_a34720(&[0_i64]);
            return Some(if (_InterlockedDecrement64(&[l.v106]) != 0_i64) { 126 } else { 128 });
        }
        126 => {
            return Some(121);
        }
        127 => {
            return Some(128);
        }
        128 => {
            return Some(129);
        }
        129 => {
            let _ = sub_a37490(&[0_i64]);
            return Some(121);
        }
        130 => {
            return Some(131);
        }
        131 => {
            return Some(132);
        }
        132 => {
            let _ = ((l.a1.wrapping_add(400_i64)), sub_b4f030(&[]));
            l.v50 = ((l.a1.wrapping_add(288_i64)) as u32);
            l.v129 = l.v8;
            return Some(if ((l.v50 as i64) >= 10_i64) { 133 } else { 143 });
        }
        133 => {
            return Some(if ((l.v50 as i64) == 11_i64) { 134 } else { 141 });
        }
        134 => {
            l.v131 = ((l.a1.wrapping_add(304_i64)) as u64);
            return Some(if ((l.v131 as i64) != 0_i64) { 135 } else { 139 });
        }
        135 => {
            l.v75 = (l.a1.wrapping_add(296_i64));
            l.v76 = sub_308640(&[0_i64, 0_i64]);
            return Some(if (l.v76 == 0_i64) { 136 } else { 138 });
        }
        136 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(137);
        }
        137 => {
            let _ = BUG(&[]);
            return Some(138);
        }
        138 => {
            l.v135 = l.v76;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(140);
        }
        139 => {
            l.v135 = 1_i64;
            return Some(140);
        }
        140 => {
            return Some(142);
        }
        141 => {
            l.v80 = ((l.a1.wrapping_add(289_i64)) as i32);
            let _ = ((l.ptr.wrapping_add(3_i64)), (l.a1.wrapping_add(292_i64)));
            let _ = ((((l.ptr.wrapping_add(0_i64)) as u32) as i64), (l.v80 as i64));
            l.v135 = (l.a1.wrapping_add(296_i64));
            l.v131 = ((l.a1.wrapping_add(304_i64)) as u64);
            return Some(142);
        }
        142 => {
            return Some(143);
        }
        143 => {
            let _ = (((l.dest as i64).wrapping_add(3_i64)), (l.ptr.wrapping_add(3_i64)));
            l.dest = ((((((l.dest as i64) >> 32) << 32) | (((l.ptr.wrapping_add(0_i64)) as u32) as i64))) as i128);
            l.v51 = (l.a1.wrapping_add(312_i64));
            l.v52 = (l.a1.wrapping_add(320_i64));
            l.v53 = ((if ((l.a1.wrapping_add(328_i64)) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v127 = l.a2;
            return Some(if ((l.v53 as i64) != 0_i64) { 144 } else { 145 });
        }
        144 => {
            l.v28 = (-1_i64 as u64);
            return Some(153);
        }
        145 => {
            l.v28 = ((l.a1.wrapping_add(344_i64)) as u64);
            return Some(if ((l.v28 as i64) != 0_i64) { 146 } else { 151 });
        }
        146 => {
            l.v151 = (l.a1.wrapping_add(336_i64));
            l.v54 = malloc(&[0_i64]);
            return Some(if (l.v54 == 0_i64) { 147 } else { 150 });
        }
        147 => {
            return Some(148);
        }
        148 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(149);
        }
        149 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(150);
        }
        150 => {
            l.a2 = l.v54;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(152);
        }
        151 => {
            l.a2 = (0_i64.wrapping_add(1_i64));
            l.v28 = (0_i64 as u64);
            return Some(152);
        }
        152 => {
            return Some(153);
        }
        153 => {
            l.v55 = ((l.a1.wrapping_add(352_i64)) as i128);
            let _ = ((l.v134.wrapping_add(0_i64)), (l.dest as i64));
            let _ = ((l.v134.wrapping_add(3_i64)), ((l.dest as i64).wrapping_add(3_i64)));
            let _ = ((l.a1.wrapping_add(416_i64)), (l.v28 as i64));
            let _ = ((l.a1.wrapping_add(424_i64)), l.a2);
            let _ = ((l.a1.wrapping_add(432_i64)), (l.v28 as i64));
            let _ = ((l.a1.wrapping_add(440_i64)), (l.v50 as i64));
            l.v56 = ((l.v134.wrapping_add(3_i64)) as i32);
            let _ = ((l.a1.wrapping_add(441_i64)), (l.v134.wrapping_add(0_i64)));
            let _ = ((l.a1.wrapping_add(444_i64)), (l.v56 as i64));
            let _ = ((l.a1.wrapping_add(448_i64)), l.v135);
            let _ = ((l.a1.wrapping_add(456_i64)), (l.v131 as i64));
            let _ = ((l.a1.wrapping_add(464_i64)), (l.a1.wrapping_add(400_i64)));
            let _ = ((l.a1.wrapping_add(472_i64)), l.v51);
            let _ = ((l.a1.wrapping_add(480_i64)), l.v52);
            let _ = ((l.a1.wrapping_add(488_i64)), (l.v55 as i64));
            let _ = ((l.a1.wrapping_add(2568_i64)), 0_i64);
            l.v8 = l.v129;
            l.a2 = l.v127;
            l.v10 = l.v130;
            return Some(154);
        }
        154 => {
            let _ = sub_897c80(&[0_i64, (0_i64.wrapping_add(416_i64)), 0_i64]);
            return Some(if ((l.v141 as i64) == -2_i64) { 155 } else { 159 });
        }
        155 => {
            l.v57 = (4_i64 as i8);
            return Some(156);
        }
        156 => {
            let _ = (l.v10, (l.v57 as i64));
            let _ = ((l.v133 as i64), 3_i64);
            let _ = (l.v136, 3_i64);
            return Some(157);
        }
        157 => {
            l.v122 = (3_i64 as i8);
            l.result = (1_i64 as i8);
            return Some(353);
        }
        158 => {
            return Some(159);
        }
        159 => {
            let _ = ((l.a1.wrapping_add(410_i64)), 257_i64);
            l.v58 = ((l.v142 as i64) as i128);
            let _ = ((l.a1.wrapping_add(368_i64)), (l.v141 as i64));
            let _ = ((l.a1.wrapping_add(384_i64)), (l.v58 as i64));
            let _ = sub_896380(&[(0_i64.wrapping_add(416_i64))]);
            l.v60 = (l.a1.wrapping_add(368_i64));
            return Some(if (l.v60 != 0_i64) { 160 } else { 164 });
        }
        _ => None,
    }
}

// split-helper 5/9 | addr=0x8964b0 | source=crates/kr-services/src/items.rs:40 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8964b0_part4(l: &mut Locals8964B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_592920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_711ae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_896380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_897c80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v129 = l.v8;
            let _ = ((l.a1.wrapping_add(410_i64)), 0_i64);
            l.v61 = ((l.a1.wrapping_add(376_i64)) as u64);
            l.v62 = (l.a1.wrapping_add(384_i64));
            l.v63 = (l.a1.wrapping_add(392_i64));
            return Some(if (l.v60 == -1_i64) { 161 } else { 163 });
        }
        161 => {
            l.v127 = (l.a1.wrapping_add(384_i64));
            l.v131 = ((l.v61 as i64) as u64);
            l.v130 = (((((l.v130 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v64 = l.src;
            return Some(201);
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(191);
        }
        164 => {
            return Some(if ((l.a1.wrapping_add(409_i64)) != 0_i64) { 165 } else { 190 });
        }
        165 => {
            let _ = ((l.a1.wrapping_add(432_i64)), (l.a1.wrapping_add(392_i64)));
            let _ = ((l.a1.wrapping_add(416_i64)), (l.a1.wrapping_add(376_i64)));
            l.v65 = (0_i64 as i8);
            let _ = (0_i64, 1_i64);
            return Some(if (((l.v65 as i64) == 0_i64) && (0_i64 >= 2_i64)) { 166 } else { 167 });
        }
        166 => {
            let _ = ((l.dest as i64), (l.a1.wrapping_add(416_i64)));
            let _ = (((l.dest as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 18_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = sub_711ae0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(167);
        }
        167 => {
            return Some(if (0_i64 != 0_i64) { 168 } else { 169 });
        }
        168 => {
            let _ = (0_i64, 0_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = sub_225270(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(169);
        }
        169 => {
            let _ = ((l.a1.wrapping_add(413_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), (l.a1.wrapping_add(304_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), (l.a1.wrapping_add(288_i64)));
            let _ = ((l.a1.wrapping_add(412_i64)), 0_i64);
            l.v66 = ((l.a1.wrapping_add(312_i64)) as i128);
            l.v67 = ((l.a1.wrapping_add(328_i64)) as i128);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.a1.wrapping_add(344_i64)));
            let _ = (l.ptr, (l.v67 as i64));
            l.v68 = ((l.a1.wrapping_add(352_i64)) as i128);
            l.dest = ((l.v67 as i64) as i128);
            l.v69 = (0_i64 as i128);
            let _ = (0_i64, 0_i64);
            let _ = ((l.a1.wrapping_add(472_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.a1.wrapping_add(456_i64)), (l.v69 as i64));
            let _ = ((l.a1.wrapping_add(440_i64)), (l.v67 as i64));
            let _ = ((l.a1.wrapping_add(488_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(496_i64)), (l.v66 as i64));
            let _ = ((l.a1.wrapping_add(512_i64)), (l.v68 as i64));
            let _ = ((l.a1.wrapping_add(2592_i64)), 0_i64);
            return Some(170);
        }
        170 => {
            let _ = sub_897c80(&[0_i64, (0_i64.wrapping_add(440_i64)), 0_i64]);
            l.v70 = (l.ptr.wrapping_add(0_i64));
            return Some(if ((l.ptr.wrapping_add(0_i64)) == -2_i64) { 171 } else { 173 });
        }
        171 => {
            l.v57 = (5_i64 as i8);
            return Some(156);
        }
        172 => {
            return Some(173);
        }
        173 => {
            l.v129 = l.v8;
            l.v71 = (l.ptr.wrapping_add(1_i64));
            l.v63 = (0_i64.wrapping_add(1_i64));
            l.v72 = (0_i64.wrapping_add(0_i64));
            l.v73 = sub_896380(&[(0_i64.wrapping_add(440_i64))]);
            l.v73 = (((((l.v73 as i64) >> 8) << 8) | (((if ((l.v70.wrapping_add(1_i64)) != 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v130 = (((((l.v130 as i64) >> 32) << 32) | ((l.v73 as u32) as i64)));
            return Some(if (l.v70 == -1_i64) { 174 } else { 175 });
        }
        174 => {
            l.v131 = (l.v71 as u64);
            l.v127 = l.v72;
            l.v64 = l.src;
            return Some(185);
        }
        175 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            return Some(if (l.v70 == (0_i64.wrapping_add(3_i64))) { 176 } else { 177 });
        }
        176 => {
            l.v63 = 13_i64;
            return Some(177);
        }
        177 => {
            l.v74 = 0_i64;
            return Some(if (l.v70 != 3_i64) { 178 } else { 179 });
        }
        178 => {
            l.v74 = l.v72;
            return Some(179);
        }
        179 => {
            l.v64 = l.src;
            return Some(if (sub_592920(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 180 } else { 182 });
        }
        180 => {
            return Some(237);
        }
        181 => {
            return Some(182);
        }
        182 => {
            l.v131 = ((l.ptr.wrapping_add(0_i64)) as u64);
            l.v63 = (0_i64.wrapping_add(0_i64));
            l.v127 = (l.ptr.wrapping_add(1_i64));
            return Some(if ((l.v70 != (0_i64.wrapping_add(3_i64))) && (l.v71 != 0_i64)) { 183 } else { 184 });
        }
        183 => {
            let _ = free(&[0_i64]);
            return Some(184);
        }
        184 => {
            return Some(185);
        }
        185 => {
            return Some(if ((l.a1.wrapping_add(416_i64)) == 0_i64) { 186 } else { 188 });
        }
        186 => {
            return Some(201);
        }
        187 => {
            return Some(188);
        }
        188 => {
            l.v62 = (l.a1.wrapping_add(424_i64));
            return Some(234);
        }
        189 => {
            return Some(190);
        }
        190 => {
            l.v129 = l.v8;
            let _ = ((l.a1.wrapping_add(410_i64)), 0_i64);
            l.v61 = ((l.a1.wrapping_add(376_i64)) as u64);
            l.v62 = (l.a1.wrapping_add(384_i64));
            l.v63 = (l.a1.wrapping_add(392_i64));
            return Some(191);
        }
        191 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v77 = 13_i64;
            return Some(if (l.v60 != 3_i64) { 192 } else { 193 });
        }
        192 => {
            l.v77 = l.v63;
            return Some(193);
        }
        193 => {
            l.v78 = 0_i64;
            return Some(if (l.v60 != 3_i64) { 194 } else { 195 });
        }
        194 => {
            l.v78 = l.v62;
            return Some(195);
        }
        195 => {
            return Some(if (sub_592920(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 196 } else { 236 });
        }
        196 => {
            l.v131 = ((l.ptr.wrapping_add(0_i64)) as u64);
            l.v79 = ((l.ptr.wrapping_add(1_i64)) as i32);
            l.v127 = (l.ptr.wrapping_add(1_i64));
            l.v63 = (0_i64.wrapping_add(0_i64));
            return Some(if (l.v60 == 3_i64) { 197 } else { 199 });
        }
        197 => {
            l.v79 = ((((((l.v79 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as i32);
            l.v130 = (((((l.v130 as i64) >> 32) << 32) | (((l.v79 as i64) as u32) as i64)));
            l.v64 = l.src;
            return Some(201);
        }
        198 => {
            return Some(199);
        }
        199 => {
            l.v79 = ((((((l.v79 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as i32);
            l.v130 = (((((l.v130 as i64) >> 32) << 32) | (((l.v79 as i64) as u32) as i64)));
            l.v53 = ((if ((l.v61 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v64 = l.src;
            return Some(if ((l.v53 as i64) != 0_i64) { 200 } else { 233 });
        }
        _ => None,
    }
}

// split-helper 6/9 | addr=0x8964b0 | source=crates/kr-services/src/items.rs:40 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8964b0_part5(l: &mut Locals8964B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_896420 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b3f1a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            return Some(if ((l.a1.wrapping_add(410_i64)) != 0_i64) { 202 } else { 224 });
        }
        202 => {
            l.v81 = (l.a1.wrapping_add(368_i64));
            return Some(if (l.v81 == -1_i64) { 203 } else { 207 });
        }
        203 => {
            let _ = sub_896420(&[(0_i64.wrapping_add(368_i64))]);
            let _ = ((l.a1.wrapping_add(410_i64)), 0_i64);
            return Some(if (_InterlockedDecrement64(&[(l.a1.wrapping_add(400_i64))]) != 0_i64) { 204 } else { 206 });
        }
        204 => {
            return Some(211);
        }
        205 => {
            return Some(206);
        }
        206 => {
            return Some(223);
        }
        207 => {
            return Some(if ((l.v81 != 0_i64) && (((l.a1.wrapping_add(411_i64)) != 0_i64) && ((l.v81 != 3_i64) && ((l.a1.wrapping_add(376_i64)) != 0_i64)))) { 208 } else { 209 });
        }
        208 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(384_i64))]); 0_i64 })]);
            return Some(209);
        }
        209 => {
            let _ = ((l.a1.wrapping_add(411_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(410_i64)), 0_i64);
            return Some(if (_InterlockedDecrement64(&[(l.a1.wrapping_add(400_i64))]) != 0_i64) { 210 } else { 222 });
        }
        210 => {
            return Some(211);
        }
        211 => {
            let _ = ((l.a1.wrapping_add(410_i64)), 0_i64);
            return Some(if ((l.a1.wrapping_add(412_i64)) == 0_i64) { 212 } else { 217 });
        }
        212 => {
            return Some(213);
        }
        213 => {
            let _ = ((l.a1.wrapping_add(412_i64)), 0_i64);
            return Some(if (((l.a1.wrapping_add(413_i64)) != 0_i64) && (((l.a1.wrapping_add(288_i64)) >= 11_i64) && ((l.a1.wrapping_add(304_i64)) != 0_i64))) { 214 } else { 215 });
        }
        214 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(296_i64))]); 0_i64 })]);
            return Some(215);
        }
        215 => {
            let _ = ((l.a1.wrapping_add(413_i64)), 0_i64);
            return Some(77);
        }
        216 => {
            return Some(217);
        }
        217 => {
            return Some(218);
        }
        218 => {
            return Some(if ((l.a1.wrapping_add(328_i64)) > 0_i64) { 219 } else { 220 });
        }
        219 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(336_i64))]); 0_i64 })]);
            return Some(220);
        }
        220 => {
            return Some(213);
        }
        221 => {
            return Some(222);
        }
        222 => {
            return Some(223);
        }
        223 => {
            return Some(228);
        }
        224 => {
            let _ = ((l.a1.wrapping_add(410_i64)), 0_i64);
            return Some(if (_InterlockedDecrement64(&[(l.a1.wrapping_add(400_i64))]) != 0_i64) { 225 } else { 227 });
        }
        225 => {
            return Some(211);
        }
        226 => {
            return Some(227);
        }
        227 => {
            return Some(228);
        }
        228 => {
            let _ = sub_b3f1a0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(400_i64))]); 0_i64 })]);
            let _ = ((l.a1.wrapping_add(410_i64)), 0_i64);
            return Some(if ((l.a1.wrapping_add(412_i64)) == 0_i64) { 229 } else { 231 });
        }
        229 => {
            return Some(213);
        }
        230 => {
            return Some(231);
        }
        231 => {
            return Some(218);
        }
        232 => {
            return Some(233);
        }
        233 => {
            return Some(234);
        }
        234 => {
            let _ = free(&[0_i64]);
            return Some(201);
        }
        235 => {
            return Some(236);
        }
        236 => {
            return Some(237);
        }
        237 => {
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(238);
        }
        238 => {
            return Some(240);
        }
        239 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/9 | addr=0x8964b0 | source=crates/kr-services/src/items.rs:40 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8964b0_part6(l: &mut Locals8964B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a343d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a37490 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(25);
        }
        241 => {
            return Some(242);
        }
        242 => {
            return Some(244);
        }
        243 => {
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            l.v8 = (l.a1.wrapping_add(32_i64));
            let _ = ((l.a1.wrapping_add(48_i64)), (l.a1.wrapping_add(16_i64)));
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = ((l.a1.wrapping_add(32_i64)), l.a1);
            l.v136 = (l.a1.wrapping_add(2608_i64));
            let _ = ((l.a1.wrapping_add(2608_i64)), 0_i64);
            return Some(244);
        }
        244 => {
            let _ = ((l.a1.wrapping_add(2609_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(56_i64)), l.v8);
            l.v16 = (l.v8.wrapping_add(16_i64));
            let _ = ((l.a1.wrapping_add(72_i64)), l.v16);
            return Some(if (l.v16 == 0_i64) { 245 } else { 247 });
        }
        245 => {
            return Some(249);
        }
        246 => {
            return Some(247);
        }
        247 => {
            l.v17 = malloc(&[(0_i64.wrapping_mul(l.v16))]);
            l.v18 = l.v16;
            return Some(if (l.v17 == 0_i64) { 248 } else { 250 });
        }
        248 => {
            let _ = sub_16c973(&[0_i64, (0_i64.wrapping_mul(l.v16))]);
            return Some(249);
        }
        249 => {
            l.v17 = 0_i64;
            l.v18 = 0_i64;
            return Some(250);
        }
        250 => {
            let _ = ((l.a1.wrapping_add(80_i64)), l.v16);
            let _ = ((l.a1.wrapping_add(88_i64)), l.v17);
            let _ = ((l.a1.wrapping_add(96_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(112_i64)), 8_i64);
            let _ = ((l.a1.wrapping_add(120_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(2609_i64)), 1_i64);
            return Some(if (l.v18 == 0_i64) { 251 } else { 253 });
        }
        251 => {
            return Some(301);
        }
        252 => {
            return Some(253);
        }
        253 => {
            l.v127 = l.a2;
            l.v129 = l.v8;
            l.v19 = (l.a1.wrapping_add(64_i64));
            l.v20 = (24_i64.wrapping_mul(l.v18));
            l.v21 = 0_i64;
            l.v22 = 0_i64;
            return Some(254);
        }
        254 => {
            l.v23 = (l.v19.wrapping_add((l.v22.wrapping_add(16_i64))));
            return Some(if (l.v23 == 0_i64) { 255 } else { 257 });
        }
        255 => {
            return Some(296);
        }
        256 => {
            return Some(257);
        }
        257 => {
            l.v24 = (l.v19.wrapping_add((l.v22.wrapping_add(8_i64))));
            return Some(if (l.v23 == 1_i64) { 258 } else { 262 });
        }
        258 => {
            return Some(if (l.v24 == 48_i64) { 259 } else { 261 });
        }
        259 => {
            return Some(296);
        }
        260 => {
            return Some(261);
        }
        261 => {
            return Some(266);
        }
        262 => {
            return Some(if (l.v23 < 0_i64) { 263 } else { 265 });
        }
        263 => {
            return Some(268);
        }
        264 => {
            return Some(265);
        }
        265 => {
            return Some(266);
        }
        266 => {
            l.v132 = l.v20;
            l.v25 = malloc(&[0_i64]);
            return Some(if (l.v25 == 0_i64) { 267 } else { 270 });
        }
        267 => {
            l.v21 = 1_i64;
            l.a2 = l.v23;
            return Some(268);
        }
        268 => {
            let _ = sub_16c973(&[0_i64, l.a2]);
            return Some(269);
        }
        269 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(270);
        }
        270 => {
            l.a2 = l.v25;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v133 = (sub_a05bb0(&[0_i64, 0_i64, 0_i64]) as f64);
            let _ = free(&[0_i64]);
            return Some(if ((l.v133 as i64) < ((0.0_f64).to_bits() as i64)) { 271 } else { 273 });
        }
        271 => {
            return Some(279);
        }
        272 => {
            return Some(273);
        }
        273 => {
            return Some(if (0_i64 != 0_i64) { 274 } else { 275 });
        }
        274 => {
            let _ = ((l.dest as i64), 0_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), (l.dest as i64));
            let _ = sub_225270(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, l.a6, 0_i64]);
            return Some(275);
        }
        275 => {
            l.v27 = sub_a343d0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v19.wrapping_add((l.v22.wrapping_add(8_i64))))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v19.wrapping_add((l.v22.wrapping_add(16_i64))))]); 0_i64 })]);
            return Some(if (l.v27 != 0_i64) { 276 } else { 281 });
        }
        276 => {
            return Some(if (_InterlockedDecrement64(&[l.v27]) == 0_i64) { 277 } else { 278 });
        }
        277 => {
            let _ = sub_a37490(&[0_i64]);
            return Some(278);
        }
        278 => {
            return Some(279);
        }
        279 => {
            l.v21 = 0_i64;
            l.v20 = l.v132;
            return Some(296);
        }
        _ => None,
    }
}

// split-helper 8/9 | addr=0x8964b0 | source=crates/kr-services/src/items.rs:40 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8964b0_part7(l: &mut Locals8964B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a343d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d97abc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            l.v133 = ((l.v19.wrapping_add((l.v22.wrapping_add(16_i64)))) as f64);
            l.v28 = ((l.v133 as i64) as u64);
            return Some(if ((l.v133 as i64) != ((0.0_f64).to_bits() as i64)) { 282 } else { 291 });
        }
        282 => {
            l.src = (l.v19.wrapping_add((l.v22.wrapping_add(8_i64))));
            l.v29 = malloc(&[0_i64]);
            return Some(if (l.v29 == 0_i64) { 283 } else { 285 });
        }
        283 => {
            return Some(148);
        }
        284 => {
            return Some(285);
        }
        285 => {
            l.v30 = l.v29;
            let _ = memcpy(&[0_i64, l.src, 0_i64]);
            l.v31 = (l.a1.wrapping_add(120_i64));
            return Some(if (l.v31 != (l.a1.wrapping_add(104_i64))) { 286 } else { 288 });
        }
        286 => {
            return Some(295);
        }
        287 => {
            return Some(288);
        }
        288 => {
            return Some(289);
        }
        289 => {
            let _ = sub_224400(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(104_i64))]); 0_i64 })]);
            return Some(295);
        }
        290 => {
            return Some(291);
        }
        291 => {
            l.v30 = 1_i64;
            l.v31 = (l.a1.wrapping_add(120_i64));
            return Some(if (l.v31 == (l.a1.wrapping_add(104_i64))) { 292 } else { 294 });
        }
        292 => {
            return Some(289);
        }
        293 => {
            return Some(294);
        }
        294 => {
            return Some(295);
        }
        295 => {
            l.v32 = (l.a1.wrapping_add(112_i64));
            l.v33 = (3_i64.wrapping_mul(l.v31));
            l.v34 = ((l.v133 as i64) as f64);
            let _ = ((l.v32.wrapping_add((8_i64.wrapping_mul(l.v33)))), (l.v133 as i64));
            let _ = ((l.v32.wrapping_add(((8_i64.wrapping_mul(l.v33)).wrapping_add(8_i64)))), l.v30);
            let _ = ((l.v32.wrapping_add(((8_i64.wrapping_mul(l.v33)).wrapping_add(16_i64)))), (l.v34 as i64));
            let _ = ((l.a1.wrapping_add(120_i64)), (l.v31.wrapping_add(1_i64)));
            l.v21 = 0_i64;
            l.v20 = l.v132;
            return Some(296);
        }
        296 => {
            l.v22 = (l.v22 as i64).wrapping_add(24_i64);
            return Some(if (l.v20 != l.v22) { 254 } else { 297 });
        }
        297 => {
            return Some(if ((l.a1.wrapping_add(120_i64)) != 0_i64) { 298 } else { 300 });
        }
        298 => {
            let _ = ((l.a1.wrapping_add(2609_i64)), 0_i64);
            l.v132 = (l.a1.wrapping_add(128_i64));
            let _ = ((l.a1.wrapping_add(128_i64)), (l.a1.wrapping_add(104_i64)));
            let _ = ((l.a1.wrapping_add(144_i64)), (l.a1.wrapping_add(120_i64)));
            let _ = ((l.v133 as i64), (l.a1.wrapping_add(2600_i64)));
            let _ = ((l.a1.wrapping_add(2600_i64)), 0_i64);
            l.v8 = l.v129;
            l.a2 = l.v127;
            return Some(27);
        }
        299 => {
            return Some(300);
        }
        300 => {
            l.v8 = l.v129;
            return Some(301);
        }
        301 => {
            l.v129 = l.v8;
            l.v108 = (l.a1.wrapping_add(72_i64));
            return Some(if (l.v108 != 0_i64) { 302 } else { 309 });
        }
        302 => {
            l.v109 = (l.a1.wrapping_add(64_i64));
            l.v110 = (24_i64.wrapping_mul(l.v108));
            l.v111 = 0_i64;
            return Some(303);
        }
        303 => {
            return Some(if (0_i64 != 0_i64) { 304 } else { 305 });
        }
        304 => {
            let _ = ((l.dest as i64), 0_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), (l.dest as i64));
            let _ = sub_225270(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, l.a6, 0_i64]);
            return Some(305);
        }
        305 => {
            l.v113 = sub_a343d0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v109.wrapping_add((l.v111.wrapping_add(8_i64))))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v109.wrapping_add((l.v111.wrapping_add(16_i64))))]); 0_i64 })]);
            l.v114 = (l.a1.wrapping_add(96_i64));
            return Some(if (l.v114 == (l.a1.wrapping_add(80_i64))) { 306 } else { 307 });
        }
        306 => {
            let _ = sub_d97abc(&[(0_i64.wrapping_add(80_i64))]);
            return Some(307);
        }
        307 => {
            let _ = (((l.a1.wrapping_add(88_i64)).wrapping_add((8_i64.wrapping_mul(l.v114)))), l.v113);
            l.v112 = (l.v114.wrapping_add(1_i64));
            let _ = ((l.a1.wrapping_add(96_i64)), l.v112);
            l.v111 = (l.v111 as i64).wrapping_add(24_i64);
            return Some(if (l.v110 != l.v111) { 303 } else { 308 });
        }
        308 => {
            return Some(310);
        }
        309 => {
            l.v112 = (l.a1.wrapping_add(96_i64));
            return Some(310);
        }
        310 => {
            l.v132 = (l.a1.wrapping_add(80_i64));
            l.v115 = (l.a1.wrapping_add(88_i64));
            return Some(if ((l.a1.wrapping_add(2609_i64)) != 0_i64) { 311 } else { 320 });
        }
        311 => {
            l.v127 = (l.a1.wrapping_add(112_i64));
            l.v116 = (l.a1.wrapping_add(120_i64));
            return Some(if (l.v116 != 0_i64) { 312 } else { 317 });
        }
        312 => {
            l.v117 = (l.v127.wrapping_add(8_i64));
            return Some(313);
        }
        313 => {
            return Some(if ((l.v117.wrapping_sub(1_i64)) != 0_i64) { 314 } else { 315 });
        }
        314 => {
            let _ = free(&[0_i64]);
            return Some(315);
        }
        315 => {
            l.v117 = (l.v117 as i64).wrapping_add(3_i64);
            l.v116 = (l.v116 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v116 != 0_i64) { 313 } else { 316 });
        }
        316 => {
            return Some(317);
        }
        317 => {
            return Some(if ((l.a1.wrapping_add(104_i64)) != 0_i64) { 318 } else { 319 });
        }
        318 => {
            let _ = free(&[0_i64]);
            return Some(319);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/9 | addr=0x8964b0 | source=crates/kr-services/src/items.rs:40 | blocks=320..355
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8964b0_part8(l: &mut Locals8964B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1cf6440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_208fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_209230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_896000 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a37490 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            let _ = ((l.a1.wrapping_add(2609_i64)), 0_i64);
            l.v127 = (l.a1.wrapping_add(64_i64));
            l.v118 = (l.a1.wrapping_add(72_i64));
            return Some(if (l.v118 != 0_i64) { 321 } else { 326 });
        }
        321 => {
            l.v119 = (l.v127.wrapping_add(8_i64));
            return Some(322);
        }
        322 => {
            return Some(if ((l.v119.wrapping_sub(1_i64)) != 0_i64) { 323 } else { 324 });
        }
        323 => {
            let _ = free(&[0_i64]);
            return Some(324);
        }
        324 => {
            l.v119 = (l.v119 as i64).wrapping_add(3_i64);
            l.v118 = (l.v118 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v118 != 0_i64) { 322 } else { 325 });
        }
        325 => {
            return Some(326);
        }
        326 => {
            return Some(if ((l.a1.wrapping_add(56_i64)) != 0_i64) { 327 } else { 328 });
        }
        327 => {
            let _ = free(&[0_i64]);
            return Some(328);
        }
        328 => {
            let _ = (l.v136, 1_i64);
            return Some(if (l.v132 == -1_i64) { 329 } else { 331 });
        }
        329 => {
            return Some(157);
        }
        330 => {
            return Some(331);
        }
        331 => {
            let _ = sub_896000(&[0_i64]);
            return Some(if (l.v112 != 0_i64) { 332 } else { 339 });
        }
        332 => {
            l.i = 0_i64;
            return Some(333);
        }
        333 => {
            return Some(if (l.i != l.v112) { 334 } else { 338 });
        }
        334 => {
            l.v121 = (l.v115.wrapping_add(l.i));
            return Some(if ((l.v121 != 0_i64) && (_InterlockedDecrement64(&[l.v121]) == 0_i64)) { 336 } else { 337 });
        }
        335 => {
            l.i = (l.i as i64).wrapping_add(1_i64) as i64;
            return Some(333);
        }
        336 => {
            let _ = sub_a37490(&[(0_i64.wrapping_add(l.i))]);
            return Some(337);
        }
        337 => {
            return Some(333);
        }
        338 => {
            return Some(339);
        }
        339 => {
            return Some(if (l.v132 != 0_i64) { 340 } else { 341 });
        }
        340 => {
            let _ = free(&[0_i64]);
            return Some(341);
        }
        341 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v124 = (l.a1.wrapping_add(24_i64));
            return Some(if (_InterlockedCompareExchange8(&[(l.v124.wrapping_add(16_i64)), 1_i64, 0_i64]) != 0_i64) { 342 } else { 343 });
        }
        342 => {
            let _ = sub_209230(&[(0_i64.wrapping_add(16_i64))]);
            return Some(343);
        }
        343 => {
            let _ = ((l.v124.wrapping_add(17_i64)), 1_i64);
            return Some(if ((_InterlockedExchangeAdd8(&[(l.v124.wrapping_add(16_i64)), 255_i64]) & 2_i64) != 0_i64) { 344 } else { 348 });
        }
        344 => {
            let _ = sub_208fc0(&[(0_i64.wrapping_add(16_i64))]);
            l.v122 = (1_i64 as i8);
            return Some(if (_InterlockedDecrement64(&[(l.a1.wrapping_add(24_i64))]) == 0_i64) { 345 } else { 347 });
        }
        345 => {
            return Some(346);
        }
        346 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = sub_1cf6440(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(24_i64))]); 0_i64 })]);
            return Some(347);
        }
        347 => {
            return Some(352);
        }
        348 => {
            l.v122 = (1_i64 as i8);
            return Some(if (_InterlockedDecrement64(&[(l.a1.wrapping_add(24_i64))]) == 0_i64) { 349 } else { 351 });
        }
        349 => {
            return Some(346);
        }
        350 => {
            return Some(351);
        }
        351 => {
            return Some(352);
        }
        352 => {
            l.result = (0_i64 as i8);
            return Some(353);
        }
        353 => {
            let _ = ((l.a1.wrapping_add(2616_i64)), (l.v122 as i64));
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        354 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x8964b0 | size=6090B | source=crates/kr-services/src/items.rs:40
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_8964b0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64) -> i8 {
    let mut l = Locals8964B0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        dest: 0_i128,
        i: 0_i64,
        ptr: 0_i64,
        result: 0_i8,
        src: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_u64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i64,
        v121: 0_i64,
        v122: 0_i8,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i8,
        v127: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_u64,
        v132: 0_i64,
        v133: 0.0_f64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i128,
        v138: 0_i64,
        v139: 0_i128,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i128,
        v142: 0_i128,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i64,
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
        v26: 0.0_f64,
        v27: 0_i64,
        v28: 0_u64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0.0_f64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i128,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i8,
        v50: 0_u32,
        v51: 0_i64,
        v52: 0_i64,
        v53: false,
        v54: 0_i64,
        v55: 0_i128,
        v56: 0_i32,
        v57: 0_i8,
        v58: 0_i128,
        v59: 0_i64,
        v60: 0_i64,
        v61: 0_u64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i8,
        v66: 0_i128,
        v67: 0_i128,
        v68: 0_i128,
        v69: 0_i128,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i32,
        v8: 0_i64,
        v80: 0_i32,
        v81: 0_i64,
        v82: 0_i128,
        v83: 0_i128,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i32,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_u64,
        v99: 0_i64,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_8964b0_part0(&mut l, _pc),
            1 => sub_8964b0_part1(&mut l, _pc),
            2 => sub_8964b0_part2(&mut l, _pc),
            3 => sub_8964b0_part3(&mut l, _pc),
            4 => sub_8964b0_part4(&mut l, _pc),
            5 => sub_8964b0_part5(&mut l, _pc),
            6 => sub_8964b0_part6(&mut l, _pc),
            7 => sub_8964b0_part7(&mut l, _pc),
            8 => sub_8964b0_part8(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xcd6bab | source=crates/kr-services/src/items.rs:40 | blocks=104 | chunks=3
#[allow(dead_code)]
struct LocalsCD6BAB {
    a1: i64,
    a2: i64,
    a3: i64,
    i: i64,
    j: i64,
    result: i8,
    src: i64,
    v10: i64,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v20: i64,
    v21: i128,
    v22: i128,
    v23: i128,
    v24: i8,
    v25: i128,
    v26: i128,
    v27: i128,
    v28: i128,
    v29: i128,
    v3: i64,
    v30: i8,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i8,
    v35: i128,
    v36: i128,
    v37: i128,
    v38: i64,
    v39: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: u64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i32,
    v50: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v57: i64,
    v58: i128,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v65: i128,
    v66: i64,
    v67: i128,
    v68: i64,
    v69: i128,
    v7: i64,
    v70: i64,
    v71: u128,
    v72: i64,
    v73: i128,
    v74: i64,
    v75: i128,
    v76: i64,
    v77: i128,
    v78: i64,
    v8: i64,
    v80: i64,
    v81: i64,
    v9: i64,
    _ret: i8,
}

// split-helper 1/3 | addr=0xcd6bab | source=crates/kr-services/src/items.rs:40 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_cd6bab_part0(l: &mut LocalsCD6BAB, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4f030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd53f9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd5665 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd782b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7873 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cde4a7 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb9683 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb974c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb9803 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // core::panic::Location *v64;
            l.v3 = l.a3;
            l.v5 = ((l.a2.wrapping_add(2576_i64)) as i32);
            l.v61 = l.a1;
            return Some(if ((l.v5 as i64) != 0_i64) { 1 } else { 83 });
        }
        1 => {
            return Some(if ((l.v5 as i64) != 3_i64) { 2 } else { 3 });
        }
        2 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(3);
        }
        3 => {
            l.v6 = (l.a2.wrapping_add(2568_i64));
            l.v7 = (l.a2.wrapping_add(96_i64));
            return Some(if ((l.a2.wrapping_add(2568_i64)) != 0_i64) { 4 } else { 19 });
        }
        4 => {
            return Some(if ((l.a2.wrapping_add(2568_i64)) == 3_i64) { 5 } else { 18 });
        }
        5 => {
            l.v8 = (l.a2.wrapping_add(376_i64));
            l.v9 = (l.a2.wrapping_add(376_i64));
            l.v10 = (l.a2.wrapping_add(176_i64));
            l.v60 = (l.a2.wrapping_add(96_i64));
            l.v55 = (l.a2.wrapping_add(2568_i64));
            return Some(match l.v9 {
                0_i64 => 7, /* unrecovered variant at 0xcd6bab */
                1_i64 => 9, /* unrecovered variant at 0xcd6bab */
                2_i64 => 10, /* unrecovered variant at 0xcd6bab */
                3_i64 => 11, /* unrecovered variant at 0xcd6bab */
                4_i64 => 13, /* unrecovered variant at 0xcd6bab */
                5_i64 => 15, /* unrecovered variant at 0xcd6bab */
                _ => 17, /* unrecovered default arm at 0xcd6bab */
            });
        }
        6 => {
            return Some(7);
        }
        7 => {
            l.v11 = (l.a2.wrapping_add(224_i64));
            l.v12 = (l.a2.wrapping_add(232_i64));
            l.v13 = (l.a2.wrapping_add(240_i64));
            l.v14 = (l.a2.wrapping_add(248_i64));
            return Some(23);
        }
        8 => {
            return Some(9);
        }
        9 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(10);
        }
        10 => {
            let _ = BUG(&[]);
            return Some(11);
        }
        11 => {
            l.v54 = (l.a2.wrapping_add(176_i64));
            return Some(25);
        }
        12 => {
            return Some(13);
        }
        13 => {
            l.v54 = (l.a2.wrapping_add(176_i64));
            return Some(34);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v54 = (l.a2.wrapping_add(176_i64));
            return Some(71);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(18);
        }
        18 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            let _ = ((l.a2.wrapping_add(136_i64)), (l.v7.wrapping_add(16_i64)));
            let _ = ((l.a2.wrapping_add(120_i64)), l.v7);
            let _ = ((l.v62.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v62.wrapping_add(2_i64)), 0_i64);
            let _ = sub_cd54fd(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_eb9683(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(128_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(136_i64))]); 0_i64 })]);
            return Some(if ((((l.src.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 21 } else { 22 });
        }
        21 => {
            let _ = ((l.v71 as i64), (l.src.wrapping_add(1_i64)));
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(22);
        }
        22 => {
            l.v55 = l.v6;
            l.v60 = l.v7;
            let _ = (l.v72, (l.src.wrapping_add(2_i64)));
            l.v71 = (l.src as u128);
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_cd7806(&[0_i64]);
            let _ = qmemcpy(&[l.src, l.v62, 24_i64]);
            l.v21 = (l.v62 as i128);
            let _ = ((l.a2.wrapping_add(168_i64)), (l.v62.wrapping_add(2_i64)));
            let _ = ((l.a2.wrapping_add(152_i64)), (l.v21 as i64));
            let _ = ((l.a2.wrapping_add(144_i64)), 5_i64);
            let _ = sub_eb974c(&[0_i64, (0_i64.wrapping_add(144_i64))]);
            let _ = memset(&[(l.src.wrapping_add(3_i64)), 2_i64, 24_i64]);
            let _ = qmemcpy(&[l.v80, l.src, 0_i64]);
            l.v22 = (l.src as i128);
            l.v23 = ((l.src.wrapping_add(2_i64)) as i128);
            l.v10 = (l.a2.wrapping_add(176_i64));
            let _ = ((l.a2.wrapping_add(208_i64)), (l.src.wrapping_add(4_i64)));
            let _ = ((l.a2.wrapping_add(192_i64)), (l.v23 as i64));
            let _ = ((l.a2.wrapping_add(176_i64)), (l.v22 as i64));
            l.v11 = 0_i64;
            let _ = ((l.a2.wrapping_add(224_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(232_i64)), 29_i64);
            l.v13 = 0_i64;
            let _ = ((l.a2.wrapping_add(240_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(248_i64)), 74_i64);
            l.v8 = (l.a2.wrapping_add(376_i64));
            let _ = ((l.a2.wrapping_add(376_i64)), 0_i64);
            l.v12 = 29_i64;
            l.v14 = 74_i64;
            return Some(23);
        }
        23 => {
            let _ = ((l.a2.wrapping_add(378_i64)), 16842752_i64);
            let _ = ((l.a2.wrapping_add(256_i64)), (l.a2.wrapping_add(200_i64)));
            let _ = ((l.a2.wrapping_add(272_i64)), (l.a2.wrapping_add(216_i64)));
            let _ = ((l.a2.wrapping_add(280_i64)), l.v11);
            let _ = ((l.a2.wrapping_add(288_i64)), l.v12);
            let _ = ((l.a2.wrapping_add(296_i64)), l.v10);
            l.v54 = l.v10;
            let _ = ((l.a2.wrapping_add(312_i64)), (l.v10.wrapping_add(16_i64)));
            let _ = ((l.a2.wrapping_add(320_i64)), l.v13);
            let _ = ((l.a2.wrapping_add(328_i64)), l.v14);
            l.v24 = (sub_eb9803(&[]) as i8);
            let _ = ((l.a2.wrapping_add(377_i64)), (l.v24 as i64));
            return Some(if (((l.v24 as i64) != 0_i64) && (0_i64 != 0_i64)) { 24 } else { 33 });
        }
        24 => {
            let _ = sub_cd782b(&[]);
            let _ = ((l.a2.wrapping_add(381_i64)), 0_i64);
            l.v68 = (l.a2.wrapping_add(272_i64));
            l.v67 = ((l.a2.wrapping_add(256_i64)) as i128);
            l.v25 = ((l.a2.wrapping_add(280_i64)) as i128);
            let _ = ((l.a2.wrapping_add(380_i64)), 0_i64);
            l.v66 = (l.a2.wrapping_add(312_i64));
            l.v65 = ((l.a2.wrapping_add(296_i64)) as i128);
            l.v26 = ((l.a2.wrapping_add(320_i64)) as i128);
            let _ = ((l.a2.wrapping_add(416_i64)), ((l.v67 as i64).wrapping_add(1_i64)));
            let _ = ((l.a2.wrapping_add(424_i64)), l.v68);
            let _ = ((l.a2.wrapping_add(384_i64)), (l.v65 as i64));
            let _ = ((l.a2.wrapping_add(400_i64)), l.v66);
            let _ = ((l.a2.wrapping_add(408_i64)), (l.v67 as i64));
            let _ = ((l.a2.wrapping_add(432_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(440_i64)), (l.v25 as i64));
            let _ = ((l.a2.wrapping_add(456_i64)), (l.v26 as i64));
            let _ = ((l.a2.wrapping_add(2536_i64)), 0_i64);
            return Some(25);
        }
        25 => {
            let _ = sub_cd7873(&[0_i64, (0_i64.wrapping_add(384_i64)), 0_i64]);
            l.v39 = (l.v62.wrapping_add(0_i64));
            return Some(if ((l.v62.wrapping_add(0_i64)) == -2_i64) { 26 } else { 28 });
        }
        26 => {
            l.v30 = (3_i64 as i8);
            return Some(73);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v70 = l.v63;
            l.v69 = ((l.v62.wrapping_add(1_i64)) as i128);
            let _ = sub_cde4a7(&[(0_i64.wrapping_add(384_i64))]);
            return Some(if (l.v39 == -1_i64) { 29 } else { 30 });
        }
        29 => {
            l.v59 = l.v70;
            l.v58 = ((l.v69 as i64) as i128);
            l.v33 = 0_i64;
            return Some(31);
        }
        30 => {
            let _ = ((l.v62.wrapping_add(0_i64)), l.v39);
            let _ = ((l.v62.wrapping_add(1_i64)), (l.v69 as i64));
            l.v63 = l.v70;
            let _ = sub_cd53f9(&[0_i64, 0_i64]);
            let _ = sub_cd545e(&[0_i64]);
            l.v33 = 1_i64;
            return Some(31);
        }
        31 => {
            l.v41 = l.v54;
            let _ = ((l.a2.wrapping_add(380_i64)), 0_i64);
            return Some(52);
        }
        32 => {
            return Some(33);
        }
        33 => {
            let _ = ((l.a2.wrapping_add(368_i64)), sub_b4f030(&[]));
            let _ = sub_cd5665(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(256_i64))]);
            l.v77 = ((l.a2.wrapping_add(280_i64)) as i128);
            let _ = sub_cd7810(&[0_i64, (0_i64.wrapping_add(296_i64))]);
            l.v27 = ((l.a2.wrapping_add(320_i64)) as i128);
            l.v28 = (l.v72 as i128);
            l.v29 = ((l.v72.wrapping_add(2_i64)) as i128);
            let _ = ((l.a2.wrapping_add(384_i64)), (l.v71 as i64));
            let _ = ((l.a2.wrapping_add(400_i64)), (l.v28 as i64));
            let _ = ((l.a2.wrapping_add(416_i64)), (l.v29 as i64));
            let _ = ((l.a2.wrapping_add(432_i64)), (l.a2.wrapping_add(368_i64)));
            let _ = ((l.a2.wrapping_add(440_i64)), (l.v77 as i64));
            let _ = ((l.a2.wrapping_add(456_i64)), (l.v27 as i64));
            let _ = ((l.a2.wrapping_add(2536_i64)), 0_i64);
            return Some(34);
        }
        34 => {
            let _ = sub_cd7873(&[0_i64, (0_i64.wrapping_add(384_i64)), 0_i64]);
            l.v30 = (4_i64 as i8);
            return Some(if ((((l.v78.wrapping_add(0_i64)) as u32) as i64) == -2_i64) { 35 } else { 37 });
        }
        35 => {
            return Some(73);
        }
        36 => {
            return Some(37);
        }
        37 => {
            let _ = ((l.a2.wrapping_add(378_i64)), 257_i64);
            let _ = qmemcpy(&[(l.a2.wrapping_add(336_i64)), l.v78, 32_i64]);
            let _ = sub_cde4a7(&[(0_i64.wrapping_add(384_i64))]);
            l.v31 = (l.a2.wrapping_add(336_i64));
            return Some(if (l.v31 != 0_i64) { 38 } else { 67 });
        }
        38 => {
            let _ = ((l.a2.wrapping_add(378_i64)), 0_i64);
            l.v32 = (l.a2.wrapping_add(344_i64));
            return Some(if (l.v31 == -1_i64) { 39 } else { 66 });
        }
        39 => {
            l.v59 = (l.a2.wrapping_add(360_i64));
            l.v58 = (l.v32 as i128);
            l.v33 = 0_i64;
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xcd6bab | source=crates/kr-services/src/items.rs:40 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_cd6bab_part1(l: &mut LocalsCD6BAB, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR128__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176ed0d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a34720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a5e770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2c1e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2c2a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd53f9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd68d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd692e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a69 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd782b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7873 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7a91 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cde4a7 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5237 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb9655 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if ((l.a2.wrapping_add(378_i64)) != 0_i64) { 41 } else { 47 });
        }
        41 => {
            l.v42 = (l.a2.wrapping_add(336_i64));
            l.v43 = (l.a2.wrapping_add(336_i64));
            return Some(if (l.v43 == -1_i64) { 42 } else { 43 });
        }
        42 => {
            let _ = sub_cd6a69(&[0_i64]);
            return Some(46);
        }
        43 => {
            return Some(if ((l.v43 != 0_i64) && ((l.a2.wrapping_add(379_i64)) != 0_i64)) { 44 } else { 45 });
        }
        44 => {
            let _ = sub_cd545e(&[0_i64]);
            return Some(45);
        }
        45 => {
            let _ = ((l.a2.wrapping_add(379_i64)), 0_i64);
            return Some(46);
        }
        46 => {
            return Some(47);
        }
        47 => {
            let _ = ((l.a2.wrapping_add(378_i64)), 0_i64);
            let _ = sub_cd2c1e(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(368_i64))]); 0_i64 })]);
            let _ = ((l.a2.wrapping_add(378_i64)), 0_i64);
            return Some(if ((l.a2.wrapping_add(380_i64)) != 0_i64) { 48 } else { 49 });
        }
        48 => {
            let _ = sub_cf5237(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(296_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(304_i64))]); 0_i64 })]);
            return Some(49);
        }
        49 => {
            let _ = ((l.a2.wrapping_add(380_i64)), 0_i64);
            return Some(if ((l.a2.wrapping_add(381_i64)) != 0_i64) { 50 } else { 51 });
        }
        50 => {
            let _ = sub_cd2c2a(&[(0_i64.wrapping_add(256_i64))]);
            return Some(51);
        }
        51 => {
            let _ = ((l.a2.wrapping_add(381_i64)), 0_i64);
            l.v41 = l.v54;
            return Some(52);
        }
        52 => {
            l.v45 = ((l.v58 as i64).wrapping_add(1_i64));
            l.v44 = ((l.v58 as i64) as u64);
            l.v46 = l.v59;
            let _ = ((l.a2.wrapping_add(376_i64)), 1_i64);
            let _ = sub_cd692e(&[0_i64]);
            let _ = sub_cd6a26(&[(0_i64.wrapping_add(144_i64))]);
            let _ = sub_176ed0d(&[(0_i64.wrapping_add(120_i64))]);
            let _ = ((l.a2.wrapping_add(2568_i64)), 1_i64);
            let _ = sub_cd68d0(&[0_i64]);
            return Some(if (l.v33 != 0_i64) { 53 } else { 56 });
        }
        53 => {
            l.v71 = (__PAIR128__(&[l.v45, (l.v44 as i64)]) as u128);
            let _ = ((l.v72.wrapping_add(0_i64)), l.v46);
            return Some(if (0_i64 != 0_i64) { 54 } else { 55 });
        }
        54 => {
            let _ = ((l.v65 as i64), (l.v71 as i64));
            let _ = (((l.v65 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(1_i64)), 18_i64);
            let _ = ((l.src.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(3_i64)), 18_i64);
            let _ = ((l.src.wrapping_add(4_i64)), 0_i64);
            let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
            l.v45 = ((l.v71 as i64).wrapping_add(1_i64));
            l.v44 = ((l.v71 as i64) as u64);
            return Some(55);
        }
        55 => {
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            return Some(64);
        }
        56 => {
            l.v47 = (272_i64.wrapping_mul(l.v46));
            let _ = ((l.v71 as i64), l.v45);
            let _ = ((l.v72.wrapping_add(0_i64)), (l.v44 as i64));
            l.v57 = (l.v45.wrapping_add((34_i64.wrapping_mul(l.v46))));
            let _ = ((l.v72.wrapping_add(1_i64)), l.v57);
            l.v48 = (l.v45.wrapping_add(34_i64));
            return Some(57);
        }
        57 => {
            return Some(if (l.v47 != 0_i64) { 58 } else { 62 });
        }
        58 => {
            return Some(if (l.v45 == 2_i64) { 59 } else { 61 });
        }
        59 => {
            return Some(63);
        }
        60 => {
            return Some(61);
        }
        61 => {
            let _ = qmemcpy(&[l.src, l.v45, 0_i64]);
            let _ = sub_a5e770(&[0_i64]);
            l.v49 = sub_a34720(&[l.src]);
            let _ = sub_cd7a91(&[0_i64]);
            l.v48 = (l.v48 as i64).wrapping_add(34_i64);
            l.v47 = (l.v47 as i64).wrapping_sub(272_i64);
            l.v45 = (l.v45 as i64).wrapping_add(34_i64);
            return Some(57);
        }
        62 => {
            l.v48 = l.v57;
            return Some(63);
        }
        63 => {
            let _ = (((l.v71 as i64).wrapping_add(1_i64)), l.v48);
            let _ = sub_eb9655(&[]);
            return Some(64);
        }
        64 => {
            return Some(95);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(81);
        }
        67 => {
            return Some(if ((l.a2.wrapping_add(377_i64)) != 0_i64) { 68 } else { 80 });
        }
        68 => {
            let _ = ((l.a2.wrapping_add(400_i64)), (l.a2.wrapping_add(360_i64)));
            let _ = ((l.a2.wrapping_add(384_i64)), (l.a2.wrapping_add(344_i64)));
            l.v34 = (0_i64 as i8);
            let _ = (0_i64, 1_i64);
            return Some(if (((l.v34 as i64) == 0_i64) && (0_i64 >= 2_i64)) { 69 } else { 70 });
        }
        69 => {
            let _ = ((l.v81.wrapping_add(0_i64)), (l.a2.wrapping_add(384_i64)));
            let _ = ((l.v81.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v81.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v81.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v62.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v62.wrapping_add(1_i64)), 18_i64);
            let _ = ((l.v62.wrapping_add(2_i64)), 0_i64);
            l.v63 = 18_i64;
            let _ = (0_i64, 0_i64);
            let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
            return Some(70);
        }
        70 => {
            let _ = sub_cd782b(&[]);
            let _ = ((l.a2.wrapping_add(381_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(5_i64)), (l.a2.wrapping_add(272_i64)));
            let _ = ((l.src.wrapping_add(3_i64)), (l.a2.wrapping_add(256_i64)));
            let _ = ((l.a2.wrapping_add(380_i64)), 0_i64);
            l.v35 = ((l.a2.wrapping_add(280_i64)) as i128);
            l.v36 = ((l.a2.wrapping_add(296_i64)) as i128);
            let _ = ((l.src.wrapping_add(2_i64)), (l.a2.wrapping_add(312_i64)));
            let _ = (l.src, (l.v36 as i64));
            l.v37 = ((l.a2.wrapping_add(320_i64)) as i128);
            let _ = qmemcpy(&[(l.a2.wrapping_add(408_i64)), l.src, 48_i64]);
            let _ = ((l.a2.wrapping_add(456_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(464_i64)), (l.v35 as i64));
            let _ = ((l.a2.wrapping_add(480_i64)), (l.v37 as i64));
            let _ = ((l.a2.wrapping_add(2560_i64)), 0_i64);
            return Some(71);
        }
        71 => {
            let _ = sub_cd7873(&[0_i64, (0_i64.wrapping_add(408_i64)), 0_i64]);
            l.v38 = (l.v62.wrapping_add(0_i64));
            return Some(if ((l.v62.wrapping_add(0_i64)) == -2_i64) { 72 } else { 75 });
        }
        72 => {
            l.v30 = (5_i64 as i8);
            return Some(73);
        }
        73 => {
            let _ = (l.v8, (l.v30 as i64));
            let _ = (l.v55, 3_i64);
            let _ = (l.v61, -1_i64);
            l.result = (3_i64 as i8);
            return Some(102);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v74 = l.v63;
            l.v73 = ((l.v62.wrapping_add(1_i64)) as i128);
            let _ = sub_cde4a7(&[(0_i64.wrapping_add(408_i64))]);
            return Some(if (l.v38 == -1_i64) { 76 } else { 77 });
        }
        76 => {
            l.v59 = l.v74;
            l.v58 = ((l.v73 as i64) as i128);
            l.v33 = 0_i64;
            return Some(78);
        }
        77 => {
            let _ = ((l.v62.wrapping_add(0_i64)), l.v38);
            let _ = ((l.v62.wrapping_add(1_i64)), (l.v73 as i64));
            l.v63 = l.v74;
            let _ = sub_cd53f9(&[0_i64, 0_i64]);
            let _ = sub_cd545e(&[0_i64]);
            l.v33 = 1_i64;
            return Some(78);
        }
        78 => {
            let _ = sub_3f795d(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(384_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(392_i64))]); 0_i64 })]);
            return Some(40);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xcd6bab | source=crates/kr-services/src/items.rs:40 | blocks=80..104
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_cd6bab_part2(l: &mut LocalsCD6BAB, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_176ed0d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a343d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a5e770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd53f9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd77e6 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7a40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7a4d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7a9d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb5d38 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = ((l.a2.wrapping_add(378_i64)), 0_i64);
            l.v32 = (l.a2.wrapping_add(344_i64));
            return Some(81);
        }
        81 => {
            let _ = ((l.v62.wrapping_add(0_i64)), l.v31);
            let _ = ((l.v62.wrapping_add(1_i64)), l.v32);
            l.v63 = (l.v32.wrapping_add(2_i64));
            let _ = sub_cd53f9(&[0_i64, 0_i64]);
            let _ = sub_cd545e(&[0_i64]);
            l.v33 = 1_i64;
            return Some(40);
        }
        82 => {
            return Some(83);
        }
        83 => {
            let _ = ((l.a2.wrapping_add(2577_i64)), 0_i64);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((l.a2.wrapping_add(24_i64)), l.a2);
            l.v15 = (l.a2.wrapping_add(16_i64));
            let _ = ((l.a2.wrapping_add(40_i64)), l.v15);
            let _ = sub_cd77e6(&[(0_i64.wrapping_add(48_i64)), 0_i64]);
            let _ = ((l.a2.wrapping_add(72_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(80_i64)), 8_i64);
            let _ = ((l.a2.wrapping_add(88_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(2577_i64)), 1_i64);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            l.v17 = (l.a2.wrapping_add(32_i64));
            l.v18 = (24_i64.wrapping_mul((l.a2.wrapping_add(40_i64))));
            l.i = 0_i64;
            return Some(84);
        }
        84 => {
            return Some(if (l.v18 != l.i) { 85 } else { 91 });
        }
        85 => {
            return Some(if (sub_eb5d38(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v17.wrapping_add((l.i.wrapping_add(8_i64))))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v17.wrapping_add((l.i.wrapping_add(16_i64))))]); 0_i64 })]) == 0_i64) { 87 } else { 90 });
        }
        86 => {
            l.i = (l.i as i64).wrapping_add(24_i64);
            return Some(84);
        }
        87 => {
            let _ = sub_a5e770(&[0_i64]);
            l.v20 = sub_a343d0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v17.wrapping_add((l.i.wrapping_add(8_i64))))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v17.wrapping_add((l.i.wrapping_add(16_i64))))]); 0_i64 })]);
            let _ = ((l.src.wrapping_add(0_i64)), l.v20);
            let _ = sub_cd7a40(&[0_i64]);
            return Some(if (l.v20 == 0_i64) { 88 } else { 89 });
        }
        88 => {
            let _ = sub_30da80(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v17.wrapping_add((l.i.wrapping_add(8_i64))))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v17.wrapping_add((l.i.wrapping_add(16_i64))))]); 0_i64 })]);
            let _ = sub_cd7a4d(&[(0_i64.wrapping_add(72_i64)), 0_i64]);
            return Some(89);
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(84);
        }
        91 => {
            return Some(if ((l.a2.wrapping_add(88_i64)) != 0_i64) { 92 } else { 94 });
        }
        92 => {
            let _ = ((l.a2.wrapping_add(2577_i64)), 0_i64);
            l.v7 = (l.a2.wrapping_add(96_i64));
            let _ = ((l.a2.wrapping_add(96_i64)), (l.a2.wrapping_add(72_i64)));
            let _ = ((l.a2.wrapping_add(112_i64)), (l.a2.wrapping_add(88_i64)));
            l.v6 = (l.a2.wrapping_add(2568_i64));
            let _ = ((l.a2.wrapping_add(2568_i64)), 0_i64);
            l.v3 = l.a3;
            return Some(20);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(95);
        }
        95 => {
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            l.v50 = (l.a2.wrapping_add(32_i64));
            l.j = (24_i64.wrapping_mul((l.a2.wrapping_add(40_i64))));
            return Some(96);
        }
        96 => {
            return Some(if (l.j != 0_i64) { 97 } else { 99 });
        }
        97 => {
            let _ = sub_a5e770(&[0_i64]);
            l.v52 = sub_a343d0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v50.wrapping_add(8_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v50.wrapping_add(16_i64))]); 0_i64 })]);
            let _ = sub_cd7a9d(&[(0_i64.wrapping_add(48_i64)), 0_i64]);
            l.v50 = (l.v50 as i64).wrapping_add(24_i64);
            return Some(96);
        }
        98 => {
            l.j = (l.j as i64).wrapping_sub(24_i64);
            return Some(96);
        }
        99 => {
            l.v76 = (l.a2.wrapping_add(64_i64));
            l.v75 = ((l.a2.wrapping_add(48_i64)) as i128);
            return Some(if ((l.a2.wrapping_add(2577_i64)) != 0_i64) { 100 } else { 101 });
        }
        100 => {
            let _ = sub_176ed0d(&[(0_i64.wrapping_add(72_i64))]);
            return Some(101);
        }
        101 => {
            let _ = ((l.a2.wrapping_add(2577_i64)), 0_i64);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = sub_176ed0d(&[(0_i64.wrapping_add(24_i64))]);
            l.v53 = l.v61;
            let _ = ((l.v61.wrapping_add(2_i64)), l.v76);
            let _ = (l.v53, (l.v75 as i64));
            l.result = (1_i64 as i8);
            return Some(102);
        }
        102 => {
            let _ = ((l.a2.wrapping_add(2576_i64)), (l.result as i64));
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        103 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xcd6bab | size=3117B | source=crates/kr-services/src/items.rs:40
// attributed_module=kr_services::items | attr_crate=kr-services | attr_source=crates/kr-services/src/items.rs:40 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_cd6bab(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    let mut l = LocalsCD6BAB {
        a1,
        a2,
        a3,
        i: 0_i64,
        j: 0_i64,
        result: 0_i8,
        src: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v20: 0_i64,
        v21: 0_i128,
        v22: 0_i128,
        v23: 0_i128,
        v24: 0_i8,
        v25: 0_i128,
        v26: 0_i128,
        v27: 0_i128,
        v28: 0_i128,
        v29: 0_i128,
        v3: 0_i64,
        v30: 0_i8,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i8,
        v35: 0_i128,
        v36: 0_i128,
        v37: 0_i128,
        v38: 0_i64,
        v39: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_u64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i32,
        v50: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v57: 0_i64,
        v58: 0_i128,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v65: 0_i128,
        v66: 0_i64,
        v67: 0_i128,
        v68: 0_i64,
        v69: 0_i128,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_u128,
        v72: 0_i64,
        v73: 0_i128,
        v74: 0_i64,
        v75: 0_i128,
        v76: 0_i64,
        v77: 0_i128,
        v78: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v9: 0_i64,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_cd6bab_part0(&mut l, _pc),
            1 => sub_cd6bab_part1(&mut l, _pc),
            2 => sub_cd6bab_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xcda4dc | source=crates/kr-services/src/items.rs:40 | blocks=90 | chunks=3
#[allow(dead_code)]
struct LocalsCDA4DC {
    a1: i64,
    a2: i64,
    v10: i64,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i8,
    v15: i128,
    v16: i128,
    v17: i64,
    v18: i128,
    v19: i8,
    v20: i128,
    v21: i128,
    v22: i8,
    v23: i128,
    v24: i128,
    v26: i128,
    v27: i64,
    v28: i64,
    v29: i128,
    v30: i64,
    v31: i128,
    v32: i64,
    v33: i128,
    v34: i64,
    v35: i128,
    v36: i64,
    v37: i128,
    v38: i128,
    v39: i128,
    v4: i64,
    v40: i128,
    v41: i128,
    v42: i64,
    v43: i64,
    v44: i128,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v6: i64,
    v7: i64,
    v8: i64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/3 | addr=0xcda4dc | source=crates/kr-services/src/items.rs:40 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_cda4dc_part0(l: &mut LocalsCDA4DC, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a343d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a38480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a5e770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4f030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd53f9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd549c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd5665 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd782b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cda238 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cda275 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cdaf3e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cdaf86 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cde4a7 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb4206 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb5d38 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb5dea = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb9803 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = (((l.v40 as i64).wrapping_add(1_i64)), 0_i64);
            return Some(match (l.a1.wrapping_add(48_i64)) {
                0_i64 => 2, /* unrecovered variant at 0xcda4dc */
                1_i64 => 65, /* unrecovered variant at 0xcda4dc */
                2_i64 => 66, /* unrecovered variant at 0xcda4dc */
                3_i64 => 68, /* unrecovered variant at 0xcda4dc */
                4_i64 => 70, /* unrecovered variant at 0xcda4dc */
                _ => 89, /* unrecovered default arm at 0xcda4dc */
            });
        }
        1 => {
            return Some(2);
        }
        2 => {
            let _ = ((l.a1.wrapping_add(3_i64)), l.a1);
            l.v4 = (l.a1.wrapping_add(2_i64));
            let _ = ((l.a1.wrapping_add(5_i64)), l.v4);
            return Some(if (sub_eb5d38(&[(0_i64.wrapping_add(4_i64)), 0_i64]) != 0_i64) { 3 } else { 5 });
        }
        3 => {
            return Some(63);
        }
        4 => {
            return Some(5);
        }
        5 => {
            let _ = sub_a5e770(&[0_i64]);
            return Some(if (sub_a343d0(&[(0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(5_i64))]) != 0_i64) { 6 } else { 8 });
        }
        6 => {
            return Some(63);
        }
        7 => {
            return Some(8);
        }
        8 => {
            let _ = sub_cdaf3e(&[]);
            l.v13 = sub_eb5dea(&[(0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(5_i64))]);
            return Some(if (l.v13 == 0_i64) { 9 } else { 58 });
        }
        9 => {
            let _ = sub_cdaf3e(&[]);
            let _ = sub_30da80(&[0_i64, (0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(5_i64))]);
            let _ = ((l.a1.wrapping_add(349_i64)), 0_i64);
            let _ = qmemcpy(&[(l.a1.wrapping_add(346_i64)), l.v52, 24_i64]);
            let _ = sub_30da80(&[0_i64, (0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(5_i64))]);
            l.v6 = (l.a1.wrapping_add(7_i64));
            let _ = qmemcpy(&[(l.a1.wrapping_add(7_i64)), l.v52, 2704_i64]);
            let _ = ((l.a1.wrapping_add(2760_i64)), 0_i64);
            return Some(10);
        }
        10 => {
            let _ = ((l.a1.wrapping_add(12_i64)), (l.v6.wrapping_add(2_i64)));
            let _ = ((l.a1.wrapping_add(5_i64)), l.v6);
            let _ = ((l.v49.wrapping_add(0_i64)), (l.a1.wrapping_add(10_i64)));
            let _ = ((l.v49.wrapping_add(1_i64)), 0_i64);
            let _ = sub_cd549c(&[0_i64, 0_i64, 0_i64]);
            let _ = qmemcpy(&[(l.a1.wrapping_add(13_i64)), l.v46, 24_i64]);
            l.v8 = (l.a1.wrapping_add(14_i64));
            l.v9 = (l.a1.wrapping_add(15_i64));
            let _ = ((l.a1.wrapping_add(16_i64)), -1_i64);
            l.v7 = (l.a1.wrapping_add(16_i64));
            let _ = ((l.a1.wrapping_add(19_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(21_i64)), 72340172838076673_i64);
            let _ = ((l.a1.wrapping_add(22_i64)), l.v8);
            let _ = ((l.a1.wrapping_add(23_i64)), l.v9);
            l.v10 = 0_i64;
            let _ = ((l.a1.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(25_i64)), 56_i64);
            let _ = ((l.a1.wrapping_add(568_i64)), 0_i64);
            l.v11 = 56_i64;
            return Some(11);
        }
        11 => {
            let _ = ((l.a1.wrapping_add(570_i64)), 16842752_i64);
            let _ = ((l.a1.wrapping_add(13_i64)), (l.a1.wrapping_add(19_i64)));
            let _ = ((l.a1.wrapping_add(28_i64)), (l.a1.wrapping_add(21_i64)));
            let _ = ((l.a1.wrapping_add(29_i64)), l.v8);
            let _ = ((l.a1.wrapping_add(30_i64)), l.v9);
            let _ = ((l.a1.wrapping_add(31_i64)), l.v7);
            let _ = ((l.a1.wrapping_add(33_i64)), (l.v7.wrapping_add(2_i64)));
            let _ = ((l.a1.wrapping_add(34_i64)), l.v10);
            let _ = ((l.a1.wrapping_add(35_i64)), l.v11);
            l.v14 = (sub_eb9803(&[]) as i8);
            let _ = ((l.a1.wrapping_add(569_i64)), (l.v14 as i64));
            l.v28 = l.v6;
            return Some(if (((l.v14 as i64) != 0_i64) && (0_i64 != 0_i64)) { 12 } else { 24 });
        }
        12 => {
            let _ = sub_cd782b(&[]);
            let _ = ((l.a1.wrapping_add(573_i64)), 0_i64);
            l.v32 = (l.a1.wrapping_add(28_i64));
            l.v31 = ((l.a1.wrapping_add(13_i64)) as i128);
            l.v15 = ((l.a1.wrapping_add(29_i64)) as i128);
            let _ = ((l.a1.wrapping_add(572_i64)), 0_i64);
            l.v30 = (l.a1.wrapping_add(33_i64));
            l.v29 = ((l.a1.wrapping_add(31_i64)) as i128);
            l.v16 = ((l.a1.wrapping_add(17_i64)) as i128);
            let _ = ((l.a1.wrapping_add(76_i64)), ((l.v31 as i64).wrapping_add(1_i64)));
            let _ = ((l.a1.wrapping_add(77_i64)), l.v32);
            let _ = ((l.a1.wrapping_add(36_i64)), (l.v29 as i64));
            let _ = ((l.a1.wrapping_add(74_i64)), l.v30);
            let _ = ((l.a1.wrapping_add(75_i64)), (l.v31 as i64));
            let _ = ((l.a1.wrapping_add(78_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(79_i64)), (l.v15 as i64));
            let _ = ((l.a1.wrapping_add(81_i64)), (l.v16 as i64));
            let _ = ((l.a1.wrapping_add(2728_i64)), 0_i64);
            return Some(13);
        }
        13 => {
            let _ = sub_cdaf86(&[0_i64, (0_i64.wrapping_add(72_i64)), 0_i64]);
            l.v17 = l.v46;
            return Some(if (l.v46 != -1_i64) { 14 } else { 23 });
        }
        14 => {
            l.v38 = ((l.v46.wrapping_add(24_i64)) as i128);
            l.v37 = ((l.v46.wrapping_add(8_i64)) as i128);
            let _ = qmemcpy(&[l.v50, (l.v46.wrapping_add(40_i64)), 0_i64]);
            let _ = sub_cde4a7(&[(0_i64.wrapping_add(72_i64))]);
            return Some(if (l.v17 == 2_i64) { 15 } else { 16 });
        }
        15 => {
            let _ = sub_cd53f9(&[0_i64, 0_i64]);
            let _ = sub_cd545e(&[0_i64]);
            return Some(17);
        }
        16 => {
            let _ = (l.v45, (l.v38 as i64));
            l.v44 = ((l.v37 as i64) as i128);
            let _ = qmemcpy(&[(l.v45.wrapping_add(2_i64)), l.v50, 232_i64]);
            return Some(17);
        }
        17 => {
            l.v43 = l.v17;
            let _ = ((l.a1.wrapping_add(286_i64)), 0_i64);
            return Some(18);
        }
        18 => {
            let _ = ((l.a1.wrapping_add(568_i64)), 1_i64);
            let _ = sub_cda275(&[0_i64]);
            let _ = sub_3f795d(&[(0_i64.wrapping_add(13_i64)), (0_i64.wrapping_add(14_i64))]);
            let _ = sub_3f795d(&[(0_i64.wrapping_add(10_i64)), (0_i64.wrapping_add(11_i64))]);
            let _ = ((l.a1.wrapping_add(2760_i64)), 1_i64);
            l.v26 = ((l.v44 as i64) as i128);
            let _ = sub_cda238(&[0_i64]);
            return Some(if (l.v17 == 2_i64) { 19 } else { 20 });
        }
        19 => {
            let _ = sub_3f795d(&[0_i64, ({ let _ = (0_i64, [((l.v26 as i64).wrapping_add(1_i64))]); 0_i64 })]);
            l.v27 = 0_i64;
            return Some(21);
        }
        20 => {
            let _ = (l.v46, l.v17);
            let _ = ((l.v46.wrapping_add(8_i64)), (l.v26 as i64));
            let _ = qmemcpy(&[(l.v46.wrapping_add(24_i64)), l.v45, 248_i64]);
            let _ = sub_a5e770(&[0_i64]);
            l.v27 = sub_a38480(&[(0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(5_i64)), 0_i64]);
            return Some(21);
        }
        21 => {
            let _ = sub_cdaf3e(&[]);
            let _ = sub_eb4206(&[0_i64, (0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(5_i64)), 0_i64]);
            return Some(63);
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v22 = (3_i64 as i8);
            return Some(55);
        }
        24 => {
            let _ = ((l.a1.wrapping_add(70_i64)), sub_b4f030(&[]));
            let _ = sub_cd5665(&[(0_i64.wrapping_add(24_i64)), (0_i64.wrapping_add(26_i64))]);
            l.v41 = ((l.a1.wrapping_add(29_i64)) as i128);
            let _ = sub_cd7810(&[0_i64, (0_i64.wrapping_add(31_i64))]);
            l.v18 = ((l.a1.wrapping_add(17_i64)) as i128);
            let _ = qmemcpy(&[l.v42, l.v46, 0_i64]);
            let _ = ((l.a1.wrapping_add(38_i64)), (l.v46.wrapping_add(32_i64)));
            let _ = qmemcpy(&[(l.a1.wrapping_add(72_i64)), l.v42, 32_i64]);
            let _ = ((l.a1.wrapping_add(78_i64)), (l.a1.wrapping_add(70_i64)));
            let _ = ((l.a1.wrapping_add(79_i64)), (l.v41 as i64));
            let _ = ((l.a1.wrapping_add(81_i64)), (l.v18 as i64));
            let _ = ((l.a1.wrapping_add(2728_i64)), 0_i64);
            return Some(25);
        }
        25 => {
            let _ = sub_cdaf86(&[0_i64, (0_i64.wrapping_add(72_i64)), 0_i64]);
            return Some(if ((((l.v49.wrapping_add(0_i64)) as u32) as i64) != -1_i64) { 26 } else { 54 });
        }
        26 => {
            let _ = ((l.a1.wrapping_add(285_i64)), 257_i64);
            let _ = qmemcpy(&[(l.a1.wrapping_add(36_i64)), l.v49, 272_i64]);
            let _ = sub_cde4a7(&[(0_i64.wrapping_add(72_i64))]);
            l.v17 = (l.a1.wrapping_add(36_i64));
            return Some(if (l.v17 == 2_i64) { 27 } else { 40 });
        }
        27 => {
            return Some(if (((l.a1.wrapping_add(37_i64)) != 0_i64) || ((l.a1.wrapping_add(569_i64)) != 1_i64)) { 28 } else { 29 });
        }
        28 => {
            let _ = ((l.a1.wrapping_add(285_i64)), 0_i64);
            l.v24 = ((l.a1.wrapping_add(37_i64)) as i128);
            let _ = ((l.v46.wrapping_add(16_i64)), (l.a1.wrapping_add(39_i64)));
            let _ = (l.v46, (l.v24 as i64));
            let _ = sub_cd53f9(&[0_i64, 0_i64]);
            let _ = sub_cd545e(&[0_i64]);
            l.v43 = 2_i64;
            l.v17 = 2_i64;
            return Some(39);
        }
        29 => {
            let _ = ((l.a1.wrapping_add(74_i64)), (l.a1.wrapping_add(40_i64)));
            let _ = ((l.a1.wrapping_add(36_i64)), (l.a1.wrapping_add(19_i64)));
            l.v19 = (0_i64 as i8);
            let _ = (0_i64, 1_i64);
            return Some(if (((l.v19 as i64) == 0_i64) && (0_i64 >= 2_i64)) { 30 } else { 31 });
        }
        30 => {
            let _ = ((l.v48.wrapping_add(0_i64)), (l.a1.wrapping_add(72_i64)));
            let _ = ((l.v48.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v48.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v48.wrapping_add(3_i64)), 0_i64);
            let _ = (l.v46, 0_i64);
            let _ = ((l.v46.wrapping_add(8_i64)), 18_i64);
            let _ = ((l.v46.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v46.wrapping_add(24_i64)), 18_i64);
            let _ = ((l.v46.wrapping_add(32_i64)), 0_i64);
            let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
            return Some(31);
        }
        31 => {
            let _ = sub_cd782b(&[]);
            let _ = ((l.a1.wrapping_add(573_i64)), 0_i64);
            l.v36 = (l.a1.wrapping_add(28_i64));
            l.v35 = ((l.a1.wrapping_add(13_i64)) as i128);
            let _ = ((l.a1.wrapping_add(572_i64)), 0_i64);
            l.v20 = ((l.a1.wrapping_add(29_i64)) as i128);
            l.v34 = (l.a1.wrapping_add(33_i64));
            l.v33 = ((l.a1.wrapping_add(31_i64)) as i128);
            l.v21 = ((l.a1.wrapping_add(17_i64)) as i128);
            let _ = ((l.a1.wrapping_add(79_i64)), ((l.v35 as i64).wrapping_add(1_i64)));
            let _ = ((l.a1.wrapping_add(80_i64)), l.v36);
            let _ = ((l.a1.wrapping_add(75_i64)), (l.v33 as i64));
            let _ = ((l.a1.wrapping_add(77_i64)), l.v34);
            let _ = ((l.a1.wrapping_add(78_i64)), (l.v35 as i64));
            let _ = ((l.a1.wrapping_add(81_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(41_i64)), (l.v20 as i64));
            let _ = ((l.a1.wrapping_add(42_i64)), (l.v21 as i64));
            let _ = ((l.a1.wrapping_add(2752_i64)), 0_i64);
            return Some(32);
        }
        32 => {
            let _ = sub_cdaf86(&[0_i64, (0_i64.wrapping_add(75_i64)), 0_i64]);
            l.v17 = l.v46;
            return Some(if (l.v46 == -1_i64) { 33 } else { 35 });
        }
        33 => {
            l.v22 = (5_i64 as i8);
            return Some(56);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v40 = ((l.v46.wrapping_add(24_i64)) as i128);
            l.v39 = ((l.v46.wrapping_add(8_i64)) as i128);
            let _ = qmemcpy(&[l.v51, (l.v46.wrapping_add(40_i64)), 0_i64]);
            let _ = sub_cde4a7(&[(0_i64.wrapping_add(75_i64))]);
            return Some(if (l.v17 == 2_i64) { 36 } else { 37 });
        }
        36 => {
            let _ = sub_cd53f9(&[0_i64, 0_i64]);
            let _ = sub_cd545e(&[0_i64]);
            return Some(38);
        }
        37 => {
            let _ = (l.v45, (l.v40 as i64));
            l.v44 = ((l.v39 as i64) as i128);
            let _ = qmemcpy(&[(l.v45.wrapping_add(2_i64)), l.v51, 232_i64]);
            return Some(38);
        }
        38 => {
            l.v43 = l.v17;
            let _ = sub_3f795d(&[(0_i64.wrapping_add(72_i64)), (0_i64.wrapping_add(73_i64))]);
            return Some(39);
        }
        39 => {
            return Some(41);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xcda4dc | source=crates/kr-services/src/items.rs:40 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_cda4dc_part1(l: &mut LocalsCDA4DC, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2c1e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2c2a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cda21e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cda375 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5237 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb6075 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = ((l.a1.wrapping_add(285_i64)), 0_i64);
            l.v43 = l.v17;
            l.v23 = ((l.a1.wrapping_add(37_i64)) as i128);
            let _ = qmemcpy(&[l.v45, (l.a1.wrapping_add(39_i64)), 0_i64]);
            l.v44 = ((l.v23 as i64) as i128);
            return Some(41);
        }
        41 => {
            return Some(if ((l.a1.wrapping_add(570_i64)) != 0_i64) { 42 } else { 48 });
        }
        42 => {
            return Some(if ((l.a1.wrapping_add(72_i64)) == 2_i64) { 43 } else { 46 });
        }
        43 => {
            return Some(if (((l.a1.wrapping_add(571_i64)) != 0_i64) && ((l.a1.wrapping_add(37_i64)) != 0_i64)) { 44 } else { 45 });
        }
        44 => {
            let _ = sub_cd545e(&[(0_i64.wrapping_add(37_i64))]);
            return Some(45);
        }
        45 => {
            let _ = ((l.a1.wrapping_add(571_i64)), 0_i64);
            return Some(47);
        }
        46 => {
            let _ = sub_cda375(&[(0_i64.wrapping_add(36_i64))]);
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            let _ = ((l.a1.wrapping_add(570_i64)), 0_i64);
            let _ = sub_cd2c1e(&[(0_i64.wrapping_add(70_i64))]);
            let _ = ((l.a1.wrapping_add(285_i64)), 0_i64);
            return Some(if ((l.a1.wrapping_add(572_i64)) != 0_i64) { 49 } else { 50 });
        }
        49 => {
            let _ = sub_cf5237(&[(0_i64.wrapping_add(31_i64)), (0_i64.wrapping_add(32_i64))]);
            return Some(50);
        }
        50 => {
            let _ = ((l.a1.wrapping_add(572_i64)), 0_i64);
            return Some(if ((l.a1.wrapping_add(573_i64)) != 0_i64) { 51 } else { 52 });
        }
        51 => {
            let _ = sub_cd2c2a(&[(0_i64.wrapping_add(26_i64))]);
            return Some(52);
        }
        52 => {
            let _ = ((l.a1.wrapping_add(573_i64)), 0_i64);
            return Some(18);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v22 = (4_i64 as i8);
            return Some(55);
        }
        55 => {
            return Some(56);
        }
        56 => {
            let _ = ((l.a1.wrapping_add(568_i64)), (l.v22 as i64));
            let _ = ((l.a1.wrapping_add(2760_i64)), 3_i64);
            let _ = ((l.a1.wrapping_add(48_i64)), 4_i64);
            l._ret = 1_i64;
            return None;
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v12 = l.v13;
            let _ = ((l.a1.wrapping_add(7_i64)), l.v13);
            return Some(59);
        }
        59 => {
            return Some(if (sub_eb6075(&[0_i64, l.a2]) == 2_i64) { 60 } else { 62 });
        }
        60 => {
            let _ = ((l.a1.wrapping_add(48_i64)), 3_i64);
            l._ret = 1_i64;
            return None;
        }
        61 => {
            return Some(62);
        }
        62 => {
            let _ = sub_cda21e(&[(0_i64.wrapping_add(7_i64))]);
            return Some(63);
        }
        63 => {
            let _ = sub_3f795d(&[(0_i64.wrapping_add(3_i64)), (0_i64.wrapping_add(4_i64))]);
            let _ = ((l.a1.wrapping_add(48_i64)), 1_i64);
            l._ret = 0_i64;
            return None;
        }
        64 => {
            return Some(65);
        }
        65 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(66);
        }
        66 => {
            return Some(67);
        }
        67 => {
            let _ = BUG(&[]);
            return Some(68);
        }
        68 => {
            l.v12 = (l.a1.wrapping_add(7_i64));
            return Some(59);
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.v6 = (l.a1.wrapping_add(7_i64));
            return Some(if ((l.a1.wrapping_add(2760_i64)) != 0_i64) { 71 } else { 87 });
        }
        71 => {
            return Some(if ((l.a1.wrapping_add(2760_i64)) == 3_i64) { 72 } else { 86 });
        }
        72 => {
            l.v7 = (l.a1.wrapping_add(16_i64));
            return Some(match (l.a1.wrapping_add(568_i64)) {
                0_i64 => 74, /* unrecovered variant at 0xcda4dc */
                1_i64 => 76, /* unrecovered variant at 0xcda4dc */
                2_i64 => 77, /* unrecovered variant at 0xcda4dc */
                3_i64 => 79, /* unrecovered variant at 0xcda4dc */
                4_i64 => 81, /* unrecovered variant at 0xcda4dc */
                5_i64 => 83, /* unrecovered variant at 0xcda4dc */
                _ => 85, /* unrecovered default arm at 0xcda4dc */
            });
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v8 = (l.a1.wrapping_add(22_i64));
            l.v9 = (l.a1.wrapping_add(23_i64));
            l.v10 = (l.a1.wrapping_add(24_i64));
            l.v11 = (l.a1.wrapping_add(25_i64));
            return Some(11);
        }
        75 => {
            return Some(76);
        }
        76 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(77);
        }
        77 => {
            return Some(67);
        }
        78 => {
            return Some(79);
        }
        79 => {
            l.v28 = (l.a1.wrapping_add(7_i64));
            return Some(13);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xcda4dc | source=crates/kr-services/src/items.rs:40 | blocks=80..90
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_cda4dc_part2(l: &mut LocalsCDA4DC, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            l.v28 = (l.a1.wrapping_add(7_i64));
            return Some(25);
        }
        82 => {
            return Some(83);
        }
        83 => {
            l.v28 = (l.a1.wrapping_add(7_i64));
            return Some(32);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(86);
        }
        86 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(87);
        }
        87 => {
            return Some(10);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xcda4dc | size=2644B | source=crates/kr-services/src/items.rs:40
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_cda4dc(mut a1: i64, mut a2: i64) -> i64 {
    let mut l = LocalsCDA4DC {
        a1,
        a2,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i8,
        v15: 0_i128,
        v16: 0_i128,
        v17: 0_i64,
        v18: 0_i128,
        v19: 0_i8,
        v20: 0_i128,
        v21: 0_i128,
        v22: 0_i8,
        v23: 0_i128,
        v24: 0_i128,
        v26: 0_i128,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i128,
        v30: 0_i64,
        v31: 0_i128,
        v32: 0_i64,
        v33: 0_i128,
        v34: 0_i64,
        v35: 0_i128,
        v36: 0_i64,
        v37: 0_i128,
        v38: 0_i128,
        v39: 0_i128,
        v4: 0_i64,
        v40: 0_i128,
        v41: 0_i128,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i128,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v6: 0_i64,
        v7: 0_i64,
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
            0 => sub_cda4dc_part0(&mut l, _pc),
            1 => sub_cda4dc_part1(&mut l, _pc),
            2 => sub_cda4dc_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xeb5327 | source=crates/kr-services/src/items.rs:40 | blocks=90 | chunks=3
#[allow(dead_code)]
struct LocalsEB5327 {
    a1: i64,
    a2: i64,
    v10: i64,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i8,
    v15: i128,
    v16: i128,
    v17: i64,
    v18: i128,
    v19: i8,
    v20: i128,
    v21: i128,
    v22: i8,
    v23: i128,
    v24: i128,
    v26: i128,
    v27: i64,
    v28: i64,
    v29: i128,
    v30: i64,
    v31: i128,
    v32: i64,
    v33: i128,
    v34: i64,
    v35: i128,
    v36: i64,
    v37: i128,
    v38: i128,
    v39: i128,
    v4: i64,
    v40: i128,
    v41: i128,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i128,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v6: i64,
    v7: i64,
    v8: i64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/3 | addr=0xeb5327 | source=crates/kr-services/src/items.rs:40 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_eb5327_part0(l: &mut LocalsEB5327, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a343d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a38480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a5e770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4f030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd5665 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab7e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eacd58 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb41b3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb4206 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb4526 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb5d38 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb5da2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb5dea = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb60fa = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb6142 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb9803 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ec4197 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = (((l.v40 as i64).wrapping_add(1_i64)), 0_i64);
            return Some(match (l.a1.wrapping_add(48_i64)) {
                0_i64 => 2, /* unrecovered variant at 0xeb5327 */
                1_i64 => 65, /* unrecovered variant at 0xeb5327 */
                2_i64 => 66, /* unrecovered variant at 0xeb5327 */
                3_i64 => 68, /* unrecovered variant at 0xeb5327 */
                4_i64 => 70, /* unrecovered variant at 0xeb5327 */
                _ => 89, /* unrecovered default arm at 0xeb5327 */
            });
        }
        1 => {
            return Some(2);
        }
        2 => {
            let _ = ((l.a1.wrapping_add(3_i64)), l.a1);
            l.v4 = (l.a1.wrapping_add(2_i64));
            let _ = ((l.a1.wrapping_add(5_i64)), l.v4);
            return Some(if (sub_eb5d38(&[(0_i64.wrapping_add(4_i64)), 0_i64]) != 0_i64) { 3 } else { 5 });
        }
        3 => {
            return Some(63);
        }
        4 => {
            return Some(5);
        }
        5 => {
            let _ = sub_a5e770(&[0_i64]);
            return Some(if (sub_a343d0(&[(0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(5_i64))]) != 0_i64) { 6 } else { 8 });
        }
        6 => {
            return Some(63);
        }
        7 => {
            return Some(8);
        }
        8 => {
            let _ = sub_eb5da2(&[]);
            l.v13 = sub_eb5dea(&[(0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(5_i64))]);
            return Some(if (l.v13 == 0_i64) { 9 } else { 58 });
        }
        9 => {
            let _ = sub_eb5da2(&[]);
            let _ = sub_30da80(&[0_i64, (0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(5_i64))]);
            let _ = ((l.a1.wrapping_add(349_i64)), 0_i64);
            let _ = qmemcpy(&[(l.a1.wrapping_add(346_i64)), l.v52, 24_i64]);
            let _ = sub_30da80(&[0_i64, (0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(5_i64))]);
            l.v6 = (l.a1.wrapping_add(7_i64));
            let _ = qmemcpy(&[(l.a1.wrapping_add(7_i64)), l.v52, 2704_i64]);
            let _ = ((l.a1.wrapping_add(2760_i64)), 0_i64);
            return Some(10);
        }
        10 => {
            let _ = ((l.a1.wrapping_add(12_i64)), (l.v6.wrapping_add(2_i64)));
            l.v28 = l.v6;
            let _ = ((l.a1.wrapping_add(5_i64)), l.v6);
            let _ = ((l.v49.wrapping_add(0_i64)), (l.a1.wrapping_add(10_i64)));
            let _ = ((l.v49.wrapping_add(1_i64)), 0_i64);
            let _ = sub_eacd58(&[0_i64, 0_i64]);
            let _ = qmemcpy(&[(l.a1.wrapping_add(13_i64)), l.v43, 24_i64]);
            l.v8 = (l.a1.wrapping_add(14_i64));
            l.v9 = (l.a1.wrapping_add(15_i64));
            let _ = ((l.a1.wrapping_add(16_i64)), -1_i64);
            l.v7 = (l.a1.wrapping_add(16_i64));
            let _ = ((l.a1.wrapping_add(19_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(21_i64)), 72340172838076673_i64);
            let _ = ((l.a1.wrapping_add(22_i64)), l.v8);
            let _ = ((l.a1.wrapping_add(23_i64)), l.v9);
            l.v10 = 0_i64;
            let _ = ((l.a1.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(25_i64)), 56_i64);
            let _ = ((l.a1.wrapping_add(568_i64)), 0_i64);
            l.v11 = 56_i64;
            return Some(11);
        }
        11 => {
            let _ = ((l.a1.wrapping_add(570_i64)), 16842752_i64);
            let _ = ((l.a1.wrapping_add(13_i64)), (l.a1.wrapping_add(19_i64)));
            let _ = ((l.a1.wrapping_add(28_i64)), (l.a1.wrapping_add(21_i64)));
            let _ = ((l.a1.wrapping_add(29_i64)), l.v8);
            let _ = ((l.a1.wrapping_add(30_i64)), l.v9);
            let _ = ((l.a1.wrapping_add(31_i64)), l.v7);
            let _ = ((l.a1.wrapping_add(33_i64)), (l.v7.wrapping_add(2_i64)));
            let _ = ((l.a1.wrapping_add(34_i64)), l.v10);
            let _ = ((l.a1.wrapping_add(35_i64)), l.v11);
            l.v14 = (sub_eb9803(&[]) as i8);
            let _ = ((l.a1.wrapping_add(569_i64)), (l.v14 as i64));
            return Some(if (((l.v14 as i64) != 0_i64) && (0_i64 != 0_i64)) { 12 } else { 24 });
        }
        12 => {
            let _ = sub_eb60fa(&[]);
            let _ = ((l.a1.wrapping_add(573_i64)), 0_i64);
            l.v32 = (l.a1.wrapping_add(28_i64));
            l.v31 = ((l.a1.wrapping_add(13_i64)) as i128);
            l.v15 = ((l.a1.wrapping_add(29_i64)) as i128);
            let _ = ((l.a1.wrapping_add(572_i64)), 0_i64);
            l.v30 = (l.a1.wrapping_add(33_i64));
            l.v29 = ((l.a1.wrapping_add(31_i64)) as i128);
            l.v16 = ((l.a1.wrapping_add(17_i64)) as i128);
            let _ = ((l.a1.wrapping_add(76_i64)), ((l.v31 as i64).wrapping_add(1_i64)));
            let _ = ((l.a1.wrapping_add(77_i64)), l.v32);
            let _ = ((l.a1.wrapping_add(36_i64)), (l.v29 as i64));
            let _ = ((l.a1.wrapping_add(74_i64)), l.v30);
            let _ = ((l.a1.wrapping_add(75_i64)), (l.v31 as i64));
            let _ = ((l.a1.wrapping_add(78_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(79_i64)), (l.v15 as i64));
            let _ = ((l.a1.wrapping_add(81_i64)), (l.v16 as i64));
            let _ = ((l.a1.wrapping_add(2728_i64)), 0_i64);
            return Some(13);
        }
        13 => {
            let _ = sub_eb6142(&[0_i64, (0_i64.wrapping_add(72_i64)), 0_i64]);
            l.v17 = l.v43;
            return Some(if (l.v43 != -1_i64) { 14 } else { 23 });
        }
        14 => {
            l.v38 = ((l.v43.wrapping_add(24_i64)) as i128);
            l.v37 = ((l.v43.wrapping_add(8_i64)) as i128);
            let _ = qmemcpy(&[l.v50, (l.v43.wrapping_add(40_i64)), 0_i64]);
            let _ = sub_ec4197(&[(0_i64.wrapping_add(72_i64))]);
            return Some(if (l.v17 == 2_i64) { 15 } else { 16 });
        }
        15 => {
            let _ = sub_eab7e0(&[0_i64, 0_i64]);
            let _ = sub_cd545e(&[0_i64]);
            return Some(17);
        }
        16 => {
            let _ = (l.v47, (l.v38 as i64));
            l.v46 = ((l.v37 as i64) as i128);
            let _ = qmemcpy(&[(l.v47.wrapping_add(2_i64)), l.v50, 232_i64]);
            return Some(17);
        }
        17 => {
            l.v45 = l.v17;
            let _ = ((l.a1.wrapping_add(286_i64)), 0_i64);
            return Some(18);
        }
        18 => {
            l.v26 = ((l.v46 as i64) as i128);
            let _ = ((l.a1.wrapping_add(568_i64)), 1_i64);
            let _ = sub_eb4526(&[0_i64]);
            let _ = sub_3f795d(&[(0_i64.wrapping_add(13_i64)), (0_i64.wrapping_add(14_i64))]);
            let _ = sub_3f795d(&[(0_i64.wrapping_add(10_i64)), (0_i64.wrapping_add(11_i64))]);
            let _ = ((l.a1.wrapping_add(2760_i64)), 1_i64);
            let _ = sub_eb41b3(&[0_i64]);
            return Some(if (l.v17 == 2_i64) { 19 } else { 20 });
        }
        19 => {
            let _ = sub_3f795d(&[0_i64, ({ let _ = (0_i64, [((l.v26 as i64).wrapping_add(1_i64))]); 0_i64 })]);
            l.v27 = 0_i64;
            return Some(21);
        }
        20 => {
            let _ = (l.v43, l.v17);
            let _ = ((l.v43.wrapping_add(8_i64)), (l.v26 as i64));
            let _ = qmemcpy(&[(l.v43.wrapping_add(24_i64)), l.v47, 248_i64]);
            let _ = sub_a5e770(&[0_i64]);
            l.v27 = sub_a38480(&[(0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(5_i64)), 0_i64]);
            return Some(21);
        }
        21 => {
            let _ = sub_eb5da2(&[]);
            let _ = sub_eb4206(&[0_i64, (0_i64.wrapping_add(4_i64)), (0_i64.wrapping_add(5_i64)), 0_i64]);
            return Some(63);
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v22 = (3_i64 as i8);
            return Some(55);
        }
        24 => {
            let _ = ((l.a1.wrapping_add(70_i64)), sub_b4f030(&[]));
            let _ = sub_cd5665(&[(0_i64.wrapping_add(24_i64)), (0_i64.wrapping_add(26_i64))]);
            l.v41 = ((l.a1.wrapping_add(29_i64)) as i128);
            let _ = sub_cd7810(&[0_i64, (0_i64.wrapping_add(31_i64))]);
            l.v18 = ((l.a1.wrapping_add(17_i64)) as i128);
            let _ = qmemcpy(&[l.v42, l.v43, 0_i64]);
            let _ = ((l.a1.wrapping_add(38_i64)), (l.v43.wrapping_add(32_i64)));
            let _ = qmemcpy(&[(l.a1.wrapping_add(72_i64)), l.v42, 32_i64]);
            let _ = ((l.a1.wrapping_add(78_i64)), (l.a1.wrapping_add(70_i64)));
            let _ = ((l.a1.wrapping_add(79_i64)), (l.v41 as i64));
            let _ = ((l.a1.wrapping_add(81_i64)), (l.v18 as i64));
            let _ = ((l.a1.wrapping_add(2728_i64)), 0_i64);
            return Some(25);
        }
        25 => {
            let _ = sub_eb6142(&[0_i64, (0_i64.wrapping_add(72_i64)), 0_i64]);
            return Some(if ((((l.v49.wrapping_add(0_i64)) as u32) as i64) != -1_i64) { 26 } else { 54 });
        }
        26 => {
            let _ = ((l.a1.wrapping_add(285_i64)), 257_i64);
            let _ = qmemcpy(&[(l.a1.wrapping_add(36_i64)), l.v49, 272_i64]);
            let _ = sub_ec4197(&[(0_i64.wrapping_add(72_i64))]);
            l.v17 = (l.a1.wrapping_add(36_i64));
            return Some(if (l.v17 == 2_i64) { 27 } else { 40 });
        }
        27 => {
            return Some(if (((l.a1.wrapping_add(37_i64)) != 0_i64) || ((l.a1.wrapping_add(569_i64)) != 1_i64)) { 28 } else { 29 });
        }
        28 => {
            let _ = ((l.a1.wrapping_add(285_i64)), 0_i64);
            l.v24 = ((l.a1.wrapping_add(37_i64)) as i128);
            let _ = ((l.v43.wrapping_add(16_i64)), (l.a1.wrapping_add(39_i64)));
            let _ = (l.v43, (l.v24 as i64));
            let _ = sub_eab7e0(&[0_i64, 0_i64]);
            let _ = sub_cd545e(&[0_i64]);
            l.v45 = 2_i64;
            l.v17 = 2_i64;
            return Some(39);
        }
        29 => {
            let _ = ((l.a1.wrapping_add(74_i64)), (l.a1.wrapping_add(40_i64)));
            let _ = ((l.a1.wrapping_add(36_i64)), (l.a1.wrapping_add(19_i64)));
            l.v19 = (0_i64 as i8);
            let _ = (0_i64, 1_i64);
            return Some(if (((l.v19 as i64) == 0_i64) && (0_i64 >= 2_i64)) { 30 } else { 31 });
        }
        30 => {
            let _ = ((l.v48.wrapping_add(0_i64)), (l.a1.wrapping_add(72_i64)));
            let _ = ((l.v48.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v48.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v48.wrapping_add(3_i64)), 0_i64);
            let _ = (l.v43, 0_i64);
            let _ = ((l.v43.wrapping_add(8_i64)), 18_i64);
            let _ = ((l.v43.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v43.wrapping_add(24_i64)), 18_i64);
            let _ = ((l.v43.wrapping_add(32_i64)), 0_i64);
            let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
            return Some(31);
        }
        31 => {
            let _ = sub_eb60fa(&[]);
            let _ = ((l.a1.wrapping_add(573_i64)), 0_i64);
            l.v36 = (l.a1.wrapping_add(28_i64));
            l.v35 = ((l.a1.wrapping_add(13_i64)) as i128);
            let _ = ((l.a1.wrapping_add(572_i64)), 0_i64);
            l.v20 = ((l.a1.wrapping_add(29_i64)) as i128);
            l.v34 = (l.a1.wrapping_add(33_i64));
            l.v33 = ((l.a1.wrapping_add(31_i64)) as i128);
            l.v21 = ((l.a1.wrapping_add(17_i64)) as i128);
            let _ = ((l.a1.wrapping_add(79_i64)), ((l.v35 as i64).wrapping_add(1_i64)));
            let _ = ((l.a1.wrapping_add(80_i64)), l.v36);
            let _ = ((l.a1.wrapping_add(75_i64)), (l.v33 as i64));
            let _ = ((l.a1.wrapping_add(77_i64)), l.v34);
            let _ = ((l.a1.wrapping_add(78_i64)), (l.v35 as i64));
            let _ = ((l.a1.wrapping_add(81_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(41_i64)), (l.v20 as i64));
            let _ = ((l.a1.wrapping_add(42_i64)), (l.v21 as i64));
            let _ = ((l.a1.wrapping_add(2752_i64)), 0_i64);
            return Some(32);
        }
        32 => {
            let _ = sub_eb6142(&[0_i64, (0_i64.wrapping_add(75_i64)), 0_i64]);
            l.v17 = l.v43;
            return Some(if (l.v43 == -1_i64) { 33 } else { 35 });
        }
        33 => {
            l.v22 = (5_i64 as i8);
            return Some(56);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v40 = ((l.v43.wrapping_add(24_i64)) as i128);
            l.v39 = ((l.v43.wrapping_add(8_i64)) as i128);
            let _ = qmemcpy(&[l.v51, (l.v43.wrapping_add(40_i64)), 0_i64]);
            let _ = sub_ec4197(&[(0_i64.wrapping_add(75_i64))]);
            return Some(if (l.v17 == 2_i64) { 36 } else { 37 });
        }
        36 => {
            let _ = sub_eab7e0(&[0_i64, 0_i64]);
            let _ = sub_cd545e(&[0_i64]);
            return Some(38);
        }
        37 => {
            let _ = (l.v47, (l.v40 as i64));
            l.v46 = ((l.v39 as i64) as i128);
            let _ = qmemcpy(&[(l.v47.wrapping_add(2_i64)), l.v51, 232_i64]);
            return Some(38);
        }
        38 => {
            l.v45 = l.v17;
            let _ = sub_3f795d(&[(0_i64.wrapping_add(72_i64)), (0_i64.wrapping_add(73_i64))]);
            return Some(39);
        }
        39 => {
            return Some(41);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xeb5327 | source=crates/kr-services/src/items.rs:40 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_eb5327_part1(l: &mut LocalsEB5327, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2c1e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2c2a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9a73 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb41a1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb461b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb6075 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = ((l.a1.wrapping_add(285_i64)), 0_i64);
            l.v45 = l.v17;
            l.v23 = ((l.a1.wrapping_add(39_i64)) as i128);
            l.v46 = ((l.a1.wrapping_add(37_i64)) as i128);
            let _ = (l.v47, (l.v23 as i64));
            let _ = qmemcpy(&[(l.v47.wrapping_add(2_i64)), (l.a1.wrapping_add(41_i64)), 232_i64]);
            return Some(41);
        }
        41 => {
            return Some(if ((l.a1.wrapping_add(570_i64)) != 0_i64) { 42 } else { 48 });
        }
        42 => {
            return Some(if ((l.a1.wrapping_add(72_i64)) == 2_i64) { 43 } else { 46 });
        }
        43 => {
            return Some(if (((l.a1.wrapping_add(571_i64)) != 0_i64) && ((l.a1.wrapping_add(37_i64)) != 0_i64)) { 44 } else { 45 });
        }
        44 => {
            let _ = sub_cd545e(&[(0_i64.wrapping_add(37_i64))]);
            return Some(45);
        }
        45 => {
            let _ = ((l.a1.wrapping_add(571_i64)), 0_i64);
            return Some(47);
        }
        46 => {
            let _ = sub_eb461b(&[(0_i64.wrapping_add(36_i64))]);
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            let _ = ((l.a1.wrapping_add(570_i64)), 0_i64);
            let _ = sub_cd2c1e(&[(0_i64.wrapping_add(70_i64))]);
            let _ = ((l.a1.wrapping_add(285_i64)), 0_i64);
            return Some(if ((l.a1.wrapping_add(572_i64)) != 0_i64) { 49 } else { 50 });
        }
        49 => {
            let _ = sub_ea9a73(&[(0_i64.wrapping_add(31_i64))]);
            return Some(50);
        }
        50 => {
            let _ = ((l.a1.wrapping_add(572_i64)), 0_i64);
            return Some(if ((l.a1.wrapping_add(573_i64)) != 0_i64) { 51 } else { 52 });
        }
        51 => {
            let _ = sub_cd2c2a(&[(0_i64.wrapping_add(26_i64))]);
            return Some(52);
        }
        52 => {
            let _ = ((l.a1.wrapping_add(573_i64)), 0_i64);
            return Some(18);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v22 = (4_i64 as i8);
            return Some(55);
        }
        55 => {
            return Some(56);
        }
        56 => {
            let _ = ((l.a1.wrapping_add(568_i64)), (l.v22 as i64));
            let _ = ((l.a1.wrapping_add(2760_i64)), 3_i64);
            let _ = ((l.a1.wrapping_add(48_i64)), 4_i64);
            l._ret = 1_i64;
            return None;
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v12 = l.v13;
            let _ = ((l.a1.wrapping_add(7_i64)), l.v13);
            return Some(59);
        }
        59 => {
            return Some(if (sub_eb6075(&[0_i64, l.a2]) == 2_i64) { 60 } else { 62 });
        }
        60 => {
            let _ = ((l.a1.wrapping_add(48_i64)), 3_i64);
            l._ret = 1_i64;
            return None;
        }
        61 => {
            return Some(62);
        }
        62 => {
            let _ = sub_eb41a1(&[(0_i64.wrapping_add(7_i64))]);
            return Some(63);
        }
        63 => {
            let _ = sub_3f795d(&[(0_i64.wrapping_add(3_i64)), (0_i64.wrapping_add(4_i64))]);
            let _ = ((l.a1.wrapping_add(48_i64)), 1_i64);
            l._ret = 0_i64;
            return None;
        }
        64 => {
            return Some(65);
        }
        65 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(66);
        }
        66 => {
            return Some(67);
        }
        67 => {
            let _ = BUG(&[]);
            return Some(68);
        }
        68 => {
            l.v12 = (l.a1.wrapping_add(7_i64));
            return Some(59);
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.v6 = (l.a1.wrapping_add(7_i64));
            return Some(if ((l.a1.wrapping_add(2760_i64)) != 0_i64) { 71 } else { 87 });
        }
        71 => {
            return Some(if ((l.a1.wrapping_add(2760_i64)) == 3_i64) { 72 } else { 86 });
        }
        72 => {
            l.v7 = (l.a1.wrapping_add(16_i64));
            l.v28 = (l.a1.wrapping_add(7_i64));
            return Some(match (l.a1.wrapping_add(568_i64)) {
                0_i64 => 74, /* unrecovered variant at 0xeb5327 */
                1_i64 => 76, /* unrecovered variant at 0xeb5327 */
                2_i64 => 77, /* unrecovered variant at 0xeb5327 */
                3_i64 => 79, /* unrecovered variant at 0xeb5327 */
                4_i64 => 81, /* unrecovered variant at 0xeb5327 */
                5_i64 => 83, /* unrecovered variant at 0xeb5327 */
                _ => 85, /* unrecovered default arm at 0xeb5327 */
            });
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v8 = (l.a1.wrapping_add(22_i64));
            l.v9 = (l.a1.wrapping_add(23_i64));
            l.v10 = (l.a1.wrapping_add(24_i64));
            l.v11 = (l.a1.wrapping_add(25_i64));
            return Some(11);
        }
        75 => {
            return Some(76);
        }
        76 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(77);
        }
        77 => {
            return Some(67);
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(13);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xeb5327 | source=crates/kr-services/src/items.rs:40 | blocks=80..90
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_eb5327_part2(l: &mut LocalsEB5327, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(25);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(32);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(86);
        }
        86 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(87);
        }
        87 => {
            return Some(10);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xeb5327 | size=2577B | source=crates/kr-services/src/items.rs:40
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_eb5327(mut a1: i64, mut a2: i64) -> i64 {
    let mut l = LocalsEB5327 {
        a1,
        a2,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i8,
        v15: 0_i128,
        v16: 0_i128,
        v17: 0_i64,
        v18: 0_i128,
        v19: 0_i8,
        v20: 0_i128,
        v21: 0_i128,
        v22: 0_i8,
        v23: 0_i128,
        v24: 0_i128,
        v26: 0_i128,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i128,
        v30: 0_i64,
        v31: 0_i128,
        v32: 0_i64,
        v33: 0_i128,
        v34: 0_i64,
        v35: 0_i128,
        v36: 0_i64,
        v37: 0_i128,
        v38: 0_i128,
        v39: 0_i128,
        v4: 0_i64,
        v40: 0_i128,
        v41: 0_i128,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i128,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v6: 0_i64,
        v7: 0_i64,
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
            0 => sub_eb5327_part0(&mut l, _pc),
            1 => sub_eb5327_part1(&mut l, _pc),
            2 => sub_eb5327_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0xeaa148 | size=1240B | source=crates/kr-services/src/items.rs:85
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_eaa148(mut a1: i64) -> i8 {
    let mut result: i8 = 0_i8;
    let mut v10: i64 = 0_i64;
    let mut v11: i8 = 0_i8;
    let mut v13: i128 = 0_i128;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v20: i128 = 0_i128;
    let mut v21: i64 = 0_i64;
    let mut v22: i128 = 0_i128;
    let mut v23: i64 = 0_i64;
    let mut v25: i128 = 0_i128;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i128 = 0_i128;
    let mut v29: i128 = 0_i128;
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v32: i128 = 0_i128;
    let mut v33: i64 = 0_i64;
    let mut v35: i128 = 0_i128;
    let mut v36: i32 = 0_i32;
    let mut v37: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i128 = 0_i128;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4f030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4fda0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2c1e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2e37 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d15f72 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea95ad = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea95bb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9a53 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9a89 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaa620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaa6d3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab7e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab86d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaca77 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ec4197 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // __m256i v19;
                // __m256i v24;
                // __m256i v31;
                // __m256i v34;
                _pc = if ((a1.wrapping_add(4392_i64)) != 0_i64) { 1 } else { 4 };
            }
            1 => {
                _pc = if ((a1.wrapping_add(4392_i64)) != 3_i64) { 2 } else { 3 };
            }
            2 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 3;
            }
            3 => {
                _pc = 5;
            }
            4 => {
                let _ = qmemcpy(&[(a1.wrapping_add(2208_i64)), (a1.wrapping_add(16_i64)), 2184_i64]);
                _pc = 5;
            }
            5 => {
                _pc = if ((a1.wrapping_add(4384_i64)) == 0_i64) { 6 } else { 10 };
            }
            6 => {
                v2 = (a1.wrapping_add(4376_i64));
                let _ = ((a1.wrapping_add(4376_i64)), 0_i64);
                _pc = 7;
            }
            7 => {
                let _ = ((a1.wrapping_add(2208_i64)), sub_b4f030(&[]));
                v4 = (a1.wrapping_add(2216_i64));
                let _ = ((a1.wrapping_add(2216_i64)), -1_i64);
                let _ = ((a1.wrapping_add(2240_i64)), 0_i64);
                let _ = ((a1.wrapping_add(2256_i64)), 72340172838076673_i64);
                let _ = ((a1.wrapping_add(2264_i64)), (a1.wrapping_add(2208_i64)));
                let _ = ((a1.wrapping_add(2272_i64)), 0_i64);
                let _ = ((a1.wrapping_add(2280_i64)), 20_i64);
                let _ = ((a1.wrapping_add(2288_i64)), 0_i64);
                let _ = ((a1.wrapping_add(2296_i64)), 19_i64);
                v3 = (a1.wrapping_add(4368_i64));
                let _ = ((a1.wrapping_add(4368_i64)), 0_i64);
                _pc = 8;
            }
            8 => {
                v18 = v2;
                v23 = (a1.wrapping_add(2256_i64));
                v22 = ((a1.wrapping_add(2240_i64)) as i128);
                v5 = (a1.wrapping_add(2280_i64));
                v21 = (v4.wrapping_add(2_i64));
                v20 = (v4 as i128);
                let _ = ((a1.wrapping_add(2304_i64)), (a1.wrapping_add(2288_i64)));
                let _ = ((a1.wrapping_add(2312_i64)), (a1.wrapping_add(2296_i64)));
                v6 = ((v20 as i64) as i128);
                v7 = v21;
                v8 = (v22 as i64);
                let _ = ((a1.wrapping_add(2352_i64)), ((v22 as i64).wrapping_add(1_i64)));
                let _ = ((a1.wrapping_add(2360_i64)), v23);
                let _ = ((a1.wrapping_add(2336_i64)), v7);
                let _ = ((a1.wrapping_add(2344_i64)), v8);
                let _ = ((a1.wrapping_add(2320_i64)), (v6 as i64));
                let _ = ((a1.wrapping_add(2368_i64)), (a1.wrapping_add(2264_i64)));
                let _ = ((a1.wrapping_add(2384_i64)), v5);
                let _ = ((a1.wrapping_add(4360_i64)), 0_i64);
                _pc = 23;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                _pc = if ((a1.wrapping_add(4384_i64)) != 3_i64) { 11 } else { 12 };
            }
            11 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 12;
            }
            12 => {
                v2 = (a1.wrapping_add(4376_i64));
                _pc = if ((a1.wrapping_add(4376_i64)) == 0_i64) { 13 } else { 15 };
            }
            13 => {
                _pc = 7;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                _pc = if ((a1.wrapping_add(4376_i64)) != 3_i64) { 16 } else { 17 };
            }
            16 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 17;
            }
            17 => {
                v3 = (a1.wrapping_add(4368_i64));
                v4 = (a1.wrapping_add(2216_i64));
                _pc = if ((a1.wrapping_add(4368_i64)) == 0_i64) { 18 } else { 20 };
            }
            18 => {
                _pc = 8;
            }
            19 => {
                _pc = 20;
            }
            20 => {
                _pc = if ((a1.wrapping_add(4368_i64)) != 3_i64) { 21 } else { 22 };
            }
            21 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 22;
            }
            22 => {
                v18 = (a1.wrapping_add(4376_i64));
                _pc = 23;
            }
            23 => {
                let _ = sub_eab86d(&[0_i64, (0_i64.wrapping_add(2320_i64))]);
                v9 = v30;
                _pc = if (v30 == -2_i64) { 24 } else { 25 };
            }
            24 => {
                let _ = (v3, 3_i64);
                _pc = 44;
            }
            25 => {
                let _ = (0_i64, 0_i64);
                v29 = ((v32 as i64) as i128);
                let _ = sub_ea9a89(&[(0_i64.wrapping_add(2320_i64))]);
                _pc = if (v9 == -1_i64) { 26 } else { 27 };
            }
            26 => {
                let _ = (0_i64, 0_i64);
                _pc = 31;
            }
            27 => {
                v35 = ((v29 as i64) as i128);
                let _ = (0_i64, 0_i64);
                v33 = v9;
                let _ = sub_b4fda0(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(2304_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(2312_i64))]); 0_i64 })]);
                _pc = if ((v36 as i64) == 1_i64) { 28 } else { 29 };
            }
            28 => {
                let _ = (0_i64, (v37.wrapping_add(0_i64)));
                _pc = 30;
            }
            29 => {
                let _ = sub_eaca77(&[0_i64, 0_i64]);
                _pc = 30;
            }
            30 => {
                let _ = sub_cd2e37(&[0_i64]);
                _pc = 31;
            }
            31 => {
                v10 = (0_i64.wrapping_add(0_i64));
                let _ = (v3, 1_i64);
                _pc = if (v10 != -2_i64) { 32 } else { 43 };
            }
            32 => {
                let _ = sub_ec4197(&[0_i64]);
                _pc = if (v10 == -1_i64) { 33 } else { 34 };
            }
            33 => {
                v26 = (0_i64.wrapping_add(3_i64));
                v25 = ((0_i64.wrapping_add(1_i64)) as i128);
                _pc = 35;
            }
            34 => {
                v30 = v10;
                let _ = (0_i64, (0_i64.wrapping_add(1_i64)));
                let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64)));
                let _ = sub_eab7e0(&[0_i64, 0_i64]);
                let _ = sub_cd545e(&[0_i64]);
                _pc = 35;
            }
            35 => {
                let _ = sub_cd2c1e(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(2208_i64))]); 0_i64 })]);
                v13 = ((v25 as i64) as i128);
                v14 = v26;
                let _ = (v18, 1_i64);
                let _ = sub_ea9a53(&[(0_i64.wrapping_add(2208_i64))]);
                _pc = if (v10 == -1_i64) { 36 } else { 40 };
            }
            36 => {
                v30 = ((v13 as i64).wrapping_add(1_i64));
                let _ = ((0_i64.wrapping_add(0_i64)), ((v13 as i64).wrapping_add(1_i64)));
                let _ = ((0_i64.wrapping_add(1_i64)), (v13 as i64));
                let _ = ((0_i64.wrapping_add(2_i64)), (((v13 as i64).wrapping_add(1_i64)).wrapping_add((88_i64.wrapping_mul(v14)))));
                let _ = sub_eaa620(&[0_i64]);
                v15 = v27;
                let _ = ((a1.wrapping_add(4384_i64)), 1_i64);
                _pc = if (v15 == -1_i64) { 37 } else { 39 };
            }
            37 => {
                v11 = (3_i64 as i8);
                _pc = 45;
            }
            38 => {
                _pc = 39;
            }
            39 => {
                _pc = 41;
            }
            40 => {
                v28 = (8_i64 as i128);
                let _ = sub_3f795d(&[0_i64, ({ let _ = (0_i64, [((v13 as i64).wrapping_add(1_i64))]); 0_i64 })]);
                let _ = ((a1.wrapping_add(4384_i64)), 1_i64);
                v15 = 0_i64;
                _pc = 41;
            }
            41 => {
                let _ = sub_ea95ad(&[(0_i64.wrapping_add(2208_i64))]);
                v16 = (a1.wrapping_add(2200_i64));
                v17 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v17, v15);
                let _ = ((v17.wrapping_add(8_i64)), (v28 as i64));
                v30 = v16;
                let _ = ((0_i64.wrapping_add(0_i64)), v17);
                let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
                let _ = sub_eaa6d3(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(8_i64))]); 0_i64 })]);
                let _ = sub_d15f72(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
                let _ = sub_ea95bb(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(8_i64))]); 0_i64 })]);
                v11 = (1_i64 as i8);
                result = (0_i64 as i8);
                _pc = 46;
            }
            42 => {
                _pc = 43;
            }
            43 => {
                _pc = 44;
            }
            44 => {
                v11 = (3_i64 as i8);
                let _ = ((a1.wrapping_add(4376_i64)), 3_i64);
                let _ = ((a1.wrapping_add(4384_i64)), 3_i64);
                _pc = 45;
            }
            45 => {
                result = (1_i64 as i8);
                _pc = 46;
            }
            46 => {
                let _ = ((a1.wrapping_add(4392_i64)), (v11 as i64));
                return ((result as i64) as i8);
            }
            47 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i8
}

// evidence=ida-playable | addr=0xeb5dea | size=651B | source=crates/kr-services/src/items.rs:135
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_eb5dea(mut a1: i64, mut a2: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v11: u64 = 0_u64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: u64 = 0_u64;
    let mut v16: u32 = 0_u32;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v24: i128 = 0_i128;
    let mut v25: i64 = 0_i64;
    let mut v26: i128 = 0_i128;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: u8 = 0_u8;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15bb8eb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc88a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1629a97 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c3625 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0ebc8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d17e0e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d97abc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb4445 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f12f73 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = sub_d17e0e(&[0_i64, 0_i64]);
    if ((v24 as i64) == 1_i64) {
        let _ = ((v26 as i64), ((v24 as i64).wrapping_add(1_i64)));
        let _ = (BYTE8(&[(v26 as i64)]), v25);
        let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
    }
    v4 = ((v24 as i64).wrapping_add(1_i64));
    v5 = (v25 as u8);
    // field: EntrypointRequest::payload_arg (u64 @ +32)
    if (((((v24 as i64).wrapping_add(1_i64)).wrapping_add(32_i64)) != 0_i64) && ({ let _ = ({ v6 = sub_15bb8eb(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(((v24 as i64).wrapping_add(1_i64)).wrapping_add(40_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(((v24 as i64).wrapping_add(1_i64)).wrapping_add(48_i64))]); 0_i64 }), 0_i64, 0_i64]); (v6 as i64) }); (({ v7 = sub_f12f73(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v4.wrapping_add(8_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v4.wrapping_add(16_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]); (v7 as i64) }) != 0_i64) })) {
        v8 = v7;
        v9 = sub_ea9107(&[0_i64, 0_i64]);
        let _ = (v9, 1_i64);
        let _ = ((v9.wrapping_add(8_i64)), 1_i64);
        let _ = ((v9.wrapping_add(16_i64)), 0_i64);
        // field: EntrypointRequest::payload_arg (u64 @ +32)
        let _ = ((v9.wrapping_add(32_i64)), 0_i64);
        let _ = ((v9.wrapping_add(40_i64)), 0_i64);
        let _ = ((v9.wrapping_add(56_i64)), 0_i64);
        let _ = ((v9.wrapping_add(64_i64)), 0_i64);
        let _ = ((v9.wrapping_add(80_i64)), 0_i64);
        let _ = ((v9.wrapping_add(88_i64)), 0_i64);
        if (_InterlockedIncrement64(&[v9]) <= 0_i64) {
            let _ = BUG(&[]);
        }
        v10 = (v8.wrapping_sub(8_i64));
        if (v10 == (v8.wrapping_sub(24_i64))) {
            let _ = sub_d97abc(&[(0_i64.wrapping_sub(24_i64))]);
        }
        let _ = (((v8.wrapping_sub(16_i64)).wrapping_add((8_i64.wrapping_mul(v10)))), v9);
        let _ = ((v8.wrapping_sub(8_i64)), (v10.wrapping_add(1_i64)));
    } else {
        let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
        v11 = (sub_1629a97(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v4.wrapping_add(40_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v4.wrapping_add(48_i64))]); 0_i64 }), ({ let _ = (0_i64, [((v26 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64]) as u64);
        v28 = (v26 as i64);
        // field: EntrypointRequest::payload_tag (u8 @ +24)
        if ((v4.wrapping_add(24_i64)) == 0_i64) {
            let _ = sub_1c3625(&[(0_i64.wrapping_add(8_i64)), (0_i64.wrapping_add(40_i64))]);
        }
        let _ = ((v24 as i64), v28);
        let _ = (((v24 as i64).wrapping_add(1_i64)), (v4.wrapping_add(8_i64)));
        v12 = sub_d0ebc8(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v4.wrapping_add(8_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v4.wrapping_add(16_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
        v14 = (v4.wrapping_add(8_i64));
        if (v12 == 1_i64) {
            v25 = v27;
            v24 = ((v26 as i64) as i128);
            v15 = (((v11 as i64).wrapping_shr((57_i64 as u32))) as u64);
            v16 = (((v14.wrapping_add(v13)) & 1_i64) as u32);
            v17 = ((v4.wrapping_add(16_i64)) & (v13.wrapping_sub(16_i64)));
            let _ = ((v14.wrapping_add(v13)), (v15 as i64));
            let _ = ((v14.wrapping_add((v17.wrapping_add(16_i64)))), (v15 as i64));
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((v4.wrapping_add(24_i64)), _mm_sub_epi64(&[_mm_loadu_si128(&[(v4.wrapping_add(24_i64))]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[(v16 as i64)]), 0_i64, 2_i64])]));
            v18 = (-48_i64.wrapping_mul(v13));
            let _ = ((v14.wrapping_add((v18.wrapping_sub(32_i64)))), v25);
            let _ = ((v14.wrapping_add((v18.wrapping_sub(48_i64)))), (v24 as i64));
            let _ = ((v14.wrapping_add((v18.wrapping_sub(24_i64)))), 0_i64);
            let _ = ((v14.wrapping_add((v18.wrapping_sub(16_i64)))), 8_i64);
            let _ = ((v14.wrapping_add((v18.wrapping_sub(8_i64)))), 0_i64);
        } else {
            v19 = (-48_i64.wrapping_mul(v13));
            v20 = (v14.wrapping_sub(((48_i64.wrapping_mul(v13)).wrapping_sub(24_i64))));
            v21 = (v14.wrapping_sub(((48_i64.wrapping_mul(v13)).wrapping_sub(16_i64))));
            v22 = (v14.wrapping_sub(((48_i64.wrapping_mul(v13)).wrapping_sub(8_i64))));
            let _ = ((v14.wrapping_add((v19.wrapping_sub(24_i64)))), 0_i64);
            let _ = ((v14.wrapping_add((v19.wrapping_sub(16_i64)))), 8_i64);
            let _ = ((v14.wrapping_add((v19.wrapping_sub(8_i64)))), 0_i64);
            let _ = sub_3f795d(&[0_i64, ({ let _ = (0_i64, [((v26 as i64).wrapping_add(1_i64))]); 0_i64 })]);
            if (v20 != -1_i64) {
                let _ = sub_eb4445(&[0_i64, 0_i64]);
                let _ = sub_eab610(&[0_i64, 0_i64]);
            }
        }
        v9 = 0_i64;
    }
    let _ = sub_15fc88a(&[0_i64, 0_i64]);
    return v9;
    0_i64
}

// evidence=ida-playable | addr=0xeb4206 | size=401B | source=crates/kr-services/src/items.rs:150
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_eb4206(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: bool = false;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v26: u8 = 0_u8;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: u8 = 0_u8;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15bb8eb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc88a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7a40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d17e0e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb21de = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb4397 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb4445 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f12f73 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = sub_d17e0e(&[0_i64, 0_i64]);
    if (v27 == 1_i64) {
        let _ = ((v31.wrapping_add(0_i64)), v28);
        let _ = ((((v31.wrapping_add(1_i64)) as u8) as i64), (v29 as i64));
        let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
    }
    v8 = v28;
    v26 = ((v29 as i64) as u8);
    v9 = sub_15bb8eb(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v28.wrapping_add(40_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v28.wrapping_add(48_i64))]); 0_i64 }), 0_i64, 0_i64]);
    v10 = (v8.wrapping_add(8_i64));
    v11 = sub_f12f73(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v8.wrapping_add(16_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
    if ((v11 == 0_i64) || ({ let _ = ({ v12 = v11; (v12 as i64) }); ({ let _ = ({ v10 = (v10 as i64).wrapping_sub(v11); (v10 as i64) }); ({ let _ = sub_eb21de(&[(0_i64.wrapping_add(8_i64)), ({ let _d = 48_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_div(_d) } }), ({ let _d = 48_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } })]); (({ v13 = (v12.wrapping_sub(48_i64)); (v13 as i64) }) == -1_i64) }) }) })) {
        v15 = -1_i64;
    } else {
        v4 = (v12.wrapping_sub(8_i64));
        v10 = (v12.wrapping_sub(16_i64));
        v14 = (v12.wrapping_sub(40_i64));
        v15 = (v12.wrapping_sub(24_i64));
        let _ = sub_3f795d(&[0_i64, 0_i64]);
    }
    v16 = 0_i64;
    v30 = v15;
    v17 = ((if (v15 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
    if (v15 == -1_i64) {
        v4 = 0_i64;
    }
    v18 = 8_i64;
    if (!((v17 as i64) != 0_i64)) {
        v18 = v10;
    }
    let _ = sub_15fc88a(&[0_i64, 0_i64]);
    v19 = (v18.wrapping_add((8_i64.wrapping_mul(v4))));
    v20 = (8_i64.wrapping_mul(v4));
    while (v20 != v16) {
        v21 = (v18.wrapping_add(v16));
        if (a4 != 0_i64) {
            v22 = a4;
            if (_InterlockedIncrement64(&[a4]) <= 0_i64) {
                let _ = BUG(&[]);
            }
        } else {
            v22 = 0_i64;
        }
        v27 = sub_eb4397(&[0_i64, 0_i64]);
        v28 = v23;
        if (v27 != 0_i64) {
            let _ = sub_cd7a40(&[0_i64]);
        }
        v16 = (v16 as i64).wrapping_add(8_i64);
    }
    v24 = v30;
    if (v30 == -1_i64) {
        v24 = 0_i64;
    }
    let _ = sub_eb4445(&[0_i64, 0_i64]);
    return sub_eab610(&[0_i64, 0_i64]);
    0_i64
}

// evidence=ida-playable | addr=0xf2e800 | size=371B | source=crates/kr-services/src/items.rs:150
// attributed_module=kr_services::items | attr_crate=kr-services | attr_source=crates/kr-services/src/items.rs:150 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f2e800(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) -> i64 {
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
    let mut v23: u8 = 0_u8;
    let mut v24: i32 = 0_i32;
    let mut v25: i64 = 0_i64;
    let mut v26: u8 = 0_u8;
    let mut v27: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15bb8eb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc88a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d17e0e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb21de = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f12f73 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f2dd79 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f2de6d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f2e973 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = sub_d17e0e(&[0_i64, 0_i64]);
    if ((v24 as i64) == 1_i64) {
        let _ = ((v27.wrapping_add(0_i64)), v25);
        let _ = ((((v27.wrapping_add(1_i64)) as u8) as i64), (v26 as i64));
        let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
    }
    v7 = v25;
    v23 = ((v26 as i64) as u8);
    v8 = sub_15bb8eb(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v25.wrapping_add(40_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v25.wrapping_add(48_i64))]); 0_i64 }), 0_i64, 0_i64]);
    v9 = (v7.wrapping_add(8_i64));
    v10 = sub_f12f73(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v7.wrapping_add(16_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
    v11 = -1_i64;
    if (v10 != 0_i64) {
        v12 = v10;
        v9 = (v9 as i64).wrapping_sub(v10);
        v10 = sub_eb21de(&[(0_i64.wrapping_add(8_i64)), ({ let _d = 48_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_div(_d) } }), ({ let _d = 48_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } })]);
        v13 = (v12.wrapping_sub(48_i64));
        if (v13 != -1_i64) {
            v9 = (v12.wrapping_sub(8_i64));
            v14 = (v12.wrapping_sub(16_i64));
            v11 = (v12.wrapping_sub(24_i64));
            let _ = sub_3f795d(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v12.wrapping_sub(40_i64))]); 0_i64 })]);
            v10 = v14;
        }
    }
    v15 = 0_i64;
    if (v11 == -1_i64) {
        v9 = 0_i64;
    }
    v16 = 8_i64;
    if (v11 != -1_i64) {
        v16 = v10;
    }
    let _ = sub_15fc88a(&[0_i64, 0_i64]);
    v17 = (v16.wrapping_add((8_i64.wrapping_mul(v9))));
    v18 = (8_i64.wrapping_mul(v9));
    while (v18 != v15) {
        v19 = (v16.wrapping_add(v15));
        if (a4 != 0_i64) {
            v20 = a4;
            if (_InterlockedIncrement64(&[a4]) <= 0_i64) {
                let _ = BUG(&[]);
            }
        } else {
            v20 = 0_i64;
        }
        if (sub_f2e973(&[0_i64, 0_i64]) != 0_i64) {
            let _ = sub_f2de6d(&[0_i64]);
        }
        v15 = (v15 as i64).wrapping_add(8_i64);
    }
    if (v11 == -1_i64) {
        v11 = 0_i64;
    }
    let _ = sub_f2dd79(&[0_i64, 0_i64]);
    return sub_eab610(&[0_i64, 0_i64]);
    0_i64
}

// evidence=ida-playable | addr=0xcdb99d | size=418B | source=crates/kr-services/src/items.rs:238
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_cdb99d(mut a1: i64, mut a2: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i8 = 0_i8;
    let mut v17: i8 = 0_i8;
    let mut v18: i64 = 0_i64;
    let mut v19: i128 = 0_i128;
    let mut v20: i64 = 0_i64;
    let mut v4: i8 = 0_i8;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v8: i128 = 0_i128;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a50350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a5e690 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd86f3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd8df7 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd8ffa = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cda1c2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cda4dc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cdbb3f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = match (a1.wrapping_add(48_i64)) {
                    0_i64 => 2, /* unrecovered variant at 0xcdb99d */
                    1_i64 => 7, /* unrecovered variant at 0xcdb99d */
                    2_i64 => 8, /* unrecovered variant at 0xcdb99d */
                    3_i64 => 9, /* unrecovered variant at 0xcdb99d */
                    4_i64 => 15, /* unrecovered variant at 0xcdb99d */
                    5_i64 => 31, /* unrecovered variant at 0xcdb99d */
                    _ => 33, /* unrecovered default arm at 0xcdb99d */
                };
            }
            1 => {
                _pc = 2;
            }
            2 => {
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((a1.wrapping_add(24_i64)), a1);
                let _ = ((a1.wrapping_add(40_i64)), (a1.wrapping_add(16_i64)));
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                v4 = (sub_a5e690(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(32_i64))]); 0_i64 })]) as i8);
                let _ = ((a1.wrapping_add(56_i64)), a1);
                let _ = ((a1.wrapping_add(72_i64)), (a1.wrapping_add(16_i64)));
                let _ = ((a1.wrapping_add(104_i64)), 0_i64);
                _pc = if ((v4 as i64) != 0_i64) { 3 } else { 5 };
            }
            3 => {
                _pc = 10;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                _pc = 16;
            }
            6 => {
                _pc = 7;
            }
            7 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 8;
            }
            8 => {
                let _ = BUG(&[]);
                _pc = 9;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                _pc = if ((sub_cda4dc(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(56_i64))]); 0_i64 }), a2]) & 1_i64) != 0_i64) { 11 } else { 13 };
            }
            11 => {
                let _ = ((a1.wrapping_add(48_i64)), 3_i64);
                return 1_i64;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                let _ = sub_cda1c2(&[(0_i64.wrapping_add(56_i64))]);
                _pc = 29;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                _pc = if ((sub_cd8ffa(&[(0_i64.wrapping_add(56_i64)), a2]) & 1_i64) != 0_i64) { 17 } else { 19 };
            }
            17 => {
                let _ = ((a1.wrapping_add(48_i64)), 4_i64);
                return 1_i64;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                v6 = v5;
                let _ = sub_cd8df7(&[(0_i64.wrapping_add(56_i64))]);
                _pc = if (v6 != 0_i64) { 20 } else { 27 };
            }
            20 => {
                let _ = ((a1.wrapping_add(56_i64)), v6);
                let _ = sub_a50350(&[0_i64, (0_i64.wrapping_add(16_i64))]);
                _pc = if ((v8 as i64) != -1_i64) { 21 } else { 26 };
            }
            21 => {
                let _ = ((a1.wrapping_add(80_i64)), v9);
                let _ = ((a1.wrapping_add(64_i64)), (v8 as i64));
                let _ = ((a1.wrapping_add(112_i64)), 0_i64);
                _pc = 22;
            }
            22 => {
                _pc = if (sub_cda4dc(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(64_i64))]); 0_i64 }), a2]) == 1_i64) { 23 } else { 25 };
            }
            23 => {
                let _ = ((a1.wrapping_add(48_i64)), 5_i64);
                return 1_i64;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                let _ = sub_cda1c2(&[(0_i64.wrapping_add(64_i64))]);
                _pc = 26;
            }
            26 => {
                let _ = sub_cd86f3(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(56_i64))]); 0_i64 })]);
                _pc = 28;
            }
            27 => {
                v16 = (0_i64 as i8);
                v17 = (0_i64 as i8);
                v12 = -1_i64;
                let _ = ((v8 as i64), 0_i64);
                v9 = 0_i64;
                v10 = 0_i64;
                v11 = 0_i64;
                v18 = 0_i64;
                v19 = (0_i64 as i128);
                v13 = -1_i64;
                v14 = -1_i64;
                v15 = -1_i64;
                v20 = 0_i64;
                let _ = sub_cdbb3f(&[0_i64]);
                _pc = 28;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                let _ = ((a1.wrapping_add(48_i64)), 1_i64);
                return 0_i64;
            }
            30 => {
                _pc = 31;
            }
            31 => {
                _pc = 22;
            }
            32 => {
                _pc = 33;
            }
            33 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xcd3774 | size=1107B | source=crates/kr-services/src/items.rs:256
// attributed_module=kr_services::items | attr_crate=kr-services | attr_source=crates/kr-services/src/items.rs:117 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_cd3774(mut a1: i64, mut a2: u64, mut a3: i64) -> i8 {
    let mut result: i8 = 0_i8;
    let mut v10: i128 = 0_i128;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v16: i128 = 0_i128;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v21: i128 = 0_i128;
    let mut v22: i64 = 0_i64;
    let mut v24: i128 = 0_i128;
    let mut v25: i64 = 0_i64;
    let mut v26: i128 = 0_i128;
    let mut v27: i64 = 0_i64;
    let mut v28: i128 = 0_i128;
    let mut v29: i64 = 0_i64;
    let mut v30: i128 = 0_i128;
    let mut v31: i128 = 0_i128;
    let mut v32: i128 = 0_i128;
    let mut v33: i128 = 0_i128;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i128 = 0_i128;
    let mut v37: i128 = 0_i128;
    let mut v38: i128 = 0_i128;
    let mut v39: i32 = 0_i32;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i128 = 0_i128;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4f030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4fda0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2bfe = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2c1e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2c41 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2e37 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd3bfe = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd53f9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cde4a7 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaa620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaca77 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // __m256i v23;
                _pc = if (((a2 as i64).wrapping_add(2176_i64)) == 0_i64) { 1 } else { 5 };
            }
            1 => {
                v19 = ((a2 as i64).wrapping_add(2168_i64));
                let _ = (((a2 as i64).wrapping_add(2168_i64)), 0_i64);
                _pc = 2;
            }
            2 => {
                let _ = ((a2 as i64), sub_b4f030(&[]));
                let _ = (((a2 as i64).wrapping_add(8_i64)), -1_i64);
                v5 = ((a2 as i64).wrapping_add(8_i64));
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = (((a2 as i64).wrapping_add(32_i64)), 0_i64);
                let _ = (((a2 as i64).wrapping_add(48_i64)), 72340172838076673_i64);
                let _ = (((a2 as i64).wrapping_add(56_i64)), (a2 as i64));
                let _ = (((a2 as i64).wrapping_add(64_i64)), 0_i64);
                let _ = (((a2 as i64).wrapping_add(72_i64)), 20_i64);
                v6 = 0_i64;
                let _ = (((a2 as i64).wrapping_add(80_i64)), 0_i64);
                let _ = (((a2 as i64).wrapping_add(88_i64)), 19_i64);
                v18 = ((a2 as i64).wrapping_add(2160_i64));
                let _ = (((a2 as i64).wrapping_add(2160_i64)), 0_i64);
                v7 = (_mm_unpacklo_epi64(&[(a2 as i64), 0_i64]) as i128);
                v8 = 20_i64;
                v9 = 19_i64;
                _pc = 3;
            }
            3 => {
                v29 = ((a2 as i64).wrapping_add(48_i64));
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                v28 = (((a2 as i64).wrapping_add(32_i64)) as i128);
                v26 = (v5 as i128);
                v27 = (v5.wrapping_add(2_i64));
                let _ = (((a2 as i64).wrapping_add(96_i64)), v6);
                let _ = (((a2 as i64).wrapping_add(104_i64)), v9);
                v10 = ((v26 as i64) as i128);
                v11 = v27;
                v12 = (v28 as i64);
                let _ = (((a2 as i64).wrapping_add(144_i64)), ((v28 as i64).wrapping_add(1_i64)));
                let _ = (((a2 as i64).wrapping_add(152_i64)), v29);
                let _ = (((a2 as i64).wrapping_add(128_i64)), v11);
                let _ = (((a2 as i64).wrapping_add(136_i64)), v12);
                let _ = (((a2 as i64).wrapping_add(112_i64)), (v10 as i64));
                let _ = (((a2 as i64).wrapping_add(160_i64)), (v7 as i64));
                let _ = (((a2 as i64).wrapping_add(176_i64)), v8);
                let _ = (((a2 as i64).wrapping_add(2152_i64)), 0_i64);
                _pc = 18;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                _pc = if (((a2 as i64).wrapping_add(2176_i64)) != 3_i64) { 6 } else { 7 };
            }
            6 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 7;
            }
            7 => {
                v19 = ((a2 as i64).wrapping_add(2168_i64));
                _pc = if (((a2 as i64).wrapping_add(2168_i64)) == 0_i64) { 8 } else { 10 };
            }
            8 => {
                _pc = 2;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                _pc = if (((a2 as i64).wrapping_add(2168_i64)) != 3_i64) { 11 } else { 12 };
            }
            11 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 12;
            }
            12 => {
                v18 = ((a2 as i64).wrapping_add(2160_i64));
                v5 = ((a2 as i64).wrapping_add(8_i64));
                _pc = if (((a2 as i64).wrapping_add(2160_i64)) == 0_i64) { 13 } else { 15 };
            }
            13 => {
                v7 = (_mm_loadu_si128(&[((a2 as i64).wrapping_add(56_i64))]) as i128);
                v8 = ((a2 as i64).wrapping_add(72_i64));
                v6 = ((a2 as i64).wrapping_add(80_i64));
                v9 = ((a2 as i64).wrapping_add(88_i64));
                _pc = 3;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                _pc = if (((a2 as i64).wrapping_add(2160_i64)) != 3_i64) { 16 } else { 17 };
            }
            16 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 17;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                let _ = sub_cd3bfe(&[0_i64, (0_i64.wrapping_add(112_i64)), a3]);
                v13 = v35;
                _pc = if (v35 == -2_i64) { 19 } else { 22 };
            }
            19 => {
                let _ = (v18, 3_i64);
                _pc = 20;
            }
            20 => {
                let _ = (v19, 3_i64);
                let _ = ((a1.wrapping_add(0_i64)), -1_i64);
                result = (3_i64 as i8);
                _pc = 38;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                v31 = ((v37 as i64) as i128);
                v30 = ((v36 as i64) as i128);
                v32 = ((v38 as i64) as i128);
                let _ = sub_cd2c41(&[(0_i64.wrapping_add(112_i64))]);
                _pc = if (v13 == -1_i64) { 23 } else { 24 };
            }
            23 => {
                let _ = ((0_i64.wrapping_add(2_i64)), (v31 as i64));
                let _ = (0_i64, _mm_load_si128(&[(v30 as i64)]));
                _pc = 28;
            }
            24 => {
                let _ = ((v41.wrapping_add(5_i64)), (v32 as i64));
                let _ = ((v41.wrapping_add(1_i64)), _mm_load_si128(&[(v30 as i64)]));
                let _ = ((v41.wrapping_add(3_i64)), (v31 as i64));
                let _ = ((v41.wrapping_add(0_i64)), v13);
                let _ = sub_b4fda0(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((a2 as i64).wrapping_add(96_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((a2 as i64).wrapping_add(104_i64))]); 0_i64 })]);
                _pc = if ((v39 as i64) == 1_i64) { 25 } else { 26 };
            }
            25 => {
                let _ = ((0_i64.wrapping_add(2_i64)), (v40.wrapping_add(1_i64)));
                let _ = (0_i64, _mm_loadu_si128(&[v40]));
                _pc = 27;
            }
            26 => {
                let _ = sub_eaca77(&[0_i64, 0_i64]);
                _pc = 27;
            }
            27 => {
                let _ = sub_cd2e37(&[0_i64]);
                _pc = 28;
            }
            28 => {
                v14 = (0_i64.wrapping_add(0_i64));
                let _ = (v18, 1_i64);
                _pc = if (v14 == -2_i64) { 29 } else { 31 };
            }
            29 => {
                _pc = 20;
            }
            30 => {
                _pc = 31;
            }
            31 => {
                v22 = (0_i64.wrapping_add(3_i64));
                v21 = ((0_i64.wrapping_add(1_i64)) as i128);
                let _ = sub_cde4a7(&[0_i64]);
                _pc = if (v14 == -1_i64) { 32 } else { 33 };
            }
            32 => {
                v34 = v22;
                v33 = ((v21 as i64) as i128);
                _pc = 34;
            }
            33 => {
                v35 = v14;
                v36 = ((v21 as i64) as i128);
                let _ = ((v37 as i64), v22);
                let _ = sub_cd53f9(&[0_i64, 0_i64]);
                let _ = sub_cd545e(&[0_i64]);
                _pc = 34;
            }
            34 => {
                let _ = sub_cd2c1e(&[0_i64]);
                let _ = (((a2 as i64).wrapping_add(2168_i64)), 1_i64);
                v16 = ((v33 as i64) as i128);
                v17 = v34;
                let _ = sub_cd2bfe(&[0_i64]);
                _pc = if (v14 == -1_i64) { 35 } else { 36 };
            }
            35 => {
                v35 = ((v16 as i64).wrapping_add(1_i64));
                let _ = (((v36 as i64).wrapping_add(0_i64)), ((v16 as i64).wrapping_add(1_i64)));
                let _ = (((v36 as i64).wrapping_add(1_i64)), ((v16 as i64).wrapping_add(0_i64)));
                let _ = ((v37 as i64), (((v16 as i64).wrapping_add(1_i64)).wrapping_add((88_i64.wrapping_mul(v17)))));
                let _ = sub_eaa620(&[0_i64]);
                _pc = 37;
            }
            36 => {
                let _ = (((v24 as i64).wrapping_add(0_i64)), 0_i64);
                let _ = (((v24 as i64).wrapping_add(1_i64)), 8_i64);
                v25 = 0_i64;
                let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
                _pc = 37;
            }
            37 => {
                let _ = (((a1.wrapping_add(1_i64)).wrapping_add(0_i64)), v25);
                let _ = (a1, _mm_loadu_si128(&[(v24 as i64)]));
                result = (1_i64 as i8);
                _pc = 38;
            }
            38 => {
                let _ = (((a2 as i64).wrapping_add(2176_i64)), (result as i64));
                return ((result as i64) as i8);
            }
            39 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i8
}

// split-locals | addr=0xcd8ffa | source=crates/kr-services/src/items.rs:256 | blocks=88 | chunks=3
#[allow(dead_code)]
struct LocalsCD8FFA {
    a1: i64,
    a2: i64,
    v10: i64,
    v11: i64,
    v12: i8,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i128,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i8,
    v25: u64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: u64,
    v30: u32,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: u64,
    v37: i64,
    v38: i128,
    v39: i128,
    v4: i64,
    v40: i8,
    v41: i128,
    v42: i64,
    v43: i64,
    v44: i64,
    v46: i128,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: u8,
    v52: i64,
    v53: i128,
    v54: i64,
    v55: i128,
    v56: i64,
    v57: i128,
    v58: i128,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i128,
    v62: i32,
    v63: i128,
    v64: i128,
    v65: i64,
    v66: i8,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i64,
    v8: i64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/3 | addr=0xcd8ffa | source=crates/kr-services/src/items.rs:256 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_cd8ffa_part0(l: &mut LocalsCD8FFA, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15bb8eb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc88a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1629a97 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c3a5a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a38640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a5d860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4f030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd549c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd9a12 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0ebc8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d17e0e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d97abc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb5d38 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f12f73 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f2dd79 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v4 = 1_i64;
            return Some(match (l.a1.wrapping_add(48_i64)) {
                0_i64 => 2, /* unrecovered variant at 0xcd8ffa */
                1_i64 => 44, /* unrecovered variant at 0xcd8ffa */
                2_i64 => 45, /* unrecovered variant at 0xcd8ffa */
                3_i64 => 47, /* unrecovered variant at 0xcd8ffa */
                4_i64 => 49, /* unrecovered variant at 0xcd8ffa */
                _ => 87, /* unrecovered default arm at 0xcd8ffa */
            });
        }
        1 => {
            return Some(2);
        }
        2 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((l.a1.wrapping_add(24_i64)), _mm_loadu_si128(&[l.a1]));
            l.v5 = (l.a1.wrapping_add(16_i64));
            let _ = ((l.a1.wrapping_add(40_i64)), l.v5);
            return Some(if (sub_eb5d38(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(32_i64))]); 0_i64 }), 0_i64]) != 0_i64) { 3 } else { 5 });
        }
        3 => {
            return Some(85);
        }
        4 => {
            return Some(5);
        }
        5 => {
            let _ = sub_a5d860(&[]);
            return Some(if (sub_a38640(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(32_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(40_i64))]); 0_i64 })]) != 0_i64) { 6 } else { 8 });
        }
        6 => {
            return Some(85);
        }
        7 => {
            return Some(8);
        }
        8 => {
            let _ = sub_cd9a12(&[]);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            l.v13 = (l.a1.wrapping_add(32_i64));
            l.v48 = (l.a1.wrapping_add(40_i64));
            let _ = sub_d17e0e(&[0_i64, 0_i64]);
            return Some(if (((l.v70.wrapping_add(0_i64)).wrapping_add(0_i64)) == 1_i64) { 9 } else { 10 });
        }
        9 => {
            let _ = (l.v59, ((l.v70.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = ((l.v59.wrapping_add(8_i64)), ((l.v70.wrapping_add(1_i64)).wrapping_add(0_i64)));
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(10);
        }
        10 => {
            l.v14 = ((l.v70.wrapping_add(0_i64)).wrapping_add(1_i64));
            l.v51 = (((l.v70.wrapping_add(1_i64)).wrapping_add(0_i64)) as u8);
            return Some(if (((((l.v70.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(32_i64)) != 0_i64) && ({ let _ = ({ l.v15 = sub_15bb8eb(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(((l.v70.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(40_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(((l.v70.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(48_i64))]); 0_i64 }), 0_i64, 0_i64]); (l.v15 as i64) }); (({ l.v16 = sub_f12f73(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v14.wrapping_add(8_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v14.wrapping_add(16_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]); (l.v16 as i64) }) != 0_i64) })) { 11 } else { 17 });
        }
        11 => {
            l.v49 = l.v16;
            l.v8 = sub_ea9107(&[0_i64, 0_i64]);
            let _ = (l.v8, 1_i64);
            let _ = ((l.v8.wrapping_add(8_i64)), 1_i64);
            let _ = ((l.v8.wrapping_add(16_i64)), 0_i64);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = ((l.v8.wrapping_add(32_i64)), 0_i64);
            let _ = ((l.v8.wrapping_add(40_i64)), 0_i64);
            let _ = ((l.v8.wrapping_add(56_i64)), 0_i64);
            let _ = ((l.v8.wrapping_add(64_i64)), 0_i64);
            let _ = ((l.v8.wrapping_add(80_i64)), 0_i64);
            let _ = ((l.v8.wrapping_add(88_i64)), 0_i64);
            return Some(if (_InterlockedIncrement64(&[l.v8]) <= 0_i64) { 12 } else { 14 });
        }
        12 => {
            return Some(13);
        }
        13 => {
            let _ = BUG(&[]);
            return Some(14);
        }
        14 => {
            l.v17 = l.v49;
            l.v18 = (l.v49.wrapping_sub(8_i64));
            return Some(if (l.v18 == (l.v49.wrapping_sub(24_i64))) { 15 } else { 16 });
        }
        15 => {
            let _ = sub_d97abc(&[(0_i64.wrapping_sub(24_i64))]);
            l.v17 = l.v49;
            return Some(16);
        }
        16 => {
            let _ = (((l.v17.wrapping_sub(16_i64)).wrapping_add((8_i64.wrapping_mul(l.v18)))), l.v8);
            let _ = ((l.v17.wrapping_sub(8_i64)), (l.v18.wrapping_add(1_i64)));
            return Some(25);
        }
        17 => {
            let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
            l.v25 = (sub_1629a97(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v14.wrapping_add(40_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v14.wrapping_add(48_i64))]); 0_i64 }), (0_i64.wrapping_add(8_i64)), (0_i64.wrapping_add(16_i64))]) as u64);
            let _ = ((l.v60.wrapping_add(0_i64)), l.v59);
            return Some(if ((l.v14.wrapping_add(24_i64)) == 0_i64) { 18 } else { 19 });
        }
        18 => {
            let _ = sub_1c3a5a(&[(0_i64.wrapping_add(8_i64)), (0_i64.wrapping_add(40_i64))]);
            return Some(19);
        }
        19 => {
            let _ = (((l.v70.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v60);
            let _ = (((l.v70.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.v14.wrapping_add(8_i64)));
            l.v26 = sub_d0ebc8(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v14.wrapping_add(8_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v14.wrapping_add(16_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
            l.v28 = (l.v14.wrapping_add(8_i64));
            return Some(if (l.v26 == 1_i64) { 20 } else { 21 });
        }
        20 => {
            let _ = qmemcpy(&[l.v70, l.v59, 24_i64]);
            l.v29 = (((l.v25 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v30 = (((l.v28.wrapping_add(l.v27)) & 1_i64) as u32);
            l.v31 = ((l.v14.wrapping_add(16_i64)) & (l.v27.wrapping_sub(16_i64)));
            let _ = ((l.v28.wrapping_add(l.v27)), (l.v29 as i64));
            let _ = ((l.v28.wrapping_add((l.v31.wrapping_add(16_i64)))), (l.v29 as i64));
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((l.v14.wrapping_add(24_i64)), _mm_sub_epi64(&[_mm_loadu_si128(&[(l.v14.wrapping_add(24_i64))]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[(l.v30 as i64)]), 0_i64, 2_i64])]));
            l.v32 = (-48_i64.wrapping_mul(l.v27));
            let _ = ((l.v28.wrapping_add((l.v32.wrapping_sub(32_i64)))), ((l.v70.wrapping_add(1_i64)).wrapping_add(0_i64)));
            let _ = ((l.v28.wrapping_add((l.v32.wrapping_sub(48_i64)))), _mm_load_si128(&[l.v70]));
            let _ = ((l.v28.wrapping_add((l.v32.wrapping_sub(24_i64)))), 0_i64);
            let _ = ((l.v28.wrapping_add((l.v32.wrapping_sub(16_i64)))), 8_i64);
            let _ = ((l.v28.wrapping_add((l.v32.wrapping_sub(8_i64)))), 0_i64);
            return Some(24);
        }
        21 => {
            l.v33 = (-48_i64.wrapping_mul(l.v27));
            l.v34 = (l.v28.wrapping_sub(((48_i64.wrapping_mul(l.v27)).wrapping_sub(24_i64))));
            l.v35 = (l.v28.wrapping_sub(((48_i64.wrapping_mul(l.v27)).wrapping_sub(16_i64))));
            l.v50 = (l.v28.wrapping_sub(((48_i64.wrapping_mul(l.v27)).wrapping_sub(8_i64))));
            let _ = ((l.v28.wrapping_add((l.v33.wrapping_sub(24_i64)))), 0_i64);
            let _ = ((l.v28.wrapping_add((l.v33.wrapping_sub(16_i64)))), 8_i64);
            let _ = ((l.v28.wrapping_add((l.v33.wrapping_sub(8_i64)))), 0_i64);
            let _ = sub_3f795d(&[0_i64, (0_i64.wrapping_add(8_i64))]);
            return Some(if (l.v34 != -1_i64) { 22 } else { 23 });
        }
        22 => {
            let _ = sub_f2dd79(&[0_i64, 0_i64]);
            let _ = sub_eab610(&[0_i64, 0_i64]);
            return Some(23);
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v8 = 0_i64;
            return Some(25);
        }
        25 => {
            let _ = sub_15fc88a(&[0_i64, 0_i64]);
            return Some(if (l.v8 == 0_i64) { 26 } else { 29 });
        }
        26 => {
            let _ = sub_cd9a12(&[]);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = sub_30da80(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(32_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(40_i64))]); 0_i64 })]);
            let _ = ((l.a1.wrapping_add(2328_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(2304_i64)), (l.v70.wrapping_add(0_i64)));
            let _ = ((l.a1.wrapping_add(2320_i64)), ((l.v70.wrapping_add(1_i64)).wrapping_add(0_i64)));
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = sub_30da80(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(32_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(40_i64))]); 0_i64 })]);
            l.v6 = (l.a1.wrapping_add(56_i64));
            let _ = qmemcpy(&[(l.a1.wrapping_add(56_i64)), l.v70, 2240_i64]);
            let _ = ((l.a1.wrapping_add(2296_i64)), 0_i64);
            return Some(27);
        }
        27 => {
            let _ = ((l.a1.wrapping_add(96_i64)), (l.v6.wrapping_add(16_i64)));
            l.v52 = l.v6;
            let _ = ((l.a1.wrapping_add(80_i64)), l.v6);
            let _ = ((l.a1.wrapping_add(104_i64)), sub_b4f030(&[]));
            let _ = ((l.v65.wrapping_add(0_i64)), (l.a1.wrapping_add(80_i64)));
            let _ = ((l.v65.wrapping_add(1_i64)), 0_i64);
            let _ = sub_cd549c(&[0_i64, 0_i64, 0_i64]);
            let _ = qmemcpy(&[(l.a1.wrapping_add(112_i64)), l.v59, 24_i64]);
            l.v36 = ((l.a1.wrapping_add(120_i64)) as u64);
            l.v20 = (l.a1.wrapping_add(128_i64));
            l.v7 = (l.a1.wrapping_add(136_i64));
            let _ = ((l.a1.wrapping_add(136_i64)), -1_i64);
            let _ = ((l.a1.wrapping_add(160_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(176_i64)), 72340172838076673_i64);
            let _ = ((l.a1.wrapping_add(184_i64)), (l.a1.wrapping_add(104_i64)));
            let _ = ((l.a1.wrapping_add(192_i64)), (l.v36 as i64));
            let _ = ((l.a1.wrapping_add(200_i64)), l.v20);
            l.v21 = 0_i64;
            let _ = ((l.a1.wrapping_add(208_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(216_i64)), 48_i64);
            l.v47 = (l.a1.wrapping_add(2288_i64));
            let _ = ((l.a1.wrapping_add(2288_i64)), 0_i64);
            l.v19 = (_mm_unpacklo_epi64(&[(l.a1.wrapping_add(104_i64)), (l.v36 as i64)]) as i128);
            l.v22 = 48_i64;
            return Some(59);
        }
        28 => {
            return Some(29);
        }
        29 => {
            let _ = ((l.a1.wrapping_add(56_i64)), l.v8);
            return Some(30);
        }
        30 => {
            return Some(if ((l.v8.wrapping_add(88_i64)) == 0_i64) { 31 } else { 40 });
        }
        31 => {
            l.v10 = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a2.wrapping_add(8_i64))]); 0_i64 });
            l.v11 = l.v9;
            l.v12 = ((l.v8.wrapping_add(56_i64)) as i8);
            let _ = ((l.v8.wrapping_add(56_i64)), 1_i64);
            return Some(if ((l.v12 as i64) != 0_i64) { 32 } else { 33 });
        }
        32 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24) | (*(void (__fastcall **)(__int64))(v10 + 24))(a1: v9);
            return Some(39);
        }
        33 => {
            l.v23 = (l.v8.wrapping_add(40_i64));
            return Some(if (l.v23 != 0_i64) { 34 } else { 35 });
        }
        34 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v8.wrapping_add(48_i64))]); 0_i64 });
            return Some(35);
        }
        35 => {
            let _ = ((l.v8.wrapping_add(40_i64)), l.v10);
            let _ = ((l.v8.wrapping_add(48_i64)), l.v11);
            let _ = ((l.v8.wrapping_add(56_i64)), 0_i64);
            return Some(if ((l.v8.wrapping_add(88_i64)) == 0_i64) { 36 } else { 38 });
        }
        36 => {
            let _ = ((l.a1.wrapping_add(48_i64)), 3_i64);
            l._ret = l.v4;
            return None;
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xcd8ffa | source=crates/kr-services/src/items.rs:256 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_cd8ffa_part1(l: &mut LocalsCD8FFA, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4fda0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2c41 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2e37 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd3bfe = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd53f9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7b0d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd8e63 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cde4a7 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaccbd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f3000c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            l.v24 = ((l.v8.wrapping_add(32_i64)) as i8);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = ((l.v8.wrapping_add(32_i64)), 1_i64);
            return Some(if ((l.v24 as i64) == 0_i64) { 41 } else { 42 });
        }
        41 => {
            let _ = ((l.v8.wrapping_add(16_i64)), 0_i64);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = ((l.v8.wrapping_add(32_i64)), 0_i64);
            return Some(42);
        }
        42 => {
            let _ = sub_cd8e63(&[(0_i64.wrapping_add(56_i64))]);
            return Some(85);
        }
        43 => {
            return Some(44);
        }
        44 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(45);
        }
        45 => {
            return Some(13);
        }
        46 => {
            return Some(47);
        }
        47 => {
            l.v8 = (l.a1.wrapping_add(56_i64));
            return Some(30);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v6 = (l.a1.wrapping_add(56_i64));
            return Some(if ((l.a1.wrapping_add(2296_i64)) == 0_i64) { 50 } else { 52 });
        }
        50 => {
            return Some(27);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(if ((l.a1.wrapping_add(2296_i64)) != 3_i64) { 53 } else { 54 });
        }
        53 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(54);
        }
        54 => {
            l.v47 = (l.a1.wrapping_add(2288_i64));
            l.v7 = (l.a1.wrapping_add(136_i64));
            l.v52 = (l.a1.wrapping_add(56_i64));
            return Some(if ((l.a1.wrapping_add(2288_i64)) != 0_i64) { 55 } else { 58 });
        }
        55 => {
            return Some(if ((l.a1.wrapping_add(2288_i64)) != 3_i64) { 56 } else { 57 });
        }
        56 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(57);
        }
        57 => {
            return Some(60);
        }
        58 => {
            l.v19 = (_mm_loadu_si128(&[(l.a1.wrapping_add(184_i64))]) as i128);
            l.v20 = (l.a1.wrapping_add(200_i64));
            l.v21 = (l.a1.wrapping_add(208_i64));
            l.v22 = (l.a1.wrapping_add(216_i64));
            return Some(59);
        }
        59 => {
            l.v56 = (l.a1.wrapping_add(176_i64));
            l.v55 = ((l.a1.wrapping_add(160_i64)) as i128);
            l.v53 = (l.v7 as i128);
            l.v54 = (l.v7.wrapping_add(2_i64));
            let _ = ((l.a1.wrapping_add(224_i64)), l.v21);
            let _ = ((l.a1.wrapping_add(232_i64)), l.v22);
            let _ = ((l.a1.wrapping_add(272_i64)), ((l.v55 as i64).wrapping_add(1_i64)));
            let _ = ((l.a1.wrapping_add(280_i64)), l.v56);
            let _ = ((l.a1.wrapping_add(256_i64)), l.v54);
            let _ = ((l.a1.wrapping_add(264_i64)), (l.v55 as i64));
            let _ = ((l.a1.wrapping_add(240_i64)), (l.v53 as i64));
            let _ = ((l.a1.wrapping_add(288_i64)), (l.v19 as i64));
            let _ = ((l.a1.wrapping_add(304_i64)), l.v20);
            let _ = ((l.a1.wrapping_add(2280_i64)), 0_i64);
            return Some(60);
        }
        60 => {
            let _ = sub_cd3bfe(&[0_i64, (0_i64.wrapping_add(240_i64)), 0_i64]);
            l.v37 = l.v59;
            return Some(if (l.v59 == -2_i64) { 61 } else { 64 });
        }
        61 => {
            let _ = (l.v47, 3_i64);
            return Some(62);
        }
        62 => {
            let _ = ((l.a1.wrapping_add(2296_i64)), 3_i64);
            let _ = ((l.a1.wrapping_add(48_i64)), 4_i64);
            l._ret = l.v4;
            return None;
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v58 = ((l.v59.wrapping_add(24_i64)) as i128);
            l.v57 = ((l.v59.wrapping_add(8_i64)) as i128);
            l.v61 = ((l.v59.wrapping_add(40_i64)) as i128);
            let _ = sub_cd2c41(&[(0_i64.wrapping_add(240_i64))]);
            return Some(if (l.v37 == -1_i64) { 65 } else { 67 });
        }
        65 => {
            l.v39 = (_mm_load_si128(&[(l.v57 as i64)]) as i128);
            let _ = ((l.v60.wrapping_add(3_i64)), (l.v58 as i64));
            let _ = ((l.v60.wrapping_add(1_i64)), (l.v39 as i64));
            let _ = ((((l.v60.wrapping_add(0_i64)) as u8) as i64), -1_i64);
            return Some(69);
        }
        66 => {
            return Some(67);
        }
        67 => {
            let _ = ((l.v65.wrapping_add(5_i64)), (l.v61 as i64));
            let _ = ((l.v65.wrapping_add(1_i64)), (l.v57 as i64));
            let _ = ((l.v65.wrapping_add(3_i64)), (l.v58 as i64));
            let _ = ((l.v65.wrapping_add(0_i64)), l.v37);
            let _ = sub_b4fda0(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(224_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(232_i64))]); 0_i64 })]);
            return Some(if ((l.v62 as i64) == 1_i64) { 68 } else { 71 });
        }
        68 => {
            l.v38 = (_mm_loadu_si128(&[(l.v63 as i64)]) as i128);
            let _ = ((l.v60.wrapping_add(3_i64)), (l.v64 as i64));
            let _ = ((l.v60.wrapping_add(1_i64)), (l.v38 as i64));
            let _ = ((((l.v60.wrapping_add(0_i64)) as u8) as i64), -1_i64);
            let _ = sub_cd2e37(&[0_i64]);
            return Some(69);
        }
        69 => {
            let _ = (l.v47, 1_i64);
            l.v40 = (-1_i64 as i8);
            return Some(78);
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v46 = (_mm_loadu_si128(&[(l.v63 as i64)]) as i128);
            let _ = ((l.v68.wrapping_add(1_i64)), (l.v64 as i64));
            let _ = ((l.v68.wrapping_add(0_i64)), (l.v46 as i64));
            let _ = sub_f3000c(&[0_i64]);
            let _ = sub_cd6a26(&[0_i64]);
            return Some(if ((l.v59.wrapping_add(0_i64)) == 255_i64) { 72 } else { 73 });
        }
        72 => {
            let _ = (((l.v68.wrapping_add(0_i64)).wrapping_add(0_i64)), (l.v59.wrapping_add(8_i64)));
            let _ = sub_eaccbd(&[(0_i64.wrapping_add(2_i64)), 0_i64]);
            let _ = sub_cd7b0d(&[0_i64]);
            let _ = ((l.v60.wrapping_add(1_i64)), 2_i64);
            let _ = ((((l.v60.wrapping_add(0_i64)) as u8) as i64), -1_i64);
            l.v40 = (-1_i64 as i8);
            return Some(74);
        }
        73 => {
            let _ = qmemcpy(&[l.v60, l.v59, 0_i64]);
            l.v40 = ((l.v59.wrapping_add(0_i64)) as i8);
            return Some(74);
        }
        74 => {
            let _ = sub_cd2e37(&[0_i64]);
            let _ = (l.v47, 1_i64);
            return Some(if ((l.v40 as i64) == -2_i64) { 75 } else { 77 });
        }
        75 => {
            return Some(62);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(78);
        }
        78 => {
            let _ = qmemcpy(&[l.v69, (l.v60.wrapping_add(1_i64)), 0_i64]);
            let _ = sub_cde4a7(&[0_i64]);
            return Some(if ((l.v40 as i64) == -1_i64) { 79 } else { 80 });
        }
        79 => {
            l.v41 = (_mm_loadu_si128(&[(l.v69.wrapping_add(7_i64))]) as i128);
            let _ = ((l.v59.wrapping_add(16_i64)), (l.v69.wrapping_add(23_i64)));
            let _ = (l.v59, (l.v41 as i64));
            let _ = sub_cd53f9(&[(0_i64.wrapping_add(7_i64)), 0_i64]);
            let _ = sub_cd545e(&[0_i64]);
            return Some(81);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xcd8ffa | source=crates/kr-services/src/items.rs:256 | blocks=80..88
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_cd8ffa_part2(l: &mut LocalsCD8FFA, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a38800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a5d860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2c1e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd8ed9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd9a12 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f2e800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = qmemcpy(&[l.v67, l.v69, 0_i64]);
            return Some(81);
        }
        81 => {
            l.v66 = ((l.v40 as i64) as i8);
            let _ = sub_3f795d(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(112_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(120_i64))]); 0_i64 })]);
            let _ = sub_cd2c1e(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(104_i64))]); 0_i64 })]);
            let _ = sub_3f795d(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(80_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(88_i64))]); 0_i64 })]);
            let _ = ((l.a1.wrapping_add(2296_i64)), 1_i64);
            l.v42 = (l.v67.wrapping_add(7_i64));
            l.v43 = (l.v67.wrapping_add(15_i64));
            let _ = sub_cd8ed9(&[0_i64]);
            return Some(if ((l.v40 as i64) == -1_i64) { 82 } else { 83 });
        }
        82 => {
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v44 = 0_i64;
            return Some(84);
        }
        83 => {
            let _ = ((l.v59.wrapping_add(4_i64)), (l.v67.wrapping_add(3_i64)));
            let _ = ((l.v59.wrapping_add(1_i64)), l.v67);
            let _ = ((l.v59.wrapping_add(8_i64)), l.v42);
            let _ = ((l.v59.wrapping_add(16_i64)), l.v43);
            let _ = ((l.v59.wrapping_add(24_i64)), _mm_loadu_si128(&[(l.v67.wrapping_add(23_i64))]));
            let _ = ((l.v59.wrapping_add(40_i64)), (l.v67.wrapping_add(39_i64)));
            let _ = ((l.v59.wrapping_add(56_i64)), (l.v67.wrapping_add(55_i64)));
            let _ = ((l.v59.wrapping_add(72_i64)), (l.v67.wrapping_add(71_i64)));
            let _ = ((l.v59.wrapping_add(0_i64)), (l.v40 as i64));
            let _ = sub_a5d860(&[]);
            l.v44 = sub_a38800(&[0_i64]);
            return Some(84);
        }
        84 => {
            let _ = sub_cd9a12(&[]);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = sub_f2e800(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(32_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(40_i64))]); 0_i64 }), 0_i64]);
            return Some(85);
        }
        85 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = sub_3f795d(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(24_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(32_i64))]); 0_i64 })]);
            let _ = ((l.a1.wrapping_add(48_i64)), 1_i64);
            l._ret = 0_i64;
            return None;
        }
        86 => {
            return Some(87);
        }
        87 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xcd8ffa | size=2557B | source=crates/kr-services/src/items.rs:256
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_cd8ffa(mut a1: i64, mut a2: i64) -> i64 {
    let mut l = LocalsCD8FFA {
        a1,
        a2,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i8,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i128,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i8,
        v25: 0_u64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_u64,
        v30: 0_u32,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_u64,
        v37: 0_i64,
        v38: 0_i128,
        v39: 0_i128,
        v4: 0_i64,
        v40: 0_i8,
        v41: 0_i128,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v46: 0_i128,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_u8,
        v52: 0_i64,
        v53: 0_i128,
        v54: 0_i64,
        v55: 0_i128,
        v56: 0_i64,
        v57: 0_i128,
        v58: 0_i128,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i128,
        v62: 0_i32,
        v63: 0_i128,
        v64: 0_i128,
        v65: 0_i64,
        v66: 0_i8,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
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
            0 => sub_cd8ffa_part0(&mut l, _pc),
            1 => sub_cd8ffa_part1(&mut l, _pc),
            2 => sub_cd8ffa_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0xeb5d38 | size=106B | source=crates/kr-services/src/items.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_eb5d38(mut a1: i64, mut a2: i64) -> i64 {
    let mut v2: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_15bb968 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v2 = (((((v2 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
    if ((a2 != 0_i64) && (sub_15bb968(&[a1, a2, 0_i64, 1_i64]) == 0_i64)) {
        v2 = v7;
        let _ = sub_ea90c1(&[v7, a1, a2]);
        let _ = ((v6.wrapping_add(0_i64)), 3_i64);
        v2 = (((((v2 as i64) >> 8) << 8) | (((if (sub_a32770(&[v6]) < ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as u8) as i64)));
        let _ = sub_cd6a26(&[v6]);
    }
    return v2;
    0_i64
}

// evidence=ida-playable | addr=0xeb5da2 | size=72B | source=crates/kr-services/src/items.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_eb5da2() -> i64 {
    let mut result: i64 = 0_i64;
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
    let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
    result = 0_i64;
    if (0_i64 != 0_i64) {
        let _ = (0_i64, 0_i64);
        let _ = (0_i64, 0_i64);
        return sub_225270(&[0_i64, 1_i64, 0_i64, 0_i64, 0_i64]);
    }
    return result;
    0_i64
}
