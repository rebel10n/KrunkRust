// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-ui/src/anim.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x12da520 | source=crates/kr-ui/src/anim.rs:650 | blocks=63 | chunks=2
#[allow(dead_code)]
struct Locals12DA520 {
    a1: i64,
    a2: u64,
    a3: i64,
    a4: i64,
    mem: Vec<u8>,
    mem2: i64,
    size: i32,
    size2: i64,
    v1: i128,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i32,
    v108: i32,
    v109: i32,
    v11: i64,
    v110: i64,
    v111: i32,
    v112: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: u64,
    v2: i128,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i32,
    v25: i32,
    v26: i128,
    v27: i128,
    v28: i128,
    v29: i128,
    v3: i64,
    v30: i128,
    v31: i128,
    v32: i32,
    v33: i64,
    v34: i128,
    v35: i128,
    v36: i128,
    v37: i128,
    v38: i128,
    v39: i128,
    v4: u64,
    v40: i128,
    v41: i128,
    v42: i128,
    v43: i128,
    v44: i128,
    v45: i128,
    v46: i128,
    v47: i128,
    v48: i128,
    v49: i128,
    v5: i64,
    v50: i128,
    v51: i128,
    v52: i128,
    v53: i128,
    v54: i128,
    v55: i128,
    v56: i128,
    v57: i128,
    v58: i64,
    v59: i128,
    v6: i64,
    v60: i128,
    v61: i64,
    v62: i128,
    v63: i128,
    v64: i128,
    v65: i128,
    v66: i64,
    v67: i128,
    v68: i128,
    v69: i128,
    v7: i64,
    v70: i128,
    v71: i64,
    v72: i128,
    v73: i128,
    v74: i128,
    v75: i128,
    v76: i128,
    v77: i128,
    v78: i64,
    v79: i128,
    v8: i64,
    v80: i128,
    v81: i128,
    v82: i128,
    v83: i128,
    v84: i128,
    v85: i128,
    v86: i128,
    v87: i128,
    v88: i128,
    v89: i128,
    v9: bool,
    v90: i128,
    v91: i128,
    v92: i128,
    v93: i128,
    v94: i128,
    v95: i128,
    v96: i128,
    v97: i64,
    v98: i128,
    v99: i64,
    _ret: i64,
}

// split-helper 1/2 | addr=0x12da520 | source=crates/kr-ui/src/anim.rs:650 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12da520_part0(l: &mut Locals12DA520, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v2 = ((l.v1 as i64) as i128);
            l.v3 = 0_i64;
            l.v4 = (0_i64 as u64);
            l.v5 = l.a4;
            l.v6 = l.a3;
            l.size2 = 16_i64;
            l.v7 = 0_i64;
            l.v8 = 4_i64;
            return Some(if ((l.v4 as i64) == 0_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(47);
        }
        2 => {
            return Some(25);
        }
        3 => {
            l.size = (0_i64 as i32);
            l.mem = vec![0u8; ((l.size as i64) as usize).min(65536)];
            l.v17 = l.a4;
            l.v23 = l.a3;
            l.v25 = ((l.size as i64) as i32);
            return Some(if l.mem.is_empty() { 4 } else { 6 });
        }
        4 => {
            return Some(56);
        }
        5 => {
            return Some(24);
        }
        6 => {
            l.v8 = (l.mem.len() as i64);
            l.v54 = (0_i64 as i128);
            l.v26 = (0_i64 as i128);
            l.v27 = (0_i64 as i128);
            l.v55 = (0_i64 as i128);
            l.v28 = (0_i64 as i128);
            l.v29 = (0_i64 as i128);
            l.v30 = (0_i64 as i128);
            l.v31 = (0_i64 as i128);
            l.v32 = (l.v3 as i32);
            l.v44 = ((l.v54 as i64) as i128);
            l.v11 = 32_i64;
            l.v13 = l.a4;
            l.v18 = 0_i64;
            return Some(7);
        }
        7 => {
            return Some(if true { 8 } else { 22 });
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v19 = (l.v18 as u64);
            l.v12 = l.v11;
            l.v45 = ((l.v44 as i64) as i128);
            return Some(if ((l.v19 as i64) >= (l.a2 as i64)) { 10 } else { 15 });
        }
        10 => {
            return Some(if ((l.v19 as i64) >= l.a4) { 11 } else { 13 });
        }
        11 => {
            return Some(22);
        }
        12 => {
            return Some(13);
        }
        13 => {
            l.v56 = ((l.v51 as i64) as i128);
            l.v57 = ((l.v48 as i64) as i128);
            l.v58 = (l.v12.wrapping_add(l.a3));
            l.v59 = (0_i64 as i128);
            l.v60 = (0_i64 as i128);
            l.v61 = 0_i64;
            l.v62 = (0_i64 as i128);
            l.v63 = (0_i64 as i128);
            l.v64 = (0_i64 as i128);
            l.v65 = (0_i64 as i128);
            l.v33 = l.v58;
            l.v49 = ((l.v62 as i64) as i128);
            l.v52 = ((l.v63 as i64) as i128);
            l.v36 = ((l.v59 as i64) as i128);
            l.v40 = ((l.v64 as i64) as i128);
            l.v35 = ((l.v60 as i64) as i128);
            l.v34 = ((l.v65 as i64) as i128);
            l.v14 = l.v61;
            l.v20 = l.v61;
            return Some(26);
        }
        14 => {
            return Some(21);
        }
        15 => {
            l.v66 = (l.v12.wrapping_add(l.a1));
            l.v67 = (0_i64 as i128);
            l.v68 = (0_i64 as i128);
            l.v69 = (0_i64 as i128);
            l.v70 = (0_i64 as i128);
            l.v71 = 0_i64;
            return Some(if ((l.v19 as i64) >= l.a4) { 16 } else { 18 });
        }
        16 => {
            l.v72 = ((l.v38 as i64) as i128);
            l.v73 = ((l.v46 as i64) as i128);
            l.v74 = (0_i64 as i128);
            l.v75 = (0_i64 as i128);
            l.v76 = (0_i64 as i128);
            l.v77 = (0_i64 as i128);
            l.v9 = (0_i64 != 0_i64);
            l.v47 = ((l.v75 as i64) as i128);
            l.v50 = ((l.v67 as i64) as i128);
            l.v53 = ((l.v70 as i64) as i128);
            l.v37 = ((l.v68 as i64) as i128);
            l.v39 = ((l.v74 as i64) as i128);
            l.v41 = ((l.v69 as i64) as i128);
            l.v42 = ((l.v76 as i64) as i128);
            l.v43 = ((l.v77 as i64) as i128);
            l.v15 = l.v71;
            l.v21 = l.v71;
            return Some(28);
        }
        17 => {
            return Some(20);
        }
        18 => {
            l.v33 = (l.v12.wrapping_add(l.a3));
            l.v34 = (0_i64 as i128);
            l.v35 = (0_i64 as i128);
            l.v49 = ((l.v67 as i64) as i128);
            l.v52 = ((l.v70 as i64) as i128);
            l.v36 = ((l.v68 as i64) as i128);
            l.v40 = ((l.v69 as i64) as i128);
            l.v14 = l.v71;
            l.v20 = 0_i64;
            return Some(26);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(7);
        }
        22 => {
            panic!("index out of bounds");
            l.v16 = l.v13;
            l.v22 = 0_i64;
            l.v24 = ((l.size as i64) as i32);
            l.v10 = l.a4;
            return Some(59);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v79 = (0_i64 as i128);
            l.v9 = (1_i64 != 0_i64);
            l.v47 = (0_i64 as i128);
            l.v50 = ((l.v49 as i64) as i128);
            l.v53 = ((l.v52 as i64) as i128);
            l.v37 = ((l.v36 as i64) as i128);
            l.v39 = ((l.v79 as i64) as i128);
            l.v41 = ((l.v40 as i64) as i128);
            l.v42 = ((l.v35 as i64) as i128);
            l.v43 = ((l.v34 as i64) as i128);
            l.v15 = l.v14;
            l.v21 = l.v20;
            return Some(28);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v5 = l.v15;
            l.v80 = ((l.v53 as i64) as i128);
            l.v81 = ((l.v50 as i64) as i128);
            l.v82 = ((l.v47 as i64) as i128);
            l.v83 = (0_i64 as i128);
            l.v84 = (0_i64 as i128);
            // __asm_ucomiss(v29, v83);
            l.v85 = ((l.v84 as i64) as i128);
            l.v86 = ((l.v82 as i64) as i128);
            l.v87 = ((l.v80 as i64) as i128);
            return Some(if ((l.v9 as i64) != 0_i64) { 29 } else { 30 });
        }
        29 => {
            l.v88 = (0_i64 as i128);
            l.v89 = (0_i64 as i128);
            l.v90 = (0_i64 as i128);
            l.v91 = (0_i64 as i128);
            l.v92 = (0_i64 as i128);
            l.v93 = (0_i64 as i128);
            l.v94 = (0_i64 as i128);
            l.v95 = (0_i64 as i128);
            l.v96 = (0_i64 as i128);
            l.v85 = (0_i64 as i128);
            l.v86 = ((l.v96 as i64) as i128);
            l.v87 = ((l.v94 as i64) as i128);
            return Some(30);
        }
        30 => {
            l.v97 = ((l.v19 as i64).wrapping_add(1_i64));
            // __asm_ucomiss_104(v31, v32);
            l.v6 = 0_i64;
            l.v98 = (0_i64 as i128);
            l.v99 = (l.v12.wrapping_add(l.v8));
            // __asm_movups(*(int128_t *)(v99 - 32), v98);
            // __asm_movups(*(int128_t *)(v99 - 16), v85);
            // *(char *)v99 = (char)v6;
            l.v44 = ((l.v85 as i64) as i128);
            l.v46 = ((l.v86 as i64) as i128);
            l.v48 = ((l.v81 as i64) as i128);
            l.v51 = ((l.v87 as i64) as i128);
            l.v38 = ((l.v98 as i64) as i128);
            l.v11 = (l.v12.wrapping_add(36_i64));
            l.v13 = l.v5;
            l.v18 = l.v97;
            return Some(if ((l.v4 as i64) == l.v97) { 31 } else { 45 });
        }
        31 => {
            return Some(if ((l.v4 as i64) >= 256204778801521550_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(57);
        }
        33 => {
            return Some(44);
        }
        34 => {
            l.v7 = (l.size as i64);
            l.size2 = 0_i64;
            l.v107 = ((l.size as i64) as i32);
            return Some(if (l.size2 != 0_i64) { 35 } else { 37 });
        }
        35 => {
            return Some(47);
        }
        36 => {
            return Some(43);
        }
        37 => {
            l.v110 = 0_i64;
            l.v111 = (0_i64 as i32);
            l.v104 = l.v5;
            l.v106 = 0_i64;
            l.v109 = ((l.size as i64) as i32);
            l.v101 = 0_i64;
            return Some(if ((l.v111 as i64) != 0_i64) { 38 } else { 40 });
        }
        38 => {
            return Some(61);
        }
        39 => {
            return Some(42);
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0x12da520 | source=crates/kr-ui/src/anim.rs:650 | blocks=40..63
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12da520_part1(l: &mut Locals12DA520, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            l.v103 = l.v5;
            l.v105 = 0_i64;
            l.v108 = ((l.size as i64) as i32);
            l.v100 = l.v7;
            l.v102 = l.v8;
            l.mem2 = l.v110;
            return Some(49);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(9);
        }
        46 => {
            return Some(47);
        }
        47 => {
            l.v103 = l.v5;
            l.v105 = l.v6;
            l.v108 = ((l.v107 as i64) as i32);
            l.v100 = l.v7;
            l.v102 = l.v8;
            l.mem2 = 0_i64;
            return Some(49);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v16 = l.v103;
            l.v22 = l.v105;
            l.v24 = ((l.v108 as i64) as i32);
            l.v10 = l.v100;
            return Some(if (l.mem2 != 0_i64) { 50 } else { 54 });
        }
        50 => {
            // *(int64_t *)mem2 = 1;
            // *(int64_t *)(mem2 + 8) = 1;
            l.v112 = l.v102;
            // memcpy: memcpy((int64_t *)(mem2 + 16), v112, (int32_t)v100);
            return Some(if ((l.v4 as i64) != 0_i64) { 51 } else { 52 });
        }
        51 => {
            // free(v112);
            return Some(52);
        }
        52 => {
            l._ret = l.mem2;
            return None;
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(59);
        }
        55 => {
            return Some(56);
        }
        56 => {
            panic!("allocation failed");
            return Some(57);
        }
        57 => {
            l._ret = 0_i64;
            return None;
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v104 = l.v16;
            l.v106 = l.v22;
            l.v109 = ((l.v24 as i64) as i32);
            l.v101 = 0_i64;
            return Some(61);
        }
        60 => {
            return Some(61);
        }
        61 => {
            panic!("allocation failed");
            l.v17 = l.v104;
            l.v23 = l.v106;
            l.v25 = ((l.v109 as i64) as i32);
            return Some(56);
        }
        62 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x12da520 | size=761B | source=crates/kr-ui/src/anim.rs:650
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_12da520(a1: i64, a2: u64, a3: i64, a4: i64) -> i64 {
    let mut l = Locals12DA520 {
        a1,
        a2,
        a3,
        a4,
        mem: Vec::new(),
        mem2: 0_i64,
        size: 0_i32,
        size2: 0_i64,
        v1: 0_i128,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i32,
        v108: 0_i32,
        v109: 0_i32,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i32,
        v112: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_u64,
        v2: 0_i128,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i32,
        v25: 0_i32,
        v26: 0_i128,
        v27: 0_i128,
        v28: 0_i128,
        v29: 0_i128,
        v3: 0_i64,
        v30: 0_i128,
        v31: 0_i128,
        v32: 0_i32,
        v33: 0_i64,
        v34: 0_i128,
        v35: 0_i128,
        v36: 0_i128,
        v37: 0_i128,
        v38: 0_i128,
        v39: 0_i128,
        v4: 0_u64,
        v40: 0_i128,
        v41: 0_i128,
        v42: 0_i128,
        v43: 0_i128,
        v44: 0_i128,
        v45: 0_i128,
        v46: 0_i128,
        v47: 0_i128,
        v48: 0_i128,
        v49: 0_i128,
        v5: 0_i64,
        v50: 0_i128,
        v51: 0_i128,
        v52: 0_i128,
        v53: 0_i128,
        v54: 0_i128,
        v55: 0_i128,
        v56: 0_i128,
        v57: 0_i128,
        v58: 0_i64,
        v59: 0_i128,
        v6: 0_i64,
        v60: 0_i128,
        v61: 0_i64,
        v62: 0_i128,
        v63: 0_i128,
        v64: 0_i128,
        v65: 0_i128,
        v66: 0_i64,
        v67: 0_i128,
        v68: 0_i128,
        v69: 0_i128,
        v7: 0_i64,
        v70: 0_i128,
        v71: 0_i64,
        v72: 0_i128,
        v73: 0_i128,
        v74: 0_i128,
        v75: 0_i128,
        v76: 0_i128,
        v77: 0_i128,
        v78: 0_i64,
        v79: 0_i128,
        v8: 0_i64,
        v80: 0_i128,
        v81: 0_i128,
        v82: 0_i128,
        v83: 0_i128,
        v84: 0_i128,
        v85: 0_i128,
        v86: 0_i128,
        v87: 0_i128,
        v88: 0_i128,
        v89: 0_i128,
        v9: false,
        v90: 0_i128,
        v91: 0_i128,
        v92: 0_i128,
        v93: 0_i128,
        v94: 0_i128,
        v95: 0_i128,
        v96: 0_i128,
        v97: 0_i64,
        v98: 0_i128,
        v99: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_12da520_part0(&mut l, _pc),
            1 => sub_12da520_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=retdec-exact | addr=0x12db200 | size=5073B | source=crates/kr-ui/src/anim.rs:691
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_12db200(a1: i64, a2: u64, a3: i64, a4: u64, a5: i64, a6: i64, a7: i64, a8: i64) -> i64 {
    let mut mem: Vec<u8> = Vec::new();
    let mut result: i64 = 0_i64;
    let mut size: i64 = 0_i64;
    let mut v1: i128 = 0_i128;
    let mut v2: i128 = 0_i128;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: u32 = 0_u32;
    v2 = ((v1 as i64) as i128);
    // __asm_movss_97(v1);
    v3 = 0_i64;
    if (v3 == 0_i64) {
        mem = vec![0u8; (16_i64 as usize).min(65536)];
        v5 = a3;
        v4 = 16_i64;
        if !mem.is_empty() {
            result = (mem.len() as i64);
            // *mem = 1;
            // *(int64_t *)(result + 8) = 1;
            // memcpy: memcpy((int64_t *)(result + 16), (int64_t *)8, 0);
            return result;
        }
    } else {
        size = 0_i64;
        if (0_i64 == 0_i64) {
            panic!("allocation failed");
            panic!("allocation failed");
        }
        if ((a2 as i64) != 0_i64) {
            v7 = (0_i64 as u32);
            return 0_i64;
        }
        if ((a4 as i64) != 0_i64) {
            // __asm_pxor(v2, v2);
            return 0_i64;
        }
        panic!("index out of bounds");
        v5 = 0_i64;
    }
    panic!("allocation failed");
    panic!("allocation failed");
    panic!("allocation failed");
    0_i64
}

// evidence=retdec-exact | addr=0x12da820 | size=2515B | source=crates/kr-ui/src/anim.rs:722
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_12da820(a1: i64, a2: u64, a3: i64, a4: u64, a5: i64, a6: i64, a7: i64, a8: i64) -> i64 {
    let mut mem: Vec<u8> = Vec::new();
    let mut mem2: Vec<u8> = Vec::new();
    let mut mem3: Vec<u8> = Vec::new();
    let mut mem4: Vec<u8> = Vec::new();
    let mut mem5: i64 = 0_i64;
    let mut mem6: i64 = 0_i64;
    let mut result: i64 = 0_i64;
    let mut result2: i64 = 0_i64;
    let mut result3: i64 = 0_i64;
    let mut result4: i64 = 0_i64;
    let mut result5: i64 = 0_i64;
    let mut size: i64 = 0_i64;
    let mut size2: i64 = 0_i64;
    let mut size3: i64 = 0_i64;
    let mut size4: i64 = 0_i64;
    let mut size5: i64 = 0_i64;
    let mut v1: i128 = 0_i128;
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
    let mut v2: i128 = 0_i128;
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
    let mut v36: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v40: i128 = 0_i128;
    let mut v41: i128 = 0_i128;
    let mut v42: i128 = 0_i128;
    let mut v43: i128 = 0_i128;
    let mut v44: i128 = 0_i128;
    let mut v47: i128 = 0_i128;
    let mut v48: i128 = 0_i128;
    let mut v49: i128 = 0_i128;
    let mut v5: i64 = 0_i64;
    let mut v50: i128 = 0_i128;
    let mut v51: i128 = 0_i128;
    let mut v52: i128 = 0_i128;
    let mut v55: i64 = 0_i64;
    let mut v56: i64 = 0_i64;
    let mut v57: i64 = 0_i64;
    let mut v58: i64 = 0_i64;
    let mut v59: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v60: i64 = 0_i64;
    let mut v61: i64 = 0_i64;
    let mut v62: i64 = 0_i64;
    let mut v63: u32 = 0_u32;
    let mut v64: i64 = 0_i64;
    let mut v65: i128 = 0_i128;
    let mut v66: i64 = 0_i64;
    let mut v67: i64 = 0_i64;
    let mut v68: i32 = 0_i32;
    let mut v69: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v70: i64 = 0_i64;
    let mut v71: i64 = 0_i64;
    let mut v72: i64 = 0_i64;
    let mut v73: i64 = 0_i64;
    let mut v74: u32 = 0_u32;
    let mut v75: i64 = 0_i64;
    let mut v76: i128 = 0_i128;
    let mut v77: i64 = 0_i64;
    let mut v78: i64 = 0_i64;
    let mut v79: i32 = 0_i32;
    let mut v8: i64 = 0_i64;
    let mut v80: i64 = 0_i64;
    let mut v81: i64 = 0_i64;
    let mut v82: i64 = 0_i64;
    let mut v83: i64 = 0_i64;
    let mut v84: i64 = 0_i64;
    let mut v85: i64 = 0_i64;
    let mut v86: i64 = 0_i64;
    let mut v87: i64 = 0_i64;
    let mut v88: i64 = 0_i64;
    let mut v89: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    let mut v90: i64 = 0_i64;
    let mut v91: i64 = 0_i64;
    let mut v92: i64 = 0_i64;
    let mut v93: i64 = 0_i64;
    let mut v94: i64 = 0_i64;
    let mut v95: i64 = 0_i64;
    let mut v96: i64 = 0_i64;
    let mut v97: i64 = 0_i64;
    let mut v98: i64 = 0_i64;
    let mut v99: i64 = 0_i64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Lab12db0af,
        Lab12db178,
        Lab12db0b8,
        Lab12db185,
        Lab12db19d,
        Lab12db1bb,
        Lab12db153,
        Lab12db0ed,
        Lab12db115,
        Lab12db1cc,
        Lab12daf77,
        Lab12db1d9,
        Lab12db11e,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                v2 = ((v1 as i64) as i128);
                v3 = 0_i64;
                if (v3 == 0_i64) {
                    mem = vec![0u8; (16_i64 as usize).min(65536)];
                    if !mem.is_empty() {
                        result = (mem.len() as i64);
                        // *mem = 1;
                        // *(int64_t *)(result + 8) = 1;
                        // memcpy: memcpy((int64_t *)(result + 16), (int64_t *)4, 0);
                        return result;
                    }
                    panic!("allocation failed");
                    v23 = (a4 as i64);
                    v30 = 0_i64;
                    v19 = 0_i64;
                    v14 = 0_i64;
                    size4 = 16_i64;
                    v5 = 4_i64;
                    v9 = 16_i64;
                    { _block = CfgBlock::Lab12db0af; continue; }
                } else {
                    v39 = 0_i64;
                    size = 0_i64;
                    mem2 = vec![0u8; (size as usize).min(65536)];
                    if mem2.is_empty() {
                        { _block = CfgBlock::Lab12db178; continue; }
                    } else {
                        result2 = (mem2.len() as i64);
                        v40 = (0_i64 as i128);
                        v41 = (0_i64 as i128);
                        v42 = (0_i64 as i128);
                        // __asm_movaps_93(__asm_shufps(v42, v42, 64));
                        // __asm_movaps_93(__asm_shufps(__asm_movaps(v41), v41, 0));
                        if ((a2 as i64) == 0_i64) {
                        } else {
                            // __asm_movss(*(int32_t *)a1);
                            v43 = (0_i64 as i128);
                            // __asm_movsd(*(int64_t *)(a1 + 8));
                            v44 = (0_i64 as i128);
                            // __asm_movaps_93(__asm_movsd(*(int64_t *)(a1 + 20)));
                            // __asm_movss(*(int32_t *)(a1 + 28));
                            if ((a4 as i64) == 0_i64) {
                                // __asm_xorps(v2, v2);
                                return result2;
                            }
                            // unsigned char v45 = *(char *)(a1 + 32);
                            // unsigned char v46 = *(char *)(a3 + 32);
                            v47 = (0_i64 as i128);
                            v48 = (0_i64 as i128);
                            v49 = (0_i64 as i128);
                            v50 = (0_i64 as i128);
                            v51 = (0_i64 as i128);
                            // __asm_movaps_93(__asm_movsd(*(int64_t *)(a3 + 8)));
                            v52 = (0_i64 as i128);
                            // __asm_movaps_93(__asm_movsd(*(int64_t *)(a3 + 20)));
                            // unsigned char v53 = v46 < 2 ? 9 : v46 - 2;
                            // __asm_movaps(v49);
                            // unsigned char v54 = v45 < 2 ? 9 : v45 - 2;
                            // __asm_movaps(v50);
                            // __asm_movaps(v51);
                            // __asm_movaps(v52);
                            // __asm_movaps(v47);
                            // __asm_movaps(v48);
                            if (0_i64 == 0_i64) {
                                return result2;
                            }
                            v55 = 0_i64;
                            // __asm_ucomiss(__asm_movss(0x3f000000), v41);
                            if (0_i64 > 0_i64) {
                                v36 = 0_i64;
                                v34 = v3;
                                v23 = 0_i64;
                                v30 = v55;
                                v19 = result2;
                                v14 = 0_i64;
                                size4 = 16_i64;
                                v5 = 4_i64;
                                v9 = 32_i64;
                                if ((a2 as i64) == 0_i64) {
                                    { _block = CfgBlock::Lab12db0af; continue; }
                                } else {
                                    v57 = 0_i64;
                                    size2 = 0_i64;
                                    mem3 = vec![0u8; (size2 as usize).min(65536)];
                                    v22 = v57;
                                    v29 = v55;
                                    v18 = size2;
                                    v13 = 32_i64;
                                    if mem3.is_empty() {
                                        { _block = CfgBlock::Lab12db1d9; continue; }
                                    } else {
                                        v58 = (mem3.len() as i64);
                                        v59 = 0_i64;
                                        v60 = v57;
                                        v61 = v55;
                                        if (size2 != 0_i64) {
                                            v62 = (v59.wrapping_add(a1));
                                            v63 = (0_i64 as u32);
                                            v64 = (v59.wrapping_add(v58));
                                            // *(int32_t *)(v64 + 32) = v63;
                                            v65 = (0_i64 as i128);
                                            // __asm_movups(*(int128_t *)(v64 + 16), __asm_movups_96(*(int128_t *)(v62 + 16)));
                                            // __asm_movups(*(int128_t *)v64, v65);
                                            v66 = (v59.wrapping_add(36_i64));
                                            v59 = v66;
                                            while (size2 != v66) {
                                                v62 = (v59.wrapping_add(a1));
                                                v63 = (0_i64 as u32);
                                                v64 = (v59.wrapping_add(v58));
                                                // *(int32_t *)(v64 + 32) = v63;
                                                v65 = (0_i64 as i128);
                                                // __asm_movups(*(int128_t *)(v64 + 16), __asm_movups_96(*(int128_t *)(v62 + 16)));
                                                // __asm_movups(*(int128_t *)v64, v65);
                                                v66 = (v59.wrapping_add(36_i64));
                                                v59 = v66;
                                            }
                                            v60 = v62;
                                            v61 = (v63 as i64);
                                        }
                                        v27 = v60;
                                        v16 = size2;
                                        v11 = 32_i64;
                                        if ((a2 as i64) < 256204778801521550_i64) {
                                            v67 = 0_i64;
                                            v36 = (a2 as i64);
                                            v34 = v3;
                                            v23 = v60;
                                            v30 = v61;
                                            v19 = result2;
                                            v14 = size2;
                                            size4 = v67;
                                            v5 = v58;
                                            v9 = 32_i64;
                                            if (v67 != 0_i64) {
                                                { _block = CfgBlock::Lab12db0af; continue; }
                                            } else {
                                                v56 = 0_i64;
                                                v68 = (0_i64 as i32);
                                                v21 = v60;
                                                v28 = 0_i64;
                                                v17 = size2;
                                                v4 = 0_i64;
                                                v12 = 32_i64;
                                                if ((v68 as i64) != 0_i64) {
                                                    { _block = CfgBlock::Lab12db1cc; continue; }
                                                } else {
                                                    v37 = (a2 as i64);
                                                    v35 = v3;
                                                    v24 = v60;
                                                    v31 = 0_i64;
                                                    v20 = result2;
                                                    v15 = size2;
                                                    v6 = v58;
                                                    v10 = 32_i64;
                                                    mem5 = v56;
                                                    { _block = CfgBlock::Lab12db0b8; continue; }
                                                }
                                            }
                                        } else {
                                            { _block = CfgBlock::Lab12db185; continue; }
                                        }
                                    }
                                }
                            } else {
                                size3 = 0_i64;
                                v25 = 0_i64;
                                v32 = v55;
                                size5 = 16_i64;
                                v7 = 4_i64;
                                if ((a4 as i64) == 0_i64) {
                                    { _block = CfgBlock::Lab12db115; continue; }
                                } else {
                                    mem4 = vec![0u8; (size3 as usize).min(65536)];
                                    if mem4.is_empty() {
                                    }
                                    v69 = (mem4.len() as i64);
                                    v70 = 0_i64;
                                    v71 = 0_i64;
                                    v72 = v55;
                                    if (size3 != 0_i64) {
                                        v73 = (v70.wrapping_add(a3));
                                        v74 = (0_i64 as u32);
                                        v75 = (v70.wrapping_add(v69));
                                        // *(int32_t *)(v75 + 32) = v74;
                                        v76 = (0_i64 as i128);
                                        // __asm_movups(*(int128_t *)(v75 + 16), __asm_movups_96(*(int128_t *)(v73 + 16)));
                                        // __asm_movups(*(int128_t *)v75, v76);
                                        v77 = (v70.wrapping_add(36_i64));
                                        v70 = v77;
                                        while (size3 != v77) {
                                            v73 = (v70.wrapping_add(a3));
                                            v74 = (0_i64 as u32);
                                            v75 = (v70.wrapping_add(v69));
                                            // *(int32_t *)(v75 + 32) = v74;
                                            v76 = (0_i64 as i128);
                                            // __asm_movups(*(int128_t *)(v75 + 16), __asm_movups_96(*(int128_t *)(v73 + 16)));
                                            // __asm_movups(*(int128_t *)v75, v76);
                                            v77 = (v70.wrapping_add(36_i64));
                                            v70 = v77;
                                        }
                                        v71 = v73;
                                        v72 = (v74 as i64);
                                    }
                                    v27 = v71;
                                    v16 = 0_i64;
                                    v11 = size3;
                                    if ((a4 as i64) < 256204778801521550_i64) {
                                        v78 = 0_i64;
                                        v25 = v71;
                                        v32 = v72;
                                        size5 = v78;
                                        v7 = v69;
                                        if (v78 != 0_i64) {
                                            { _block = CfgBlock::Lab12db115; continue; }
                                        } else {
                                            v56 = 0_i64;
                                            v79 = (0_i64 as i32);
                                            v21 = v71;
                                            v28 = 0_i64;
                                            v17 = 0_i64;
                                            v4 = 0_i64;
                                            v12 = size3;
                                            if ((v79 as i64) != 0_i64) {
                                                { _block = CfgBlock::Lab12db1cc; continue; }
                                            } else {
                                                v26 = v71;
                                                v33 = 0_i64;
                                                v8 = v69;
                                                mem6 = v56;
                                                { _block = CfgBlock::Lab12db11e; continue; }
                                            }
                                        }
                                    } else {
                                        { _block = CfgBlock::Lab12db185; continue; }
                                    }
                                }
                            }
                        }
                    }
                }
                _block = CfgBlock::Lab12db0af;
                continue;
            }
            CfgBlock::Lab12db0af => {
                v37 = v36;
                v35 = v34;
                v24 = v23;
                v31 = v30;
                v20 = v19;
                v15 = v14;
                v6 = v5;
                v10 = v9;
                mem5 = 0_i64;
                { _block = CfgBlock::Lab12db0b8; continue; }
                _block = CfgBlock::Lab12db178;
                continue;
            }
            CfgBlock::Lab12db178 => {
                panic!("allocation failed");
                v27 = (a4 as i64);
                v16 = v98;
                v11 = v99;
                { _block = CfgBlock::Lab12db185; continue; }
                _block = CfgBlock::Lab12db0b8;
                continue;
            }
            CfgBlock::Lab12db0b8 => {
                v80 = v24;
                v81 = v31;
                v82 = v15;
                v83 = v10;
                if (mem5 == 0_i64) {
                    { _block = CfgBlock::Lab12db19d; continue; }
                } else {
                    // *(int64_t *)mem5 = 1;
                    // *(int64_t *)(mem5 + 8) = 1;
                    v89 = v6;
                    // memcpy: memcpy((int64_t *)(mem5 + 16), v89, (int32_t)v15);
                    v84 = v89;
                    v87 = v35;
                    v85 = v20;
                    result5 = mem5;
                    v88 = v35;
                    v86 = v20;
                    result4 = mem5;
                    if (v37 == 0_i64) {
                        { _block = CfgBlock::Lab12db153; continue; }
                    } else {
                        { _block = CfgBlock::Lab12db0ed; continue; }
                    }
                }
                _block = CfgBlock::Lab12db185;
                continue;
            }
            CfgBlock::Lab12db185 => {
                // function_1724b0(&g43, 35, &g45);
                v80 = v27;
                v81 = 0_i64;
                v82 = v16;
                v83 = v11;
                { _block = CfgBlock::Lab12db19d; continue; }
                _block = CfgBlock::Lab12db19d;
                continue;
            }
            CfgBlock::Lab12db19d => {
                v90 = (v82.wrapping_add(20_i64));
                panic!("allocation failed");
                v91 = v80;
                v92 = v81;
                v93 = v90;
                v94 = v83;
                { _block = CfgBlock::Lab12db1bb; continue; }
                _block = CfgBlock::Lab12db1bb;
                continue;
            }
            CfgBlock::Lab12db1bb => {
                v95 = (v94.wrapping_add(20_i64));
                v21 = v91;
                v28 = v92;
                v17 = v93;
                v4 = 0_i64;
                v12 = v95;
                { _block = CfgBlock::Lab12db1cc; continue; }
                _block = CfgBlock::Lab12db153;
                continue;
            }
            CfgBlock::Lab12db153 => {
                result3 = result4;
                v97 = v86;
                if (v88 == 0_i64) {
                    return result4;
                }
                { _block = CfgBlock::Lab12daf77; continue; }
                _block = CfgBlock::Lab12db0ed;
                continue;
            }
            CfgBlock::Lab12db0ed => {
                // free(v84);
                result3 = result5;
                v97 = v85;
                if (v87 == 0_i64) {
                    return result5;
                }
                { _block = CfgBlock::Lab12daf77; continue; }
                _block = CfgBlock::Lab12db115;
                continue;
            }
            CfgBlock::Lab12db115 => {
                v26 = v25;
                v33 = v32;
                v8 = v7;
                mem6 = 0_i64;
                { _block = CfgBlock::Lab12db11e; continue; }
                _block = CfgBlock::Lab12db1cc;
                continue;
            }
            CfgBlock::Lab12db1cc => {
                panic!("allocation failed");
                v22 = v21;
                v29 = v28;
                v18 = v17;
                v13 = v12;
                { _block = CfgBlock::Lab12db1d9; continue; }
                _block = CfgBlock::Lab12daf77;
                continue;
            }
            CfgBlock::Lab12daf77 => {
                // free((int64_t *)v97);
                return result3;
                _block = CfgBlock::Lab12db1d9;
                continue;
            }
            CfgBlock::Lab12db1d9 => {
                panic!("allocation failed");
                panic!("allocation failed");
                _block = CfgBlock::Lab12db11e;
                continue;
            }
            CfgBlock::Lab12db11e => {
                v91 = v26;
                v92 = v33;
                v93 = 0_i64;
                v94 = size3;
                if (mem6 == 0_i64) {
                    { _block = CfgBlock::Lab12db1bb; continue; }
                } else {
                    // *(int64_t *)mem6 = 1;
                    // *(int64_t *)(mem6 + 8) = 1;
                    v96 = v8;
                    // memcpy: memcpy((int64_t *)(mem6 + 16), v96, (int32_t)size3);
                    v84 = v96;
                    v87 = v3;
                    v85 = result2;
                    result5 = mem6;
                    v88 = v3;
                    v86 = result2;
                    result4 = mem6;
                    if ((a4 as i64) != 0_i64) {
                        { _block = CfgBlock::Lab12db0ed; continue; }
                    } else {
                        { _block = CfgBlock::Lab12db153; continue; }
                    }
                }
                break;
            }
        }
    }
    0_i64
}

// evidence=retdec-exact | addr=0x12d7e00 | size=7919B | source=crates/kr-ui/src/anim.rs:846
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_12d7e00(a1: u64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64, a7: i64) -> i64 {
    let mut v1: i128 = 0_i128;
    let mut v2: i128 = 0_i128;
    let mut v3: i64 = 0_i64;
    let mut v4: i32 = 0_i32;
    v2 = (0_i64 as i128);
    v3 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (a1 as i64).wrapping_rem(_d) } }).wrapping_add(4294967294_i64));
    if (v3 < 194_i64) {
        v4 = (0_i64 as i32);
        return 0_i64;
    }
    // __asm_ucomiss(__asm_movss(0x3f000000), v2);
    return 0_i64;
    0_i64
}

