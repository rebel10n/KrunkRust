// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-platform/src/hitch.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

#[repr(C)]
struct HitchThreadArc {
    refcount: std::sync::atomic::AtomicI64,
    _pad: i64,
    tid: i64,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct HitchTimespec {
    tv_sec: i64,
    tv_nsec: i64,
}

static DWORD_3283DA8: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(1);
static DWORD_3283EF8: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(1);
static QWORD_3283EE8: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
static DWORD_3283EE0: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
static HITCH_MAIN_TID: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
static NEXT_THREAD_ID: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(1);

std::thread_local! {
    static TLS_THREAD_ARC: std::cell::Cell<*mut HitchThreadArc> = const { std::cell::Cell::new(core::ptr::null_mut()) };
}

fn read_tls_thread_ptr(_offset: u64) -> u64 {
    TLS_THREAD_ARC.with(|c| {
        let p = c.get();
        if p.is_null() {
            0
        } else {
            (p as u64).wrapping_add(16)
        }
    })
}

fn init_tls_thread_arc_224f20() -> *mut HitchThreadArc {
    TLS_THREAD_ARC.with(|c| {
        let p = c.get();
        if !p.is_null() {
            unsafe { (*p).refcount.fetch_add(1, std::sync::atomic::Ordering::Relaxed) };
            return p;
        }
        let tid = NEXT_THREAD_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let boxed = Box::new(HitchThreadArc {
            refcount: std::sync::atomic::AtomicI64::new(2),
            _pad: 0,
            tid,
        });
        let raw = Box::into_raw(boxed);
        c.set(raw);
        raw
    })
}

unsafe fn drop_thread_arc_182f2d0(ptr: *mut HitchThreadArc) {
    if !ptr.is_null() {
        let _ = Box::from_raw(ptr);
    }
}

fn init_main_tid_once_1ab061(tp: &HitchTimespec) {
    HITCH_MAIN_TID.store(tp.tv_sec, std::sync::atomic::Ordering::Release);
    DWORD_3283DA8.store(0, std::sync::atomic::Ordering::Release);
}

fn init_hitch_log_once_1ab010() {
    DWORD_3283EF8.store(0, std::sync::atomic::Ordering::Release);
}

fn report_cputime_err_225270(
    flag: &std::sync::atomic::AtomicI32,
    _level: i32,
    _tp: &HitchTimespec,
    _fmt: usize,
    _loc: usize,
) {
    flag.store(0, std::sync::atomic::Ordering::Relaxed);
}

#[inline]
fn ofsub_u64(a: u64, b: u64) -> bool {
    (a as i64).overflowing_sub(b as i64).1
}

#[inline]
unsafe fn interlocked_inc64(ptr: *const std::sync::atomic::AtomicI64) -> i64 {
    (*ptr).fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1
}

#[inline]
unsafe fn interlocked_dec64(ptr: *const std::sync::atomic::AtomicI64) -> i64 {
    (*ptr).fetch_sub(1, std::sync::atomic::Ordering::AcqRel) - 1
}

#[cold]
#[inline(never)]
fn hitch_bug_trap() -> ! {
    panic!("hitch thread Arc refcount overflow");
}

#[cfg(target_os = "linux")]
extern "C" {
    fn clock_gettime(clk_id: i32, tp: *mut HitchTimespec) -> i32;
}

unsafe fn hitch_clock_gettime(clk_id: i32, tp: *mut HitchTimespec) -> i32 {
    #[cfg(target_os = "linux")]
    {
        clock_gettime(clk_id, tp)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = clk_id;
        (*tp).tv_sec = 0;
        (*tp).tv_nsec = 0;
        0
    }
}

// evidence=ida-playable | addr=0xb6adf0 | size=536B | source=crates/kr-platform/src/hitch.rs:92
// attributed_module=kr_platform::hitch | attr_crate=kr-platform | attr_source=crates/kr-platform/src/hitch.rs:92 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_b6adf0() {
    use self::drop_thread_arc_182f2d0 as sub_182f2d0;
    use self::env_var_os_182f320 as sub_182f320;
    use self::hitch_bug_trap as BUG;
    use self::hitch_c_free as free;
    use self::hitch_clock_gettime as clock_gettime;
    use self::hitch_strcpy as strcpy;
    use self::init_hitch_log_once_1ab010 as sub_1ab010;
    use self::init_main_tid_once_1ab061 as sub_1ab061;
    use self::init_tls_thread_arc_224f20 as sub_224f20;
    use self::interlocked_dec64 as _InterlockedDecrement64;
    use self::interlocked_inc64 as _InterlockedIncrement64;
    use self::ofsub_u64 as __OFSUB__;
    use self::read_tls_thread_ptr as __readfsqword;
    use self::report_cputime_err_225270 as sub_225270;
    use self::sse_andnot_si128 as _mm_andnot_si128;
    use self::sse_cmpeq_epi8 as _mm_cmpeq_epi8;
    use self::sse_load_si128 as _mm_load_si128;
    use self::sse_loadl_epi64 as _mm_loadl_epi64;
    use self::sse_movemask_epi8 as _mm_movemask_epi8;
    use self::sse_or_si128 as _mm_or_si128;
    use self::sse_packs_epi16 as _mm_packs_epi16;
    use self::sse_unpacklo_epi8 as _mm_unpacklo_epi8;
    use std::sync::atomic::Ordering;

    let cached = HITCH_ENABLED_CACHE.load(Ordering::Relaxed);
    if cached == 1 {
        return;
    }

    unsafe {
        let mut tp_buf = [0u8; 392];
        let mut env_res = [0i64; 3];
        let v0: u64;
        let v1: bool;

        if cached != 2 {
            strcpy(tp_buf.as_mut_ptr(), "KR_HITCH");
            let v4 = _mm_loadl_epi64(tp_buf.as_ptr().add(1));
            let v5 = _mm_cmpeq_epi8([0u8; 16], _mm_unpacklo_epi8(v4, v4));
            let si128 = _mm_load_si128(&XMMWORD_1FA43E0);
            let v7 = _mm_or_si128(_mm_andnot_si128(v5, si128), _mm_andnot_si128(si128, v5));
            let v8: *mut u8;
            let mut goto_err = false;
            if (_mm_movemask_epi8(_mm_packs_epi16(v7, v7)) as u8) == 0xFF {
                sub_182f320(&mut env_res, tp_buf.as_ptr());
                v8 = env_res[1] as *mut u8;
                if env_res[0] != -2 {
                    if env_res[0] != -1 {
                        let v9 = env_res[2];
                        if env_res[0] != 0 {
                            free(env_res[1] as *mut u8);
                        }
                        if v9 != 0 {
                            HITCH_ENABLED_CACHE.store(2, Ordering::Relaxed);
                            v0 = __readfsqword(0xFFFF_FFB0_u64);
                            v1 = __OFSUB__(v0, 2);
                        } else {
                            HITCH_ENABLED_CACHE.store(1, Ordering::Relaxed);
                            return;
                        }
                    } else {
                        HITCH_ENABLED_CACHE.store(1, Ordering::Relaxed);
                        return;
                    }
                } else {
                    goto_err = true;
                    v0 = 0;
                    v1 = false;
                }
            } else {
                v8 = core::ptr::null_mut();
                goto_err = true;
                v0 = 0;
                v1 = false;
            }
            if goto_err {
                let tag = (v8 as usize as u8) & 3;
                if tag.wrapping_sub(2) >= 2 && tag != 0 && !v8.is_null() {
                    let drop_fn: unsafe extern "C" fn(*mut u8) =
                        core::mem::transmute((v8.add(23) as *const usize).read_unaligned());
                    drop_fn(v8.sub(1));
                }
                HITCH_ENABLED_CACHE.store(1, Ordering::Relaxed);
                return;
            }
        } else {
            v0 = __readfsqword(0xFFFF_FFB0_u64);
            v1 = __OFSUB__(v0, 2);
        }

        let v3: *mut HitchThreadArc = if v0 <= 2 {
            sub_224f20()
        } else {
            let arc_ptr = (v0.wrapping_sub(16)) as *mut HitchThreadArc;
            let v2 = _InterlockedIncrement64(&(*arc_ptr).refcount);
            if ((v2 < 0) ^ v1) | (v2 == 0) {
                BUG();
            }
            arc_ptr
        };

        let mut tp = HitchTimespec {
            tv_sec: *((v3 as *const u8).add(16) as *const i64),
            tv_nsec: 0,
        };

        let need_drop = if DWORD_3283DA8.load(Ordering::Acquire) != 0 {
            let v10 = v3;
            sub_1ab061(&tp);
            _InterlockedDecrement64(&(*v10).refcount) == 0
        } else {
            _InterlockedDecrement64(&(*v3).refcount) == 0
        };

        if need_drop {
            sub_182f2d0(v3);
        }

        if DWORD_3283EF8.load(Ordering::Acquire) != 0 {
            sub_1ab010();
        }
        if QWORD_3283EE8.load(Ordering::Relaxed) == 0 {
            return;
        }

        tp = HitchTimespec::default();
        if clock_gettime(3, &mut tp) != 0 && DWORD_3283EE0.load(Ordering::Relaxed) != 0 {
            env_res[0] = (env_res[0] & !0xFF) | 1;
            tp.tv_sec = env_res.as_ptr() as i64;
            sub_225270(&DWORD_3283EE0, 0, &tp, 0, 0);
        }
    }
}

// split-locals | addr=0xb71920 | source=crates/kr-platform/src/hitch.rs:92 | blocks=392 | chunks=10
#[allow(dead_code)]
struct LocalsB71920 {
    a1: i64,
    i: i64,
    j: i64,
    k: i64,
    m: i64,
    n: u64,
    na: u64,
    nb: u64,
    ptr: i64,
    s1: i64,
    s1a: i64,
    s1b: u64,
    s1c: i16,
    s1d: f64,
    si128: i128,
    v1: i64,
    v10: u64,
    v100: u64,
    v101: u64,
    v102: i64,
    v103: i64,
    v104: u64,
    v105: i64,
    v106: i64,
    v107: u64,
    v108: i64,
    v109: i32,
    v11: i64,
    v110: i8,
    v111: i64,
    v112: u64,
    v113: i8,
    v114: u32,
    v115: i64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: u64,
    v120: i8,
    v121: i64,
    v122: i64,
    v123: u64,
    v124: u64,
    v125: u64,
    v126: u64,
    v127: i64,
    v128: u64,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: u64,
    v132: i64,
    v133: i64,
    v134: i64,
    v135: u64,
    v136: i32,
    v137: i64,
    v138: i64,
    v139: i64,
    v14: i32,
    v140: i64,
    v141: i16,
    v142: i64,
    v143: i64,
    v144: i64,
    v145: i64,
    v146: u64,
    v147: u64,
    v148: u64,
    v149: i64,
    v15: i8,
    v150: u32,
    v151: i64,
    v152: i32,
    v153: i64,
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
    v165: u64,
    v166: u64,
    v167: i64,
    v168: i64,
    v169: i64,
    v17: u64,
    v170: i64,
    v171: i64,
    v172: i64,
    v173: i64,
    v174: f64,
    v176: f64,
    v177: u64,
    v178: u64,
    v179: i64,
    v180: u32,
    v181: i16,
    v182: i8,
    v183: i8,
    v19: i128,
    v192: i8,
    v193: i32,
    v194: u64,
    v195: i64,
    v196: u64,
    v197: i64,
    v198: u64,
    v199: u64,
    v2: i64,
    v20: i128,
    v200: u64,
    v201: i64,
    v202: i64,
    v203: i8,
    v204: u64,
    v205: i64,
    v206: u64,
    v207: i64,
    v208: u64,
    v209: f64,
    v210: u64,
    v211: i32,
    v212: i8,
    v213: i32,
    v214: i64,
    v215: i64,
    v216: i64,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: i128,
    v220: i64,
    v221: i64,
    v222: u64,
    v223: i64,
    v224: i64,
    v225: f64,
    v226: f64,
    v227: i64,
    v228: u64,
    v229: u64,
    v23: i64,
    v230: i64,
    v231: i64,
    v233: i64,
    v235: i64,
    v237: i64,
    v239: i64,
    v24: i64,
    v241: i64,
    v242: i64,
    v243: i64,
    v244: i64,
    v245: i64,
    v246: i64,
    v247: i64,
    v248: i64,
    v249: i64,
    v25: i64,
    v250: i64,
    v26: i64,
    v27: i64,
    v28: i8,
    v29: i64,
    v3: f64,
    v30: i64,
    v31: u64,
    v32: u64,
    v33: i64,
    v34: i64,
    v35: u64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: i64,
    v40: i64,
    v41: u64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: u64,
    v46: u64,
    v47: i32,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i16,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: u64,
    v58: u64,
    v59: u64,
    v6: i8,
    v60: i64,
    v61: i64,
    v62: u32,
    v63: u64,
    v64: i64,
    v65: i64,
    v66: i32,
    v67: i64,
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
    v78: i16,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: u64,
    v88: i8,
    v89: u32,
    v9: i64,
    v90: i32,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i8,
    v97: i64,
    v98: i64,
    v99: f64,
}