// evidence=retdec-exact | addr=0x12a16a0 | size=265B | source=crates/kr-ui/src/anim.rs:1002
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_12a16a0(a1: u64, a2: i64, a3: i64) -> i64 {
    let mut v1: u64 = 0_u64;
    let mut v10: u32 = 0_u32;
    let mut v11: u32 = 0_u32;
    let mut v12: i64 = 0_i64;
    let mut v13: i32 = 0_i32;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: u32 = 0_u32;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v1 = (0_i64 as u64);
                _pc = if ((v1 as i64) <= (a1 as i64)) { 1 } else { 3 };
            }
            1 => {
                return 0_i64;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v2 = 0_i64;
                v3 = ((a1 as i64).wrapping_add(1_i64));
                v4 = (a1 as i64);
                // *v4 = v3;
                _pc = if ((v3.wrapping_sub(v2)) == 1_i64) { 4 } else { 6 };
            }
            4 => {
                panic!("index out of bounds");
            }
            5 => {
                _pc = 6;
            }
            6 => {
                v7 = v3;
                v8 = 0_i64;
                _pc = 7;
            }
            7 => {
                _pc = if true { 8 } else { 25 };
            }
            8 => {
                _pc = 9;
            }
            9 => {
                v12 = (v8.wrapping_add(a2));
                v11 = (0_i64 as u32);
                v13 = ((0_i64.wrapping_sub(4_i64)) as i32);
                v14 = (v8.wrapping_add(a3));
                v10 = (0_i64 as u32);
                _pc = if ((v13 as i64) != (0_i64.wrapping_sub(4_i64))) { 10 } else { 12 };
            }
            10 => {
                _pc = 27;
            }
            11 => {
                _pc = 24;
            }
            12 => {
                v15 = (v10 as i64);
                v9 = v15;
                _pc = if ((v13 as i64) != 1_i64) { 13 } else { 15 };
            }
            13 => {
                _pc = 32;
            }
            14 => {
                _pc = 23;
            }
            15 => {
                _pc = if ((v11 as i64) != (v10 as i64)) { 16 } else { 18 };
            }
            16 => {
                _pc = 27;
            }
            17 => {
                _pc = 22;
            }
            18 => {
                v9 = v15;
                _pc = if ((v11 as i64) == 3_i64) { 19 } else { 20 };
            }
            19 => {
                // function_128a1d0(*(int64_t *)v12 + 16, *(int64_t *)v14 + 16);
                v9 = v15;
                _pc = 20;
            }
            20 => {
                _pc = 32;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                _pc = 7;
            }
            25 => {
                return 0_i64;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                v16 = (((v10 as i64) | (v11 as i64)) as u32);
                v9 = (v16 as i64);
                _pc = if ((v16 as i64) >= 4_i64) { 28 } else { 30 };
            }
            28 => {
                return 0_i64;
            }
            29 => {
                _pc = 30;
            }
            30 => {
                _pc = 32;
            }
            31 => {
                _pc = 32;
            }
            32 => {
                _pc = if (v7 == (v1 as i64)) { 33 } else { 35 };
            }
            33 => {
                return 0_i64;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                // v7++;
                // *v4 = v7;
                // v8 += 16;
                v5 = v9;
                _pc = if ((v7.wrapping_sub(v2)) == 1_i64) { 36 } else { 38 };
            }
            36 => {
                panic!("index out of bounds");
            }
            37 => {
                _pc = 38;
            }
            38 => {
                _pc = 9;
            }
            39 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0x1299d80 | source=crates/kr-ui/src/anim.rs:? | blocks=806 | chunks=21