// split-helper 1/10 | addr=0xb71920 | source=crates/kr-platform/src/hitch.rs:92 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b71920_part0(l: &mut LocalsB71920, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andnot_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_packs_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let strcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f320 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            // struct timespec tp;
            return Some(if (l.a1 != 1_i64) { 1 } else { 3 });
        }
        1 => {
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v1 = l.a1;
            l.s1d = ((l.a1.wrapping_add(8_i64)) as f64);
            l.v3 = ((sub_b68380(&[l.a1]).wrapping_sub((l.s1d as i64))) as f64);
            l.v209 = ((l.v3 as i64) as f64);
            l.v4 = 0_i64;
            return Some(if ((((1000.0_f64).to_bits() as i64).wrapping_mul((l.v3 as i64))) >= ((0.0_f64).to_bits() as i64)) { 4 } else { 5 });
        }
        4 => {
            l.v4 = (((1000.0_f64).to_bits() as i64).wrapping_mul((l.v3 as i64)));
            return Some(5);
        }
        5 => {
            l.v5 = -1_i64;
            return Some(if ((((1000.0_f64).to_bits() as i64).wrapping_mul((l.v3 as i64))) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 6 } else { 7 });
        }
        6 => {
            l.v5 = l.v4;
            return Some(7);
        }
        7 => {
            l.s1 = (l.v1.wrapping_add(4_i64));
            l.n = ((l.v1.wrapping_add(5_i64)) as u64);
            return Some(if (0_i64 == 1_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(202);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(if (0_i64 != 2_i64) { 11 } else { 33 });
        }
        11 => {
            let _ = strcpy(&[0_i64, ("KR_HITCH".as_ptr() as i64)]);
            l.v19 = (_mm_loadl_epi64(&[(0_i64.wrapping_add(1_i64))]) as i128);
            l.v20 = (_mm_cmpeq_epi8(&[0_i64, _mm_unpacklo_epi8(&[(l.v19 as i64), (l.v19 as i64)])]) as i128);
            l.si128 = (_mm_load_si128(&[0_i64]) as i128);
            l.v22 = (_mm_or_si128(&[_mm_andnot_si128(&[(l.v20 as i64), (l.si128 as i64)]), _mm_andnot_si128(&[(l.si128 as i64), (l.v20 as i64)])]) as i128);
            return Some(if (_mm_movemask_epi8(&[_mm_packs_epi16(&[(l.v22 as i64), (l.v22 as i64)])]) == 255_i64) { 12 } else { 27 });
        }
        12 => {
            let _ = sub_182f320(&[l.v231, 0_i64]);
            l.v23 = l.ptr;
            return Some(if (l.v231 != -2_i64) { 13 } else { 26 });
        }
        13 => {
            return Some(if (l.v231 != -1_i64) { 14 } else { 23 });
        }
        14 => {
            l.v24 = l.v233;
            return Some(if (l.v231 != 0_i64) { 15 } else { 16 });
        }
        15 => {
            let _ = free(&[l.ptr]);
            return Some(16);
        }
        16 => {
            return Some(if (l.v24 != 0_i64) { 17 } else { 22 });
        }
        17 => {
            let _ = (0_i64, 2_i64);
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 18 } else { 20 });
        }
        18 => {
            return Some(37);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(35);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(24);
        }
        24 => {
            let _ = (0_i64, 1_i64);
            return Some(202);
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(28);
        }
        27 => {
            l.v23 = 0_i64;
            return Some(28);
        }
        28 => {
            return Some(if ((((l.v23 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v23 & 3_i64) != 0_i64)) { 29 } else { 31 });
        }
        29 => {
            let _ = (l.v23.wrapping_sub(1_i64));
            let _ = (0_i64, 1_i64);
            return Some(202);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(24);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) != 0_i64) { 34 } else { 36 });
        }
        34 => {
            return Some(35);
        }
        35 => {
            let _ = sub_220730(&[0_i64]);
            return Some(36);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(if ((2_i64.wrapping_mul(0_i64)) != 0_i64) { 38 } else { 53 });
        }
        38 => {
            l.v96 = (sub_220540(&[l.v2]) as i8);
            return Some(if (0_i64 != 0_i64) { 39 } else { 44 });
        }
        39 => {
            return Some(if ((l.v96 as i64) != 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/10 | addr=0xb71920 | source=crates/kr-platform/src/hitch.rs:92 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b71920_part1(l: &mut LocalsB71920, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(195);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(199);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v6 = (((l.v96 as i64) ^ 1_i64) as i8);
            l.v7 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 45 } else { 47 });
        }
        45 => {
            return Some(60);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v97 = malloc(&[368_i64]);
            return Some(if (l.v97 != 0_i64) { 49 } else { 51 });
        }
        49 => {
            l.v16 = l.v97;
            let _ = ((l.v97.wrapping_add(44_i64)), 0_i64);
            let _ = (0_i64, l.v97);
            let _ = (0_i64, 0_i64);
            let _ = ((l.v97.wrapping_add(181_i64)), 1_i64);
            let _ = (l.v97, l.s1);
            let _ = ((l.v97.wrapping_add(1_i64)), (l.n as i64));
            let _ = ((l.v97.wrapping_add(11_i64)), 0_i64);
            l.v10 = (0_i64 as u64);
            return Some(192);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(95);
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(if (0_i64 != 0_i64) { 54 } else { 56 });
        }
        54 => {
            return Some(195);
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v6 = (0_i64 as i8);
            l.v7 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 57 } else { 59 });
        }
        57 => {
            return Some(48);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(60);
        }
        60 => {
            l.v192 = ((l.v6 as i64) as i8);
            l.v197 = l.v5;
            l.v207 = l.v1;
            l.v8 = 0_i64;
            return Some(61);
        }
        61 => {
            return Some(if true { 62 } else { 79 });
        }
        62 => {
            l.v178 = ((l.v7.wrapping_add(362_i64)) as u64);
            l.v9 = (16_i64.wrapping_mul((l.v178 as i64)));
            l.v10 = (-1_i64 as u64);
            l.v172 = l.v7;
            return Some(63);
        }
        63 => {
            return Some(if (l.v9 == 0_i64) { 64 } else { 66 });
        }
        64 => {
            l.v17 = ((l.v178 as i64) as u64);
            l.v10 = ((l.v178 as i64) as u64);
            l.v16 = l.v172;
            return Some(75);
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v11 = (l.v7.wrapping_add(16_i64));
            l.v12 = ((l.v7.wrapping_add(8_i64)) as u64);
            l.v13 = ((l.n as i64).wrapping_sub((l.v12 as i64)));
            return Some(if ((l.n as i64) < (l.v12 as i64)) { 67 } else { 68 });
        }
        67 => {
            l.v12 = ((l.n as i64) as u64);
            return Some(68);
        }
        68 => {
            l.v14 = (memcmp(&[l.s1, l.v7, (l.v12 as i64)]) as i32);
            return Some(if ((l.v14 as i64) != 0_i64) { 69 } else { 70 });
        }
        69 => {
            l.v13 = (l.v14 as i64);
            return Some(70);
        }
        70 => {
            l.v15 = (((if (l.v13 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v13 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v10 = (l.v10 as i64).wrapping_add(1_i64) as u64;
            l.v9 = (l.v9 as i64).wrapping_sub(16_i64);
            l.v7 = l.v11;
            return Some(if ((l.v15 as i64) == 1_i64) { 63 } else { 71 });
        }
        71 => {
            return Some(if ((l.v15 as i64) == 0_i64) { 72 } else { 74 });
        }
        72 => {
            l.v1 = l.v207;
            l.v5 = l.v197;
            l.v16 = l.v172;
            return Some(193);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v16 = l.v172;
            l.v17 = ((l.v178 as i64) as u64);
            return Some(75);
        }
        75 => {
            return Some(if (0_i64 == 0_i64) { 76 } else { 78 });
        }
        76 => {
            return Some(79);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v7 = (l.v16.wrapping_add(((l.v10 as i64).wrapping_add(46_i64))));
            return Some(61);
        }
        79 => {
            return Some(if ((l.v17 as i64) < 11_i64) { 80 } else { 84 });
        }
        _ => None,
    }
}

// split-helper 3/10 | addr=0xb71920 | source=crates/kr-platform/src/hitch.rs:92 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b71920_part2(l: &mut LocalsB71920, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v25 = (2_i64.wrapping_mul((l.v10 as i64)));
            l.v26 = (l.v16.wrapping_add((2_i64.wrapping_mul((l.v10 as i64)))));
            return Some(if ((l.v17 as i64) > (l.v10 as i64)) { 81 } else { 82 });
        }
        81 => {
            let _ = memmove(&[(l.v16.wrapping_add((l.v25.wrapping_add(2_i64)))), (l.v16.wrapping_add((2_i64.wrapping_mul((l.v10 as i64))))), (16_i64.wrapping_mul(((l.v17 as i64).wrapping_sub((l.v10 as i64)))))]);
            let _ = memmove(&[(l.v172.wrapping_add(((l.v25.wrapping_mul(8_i64)).wrapping_add(192_i64)))), (l.v172.wrapping_add(((l.v25.wrapping_mul(8_i64)).wrapping_add(176_i64)))), (16_i64.wrapping_mul(((l.v17 as i64).wrapping_sub((l.v10 as i64)))))]);
            l.v16 = l.v172;
            return Some(82);
        }
        82 => {
            let _ = (l.v26, l.s1);
            let _ = ((l.v26.wrapping_add(1_i64)), (l.n as i64));
            let _ = ((l.v16.wrapping_add((l.v25.wrapping_add(22_i64)))), 0_i64);
            let _ = ((l.v16.wrapping_add(181_i64)), ((l.v17 as i64).wrapping_add(1_i64)));
            return Some(190);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(if ((l.v10 as i64) >= 5_i64) { 85 } else { 92 });
        }
        85 => {
            return Some(if ((l.v10 as i64) == 5_i64) { 86 } else { 87 });
        }
        86 => {
            l.v28 = (0_i64 as i8);
            l.v27 = 5_i64;
            return Some(91);
        }
        87 => {
            return Some(if ((l.v10 as i64) == 6_i64) { 88 } else { 89 });
        }
        88 => {
            l.v27 = 5_i64;
            l.v28 = (1_i64 as i8);
            l.v10 = (0_i64 as u64);
            return Some(90);
        }
        89 => {
            l.v10 = ((l.v10 as i64).wrapping_sub(7_i64) as u64);
            l.v27 = 6_i64;
            l.v28 = (1_i64 as i8);
            return Some(90);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(93);
        }
        92 => {
            l.v27 = 4_i64;
            l.v28 = (0_i64 as i8);
            return Some(93);
        }
        93 => {
            l.v29 = malloc(&[368_i64]);
            return Some(if (l.v29 == 0_i64) { 94 } else { 96 });
        }
        94 => {
            return Some(95);
        }
        95 => {
            let _ = sub_16c986(&[8_i64, 368_i64]);
            return Some(96);
        }
        96 => {
            l.v30 = l.v29;
            let _ = ((l.v29.wrapping_add(44_i64)), 0_i64);
            l.v31 = (((l.v172.wrapping_add(362_i64)).wrapping_add((!l.v27))) as u64);
            let _ = ((l.v29.wrapping_add(181_i64)), (l.v31 as i64));
            return Some(if ((l.v31 as i64) >= 12_i64) { 97 } else { 99 });
        }
        97 => {
            return Some(98);
        }
        98 => {
            let _ = sub_172550(&[0_i64, (l.v31 as i64), 11_i64, 0_i64]);
            return Some(99);
        }
        99 => {
            l.v204 = ((l.v172.wrapping_add(((16_i64.wrapping_mul(l.v27)).wrapping_add(184_i64)))) as u64);
            l.v214 = (l.v172.wrapping_add(((16_i64.wrapping_mul(l.v27)).wrapping_add(176_i64))));
            l.v202 = (l.v172.wrapping_add((16_i64.wrapping_mul(l.v27))));
            l.v216 = (l.v172.wrapping_add(((16_i64.wrapping_mul(l.v27)).wrapping_add(8_i64))));
            l.v32 = ((16_i64.wrapping_mul((l.v31 as i64))) as u64);
            let _ = memcpy(&[l.v29, (l.v172.wrapping_add(((16_i64.wrapping_mul(l.v27)).wrapping_add(16_i64)))), (l.v32 as i64)]);
            let _ = memcpy(&[(l.v30.wrapping_add(88_i64)), (l.v172.wrapping_add(((16_i64.wrapping_mul(l.v27)).wrapping_add(192_i64)))), (l.v32 as i64)]);
            l.v33 = l.v172;
            let _ = ((l.v172.wrapping_add(362_i64)), l.v27);
            l.v34 = l.v30;
            return Some(if ((l.v28 as i64) == 0_i64) { 100 } else { 101 });
        }
        100 => {
            l.v34 = l.v172;
            return Some(101);
        }
        101 => {
            l.v35 = ((l.v34.wrapping_add(362_i64)) as u64);
            l.v36 = (16_i64.wrapping_mul((l.v10 as i64)));
            l.v37 = (l.v34.wrapping_add((16_i64.wrapping_mul((l.v10 as i64)))));
            return Some(if ((l.v35 as i64) > (l.v10 as i64)) { 102 } else { 103 });
        }
        102 => {
            let _ = memmove(&[(l.v34.wrapping_add((l.v36.wrapping_add(16_i64)))), (l.v34.wrapping_add(l.v36)), (16_i64.wrapping_mul(((l.v35 as i64).wrapping_sub((l.v10 as i64)))))]);
            let _ = memmove(&[(l.v34.wrapping_add((l.v36.wrapping_add(192_i64)))), (l.v34.wrapping_add((l.v36.wrapping_add(176_i64)))), (16_i64.wrapping_mul(((l.v35 as i64).wrapping_sub((l.v10 as i64)))))]);
            l.v37 = (l.v34.wrapping_add(l.v36));
            l.v33 = l.v172;
            return Some(103);
        }
        103 => {
            let _ = (l.v37, l.s1);
            let _ = ((l.v37.wrapping_add(1_i64)), (l.n as i64));
            let _ = ((l.v34.wrapping_add((l.v36.wrapping_add(176_i64)))), 0_i64);
            l.v218 = l.v34;
            let _ = ((l.v34.wrapping_add(362_i64)), ((l.v35 as i64).wrapping_add(1_i64)));
            l.v38 = (l.v33.wrapping_add(352_i64));
            l.v39 = 0_i64;
            return Some(104);
        }
        104 => {
            return Some(if true { 105 } else { 173 });
        }
        105 => {
            return Some(if (l.v38 == 0_i64) { 106 } else { 120 });
        }
        106 => {
            l.v74 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 107 } else { 118 });
        }
        107 => {
            l.v75 = 0_i64;
            l.v76 = malloc(&[464_i64]);
            return Some(if (l.v76 == 0_i64) { 108 } else { 110 });
        }
        108 => {
            return Some(109);
        }
        109 => {
            let _ = sub_16c986(&[8_i64, 464_i64]);
            return Some(110);
        }
        110 => {
            let _ = ((l.v76.wrapping_add(44_i64)), 0_i64);
            let _ = ((l.v76.wrapping_add(181_i64)), 0_i64);
            let _ = ((l.v76.wrapping_add(46_i64)), l.v74);
            return Some(if (l.v75 != -1_i64) { 111 } else { 116 });
        }
        111 => {
            let _ = ((l.v74.wrapping_add(352_i64)), l.v76);
            let _ = ((l.v74.wrapping_add(360_i64)), 0_i64);
            let _ = (0_i64, l.v76);
            let _ = (0_i64, (l.v75.wrapping_add(1_i64)));
            return Some(if (l.v39 == l.v75) { 112 } else { 114 });
        }
        112 => {
            let _ = ((l.v76.wrapping_add(181_i64)), 1_i64);
            let _ = (l.v76, l.v202);
            let _ = ((l.v76.wrapping_add(1_i64)), l.v216);
            let _ = ((l.v76.wrapping_add(22_i64)), l.v214);
            let _ = ((l.v76.wrapping_add(23_i64)), (l.v204 as i64));
            let _ = ((l.v76.wrapping_add(47_i64)), l.v30);
            let _ = ((l.v30.wrapping_add(44_i64)), l.v76);
            let _ = ((l.v30.wrapping_add(180_i64)), 1_i64);
            return Some(189);
        }
        113 => {
            return Some(114);
        }
        114 => {
            return Some(115);
        }
        115 => {
            let _ = sub_172620(&[0_i64, 48_i64, 0_i64]);
            return Some(116);
        }
        116 => {
            return Some(117);
        }
        117 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(118);
        }
        118 => {
            return Some(119);
        }
        119 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/10 | addr=0xb71920 | source=crates/kr-platform/src/hitch.rs:92 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b71920_part3(l: &mut LocalsB71920, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v2 = l.v214;
            l.v40 = (l.v33.wrapping_add(360_i64));
            l.v41 = ((l.v38.wrapping_add(362_i64)) as u64);
            l.v173 = l.v38;
            l.v223 = l.v30;
            l.v222 = ((l.v204 as i64) as u64);
            l.v221 = l.v214;
            l.v220 = l.v216;
            l.v219 = l.v202;
            l.v199 = ((l.v41 as i64) as u64);
            return Some(if ((l.v41 as i64) < 11_i64) { 121 } else { 123 });
        }
        121 => {
            return Some(173);
        }
        122 => {
            return Some(123);
        }
        123 => {
            return Some(if (l.v40 >= 5_i64) { 124 } else { 131 });
        }
        124 => {
            return Some(if (l.v40 == 5_i64) { 125 } else { 126 });
        }
        125 => {
            l.v212 = (0_i64 as i8);
            l.v194 = (5_i64 as u64);
            l.v179 = 5_i64;
            return Some(130);
        }
        126 => {
            return Some(if (l.v40 == 6_i64) { 127 } else { 128 });
        }
        127 => {
            l.v212 = (1_i64 as i8);
            l.v179 = 5_i64;
            l.v194 = (0_i64 as u64);
            return Some(129);
        }
        128 => {
            l.v194 = ((l.v40.wrapping_sub(7_i64)) as u64);
            l.v212 = (1_i64 as i8);
            l.v179 = 6_i64;
            return Some(129);
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(132);
        }
        131 => {
            l.v194 = ((l.v33.wrapping_add(360_i64)) as u64);
            l.v179 = 4_i64;
            l.v212 = (0_i64 as i8);
            return Some(132);
        }
        132 => {
            l.v42 = malloc(&[464_i64]);
            return Some(if (l.v42 == 0_i64) { 133 } else { 135 });
        }
        133 => {
            return Some(109);
        }
        134 => {
            return Some(135);
        }
        135 => {
            l.v43 = l.v42;
            l.v224 = l.v39;
            let _ = ((l.v42.wrapping_add(44_i64)), 0_i64);
            l.v31 = (((l.v173.wrapping_add(362_i64)).wrapping_add((!l.v179))) as u64);
            let _ = ((l.v42.wrapping_add(181_i64)), (l.v31 as i64));
            return Some(if ((l.v31 as i64) >= 12_i64) { 136 } else { 138 });
        }
        136 => {
            return Some(98);
        }
        137 => {
            return Some(138);
        }
        138 => {
            l.v30 = l.v42;
            l.v44 = (16_i64.wrapping_mul(l.v179));
            l.v204 = ((l.v173.wrapping_add((l.v44.wrapping_add(184_i64)))) as u64);
            l.v214 = (l.v173.wrapping_add((l.v44.wrapping_add(176_i64))));
            l.v202 = (l.v173.wrapping_add(l.v44));
            l.v216 = (l.v173.wrapping_add((l.v44.wrapping_add(8_i64))));
            l.v45 = ((16_i64.wrapping_mul((l.v31 as i64))) as u64);
            let _ = memcpy(&[l.v42, (l.v173.wrapping_add((l.v44.wrapping_add(16_i64)))), (l.v45 as i64)]);
            let _ = memcpy(&[(l.v43.wrapping_add(88_i64)), (l.v173.wrapping_add((l.v44.wrapping_add(192_i64)))), (l.v45 as i64)]);
            let _ = ((l.v173.wrapping_add(362_i64)), l.v179);
            l.v46 = ((l.v43.wrapping_add(181_i64)) as u64);
            l.v47 = (((l.v46 as i64).wrapping_add(1_i64)) as i32);
            return Some(if ((l.v46 as i64) > 11_i64) { 139 } else { 140 });
        }
        139 => {
            let _ = sub_172550(&[0_i64, ((l.v46 as i64).wrapping_add(1_i64)), 12_i64, 0_i64]);
            return Some(140);
        }
        140 => {
            return Some(if (((l.v199 as i64).wrapping_sub(l.v179)) != (l.v47 as i64)) { 141 } else { 143 });
        }
        141 => {
            return Some(142);
        }
        142 => {
            let _ = sub_172620(&[0_i64, 40_i64, 0_i64]);
            return Some(143);
        }
        143 => {
            let _ = memcpy(&[(l.v43.wrapping_add(184_i64)), (l.v173.wrapping_add(((8_i64.wrapping_mul(l.v179)).wrapping_add(376_i64)))), (8_i64.wrapping_mul((l.v47 as i64)))]);
            l.v48 = ((l.v47 as i64) & 3_i64);
            return Some(if ((l.v46 as i64) < 3_i64) { 144 } else { 149 });
        }
        144 => {
            l.v49 = 0_i64;
            return Some(145);
        }
        145 => {
            return Some(146);
        }
        146 => {
            l.v56 = (l.v43.wrapping_add(((4_i64.wrapping_mul(l.v49)).wrapping_add(184_i64))));
            let _ = ((l.v56.wrapping_add(352_i64)), l.v43);
            let _ = ((l.v56.wrapping_add(360_i64)), 0_i64);
            l.v48 = (l.v48 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v48 != 0_i64) { 145 } else { 147 });
        }
        147 => {
            return Some(155);
        }
        148 => {
            return Some(149);
        }
        149 => {
            l.v50 = ((l.v47 as i64) & 28_i64);
            l.v49 = 0_i64;
            return Some(150);
        }
        150 => {
            l.v51 = (l.v43.wrapping_add(((4_i64.wrapping_mul(l.v49)).wrapping_add(184_i64))));
            let _ = ((l.v51.wrapping_add(352_i64)), l.v43);
            l.v52 = (l.v49 as i16);
            let _ = ((l.v51.wrapping_add(360_i64)), l.v49);
            l.v53 = (l.v43.wrapping_add(((4_i64.wrapping_mul(l.v49)).wrapping_add(188_i64))));
            let _ = ((l.v53.wrapping_add(352_i64)), l.v43);
            let _ = ((l.v53.wrapping_add(360_i64)), (l.v49.wrapping_add(1_i64)));
            l.v54 = (l.v43.wrapping_add(((4_i64.wrapping_mul(l.v49)).wrapping_add(192_i64))));
            let _ = ((l.v54.wrapping_add(352_i64)), l.v43);
            let _ = ((l.v54.wrapping_add(360_i64)), (l.v49.wrapping_add(2_i64)));
            l.v55 = (l.v43.wrapping_add(((4_i64.wrapping_mul(l.v49)).wrapping_add(196_i64))));
            l.v49 = (l.v49 as i64).wrapping_add(4_i64);
            let _ = ((l.v55.wrapping_add(352_i64)), l.v43);
            let _ = ((l.v55.wrapping_add(360_i64)), ((l.v52 as i64).wrapping_add(3_i64)));
            return Some(if (l.v49 != l.v50) { 150 } else { 151 });
        }
        151 => {
            return Some(if (l.v48 != 0_i64) { 152 } else { 154 });
        }
        152 => {
            return Some(146);
        }
        153 => {
            return Some(154);
        }
        154 => {
            return Some(155);
        }
        155 => {
            return Some(if ((l.v212 as i64) == 0_i64) { 156 } else { 157 });
        }
        156 => {
            l.v43 = l.v173;
            return Some(157);
        }
        157 => {
            l.v57 = ((l.v43.wrapping_add(181_i64)) as u64);
            l.v58 = ((l.v194 as i64) as u64);
            l.v59 = (((l.v194 as i64).wrapping_add(1_i64)) as u64);
            l.v60 = (8_i64.wrapping_mul((l.v194 as i64)));
            l.v61 = (l.v43.wrapping_add((8_i64.wrapping_mul((l.v194 as i64)))));
            l.v62 = (((l.v57 as i64).wrapping_sub((l.v194 as i64))) as u32);
            return Some(if ((l.v57 as i64) <= (l.v194 as i64)) { 158 } else { 159 });
        }
        158 => {
            let _ = (l.v61, l.v219);
            let _ = ((l.v61.wrapping_add(1_i64)), l.v220);
            let _ = ((l.v43.wrapping_add((l.v60.wrapping_add(88_i64)))), l.v221);
            let _ = ((l.v43.wrapping_add((l.v60.wrapping_add(92_i64)))), (l.v222 as i64));
            return Some(160);
        }
        159 => {
            l.v213 = (((l.v57 as i64).wrapping_sub((l.v194 as i64))) as i32);
            l.v63 = ((16_i64.wrapping_mul(((l.v57 as i64).wrapping_sub((l.v194 as i64))))) as u64);
            l.v229 = ((l.v63 as i64) as u64);
            l.v230 = (l.v43.wrapping_add((8_i64.wrapping_mul((l.v194 as i64)))));
            l.v180 = (((l.v57 as i64).wrapping_sub((l.v194 as i64))) as u32);
            l.v200 = ((l.v57 as i64) as u64);
            let _ = memmove(&[(l.v43.wrapping_add((8_i64.wrapping_mul((l.v59 as i64))))), l.v61, (l.v63 as i64)]);
            let _ = memmove(&[(l.v43.wrapping_add(((8_i64.wrapping_mul((l.v59 as i64))).wrapping_add(88_i64)))), (l.v43.wrapping_add((l.v60.wrapping_add(88_i64)))), (l.v229 as i64)]);
            l.v64 = l.v230;
            let _ = (l.v230, l.v219);
            let _ = ((l.v64.wrapping_add(1_i64)), l.v220);
            let _ = ((l.v43.wrapping_add((l.v60.wrapping_add(88_i64)))), l.v221);
            let _ = ((l.v43.wrapping_add((l.v60.wrapping_add(92_i64)))), (l.v222 as i64));
            let _ = memmove(&[(l.v43.wrapping_add(((4_i64.wrapping_mul((l.v194 as i64))).wrapping_add(192_i64)))), (l.v43.wrapping_add(((4_i64.wrapping_mul((l.v59 as i64))).wrapping_add(184_i64)))), (8_i64.wrapping_mul((l.v213 as i64)))]);
            l.v57 = ((l.v200 as i64) as u64);
            l.v62 = ((l.v180 as i64) as u32);
            l.v58 = ((l.v194 as i64) as u64);
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/10 | addr=0xb71920 | source=crates/kr-platform/src/hitch.rs:92 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b71920_part4(l: &mut LocalsB71920, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_add_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v65 = ((l.v57 as i64).wrapping_add(2_i64));
            let _ = ((l.v43.wrapping_add(((4_i64.wrapping_mul((l.v58 as i64))).wrapping_add(188_i64)))), l.v223);
            let _ = ((l.v43.wrapping_add(181_i64)), ((l.v57 as i64).wrapping_add(1_i64)));
            return Some(if ((l.v59 as i64) < ((l.v57 as i64).wrapping_add(2_i64))) { 161 } else { 172 });
        }
        161 => {
            l.v66 = (((((l.v57 as i64).wrapping_sub((l.v58 as i64))).wrapping_add(1_i64)) & 3_i64) as i32);
            return Some(if ((l.v66 as i64) != 0_i64) { 162 } else { 167 });
        }
        162 => {
            l.v67 = (l.v43.wrapping_add(((4_i64.wrapping_mul((l.v58 as i64))).wrapping_add(188_i64))));
            l.i = 0_i64;
            return Some(163);
        }
        163 => {
            return Some(if (l.i != (l.v66 as i64)) { 164 } else { 166 });
        }
        164 => {
            l.v69 = (l.v67.wrapping_add((4_i64.wrapping_mul(l.i))));
            let _ = ((l.v69.wrapping_add(352_i64)), l.v43);
            return Some(163);
        }
        165 => {
            let _ = ((l.v69.wrapping_add(360_i64)), ((l.v59 as i64).wrapping_add(0_i64)));
            return Some(163);
        }
        166 => {
            l.v59 = ((l.v59 as i64).wrapping_add(l.i) as u64);
            return Some(167);
        }
        167 => {
            return Some(if ((l.v62 as i64) >= 3_i64) { 168 } else { 171 });
        }
        168 => {
            return Some(169);
        }
        169 => {
            l.v70 = (l.v43.wrapping_add(((4_i64.wrapping_mul((l.v59 as i64))).wrapping_add(184_i64))));
            let _ = ((l.v70.wrapping_add(352_i64)), l.v43);
            let _ = ((l.v70.wrapping_add(360_i64)), (l.v59 as i64));
            l.v71 = (l.v43.wrapping_add(((4_i64.wrapping_mul((l.v59 as i64))).wrapping_add(188_i64))));
            let _ = ((l.v71.wrapping_add(352_i64)), l.v43);
            let _ = ((l.v71.wrapping_add(360_i64)), ((l.v59 as i64).wrapping_add(1_i64)));
            l.v72 = (l.v43.wrapping_add(((4_i64.wrapping_mul((l.v59 as i64))).wrapping_add(192_i64))));
            let _ = ((l.v72.wrapping_add(352_i64)), l.v43);
            let _ = ((l.v72.wrapping_add(360_i64)), ((l.v59 as i64).wrapping_add(2_i64)));
            l.v73 = (l.v43.wrapping_add(((4_i64.wrapping_mul((l.v59 as i64))).wrapping_add(196_i64))));
            let _ = ((l.v73.wrapping_add(352_i64)), l.v43);
            let _ = ((l.v73.wrapping_add(360_i64)), ((l.v59 as i64).wrapping_add(3_i64)));
            l.v59 = ((l.v59 as i64).wrapping_add(4_i64) as u64);
            return Some(if ((l.v59 as i64) != l.v65) { 169 } else { 170 });
        }
        170 => {
            return Some(171);
        }
        171 => {
            return Some(172);
        }
        172 => {
            l.v39 = (l.v224.wrapping_add(1_i64));
            l.v33 = l.v173;
            l.v38 = (l.v173.wrapping_add(352_i64));
            return Some(104);
        }
        173 => {
            l.v77 = l.v38;
            l.v78 = (((l.v41 as i64).wrapping_add(1_i64)) as i16);
            l.v79 = (l.v40.wrapping_add(1_i64));
            l.v80 = (l.v38.wrapping_add((16_i64.wrapping_mul(l.v40))));
            return Some(if (l.v40 >= (l.v41 as i64)) { 174 } else { 175 });
        }
        174 => {
            l.v85 = l.v30;
            let _ = (l.v80, l.v202);
            let _ = ((l.v80.wrapping_add(1_i64)), l.v216);
            l.v86 = (16_i64.wrapping_mul(l.v40));
            let _ = ((l.v77.wrapping_add((l.v86.wrapping_add(176_i64)))), l.v214);
            let _ = ((l.v77.wrapping_add((l.v86.wrapping_add(184_i64)))), (l.v204 as i64));
            return Some(176);
        }
        175 => {
            l.v81 = (16_i64.wrapping_mul(l.v79));
            l.v82 = ((l.v41 as i64).wrapping_sub(l.v40));
            l.v205 = (16_i64.wrapping_mul(((l.v41 as i64).wrapping_sub(l.v40))));
            l.v195 = l.v40;
            l.v181 = (((l.v41 as i64).wrapping_add(1_i64)) as i16);
            let _ = memmove(&[(l.v38.wrapping_add(l.v81)), (l.v38.wrapping_add((16_i64.wrapping_mul(l.v40)))), l.v205]);
            l.v83 = (16_i64.wrapping_mul(l.v195));
            l.v84 = (l.v173.wrapping_add((l.v81.wrapping_add(176_i64))));
            l.v85 = l.v223;
            let _ = memmove(&[l.v84, (l.v173.wrapping_add((l.v83.wrapping_add(176_i64)))), l.v205]);
            let _ = (l.v80, l.v202);
            let _ = ((l.v80.wrapping_add(1_i64)), l.v216);
            let _ = ((l.v173.wrapping_add((l.v83.wrapping_add(176_i64)))), l.v214);
            let _ = ((l.v173.wrapping_add((l.v83.wrapping_add(184_i64)))), (l.v222 as i64));
            let _ = memmove(&[(l.v173.wrapping_add(((8_i64.wrapping_mul(l.v195)).wrapping_add(384_i64)))), (l.v173.wrapping_add(((8_i64.wrapping_mul(l.v79)).wrapping_add(368_i64)))), (8_i64.wrapping_mul(l.v82))]);
            l.v78 = ((l.v181 as i64) as i16);
            l.v41 = ((l.v199 as i64) as u64);
            l.v40 = l.v195;
            l.v77 = l.v173;
            return Some(176);
        }
        176 => {
            l.v6 = ((l.v192 as i64) as i8);
            l.v87 = (((l.v41 as i64).wrapping_add(2_i64)) as u64);
            let _ = ((l.v77.wrapping_add(((8_i64.wrapping_mul(l.v40)).wrapping_add(376_i64)))), l.v85);
            let _ = ((l.v77.wrapping_add(362_i64)), (l.v78 as i64));
            l.v1 = l.v207;
            l.v5 = l.v197;
            return Some(if (l.v79 >= ((l.v41 as i64).wrapping_add(2_i64))) { 177 } else { 178 });
        }
        177 => {
            l.v16 = l.v218;
            return Some(191);
        }
        178 => {
            l.v88 = ((((l.v41 as i64).wrapping_sub(l.v40)).wrapping_add(1_i64)) as i8);
            l.v89 = (((l.v41 as i64).wrapping_sub(l.v40)) as u32);
            l.v90 = (((l.v88 as i64) & 3_i64) as i32);
            return Some(if ((l.v90 as i64) != 0_i64) { 179 } else { 184 });
        }
        179 => {
            l.j = 0_i64;
            return Some(180);
        }
        180 => {
            return Some(if (l.j != (l.v90 as i64)) { 181 } else { 183 });
        }
        181 => {
            l.v2 = (l.v173.wrapping_add(((8_i64.wrapping_mul(l.v40)).wrapping_add((376_i64.wrapping_add((8_i64.wrapping_mul(l.j))))))));
            let _ = ((l.v2.wrapping_add(352_i64)), l.v173);
            return Some(180);
        }
        182 => {
            let _ = ((l.v2.wrapping_add(360_i64)), (0_i64.wrapping_add(l.v79)));
            return Some(180);
        }
        183 => {
            l.v79 = (l.v79 as i64).wrapping_add(l.j);
            return Some(184);
        }
        184 => {
            return Some(if ((l.v89 as i64) >= 3_i64) { 185 } else { 188 });
        }
        185 => {
            return Some(186);
        }
        186 => {
            l.v92 = (l.v173.wrapping_add(((8_i64.wrapping_mul(l.v79)).wrapping_add(368_i64))));
            let _ = ((l.v92.wrapping_add(352_i64)), l.v173);
            let _ = ((l.v92.wrapping_add(360_i64)), l.v79);
            l.v93 = (l.v173.wrapping_add(((8_i64.wrapping_mul(l.v79)).wrapping_add(376_i64))));
            let _ = ((l.v93.wrapping_add(352_i64)), l.v173);
            let _ = ((l.v93.wrapping_add(360_i64)), (l.v79.wrapping_add(1_i64)));
            l.v94 = (l.v173.wrapping_add(((8_i64.wrapping_mul(l.v79)).wrapping_add(384_i64))));
            let _ = ((l.v94.wrapping_add(352_i64)), l.v173);
            let _ = ((l.v94.wrapping_add(360_i64)), (l.v79.wrapping_add(2_i64)));
            l.v95 = (l.v173.wrapping_add(((8_i64.wrapping_mul(l.v79)).wrapping_add(392_i64))));
            let _ = ((l.v95.wrapping_add(352_i64)), l.v173);
            let _ = ((l.v95.wrapping_add(360_i64)), (l.v79.wrapping_add(3_i64)));
            l.v79 = (l.v79 as i64).wrapping_add(4_i64);
            return Some(if (l.v79 != (l.v87 as i64)) { 186 } else { 187 });
        }
        187 => {
            return Some(188);
        }
        188 => {
            return Some(189);
        }
        189 => {
            l.v16 = l.v218;
            return Some(190);
        }
        190 => {
            l.v1 = l.v207;
            l.v5 = l.v197;
            l.v6 = ((l.v192 as i64) as i8);
            return Some(191);
        }
        191 => {
            return Some(192);
        }
        192 => {
            // ++qword_3288ED8;
            return Some(193);
        }
        193 => {
            let _ = ((l.v16.wrapping_add(((2_i64.wrapping_mul((l.v10 as i64))).wrapping_add(22_i64)))), _mm_add_epi64(&[_mm_shuffle_pd(&[l.v5, 0_i64, 2_i64]), _mm_loadu_si128(&[(l.v16.wrapping_add(((2_i64.wrapping_mul((l.v10 as i64))).wrapping_add(22_i64))))])]));
            return Some(if ((l.v6 as i64) == 0_i64) { 194 } else { 198 });
        }
        194 => {
            return Some(195);
        }
        195 => {
            return Some(if (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[l.v2]) == 0_i64)) { 196 } else { 197 });
        }
        196 => {
            let _ = (0_i64, 1_i64);
            return Some(197);
        }
        197 => {
            return Some(198);
        }
        198 => {
            return Some(199);
        }
        199 => {
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 200 } else { 201 });
        }
        _ => None,
    }
}