#[allow(dead_code)]
struct Locals1299D80 {
    _r9: i64,
    a1: i64,
    a2: u32,
    a3: i64,
    a4: i64,
    a5: i64,
    a7: f64,
    i: i64,
    j: i64,
    k: i64,
    ptr: i64,
    si128: i128,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i64,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: u64,
    v116: i128,
    v118: i64,
    v119: i32,
    v12: i64,
    v120: u64,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: i128,
    v128: i64,
    v129: i64,
    v130: i128,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: i64,
    v135: i8,
    v136: i64,
    v137: i128,
    v138: i8,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: i64,
    v143: i64,
    v144: i64,
    v145: i128,
    v146: i128,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: u64,
    v150: i64,
    v151: i64,
    v152: i64,
    v153: i64,
    v154: i64,
    v155: i64,
    v156: bool,
    v158: u64,
    v159: i64,
    v16: i64,
    v160: i64,
    v161: i128,
    v162: i128,
    v164: u64,
    v165: i128,
    v166: i64,
    v167: u32,
    v168: i64,
    v169: i8,
    v17: i64,
    v170: i8,
    v171: i64,
    v172: i64,
    v173: i64,
    v174: i64,
    v175: u64,
    v176: i64,
    v178: i64,
    v179: i64,
    v18: i128,
    v180: i64,
    v181: i64,
    v182: i64,
    v183: u32,
    v184: i64,
    v185: i64,
    v186: i64,
    v187: f64,
    v188: i64,
    v189: f64,
    v19: i128,
    v190: f32,
    v191: f64,
    v192: i64,
    v193: i64,
    v194: i64,
    v195: i64,
    v196: i64,
    v197: i64,
    v198: i64,
    v199: i64,
    v200: i64,
    v201: i64,
    v202: i64,
    v203: i128,
    v204: i64,
    v205: i64,
    v206: i64,
    v207: i64,
    v208: i64,
    v21: u64,
    v210: i64,
    v211: i64,
    v212: i64,
    v213: i64,
    v214: i64,
    v215: i64,
    v216: i64,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: i128,
    v220: i64,
    v221: i128,
    v222: i64,
    v24: u64,
    v25: i64,
    v26: u64,
    v27: i64,
    v28: u16,
    v31: i8,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: bool,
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
    v46: u64,
    v47: i64,
    v48: u16,
    v49: u64,
    v50: i64,
    v51: u64,
    v52: i64,
    v53: i64,
    v54: u64,
    v55: i64,
    v56: i64,
    v57: u32,
    v58: i32,
    v59: u32,
    v60: i32,
    v61: i32,
    v62: i32,
    v63: i32,
    v64: i32,
    v65: i32,
    v66: i32,
    v67: i32,
    v68: i32,
    v69: i32,
    v70: i32,
    v71: i32,
    v72: i32,
    v73: i32,
    v74: i32,
    v75: i32,
    v76: i32,
    v77: i32,
    v78: i32,
    v79: i32,
    v80: i32,
    v81: i32,
    v82: i32,
    v83: i32,
    v84: i32,
    v85: i32,
    v86: i32,
    v87: i32,
    v88: i32,
    v89: i64,
    v90: u64,
    v91: i64,
    v92: i64,
    v93: u64,
    v94: i128,
    v95: i128,
    v96: i128,
    v97: i64,
    v98: f32,
    v99: i64,
    _ret: i64,
}

// split-helper 1/21 | addr=0x1299d80 | source=crates/kr-ui/src/anim.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1299d80_part0(l: &mut Locals1299D80, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            return Some(if (0_i64 == 1_i64) { 1 } else { 2 });
        }
        1 => {
            l.v10 = (0_i64.wrapping_sub(560_i64));
            return Some(5);
        }
        2 => {
            l.v166 = l.a1;
            l.v167 = ((l.a2 as i64) as u32);
            l.v10 = 0_i64;
            l.a2 = ((l.v167 as i64) as u32);
            l.a1 = l.v166;
            return Some(if (l.v10 == 0_i64) { 3 } else { 4 });
        }
        3 => {
            // sub_225610(&stru_324EFB8, v167);
            return Some(4);
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v11 = 0_i64;
            l.v12 = 0_i64;
            // *v11 = v12 + 1;
            return Some(if (l.v12 == -1_i64) { 6 } else { 8 });
        }
        6 => {
            return Some(627);
        }
        7 => {
            return Some(8);
        }
        8 => {
            // HIDWORD(_R10) = -248153366;
            // *v11 = v12;
            l.v183 = ((l.a2 as i64) as u32);
            l.v14 = (l.a2 as i64);
            return Some(if ((0_i64 == 0_i64) && (0_i64 == 0_i64)) { 9 } else { 32 });
        }
        9 => {
            return Some(if (0_i64 == 0_i64) { 10 } else { 12 });
        }
        10 => {
            l._ret = l.a4;
            return None;
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v158 = ((((-1065810590584100411_i64.wrapping_mul((l.a2 as i64))) as u64).rotate_left(26_i64 as u32) as i64) as u64);
            l.v159 = 0_i64;
            l.v160 = 0_i64;
            l.v161 = (0_i64 as i128);
            l.v162 = (0_i64 as i128);
            return Some(13);
        }
        13 => {
            return Some(if true { 14 } else { 22 });
        }
        14 => {
            l.v164 = ((l.v160 & (l.v158 as i64)) as u64);
            l.v165 = (0_i64 as i128);
            l._r9 = 0_i64;
            return Some(if (l._r9 != 0_i64) { 15 } else { 17 });
        }
        15 => {
            return Some(22);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(if (0_i64 != 0_i64) { 19 } else { 21 });
        }
        19 => {
            l._ret = l.a4;
            return None;
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v158 = ((l.i.wrapping_add(((l.v164 as i64).wrapping_add(16_i64)))) as u64);
            return Some(13);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(if true { 24 } else { 31 });
        }
        24 => {
            // __asm { tzcnt   r10d, r9d }
            return Some(if ((l.v183 as i64) == 0_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(31);
        }
        26 => {
            return Some(27);
        }
        27 => {
            // _R10 = (unsigned int)(_R9 - 1);
            // LOWORD(_R10) = _R9 & (_R9 - 1);
            l._r9 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 28 } else { 30 });
        }
        28 => {
            return Some(18);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(23);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v219 = (l.a1.wrapping_add(12_i64));
            l.v15 = ((((-1065810590584100411_i64.wrapping_mul(l.v14)) as u64).rotate_left(26_i64 as u32) as i64) as u64);
            l.v16 = 0_i64;
            l.v17 = 0_i64;
            l.v18 = (0_i64 as i128);
            l.v19 = (0_i64 as i128);
            return Some(33);
        }
        33 => {
            return Some(if true { 34 } else { 42 });
        }
        34 => {
            l.v21 = ((l.v17 & (l.v15 as i64)) as u64);
            l.v22 = (0_i64 as i128);
            // _R8D = _mm_movemask_epi8(_mm_cmpeq_epi8(v22, v19));
            return Some(if (0_i64 != 0_i64) { 35 } else { 37 });
        }
        35 => {
            return Some(42);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(if (0_i64 != 0_i64) { 39 } else { 41 });
        }
        39 => {
            return Some(55);
        }
        _ => None,
    }
}

// split-helper 2/21 | addr=0x1299d80 | source=crates/kr-ui/src/anim.rs:? | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1299d80_part1(l: &mut Locals1299D80, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v15 = ((l.j.wrapping_add(((l.v21 as i64).wrapping_add(16_i64)))) as u64);
            return Some(33);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(if true { 44 } else { 51 });
        }
        44 => {
            // __asm { tzcnt   r9d, r8d }
            l.v24 = ((l.v17 & ((l.v21 as i64).wrapping_add(l._r9))) as u64);
            return Some(if ((l.v183 as i64) == 0_i64) { 45 } else { 47 });
        }
        45 => {
            return Some(51);
        }
        46 => {
            return Some(47);
        }
        47 => {
            l._r9 = (0_i64.wrapping_sub(1_i64));
            l._r9 = (((l._r9 as i64) & !0xFFFF_i64) | ((0_i64 & (0_i64.wrapping_sub(1_i64))) & 0xFFFF_i64));
            // _R8D = _R9;
            return Some(if (l._r9 == 0_i64) { 48 } else { 50 });
        }
        48 => {
            return Some(38);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(43);
        }
        51 => {
            l.v25 = (l.v16.wrapping_sub((72_i64.wrapping_mul((l.v24 as i64)))));
            l.v26 = ((-8198552921648689607_i64.wrapping_mul(((72_i64.wrapping_mul((l.v24 as i64))).wrapping_shr((3_i64 as u32))))) as u64);
            l.v27 = (l.v17 & ((l.v26 as i64).wrapping_sub(16_i64)));
            // _BitScanReverse(&v28, _mm_movemask_epi8(_mm_cmpeq_epi8(_mm_loadu_si128((const __m128i *)(v16 + v27)), (__m128i)-1LL)));
            // _R9D = _mm_movemask_epi8( _mm_cmpeq_epi8( _mm_loadu_si128((const __m128i *)(v16 - 0x71C71C71C71C71C7LL * ((__int64)(72 * v24) >> 3))), (_...
            // __asm { tzcnt   r9d, r9d }
            l.v31 = (128_i64 as i8);
            return Some(if ((((l.v28 as i64) ^ 15_i64).wrapping_add(0_i64)) <= 15_i64) { 52 } else { 53 });
        }
        52 => {
            // ++a1[14];
            l.v31 = (-1_i64 as i8);
            return Some(53);
        }
        53 => {
            // *(_BYTE *)(v16 + v26) = v31;
            // *(_BYTE *)(v16 + v27 + 16) = v31;
            // --a1[15];
            l.v32 = 0_i64;
            return Some(if (l.v32 == -1_i64) { 54 } else { 60 });
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v35 = (0_i64 != 0_i64);
            return Some(if ((l.v35 as i64) != 0_i64) { 56 } else { 58 });
        }
        56 => {
            return Some(627);
        }
        57 => {
            return Some(58);
        }
        58 => {
            // BYTE6(v202) = 0;
            // v201[1] = a4;
            // *(_QWORD *)v200 = 0;
            // *(_QWORD *)&v200[8] = 8;
            // *(_OWORD *)&v200[16] = 0;
            // *(_QWORD *)&v200[32] = 8;
            // v201[0] = nullptr;
            // WORD2(v202) = 0;
            l.v202 = (((l.v202 as i64) & !0xFFFF_FFFF_i64) | (-1_i64 & 0xFFFF_FFFF_i64));
            return Some(64);
        }
        59 => {
            return Some(60);
        }
        60 => {
            // *(__m128i *)&v200[8] = _mm_loadu_si128((const __m128i *)(v25 - 56));
            l.v202 = 0_i64;
            // *(__m128i *)v201 = _mm_loadu_si128((const __m128i *)(v25 - 24));
            // *(__m128i *)&v200[24] = _mm_loadu_si128((const __m128i *)(v25 - 40));
            // *(_QWORD *)v200 = v32;
            return Some(if ((0_i64 != 0_i64) || (0_i64 != 0_i64)) { 61 } else { 63 });
        }
        61 => {
            l.v33 = 0_i64;
            l.v34 = l.a3;
            return Some(68);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v34 = l.a3;
            l.v35 = (0_i64 != 0_i64);
            l.v33 = l.a3;
            return Some(if ((l.v35 as i64) != 0_i64) { 65 } else { 67 });
        }
        65 => {
            return Some(627);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(68);
        }
        68 => {
            l.v212 = l.a5;
            l.v195 = l.a4;
            l.v168 = l.v33;
            return Some(if (l.v34 != l.v11) { 69 } else { 681 });
        }
        69 => {
            l.v36 = 0_i64;
            return Some(if (l.v36 != 0_i64) { 70 } else { 680 });
        }
        70 => {
            l.v37 = 0_i64;
            l.v38 = (l.v37.wrapping_add(((32_i64.wrapping_mul(l.v36)).wrapping_add(16_i64))));
            l.v39 = (l.v37.wrapping_add(16_i64));
            l.v40 = (l.v34.wrapping_add(2_i64));
            l.v196 = (l.a4.wrapping_add(2_i64));
            l.v193 = (l.v33.wrapping_add(936_i64));
            l.v188 = (l.a4.wrapping_add(117_i64));
            l.v186 = (l.v33.wrapping_add(776_i64));
            l.v184 = (l.a4.wrapping_add(97_i64));
            l.v171 = l.v40;
            l.v213 = l.v38;
            return Some(71);
        }
        71 => {
            return Some(if (0_i64 > 0_i64) { 72 } else { 678 });
        }
        72 => {
            l.v190 = (0_i64 as f32);
            l.v41 = l.v40;
            l.v178 = l.v39;
            // sub_129F820(&v203, *(unsigned int *)(v39 + 28));
            l.v42 = 0_i64;
            l.v43 = 0_i64;
            return Some(if (0_i64 >= 5_i64) { 73 } else { 74 });
        }
        73 => {
            l.v42 = 0_i64;
            return Some(74);
        }
        74 => {
            l.v43 = (((l.v43 as i64) & !0xFF_i64) | (0_i64 & 0xFF_i64));
            // v203.m128i_i64[v43 + 1] = 0;
            l.v175 = (0_i64 as u64);
            // *(_QWORD *)v210 = v204[0].m128i_i64[0];
            // *(__m128i *)ptr = v203;
            // *(_QWORD *)&v210[16] = v42;
            l.v40 = l.v41;
            return Some(if (l.v42 != 0_i64) { 75 } else { 674 });
        }
        75 => {
            l.v181 = l.ptr;
            return Some(if (0_i64 >= 5_i64) { 76 } else { 77 });
        }
        76 => {
            l.v181 = 0_i64;
            return Some(77);
        }
        77 => {
            l.v191 = ((l.v190 as i64) as f64);
            l.v44 = 0_i64;
            l.v198 = l.v42;
            return Some(78);
        }
        78 => {
            return Some(if true { 79 } else { 633 });
        }
        79 => {
            l.v47 = 0_i64;
            // *(_QWORD *)&v210[8] = v44;
            l.v48 = (0_i64 as u16);
            return Some(if ((0_i64 & 1_i64) == 0_i64) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/21 | addr=0x1299d80 | source=crates/kr-ui/src/anim.rs:? | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1299d80_part2(l: &mut Locals1299D80, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(629);
        }
        81 => {
            return Some(82);
        }
        82 => {
            l.v49 = (0_i64 as u64);
            return Some(if (0_i64 == 0_i64) { 83 } else { 88 });
        }
        83 => {
            l.v49 = (0_i64 as u64);
            l.v52 = ((l.v48 as i64).wrapping_sub(2_i64));
            return Some(if (l.v52 <= 75_i64) { 84 } else { 86 });
        }
        84 => {
            return Some(122);
        }
        85 => {
            return Some(86);
        }
        86 => {
            return Some(619);
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.v50 = 0_i64;
            return Some(if (0_i64 < 0_i64) { 89 } else { 91 });
        }
        89 => {
            return Some(633);
        }
        90 => {
            return Some(91);
        }
        91 => {
            l.v53 = 0_i64;
            l.v51 = (0_i64 as u64);
            return Some(92);
        }
        92 => {
            return Some(if (0_i64 == (l.v48 as i64)) { 93 } else { 98 });
        }
        93 => {
            l.v55 = (0_i64.wrapping_add(l.v53));
            l.v35 = (0_i64 != 0_i64);
            return Some(if ((l.v35 as i64) != 0_i64) { 94 } else { 96 });
        }
        94 => {
            return Some(642);
        }
        95 => {
            return Some(96);
        }
        96 => {
            return Some(644);
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v54 = (((l.v51 as i64).wrapping_shl((6_i64 as u32))) as u64);
            return Some(if (0_i64 == (l.v48 as i64)) { 99 } else { 104 });
        }
        99 => {
            l.v55 = (0_i64.wrapping_add(((l.v54 as i64).wrapping_add(64_i64))));
            l.v51 = (l.v51 as i64).wrapping_add(1_i64) as u64;
            l.v35 = (0_i64 != 0_i64);
            return Some(if ((l.v35 as i64) != 0_i64) { 100 } else { 102 });
        }
        100 => {
            return Some(642);
        }
        101 => {
            return Some(102);
        }
        102 => {
            return Some(644);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(if (0_i64 == (l.v48 as i64)) { 105 } else { 110 });
        }
        105 => {
            l.v55 = (0_i64.wrapping_add(((l.v54 as i64).wrapping_add(128_i64))));
            l.v51 = ((l.v51 as i64).wrapping_add(2_i64) as u64);
            l.v35 = (0_i64 != 0_i64);
            return Some(if ((l.v35 as i64) != 0_i64) { 106 } else { 108 });
        }
        106 => {
            return Some(642);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(644);
        }
        109 => {
            return Some(110);
        }
        110 => {
            return Some(if (0_i64 == (l.v48 as i64)) { 111 } else { 116 });
        }
        111 => {
            l.v55 = (0_i64.wrapping_add(((l.v54 as i64).wrapping_add(192_i64))));
            l.v51 = ((l.v51 as i64).wrapping_add(3_i64) as u64);
            l.v35 = (0_i64 != 0_i64);
            return Some(if ((l.v35 as i64) != 0_i64) { 112 } else { 114 });
        }
        112 => {
            return Some(642);
        }
        113 => {
            return Some(114);
        }
        114 => {
            return Some(644);
        }
        115 => {
            return Some(116);
        }
        116 => {
            l.v51 = ((l.v51 as i64).wrapping_add(4_i64) as u64);
            l.v53 = (l.v53 as i64).wrapping_add(256_i64);
            return Some(if (((0_i64 & -4_i64).wrapping_shl((6_i64 as u32))) != l.v53) { 92 } else { 117 });
        }
        117 => {
            return Some(if ((0_i64 & 3_i64) != 0_i64) { 118 } else { 120 });
        }
        118 => {
            return Some(634);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/21 | addr=0x1299d80 | source=crates/kr-ui/src/anim.rs:? | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1299d80_part3(l: &mut Locals1299D80, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            l.a4 = l.v195;
            l.v52 = ((l.v48 as i64).wrapping_sub(2_i64));
            return Some(122);
        }
        122 => {
            return Some(match l.v52 {
                0_i64 => 124, /* unrecovered variant at 0x1299d80 */
                1_i64 => 156, /* unrecovered variant at 0x1299d80 */
                2_i64 => 188, /* unrecovered variant at 0x1299d80 */
                3_i64 => 220, /* unrecovered variant at 0x1299d80 */
                4_i64 => 252, /* unrecovered variant at 0x1299d80 */
                5_i64 => 257, /* unrecovered variant at 0x1299d80 */
                6_i64 => 289, /* unrecovered variant at 0x1299d80 */
                7_i64 => 321, /* unrecovered variant at 0x1299d80 */
                8_i64 => 353, /* unrecovered variant at 0x1299d80 */
                9_i64 => 385, /* unrecovered variant at 0x1299d80 */
                10_i64 => 417, /* unrecovered variant at 0x1299d80 */
                15_i64 => 449, /* unrecovered variant at 0x1299d80 */
                16_i64 => 454, /* unrecovered variant at 0x1299d80 */
                17_i64 => 486, /* unrecovered variant at 0x1299d80 */
                18_i64 => 518, /* unrecovered variant at 0x1299d80 */
                19_i64 => 550, /* unrecovered variant at 0x1299d80 */
                75_i64 => 582, /* unrecovered variant at 0x1299d80 */
                _ => 614, /* unrecovered default arm at 0x1299d80 */
            });
        }
        123 => {
            return Some(124);
        }
        124 => {
            l.v57 = (0_i64 as u32);
            l.v58 = ((0_i64.wrapping_sub(4_i64)) as i32);
            return Some(if (0_i64 < 4_i64) { 125 } else { 126 });
        }
        125 => {
            l.v58 = (1_i64 as i32);
            return Some(126);
        }
        126 => {
            l.v59 = (0_i64 as u32);
            l.v60 = ((0_i64.wrapping_sub(4_i64)) as i32);
            return Some(if (0_i64 < 4_i64) { 127 } else { 128 });
        }
        127 => {
            l.v60 = (1_i64 as i32);
            return Some(128);
        }
        128 => {
            return Some(if ((l.v58 as i64) != (l.v60 as i64)) { 129 } else { 131 });
        }
        129 => {
            return Some(616);
        }
        130 => {
            return Some(131);
        }
        131 => {
            return Some(if ((l.v58 as i64) != 1_i64) { 132 } else { 134 });
        }
        132 => {
            return Some(619);
        }
        133 => {
            return Some(134);
        }
        134 => {
            return Some(if ((l.v57 as i64) == (l.v59 as i64)) { 135 } else { 154 });
        }
        135 => {
            return Some(match (l.v57 as i64) {
                0_i64 => 137, /* unrecovered variant at 0x1299d80 */
                1_i64 => 138, /* unrecovered variant at 0x1299d80 */
                2_i64 => 143, /* unrecovered variant at 0x1299d80 */
                3_i64 => 148, /* unrecovered variant at 0x1299d80 */
                _ => 153, /* unrecovered default arm at 0x1299d80 */
            });
        }
        136 => {
            return Some(137);
        }
        137 => {
            return Some(138);
        }
        138 => {
            return Some(if (0_i64 == 0_i64) { 139 } else { 141 });
        }
        139 => {
            return Some(619);
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(617);
        }
        142 => {
            return Some(143);
        }
        143 => {
            return Some(if ((0_i64 == 0_i64) && (0_i64 == 0_i64)) { 144 } else { 146 });
        }
        144 => {
            return Some(619);
        }
        145 => {
            return Some(146);
        }
        146 => {
            return Some(617);
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(if (0_i64 != 0_i64) { 149 } else { 151 });
        }
        149 => {
            return Some(619);
        }
        150 => {
            return Some(151);
        }
        151 => {
            return Some(617);
        }
        152 => {
            return Some(153);
        }
        153 => {
            return Some(154);
        }
        154 => {
            return Some(616);
        }
        155 => {
            return Some(156);
        }
        156 => {
            l.v57 = (0_i64 as u32);
            l.v67 = (((l.v57 as i64).wrapping_sub(4_i64)) as i32);
            return Some(if ((l.v57 as i64) < 4_i64) { 157 } else { 158 });
        }
        157 => {
            l.v67 = (1_i64 as i32);
            return Some(158);
        }
        158 => {
            l.v59 = (0_i64 as u32);
            l.v68 = (((l.v59 as i64).wrapping_sub(4_i64)) as i32);
            return Some(if ((l.v59 as i64) < 4_i64) { 159 } else { 160 });
        }
        159 => {
            l.v68 = (1_i64 as i32);
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/21 | addr=0x1299d80 | source=crates/kr-ui/src/anim.rs:? | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1299d80_part4(l: &mut Locals1299D80, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(if ((l.v67 as i64) != (l.v68 as i64)) { 161 } else { 163 });
        }
        161 => {
            return Some(616);
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(if ((l.v67 as i64) != 1_i64) { 164 } else { 166 });
        }
        164 => {
            return Some(619);
        }
        165 => {
            return Some(166);
        }
        166 => {
            return Some(if ((l.v57 as i64) == (l.v59 as i64)) { 167 } else { 186 });
        }
        167 => {
            return Some(match (l.v57 as i64) {
                0_i64 => 169, /* unrecovered variant at 0x1299d80 */
                1_i64 => 170, /* unrecovered variant at 0x1299d80 */
                2_i64 => 175, /* unrecovered variant at 0x1299d80 */
                3_i64 => 180, /* unrecovered variant at 0x1299d80 */
                _ => 185, /* unrecovered default arm at 0x1299d80 */
            });
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(170);
        }
        170 => {
            return Some(if (0_i64 == 0_i64) { 171 } else { 173 });
        }
        171 => {
            return Some(619);
        }
        172 => {
            return Some(173);
        }
        173 => {
            return Some(617);
        }
        174 => {
            return Some(175);
        }
        175 => {
            return Some(if ((0_i64 == 0_i64) && (0_i64 == 0_i64)) { 176 } else { 178 });
        }
        176 => {
            return Some(619);
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(617);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(if (0_i64 != 0_i64) { 181 } else { 183 });
        }
        181 => {
            return Some(619);
        }
        182 => {
            return Some(183);
        }
        183 => {
            return Some(617);
        }
        184 => {
            return Some(185);
        }
        185 => {
            return Some(186);
        }
        186 => {
            return Some(616);
        }
        187 => {
            return Some(188);
        }
        188 => {
            l.v57 = (0_i64 as u32);
            l.v73 = (((l.v57 as i64).wrapping_sub(4_i64)) as i32);
            return Some(if ((l.v57 as i64) < 4_i64) { 189 } else { 190 });
        }
        189 => {
            l.v73 = (1_i64 as i32);
            return Some(190);
        }
        190 => {
            l.v59 = (0_i64 as u32);
            l.v74 = (((l.v59 as i64).wrapping_sub(4_i64)) as i32);
            return Some(if ((l.v59 as i64) < 4_i64) { 191 } else { 192 });
        }
        191 => {
            l.v74 = (1_i64 as i32);
            return Some(192);
        }
        192 => {
            return Some(if ((l.v73 as i64) != (l.v74 as i64)) { 193 } else { 195 });
        }
        193 => {
            return Some(616);
        }
        194 => {
            return Some(195);
        }
        195 => {
            return Some(if ((l.v73 as i64) != 1_i64) { 196 } else { 198 });
        }
        196 => {
            return Some(619);
        }
        197 => {
            return Some(198);
        }
        198 => {
            return Some(if ((l.v57 as i64) == (l.v59 as i64)) { 199 } else { 218 });
        }
        199 => {
            return Some(match (l.v57 as i64) {
                0_i64 => 201, /* unrecovered variant at 0x1299d80 */
                1_i64 => 202, /* unrecovered variant at 0x1299d80 */
                2_i64 => 207, /* unrecovered variant at 0x1299d80 */
                3_i64 => 212, /* unrecovered variant at 0x1299d80 */
                _ => 217, /* unrecovered default arm at 0x1299d80 */
            });
        }
        _ => None,
    }
}

// split-helper 6/21 | addr=0x1299d80 | source=crates/kr-ui/src/anim.rs:? | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1299d80_part5(l: &mut Locals1299D80, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            return Some(202);
        }
        202 => {
            return Some(if (0_i64 == 0_i64) { 203 } else { 205 });
        }
        203 => {
            return Some(619);
        }
        204 => {
            return Some(205);
        }
        205 => {
            return Some(617);
        }
        206 => {
            return Some(207);
        }
        207 => {
            return Some(if ((0_i64 == 0_i64) && (0_i64 == 0_i64)) { 208 } else { 210 });
        }
        208 => {
            return Some(619);
        }
        209 => {
            return Some(210);
        }
        210 => {
            return Some(617);
        }
        211 => {
            return Some(212);
        }
        212 => {
            return Some(if (0_i64 != 0_i64) { 213 } else { 215 });
        }
        213 => {
            return Some(619);
        }
        214 => {
            return Some(215);
        }
        215 => {
            return Some(617);
        }
        216 => {
            return Some(217);
        }
        217 => {
            return Some(218);
        }
        218 => {
            return Some(616);
        }
        219 => {
            return Some(220);
        }
        220 => {
            l.v57 = (0_i64 as u32);
            l.v71 = (((l.v57 as i64).wrapping_sub(4_i64)) as i32);
            return Some(if ((l.v57 as i64) < 4_i64) { 221 } else { 222 });
        }
        221 => {
            l.v71 = (1_i64 as i32);
            return Some(222);
        }
        222 => {
            l.v59 = (0_i64 as u32);
            l.v72 = (((l.v59 as i64).wrapping_sub(4_i64)) as i32);
            return Some(if ((l.v59 as i64) < 4_i64) { 223 } else { 224 });
        }
        223 => {
            l.v72 = (1_i64 as i32);
            return Some(224);
        }
        224 => {
            return Some(if ((l.v71 as i64) != (l.v72 as i64)) { 225 } else { 227 });
        }
        225 => {
            return Some(616);
        }
        226 => {
            return Some(227);
        }
        227 => {
            return Some(if ((l.v71 as i64) != 1_i64) { 228 } else { 230 });
        }
        228 => {
            return Some(619);
        }
        229 => {
            return Some(230);
        }
        230 => {
            return Some(if ((l.v57 as i64) == (l.v59 as i64)) { 231 } else { 250 });
        }
        231 => {
            return Some(match (l.v57 as i64) {
                0_i64 => 233, /* unrecovered variant at 0x1299d80 */
                1_i64 => 234, /* unrecovered variant at 0x1299d80 */
                2_i64 => 239, /* unrecovered variant at 0x1299d80 */
                3_i64 => 244, /* unrecovered variant at 0x1299d80 */
                _ => 249, /* unrecovered default arm at 0x1299d80 */
            });
        }
        232 => {
            return Some(233);
        }
        233 => {
            return Some(234);
        }
        234 => {
            return Some(if (0_i64 == 0_i64) { 235 } else { 237 });
        }
        235 => {
            return Some(619);
        }
        236 => {
            return Some(237);
        }
        237 => {
            return Some(617);
        }
        238 => {
            return Some(239);
        }
        239 => {
            return Some(if ((0_i64 == 0_i64) && (0_i64 == 0_i64)) { 240 } else { 242 });
        }
        _ => None,
    }
}

// split-helper 7/21 | addr=0x1299d80 | source=crates/kr-ui/src/anim.rs:? | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1299d80_part6(l: &mut Locals1299D80, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(619);
        }
        241 => {
            return Some(242);
        }
        242 => {
            return Some(617);
        }
        243 => {
            return Some(244);
        }
        244 => {
            return Some(if (0_i64 != 0_i64) { 245 } else { 247 });
        }
        245 => {
            return Some(619);
        }
        246 => {
            return Some(247);
        }
        247 => {
            return Some(617);
        }
        248 => {
            return Some(249);
        }
        249 => {
            return Some(250);
        }
        250 => {
            return Some(616);
        }
        251 => {
            return Some(252);
        }
        252 => {
            // v203.m128i_i64[0] = 0;
            // v203.m128i_i64[1] = 4;
            return Some(if (0_i64 == 0_i64) { 253 } else { 255 });
        }
        253 => {
            return Some(619);
        }
        254 => {
            return Some(255);
        }
        255 => {
            return Some(629);
        }
        256 => {
            return Some(257);
        }
        257 => {
            l.v57 = (0_i64 as u32);
            l.v69 = (((l.v57 as i64).wrapping_sub(4_i64)) as i32);
            return Some(if ((l.v57 as i64) < 4_i64) { 258 } else { 259 });
        }
        258 => {
            l.v69 = (1_i64 as i32);
            return Some(259);
        }
        259 => {
            l.v59 = (0_i64 as u32);
            l.v70 = (((l.v59 as i64).wrapping_sub(4_i64)) as i32);
            return Some(if ((l.v59 as i64) < 4_i64) { 260 } else { 261 });
        }
        260 => {
            l.v70 = (1_i64 as i32);
            return Some(261);
        }
        261 => {
            return Some(if ((l.v69 as i64) != (l.v70 as i64)) { 262 } else { 264 });
        }
        262 => {
            return Some(616);
        }
        263 => {
            return Some(264);
        }
        264 => {
            return Some(if ((l.v69 as i64) != 1_i64) { 265 } else { 267 });
        }
        265 => {
            return Some(619);
        }
        266 => {
            return Some(267);
        }
        267 => {
            return Some(if ((l.v57 as i64) == (l.v59 as i64)) { 268 } else { 287 });
        }
        268 => {
            return Some(match (l.v57 as i64) {
                0_i64 => 270, /* unrecovered variant at 0x1299d80 */
                1_i64 => 271, /* unrecovered variant at 0x1299d80 */
                2_i64 => 276, /* unrecovered variant at 0x1299d80 */
                3_i64 => 281, /* unrecovered variant at 0x1299d80 */
                _ => 286, /* unrecovered default arm at 0x1299d80 */
            });
        }
        269 => {
            return Some(270);
        }
        270 => {
            return Some(271);
        }
        271 => {
            return Some(if (0_i64 == 0_i64) { 272 } else { 274 });
        }
        272 => {
            return Some(619);
        }
        273 => {
            return Some(274);
        }
        274 => {
            return Some(617);
        }
        275 => {
            return Some(276);
        }
        276 => {
            return Some(if ((0_i64 == 0_i64) && (0_i64 == 0_i64)) { 277 } else { 279 });
        }
        277 => {
            return Some(619);
        }
        278 => {
            return Some(279);
        }
        279 => {
            return Some(617);
        }
        _ => None,
    }
}

// split-helper 8/21 | addr=0x1299d80 | source=crates/kr-ui/src/anim.rs:? | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1299d80_part7(l: &mut Locals1299D80, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            return Some(if (0_i64 != 0_i64) { 282 } else { 284 });
        }
        282 => {
            return Some(619);
        }
        283 => {
            return Some(284);
        }
        284 => {
            return Some(617);
        }
        285 => {
            return Some(286);
        }
        286 => {
            return Some(287);
        }
        287 => {
            return Some(616);
        }
        288 => {
            return Some(289);
        }
        289 => {
            l.v57 = (0_i64 as u32);
            l.v75 = (((l.v57 as i64).wrapping_sub(4_i64)) as i32);
            return Some(if ((l.v57 as i64) < 4_i64) { 290 } else { 291 });
        }
        290 => {
            l.v75 = (1_i64 as i32);
            return Some(291);
        }
        291 => {
            l.v59 = (0_i64 as u32);
            l.v76 = (((l.v59 as i64).wrapping_sub(4_i64)) as i32);
            return Some(if ((l.v59 as i64) < 4_i64) { 292 } else { 293 });
        }
        292 => {
            l.v76 = (1_i64 as i32);
            return Some(293);
        }
        293 => {
            return Some(if ((l.v75 as i64) != (l.v76 as i64)) { 294 } else { 296 });
        }
        294 => {
            return Some(616);
        }
        295 => {
            return Some(296);
        }
        296 => {
            return Some(if ((l.v75 as i64) != 1_i64) { 297 } else { 299 });
        }
        297 => {
            return Some(619);
        }
        298 => {
            return Some(299);
        }
        299 => {
            return Some(if ((l.v57 as i64) == (l.v59 as i64)) { 300 } else { 319 });
        }
        300 => {
            return Some(match (l.v57 as i64) {
                0_i64 => 302, /* unrecovered variant at 0x1299d80 */
                1_i64 => 303, /* unrecovered variant at 0x1299d80 */
                2_i64 => 308, /* unrecovered variant at 0x1299d80 */
                3_i64 => 313, /* unrecovered variant at 0x1299d80 */
                _ => 318, /* unrecovered default arm at 0x1299d80 */
            });
        }
        301 => {
            return Some(302);
        }
        302 => {
            return Some(303);
        }
        303 => {
            return Some(if (0_i64 == 0_i64) { 304 } else { 306 });
        }
        304 => {
            return Some(619);
        }
        305 => {
            return Some(306);
        }
        306 => {
            return Some(617);
        }
        307 => {
            return Some(308);
        }
        308 => {
            return Some(if ((0_i64 == 0_i64) && (0_i64 == 0_i64)) { 309 } else { 311 });
        }
        309 => {
            return Some(619);
        }
        310 => {
            return Some(311);
        }
        311 => {
            return Some(617);
        }
        312 => {
            return Some(313);
        }
        313 => {
            return Some(if (0_i64 != 0_i64) { 314 } else { 316 });
        }
        314 => {
            return Some(619);
        }
        315 => {
            return Some(316);
        }
        316 => {
            return Some(617);
        }
        317 => {
            return Some(318);
        }
        318 => {
            return Some(319);
        }
        319 => {
            return Some(616);
        }
        _ => None,
    }
}