// split-helper 6/10 | addr=0xb71920 | source=crates/kr-platform/src/hitch.rs:92 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b71920_part5(l: &mut LocalsB71920, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let clock_gettime = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ab010 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b69900 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            let _ = syscall(&[202_i64, 0_i64, 129_i64, 1_i64]);
            return Some(201);
        }
        201 => {
            return Some(202);
        }
        202 => {
            let _ = sub_b69900(&[l.s1, (l.n as i64), (l.v209 as i64)]);
            l.v98 = (l.v1.wrapping_add(2_i64));
            l.v99 = ((l.v1.wrapping_add(3_i64)) as f64);
            return Some(if (0_i64 != 0_i64) { 203 } else { 207 });
        }
        203 => {
            l.v176 = ((l.v1.wrapping_add(3_i64)) as f64);
            let _ = sub_1ab010(&[]);
            l.v99 = ((l.v176 as i64) as f64);
            return Some(if ((l.v98 & 0_i64) == 0_i64) { 204 } else { 206 });
        }
        204 => {
            return None;
        }
        205 => {
            return Some(206);
        }
        206 => {
            return Some(211);
        }
        207 => {
            return Some(if ((l.v98 & 0_i64) == 0_i64) { 208 } else { 210 });
        }
        208 => {
            return None;
        }
        209 => {
            return Some(210);
        }
        210 => {
            return Some(211);
        }
        211 => {
            return Some(if ((l.v209 as i64) < 0_i64) { 212 } else { 214 });
        }
        212 => {
            return None;
        }
        213 => {
            return Some(214);
        }
        214 => {
            l.v174 = ((l.v99 as i64) as f64);
            let _ = (0_i64, 0_i64);
            return Some(if (clock_gettime(&[3_i64, 0_i64]) != 0_i64) { 215 } else { 219 });
        }
        215 => {
            return Some(if (0_i64 != 0_i64) { 216 } else { 217 });
        }
        216 => {
            l.v231 = (((((l.v231 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            let _ = (0_i64, 0_i64);
            let _ = sub_225270(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(217);
        }
        217 => {
            return None;
        }
        218 => {
            return Some(219);
        }
        219 => {
            l.v227 = l.s1;
            l.v228 = ((l.n as i64) as u64);
            l.v225 = ((l.v209 as i64) as f64);
            l.v226 = ((({ let _d = ((1000000.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { ((0_i64 as i32) as i64).wrapping_div(_d) } }).wrapping_add(((((0_i64 as i32) as i64).wrapping_mul(((1000.0_f64).to_bits() as i64))).wrapping_sub((l.v174 as i64))))) as f64);
            return Some(if (0_i64 > 2999_i64) { 220 } else { 222 });
        }
        220 => {
            return None;
        }
        221 => {
            return Some(222);
        }
        222 => {
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) != 0_i64) { 223 } else { 224 });
        }
        223 => {
            let _ = sub_220730(&[0_i64]);
            return Some(224);
        }
        224 => {
            return Some(if ((2_i64.wrapping_mul(0_i64)) != 0_i64) { 225 } else { 232 });
        }
        225 => {
            l.v183 = (sub_220540(&[(l.v100 as i64)]) as i8);
            return Some(if (0_i64 != 0_i64) { 226 } else { 231 });
        }
        226 => {
            return Some(if ((l.v183 as i64) != 0_i64) { 227 } else { 229 });
        }
        227 => {
            return Some(385);
        }
        228 => {
            return Some(229);
        }
        229 => {
            return Some(389);
        }
        230 => {
            return Some(231);
        }
        231 => {
            l.v182 = (((l.v183 as i64) ^ 1_i64) as i8);
            return Some(236);
        }
        232 => {
            return Some(if (0_i64 != 0_i64) { 233 } else { 235 });
        }
        233 => {
            return Some(385);
        }
        234 => {
            return Some(235);
        }
        235 => {
            l.v182 = (0_i64 as i8);
            return Some(236);
        }
        236 => {
            l.s1a = l.v227;
            l.v101 = ((l.v228 as i64) as u64);
            l.v102 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 237 } else { 242 });
        }
        237 => {
            l.v111 = malloc(&[232_i64]);
            return Some(if (l.v111 != 0_i64) { 238 } else { 240 });
        }
        238 => {
            let _ = ((l.v111.wrapping_add(22_i64)), 0_i64);
            let _ = (0_i64, l.v111);
            let _ = (0_i64, 0_i64);
            let _ = ((l.v111.wrapping_add(115_i64)), 1_i64);
            let _ = (l.v111, l.s1a);
            let _ = ((l.v111.wrapping_add(1_i64)), (l.v101 as i64));
            let _ = ((l.v111.wrapping_add(46_i64)), 0_i64);
            l.v104 = (0_i64 as u64);
            return Some(372);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/10 | addr=0xb71920 | source=crates/kr-platform/src/hitch.rs:92 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b71920_part6(l: &mut LocalsB71920, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    match pc {
        240 => {
            return Some(279);
        }
        241 => {
            return Some(242);
        }
        242 => {
            l.k = 0_i64;
            return Some(243);
        }
        243 => {
            return Some(if true { 244 } else { 262 });
        }
        244 => {
            l.v210 = ((l.v102.wrapping_add(230_i64)) as u64);
            l.v103 = (16_i64.wrapping_mul((l.v210 as i64)));
            l.v104 = (-1_i64 as u64);
            l.na = (l.v102 as u64);
            l.v105 = l.v102;
            return Some(246);
        }
        245 => {
            l.k = (l.k as i64).wrapping_sub(1_i64) as i64;
            return Some(243);
        }
        246 => {
            return Some(if (l.v103 == 0_i64) { 247 } else { 249 });
        }
        247 => {
            l.v112 = ((l.v210 as i64) as u64);
            l.v104 = ((l.v210 as i64) as u64);
            l.v111 = (l.na as i64);
            return Some(258);
        }
        248 => {
            return Some(249);
        }
        249 => {
            l.v106 = (l.v105.wrapping_add(16_i64));
            l.v107 = ((l.v105.wrapping_add(8_i64)) as u64);
            l.v108 = ((l.v228 as i64).wrapping_sub((l.v107 as i64)));
            return Some(if ((l.v228 as i64) < (l.v107 as i64)) { 250 } else { 251 });
        }
        250 => {
            l.v107 = ((l.v228 as i64) as u64);
            return Some(251);
        }
        251 => {
            l.v109 = (memcmp(&[l.v227, l.v105, (l.v107 as i64)]) as i32);
            return Some(if ((l.v109 as i64) != 0_i64) { 252 } else { 253 });
        }
        252 => {
            l.v108 = (l.v109 as i64);
            return Some(253);
        }
        253 => {
            l.v110 = (((if (l.v108 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v108 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v104 = (l.v104 as i64).wrapping_add(1_i64) as u64;
            l.v103 = (l.v103 as i64).wrapping_sub(16_i64);
            l.v105 = l.v106;
            return Some(if ((l.v110 as i64) == 1_i64) { 246 } else { 254 });
        }
        254 => {
            return Some(if ((l.v110 as i64) == 0_i64) { 255 } else { 257 });
        }
        255 => {
            l.v113 = ((l.v182 as i64) as i8);
            l.v111 = (l.na as i64);
            return Some(373);
        }
        256 => {
            return Some(257);
        }
        257 => {
            l.v111 = (l.na as i64);
            l.v112 = ((l.v210 as i64) as u64);
            return Some(258);
        }
        258 => {
            return Some(if (l.k == 0_i64) { 259 } else { 261 });
        }
        259 => {
            return Some(262);
        }
        260 => {
            return Some(261);
        }
        261 => {
            l.v102 = (l.v111.wrapping_add(((l.v104 as i64).wrapping_add(29_i64))));
            return Some(243);
        }
        262 => {
            return Some(if ((l.v112 as i64) < 11_i64) { 263 } else { 268 });
        }
        263 => {
            l.v118 = (l.v111.wrapping_add((2_i64.wrapping_mul((l.v104 as i64)))));
            return Some(if ((l.v112 as i64) <= (l.v104 as i64)) { 264 } else { 265 });
        }
        264 => {
            let _ = (l.v118, l.v227);
            let _ = ((l.v118.wrapping_add(1_i64)), (l.v101 as i64));
            return Some(266);
        }
        265 => {
            let _ = memmove(&[(l.v111.wrapping_add(((2_i64.wrapping_mul((l.v104 as i64))).wrapping_add(2_i64)))), (l.v111.wrapping_add((2_i64.wrapping_mul((l.v104 as i64))))), (16_i64.wrapping_mul(((l.v112 as i64).wrapping_sub((l.v104 as i64)))))]);
            let _ = (l.v118, l.v227);
            let _ = ((l.v118.wrapping_add(1_i64)), (l.v101 as i64));
            let _ = memmove(&[((l.na as i64).wrapping_add(((4_i64.wrapping_mul((l.v104 as i64))).wrapping_add(188_i64)))), ((l.na as i64).wrapping_add(((4_i64.wrapping_mul((l.v104 as i64))).wrapping_add(184_i64)))), (4_i64.wrapping_mul(((l.v112 as i64).wrapping_sub((l.v104 as i64)))))]);
            l.v111 = (l.na as i64);
            return Some(266);
        }
        266 => {
            let _ = ((l.v111.wrapping_add(((l.v104 as i64).wrapping_add(46_i64)))), 0_i64);
            let _ = ((l.v111.wrapping_add(115_i64)), ((l.v112 as i64).wrapping_add(1_i64)));
            return Some(372);
        }
        267 => {
            return Some(268);
        }
        268 => {
            return Some(if ((l.v104 as i64) >= 5_i64) { 269 } else { 276 });
        }
        269 => {
            return Some(if ((l.v104 as i64) == 5_i64) { 270 } else { 271 });
        }
        270 => {
            l.v120 = (0_i64 as i8);
            l.v119 = 5_i64;
            return Some(275);
        }
        271 => {
            return Some(if ((l.v104 as i64) == 6_i64) { 272 } else { 273 });
        }
        272 => {
            l.v119 = 5_i64;
            l.v120 = (1_i64 as i8);
            l.v104 = (0_i64 as u64);
            return Some(274);
        }
        273 => {
            l.v104 = ((l.v104 as i64).wrapping_sub(7_i64) as u64);
            l.v119 = 6_i64;
            l.v120 = (1_i64 as i8);
            return Some(274);
        }
        274 => {
            return Some(275);
        }
        275 => {
            return Some(277);
        }
        276 => {
            l.v119 = 4_i64;
            l.v120 = (0_i64 as i8);
            return Some(277);
        }
        277 => {
            l.v121 = malloc(&[232_i64]);
            return Some(if (l.v121 == 0_i64) { 278 } else { 280 });
        }
        278 => {
            return Some(279);
        }
        279 => {
            let _ = sub_16c986(&[8_i64, 232_i64]);
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/10 | addr=0xb71920 | source=crates/kr-platform/src/hitch.rs:92 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b71920_part7(l: &mut LocalsB71920, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            l.v122 = l.v121;
            let _ = ((l.v121.wrapping_add(22_i64)), 0_i64);
            l.v123 = ((((l.na as i64).wrapping_add(230_i64)).wrapping_add((!l.v119))) as u64);
            let _ = ((l.v121.wrapping_add(115_i64)), (l.v123 as i64));
            return Some(if ((l.v123 as i64) >= 12_i64) { 281 } else { 283 });
        }
        281 => {
            return Some(282);
        }
        282 => {
            let _ = sub_172550(&[0_i64, (l.v123 as i64), 11_i64, 0_i64]);
            return Some(283);
        }
        283 => {
            l.v211 = (((l.na as i64).wrapping_add(((4_i64.wrapping_mul(l.v119)).wrapping_add(184_i64)))) as i32);
            l.v177 = (((l.na as i64).wrapping_add((16_i64.wrapping_mul(l.v119)))) as u64);
            l.v208 = (((l.na as i64).wrapping_add(((16_i64.wrapping_mul(l.v119)).wrapping_add(8_i64)))) as u64);
            let _ = memcpy(&[l.v121, ((l.na as i64).wrapping_add((16_i64.wrapping_mul((l.v119.wrapping_add(1_i64)))))), (16_i64.wrapping_mul((l.v123 as i64)))]);
            let _ = memcpy(&[(l.v122.wrapping_add(92_i64)), ((l.na as i64).wrapping_add(((4_i64.wrapping_mul(l.v119)).wrapping_add(188_i64)))), (4_i64.wrapping_mul((l.v123 as i64)))]);
            l.v124 = ((l.na as i64) as u64);
            let _ = (((l.na as i64).wrapping_add(230_i64)), l.v119);
            l.v125 = (l.v122 as u64);
            return Some(if ((l.v120 as i64) == 0_i64) { 284 } else { 285 });
        }
        284 => {
            l.v125 = ((l.na as i64) as u64);
            return Some(285);
        }
        285 => {
            l.v126 = (((l.v125 as i64).wrapping_add(230_i64)) as u64);
            l.v127 = ((l.v125 as i64).wrapping_add((16_i64.wrapping_mul((l.v104 as i64)))));
            l.v201 = (l.v125 as i64);
            return Some(if ((l.v126 as i64) <= (l.v104 as i64)) { 286 } else { 287 });
        }
        286 => {
            let _ = (l.v127, l.s1a);
            let _ = ((l.v127.wrapping_add(1_i64)), (l.v101 as i64));
            return Some(288);
        }
        287 => {
            let _ = memmove(&[((l.v125 as i64).wrapping_add((16_i64.wrapping_mul(((l.v104 as i64).wrapping_add(1_i64)))))), ((l.v125 as i64).wrapping_add((16_i64.wrapping_mul((l.v104 as i64))))), (16_i64.wrapping_mul(((l.v126 as i64).wrapping_sub((l.v104 as i64)))))]);
            let _ = (l.v127, l.s1a);
            let _ = ((l.v127.wrapping_add(1_i64)), (l.v101 as i64));
            let _ = memmove(&[(l.v201.wrapping_add(((4_i64.wrapping_mul((l.v104 as i64))).wrapping_add(188_i64)))), (l.v201.wrapping_add(((4_i64.wrapping_mul((l.v104 as i64))).wrapping_add(184_i64)))), (4_i64.wrapping_mul(((l.v126 as i64).wrapping_sub((l.v104 as i64)))))]);
            l.v125 = (l.v201 as u64);
            l.v124 = ((l.na as i64) as u64);
            return Some(288);
        }
        288 => {
            let _ = (((l.v125 as i64).wrapping_add(((4_i64.wrapping_mul((l.v104 as i64))).wrapping_add(184_i64)))), 0_i64);
            let _ = (((l.v125 as i64).wrapping_add(230_i64)), ((l.v126 as i64).wrapping_add(1_i64)));
            l.v128 = (((l.v124 as i64).wrapping_add(176_i64)) as u64);
            l.v129 = 0_i64;
            return Some(289);
        }
        289 => {
            return Some(if (2_i64 != 0_i64) { 290 } else { 357 });
        }
        290 => {
            return Some(if ((l.v128 as i64) == 0_i64) { 291 } else { 305 });
        }
        291 => {
            l.v160 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 292 } else { 303 });
        }
        292 => {
            l.v161 = 0_i64;
            l.v162 = malloc(&[328_i64]);
            return Some(if (l.v162 == 0_i64) { 293 } else { 295 });
        }
        293 => {
            return Some(294);
        }
        294 => {
            let _ = sub_16c986(&[8_i64, 328_i64]);
            return Some(295);
        }
        295 => {
            let _ = ((l.v162.wrapping_add(22_i64)), 0_i64);
            let _ = ((l.v162.wrapping_add(115_i64)), 0_i64);
            let _ = ((l.v162.wrapping_add(29_i64)), l.v160);
            return Some(if (l.v161 != -1_i64) { 296 } else { 301 });
        }
        296 => {
            let _ = ((l.v160.wrapping_add(176_i64)), l.v162);
            let _ = ((l.v160.wrapping_add(228_i64)), 0_i64);
            let _ = (0_i64, l.v162);
            let _ = (0_i64, (l.v161.wrapping_add(1_i64)));
            return Some(if (l.v129 == l.v161) { 297 } else { 299 });
        }
        297 => {
            let _ = ((l.v162.wrapping_add(115_i64)), 1_i64);
            let _ = (l.v162, (l.v177 as i64));
            let _ = ((l.v162.wrapping_add(1_i64)), (l.v208 as i64));
            let _ = ((l.v162.wrapping_add(46_i64)), (l.v211 as i64));
            let _ = ((l.v162.wrapping_add(30_i64)), l.v122);
            let _ = ((l.v122.wrapping_add(22_i64)), l.v162);
            let _ = ((l.v122.wrapping_add(114_i64)), 1_i64);
            return Some(371);
        }
        298 => {
            return Some(299);
        }
        299 => {
            return Some(115);
        }
        300 => {
            return Some(301);
        }
        301 => {
            return Some(117);
        }
        302 => {
            return Some(303);
        }
        303 => {
            return Some(119);
        }
        304 => {
            return Some(305);
        }
        305 => {
            l.v100 = ((l.v177 as i64) as u64);
            l.v130 = ((l.v124 as i64).wrapping_add(228_i64));
            l.v131 = (((l.v128 as i64).wrapping_add(230_i64)) as u64);
            l.nb = ((l.v128 as i64) as u64);
            l.v215 = l.v122;
            l.v193 = ((l.v211 as i64) as i32);
            l.v196 = ((l.v208 as i64) as u64);
            l.v206 = ((l.v177 as i64) as u64);
            l.v198 = ((l.v131 as i64) as u64);
            return Some(if ((l.v131 as i64) >= 11_i64) { 306 } else { 355 });
        }
        306 => {
            return Some(if (l.v130 >= 5_i64) { 307 } else { 314 });
        }
        307 => {
            return Some(if (l.v130 == 5_i64) { 308 } else { 309 });
        }
        308 => {
            l.v203 = (0_i64 as i8);
            l.s1b = (5_i64 as u64);
            return Some(313);
        }
        309 => {
            return Some(if (l.v130 == 6_i64) { 310 } else { 311 });
        }
        310 => {
            l.v203 = (1_i64 as i8);
            l.v130 = 5_i64;
            l.s1b = (0_i64 as u64);
            return Some(312);
        }
        311 => {
            l.s1b = ((l.v130.wrapping_sub(7_i64)) as u64);
            l.v203 = (1_i64 as i8);
            l.v130 = 6_i64;
            return Some(312);
        }
        312 => {
            return Some(313);
        }
        313 => {
            return Some(315);
        }
        314 => {
            l.s1b = (((l.v124 as i64).wrapping_add(228_i64)) as u64);
            l.v130 = 4_i64;
            l.v203 = (0_i64 as i8);
            return Some(315);
        }
        315 => {
            l.v132 = malloc(&[328_i64]);
            return Some(if (l.v132 == 0_i64) { 316 } else { 318 });
        }
        316 => {
            return Some(294);
        }
        317 => {
            return Some(318);
        }
        318 => {
            l.v133 = l.v132;
            l.v217 = l.v129;
            let _ = ((l.v132.wrapping_add(22_i64)), 0_i64);
            l.v123 = ((((l.nb as i64).wrapping_add(230_i64)).wrapping_add((!l.v130))) as u64);
            let _ = ((l.v132.wrapping_add(115_i64)), (l.v123 as i64));
            return Some(if ((l.v123 as i64) >= 12_i64) { 319 } else { 321 });
        }
        319 => {
            return Some(282);
        }
        _ => None,
    }
}

// split-helper 9/10 | addr=0xb71920 | source=crates/kr-platform/src/hitch.rs:92 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b71920_part8(l: &mut LocalsB71920, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            l.v122 = l.v132;
            l.v211 = (((l.nb as i64).wrapping_add(((4_i64.wrapping_mul(l.v130)).wrapping_add(184_i64)))) as i32);
            l.v134 = (16_i64.wrapping_mul(l.v130));
            l.v177 = (((l.nb as i64).wrapping_add(l.v134)) as u64);
            l.v208 = (((l.nb as i64).wrapping_add((l.v134.wrapping_add(8_i64)))) as u64);
            let _ = memcpy(&[l.v133, ((l.nb as i64).wrapping_add((16_i64.wrapping_mul((l.v130.wrapping_add(1_i64)))))), (16_i64.wrapping_mul((l.v123 as i64)))]);
            let _ = memcpy(&[(l.v133.wrapping_add(92_i64)), ((l.nb as i64).wrapping_add(((4_i64.wrapping_mul((l.v130.wrapping_add(1_i64)))).wrapping_add(184_i64)))), (4_i64.wrapping_mul((l.v123 as i64)))]);
            let _ = (((l.nb as i64).wrapping_add(230_i64)), l.v130);
            l.v135 = ((l.v133.wrapping_add(115_i64)) as u64);
            l.v136 = (((l.v135 as i64).wrapping_add(1_i64)) as i32);
            return Some(if ((l.v135 as i64) > 11_i64) { 322 } else { 323 });
        }
        322 => {
            let _ = sub_172550(&[0_i64, ((l.v135 as i64).wrapping_add(1_i64)), 12_i64, 0_i64]);
            return Some(323);
        }
        323 => {
            return Some(if (((l.v198 as i64).wrapping_sub(l.v130)) != (l.v136 as i64)) { 324 } else { 326 });
        }
        324 => {
            return Some(142);
        }
        325 => {
            return Some(326);
        }
        326 => {
            let _ = memcpy(&[(l.v133.wrapping_add(116_i64)), ((l.nb as i64).wrapping_add(((8_i64.wrapping_mul(l.v130)).wrapping_add(240_i64)))), (8_i64.wrapping_mul((l.v136 as i64)))]);
            l.v137 = ((l.v136 as i64) & 3_i64);
            return Some(if ((l.v135 as i64) < 3_i64) { 327 } else { 329 });
        }
        327 => {
            l.v138 = 0_i64;
            return Some(335);
        }
        328 => {
            return Some(329);
        }
        329 => {
            l.v139 = ((l.v136 as i64) & 28_i64);
            l.v138 = 0_i64;
            return Some(330);
        }
        330 => {
            l.v140 = (l.v133.wrapping_add(((4_i64.wrapping_mul(l.v138)).wrapping_add(116_i64))));
            let _ = ((l.v140.wrapping_add(176_i64)), l.v133);
            l.v141 = (l.v138 as i16);
            let _ = ((l.v140.wrapping_add(228_i64)), l.v138);
            l.v142 = (l.v133.wrapping_add(((4_i64.wrapping_mul(l.v138)).wrapping_add(120_i64))));
            let _ = ((l.v142.wrapping_add(176_i64)), l.v133);
            let _ = ((l.v142.wrapping_add(228_i64)), (l.v138.wrapping_add(1_i64)));
            l.v143 = (l.v133.wrapping_add(((4_i64.wrapping_mul(l.v138)).wrapping_add(124_i64))));
            let _ = ((l.v143.wrapping_add(176_i64)), l.v133);
            let _ = ((l.v143.wrapping_add(228_i64)), (l.v138.wrapping_add(2_i64)));
            l.v144 = (l.v133.wrapping_add(((4_i64.wrapping_mul(l.v138)).wrapping_add(128_i64))));
            l.v138 = (l.v138 as i64).wrapping_add(4_i64);
            let _ = ((l.v144.wrapping_add(176_i64)), l.v133);
            let _ = ((l.v144.wrapping_add(228_i64)), ((l.v141 as i64).wrapping_add(3_i64)));
            return Some(if (l.v138 != l.v139) { 330 } else { 331 });
        }
        331 => {
            return Some(332);
        }
        332 => {
            return Some(if (l.v137 != 0_i64) { 333 } else { 336 });
        }
        333 => {
            return Some(335);
        }
        334 => {
            l.v137 = (l.v137 as i64).wrapping_sub(1_i64) as i64;
            return Some(332);
        }
        335 => {
            l.v145 = (l.v133.wrapping_add(((4_i64.wrapping_mul(l.v138)).wrapping_add(116_i64))));
            let _ = ((l.v145.wrapping_add(176_i64)), l.v133);
            let _ = ((l.v145.wrapping_add(228_i64)), 0_i64);
            return Some(332);
        }
        336 => {
            return Some(if ((l.v203 as i64) == 0_i64) { 337 } else { 338 });
        }
        337 => {
            l.v133 = (l.nb as i64);
            return Some(338);
        }
        338 => {
            l.v146 = ((l.v133.wrapping_add(115_i64)) as u64);
            l.v147 = ((l.s1b as i64) as u64);
            l.v148 = (((l.s1b as i64).wrapping_add(1_i64)) as u64);
            l.v149 = (l.v133.wrapping_add((8_i64.wrapping_mul((l.s1b as i64)))));
            l.v150 = (((l.v146 as i64).wrapping_sub((l.s1b as i64))) as u32);
            return Some(if ((l.v146 as i64) <= (l.s1b as i64)) { 339 } else { 340 });
        }
        339 => {
            let _ = (l.v149, (l.v206 as i64));
            let _ = ((l.v149.wrapping_add(1_i64)), (l.v196 as i64));
            let _ = ((l.v133.wrapping_add(((2_i64.wrapping_mul((l.s1b as i64))).wrapping_add(92_i64)))), (l.v193 as i64));
            return Some(341);
        }
        340 => {
            let _ = memmove(&[(l.v133.wrapping_add((8_i64.wrapping_mul((l.v148 as i64))))), (l.v133.wrapping_add((8_i64.wrapping_mul((l.s1b as i64))))), (16_i64.wrapping_mul(((l.v146 as i64).wrapping_sub((l.s1b as i64)))))]);
            let _ = (l.v149, (l.v206 as i64));
            let _ = ((l.v149.wrapping_add(1_i64)), (l.v196 as i64));
            let _ = memmove(&[(l.v133.wrapping_add(((2_i64.wrapping_mul((l.v148 as i64))).wrapping_add(92_i64)))), (l.v133.wrapping_add(((2_i64.wrapping_mul((l.s1b as i64))).wrapping_add(92_i64)))), (4_i64.wrapping_mul(((l.v146 as i64).wrapping_sub((l.s1b as i64)))))]);
            let _ = ((l.v133.wrapping_add(((2_i64.wrapping_mul((l.s1b as i64))).wrapping_add(92_i64)))), (l.v193 as i64));
            let _ = memmove(&[(l.v133.wrapping_add(((4_i64.wrapping_mul((l.s1b as i64))).wrapping_add(124_i64)))), (l.v133.wrapping_add(((4_i64.wrapping_mul((l.v148 as i64))).wrapping_add(116_i64)))), (8_i64.wrapping_mul(((l.v146 as i64).wrapping_sub((l.s1b as i64)))))]);
            l.v150 = (((l.v146 as i64).wrapping_sub((l.s1b as i64))) as u32);
            l.v147 = ((l.s1b as i64) as u64);
            return Some(341);
        }
        341 => {
            l.v151 = ((l.v146 as i64).wrapping_add(2_i64));
            let _ = ((l.v133.wrapping_add(((4_i64.wrapping_mul((l.v147 as i64))).wrapping_add(120_i64)))), l.v215);
            let _ = ((l.v133.wrapping_add(115_i64)), ((l.v146 as i64).wrapping_add(1_i64)));
            return Some(if ((l.v148 as i64) < ((l.v146 as i64).wrapping_add(2_i64))) { 342 } else { 353 });
        }
        342 => {
            l.v152 = (((((l.v146 as i64).wrapping_sub((l.v147 as i64))).wrapping_add(1_i64)) & 3_i64) as i32);
            return Some(if ((l.v152 as i64) != 0_i64) { 343 } else { 348 });
        }
        343 => {
            l.v153 = (l.v133.wrapping_add(((4_i64.wrapping_mul((l.v147 as i64))).wrapping_add(120_i64))));
            l.m = 0_i64;
            return Some(344);
        }
        344 => {
            return Some(if (l.m != (l.v152 as i64)) { 345 } else { 347 });
        }
        345 => {
            l.v155 = (l.v153.wrapping_add((8_i64.wrapping_mul(l.m))));
            let _ = ((l.v155.wrapping_add(176_i64)), l.v133);
            return Some(344);
        }
        346 => {
            let _ = ((l.v155.wrapping_add(228_i64)), (0_i64.wrapping_add((l.v148 as i64))));
            return Some(344);
        }
        347 => {
            l.v148 = ((l.v148 as i64).wrapping_add(l.m) as u64);
            return Some(348);
        }
        348 => {
            return Some(if ((l.v150 as i64) >= 3_i64) { 349 } else { 352 });
        }
        349 => {
            return Some(350);
        }
        350 => {
            l.v156 = (l.v133.wrapping_add(((4_i64.wrapping_mul((l.v148 as i64))).wrapping_add(116_i64))));
            let _ = ((l.v156.wrapping_add(176_i64)), l.v133);
            let _ = ((l.v156.wrapping_add(228_i64)), (l.v148 as i64));
            l.v157 = (l.v133.wrapping_add(((4_i64.wrapping_mul((l.v148 as i64))).wrapping_add(120_i64))));
            let _ = ((l.v157.wrapping_add(176_i64)), l.v133);
            let _ = ((l.v157.wrapping_add(228_i64)), ((l.v148 as i64).wrapping_add(1_i64)));
            l.v158 = (l.v133.wrapping_add(((4_i64.wrapping_mul((l.v148 as i64))).wrapping_add(124_i64))));
            let _ = ((l.v158.wrapping_add(176_i64)), l.v133);
            let _ = ((l.v158.wrapping_add(228_i64)), ((l.v148 as i64).wrapping_add(2_i64)));
            l.v159 = (l.v133.wrapping_add(((4_i64.wrapping_mul((l.v148 as i64))).wrapping_add(128_i64))));
            let _ = ((l.v159.wrapping_add(176_i64)), l.v133);
            let _ = ((l.v159.wrapping_add(228_i64)), ((l.v148 as i64).wrapping_add(3_i64)));
            l.v148 = ((l.v148 as i64).wrapping_add(4_i64) as u64);
            return Some(if ((l.v148 as i64) != l.v151) { 350 } else { 351 });
        }
        351 => {
            return Some(352);
        }
        352 => {
            return Some(353);
        }
        353 => {
            l.v129 = (l.v217.wrapping_add(1_i64));
            l.v124 = ((l.nb as i64) as u64);
            l.v128 = (((l.nb as i64).wrapping_add(176_i64)) as u64);
            return Some(289);
        }
        354 => {
            return Some(355);
        }
        355 => {
            return Some(357);
        }
        356 => {
            return Some(289);
        }
        357 => {
            l.s1c = (((l.v131 as i64).wrapping_add(1_i64)) as i16);
            l.v163 = (l.v130.wrapping_add(1_i64));
            l.v164 = ((l.v128 as i64).wrapping_add((16_i64.wrapping_mul(l.v130))));
            return Some(if (l.v130 >= (l.v131 as i64)) { 358 } else { 359 });
        }
        358 => {
            let _ = (l.v164, (l.v177 as i64));
            let _ = ((l.v164.wrapping_add(1_i64)), (l.v208 as i64));
            let _ = (((l.v128 as i64).wrapping_add(((4_i64.wrapping_mul(l.v130)).wrapping_add(184_i64)))), (l.v211 as i64));
            l.v166 = ((l.v128 as i64) as u64);
            return Some(360);
        }
        359 => {
            l.v165 = (((l.v131 as i64).wrapping_sub(l.v130)) as u64);
            l.v166 = ((l.v128 as i64) as u64);
            let _ = memmove(&[((l.v128 as i64).wrapping_add((16_i64.wrapping_mul(l.v163)))), ((l.v128 as i64).wrapping_add((16_i64.wrapping_mul(l.v130)))), (16_i64.wrapping_mul(((l.v131 as i64).wrapping_sub(l.v130))))]);
            let _ = (l.v164, (l.v177 as i64));
            let _ = ((l.v164.wrapping_add(1_i64)), (l.v208 as i64));
            let _ = memmove(&[((l.v166 as i64).wrapping_add(((4_i64.wrapping_mul(l.v163)).wrapping_add(184_i64)))), ((l.v166 as i64).wrapping_add(((4_i64.wrapping_mul(l.v130)).wrapping_add(184_i64)))), (4_i64.wrapping_mul((l.v165 as i64)))]);
            let _ = (((l.v166 as i64).wrapping_add(((4_i64.wrapping_mul(l.v130)).wrapping_add(184_i64)))), (l.v211 as i64));
            let _ = memmove(&[((l.v166 as i64).wrapping_add(((8_i64.wrapping_mul(l.v130)).wrapping_add(248_i64)))), ((l.v166 as i64).wrapping_add(((8_i64.wrapping_mul(l.v163)).wrapping_add(232_i64)))), (8_i64.wrapping_mul((l.v165 as i64)))]);
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/10 | addr=0xb71920 | source=crates/kr-platform/src/hitch.rs:92 | blocks=360..392
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b71920_part9(l: &mut LocalsB71920, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            let _ = (((l.v166 as i64).wrapping_add(((8_i64.wrapping_mul(l.v130)).wrapping_add(240_i64)))), l.v215);
            let _ = (((l.v166 as i64).wrapping_add(230_i64)), (l.s1c as i64));
            return Some(if (l.v163 < ((l.v198 as i64).wrapping_add(2_i64))) { 361 } else { 370 });
        }
        361 => {
            return Some(if (((((l.v198 as i64).wrapping_sub(l.v130)).wrapping_add(1_i64)) & 3_i64) != 0_i64) { 362 } else { 365 });
        }
        362 => {
            l.v167 = 0_i64;
            return Some(363);
        }
        363 => {
            l.v100 = (((l.nb as i64).wrapping_add(((8_i64.wrapping_mul(l.v130)).wrapping_add((240_i64.wrapping_add((8_i64.wrapping_mul(l.v167)))))))) as u64);
            let _ = (((l.v100 as i64).wrapping_add(176_i64)), (l.nb as i64));
            let _ = (((l.v100 as i64).wrapping_add(228_i64)), (0_i64.wrapping_add(l.v163)));
            return Some(if (((((l.v198 as i64).wrapping_sub(l.v130)).wrapping_add(1_i64)) & 3_i64) != l.v167) { 363 } else { 364 });
        }
        364 => {
            l.v163 = (l.v163 as i64).wrapping_add(l.v167);
            return Some(365);
        }
        365 => {
            return Some(if (((l.v198 as i64).wrapping_sub(l.v130)) >= 3_i64) { 366 } else { 369 });
        }
        366 => {
            return Some(367);
        }
        367 => {
            l.v168 = ((l.nb as i64).wrapping_add(((8_i64.wrapping_mul(l.v163)).wrapping_add(232_i64))));
            let _ = ((l.v168.wrapping_add(176_i64)), (l.nb as i64));
            let _ = ((l.v168.wrapping_add(228_i64)), l.v163);
            l.v169 = ((l.nb as i64).wrapping_add(((8_i64.wrapping_mul(l.v163)).wrapping_add(240_i64))));
            let _ = ((l.v169.wrapping_add(176_i64)), (l.nb as i64));
            let _ = ((l.v169.wrapping_add(228_i64)), (l.v163.wrapping_add(1_i64)));
            l.v170 = ((l.nb as i64).wrapping_add(((8_i64.wrapping_mul(l.v163)).wrapping_add(248_i64))));
            let _ = ((l.v170.wrapping_add(176_i64)), (l.nb as i64));
            let _ = ((l.v170.wrapping_add(228_i64)), (l.v163.wrapping_add(2_i64)));
            l.v171 = ((l.nb as i64).wrapping_add(((8_i64.wrapping_mul(l.v163)).wrapping_add(256_i64))));
            let _ = ((l.v171.wrapping_add(176_i64)), (l.nb as i64));
            let _ = ((l.v171.wrapping_add(228_i64)), (l.v163.wrapping_add(3_i64)));
            l.v163 = (l.v163 as i64).wrapping_add(4_i64);
            return Some(if (l.v163 != ((l.v198 as i64).wrapping_add(2_i64))) { 367 } else { 368 });
        }
        368 => {
            return Some(369);
        }
        369 => {
            return Some(370);
        }
        370 => {
            return Some(371);
        }
        371 => {
            l.v111 = l.v201;
            return Some(372);
        }
        372 => {
            l.v113 = ((l.v182 as i64) as i8);
            // ++qword_3288F68;
            return Some(373);
        }
        373 => {
            l.v114 = ((l.v111.wrapping_add(((l.v104 as i64).wrapping_add(46_i64)))) as u32);
            return Some(if ((l.v114 as i64) <= 199_i64) { 374 } else { 383 });
        }
        374 => {
            let _ = ((l.v111.wrapping_add(((l.v104 as i64).wrapping_add(46_i64)))), ((l.v114 as i64).wrapping_add(1_i64)));
            let _ = _InterlockedIncrement(&[0_i64]);
            return Some(if (0_i64 > 2_i64) { 375 } else { 382 });
        }
        375 => {
            l.v115 = 0_i64;
            return Some(if (((l.v225 as i64).wrapping_mul(((0.5_f64).to_bits() as i64))) > (l.v226 as i64)) { 376 } else { 377 });
        }
        376 => {
            l.v115 = 0_i64;
            return Some(377);
        }
        377 => {
            let _ = ((l.v239.wrapping_add(0_i64)), l.v115);
            let _ = ((l.v239.wrapping_add(1_i64)), 3_i64);
            l.v231 = l.v227;
            l.ptr = 0_i64;
            l.v233 = (l.v225 as i64);
            let _ = (0_i64, 0_i64);
            l.v235 = (l.v226 as i64);
            let _ = (0_i64, 0_i64);
            l.v237 = l.v239;
            let _ = (0_i64, 0_i64);
            l.v245 = 3_i64;
            l.v246 = 0_i64;
            l.v247 = 18_i64;
            l.v249 = 0_i64;
            l.v250 = l.v231;
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 0_i64);
            l.v241 = 18_i64;
            l.v242 = 0_i64;
            l.v243 = 0_i64;
            l.v244 = 31_i64;
            l.v248 = 472446402561_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 378 } else { 379 });
        }
        378 => {
            let _ = (0_i64, 0_i64);
            return Some(379);
        }
        379 => {
            l.v117 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 380 } else { 381 });
        }
        380 => {
            l.v117 = 0_i64;
            return Some(381);
        }
        381 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v117, 0_i64]); 0_i64 });
            return Some(382);
        }
        382 => {
            return Some(383);
        }
        383 => {
            return Some(if ((l.v113 as i64) == 0_i64) { 384 } else { 388 });
        }
        384 => {
            return Some(385);
        }
        385 => {
            return Some(if (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[(l.v100 as i64)]) == 0_i64)) { 386 } else { 387 });
        }
        386 => {
            let _ = (0_i64, 1_i64);
            return Some(387);
        }
        387 => {
            return Some(388);
        }
        388 => {
            return Some(389);
        }
        389 => {
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 390 } else { 391 });
        }
        390 => {
            let _ = syscall(&[202_i64, 0_i64, 129_i64, 1_i64]);
            return Some(391);
        }
        391 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xb71920 | size=7601B | source=crates/kr-platform/src/hitch.rs:92