// split-helper 9/21 | addr=0x1299d80 | source=crates/kr-ui/src/anim.rs:? | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1299d80_part8(l: &mut Locals1299D80, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            l.v57 = (0_i64 as u32);
            l.v77 = (((l.v57 as i64).wrapping_sub(4_i64)) as i32);
            return Some(if ((l.v57 as i64) < 4_i64) { 322 } else { 323 });
        }
        322 => {
            l.v77 = (1_i64 as i32);
            return Some(323);
        }
        323 => {
            l.v59 = (0_i64 as u32);
            l.v78 = (((l.v59 as i64).wrapping_sub(4_i64)) as i32);
            return Some(if ((l.v59 as i64) < 4_i64) { 324 } else { 325 });
        }
        324 => {
            l.v78 = (1_i64 as i32);
            return Some(325);
        }
        325 => {
            return Some(if ((l.v77 as i64) != (l.v78 as i64)) { 326 } else { 328 });
        }
        326 => {
            return Some(616);
        }
        327 => {
            return Some(328);
        }
        328 => {
            return Some(if ((l.v77 as i64) != 1_i64) { 329 } else { 331 });
        }
        329 => {
            return Some(619);
        }
        330 => {
            return Some(331);
        }
        331 => {
            return Some(if ((l.v57 as i64) == (l.v59 as i64)) { 332 } else { 351 });
        }
        332 => {
            return Some(match (l.v57 as i64) {
                0_i64 => 334, /* unrecovered variant at 0x1299d80 */
                1_i64 => 335, /* unrecovered variant at 0x1299d80 */
                2_i64 => 340, /* unrecovered variant at 0x1299d80 */
                3_i64 => 345, /* unrecovered variant at 0x1299d80 */
                _ => 350, /* unrecovered default arm at 0x1299d80 */
            });
        }
        333 => {
            return Some(334);
        }
        334 => {
            return Some(335);
        }
        335 => {
            return Some(if (0_i64 == 0_i64) { 336 } else { 338 });
        }
        336 => {
            return Some(619);
        }
        337 => {
            return Some(338);
        }
        338 => {
            return Some(617);
        }
        339 => {
            return Some(340);
        }
        340 => {
            return Some(if ((0_i64 == 0_i64) && (0_i64 == 0_i64)) { 341 } else { 343 });
        }
        341 => {
            return Some(619);
        }
        342 => {
            return Some(343);
        }
        343 => {
            return Some(617);
        }
        344 => {
            return Some(345);
        }
        345 => {
            return Some(if (0_i64 != 0_i64) { 346 } else { 348 });
        }
        346 => {
            return Some(619);
        }
        347 => {
            return Some(348);
        }
        348 => {
            return Some(617);
        }
        349 => {
            return Some(350);
        }
        350 => {
            return Some(351);
        }
        351 => {
            return Some(616);
        }
        352 => {
            return Some(353);
        }
        353 => {
            l.v57 = (0_i64 as u32);
            l.v85 = (((l.v57 as i64).wrapping_sub(4_i64)) as i32);
            return Some(if ((l.v57 as i64) < 4_i64) { 354 } else { 355 });
        }
        354 => {
            l.v85 = (1_i64 as i32);
            return Some(355);
        }
        355 => {
            l.v59 = (0_i64 as u32);
            l.v86 = (((l.v59 as i64).wrapping_sub(4_i64)) as i32);
            return Some(if ((l.v59 as i64) < 4_i64) { 356 } else { 357 });
        }
        356 => {
            l.v86 = (1_i64 as i32);
            return Some(357);
        }
        357 => {
            return Some(if ((l.v85 as i64) != (l.v86 as i64)) { 358 } else { 360 });
        }
        358 => {
            return Some(616);
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/21 | addr=0x1299d80 | source=crates/kr-ui/src/anim.rs:? | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1299d80_part9(l: &mut Locals1299D80, pc: usize) -> Option<usize> {
    match pc {
        360 => {
            return Some(if ((l.v85 as i64) != 1_i64) { 361 } else { 363 });
        }
        361 => {
            return Some(619);
        }
        362 => {
            return Some(363);
        }
        363 => {
            return Some(if ((l.v57 as i64) == (l.v59 as i64)) { 364 } else { 383 });
        }
        364 => {
            return Some(match (l.v57 as i64) {
                0_i64 => 366, /* unrecovered variant at 0x1299d80 */
                1_i64 => 367, /* unrecovered variant at 0x1299d80 */
                2_i64 => 372, /* unrecovered variant at 0x1299d80 */
                3_i64 => 377, /* unrecovered variant at 0x1299d80 */
                _ => 382, /* unrecovered default arm at 0x1299d80 */
            });
        }
        365 => {
            return Some(366);
        }
        366 => {
            return Some(367);
        }
        367 => {
            return Some(if (0_i64 == 0_i64) { 368 } else { 370 });
        }
        368 => {
            return Some(619);
        }
        369 => {
            return Some(370);
        }
        370 => {
            return Some(617);
        }
        371 => {
            return Some(372);
        }
        372 => {
            return Some(if ((0_i64 == 0_i64) && (0_i64 == 0_i64)) { 373 } else { 375 });
        }
        373 => {
            return Some(619);
        }
        374 => {
            return Some(375);
        }
        375 => {
            return Some(617);
        }
        376 => {
            return Some(377);
        }
        377 => {
            return Some(if (0_i64 != 0_i64) { 378 } else { 380 });
        }
        378 => {
            return Some(619);
        }
        379 => {
            return Some(380);
        }
        380 => {
            return Some(617);
        }
        381 => {
            return Some(382);
        }
        382 => {
            return Some(383);
        }
        383 => {
            return Some(616);
        }
        384 => {
            return Some(385);
        }
        385 => {
            l.v57 = (0_i64 as u32);
            l.v83 = (((l.v57 as i64).wrapping_sub(4_i64)) as i32);
            return Some(if ((l.v57 as i64) < 4_i64) { 386 } else { 387 });
        }
        386 => {
            l.v83 = (1_i64 as i32);
            return Some(387);
        }
        387 => {
            l.v59 = (0_i64 as u32);
            l.v84 = (((l.v59 as i64).wrapping_sub(4_i64)) as i32);
            return Some(if ((l.v59 as i64) < 4_i64) { 388 } else { 389 });
        }
        388 => {
            l.v84 = (1_i64 as i32);
            return Some(389);
        }
        389 => {
            return Some(if ((l.v83 as i64) != (l.v84 as i64)) { 390 } else { 392 });
        }
        390 => {
            return Some(616);
        }
        391 => {
            return Some(392);
        }
        392 => {
            return Some(if ((l.v83 as i64) != 1_i64) { 393 } else { 395 });
        }
        393 => {
            return Some(619);
        }
        394 => {
            return Some(395);
        }
        395 => {
            return Some(if ((l.v57 as i64) == (l.v59 as i64)) { 396 } else { 415 });
        }
        396 => {
            return Some(match (l.v57 as i64) {
                0_i64 => 398, /* unrecovered variant at 0x1299d80 */
                1_i64 => 399, /* unrecovered variant at 0x1299d80 */
                2_i64 => 404, /* unrecovered variant at 0x1299d80 */
                3_i64 => 409, /* unrecovered variant at 0x1299d80 */
                _ => 414, /* unrecovered default arm at 0x1299d80 */
            });
        }
        397 => {
            return Some(398);
        }
        398 => {
            return Some(399);
        }
        399 => {
            return Some(if (0_i64 == 0_i64) { 400 } else { 402 });
        }
        _ => None,
    }
}

// split-helper 11/21 | addr=0x1299d80 | source=crates/kr-ui/src/anim.rs:? | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1299d80_part10(l: &mut Locals1299D80, pc: usize) -> Option<usize> {
    match pc {
        400 => {
            return Some(619);
        }
        401 => {
            return Some(402);
        }
        402 => {
            return Some(617);
        }
        403 => {
            return Some(404);
        }
        404 => {
            return Some(if ((0_i64 == 0_i64) && (0_i64 == 0_i64)) { 405 } else { 407 });
        }
        405 => {
            return Some(619);
        }
        406 => {
            return Some(407);
        }
        407 => {
            return Some(617);
        }
        408 => {
            return Some(409);
        }
        409 => {
            return Some(if (0_i64 != 0_i64) { 410 } else { 412 });
        }
        410 => {
            return Some(619);
        }
        411 => {
            return Some(412);
        }
        412 => {
            return Some(617);
        }
        413 => {
            return Some(414);
        }
        414 => {
            return Some(415);
        }
        415 => {
            return Some(616);
        }
        416 => {
            return Some(417);
        }
        417 => {
            l.v57 = (0_i64 as u32);
            l.v63 = (((l.v57 as i64).wrapping_sub(4_i64)) as i32);
            return Some(if ((l.v57 as i64) < 4_i64) { 418 } else { 419 });
        }
        418 => {
            l.v63 = (1_i64 as i32);
            return Some(419);
        }
        419 => {
            l.v59 = (0_i64 as u32);
            l.v64 = (((l.v59 as i64).wrapping_sub(4_i64)) as i32);
            return Some(if ((l.v59 as i64) < 4_i64) { 420 } else { 421 });
        }
        420 => {
            l.v64 = (1_i64 as i32);
            return Some(421);
        }
        421 => {
            return Some(if ((l.v63 as i64) != (l.v64 as i64)) { 422 } else { 424 });
        }
        422 => {
            return Some(616);
        }
        423 => {
            return Some(424);
        }
        424 => {
            return Some(if ((l.v63 as i64) != 1_i64) { 425 } else { 427 });
        }
        425 => {
            return Some(619);
        }
        426 => {
            return Some(427);
        }
        427 => {
            return Some(if ((l.v57 as i64) == (l.v59 as i64)) { 428 } else { 447 });
        }
        428 => {
            return Some(match (l.v57 as i64) {
                0_i64 => 430, /* unrecovered variant at 0x1299d80 */
                1_i64 => 431, /* unrecovered variant at 0x1299d80 */
                2_i64 => 436, /* unrecovered variant at 0x1299d80 */
                3_i64 => 441, /* unrecovered variant at 0x1299d80 */
                _ => 446, /* unrecovered default arm at 0x1299d80 */
            });
        }
        429 => {
            return Some(430);
        }
        430 => {
            return Some(431);
        }
        431 => {
            return Some(if (0_i64 == 0_i64) { 432 } else { 434 });
        }
        432 => {
            return Some(619);
        }
        433 => {
            return Some(434);
        }
        434 => {
            return Some(617);
        }
        435 => {
            return Some(436);
        }
        436 => {
            return Some(if ((0_i64 == 0_i64) && (0_i64 == 0_i64)) { 437 } else { 439 });
        }
        437 => {
            return Some(619);
        }
        438 => {
            return Some(439);
        }
        439 => {
            return Some(617);
        }
        _ => None,
    }
}

// split-helper 12/21 | addr=0x1299d80 | source=crates/kr-ui/src/anim.rs:? | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1299d80_part11(l: &mut Locals1299D80, pc: usize) -> Option<usize> {
    match pc {
        440 => {
            return Some(441);
        }
        441 => {
            return Some(if (0_i64 != 0_i64) { 442 } else { 444 });
        }
        442 => {
            return Some(619);
        }
        443 => {
            return Some(444);
        }
        444 => {
            return Some(617);
        }
        445 => {
            return Some(446);
        }
        446 => {
            return Some(447);
        }
        447 => {
            return Some(616);
        }
        448 => {
            return Some(449);
        }
        449 => {
            // v203.m128i_i64[0] = 0;
            // v203.m128i_i64[1] = 4;
            return Some(if (0_i64 == 0_i64) { 450 } else { 452 });
        }
        450 => {
            return Some(619);
        }
        451 => {
            return Some(452);
        }
        452 => {
            return Some(629);
        }
        453 => {
            return Some(454);
        }
        454 => {
            l.v57 = (0_i64 as u32);
            l.v65 = ((0_i64.wrapping_sub(4_i64)) as i32);
            return Some(if (0_i64 < 4_i64) { 455 } else { 456 });
        }
        455 => {
            l.v65 = (1_i64 as i32);
            return Some(456);
        }
        456 => {
            l.v59 = (0_i64 as u32);
            l.v66 = ((0_i64.wrapping_sub(4_i64)) as i32);
            return Some(if (0_i64 < 4_i64) { 457 } else { 458 });
        }
        457 => {
            l.v66 = (1_i64 as i32);
            return Some(458);
        }
        458 => {
            return Some(if ((l.v65 as i64) != (l.v66 as i64)) { 459 } else { 461 });
        }
        459 => {
            return Some(616);
        }
        460 => {
            return Some(461);
        }
        461 => {
            return Some(if ((l.v65 as i64) != 1_i64) { 462 } else { 464 });
        }
        462 => {
            return Some(619);
        }
        463 => {
            return Some(464);
        }
        464 => {
            return Some(if ((l.v57 as i64) == (l.v59 as i64)) { 465 } else { 484 });
        }
        465 => {
            return Some(match (l.v57 as i64) {
                0_i64 => 467, /* unrecovered variant at 0x1299d80 */
                1_i64 => 468, /* unrecovered variant at 0x1299d80 */
                2_i64 => 473, /* unrecovered variant at 0x1299d80 */
                3_i64 => 478, /* unrecovered variant at 0x1299d80 */
                _ => 483, /* unrecovered default arm at 0x1299d80 */
            });
        }
        466 => {
            return Some(467);
        }
        467 => {
            return Some(468);
        }
        468 => {
            return Some(if (0_i64 == 0_i64) { 469 } else { 471 });
        }
        469 => {
            return Some(619);
        }
        470 => {
            return Some(471);
        }
        471 => {
            return Some(617);
        }
        472 => {
            return Some(473);
        }
        473 => {
            return Some(if ((0_i64 == 0_i64) && (0_i64 == 0_i64)) { 474 } else { 476 });
        }
        474 => {
            return Some(619);
        }
        475 => {
            return Some(476);
        }
        476 => {
            return Some(617);
        }
        477 => {
            return Some(478);
        }
        478 => {
            return Some(if (0_i64 != 0_i64) { 479 } else { 481 });
        }
        479 => {
            return Some(619);
        }
        _ => None,
    }
}

// split-helper 13/21 | addr=0x1299d80 | source=crates/kr-ui/src/anim.rs:? | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1299d80_part12(l: &mut Locals1299D80, pc: usize) -> Option<usize> {
    match pc {
        480 => {
            return Some(481);
        }
        481 => {
            return Some(617);
        }
        482 => {
            return Some(483);
        }
        483 => {
            return Some(484);
        }
        484 => {
            return Some(616);
        }
        485 => {
            return Some(486);
        }
        486 => {
            l.v57 = (0_i64 as u32);
            l.v61 = (((l.v57 as i64).wrapping_sub(4_i64)) as i32);
            return Some(if ((l.v57 as i64) < 4_i64) { 487 } else { 488 });
        }
        487 => {
            l.v61 = (1_i64 as i32);
            return Some(488);
        }
        488 => {
            l.v59 = (0_i64 as u32);
            l.v62 = (((l.v59 as i64).wrapping_sub(4_i64)) as i32);
            return Some(if ((l.v59 as i64) < 4_i64) { 489 } else { 490 });
        }
        489 => {
            l.v62 = (1_i64 as i32);
            return Some(490);
        }
        490 => {
            return Some(if ((l.v61 as i64) != (l.v62 as i64)) { 491 } else { 493 });
        }
        491 => {
            return Some(616);
        }
        492 => {
            return Some(493);
        }
        493 => {
            return Some(if ((l.v61 as i64) != 1_i64) { 494 } else { 496 });
        }
        494 => {
            return Some(619);
        }
        495 => {
            return Some(496);
        }
        496 => {
            return Some(if ((l.v57 as i64) == (l.v59 as i64)) { 497 } else { 516 });
        }
        497 => {
            return Some(match (l.v57 as i64) {
                0_i64 => 499, /* unrecovered variant at 0x1299d80 */
                1_i64 => 500, /* unrecovered variant at 0x1299d80 */
                2_i64 => 505, /* unrecovered variant at 0x1299d80 */
                3_i64 => 510, /* unrecovered variant at 0x1299d80 */
                _ => 515, /* unrecovered default arm at 0x1299d80 */
            });
        }
        498 => {
            return Some(499);
        }
        499 => {
            return Some(500);
        }
        500 => {
            return Some(if (0_i64 == 0_i64) { 501 } else { 503 });
        }
        501 => {
            return Some(619);
        }
        502 => {
            return Some(503);
        }
        503 => {
            return Some(617);
        }
        504 => {
            return Some(505);
        }
        505 => {
            return Some(if ((0_i64 == 0_i64) && (0_i64 == 0_i64)) { 506 } else { 508 });
        }
        506 => {
            return Some(619);
        }
        507 => {
            return Some(508);
        }
        508 => {
            return Some(617);
        }
        509 => {
            return Some(510);
        }
        510 => {
            return Some(if (0_i64 != 0_i64) { 511 } else { 513 });
        }
        511 => {
            return Some(619);
        }
        512 => {
            return Some(513);
        }
        513 => {
            return Some(617);
        }
        514 => {
            return Some(515);
        }
        515 => {
            return Some(516);
        }
        516 => {
            return Some(616);
        }
        517 => {
            return Some(518);
        }
        518 => {
            l.v57 = (0_i64 as u32);
            l.v79 = (((l.v57 as i64).wrapping_sub(4_i64)) as i32);
            return Some(if ((l.v57 as i64) < 4_i64) { 519 } else { 520 });
        }
        519 => {
            l.v79 = (1_i64 as i32);
            return Some(520);
        }
        _ => None,
    }
}