// attributed_module=kr_platform::hitch | attr_crate=kr-platform | attr_source=crates/kr-platform/src/hitch.rs:92 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_b71920(mut a1: i64) {
    let mut l = LocalsB71920 {
        a1,
        i: 0_i64,
        j: 0_i64,
        k: 0_i64,
        m: 0_i64,
        n: 0_u64,
        na: 0_u64,
        nb: 0_u64,
        ptr: 0_i64,
        s1: 0_i64,
        s1a: 0_i64,
        s1b: 0_u64,
        s1c: 0_i16,
        s1d: 0.0_f64,
        si128: 0_i128,
        v1: 0_i64,
        v10: 0_u64,
        v100: 0_u64,
        v101: 0_u64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_u64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_u64,
        v108: 0_i64,
        v109: 0_i32,
        v11: 0_i64,
        v110: 0_i8,
        v111: 0_i64,
        v112: 0_u64,
        v113: 0_i8,
        v114: 0_u32,
        v115: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_u64,
        v120: 0_i8,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_u64,
        v124: 0_u64,
        v125: 0_u64,
        v126: 0_u64,
        v127: 0_i64,
        v128: 0_u64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_u64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_u64,
        v136: 0_i32,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i32,
        v140: 0_i64,
        v141: 0_i16,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_u64,
        v147: 0_u64,
        v148: 0_u64,
        v149: 0_i64,
        v15: 0_i8,
        v150: 0_u32,
        v151: 0_i64,
        v152: 0_i32,
        v153: 0_i64,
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
        v165: 0_u64,
        v166: 0_u64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_u64,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0.0_f64,
        v176: 0.0_f64,
        v177: 0_u64,
        v178: 0_u64,
        v179: 0_i64,
        v180: 0_u32,
        v181: 0_i16,
        v182: 0_i8,
        v183: 0_i8,
        v19: 0_i128,
        v192: 0_i8,
        v193: 0_i32,
        v194: 0_u64,
        v195: 0_i64,
        v196: 0_u64,
        v197: 0_i64,
        v198: 0_u64,
        v199: 0_u64,
        v2: 0_i64,
        v20: 0_i128,
        v200: 0_u64,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i8,
        v204: 0_u64,
        v205: 0_i64,
        v206: 0_u64,
        v207: 0_i64,
        v208: 0_u64,
        v209: 0.0_f64,
        v210: 0_u64,
        v211: 0_i32,
        v212: 0_i8,
        v213: 0_i32,
        v214: 0_i64,
        v215: 0_i64,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i128,
        v220: 0_i64,
        v221: 0_i64,
        v222: 0_u64,
        v223: 0_i64,
        v224: 0_i64,
        v225: 0.0_f64,
        v226: 0.0_f64,
        v227: 0_i64,
        v228: 0_u64,
        v229: 0_u64,
        v23: 0_i64,
        v230: 0_i64,
        v231: 0_i64,
        v233: 0_i64,
        v235: 0_i64,
        v237: 0_i64,
        v239: 0_i64,
        v24: 0_i64,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_i64,
        v246: 0_i64,
        v247: 0_i64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_i64,
        v250: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i8,
        v29: 0_i64,
        v3: 0.0_f64,
        v30: 0_i64,
        v31: 0_u64,
        v32: 0_u64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_u64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_u64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_u64,
        v46: 0_u64,
        v47: 0_i32,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i16,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_u64,
        v58: 0_u64,
        v59: 0_u64,
        v6: 0_i8,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_u32,
        v63: 0_u64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i32,
        v67: 0_i64,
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
        v78: 0_i16,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_u64,
        v88: 0_i8,
        v89: 0_u32,
        v9: 0_i64,
        v90: 0_i32,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i8,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0.0_f64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_b71920_part0(&mut l, _pc),
            1 => sub_b71920_part1(&mut l, _pc),
            2 => sub_b71920_part2(&mut l, _pc),
            3 => sub_b71920_part3(&mut l, _pc),
            4 => sub_b71920_part4(&mut l, _pc),
            5 => sub_b71920_part5(&mut l, _pc),
            6 => sub_b71920_part6(&mut l, _pc),
            7 => sub_b71920_part7(&mut l, _pc),
            8 => sub_b71920_part8(&mut l, _pc),
            9 => sub_b71920_part9(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0xb69900 | source=crates/kr-platform/src/hitch.rs:195 | blocks=234 | chunks=6
#[allow(dead_code)]
struct LocalsB69900 {
    a1: i64,
    a2: u64,
    a3: i128,
    i: i64,
    j: i64,
    n: u64,
    ptr: i64,
    s1: i64,
    s1a: i64,
    s1b: i32,
    s1c: u64,
    si128: i128,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i32,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i128,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i8,
    v114: u64,
    v115: u64,
    v116: u64,
    v117: u64,
    v118: u64,
    v119: u64,
    v12: i64,
    v120: u64,
    v121: i8,
    v122: i64,
    v123: i64,
    v124: i64,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: i8,
    v132: u32,
    v134: i16,
    v135: i8,
    v136: i64,
    v137: i64,
    v138: i64,
    v139: u64,
    v14: i8,
    v140: u64,
    v141: u64,
    v142: u64,
    v143: u64,
    v144: u64,
    v145: i64,
    v146: i64,
    v147: i128,
    v148: u64,
    v149: u64,
    v15: u64,
    v150: i64,
    v151: i128,
    v152: i64,
    v153: i64,
    v155: i64,
    v156: i64,
    v157: i64,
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
    v169: i128,
    v17: i64,
    v170: i64,
    v172: i64,
    v174: i64,
    v176: i64,
    v178: i64,
    v18: u64,
    v180: i64,
    v19: i64,
    v20: u64,
    v21: i64,
    v22: i32,
    v23: u64,
    v24: i8,
    v25: f64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: u64,
    v30: i64,
    v31: i64,
    v32: u64,
    v33: i64,
    v34: i64,
    v35: u64,
    v36: i64,
    v37: f64,
    v38: i64,
    v39: u64,
    v4: i64,
    v40: u64,
    v42: i64,
    v43: i64,
    v44: i32,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i8,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: u64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: u64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: u64,
    v64: i64,
    v65: i64,
    v66: u64,
    v67: u64,
    v68: i8,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: u64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: u64,
    v8: i128,
    v80: i64,
    v81: i64,
    v82: u64,
    v83: i32,
    v84: i64,
    v85: i64,
    v86: u64,
    v87: i8,
    v88: i64,
    v89: i64,
    v9: i128,
    v90: i32,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: u64,
    v96: u64,
    v97: i64,
    v98: u32,
    v99: i64,
}

// split-helper 1/6 | addr=0xb69900 | source=crates/kr-platform/src/hitch.rs:195 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b69900_part0(l: &mut LocalsB69900, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andnot_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_packs_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let strcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f2d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f320 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (__int64(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            l.v153 = l.a1;
            l.n = ((l.a2 as i64) as u64);
            return Some(if (0_i64 != 1_i64) { 1 } else { 233 });
        }
        1 => {
            return Some(if (0_i64 == 2_i64) { 2 } else { 7 });
        }
        2 => {
            return Some(if (0_i64 != 0_i64) { 3 } else { 5 });
        }
        3 => {
            return None;
        }
        4 => {
            return Some(5);
        }
        5 => {
            return Some(17);
        }
        6 => {
            return Some(7);
        }
        7 => {
            let _ = strcpy(&[(l.v169 as i64), ("KR_HITCH".as_ptr() as i64)]);
            l.v8 = (_mm_loadl_epi64(&[((l.v169 as i64).wrapping_add(1_i64))]) as i128);
            l.v9 = (_mm_cmpeq_epi8(&[0_i64, _mm_unpacklo_epi8(&[(l.v8 as i64), (l.v8 as i64)])]) as i128);
            l.si128 = (_mm_load_si128(&[0_i64]) as i128);
            l.v11 = (_mm_or_si128(&[_mm_andnot_si128(&[(l.v9 as i64), (l.si128 as i64)]), _mm_andnot_si128(&[(l.si128 as i64), (l.v9 as i64)])]) as i128);
            return Some(if (_mm_movemask_epi8(&[_mm_packs_epi16(&[(l.v11 as i64), (l.v11 as i64)])]) == 255_i64) { 8 } else { 227 });
        }
        8 => {
            l.v115 = (((l.a3 as i64).wrapping_add(0_i64)) as u64);
            let _ = sub_182f320(&[l.ptr, (l.v169 as i64)]);
            l.v12 = (l.ptr.wrapping_add(1_i64));
            return Some(if ((l.ptr.wrapping_add(0_i64)) != -2_i64) { 9 } else { 226 });
        }
        9 => {
            let _ = (((l.a3 as i64).wrapping_add(0_i64)), (l.v115 as i64));
            return Some(if ((l.ptr.wrapping_add(0_i64)) != -1_i64) { 10 } else { 223 });
        }
        10 => {
            l.v13 = l.v159;
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 11 } else { 12 });
        }
        11 => {
            let _ = free(&[(l.ptr.wrapping_add(1_i64))]);
            let _ = (((l.a3 as i64).wrapping_add(0_i64)), (l.v115 as i64));
            return Some(12);
        }
        12 => {
            return Some(if (l.v13 != 0_i64) { 13 } else { 222 });
        }
        13 => {
            let _ = (0_i64, 2_i64);
            return Some(if (0_i64 != 0_i64) { 14 } else { 16 });
        }
        14 => {
            return None;
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v3 = (__readfsqword(&[4294967216_i64]) as u64);
            return Some(if ((l.v3 as i64) <= 2_i64) { 18 } else { 22 });
        }
        18 => {
            l.v117 = (((l.a3 as i64).wrapping_add(0_i64)) as u64);
            l.v112 = sub_224f20(&[]);
            let _ = (((l.a3 as i64).wrapping_add(0_i64)), (l.v117 as i64));
            l.v5 = l.v112;
            l.v6 = (l.v112.wrapping_add(16_i64));
            l.v7 = 0_i64;
            return Some(if (_InterlockedDecrement64(&[l.v112]) == 0_i64) { 19 } else { 21 });
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v114 = (((l.a3 as i64).wrapping_add(0_i64)) as u64);
            let _ = sub_182f2d0(&[l.v5]);
            let _ = (((l.a3 as i64).wrapping_add(0_i64)), (l.v114 as i64));
            return Some(21);
        }
        21 => {
            return Some(28);
        }
        22 => {
            l.v4 = _InterlockedIncrement64(&[((l.v3 as i64).wrapping_sub(16_i64))]);
            return Some(if ((((if (l.v4 < 0_i64) { 1_i64 } else { 0_i64 }) ^ __OFSUB__(&[(l.v3 as i64), 2_i64])) | (if (l.v4 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 23 } else { 24 });
        }
        23 => {
            let _ = BUG(&[]);
            return Some(24);
        }
        24 => {
            l.v5 = ((l.v3 as i64).wrapping_sub(16_i64));
            l.v6 = (l.v5.wrapping_add(2_i64));
            l.v7 = 0_i64;
            return Some(if (_InterlockedDecrement64(&[l.v5]) == 0_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(20);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(if (l.v7 != l.v6) { 29 } else { 31 });
        }
        29 => {
            return None;
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) != 0_i64) { 32 } else { 33 });
        }
        32 => {
            l.v118 = (((l.a3 as i64).wrapping_add(0_i64)) as u64);
            let _ = sub_220730(&[0_i64]);
            let _ = (((l.a3 as i64).wrapping_add(0_i64)), (l.v118 as i64));
            return Some(33);
        }
        33 => {
            return Some(if ((2_i64.wrapping_mul(0_i64)) != 0_i64) { 34 } else { 41 });
        }
        34 => {
            l.v119 = (((l.a3 as i64).wrapping_add(0_i64)) as u64);
            l.v113 = (sub_220540(&[l.v5]) as i8);
            return Some(if (0_i64 != 0_i64) { 35 } else { 40 });
        }
        35 => {
            return Some(if ((l.v113 as i64) == 0_i64) { 36 } else { 38 });
        }
        36 => {
            return Some(49);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(43);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/6 | addr=0xb69900 | source=crates/kr-platform/src/hitch.rs:195 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b69900_part1(l: &mut LocalsB69900, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v14 = (((l.v113 as i64) ^ 1_i64) as i8);
            let _ = (((l.a3 as i64).wrapping_add(0_i64)), (l.v119 as i64));
            return Some(54);
        }
        41 => {
            return Some(if (0_i64 != 0_i64) { 42 } else { 53 });
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(if ((0_i64 & 9223372036854775807_i64) != 0_i64) { 44 } else { 48 });
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(if (sub_220540(&[l.v5]) == 0_i64) { 46 } else { 47 });
        }
        46 => {
            let _ = (0_i64, 1_i64);
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 50 } else { 51 });
        }
        50 => {
            let _ = syscall(&[202_i64, 0_i64, 129_i64, 1_i64]);
            return Some(51);
        }
        51 => {
            return None;
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v14 = (0_i64 as i8);
            return Some(54);
        }
        54 => {
            l.s1 = l.v153;
            l.v15 = ((l.n as i64) as u64);
            l.v16 = 0_i64;
            l.v116 = (((l.a3 as i64).wrapping_add(0_i64)) as u64);
            return Some(if (0_i64 != 0_i64) { 55 } else { 217 });
        }
        55 => {
            l.v135 = ((l.v14 as i64) as i8);
            l.i = 0_i64;
            return Some(56);
        }
        56 => {
            return Some(if true { 57 } else { 75 });
        }
        57 => {
            l.v120 = ((l.v16.wrapping_add(450_i64)) as u64);
            l.v17 = (16_i64.wrapping_mul((l.v120 as i64)));
            l.v18 = (-1_i64 as u64);
            l.v129 = l.v16;
            return Some(59);
        }
        58 => {
            l.i = (l.i as i64).wrapping_sub(1_i64) as i64;
            return Some(56);
        }
        59 => {
            return Some(if (l.v17 == 0_i64) { 60 } else { 62 });
        }
        60 => {
            l.v23 = ((l.v120 as i64) as u64);
            l.v18 = ((l.v120 as i64) as u64);
            l.v25 = ((l.v116 as i64) as f64);
            l.v26 = l.v129;
            return Some(71);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v19 = (l.v16.wrapping_add(16_i64));
            l.v20 = ((l.v16.wrapping_add(8_i64)) as u64);
            l.v21 = ((l.n as i64).wrapping_sub((l.v20 as i64)));
            return Some(if ((l.n as i64) < (l.v20 as i64)) { 63 } else { 64 });
        }
        63 => {
            l.v20 = ((l.n as i64) as u64);
            return Some(64);
        }
        64 => {
            l.v22 = (memcmp(&[l.v153, l.v16, (l.v20 as i64)]) as i32);
            return Some(if ((l.v22 as i64) != 0_i64) { 65 } else { 66 });
        }
        65 => {
            l.v21 = (l.v22 as i64);
            return Some(66);
        }
        66 => {
            l.v24 = (((if (l.v21 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v21 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v18 = (l.v18 as i64).wrapping_add(1_i64) as u64;
            l.v17 = (l.v17 as i64).wrapping_sub(16_i64);
            l.v16 = l.v19;
            return Some(if ((l.v24 as i64) == 1_i64) { 59 } else { 67 });
        }
        67 => {
            return Some(if ((l.v24 as i64) == 0_i64) { 68 } else { 70 });
        }
        68 => {
            l.v14 = ((l.v135 as i64) as i8);
            l.v25 = ((l.v116 as i64) as f64);
            l.v27 = l.v129;
            return Some(94);
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.v25 = ((l.v116 as i64) as f64);
            l.v26 = l.v129;
            l.v23 = ((l.v120 as i64) as u64);
            return Some(71);
        }
        71 => {
            return Some(if (l.i == 0_i64) { 72 } else { 74 });
        }
        72 => {
            return Some(75);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v16 = (l.v26.wrapping_add(((l.v18 as i64).wrapping_add(57_i64))));
            return Some(56);
        }
        75 => {
            return Some(if ((l.v23 as i64) < 11_i64) { 76 } else { 198 });
        }
        76 => {
            l.v43 = (l.v26.wrapping_add((2_i64.wrapping_mul((l.v18 as i64)))));
            l.v14 = ((l.v135 as i64) as i8);
            l.v27 = l.v26;
            return Some(if ((l.v23 as i64) > (l.v18 as i64)) { 77 } else { 78 });
        }
        77 => {
            l.v44 = (((l.v23 as i64).wrapping_sub((l.v18 as i64))) as i32);
            let _ = memmove(&[(l.v26.wrapping_add(((2_i64.wrapping_mul((l.v18 as i64))).wrapping_add(2_i64)))), (l.v26.wrapping_add((2_i64.wrapping_mul((l.v18 as i64))))), (16_i64.wrapping_mul(((l.v23 as i64).wrapping_sub((l.v18 as i64)))))]);
            let _ = memmove(&[(l.v27.wrapping_add(((3_i64.wrapping_mul((l.v18 as i64))).wrapping_add(26_i64)))), (l.v27.wrapping_add(((3_i64.wrapping_mul((l.v18 as i64))).wrapping_add(23_i64)))), (3_i64.wrapping_mul((8_i64.wrapping_mul((l.v44 as i64)))))]);
            l.v23 = ((l.v120 as i64) as u64);
            l.v25 = ((l.v116 as i64) as f64);
            return Some(78);
        }
        78 => {
            let _ = (l.v43, l.v153);
            let _ = ((l.v43.wrapping_add(1_i64)), (l.v15 as i64));
            l.v45 = (3_i64.wrapping_mul((l.v18 as i64)));
            let _ = ((l.v27.wrapping_add((l.v45.wrapping_add(23_i64)))), 0_i64);
            let _ = ((l.v27.wrapping_add((l.v45.wrapping_add(24_i64)))), 8_i64);
            let _ = ((l.v27.wrapping_add((l.v45.wrapping_add(25_i64)))), 0_i64);
            let _ = ((l.v27.wrapping_add(225_i64)), ((l.v23 as i64).wrapping_add(1_i64)));
            l.v16 = -1_i64;
            l.v46 = (l.v151 as i64);
            return Some(79);
        }
        79 => {
            let _ = ((l.v46.wrapping_add(0_i64)), l.v16);
            l.v5 = ((l.v151 as i64).wrapping_add(0_i64));
            return Some(if (((l.v151 as i64).wrapping_add(0_i64)) == -1_i64) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/6 | addr=0xb69900 | source=crates/kr-platform/src/hitch.rs:195 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b69900_part2(l: &mut LocalsB69900, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aab40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b54ec0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            // ++qword_3288EF8;
            return Some(94);
        }
        81 => {
            return Some(82);
        }
        82 => {
            l.v152 = l.v27;
            l.v147 = (_mm_load_si128(&[l.ptr]) as i128);
            l.v58 = l.v145;
            l.v59 = l.v129;
            l.v60 = (l.v129.wrapping_add(176_i64));
            return Some(if (l.v60 == 0_i64) { 83 } else { 121 });
        }
        83 => {
            l.v27 = l.i;
            l.v149 = ((l.v23 as i64) as u64);
            l.v148 = ((l.a2 as i64) as u64);
            return Some(84);
        }
        84 => {
            l.v138 = l.v5;
            l.v109 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 85 } else { 86 });
        }
        85 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(86);
        }
        86 => {
            l.v110 = 0_i64;
            l.v111 = malloc(&[552_i64]);
            return Some(if (l.v111 == 0_i64) { 87 } else { 89 });
        }
        87 => {
            return Some(88);
        }
        88 => {
            let _ = sub_16c986(&[8_i64, 552_i64]);
            return Some(89);
        }
        89 => {
            let _ = (((l.v111.wrapping_add(11_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v111.wrapping_add(28_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v111.wrapping_add(28_i64)).wrapping_add(1_i64)), l.v109);
            l.v25 = ((l.v116 as i64) as f64);
            l.v23 = (l.v138 as u64);
            return Some(if (l.v110 == -1_i64) { 90 } else { 91 });
        }
        90 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(91);
        }
        91 => {
            let _ = ((l.v109.wrapping_add(176_i64)), l.v111);
            let _ = ((l.v109.wrapping_add(448_i64)), 0_i64);
            let _ = (0_i64, l.v111);
            let _ = (0_i64, (l.v110.wrapping_add(1_i64)));
            return Some(if (l.v58 != l.v110) { 92 } else { 93 });
        }
        92 => {
            let _ = sub_172620(&[0_i64, 48_i64, 0_i64]);
            return Some(93);
        }
        93 => {
            let _ = (((l.v111.wrapping_add(28_i64)).wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v111.wrapping_add(0_i64)), (l.v148 as i64));
            l.v16 = (l.v149 as i64);
            let _ = ((l.v111.wrapping_add(1_i64)), (l.v149 as i64));
            let _ = (((l.v111.wrapping_add(11_i64)).wrapping_add(1_i64)), l.v138);
            l.a3 = (_mm_load_si128(&[(l.v147 as i64)]) as i128);
            let _ = ((l.v111.wrapping_add(12_i64)), (l.a3 as i64));
            let _ = (((l.v111.wrapping_add(29_i64)).wrapping_add(0_i64)), l.v27);
            let _ = ((l.v27.wrapping_add(22_i64)), l.v111);
            let _ = ((l.v27.wrapping_add(224_i64)), 1_i64);
            // ++qword_3288EF8;
            l.v27 = l.v152;
            return Some(94);
        }
        94 => {
            l.v29 = (3_i64.wrapping_mul((l.v18 as i64)));
            l.v30 = (l.v27.wrapping_add(((3_i64.wrapping_mul((l.v18 as i64))).wrapping_add(23_i64))));
            l.v31 = (l.v27.wrapping_add((l.v29.wrapping_add(25_i64))));
            return Some(if (l.v31 == (l.v27.wrapping_add((l.v29.wrapping_add(23_i64))))) { 95 } else { 96 });
        }
        95 => {
            let _ = sub_1aab40(&[l.v30, (l.a2 as i64), (l.v23 as i64), l.v16, (l.a3 as i64), (l.v25 as i64)]);
            l.v25 = ((l.v116 as i64) as f64);
            return Some(96);
        }
        96 => {
            let _ = (((l.v30.wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_mul(l.v31)))), (l.v25 as i64));
            l.v32 = ((l.v31.wrapping_add(1_i64)) as u64);
            let _ = ((l.v30.wrapping_add(2_i64)), (l.v31.wrapping_add(1_i64)));
            return Some(if (l.v31 >= 299_i64) { 97 } else { 116 });
        }
        97 => {
            l.v33 = l.v30;
            l.v34 = (l.v30.wrapping_add(1_i64));
            let _ = (l.v30, 0_i64);
            let _ = ((l.v30.wrapping_add(1_i64)), 8_i64);
            let _ = ((l.v30.wrapping_add(2_i64)), 0_i64);
            let _ = sub_b54ec0(&[l.v34, (l.v32 as i64), (l.v23 as i64), l.v16]);
            l.v35 = (((l.v32 as i64) & 7_i64) as u64);
            l.v36 = ((l.v32 as i64) & 9223372036854775800_i64);
            l.v37 = (((-0.0_f64).to_bits() as i64) as f64);
            l.v38 = l.v34;
            return Some(98);
        }
        98 => {
            l.v37 = (((l.v37 as i64).wrapping_add((l.v38.wrapping_add(((l.v38.wrapping_add(1_i64)).wrapping_add(((l.v38.wrapping_add(2_i64)).wrapping_add(((l.v38.wrapping_add(3_i64)).wrapping_add(((l.v38.wrapping_add(4_i64)).wrapping_add(((l.v38.wrapping_add(5_i64)).wrapping_add(((l.v38.wrapping_add(6_i64)).wrapping_add((l.v38.wrapping_add(7_i64)))))))))))))))))) as f64);
            l.v38 = (l.v38 as i64).wrapping_add(8_i64);
            l.v36 = (l.v36 as i64).wrapping_sub(8_i64);
            return Some(if (l.v36 != 0_i64) { 98 } else { 99 });
        }
        99 => {
            return Some(if (((l.v32 as i64) & 7_i64) != 0_i64) { 100 } else { 103 });
        }
        100 => {
            return Some(101);
        }
        101 => {
            l.v37 = (((l.v37 as i64).wrapping_add(0_i64)) as f64);
            l.v35 = (l.v35 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v35 as i64) != 0_i64) { 101 } else { 102 });
        }
        102 => {
            return Some(103);
        }
        103 => {
            let _ = ((l.v151 as i64), ({ let _d = (l.v32 as i64); if _d == 0 { 0_i64 } else { (l.v37 as i64).wrapping_div(_d) } }));
            return Some(if (0_i64 > 2_i64) { 104 } else { 113 });
        }
        104 => {
            let _ = (((l.v147 as i64).wrapping_add(0_i64)), (l.v32 as i64));
            l.v39 = ((95_i64.wrapping_mul(({ let _d = 100_i64; if _d == 0 { 0_i64 } else { (l.v32 as i64).wrapping_div(_d) } }))) as u64);
            return Some(if ((l.v39 as i64) >= (l.v32 as i64)) { 105 } else { 106 });
        }
        105 => {
            let _ = sub_172658(&[(l.v39 as i64), (l.v32 as i64), 0_i64]);
            return Some(106);
        }
        106 => {
            l.v40 = ((99_i64.wrapping_mul(({ let _d = 100_i64; if _d == 0 { 0_i64 } else { (l.v32 as i64).wrapping_div(_d) } }))) as u64);
            return Some(if ((l.v40 as i64) >= (l.v32 as i64)) { 107 } else { 108 });
        }
        107 => {
            let _ = sub_172658(&[(99_i64.wrapping_mul(({ let _d = 100_i64; if _d == 0 { 0_i64 } else { (l.v32 as i64).wrapping_div(_d) } }))), (l.v32 as i64), 0_i64]);
            return Some(108);
        }
        108 => {
            let _ = (((l.v169 as i64).wrapping_add(0_i64)), l.v153);
            let _ = (((l.v169 as i64).wrapping_add(1_i64)), 0_i64);
            l.v170 = (l.v147 as i64);
            let _ = (0_i64, 0_i64);
            l.v172 = (l.v151 as i64);
            let _ = (0_i64, 0_i64);
            l.v174 = (l.v34.wrapping_add((4_i64.wrapping_mul(((l.v32 as i64) & -2_i64)))));
            let _ = (0_i64, 0_i64);
            l.v176 = (l.v34.wrapping_add((l.v39 as i64)));
            let _ = (0_i64, 0_i64);
            l.v178 = (l.v34.wrapping_add((l.v40 as i64)));
            let _ = (0_i64, 0_i64);
            l.v180 = (l.v34.wrapping_add(((l.v32 as i64).wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            l.v163 = 3_i64;
            l.v164 = 0_i64;
            l.v165 = 18_i64;
            l.v167 = 0_i64;
            l.v168 = (l.v169 as i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            l.v159 = 18_i64;
            l.v160 = 0_i64;
            l.v161 = 0_i64;
            l.v162 = 31_i64;
            l.v166 = 837518622721_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 109 } else { 110 });
        }
        109 => {
            let _ = (0_i64, 0_i64);
            return Some(110);
        }
        110 => {
            l.v42 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 111 } else { 112 });
        }
        111 => {
            l.v42 = 0_i64;
            return Some(112);
        }
        112 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v42, l.ptr]); 0_i64 });
            return Some(113);
        }
        113 => {
            return Some(if (l.v33 != 0_i64) { 114 } else { 115 });
        }
        114 => {
            let _ = free(&[l.v34]);
            return Some(115);
        }
        115 => {
            return Some(116);
        }
        116 => {
            return Some(if (((l.v14 as i64) != 0_i64) || ((0_i64 & 9223372036854775807_i64) == 0_i64)) { 117 } else { 119 });
        }
        117 => {
            return Some(49);
        }
        118 => {
            return Some(119);
        }
        119 => {
            return Some(45);
        }
        _ => None,
    }
}

// split-helper 4/6 | addr=0xb69900 | source=crates/kr-platform/src/hitch.rs:195 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b69900_part3(l: &mut LocalsB69900, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            l.v61 = 0_i64;
            return Some(122);
        }
        122 => {
            return Some(if true { 123 } else { 197 });
        }
        123 => {
            return Some(if (l.v58 != l.v61) { 124 } else { 125 });
        }
        124 => {
            let _ = sub_172620(&[0_i64, 53_i64, 0_i64]);
            return Some(125);
        }
        125 => {
            l.v62 = (l.v59.wrapping_add(448_i64));
            l.v63 = ((l.v60.wrapping_add(225_i64)) as u64);
            l.v150 = l.v61;
            return Some(if ((l.v63 as i64) < 11_i64) { 126 } else { 143 });
        }
        126 => {
            l.v64 = (l.v62.wrapping_add(1_i64));
            l.v65 = (l.v60.wrapping_add((16_i64.wrapping_mul(l.v62))));
            l.v130 = l.v59;
            return Some(if (l.v62 >= (l.v63 as i64)) { 127 } else { 128 });
        }
        127 => {
            l.v169 = ((l.v147 as i64) as i128);
            return Some(129);
        }
        128 => {
            l.v136 = l.v5;
            l.v66 = (((l.v63 as i64).wrapping_sub(l.v62)) as u64);
            l.v143 = ((l.v23 as i64) as u64);
            l.v140 = ((l.a2 as i64) as u64);
            l.v123 = l.v62;
            l.v146 = (l.v63 as i64);
            let _ = memmove(&[(l.v60.wrapping_add((16_i64.wrapping_mul(l.v64)))), (l.v60.wrapping_add((16_i64.wrapping_mul(l.v62)))), (16_i64.wrapping_mul(((l.v63 as i64).wrapping_sub(l.v62))))]);
            l.v169 = ((l.v147 as i64) as i128);
            l.v67 = ((24_i64.wrapping_mul((l.v66 as i64))) as u64);
            l.v61 = l.v150;
            let _ = memmove(&[(l.v60.wrapping_add(((12_i64.wrapping_mul(l.v64)).wrapping_add(92_i64)))), (l.v60.wrapping_add(((12_i64.wrapping_mul(l.v123)).wrapping_add(92_i64)))), (l.v67 as i64)]);
            l.v63 = (l.v146 as u64);
            l.v62 = l.v123;
            l.v5 = l.v136;
            l.a2 = ((l.v140 as i64) as u64);
            l.v23 = ((l.v143 as i64) as u64);
            l.v25 = ((l.v116 as i64) as f64);
            return Some(129);
        }
        129 => {
            let _ = (l.v65, (l.a2 as i64));
            let _ = ((l.v65.wrapping_add(1_i64)), (l.v23 as i64));
            l.v69 = (3_i64.wrapping_mul(l.v62));
            let _ = ((l.v60.wrapping_add(((4_i64.wrapping_mul(l.v69)).wrapping_add(92_i64)))), l.v5);
            l.a3 = (_mm_load_si128(&[(l.v169 as i64)]) as i128);
            let _ = ((l.v60.wrapping_add(((4_i64.wrapping_mul(l.v69)).wrapping_add(96_i64)))), (l.a3 as i64));
            return Some(if (l.v62 < (l.v63 as i64)) { 130 } else { 131 });
        }
        130 => {
            l.v70 = l.v62;
            l.v71 = ((l.v63 as i64) as u64);
            let _ = memmove(&[(l.v60.wrapping_add(((4_i64.wrapping_mul(l.v62)).wrapping_add(236_i64)))), (l.v60.wrapping_add(((4_i64.wrapping_mul(l.v64)).wrapping_add(228_i64)))), (8_i64.wrapping_mul(((l.v63 as i64).wrapping_sub(l.v62))))]);
            l.v63 = ((l.v71 as i64) as u64);
            l.v61 = l.v150;
            l.v62 = l.v70;
            l.v25 = ((l.v116 as i64) as f64);
            return Some(131);
        }
        131 => {
            l.v23 = (l.i as u64);
            let _ = ((l.v60.wrapping_add(((4_i64.wrapping_mul(l.v62)).wrapping_add(232_i64)))), l.i);
            let _ = ((l.v60.wrapping_add(225_i64)), ((l.v63 as i64).wrapping_add(1_i64)));
            l.v72 = -1_i64;
            return Some(if (l.v64 < ((l.v63 as i64).wrapping_add(2_i64))) { 132 } else { 141 });
        }
        132 => {
            l.v23 = (((((l.v63 as i64).wrapping_sub(l.v62)).wrapping_add(1_i64)) & 3_i64) as u64);
            return Some(if (((((l.v63 as i64).wrapping_sub(l.v62)).wrapping_add(1_i64)) & 3_i64) != 0_i64) { 133 } else { 136 });
        }
        133 => {
            l.a2 = (0_i64 as u64);
            return Some(134);
        }
        134 => {
            l.v73 = (l.v60.wrapping_add(((4_i64.wrapping_mul(l.v62)).wrapping_add((232_i64.wrapping_add((4_i64.wrapping_mul((l.a2 as i64)))))))));
            let _ = ((l.v73.wrapping_add(176_i64)), l.v60);
            let _ = ((l.v73.wrapping_add(448_i64)), (0_i64.wrapping_add(l.v64)));
            return Some(if ((l.v23 as i64) != (l.a2 as i64)) { 134 } else { 135 });
        }
        135 => {
            l.v64 = (l.v64 as i64).wrapping_add((l.a2 as i64));
            return Some(136);
        }
        136 => {
            return Some(if (((l.v63 as i64).wrapping_sub(l.v62)) >= 3_i64) { 137 } else { 140 });
        }
        137 => {
            return Some(138);
        }
        138 => {
            l.v74 = (l.v60.wrapping_add(((4_i64.wrapping_mul(l.v64)).wrapping_add(228_i64))));
            let _ = ((l.v74.wrapping_add(176_i64)), l.v60);
            let _ = ((l.v74.wrapping_add(448_i64)), l.v64);
            l.v75 = (l.v60.wrapping_add(((4_i64.wrapping_mul(l.v64)).wrapping_add(232_i64))));
            let _ = ((l.v75.wrapping_add(176_i64)), l.v60);
            let _ = ((l.v75.wrapping_add(448_i64)), (l.v64.wrapping_add(1_i64)));
            l.v76 = (l.v60.wrapping_add(((4_i64.wrapping_mul(l.v64)).wrapping_add(236_i64))));
            let _ = ((l.v76.wrapping_add(176_i64)), l.v60);
            let _ = ((l.v76.wrapping_add(448_i64)), (l.v64.wrapping_add(2_i64)));
            l.v23 = ((l.v60.wrapping_add(((4_i64.wrapping_mul(l.v64)).wrapping_add(240_i64)))) as u64);
            let _ = (((l.v23 as i64).wrapping_add(176_i64)), l.v60);
            l.a2 = ((l.v64.wrapping_add(3_i64)) as u64);
            let _ = (((l.v23 as i64).wrapping_add(448_i64)), (l.v64.wrapping_add(3_i64)));
            l.v64 = (l.v64 as i64).wrapping_add(4_i64);
            return Some(if (l.v64 != ((l.v63 as i64).wrapping_add(2_i64))) { 138 } else { 139 });
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(141);
        }
        141 => {
            l.v16 = l.v145;
            return Some(190);
        }
        142 => {
            return Some(143);
        }
        143 => {
            l.v144 = ((l.v23 as i64) as u64);
            l.v141 = ((l.a2 as i64) as u64);
            l.v137 = l.v5;
            l.v146 = (l.v63 as i64);
            return Some(if (l.v62 >= 5_i64) { 144 } else { 151 });
        }
        144 => {
            return Some(if (l.v62 == 5_i64) { 145 } else { 146 });
        }
        145 => {
            l.v68 = (0_i64 as i8);
            l.v124 = 5_i64;
            l.s1a = 5_i64;
            return Some(150);
        }
        146 => {
            return Some(if (l.v62 == 6_i64) { 147 } else { 148 });
        }
        147 => {
            l.v68 = (1_i64 as i8);
            l.s1a = 5_i64;
            l.v124 = 0_i64;
            return Some(149);
        }
        148 => {
            l.v124 = (l.v62.wrapping_sub(7_i64));
            l.v68 = (1_i64 as i8);
            l.s1a = 6_i64;
            return Some(149);
        }
        149 => {
            return Some(150);
        }
        150 => {
            return Some(152);
        }
        151 => {
            l.v124 = l.v62;
            l.s1a = 4_i64;
            l.v68 = (0_i64 as i8);
            return Some(152);
        }
        152 => {
            l.v77 = malloc(&[552_i64]);
            return Some(if (l.v77 == 0_i64) { 153 } else { 155 });
        }
        153 => {
            return Some(88);
        }
        154 => {
            return Some(155);
        }
        155 => {
            l.v78 = l.v77;
            l.v131 = ((l.v68 as i64) as i8);
            let _ = ((l.v77.wrapping_add(22_i64)), 0_i64);
            l.v79 = (((l.v60.wrapping_add(225_i64)).wrapping_add((!l.s1a))) as u64);
            let _ = ((l.v77.wrapping_add(225_i64)), (l.v79 as i64));
            return Some(if ((l.v79 as i64) >= 12_i64) { 156 } else { 157 });
        }
        156 => {
            let _ = sub_172550(&[0_i64, (l.v79 as i64), 11_i64, 0_i64]);
            return Some(157);
        }
        157 => {
            l.v27 = l.v77;
            l.v80 = (16_i64.wrapping_mul(l.s1a));
            l.v148 = ((l.v60.wrapping_add(l.v80)) as u64);
            l.v149 = ((l.v60.wrapping_add((l.v80.wrapping_add(8_i64)))) as u64);
            let _ = memcpy(&[l.v78, (l.v60.wrapping_add((l.v80.wrapping_add(16_i64)))), (16_i64.wrapping_mul((l.v79 as i64)))]);
            let _ = memcpy(&[(l.v78.wrapping_add(92_i64)), (l.v60.wrapping_add(((12_i64.wrapping_mul(l.s1a)).wrapping_add(104_i64)))), (24_i64.wrapping_mul((l.v79 as i64)))]);
            let _ = ((l.v60.wrapping_add(225_i64)), l.s1a);
            l.v81 = (l.v60.wrapping_add(((12_i64.wrapping_mul(l.s1a)).wrapping_add(92_i64))));
            l.v169 = (_mm_loadu_si128(&[(l.v60.wrapping_add(((12_i64.wrapping_mul(l.s1a)).wrapping_add(96_i64))))]) as i128);
            l.v82 = ((l.v78.wrapping_add(225_i64)) as u64);
            l.v83 = (((l.v82 as i64).wrapping_add(1_i64)) as i32);
            return Some(if ((l.v82 as i64) > 11_i64) { 158 } else { 159 });
        }
        158 => {
            let _ = sub_172550(&[0_i64, ((l.v82 as i64).wrapping_add(1_i64)), 12_i64, 0_i64]);
            return Some(159);
        }
        159 => {
            l.v156 = l.v81;
            return Some(if ((l.v146.wrapping_sub(l.s1a)) != (l.v83 as i64)) { 160 } else { 161 });
        }
        _ => None,
    }
}