// split-helper 14/21 | addr=0x1299d80 | source=crates/kr-ui/src/anim.rs:? | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1299d80_part13(l: &mut Locals1299D80, pc: usize) -> Option<usize> {
    match pc {
        520 => {
            l.v59 = (0_i64 as u32);
            l.v80 = (((l.v59 as i64).wrapping_sub(4_i64)) as i32);
            return Some(if ((l.v59 as i64) < 4_i64) { 521 } else { 522 });
        }
        521 => {
            l.v80 = (1_i64 as i32);
            return Some(522);
        }
        522 => {
            return Some(if ((l.v79 as i64) != (l.v80 as i64)) { 523 } else { 525 });
        }
        523 => {
            return Some(616);
        }
        524 => {
            return Some(525);
        }
        525 => {
            return Some(if ((l.v79 as i64) != 1_i64) { 526 } else { 528 });
        }
        526 => {
            return Some(619);
        }
        527 => {
            return Some(528);
        }
        528 => {
            return Some(if ((l.v57 as i64) == (l.v59 as i64)) { 529 } else { 548 });
        }
        529 => {
            return Some(match (l.v57 as i64) {
                0_i64 => 531, /* unrecovered variant at 0x1299d80 */
                1_i64 => 532, /* unrecovered variant at 0x1299d80 */
                2_i64 => 537, /* unrecovered variant at 0x1299d80 */
                3_i64 => 542, /* unrecovered variant at 0x1299d80 */
                _ => 547, /* unrecovered default arm at 0x1299d80 */
            });
        }
        530 => {
            return Some(531);
        }
        531 => {
            return Some(532);
        }
        532 => {
            return Some(if (0_i64 == 0_i64) { 533 } else { 535 });
        }
        533 => {
            return Some(619);
        }
        534 => {
            return Some(535);
        }
        535 => {
            return Some(617);
        }
        536 => {
            return Some(537);
        }
        537 => {
            return Some(if ((0_i64 == 0_i64) && (0_i64 == 0_i64)) { 538 } else { 540 });
        }
        538 => {
            return Some(619);
        }
        539 => {
            return Some(540);
        }
        540 => {
            return Some(617);
        }
        541 => {
            return Some(542);
        }
        542 => {
            return Some(if (0_i64 != 0_i64) { 543 } else { 545 });
        }
        543 => {
            return Some(619);
        }
        544 => {
            return Some(545);
        }
        545 => {
            return Some(617);
        }
        546 => {
            return Some(547);
        }
        547 => {
            return Some(548);
        }
        548 => {
            return Some(616);
        }
        549 => {
            return Some(550);
        }
        550 => {
            l.v57 = (0_i64 as u32);
            l.v81 = (((l.v57 as i64).wrapping_sub(4_i64)) as i32);
            return Some(if ((l.v57 as i64) < 4_i64) { 551 } else { 552 });
        }
        551 => {
            l.v81 = (1_i64 as i32);
            return Some(552);
        }
        552 => {
            l.v59 = (0_i64 as u32);
            l.v82 = (((l.v59 as i64).wrapping_sub(4_i64)) as i32);
            return Some(if ((l.v59 as i64) < 4_i64) { 553 } else { 554 });
        }
        553 => {
            l.v82 = (1_i64 as i32);
            return Some(554);
        }
        554 => {
            return Some(if ((l.v81 as i64) != (l.v82 as i64)) { 555 } else { 557 });
        }
        555 => {
            return Some(616);
        }
        556 => {
            return Some(557);
        }
        557 => {
            return Some(if ((l.v81 as i64) != 1_i64) { 558 } else { 560 });
        }
        558 => {
            return Some(619);
        }
        559 => {
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/21 | addr=0x1299d80 | source=crates/kr-ui/src/anim.rs:? | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1299d80_part14(l: &mut Locals1299D80, pc: usize) -> Option<usize> {
    match pc {
        560 => {
            return Some(if ((l.v57 as i64) == (l.v59 as i64)) { 561 } else { 580 });
        }
        561 => {
            return Some(match (l.v57 as i64) {
                0_i64 => 563, /* unrecovered variant at 0x1299d80 */
                1_i64 => 564, /* unrecovered variant at 0x1299d80 */
                2_i64 => 569, /* unrecovered variant at 0x1299d80 */
                3_i64 => 574, /* unrecovered variant at 0x1299d80 */
                _ => 579, /* unrecovered default arm at 0x1299d80 */
            });
        }
        562 => {
            return Some(563);
        }
        563 => {
            return Some(564);
        }
        564 => {
            return Some(if (0_i64 == 0_i64) { 565 } else { 567 });
        }
        565 => {
            return Some(619);
        }
        566 => {
            return Some(567);
        }
        567 => {
            return Some(617);
        }
        568 => {
            return Some(569);
        }
        569 => {
            return Some(if ((0_i64 == 0_i64) && (0_i64 == 0_i64)) { 570 } else { 572 });
        }
        570 => {
            return Some(619);
        }
        571 => {
            return Some(572);
        }
        572 => {
            return Some(617);
        }
        573 => {
            return Some(574);
        }
        574 => {
            return Some(if (0_i64 != 0_i64) { 575 } else { 577 });
        }
        575 => {
            return Some(619);
        }
        576 => {
            return Some(577);
        }
        577 => {
            return Some(617);
        }
        578 => {
            return Some(579);
        }
        579 => {
            return Some(580);
        }
        580 => {
            return Some(616);
        }
        581 => {
            return Some(582);
        }
        582 => {
            l.v57 = (0_i64 as u32);
            l.v87 = (((l.v57 as i64).wrapping_sub(4_i64)) as i32);
            return Some(if ((l.v57 as i64) < 4_i64) { 583 } else { 584 });
        }
        583 => {
            l.v87 = (1_i64 as i32);
            return Some(584);
        }
        584 => {
            l.v59 = (0_i64 as u32);
            l.v88 = (((l.v59 as i64).wrapping_sub(4_i64)) as i32);
            return Some(if ((l.v59 as i64) < 4_i64) { 585 } else { 586 });
        }
        585 => {
            l.v88 = (1_i64 as i32);
            return Some(586);
        }
        586 => {
            return Some(if ((l.v87 as i64) != (l.v88 as i64)) { 587 } else { 589 });
        }
        587 => {
            return Some(616);
        }
        588 => {
            return Some(589);
        }
        589 => {
            return Some(if ((l.v87 as i64) != 1_i64) { 590 } else { 592 });
        }
        590 => {
            return Some(619);
        }
        591 => {
            return Some(592);
        }
        592 => {
            return Some(if ((l.v57 as i64) == (l.v59 as i64)) { 593 } else { 612 });
        }
        593 => {
            return Some(match (l.v57 as i64) {
                0_i64 => 595, /* unrecovered variant at 0x1299d80 */
                1_i64 => 596, /* unrecovered variant at 0x1299d80 */
                2_i64 => 601, /* unrecovered variant at 0x1299d80 */
                3_i64 => 606, /* unrecovered variant at 0x1299d80 */
                _ => 611, /* unrecovered default arm at 0x1299d80 */
            });
        }
        594 => {
            return Some(595);
        }
        595 => {
            return Some(596);
        }
        596 => {
            return Some(if (0_i64 == 0_i64) { 597 } else { 599 });
        }
        597 => {
            return Some(619);
        }
        598 => {
            return Some(599);
        }
        599 => {
            return Some(617);
        }
        _ => None,
    }
}

// split-helper 16/21 | addr=0x1299d80 | source=crates/kr-ui/src/anim.rs:? | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1299d80_part15(l: &mut Locals1299D80, pc: usize) -> Option<usize> {
    match pc {
        600 => {
            return Some(601);
        }
        601 => {
            return Some(if ((0_i64 == 0_i64) && (0_i64 == 0_i64)) { 602 } else { 604 });
        }
        602 => {
            return Some(619);
        }
        603 => {
            return Some(604);
        }
        604 => {
            return Some(617);
        }
        605 => {
            return Some(606);
        }
        606 => {
            return Some(if (0_i64 == 0_i64) { 607 } else { 609 });
        }
        607 => {
            return Some(617);
        }
        608 => {
            return Some(609);
        }
        609 => {
            return Some(619);
        }
        610 => {
            return Some(611);
        }
        611 => {
            return Some(612);
        }
        612 => {
            return Some(616);
        }
        613 => {
            return Some(614);
        }
        614 => {
            return Some(619);
        }
        615 => {
            return Some(616);
        }
        616 => {
            return Some(617);
        }
        617 => {
            return Some(if (((l.v57 as i64) | (l.v59 as i64)) < 4_i64) { 618 } else { 628 });
        }
        618 => {
            return Some(619);
        }
        619 => {
            l.v35 = (0_i64 != 0_i64);
            return Some(if (!((l.v35 as i64) != 0_i64)) { 620 } else { 626 });
        }
        620 => {
            l.v35 = (0_i64 != 0_i64);
            return Some(if (!((l.v35 as i64) != 0_i64)) { 621 } else { 625 });
        }
        621 => {
            l.v98 = (0_i64 as f32);
            // v204[0].m128i_i32[0] = *(_DWORD *)(v178 + 16);
            l.v203 = (0_i64 as i128);
            return Some(if ((l.v49 as i64) == 0_i64) { 622 } else { 623 });
        }
        622 => {
            // *(float *)&v207 = v98;
            // sub_1E1080(&v200[24]);
            l.v98 = (0_i64 as f32);
            return Some(623);
        }
        623 => {
            l.v45 = 0_i64;
            l.v46 = (((l.v49 as i64).wrapping_shl((6_i64 as u32))) as u64);
            // *(_QWORD *)(*(_QWORD *)&v200[32] + v46) = v168;
            // *(_QWORD *)(v45 + v46 + 8) = a4;
            // *(double *)(v45 + v46 + 16) = a7;
            // *(double *)(v45 + v46 + 24) = v98;
            // *(double *)(v45 + v46 + 32) = v191;
            // *(__m128i *)(v45 + v46 + 40) = v203;
            // *(_DWORD *)(v45 + v46 + 56) = v204[0].m128i_i32[0];
            // *(_WORD *)(v45 + v46 + 60) = v48;
            // v201[0] = (void *)(v49 + 1);
            return Some(629);
        }
        624 => {
            return Some(625);
        }
        625 => {
            return Some(626);
        }
        626 => {
            return Some(627);
        }
        627 => {
            panic!("BUG()");
            return Some(628);
        }
        628 => {
            return Some(629);
        }
        629 => {
            l.v40 = l.v171;
            return Some(if (l.v44 == l.v198) { 630 } else { 632 });
        }
        630 => {
            return Some(675);
        }
        631 => {
            return Some(632);
        }
        632 => {
            return Some(78);
        }
        633 => {
            l.v51 = (0_i64 as u64);
            return Some(634);
        }
        634 => {
            l.v55 = (0_i64.wrapping_add(((l.v51 as i64).wrapping_shl((6_i64 as u32)))));
            l.v56 = 0_i64;
            return Some(635);
        }
        635 => {
            return Some(if (0_i64 != (l.v48 as i64)) { 636 } else { 640 });
        }
        636 => {
            l.v56 = (l.v56 as i64).wrapping_sub(1_i64) as i64;
            l.v55 = (l.v55 as i64).wrapping_add(64_i64);
            return Some(if (((0_i64 & 3_i64).wrapping_neg()) == l.v56) { 637 } else { 639 });
        }
        637 => {
            return Some(121);
        }
        638 => {
            return Some(639);
        }
        639 => {
            return Some(635);
        }
        _ => None,
    }
}

// split-helper 17/21 | addr=0x1299d80 | source=crates/kr-ui/src/anim.rs:? | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1299d80_part16(l: &mut Locals1299D80, pc: usize) -> Option<usize> {
    match pc {
        640 => {
            l.v51 = ((l.v51 as i64).wrapping_sub(l.v56) as u64);
            l.v35 = (0_i64 != 0_i64);
            return Some(if ((l.v35 as i64) != 0_i64) { 641 } else { 643 });
        }
        641 => {
            return Some(642);
        }
        642 => {
            // sub_10FF610(*(void **)v55);
            return Some(643);
        }
        643 => {
            return Some(644);
        }
        644 => {
            l.v89 = 0_i64;
            l.v35 = (0_i64 != 0_i64);
            return Some(if ((l.v35 as i64) != 0_i64) { 645 } else { 650 });
        }
        645 => {
            // sub_10FF610(*(void **)(v55 + 8));
            return Some(if (((l.v51 as i64).wrapping_add(1_i64)) >= (l.v49 as i64)) { 646 } else { 649 });
        }
        646 => {
            return Some(647);
        }
        647 => {
            // v201[0] = (void *)v51;
            l.v49 = ((l.v51 as i64) as u64);
            return Some(121);
        }
        648 => {
            return Some(649);
        }
        649 => {
            return Some(654);
        }
        650 => {
            return Some(if (((l.v51 as i64).wrapping_add(1_i64)) >= (l.v49 as i64)) { 651 } else { 653 });
        }
        651 => {
            return Some(647);
        }
        652 => {
            return Some(653);
        }
        653 => {
            return Some(654);
        }
        654 => {
            l.v90 = (((l.v49 as i64).wrapping_add((!(l.v51 as i64)))) as u64);
            l.v91 = (l.v50.wrapping_add((((l.v51 as i64).wrapping_shl((6_i64 as u32))).wrapping_add(64_i64))));
            return Some(655);
        }
        655 => {
            return Some(if (2_i64 != 0_i64) { 656 } else { 673 });
        }
        656 => {
            return Some(if (0_i64 == (l.v48 as i64)) { 657 } else { 667 });
        }
        657 => {
            l.v35 = (0_i64 != 0_i64);
            return Some(if ((l.v35 as i64) != 0_i64) { 658 } else { 662 });
        }
        658 => {
            // sub_10FF610(*(void **)v91);
            l.v97 = 0_i64;
            l.v35 = (0_i64 != 0_i64);
            return Some(if ((l.v35 as i64) != 0_i64) { 659 } else { 661 });
        }
        659 => {
            return Some(664);
        }
        660 => {
            return Some(661);
        }
        661 => {
            return Some(666);
        }
        662 => {
            l.v92 = 0_i64;
            l.v35 = (0_i64 != 0_i64);
            return Some(if ((l.v35 as i64) != 0_i64) { 663 } else { 665 });
        }
        663 => {
            return Some(664);
        }
        664 => {
            // sub_10FF610(*(void **)(v91 + 8));
            return Some(665);
        }
        665 => {
            return Some(666);
        }
        666 => {
            return Some(668);
        }
        667 => {
            l.v93 = (((l.v51 as i64).wrapping_shl((6_i64 as u32))) as u64);
            l.v94 = (0_i64 as i128);
            l.v95 = (0_i64 as i128);
            l.v96 = (0_i64 as i128);
            // *(__m128i *)(v50 + v93 + 48) = _mm_loadu_si128((const __m128i *)(v91 + 48));
            // *(__m128i *)(v50 + v93 + 32) = v96;
            // *(_OWORD *)(v50 + v93 + 16) = v95;
            // *(_OWORD *)(v50 + v93) = v94;
            l.v51 = (l.v51 as i64).wrapping_add(1_i64) as u64;
            return Some(668);
        }
        668 => {
            l.v91 = (l.v91 as i64).wrapping_add(64_i64);
            return Some(if ((((l.v90 as i64).wrapping_neg()).wrapping_neg()) == 0_i64) { 669 } else { 671 });
        }
        669 => {
            return Some(647);
        }
        670 => {
            return Some(671);
        }
        671 => {
            return Some(655);
        }
        672 => {
            return Some(655);
        }
        673 => {
            return Some(674);
        }
        674 => {
            return Some(675);
        }
        675 => {
            return Some(if ((l.v175 as i64) >= 5_i64) { 676 } else { 677 });
        }
        676 => {
            l.v99 = l.v40;
            // free(ptr[0]);
            l.v40 = l.v99;
            return Some(677);
        }
        677 => {
            l.v39 = l.v178;
            l.v38 = l.v213;
            return Some(678);
        }
        678 => {
            l.v39 = (l.v39 as i64).wrapping_add(32_i64);
            return Some(if (l.v39 != l.v38) { 71 } else { 679 });
        }
        679 => {
            return Some(680);
        }
        _ => None,
    }
}

// split-helper 18/21 | addr=0x1299d80 | source=crates/kr-ui/src/anim.rs:? | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1299d80_part17(l: &mut Locals1299D80, pc: usize) -> Option<usize> {
    match pc {
        680 => {
            return Some(681);
        }
        681 => {
            return Some(if (0_i64 != 0_i64) { 682 } else { 690 });
        }
        682 => {
            l.v100 = 0_i64;
            l.v101 = (0_i64.wrapping_shl((6_i64 as u32)));
            l.v102 = 0_i64;
            return Some(683);
        }
        683 => {
            l.v35 = (0_i64 != 0_i64);
            return Some(if ((l.v35 as i64) != 0_i64) { 684 } else { 686 });
        }
        684 => {
            return Some(627);
        }
        685 => {
            return Some(686);
        }
        686 => {
            l.v103 = 0_i64;
            l.v35 = (0_i64 != 0_i64);
            return Some(if ((l.v35 as i64) != 0_i64) { 687 } else { 688 });
        }
        687 => {
            // sub_10FF610(*(void **)(v100 + v102 + 8));
            return Some(688);
        }
        688 => {
            // *(_QWORD *)(v100 + v102 + 8) = a4;
            l.v102 = (l.v102 as i64).wrapping_add(64_i64);
            return Some(if (l.v101 != l.v102) { 683 } else { 689 });
        }
        689 => {
            return Some(690);
        }
        690 => {
            l.v104 = 0_i64;
            l.v220 = 0_i64;
            // v208[0] = 0;
            // v208[1] = 8;
            // v208[2] = 0;
            l.v105 = 0_i64;
            return Some(if ((l.v105 != 0_i64) && (0_i64 != 0_i64)) { 691 } else { 770 });
        }
        691 => {
            l.v106 = l.a4;
            l.v107 = 0_i64;
            // _RDI = v107 + 40 * v105 + 16;
            l.v109 = (l.v107.wrapping_add(16_i64));
            l.v192 = (l.v106.wrapping_add(2_i64));
            l.v110 = 0_i64;
            l.v111 = 0_i64;
            l.v112 = 0_i64;
            l.v113 = 8_i64;
            l.v114 = 0_i64;
            l.v199 = 0_i64;
            l.v197 = l.v110;
            l.v182 = l.v111;
            return Some(692);
        }
        692 => {
            l.v144 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 693 } else { 767 });
        }
        693 => {
            l.v120 = ((((-1065810590584100411_i64.wrapping_mul(l.v144)) as u64).rotate_left(26_i64 as u32) as i64) as u64);
            l.v145 = (0_i64 as i128);
            l.v146 = (0_i64 as i128);
            return Some(694);
        }
        694 => {
            return Some(if true { 695 } else { 703 });
        }
        695 => {
            l.v115 = ((l.v111 & (l.v120 as i64)) as u64);
            l.v116 = (0_i64 as i128);
            // _ESI = _mm_movemask_epi8(_mm_cmpeq_epi8(v116, v146));
            return Some(if (0_i64 != 0_i64) { 696 } else { 698 });
        }
        696 => {
            return Some(703);
        }
        697 => {
            return Some(698);
        }
        698 => {
            return Some(699);
        }
        699 => {
            return Some(if (0_i64 != 0_i64) { 700 } else { 702 });
        }
        700 => {
            return Some(768);
        }
        701 => {
            return Some(702);
        }
        702 => {
            l.v120 = ((l.k.wrapping_add(((l.v115 as i64).wrapping_add(16_i64)))) as u64);
            return Some(694);
        }
        703 => {
            return Some(704);
        }
        704 => {
            return Some(if true { 705 } else { 712 });
        }
        705 => {
            // __asm { tzcnt   edi, esi }
            l.v118 = (l.v110.wrapping_sub((16_i64.wrapping_mul((l.v111 & ((l.v115 as i64).wrapping_add(0_i64)))))));
            return Some(if (l.v144 == 0_i64) { 706 } else { 708 });
        }
        706 => {
            return Some(712);
        }
        707 => {
            return Some(708);
        }
        708 => {
            l.v119 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v119 = ((((l.v119 as i64) & !0xFFFF_i64) | ((0_i64 & (0_i64.wrapping_sub(1_i64))) & 0xFFFF_i64)) as i32);
            l.v35 = (0_i64 != 0_i64);
            // _ESI = v119;
            // _RDI = v199;
            l.v110 = l.v197;
            return Some(if ((l.v35 as i64) != 0_i64) { 709 } else { 711 });
        }
        709 => {
            return Some(699);
        }
        710 => {
            return Some(711);
        }
        711 => {
            return Some(704);
        }
        712 => {
            return Some(if (l.v104 != 0_i64) { 713 } else { 762 });
        }
        713 => {
            l.v122 = 0_i64;
            l.v123 = 0_i64;
            return Some(714);
        }
        714 => {
            return Some(if (0_i64 != l.v144) { 715 } else { 719 });
        }
        715 => {
            l.v123 = (l.v123 as i64).wrapping_add(1_i64) as i64;
            l.v122 = (l.v122 as i64).wrapping_add(120_i64);
            return Some(if ((120_i64.wrapping_mul(l.v104)) == l.v122) { 716 } else { 718 });
        }
        716 => {
            return Some(763);
        }
        717 => {
            return Some(718);
        }
        718 => {
            return Some(714);
        }
        719 => {
            l.v176 = l.v114;
            l.v131 = (l.v112.wrapping_add((120_i64.wrapping_mul(l.v123))));
            l.v172 = 0_i64;
            l.v189 = (0_i64 as f64);
            l.v218 = 0_i64;
            l.v185 = 0_i64;
            l.v132 = 0_i64;
            l.v207 = 0_i64;
            l.v214 = 0_i64;
            l.v194 = 0_i64;
            l.v206 = (((l.v206 as i64) & !0xFF_i64) | (0_i64 & 0xFF_i64));
            l.v187 = (0_i64 as f64);
            l.v213 = 0_i64;
            l.v179 = l.v104;
            // memcpy: memmove((void *)v131, (const void *)(v131 + 120), 120 * (v104 + ~v123));
            l.v134 = l.v172;
            l.v104 = (l.v179.wrapping_sub(1_i64));
            return Some(if (l.v172 == 2_i64) { 720 } else { 721 });
        }
        _ => None,
    }
}