// split-helper 5/6 | addr=0xb69900 | source=crates/kr-platform/src/hitch.rs:195 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b69900_part4(l: &mut LocalsB69900, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            let _ = sub_172620(&[0_i64, 40_i64, 0_i64]);
            return Some(161);
        }
        161 => {
            let _ = memcpy(&[(l.v78.wrapping_add(228_i64)), (l.v60.wrapping_add(((4_i64.wrapping_mul(l.s1a)).wrapping_add(232_i64)))), (8_i64.wrapping_mul((l.v83 as i64)))]);
            l.v84 = ((l.v83 as i64) & 3_i64);
            return Some(if ((l.v82 as i64) >= 3_i64) { 162 } else { 168 });
        }
        162 => {
            l.v88 = ((l.v83 as i64) & 28_i64);
            l.v85 = 0_i64;
            l.v86 = (l.v124 as u64);
            l.v87 = ((l.v131 as i64) as i8);
            return Some(163);
        }
        163 => {
            l.v89 = (l.v78.wrapping_add(((4_i64.wrapping_mul(l.v85)).wrapping_add(228_i64))));
            let _ = ((l.v89.wrapping_add(176_i64)), l.v78);
            l.v90 = (l.v85 as i32);
            let _ = ((l.v89.wrapping_add(448_i64)), l.v85);
            l.v91 = (l.v78.wrapping_add(((4_i64.wrapping_mul(l.v85)).wrapping_add(232_i64))));
            let _ = ((l.v91.wrapping_add(176_i64)), l.v78);
            let _ = ((l.v91.wrapping_add(448_i64)), (l.v85.wrapping_add(1_i64)));
            l.v92 = (l.v78.wrapping_add(((4_i64.wrapping_mul(l.v85)).wrapping_add(236_i64))));
            let _ = ((l.v92.wrapping_add(176_i64)), l.v78);
            let _ = ((l.v92.wrapping_add(448_i64)), (l.v85.wrapping_add(2_i64)));
            l.v93 = (l.v78.wrapping_add(((4_i64.wrapping_mul(l.v85)).wrapping_add(240_i64))));
            l.v85 = (l.v85 as i64).wrapping_add(4_i64);
            let _ = ((l.v93.wrapping_add(176_i64)), l.v78);
            l.a2 = (((l.v90 as i64).wrapping_add(3_i64)) as u64);
            let _ = ((l.v93.wrapping_add(448_i64)), (l.a2 as i64));
            return Some(if (l.v85 != l.v88) { 163 } else { 164 });
        }
        164 => {
            return Some(if (l.v84 == 0_i64) { 165 } else { 167 });
        }
        165 => {
            return Some(172);
        }
        166 => {
            return Some(167);
        }
        167 => {
            return Some(169);
        }
        168 => {
            l.v85 = 0_i64;
            l.v86 = (l.v124 as u64);
            l.v87 = ((l.v131 as i64) as i8);
            return Some(169);
        }
        169 => {
            return Some(170);
        }
        170 => {
            l.v94 = (l.v78.wrapping_add(((4_i64.wrapping_mul(l.v85)).wrapping_add(228_i64))));
            let _ = ((l.v94.wrapping_add(176_i64)), l.v78);
            let _ = ((l.v94.wrapping_add(448_i64)), 0_i64);
            l.v84 = (l.v84 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v84 != 0_i64) { 170 } else { 171 });
        }
        171 => {
            return Some(172);
        }
        172 => {
            return Some(if ((l.v87 as i64) == 0_i64) { 173 } else { 174 });
        }
        173 => {
            l.v78 = l.v60;
            return Some(174);
        }
        174 => {
            let _ = (l.ptr, (l.v169 as i64));
            l.v95 = ((l.v78.wrapping_add(225_i64)) as u64);
            l.v96 = (((l.v86 as i64).wrapping_add(1_i64)) as u64);
            l.v97 = (l.v78.wrapping_add((8_i64.wrapping_mul((l.v86 as i64)))));
            l.v98 = (((l.v95 as i64).wrapping_sub((l.v86 as i64))) as u32);
            return Some(if ((l.v95 as i64) <= (l.v86 as i64)) { 175 } else { 176 });
        }
        175 => {
            let _ = (l.v97, (l.v141 as i64));
            let _ = ((l.v97.wrapping_add(1_i64)), (l.v144 as i64));
            l.v101 = (3_i64.wrapping_mul((l.v86 as i64)));
            let _ = ((l.v78.wrapping_add(((4_i64.wrapping_mul(l.v101)).wrapping_add(92_i64)))), l.v137);
            let _ = ((l.v78.wrapping_add(((4_i64.wrapping_mul(l.v101)).wrapping_add(96_i64)))), _mm_load_si128(&[(l.v147 as i64)]));
            return Some(177);
        }
        176 => {
            l.s1b = (((l.v95 as i64).wrapping_sub((l.v86 as i64))) as i32);
            l.v146 = (l.v78.wrapping_add((8_i64.wrapping_mul((l.v86 as i64)))));
            l.v132 = (((l.v95 as i64).wrapping_sub((l.v86 as i64))) as u32);
            let _ = memmove(&[(l.v78.wrapping_add((8_i64.wrapping_mul((l.v96 as i64))))), l.v146, (16_i64.wrapping_mul(((l.v95 as i64).wrapping_sub((l.v86 as i64)))))]);
            l.v155 = (3_i64.wrapping_mul(l.v124));
            l.s1c = ((8_i64.wrapping_mul((l.s1b as i64))) as u64);
            let _ = memmove(&[(l.v78.wrapping_add(((12_i64.wrapping_mul((l.v96 as i64))).wrapping_add(92_i64)))), (l.v78.wrapping_add(((12_i64.wrapping_mul(l.v124)).wrapping_add(92_i64)))), (3_i64.wrapping_mul((l.s1c as i64)))]);
            l.v99 = l.v146;
            let _ = (l.v146, (l.v141 as i64));
            let _ = ((l.v99.wrapping_add(1_i64)), (l.v144 as i64));
            l.v100 = l.v155;
            let _ = ((l.v78.wrapping_add(((4_i64.wrapping_mul(l.v155)).wrapping_add(92_i64)))), l.v137);
            let _ = ((l.v78.wrapping_add(((4_i64.wrapping_mul(l.v100)).wrapping_add(96_i64)))), _mm_load_si128(&[(l.v147 as i64)]));
            let _ = memmove(&[(l.v78.wrapping_add(((4_i64.wrapping_mul(l.v124)).wrapping_add(236_i64)))), (l.v78.wrapping_add(((4_i64.wrapping_mul((l.v96 as i64))).wrapping_add(228_i64)))), (l.s1c as i64)]);
            l.v98 = ((l.v132 as i64) as u32);
            l.v86 = (l.v124 as u64);
            return Some(177);
        }
        177 => {
            l.v25 = ((l.v116 as i64) as f64);
            l.v102 = ((l.v95 as i64).wrapping_add(2_i64));
            l.v23 = (l.i as u64);
            let _ = ((l.v78.wrapping_add(((4_i64.wrapping_mul((l.v86 as i64))).wrapping_add(232_i64)))), l.i);
            let _ = ((l.v78.wrapping_add(225_i64)), ((l.v95 as i64).wrapping_add(1_i64)));
            return Some(if ((l.v96 as i64) < ((l.v95 as i64).wrapping_add(2_i64))) { 178 } else { 189 });
        }
        178 => {
            l.v103 = (((((l.v95 as i64).wrapping_sub((l.v86 as i64))).wrapping_add(1_i64)) & 3_i64) as i32);
            return Some(if ((l.v103 as i64) != 0_i64) { 179 } else { 184 });
        }
        179 => {
            l.v23 = ((l.v78.wrapping_add(((4_i64.wrapping_mul((l.v86 as i64))).wrapping_add(232_i64)))) as u64);
            l.j = 0_i64;
            return Some(180);
        }
        180 => {
            return Some(if (l.j != (l.v103 as i64)) { 181 } else { 183 });
        }
        181 => {
            l.a2 = (((l.v23 as i64).wrapping_add((8_i64.wrapping_mul(l.j)))) as u64);
            let _ = (((l.a2 as i64).wrapping_add(176_i64)), l.v78);
            return Some(180);
        }
        182 => {
            let _ = (((l.a2 as i64).wrapping_add(448_i64)), (0_i64.wrapping_add((l.v96 as i64))));
            return Some(180);
        }
        183 => {
            l.v96 = ((l.v96 as i64).wrapping_add(l.j) as u64);
            return Some(184);
        }
        184 => {
            return Some(if ((l.v98 as i64) >= 3_i64) { 185 } else { 188 });
        }
        185 => {
            return Some(186);
        }
        186 => {
            l.v105 = (l.v78.wrapping_add(((4_i64.wrapping_mul((l.v96 as i64))).wrapping_add(228_i64))));
            let _ = ((l.v105.wrapping_add(176_i64)), l.v78);
            let _ = ((l.v105.wrapping_add(448_i64)), (l.v96 as i64));
            l.v106 = (l.v78.wrapping_add(((4_i64.wrapping_mul((l.v96 as i64))).wrapping_add(232_i64))));
            let _ = ((l.v106.wrapping_add(176_i64)), l.v78);
            let _ = ((l.v106.wrapping_add(448_i64)), ((l.v96 as i64).wrapping_add(1_i64)));
            l.v107 = (l.v78.wrapping_add(((4_i64.wrapping_mul((l.v96 as i64))).wrapping_add(236_i64))));
            let _ = ((l.v107.wrapping_add(176_i64)), l.v78);
            let _ = ((l.v107.wrapping_add(448_i64)), ((l.v96 as i64).wrapping_add(2_i64)));
            l.v108 = (l.v78.wrapping_add(((4_i64.wrapping_mul((l.v96 as i64))).wrapping_add(240_i64))));
            let _ = ((l.v108.wrapping_add(176_i64)), l.v78);
            l.v23 = (((l.v96 as i64).wrapping_add(3_i64)) as u64);
            let _ = ((l.v108.wrapping_add(448_i64)), ((l.v96 as i64).wrapping_add(3_i64)));
            l.v96 = ((l.v96 as i64).wrapping_add(4_i64) as u64);
            return Some(if ((l.v96 as i64) != l.v102) { 186 } else { 187 });
        }
        187 => {
            return Some(188);
        }
        188 => {
            return Some(189);
        }
        189 => {
            l.v61 = (l.v150.wrapping_add(1_i64));
            l.v145 = l.v156;
            l.a3 = (_mm_load_si128(&[l.ptr]) as i128);
            l.v151 = ((l.a3 as i64) as i128);
            l.v130 = l.v60;
            l.v16 = l.v157;
            l.v72 = (l.v150.wrapping_add(1_i64));
            return Some(190);
        }
        190 => {
            let _ = (l.v16, l.v72);
            l.v5 = l.v145;
            l.v14 = ((l.v135 as i64) as i8);
            return Some(if (l.v145 == -1_i64) { 191 } else { 193 });
        }
        191 => {
            // ++qword_3288EF8;
            l.v27 = l.v152;
            return Some(94);
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.v147 = (_mm_load_si128(&[(l.v151 as i64)]) as i128);
            l.v58 = l.v157;
            l.v59 = l.v130;
            l.v60 = (l.v130.wrapping_add(22_i64));
            l.a2 = ((l.v148 as i64) as u64);
            l.v23 = ((l.v149 as i64) as u64);
            l.i = l.v27;
            return Some(if (l.v60 == 0_i64) { 194 } else { 196 });
        }
        194 => {
            return Some(84);
        }
        195 => {
            return Some(196);
        }
        196 => {
            return Some(122);
        }
        197 => {
            return Some(198);
        }
        198 => {
            return Some(if ((l.v18 as i64) >= 5_i64) { 199 } else { 206 });
        }
        199 => {
            return Some(if ((l.v18 as i64) == 5_i64) { 200 } else { 201 });
        }
        _ => None,
    }
}

// split-helper 6/6 | addr=0xb69900 | source=crates/kr-platform/src/hitch.rs:195 | blocks=200..234
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b69900_part5(l: &mut LocalsB69900, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v48 = (0_i64 as i8);
            l.v47 = 5_i64;
            return Some(205);
        }
        201 => {
            return Some(if ((l.v18 as i64) == 6_i64) { 202 } else { 203 });
        }
        202 => {
            l.v47 = 5_i64;
            l.v48 = (1_i64 as i8);
            l.v18 = (0_i64 as u64);
            return Some(204);
        }
        203 => {
            l.v18 = ((l.v18 as i64).wrapping_sub(7_i64) as u64);
            l.v47 = 6_i64;
            l.v48 = (1_i64 as i8);
            return Some(204);
        }
        204 => {
            return Some(205);
        }
        205 => {
            return Some(207);
        }
        206 => {
            l.v47 = 4_i64;
            l.v48 = (0_i64 as i8);
            return Some(207);
        }
        207 => {
            l.v49 = malloc(&[456_i64]);
            return Some(if (l.v49 != 0_i64) { 208 } else { 216 });
        }
        208 => {
            l.v27 = l.v49;
            l.v121 = ((l.v48 as i64) as i8);
            let _ = ((l.v49.wrapping_add(22_i64)), 0_i64);
            l.v50 = (l.v129.wrapping_add(450_i64));
            l.v51 = ((l.v50.wrapping_add((!l.v47))) as u64);
            let _ = ((l.v27.wrapping_add(225_i64)), (l.v51 as i64));
            return Some(if ((l.v51 as i64) >= 12_i64) { 209 } else { 210 });
        }
        209 => {
            let _ = sub_172550(&[0_i64, (l.v50.wrapping_add((!l.v47))), 11_i64, 0_i64]);
            return Some(210);
        }
        210 => {
            l.v52 = (16_i64.wrapping_mul(l.v47));
            l.v139 = ((l.v129.wrapping_add((16_i64.wrapping_mul(l.v47)))) as u64);
            l.v142 = ((l.v129.wrapping_add(((16_i64.wrapping_mul(l.v47)).wrapping_add(8_i64)))) as u64);
            l.v134 = (l.v47 as i16);
            l.v53 = (3_i64.wrapping_mul(l.v47));
            let _ = memcpy(&[l.v27, (l.v52.wrapping_add((l.v129.wrapping_add(16_i64)))), (16_i64.wrapping_mul((l.v51 as i64)))]);
            let _ = memcpy(&[(l.v27.wrapping_add(23_i64)), (l.v129.wrapping_add(((8_i64.wrapping_mul(l.v53)).wrapping_add(208_i64)))), (24_i64.wrapping_mul((l.v51 as i64)))]);
            let _ = ((l.v129.wrapping_add(450_i64)), (l.v134 as i64));
            l.v54 = (l.v129.wrapping_add(((8_i64.wrapping_mul(l.v53)).wrapping_add(184_i64))));
            l.v169 = ((l.v129.wrapping_add(((8_i64.wrapping_mul(l.v53)).wrapping_add(192_i64)))) as i128);
            l.i = l.v27;
            return Some(if ((l.v121 as i64) == 0_i64) { 211 } else { 212 });
        }
        211 => {
            l.v27 = l.v129;
            return Some(212);
        }
        212 => {
            l.v55 = ((l.v27.wrapping_add(225_i64)) as u64);
            l.v56 = (l.v27.wrapping_add((2_i64.wrapping_mul((l.v18 as i64)))));
            return Some(if ((l.v55 as i64) > (l.v18 as i64)) { 213 } else { 214 });
        }
        213 => {
            l.v122 = l.v54;
            let _ = memmove(&[(l.v27.wrapping_add(((2_i64.wrapping_mul((l.v18 as i64))).wrapping_add(2_i64)))), l.v56, (16_i64.wrapping_mul(((l.v55 as i64).wrapping_sub((l.v18 as i64)))))]);
            let _ = memmove(&[(l.v27.wrapping_add(((3_i64.wrapping_mul((l.v18 as i64))).wrapping_add(26_i64)))), (l.v27.wrapping_add(((3_i64.wrapping_mul((l.v18 as i64))).wrapping_add(23_i64)))), (3_i64.wrapping_mul((8_i64.wrapping_mul(((l.v55 as i64).wrapping_sub((l.v18 as i64)))))))]);
            l.v54 = l.v122;
            return Some(214);
        }
        214 => {
            let _ = (l.v56, l.s1);
            let _ = ((l.v56.wrapping_add(1_i64)), (l.v15 as i64));
            l.v57 = (3_i64.wrapping_mul((l.v18 as i64)));
            let _ = ((l.v27.wrapping_add((l.v57.wrapping_add(23_i64)))), 0_i64);
            let _ = ((l.v27.wrapping_add((l.v57.wrapping_add(24_i64)))), 8_i64);
            let _ = ((l.v27.wrapping_add((l.v57.wrapping_add(25_i64)))), 0_i64);
            let _ = ((l.v27.wrapping_add(225_i64)), ((l.v55 as i64).wrapping_add(1_i64)));
            let _ = (((l.v151 as i64).wrapping_add(0_i64)), l.v54);
            l.a3 = (_mm_load_si128(&[(l.v169 as i64)]) as i128);
            let _ = (l.ptr, (l.a3 as i64));
            l.v46 = l.v145;
            l.v16 = 0_i64;
            l.v14 = ((l.v135 as i64) as i8);
            l.v25 = ((l.v116 as i64) as f64);
            l.v23 = ((l.v142 as i64) as u64);
            l.a2 = ((l.v139 as i64) as u64);
            return Some(79);
        }
        215 => {
            return Some(216);
        }
        216 => {
            return Some(221);
        }
        217 => {
            l.v28 = malloc(&[456_i64]);
            return Some(if (l.v28 != 0_i64) { 218 } else { 220 });
        }
        218 => {
            l.v27 = l.v28;
            let _ = ((l.v28.wrapping_add(22_i64)), 0_i64);
            let _ = (0_i64, l.v28);
            let _ = (0_i64, 0_i64);
            let _ = ((l.v28.wrapping_add(225_i64)), 1_i64);
            let _ = (l.v28, l.s1);
            let _ = ((l.v28.wrapping_add(1_i64)), (l.v15 as i64));
            let _ = ((l.v28.wrapping_add(23_i64)), 0_i64);
            let _ = ((l.v28.wrapping_add(24_i64)), 8_i64);
            let _ = ((l.v28.wrapping_add(25_i64)), 0_i64);
            l.v18 = (0_i64 as u64);
            // ++qword_3288EF8;
            l.v25 = ((l.v116 as i64) as f64);
            return Some(94);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(221);
        }
        221 => {
            let _ = sub_16c986(&[8_i64, 456_i64]);
            return Some(222);
        }
        222 => {
            return Some(223);
        }
        223 => {
            return Some(224);
        }
        224 => {
            let _ = (0_i64, 1_i64);
            return None;
        }
        225 => {
            return Some(226);
        }
        226 => {
            return Some(228);
        }
        227 => {
            l.v12 = 0_i64;
            return Some(228);
        }
        228 => {
            return Some(if ((((l.v12 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v12 & 3_i64) != 0_i64)) { 229 } else { 231 });
        }
        229 => {
            let _ = ((l.v12.wrapping_add(-1_i64)).wrapping_add(7_i64));
            let _ = (0_i64, 1_i64);
            return None;
        }
        230 => {
            return Some(231);
        }
        231 => {
            return Some(224);
        }
        232 => {
            return Some(233);
        }
        233 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xb69900 | size=5119B | source=crates/kr-platform/src/hitch.rs:195
// attributed_module=kr_platform::hitch | attr_crate=kr-platform | attr_source=crates/kr-platform/src/hitch.rs:195 | confidence=medium (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_b69900(mut a1: i64, mut a2: u64, mut a3: i128) {
    let mut l = LocalsB69900 {
        a1,
        a2,
        a3,
        i: 0_i64,
        j: 0_i64,
        n: 0_u64,
        ptr: 0_i64,
        s1: 0_i64,
        s1a: 0_i64,
        s1b: 0_i32,
        s1c: 0_u64,
        si128: 0_i128,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i32,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i128,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i8,
        v114: 0_u64,
        v115: 0_u64,
        v116: 0_u64,
        v117: 0_u64,
        v118: 0_u64,
        v119: 0_u64,
        v12: 0_i64,
        v120: 0_u64,
        v121: 0_i8,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i8,
        v132: 0_u32,
        v134: 0_i16,
        v135: 0_i8,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_u64,
        v14: 0_i8,
        v140: 0_u64,
        v141: 0_u64,
        v142: 0_u64,
        v143: 0_u64,
        v144: 0_u64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i128,
        v148: 0_u64,
        v149: 0_u64,
        v15: 0_u64,
        v150: 0_i64,
        v151: 0_i128,
        v152: 0_i64,
        v153: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i64,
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
        v169: 0_i128,
        v17: 0_i64,
        v170: 0_i64,
        v172: 0_i64,
        v174: 0_i64,
        v176: 0_i64,
        v178: 0_i64,
        v18: 0_u64,
        v180: 0_i64,
        v19: 0_i64,
        v20: 0_u64,
        v21: 0_i64,
        v22: 0_i32,
        v23: 0_u64,
        v24: 0_i8,
        v25: 0.0_f64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_u64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_u64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_u64,
        v36: 0_i64,
        v37: 0.0_f64,
        v38: 0_i64,
        v39: 0_u64,
        v4: 0_i64,
        v40: 0_u64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i32,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i8,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_u64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_u64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_u64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_u64,
        v67: 0_u64,
        v68: 0_i8,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_u64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_u64,
        v8: 0_i128,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_u64,
        v83: 0_i32,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_u64,
        v87: 0_i8,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i128,
        v90: 0_i32,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_u64,
        v96: 0_u64,
        v97: 0_i64,
        v98: 0_u32,
        v99: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_b69900_part0(&mut l, _pc),
            1 => sub_b69900_part1(&mut l, _pc),
            2 => sub_b69900_part2(&mut l, _pc),
            3 => sub_b69900_part3(&mut l, _pc),
            4 => sub_b69900_part4(&mut l, _pc),
            5 => sub_b69900_part5(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

static HITCH_ENABLED_CACHE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

#[cfg(not(target_arch = "wasm32"))]
extern "C" {
    fn malloc(size: usize) -> *mut core::ffi::c_void;
    fn free(ptr: *mut core::ffi::c_void);
}

#[inline]
unsafe fn hitch_c_malloc(size: usize) -> *mut u8 {
    #[cfg(not(target_arch = "wasm32"))]
    {
        malloc(size) as *mut u8
    }
    #[cfg(target_arch = "wasm32")]
    {
        if size == 0 {
            return core::ptr::null_mut();
        }
        let layout = std::alloc::Layout::from_size_align_unchecked(size, 1);
        std::alloc::alloc(layout)
    }
}

#[inline]
unsafe fn hitch_c_free(ptr: *mut u8) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        free(ptr as *mut core::ffi::c_void);
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = ptr;
    }
}

#[inline]
unsafe fn hitch_strcpy(dst: *mut u8, src: &str) {
    let bytes = src.as_bytes();
    core::ptr::copy_nonoverlapping(bytes.as_ptr(), dst, bytes.len());
    *dst.add(bytes.len()) = 0;
}

#[inline]
unsafe fn sse_loadl_epi64(ptr: *const u8) -> [u8; 16] {
    let mut out = [0u8; 16];
    core::ptr::copy_nonoverlapping(ptr, out.as_mut_ptr(), 8);
    out
}

#[inline]
fn sse_unpacklo_epi8(a: [u8; 16], b: [u8; 16]) -> [u8; 16] {
    let mut out = [0u8; 16];
    for i in 0..8 {
        out[2 * i] = a[i];
        out[2 * i + 1] = b[i];
    }
    out
}

#[inline]
fn sse_cmpeq_epi8(a: [u8; 16], b: [u8; 16]) -> [u8; 16] {
    let mut out = [0u8; 16];
    for i in 0..16 {
        out[i] = if a[i] == b[i] { 0xFF } else { 0x00 };
    }
    out
}

#[inline]
fn sse_load_si128(v: &[u8; 16]) -> [u8; 16] {
    *v
}

#[inline]
fn sse_andnot_si128(a: [u8; 16], b: [u8; 16]) -> [u8; 16] {
    let mut out = [0u8; 16];
    for i in 0..16 {
        out[i] = (!a[i]) & b[i];
    }
    out
}

#[inline]
fn sse_or_si128(a: [u8; 16], b: [u8; 16]) -> [u8; 16] {
    let mut out = [0u8; 16];
    for i in 0..16 {
        out[i] = a[i] | b[i];
    }
    out
}

#[inline]
fn sse_packs_epi16(a: [u8; 16], b: [u8; 16]) -> [u8; 16] {
    let mut out = [0u8; 16];
    for i in 0..8 {
        let va = i16::from_le_bytes([a[2 * i], a[2 * i + 1]]);
        let vb = i16::from_le_bytes([b[2 * i], b[2 * i + 1]]);
        out[i] = va.clamp(i8::MIN as i16, i8::MAX as i16) as i8 as u8;
        out[8 + i] = vb.clamp(i8::MIN as i16, i8::MAX as i16) as i8 as u8;
    }
    out
}

#[inline]
fn sse_movemask_epi8(a: [u8; 16]) -> u32 {
    let mut mask = 0u32;
    for i in 0..16 {
        if (a[i] & 0x80) != 0 {
            mask |= 1u32 << i;
        }
    }
    mask
}

unsafe fn env_var_os_182f320(out: *mut [i64; 3], key_cstr: *const u8) {
    let mut len = 0usize;
    while *key_cstr.add(len) != 0 {
        len += 1;
    }
    let key = match core::str::from_utf8(core::slice::from_raw_parts(key_cstr, len)) {
        Ok(s) => s,
        Err(_) => {
            *out = [-2, 0, 0];
            return;
        }
    };
    match std::env::var_os(key) {
        None => {
            *out = [-1, 0, 0];
        }
        Some(val) => match val.into_string() {
            Err(_) => {
                *out = [-2, 0, 0];
            }
            Ok(s) => {
                let bytes = s.as_bytes();
                if bytes.is_empty() {
                    *out = [0, 1, 0];
                } else {
                    let p = hitch_c_malloc(bytes.len());
                    if p.is_null() {
                        *out = [-2, 0, 0];
                        return;
                    }
                    core::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len());
                    *out = [bytes.len() as i64, p as i64, bytes.len() as i64];
                }
            }
        },
    }
}