// split-helper 19/21 | addr=0x1299d80 | source=crates/kr-ui/src/anim.rs:? | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1299d80_part18(l: &mut Locals1299D80, pc: usize) -> Option<usize> {
    match pc {
        720 => {
            // *(_QWORD *)&v200[16] = v179 - 1;
            panic!("slice index out of bounds");
            return Some(721);
        }
        721 => {
            l.v135 = (0_i64 as i8);
            l.v136 = l.v176;
            return Some(if ((l.v206 & 1_i64) != 0_i64) { 722 } else { 727 });
        }
        722 => {
            l.v133 = (((l.v133 as i64) & !0xFF_i64) | (1_i64 & 0xFF_i64));
            l.v111 = l.v182;
            return Some(if ((l.v135 as i64) == 0_i64) { 723 } else { 726 });
        }
        723 => {
            return Some(if (l.v172 == 1_i64) { 724 } else { 725 });
        }
        724 => {
            l.v187 = (((l.v187 as i64).wrapping_add(((l.a7 as i64).wrapping_sub((l.v189 as i64))))) as f64);
            return Some(725);
        }
        725 => {
            l.v133 = 0_i64;
            l.v134 = 0_i64;
            return Some(726);
        }
        726 => {
            return Some(731);
        }
        727 => {
            l.v111 = l.v182;
            return Some(if ((l.v135 as i64) != 0_i64) { 728 } else { 729 });
        }
        728 => {
            l.v134 = 1_i64;
            l.v133 = (((l.v133 as i64) & !0xFF_i64) | (1_i64 & 0xFF_i64));
            l.v189 = ((l.a7 as i64) as f64);
            return Some(730);
        }
        729 => {
            l.v133 = 0_i64;
            return Some(730);
        }
        730 => {
            return Some(731);
        }
        731 => {
            // *(__int64 *)((char *)&v204[0].m128i_i64[1] + 6) = *(_QWORD *)((char *)v109 + 30);
            l.v137 = (0_i64 as i128);
            // v204[0] = _mm_loadu_si128((const __m128i *)v109 + 1);
            l.v203 = ((l.v137 as i64) as i128);
            l.v138 = (0_i64 as i8);
            return Some(if (l.v220 == l.v195) { 732 } else { 733 });
        }
        732 => {
            l.v206 = l.v218;
            l.v217 = l.v185;
            l.v216 = l.v132;
            l.v215 = l.v207;
            l.v139 = l.v214;
            return Some(759);
        }
        733 => {
            l.v169 = (0_i64 as i8);
            l.v205 = l.v133;
            l.v173 = l.v134;
            l.v180 = (l.v179.wrapping_sub(1_i64));
            // sub_12A17B0( ptr, *(_QWORD *)(*(_QWORD *)(v118 - 8) + 24LL), *(_QWORD *)(*(_QWORD *)(v118 - 8) + 32LL), v192, v212, v176);
            l.v206 = 0_i64;
            l.v217 = 0_i64;
            l.v215 = 0_i64;
            l.v216 = 0_i64;
            l.v139 = 0_i64;
            l.v194 = l.v211;
            return Some(if (l.v132 != 0_i64) { 734 } else { 753 });
        }
        734 => {
            l.v140 = (l.v185.wrapping_add(3_i64));
            return Some(735);
        }
        735 => {
            return Some(if true { 736 } else { 747 });
        }
        736 => {
            l.v35 = (0_i64 != 0_i64);
            return Some(if (!((l.v35 as i64) != 0_i64)) { 737 } else { 739 });
        }
        737 => {
            return Some(747);
        }
        738 => {
            return Some(739);
        }
        739 => {
            return Some(if (0_i64 != 0_i64) { 740 } else { 742 });
        }
        740 => {
            return Some(751);
        }
        741 => {
            return Some(742);
        }
        742 => {
            return Some(743);
        }
        743 => {
            l.v140 = (l.v140 as i64).wrapping_add(5_i64);
            return Some(if (((l.v132.wrapping_neg()).wrapping_neg()) == 0_i64) { 744 } else { 746 });
        }
        744 => {
            return Some(754);
        }
        745 => {
            return Some(746);
        }
        746 => {
            return Some(735);
        }
        747 => {
            return Some(if (0_i64 == 0_i64) { 748 } else { 750 });
        }
        748 => {
            return Some(743);
        }
        749 => {
            return Some(750);
        }
        750 => {
            return Some(751);
        }
        751 => {
            // free(*(v140 - 2));
            return Some(743);
        }
        752 => {
            return Some(753);
        }
        753 => {
            return Some(754);
        }
        754 => {
            return Some(if (l.v218 != 0_i64) { 755 } else { 756 });
        }
        755 => {
            // free(v185);
            return Some(756);
        }
        756 => {
            l.v111 = l.v182;
            return Some(if (l.v207 != 0_i64) { 757 } else { 758 });
        }
        757 => {
            // free(v214);
            return Some(758);
        }
        758 => {
            l.v104 = l.v180;
            l.v136 = l.v176;
            l.v134 = l.v173;
            l.v133 = l.v205;
            l.v138 = ((l.v169 as i64) as i8);
            return Some(759);
        }
        759 => {
            // memcpy: qmemcpy(v210, v204, 22);
            // *(__m128i *)ptr = v203;
            return Some(if (l.v136 == 0_i64) { 760 } else { 761 });
        }
        _ => None,
    }
}

// split-helper 20/21 | addr=0x1299d80 | source=crates/kr-ui/src/anim.rs:? | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1299d80_part19(l: &mut Locals1299D80, pc: usize) -> Option<usize> {
    match pc {
        760 => {
            l.v143 = l.v104;
            l.v174 = l.v134;
            l.v205 = l.v133;
            l.v170 = ((l.v138 as i64) as i8);
            // sub_1E10F0(v208);
            l.v138 = ((l.v170 as i64) as i8);
            l.v133 = (((l.v133 as i64) & !0xFF_i64) | (l.v205 & 0xFF_i64));
            l.v134 = l.v174;
            l.v136 = l.v176;
            l.v104 = l.v143;
            l.v113 = 0_i64;
            return Some(761);
        }
        761 => {
            l.v141 = (120_i64.wrapping_mul(l.v136));
            // *(_QWORD *)(v113 + v141) = v134;
            // *(double *)(v113 + v141 + 8) = v189;
            // *(_QWORD *)(v113 + v141 + 16) = v206;
            // *(_QWORD *)(v113 + v141 + 24) = v217;
            // *(_QWORD *)(v113 + v141 + 32) = v216;
            // *(_QWORD *)(v113 + v141 + 40) = v215;
            // *(_QWORD *)(v113 + v141 + 48) = v139;
            // *(_QWORD *)(v113 + v141 + 56) = v194;
            l.si128 = (0_i64 as i128);
            // *(_OWORD *)(v113 + v141 + 64) = *(_OWORD *)ptr;
            // *(__m128i *)(v113 + v141 + 80) = si128;
            // *(_QWORD *)(v113 + v141 + 94) = *(_QWORD *)&v210[14];
            // *(_BYTE *)(v113 + v141 + 102) = v133;
            // *(_BYTE *)(v113 + v141 + 103) = v138;
            // *(double *)(v113 + v141 + 104) = v187;
            // *(_QWORD *)(v113 + v141 + 112) = v213;
            l.v114 = (l.v136.wrapping_add(1_i64));
            // v208[2] = v114;
            // _RDI = v199;
            l.v110 = l.v197;
            return Some(766);
        }
        762 => {
            return Some(763);
        }
        763 => {
            l.v124 = l.v104;
            l.v125 = l.v114;
            // sub_12A17B0( ptr, *(_QWORD *)(*(_QWORD *)(v118 - 8) + 24LL), *(_QWORD *)(*(_QWORD *)(v118 - 8) + 32LL), v192, v212, v114);
            l.v126 = l.v125;
            // v204[0].m128i_i64[0] = *(_QWORD *)v210;
            l.v203 = (0_i64 as i128);
            l.v222 = l.v211;
            l.v221 = (0_i64 as i128);
            // *(_QWORD *)&v210[16] = *((_QWORD *)v109 + 4);
            l.v127 = (0_i64 as i128);
            // *(_OWORD *)v210 = *((_OWORD *)v109 + 1);
            // *(__m128i *)ptr = v127;
            l.v128 = 0_i64;
            return Some(if (l.v125 == 0_i64) { 764 } else { 765 });
        }
        764 => {
            // sub_1E10F0(v208);
            l.v126 = l.v125;
            return Some(765);
        }
        765 => {
            l.v113 = 0_i64;
            l.v129 = (120_i64.wrapping_mul(l.v126));
            // *(_QWORD *)(v208[1] + v129) = v128;
            // *(double *)(v113 + v129 + 8) = a7;
            // *(_QWORD *)(v113 + v129 + 32) = v204[0].m128i_i64[0];
            // *(__m128i *)(v113 + v129 + 16) = v203;
            // *(_OWORD *)(v113 + v129 + 40) = v221;
            // *(_QWORD *)(v113 + v129 + 56) = v222;
            l.v130 = (0_i64 as i128);
            // *(__m128i *)(v113 + v129 + 80) = _mm_load_si128((const __m128i *)v210);
            // *(_QWORD *)(v113 + v129 + 96) = *(_QWORD *)&v210[16];
            // *(__m128i *)(v113 + v129 + 64) = v130;
            // *(double *)(v113 + v129 + 104) = a7;
            // *(_DWORD *)(v113 + v129 + 112) = 0;
            // *(_WORD *)(v113 + v129 + 116) = 0;
            l.v114 = (l.v126.wrapping_add(1_i64));
            // v208[2] = v114;
            l.v104 = l.v124;
            // _RDI = v199;
            l.v110 = l.v197;
            l.v111 = l.v182;
            return Some(766);
        }
        766 => {
            return Some(767);
        }
        767 => {
            return Some(768);
        }
        768 => {
            l.v109 = (l.v109 as i64).wrapping_add(10_i64);
            return Some(if (l.v109 != 0_i64) { 692 } else { 769 });
        }
        769 => {
            return Some(770);
        }
        770 => {
            // *(_QWORD *)&v200[16] = v104;
            // sub_114E9F0(v200);
            // memcpy: qmemcpy(v200, v208, 24);
            l.a4 = l.v195;
            l.v35 = (0_i64 != 0_i64);
            return Some(if ((l.v35 as i64) != 0_i64) { 771 } else { 773 });
        }
        771 => {
            return Some(627);
        }
        772 => {
            return Some(773);
        }
        773 => {
            l.v147 = 0_i64;
            l.v35 = (0_i64 != 0_i64);
            return Some(if ((l.v35 as i64) != 0_i64) { 774 } else { 775 });
        }
        774 => {
            // sub_10FF610(v147);
            return Some(775);
        }
        775 => {
            // v201[1] = v195;
            l.v202 = (((l.v202 as i64) & !0xFFFF_FFFF_i64) | (-1_i64 & 0xFFFF_FFFF_i64));
            l.v148 = 0_i64;
            l.v149 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 776 } else { 799 });
        }
        776 => {
            l.v150 = 0_i64;
            return Some(if (l.v149 == 0_i64) { 777 } else { 784 });
        }
        777 => {
            l.v151 = 0_i64;
            l.v152 = (120_i64.wrapping_mul(l.v148));
            l.v153 = l.v168;
            return Some(778);
        }
        778 => {
            l.v154 = l.v152;
            return Some(if (l.v152 == 0_i64) { 779 } else { 781 });
        }
        779 => {
            return Some(782);
        }
        780 => {
            return Some(781);
        }
        781 => {
            l.v155 = l.v151;
            l.v151 = (l.v151 as i64).wrapping_add(120_i64);
            l.v152 = (l.v152 as i64).wrapping_sub(120_i64);
            return Some(if ((0_i64 != 0_i64) || ((0_i64 & 1_i64) != 0_i64)) { 778 } else { 782 });
        }
        782 => {
            l.v156 = (0_i64 != 0_i64);
            return Some(786);
        }
        783 => {
            return Some(784);
        }
        784 => {
            return Some(785);
        }
        785 => {
            l.v156 = (0_i64 != 0_i64);
            l.v153 = l.v168;
            return Some(786);
        }
        786 => {
            // BYTE4(v202) = v156;
            // sub_12A1F20(ptr, v219, v183, v200);
            return Some(if (0_i64 != -1_i64) { 787 } else { 788 });
        }
        787 => {
            // sub_114E940(ptr);
            return Some(788);
        }
        788 => {
            l.v35 = (0_i64 != 0_i64);
            return Some(if ((l.v35 as i64) != 0_i64) { 789 } else { 793 });
        }
        789 => {
            // sub_10FF610(v153);
            l.v35 = (0_i64 != 0_i64);
            return Some(if (!((l.v35 as i64) != 0_i64)) { 790 } else { 792 });
        }
        790 => {
            l._ret = l.v150;
            return None;
        }
        791 => {
            return Some(792);
        }
        792 => {
            return Some(797);
        }
        793 => {
            l.v35 = (0_i64 != 0_i64);
            return Some(if (!((l.v35 as i64) != 0_i64)) { 794 } else { 796 });
        }
        794 => {
            l._ret = l.v150;
            return None;
        }
        795 => {
            return Some(796);
        }
        796 => {
            return Some(797);
        }
        797 => {
            // sub_10FF610(v195);
            l._ret = l.v150;
            return None;
        }
        798 => {
            return Some(799);
        }
        799 => {
            return Some(if (0_i64 != 0_i64) { 800 } else { 802 });
        }
        _ => None,
    }
}