// Expected NUL-mask for "R_HITCH\0": 7 non-NUL bytes (14 bytes of 0xFF) followed by 1 NUL byte (2 bytes of 0x00).
const XMMWORD_1FA43E0: [u8; 16] = [
    0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
    0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00, 0x00,
];

// evidence=ida-playable | addr=0xb6ad00 | size=240B | source=crates/kr-platform/src/hitch.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_b6ad00() -> i8 {
    use self::env_var_os_182f320 as sub_182f320;
    use self::hitch_c_free as free;
    use self::hitch_strcpy as strcpy;
    use self::sse_andnot_si128 as _mm_andnot_si128;
    use self::sse_cmpeq_epi8 as _mm_cmpeq_epi8;
    use self::sse_load_si128 as _mm_load_si128;
    use self::sse_loadl_epi64 as _mm_loadl_epi64;
    use self::sse_movemask_epi8 as _mm_movemask_epi8;
    use self::sse_or_si128 as _mm_or_si128;
    use self::sse_packs_epi16 as _mm_packs_epi16;
    use self::sse_unpacklo_epi8 as _mm_unpacklo_epi8;
    use std::sync::atomic::Ordering;

    let cached = HITCH_ENABLED_CACHE.load(Ordering::Relaxed);
    if cached == 1 {
        return 0;
    }
    if cached == 2 {
        return 1;
    }

    unsafe {
        let mut v10 = [0u8; 392];
        let mut env_res = [0i64; 3]; // [v7 (cap/tag), ptr, v9 (len)]
        strcpy(v10.as_mut_ptr(), "KR_HITCH");
        let v1 = _mm_loadl_epi64(v10.as_ptr().add(1));
        let v2 = _mm_cmpeq_epi8([0u8; 16], _mm_unpacklo_epi8(v1, v1));
        let si128 = _mm_load_si128(&XMMWORD_1FA43E0);
        let v4 = _mm_or_si128(_mm_andnot_si128(v2, si128), _mm_andnot_si128(si128, v2));
        let v5: *mut u8;
        let mut goto_err = false;
        if (_mm_movemask_epi8(_mm_packs_epi16(v4, v4)) as u8) != 0xFF {
            v5 = core::ptr::null_mut();
            goto_err = true;
        } else {
            sub_182f320(&mut env_res, v10.as_ptr());
            v5 = env_res[1] as *mut u8;
            if env_res[0] == -2 {
                goto_err = true;
            }
        }

        if goto_err {
            let tag = (v5 as usize as u8) & 3;
            if tag.wrapping_sub(2) >= 2 && tag != 0 && !v5.is_null() {
                let drop_fn: unsafe extern "C" fn(*mut u8) =
                    core::mem::transmute((v5.add(23) as *const usize).read_unaligned());
                drop_fn(v5.sub(1));
            }
            HITCH_ENABLED_CACHE.store(1, Ordering::Relaxed);
            return 0;
        }

        let v7 = env_res[0];
        if v7 != -1 {
            let v6 = env_res[2];
            if v7 != 0 {
                free(env_res[1] as *mut u8);
            }
            if v6 != 0 {
                HITCH_ENABLED_CACHE.store(2, Ordering::Relaxed);
                return 1;
            }
        }
        HITCH_ENABLED_CACHE.store(1, Ordering::Relaxed);
        0
    }
}

#[cfg(test)]
mod lifted_hitch_tests {
    use super::{
        sub_b6ad00, sub_b6adf0, DWORD_3283DA8, DWORD_3283EF8, HITCH_ENABLED_CACHE, HITCH_MAIN_TID,
        QWORD_3283EE8,
    };
    use std::sync::atomic::Ordering;

    #[test]
    fn test_b6ad00_respects_cache_and_env() {
        HITCH_ENABLED_CACHE.store(1, Ordering::Relaxed);
        assert_eq!(sub_b6ad00(), 0);
        HITCH_ENABLED_CACHE.store(2, Ordering::Relaxed);
        assert_eq!(sub_b6ad00(), 1);

        HITCH_ENABLED_CACHE.store(0, Ordering::Relaxed);
        let prev = std::env::var_os("KR_HITCH");
        std::env::remove_var("KR_HITCH");
        assert_eq!(sub_b6ad00(), 0);
        assert_eq!(HITCH_ENABLED_CACHE.load(Ordering::Relaxed), 1);

        HITCH_ENABLED_CACHE.store(0, Ordering::Relaxed);
        std::env::set_var("KR_HITCH", "1");
        assert_eq!(sub_b6ad00(), 1);
        assert_eq!(HITCH_ENABLED_CACHE.load(Ordering::Relaxed), 2);

        match prev {
            Some(v) => std::env::set_var("KR_HITCH", v),
            None => std::env::remove_var("KR_HITCH"),
        }
        HITCH_ENABLED_CACHE.store(0, Ordering::Relaxed);
    }

    #[test]
    fn test_b6adf0_records_main_tid_and_probes_cputime() {
        // Disabled fast path.
        HITCH_ENABLED_CACHE.store(1, Ordering::Relaxed);
        sub_b6adf0();

        // Enabled path: initializes TLS thread Arc, main tid OnceLock, and calls clock_gettime(3).
        HITCH_ENABLED_CACHE.store(2, Ordering::Relaxed);
        DWORD_3283DA8.store(1, Ordering::Release);
        DWORD_3283EF8.store(1, Ordering::Release);
        QWORD_3283EE8.store(1, Ordering::Release);
        sub_b6adf0();
        assert_eq!(DWORD_3283DA8.load(Ordering::Acquire), 0);
        assert_eq!(DWORD_3283EF8.load(Ordering::Acquire), 0);
        assert!(HITCH_MAIN_TID.load(Ordering::Acquire) > 0);
        // Second call hits the fast TLS refcount increment/decrement path.
        sub_b6adf0();
        HITCH_ENABLED_CACHE.store(0, Ordering::Relaxed);
    }
}