// split-helper 21/21 | addr=0x1299d80 | source=crates/kr-ui/src/anim.rs:? | blocks=800..806
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_1299d80_part20(l: &mut Locals1299D80, pc: usize) -> Option<usize> {
    match pc {
        800 => {
            l.v150 = 0_i64;
            return Some(785);
        }
        801 => {
            return Some(802);
        }
        802 => {
            l.v35 = (0_i64 != 0_i64);
            return Some(if ((l.v35 as i64) != 0_i64) { 803 } else { 804 });
        }
        803 => {
            // sub_10FF610(v168);
            return Some(804);
        }
        804 => {
            // sub_114E940(v200);
            l._ret = l.a4;
            return None;
        }
        805 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-hexrays | addr=0x1299d80 | size=8336B | source=crates/kr-ui/src/anim.rs:?
// attributed_module=kr_ui::anim | attr_crate=kr-ui | attr_source=crates/kr-ui/src/anim.rs:1244 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_1299d80(mut a1: i64, mut a2: u32, mut a3: i64, mut a4: i64, mut a5: i64, mut _r9: i64, mut a7: f64) -> i64 {
    let mut l = Locals1299D80 {
        _r9,
        a1,
        a2,
        a3,
        a4,
        a5,
        a7,
        i: 0_i64,
        j: 0_i64,
        k: 0_i64,
        ptr: 0_i64,
        si128: 0_i128,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_u64,
        v116: 0_i128,
        v118: 0_i64,
        v119: 0_i32,
        v12: 0_i64,
        v120: 0_u64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i128,
        v128: 0_i64,
        v129: 0_i64,
        v130: 0_i128,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i8,
        v136: 0_i64,
        v137: 0_i128,
        v138: 0_i8,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i128,
        v146: 0_i128,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_u64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_i64,
        v156: false,
        v158: 0_u64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i128,
        v162: 0_i128,
        v164: 0_u64,
        v165: 0_i128,
        v166: 0_i64,
        v167: 0_u32,
        v168: 0_i64,
        v169: 0_i8,
        v17: 0_i64,
        v170: 0_i8,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_u64,
        v176: 0_i64,
        v178: 0_i64,
        v179: 0_i64,
        v18: 0_i128,
        v180: 0_i64,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_u32,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0.0_f64,
        v188: 0_i64,
        v189: 0.0_f64,
        v19: 0_i128,
        v190: 0.0_f32,
        v191: 0.0_f64,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_i64,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i128,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_i64,
        v207: 0_i64,
        v208: 0_i64,
        v21: 0_u64,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_i64,
        v213: 0_i64,
        v214: 0_i64,
        v215: 0_i64,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i128,
        v220: 0_i64,
        v221: 0_i128,
        v222: 0_i64,
        v24: 0_u64,
        v25: 0_i64,
        v26: 0_u64,
        v27: 0_i64,
        v28: 0_u16,
        v31: 0_i8,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: false,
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
        v46: 0_u64,
        v47: 0_i64,
        v48: 0_u16,
        v49: 0_u64,
        v50: 0_i64,
        v51: 0_u64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_u64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_u32,
        v58: 0_i32,
        v59: 0_u32,
        v60: 0_i32,
        v61: 0_i32,
        v62: 0_i32,
        v63: 0_i32,
        v64: 0_i32,
        v65: 0_i32,
        v66: 0_i32,
        v67: 0_i32,
        v68: 0_i32,
        v69: 0_i32,
        v70: 0_i32,
        v71: 0_i32,
        v72: 0_i32,
        v73: 0_i32,
        v74: 0_i32,
        v75: 0_i32,
        v76: 0_i32,
        v77: 0_i32,
        v78: 0_i32,
        v79: 0_i32,
        v80: 0_i32,
        v81: 0_i32,
        v82: 0_i32,
        v83: 0_i32,
        v84: 0_i32,
        v85: 0_i32,
        v86: 0_i32,
        v87: 0_i32,
        v88: 0_i32,
        v89: 0_i64,
        v90: 0_u64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_u64,
        v94: 0_i128,
        v95: 0_i128,
        v96: 0_i128,
        v97: 0_i64,
        v98: 0.0_f32,
        v99: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_1299d80_part0(&mut l, _pc),
            1 => sub_1299d80_part1(&mut l, _pc),
            2 => sub_1299d80_part2(&mut l, _pc),
            3 => sub_1299d80_part3(&mut l, _pc),
            4 => sub_1299d80_part4(&mut l, _pc),
            5 => sub_1299d80_part5(&mut l, _pc),
            6 => sub_1299d80_part6(&mut l, _pc),
            7 => sub_1299d80_part7(&mut l, _pc),
            8 => sub_1299d80_part8(&mut l, _pc),
            9 => sub_1299d80_part9(&mut l, _pc),
            10 => sub_1299d80_part10(&mut l, _pc),
            11 => sub_1299d80_part11(&mut l, _pc),
            12 => sub_1299d80_part12(&mut l, _pc),
            13 => sub_1299d80_part13(&mut l, _pc),
            14 => sub_1299d80_part14(&mut l, _pc),
            15 => sub_1299d80_part15(&mut l, _pc),
            16 => sub_1299d80_part16(&mut l, _pc),
            17 => sub_1299d80_part17(&mut l, _pc),
            18 => sub_1299d80_part18(&mut l, _pc),
            19 => sub_1299d80_part19(&mut l, _pc),
            20 => sub_1299d80_part20(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-hexrays | addr=0x12d9cf0 | size=1177B | source=crates/kr-ui/src/anim.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_12d9cf0(mut a1: f32, mut a2: i128, mut a3: f32, mut a4: f32, mut a5: i128) -> i64 {
    let mut v10: i128 = 0_i128;
    let mut v11: f32 = 0.0_f32;
    let mut v12: f32 = 0.0_f32;
    let mut v13: f32 = 0.0_f32;
    let mut v14: f32 = 0.0_f32;
    let mut v15: f32 = 0.0_f32;
    let mut v16: f32 = 0.0_f32;
    let mut v17: f32 = 0.0_f32;
    let mut v18: f32 = 0.0_f32;
    let mut v19: f32 = 0.0_f32;
    let mut v20: i128 = 0_i128;
    let mut v21: i32 = 0_i32;
    let mut v22: i128 = 0_i128;
    let mut v23: i128 = 0_i128;
    let mut v24: i128 = 0_i128;
    let mut v25: i128 = 0_i128;
    let mut v27: f32 = 0.0_f32;
    let mut v28: f32 = 0.0_f32;
    let mut v29: f32 = 0.0_f32;
    let mut v30: f32 = 0.0_f32;
    let mut v31: f32 = 0.0_f32;
    let mut v32: f32 = 0.0_f32;
    let mut v33: f32 = 0.0_f32;
    let mut v34: f32 = 0.0_f32;
    let mut v35: f32 = 0.0_f32;
    let mut v36: f32 = 0.0_f32;
    let mut v37: f32 = 0.0_f32;
    let mut v38: f32 = 0.0_f32;
    let mut v6: f32 = 0.0_f32;
    let mut v7: f32 = 0.0_f32;
    let mut v8: f32 = 0.0_f32;
    let mut v9: i128 = 0_i128;
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // long double v5;
                // *(_OWORD *)&v5 = 0;
                _pc = if (0_i64 > 0_i64) { 1 } else { 39 };
            }
            1 => {
                // *(_OWORD *)&v5 = 0x3F800000u;
                _pc = if (0_i64 < 0_i64) { 2 } else { 38 };
            }
            2 => {
                v6 = (((a3 as i64).wrapping_sub((a1 as i64))) as f32);
                v7 = (((a1 as i64).wrapping_mul(0_i64)) as f32);
                v8 = ((((v6 as i64).wrapping_mul(0_i64)).wrapping_sub((v7 as i64))) as f32);
                v9 = (1065353216_i64 as i128);
                v10 = (1065353216_i64 as i128);
                // v10.m128_f32[0] = (float)(1.0 - v7) - v8;
                v11 = (((a4 as i64).wrapping_sub(0_i64)) as f32);
                v12 = ((0_i64.wrapping_mul(0_i64)) as f32);
                v13 = ((((v11 as i64).wrapping_mul(0_i64)).wrapping_sub((v12 as i64))) as f32);
                v14 = (((0_i64.wrapping_sub((v12 as i64))).wrapping_sub((v13 as i64))) as f32);
                v15 = (((((((0_i64.wrapping_mul(0_i64)).wrapping_add((v8 as i64))).wrapping_mul(0_i64)).wrapping_add((v7 as i64))).wrapping_mul(0_i64)).wrapping_sub(0_i64)) as f32);
                _pc = if (0_i64 >= 0_i64) { 3 } else { 35 };
            }
            3 => {
                v17 = ((0_i64.wrapping_mul(0_i64)) as f32);
                v18 = (((v8 as i64).wrapping_add((v8 as i64))) as f32);
                v19 = ((((((0_i64.wrapping_mul(0_i64)).wrapping_mul(0_i64)).wrapping_add(((v8 as i64).wrapping_add((v8 as i64))))).wrapping_mul(0_i64)).wrapping_add((v7 as i64))) as f32);
                _pc = if (0_i64 < 0_i64) { 4 } else { 6 };
            }
            4 => {
                _pc = 21;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                v16 = ((0_i64.wrapping_sub(({ let _d = (v19 as i64); if _d == 0 { 0_i64 } else { (v15 as i64).wrapping_div(_d) } }))) as f32);
                v27 = (((((((0_i64.wrapping_mul((v16 as i64))).wrapping_add((v8 as i64))).wrapping_mul((v16 as i64))).wrapping_add((v7 as i64))).wrapping_mul((v16 as i64))).wrapping_sub(0_i64)) as f32);
                _pc = if (0_i64 >= 0_i64) { 7 } else { 34 };
            }
            7 => {
                v28 = ((((((v17 as i64).wrapping_mul((v16 as i64))).wrapping_add((v18 as i64))).wrapping_mul((v16 as i64))).wrapping_add((v7 as i64))) as f32);
                _pc = if (0_i64 < 0_i64) { 8 } else { 10 };
            }
            8 => {
                _pc = 21;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                v16 = (((v16 as i64).wrapping_sub(({ let _d = (v28 as i64); if _d == 0 { 0_i64 } else { (v27 as i64).wrapping_div(_d) } }))) as f32);
                v29 = (((((((0_i64.wrapping_mul((v16 as i64))).wrapping_add((v8 as i64))).wrapping_mul((v16 as i64))).wrapping_add((v7 as i64))).wrapping_mul((v16 as i64))).wrapping_sub(0_i64)) as f32);
                _pc = if (0_i64 >= 0_i64) { 11 } else { 33 };
            }
            11 => {
                v30 = ((((((v17 as i64).wrapping_mul((v16 as i64))).wrapping_add((v18 as i64))).wrapping_mul((v16 as i64))).wrapping_add((v7 as i64))) as f32);
                _pc = if (0_i64 < 0_i64) { 12 } else { 14 };
            }
            12 => {
                _pc = 21;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                v16 = (((v16 as i64).wrapping_sub(({ let _d = (v30 as i64); if _d == 0 { 0_i64 } else { (v29 as i64).wrapping_div(_d) } }))) as f32);
                v31 = (((((((0_i64.wrapping_mul((v16 as i64))).wrapping_add((v8 as i64))).wrapping_mul((v16 as i64))).wrapping_add((v7 as i64))).wrapping_mul((v16 as i64))).wrapping_sub(0_i64)) as f32);
                _pc = if (0_i64 >= 0_i64) { 15 } else { 32 };
            }
            15 => {
                v32 = ((((((v17 as i64).wrapping_mul((v16 as i64))).wrapping_add((v18 as i64))).wrapping_mul((v16 as i64))).wrapping_add((v7 as i64))) as f32);
                _pc = if (0_i64 < 0_i64) { 16 } else { 18 };
            }
            16 => {
                _pc = 21;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                v16 = (((v16 as i64).wrapping_sub(({ let _d = (v32 as i64); if _d == 0 { 0_i64 } else { (v31 as i64).wrapping_div(_d) } }))) as f32);
                v33 = (((((((0_i64.wrapping_mul((v16 as i64))).wrapping_add((v8 as i64))).wrapping_mul((v16 as i64))).wrapping_add((v7 as i64))).wrapping_mul((v16 as i64))).wrapping_sub(0_i64)) as f32);
                _pc = if (0_i64 >= 0_i64) { 19 } else { 31 };
            }
            19 => {
                v34 = ((((((v17 as i64).wrapping_mul((v16 as i64))).wrapping_add((v18 as i64))).wrapping_mul((v16 as i64))).wrapping_add((v7 as i64))) as f32);
                _pc = if ((0_i64 < 0_i64) || (((0_i64.wrapping_sub((0_i64.wrapping_sub(0_i64)))) >= 0_i64) && (((0_i64.wrapping_add(0_i64)) < 0_i64) || (((0_i64.wrapping_sub((0_i64.wrapping_sub(0_i64)))) >= 0_i64) && (((0_i64.wrapping_add(0_i64)) < 0_i64) || ((0_i64.wrapping_sub(0_i64)) >= 0_i64)))))) { 20 } else { 30 };
            }
            20 => {
                _pc = 21;
            }
            21 => {
                v20 = (0_i64 as i128);
                v21 = (32_i64 as i32);
                v22 = ((a5 as i64) as i128);
                _pc = 22;
            }
            22 => {
                v24 = ((v10 as i64) as i128);
                // v24.m128_f32[0] = (float)((float)((float)((float)(v10.m128_f32[0] * v22.m128_f32[0]) + v8) * v22.m128_f32[0]) + v7) * v22.m128_f32[0];
                _pc = if (0_i64 < 0_i64) { 23 } else { 25 };
            }
            23 => {
                _pc = 28;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                v25 = ((v22 as i64) as i128);
                _pc = if (0_i64 <= 0_i64) { 26 } else { 27 };
            }
            26 => {
                v25 = ((v20 as i64) as i128);
                _pc = 27;
            }
            27 => {
                v23 = (0_i64 as i128);
                v9 = (0_i64 as i128);
                v22 = ((v9 as i64) as i128);
                // v22.m128_f32[0] = (float)(v9.m128_f32[0] + v25.m128_f32[0]) * 0.5;
                v20 = ((v25 as i64) as i128);
                v21 = (v21 as i64).wrapping_sub(1_i64) as i32;
                _pc = if ((v21 as i64) != 0_i64) { 22 } else { 28 };
            }
            28 => {
                // a2.m128_f32[0] = (float)(v12 + (float)((float)(v13 + (float)(v14 * v22.m128_f32[0])) * v22.m128_f32[0])) * v22.m128_f32[0];
                return 0_i64;
            }
            29 => {
                _pc = 30;
            }
            30 => {
                _pc = 31;
            }
            31 => {
                _pc = 32;
            }
            32 => {
                _pc = 33;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                _pc = 36;
            }
            35 => {
                v16 = (0_i64 as f32);
                _pc = 36;
            }
            36 => {
                // a2.m128_f32[0] = (float)(v12 + (float)((float)(v13 + (float)(v14 * v16)) * v16)) * v16;
                return 0_i64;
            }
            37 => {
                _pc = 38;
            }
            38 => {
                _pc = 39;
            }
            39 => {
                return 0_i64;
            }
            40 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0x12da190 | source=crates/kr-ui/src/anim.rs:? | blocks=62 | chunks=2
#[allow(dead_code)]
struct Locals12DA190 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: f32,
    result: i64,
    v10: i64,
    v5: i64,
    v6: u64,
    v7: i64,
    v8: bool,
    v9: u32,
    _ret: i64,
}

// split-helper 1/2 | addr=0x12da190 | source=crates/kr-ui/src/anim.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12da190_part0(l: &mut Locals12DA190, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.result = 0_i64;
            return Some(if ((l.result <= 3_i64) && (0_i64 < 4_i64)) { 1 } else { 3 });
        }
        1 => {
            l._ret = 0_i64;
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            return Some(if ((l.a4 as i64) < 0_i64) { 4 } else { 30 });
        }
        4 => {
            l.v5 = 1_i64;
            return Some(if (l.result >= 4_i64) { 5 } else { 6 });
        }
        5 => {
            l.v5 = (l.result.wrapping_sub(4_i64));
            return Some(6);
        }
        6 => {
            return Some(match l.v5 {
                0_i64 => 8, /* unrecovered variant at 0x12da190 */
                1_i64 => 10, /* unrecovered variant at 0x12da190 */
                2_i64 => 23, /* unrecovered variant at 0x12da190 */
                3_i64 => 25, /* unrecovered variant at 0x12da190 */
                4_i64 => 27, /* unrecovered variant at 0x12da190 */
                _ => 29, /* unrecovered default arm at 0x12da190 */
            });
        }
        7 => {
            return Some(8);
        }
        8 => {
            return Some(35);
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.v6 = (l.result as u64);
            return Some(match l.result {
                0_i64 => 12, /* unrecovered variant at 0x12da190 */
                1_i64 => 13, /* unrecovered variant at 0x12da190 */
                2_i64 => 15, /* unrecovered variant at 0x12da190 */
                3_i64 => 17, /* unrecovered variant at 0x12da190 */
                _ => 22, /* unrecovered default arm at 0x12da190 */
            });
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(13);
        }
        13 => {
            l.a4 = (0_i64 as f32);
            return Some(49);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v9 = (0_i64 as u32);
            // *(float *)&v10 = a2[2];
            // *(_DWORD *)a1 = result;
            // *(_DWORD *)(a1 + 4) = v9;
            // *(_QWORD *)(a1 + 8) = v10;
            l._ret = l.result;
            return None;
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v6 = (0_i64 as u64);
            l.v8 = (0_i64 != 0_i64);
            return Some(if ((l.v8 as i64) != 0_i64) { 18 } else { 20 });
        }
        18 => {
            return Some(45);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(49);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(52);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(55);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(58);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.result = 0_i64;
            l.v7 = 1_i64;
            return Some(if (0_i64 >= 4_i64) { 31 } else { 32 });
        }
        31 => {
            l.v7 = (0_i64.wrapping_sub(4_i64));
            return Some(32);
        }
        32 => {
            return Some(match l.v7 {
                0_i64 => 34, /* unrecovered variant at 0x12da190 */
                1_i64 => 37, /* unrecovered variant at 0x12da190 */
                2_i64 => 51, /* unrecovered variant at 0x12da190 */
                3_i64 => 54, /* unrecovered variant at 0x12da190 */
                4_i64 => 57, /* unrecovered variant at 0x12da190 */
                _ => 60, /* unrecovered default arm at 0x12da190 */
            });
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(35);
        }
        35 => {
            // *(_DWORD *)a1 = 4;
            return Some(60);
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.v6 = (l.result as u64);
            return Some(match l.result {
                0_i64 => 39, /* unrecovered variant at 0x12da190 */
                1_i64 => 40, /* unrecovered variant at 0x12da190 */
                2_i64 => 42, /* unrecovered variant at 0x12da190 */
                3_i64 => 43, /* unrecovered variant at 0x12da190 */
                _ => 48, /* unrecovered default arm at 0x12da190 */
            });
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

// split-helper 2/2 | addr=0x12da190 | source=crates/kr-ui/src/anim.rs:? | blocks=40..62
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_12da190_part1(l: &mut Locals12DA190, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            l.a4 = (0_i64 as f32);
            return Some(48);
        }
        41 => {
            return Some(42);
        }
        42 => {
            // JUMPOUT: JUMPOUT(0x12DA241);
            return Some(43);
        }
        43 => {
            l.v6 = (0_i64 as u64);
            l.v8 = (0_i64 != 0_i64);
            return Some(if ((l.v8 as i64) != 0_i64) { 44 } else { 46 });
        }
        44 => {
            return Some(45);
        }
        45 => {
            panic!("BUG()");
            return Some(46);
        }
        46 => {
            l._ret = l.result;
            return None;
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(49);
        }
        49 => {
            // *(_DWORD *)a1 = result;
            // *(float *)(a1 + 4) = a4;
            // *(_QWORD *)(a1 + 8) = v6;
            return Some(60);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(52);
        }
        52 => {
            // *(_DWORD *)a1 = 6;
            return Some(60);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(55);
        }
        55 => {
            // *(_DWORD *)a1 = 7;
            return Some(60);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(58);
        }
        58 => {
            // *(_DWORD *)a1 = 8;
            return Some(60);
        }
        59 => {
            return Some(60);
        }
        60 => {
            l._ret = l.result;
            return None;
        }
        61 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-hexrays | addr=0x12da190 | size=177B | source=crates/kr-ui/src/anim.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_12da190(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: f32) -> i64 {
    let mut l = Locals12DA190 {
        a1,
        a2,
        a3,
        a4,
        result: 0_i64,
        v10: 0_i64,
        v5: 0_i64,
        v6: 0_u64,
        v7: 0_i64,
        v8: false,
        v9: 0_u32,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_12da190_part0(&mut l, _pc),
            1 => sub_12da190_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-hexrays | addr=0x12da290 | size=116B | source=crates/kr-ui/src/anim.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_12da290(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: f32) -> i64 {
    // sub_12DA190(a1, a2, a3, a4);
    // sub_12DA190(a1 + 16, a2 + 4, a3 + 4, a4);
    // sub_12DA190(a1 + 32, a2 + 8, a3 + 8, a4);
    return 0_i64;
    0_i64
}

// evidence=ida-hexrays | addr=0x12da310 | size=116B | source=crates/kr-ui/src/anim.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_12da310(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: f32) -> i64 {
    // ((void (*)(void))sub_12DA390)();
    // sub_12DA390(a1 + 16, a2 + 16, a3 + 16, a4);
    // sub_12DA390(a1 + 32, a2 + 32, a3 + 32, a4);
    return 0_i64;
    0_i64
}

// evidence=ida-hexrays | addr=0x12da390 | size=391B | source=crates/kr-ui/src/anim.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_12da390(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: f32) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v11: f64 = 0.0_f64;
    let mut v12: f32 = 0.0_f32;
    let mut v14: f32 = 0.0_f32;
    let mut v15: f32 = 0.0_f32;
    let mut v16: f32 = 0.0_f32;
    let mut v4: f32 = 0.0_f32;
    let mut v6: f32 = 0.0_f32;
    let mut v7: f32 = 0.0_f32;
    let mut v8: i64 = 0_i64;
    let mut v9: f64 = 0.0_f64;
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v4 = ((a4 as i64) as f32);
                _pc = match 0_i64 {
                    0_i64 => 2, /* unrecovered variant at 0x12da390 */
                    1_i64 => 16, /* unrecovered variant at 0x12da390 */
                    2_i64 => 30, /* unrecovered variant at 0x12da390 */
                    3_i64 => 41, /* unrecovered variant at 0x12da390 */
                    _ => 57, /* unrecovered default arm at 0x12da390 */
                };
            }
            1 => {
                _pc = 2;
            }
            2 => {
                _pc = if (0_i64 != 0_i64) { 3 } else { 14 };
            }
            3 => {
                v6 = (0_i64 as f32);
                v7 = (0_i64 as f32);
                _pc = match 0_i64 {
                    0_i64 => 5, /* unrecovered variant at 0x12da390 */
                    1_i64 => 7, /* unrecovered variant at 0x12da390 */
                    2_i64 => 9, /* unrecovered variant at 0x12da390 */
                    3_i64 => 11, /* unrecovered variant at 0x12da390 */
                    _ => 13, /* unrecovered default arm at 0x12da390 */
                };
            }
            4 => {
                _pc = 5;
            }
            5 => {
                _pc = 44;
            }
            6 => {
                _pc = 7;
            }
            7 => {
                _pc = 47;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                _pc = 50;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                _pc = 53;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                // *(float *)(a1 + 4) = (float)(a4 * (float)(a3[1] - *(float *)(a2 + 4))) + *(float *)(a2 + 4);
                result = 0_i64;
                _pc = 57;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                _pc = if (0_i64 != 1_i64) { 17 } else { 28 };
            }
            17 => {
                v7 = (0_i64 as f32);
                v6 = (0_i64 as f32);
                _pc = match 0_i64 {
                    0_i64 => 19, /* unrecovered variant at 0x12da390 */
                    1_i64 => 21, /* unrecovered variant at 0x12da390 */
                    2_i64 => 23, /* unrecovered variant at 0x12da390 */
                    3_i64 => 25, /* unrecovered variant at 0x12da390 */
                    _ => 27, /* unrecovered default arm at 0x12da390 */
                };
            }
            18 => {
                _pc = 19;
            }
            19 => {
                _pc = 44;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                _pc = 47;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                _pc = 50;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                _pc = 53;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                _pc = 28;
            }
            28 => {
                // *(float *)(a1 + 4) = (float)(a4 * (float)(a3[1] - *(float *)(a2 + 4))) + *(float *)(a2 + 4);
                result = 1_i64;
                _pc = 57;
            }
            29 => {
                _pc = 30;
            }
            30 => {
                v6 = (0_i64 as f32);
                v7 = (0_i64 as f32);
                _pc = match 0_i64 {
                    0_i64 => 32, /* unrecovered variant at 0x12da390 */
                    1_i64 => 34, /* unrecovered variant at 0x12da390 */
                    2_i64 => 36, /* unrecovered variant at 0x12da390 */
                    3_i64 => 38, /* unrecovered variant at 0x12da390 */
                    _ => 40, /* unrecovered default arm at 0x12da390 */
                };
            }
            31 => {
                _pc = 32;
            }
            32 => {
                _pc = 44;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                _pc = 47;
            }
            35 => {
                _pc = 36;
            }
            36 => {
                _pc = 50;
            }
            37 => {
                _pc = 38;
            }
            38 => {
                _pc = 53;
            }
            39 => {
                _pc = 40;
            }
            40 => {
                _pc = 41;
            }
            41 => {
                v8 = a3;
                v9 = (0_i64 as f64);
                v7 = (0_i64 as f32);
                v4 = ((a4 as i64) as f32);
                a3 = v8;
                v6 = (0_i64 as f32);
                _pc = match 0_i64 {
                    0_i64 => 43, /* unrecovered variant at 0x12da390 */
                    1_i64 => 46, /* unrecovered variant at 0x12da390 */
                    2_i64 => 49, /* unrecovered variant at 0x12da390 */
                    3_i64 => 52, /* unrecovered variant at 0x12da390 */
                    _ => 55, /* unrecovered default arm at 0x12da390 */
                };
            }
            42 => {
                _pc = 43;
            }
            43 => {
                _pc = 44;
            }
            44 => {
                // *(float *)&v11 = a3[1];
                v12 = (0_i64 as f32);
                _pc = 55;
            }
            45 => {
                _pc = 46;
            }
            46 => {
                _pc = 47;
            }
            47 => {
                v12 = (0_i64 as f32);
                v11 = ((((v11 as i64) & !0xFFFF_FFFF_i64) | (0_i64 & 0xFFFF_FFFF_i64)) as f64);
                _pc = 55;
            }
            48 => {
                _pc = 49;
            }
            49 => {
                _pc = 50;
            }
            50 => {
                // *(float *)&v11 = a3[1];
                v12 = (0_i64 as f32);
                _pc = 55;
            }
            51 => {
                _pc = 52;
            }
            52 => {
                _pc = 53;
            }
            53 => {
                v15 = ((v6 as i64) as f32);
                v16 = ((v7 as i64) as f32);
                v14 = ((v4 as i64) as f32);
                v11 = (0_i64 as f64);
                v12 = (0_i64 as f32);
                v6 = ((v15 as i64) as f32);
                v7 = ((v16 as i64) as f32);
                v4 = ((v14 as i64) as f32);
                _pc = 55;
            }
            54 => {
                _pc = 55;
            }
            55 => {
                // *(float *)(a1 + 4) = (float)((float)(*(float *)&v11 - v6) * v4) + v6;
                // *(float *)(a1 + 8) = (float)((float)(v12 - v7) * v4) + v7;
                result = 2_i64;
                _pc = 57;
            }
            56 => {
                _pc = 57;
            }
            57 => {
                // *(_DWORD *)a1 = result;
                return result;
            }
            58 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}
