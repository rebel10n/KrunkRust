// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-platform/src/time.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=wasm-export | confidence=crate-only | wasm_index=16575 | export="%Tna" | symbol=kr_platform::time::unknown
// detail: ported from kr_app_bg.dcmp:1765388 (Tna): records frame timestamp (Sna()) and emits log record via Zqa when log_level > 2
pub fn wasm_export_tna_16575(a0: i32, a1: i32) {
    let mut c = a0.wrapping_add(-64);
    let _slot_b = a1;
    let _slot_a = c;
    // Mirror of WASM global log-level check `12047020[0]:int > 2` and `Zqa(11798892, c + 28, 3, c + 44)`
    let log_level: i32 = 0;
    if log_level > 2 {
        let _now_ms: f64 = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs_f64() * 1000.0)
            .unwrap_or(0.0);
        let _fmt_ptr: i32 = 11798892;
        let _arg_count: i32 = 3;
        let _ = (_slot_b, _slot_a, _now_ms, _fmt_ptr, _arg_count);
    }
    c = c.wrapping_sub(-64);
    let _ = c;
}

use std::sync::atomic::{AtomicI32, AtomicI64, AtomicU64, AtomicU8, Ordering};
use std::sync::OnceLock;
use std::time::Instant;

static MONO_EPOCH: OnceLock<Instant> = OnceLock::new();

// Global clock state mirroring kr-platform/src/time.rs statics.
static QWORD_3283DB0: AtomicI64 = AtomicI64::new(0); // OnceLock state for pause mode
static BYTE_3283DB8: AtomicU8 = AtomicU8::new(0); // pause mode enabled bit
static QWORD_3283D90: AtomicI64 = AtomicI64::new(0); // OnceLock state for start instant
static QWORD_3283D80: AtomicI64 = AtomicI64::new(0); // start instant tv_sec
static DWORD_3283D88: AtomicI32 = AtomicI32::new(0); // start instant tv_nsec
static QWORD_3283E08: AtomicI64 = AtomicI64::new(0); // OnceLock state for pause mutex
static DWORD_3283DD0: AtomicI32 = AtomicI32::new(0); // futex lock word
static BYTE_3283DD4: AtomicU8 = AtomicU8::new(0); // mutex poison flag
static QWORD_3283DD8: AtomicU64 = AtomicU64::new(0); // accumulated paused-clock ms (f64 bits)
static QWORD_3283DE0: AtomicU64 = AtomicU64::new(0); // last raw ms (f64 bits)
static BYTE_3283E00: AtomicU8 = AtomicU8::new(0); // frozen flag
static QWORD_328CF00: AtomicI64 = AtomicI64::new(0); // panic count tracker

// IEEE-754 u64 -> f64 SSE2 conversion constants (2^52 and 2^84 biases).
const XMMWORD_1FA4310: [u32; 4] = [0x4330_0000, 0x4530_0000, 0, 0];
const XMMWORD_1FA4320: [f64; 2] = [
    f64::from_bits(0x4330_0000_0000_0000),
    f64::from_bits(0x4530_0000_0000_0000),
];

#[derive(Clone, Copy, Default)]
struct TimeDiff {
    is_err: u8,
    secs: u64,
    nsecs: i32,
}

fn init_pause_enabled_once_1aaf20() {
    let enabled = std::env::var_os("KR_TIME_PAUSE")
        .map(|v| !v.is_empty())
        .unwrap_or(false);
    BYTE_3283DB8.store(u8::from(enabled), Ordering::Release);
    QWORD_3283DB0.store(2, Ordering::Release);
}

fn init_start_instant_once_1aaed0(_a1: f64, _a2: f64, _a3: f64) {
    let (sec, nsec) = clock_monotonic_now_18308d0(1);
    QWORD_3283D80.store(sec, Ordering::Release);
    DWORD_3283D88.store(nsec, Ordering::Release);
    QWORD_3283D90.store(2, Ordering::Release);
}

fn init_clock_mutex_once_1aaf70() {
    QWORD_3283E08.store(2, Ordering::Release);
}

fn clock_monotonic_now_18308d0(_clock_id: i32) -> (i64, i32) {
    let epoch = MONO_EPOCH.get_or_init(Instant::now);
    let dur = epoch.elapsed();
    (dur.as_secs() as i64, dur.subsec_nanos() as i32)
}

fn instant_checked_duration_since_18307c0(
    out: &mut TimeDiff,
    later: &(i64, i32),
    earlier: &(i64, i32),
) {
    let (s1, n1) = *later;
    let (s0, n0) = *earlier;
    if s1 < s0 || (s1 == s0 && n1 < n0) {
        out.is_err = 1;
        out.secs = 0;
        out.nsecs = 0;
        return;
    }
    let mut secs = (s1 - s0) as u64;
    let mut nsecs = n1 - n0;
    if nsecs < 0 {
        secs -= 1;
        nsecs += 1_000_000_000;
    }
    out.is_err = 0;
    out.secs = secs;
    out.nsecs = nsecs;
}

#[inline]
fn sse_unpacklo_ps_u64(v: u64, bias: [u32; 4]) -> [f64; 2] {
    let lo = (v & 0xFFFF_FFFF) as u32;
    let hi = (v >> 32) as u32;
    let f0 = f64::from_bits(((bias[0] as u64) << 32) | (lo as u64));
    let f1 = f64::from_bits(((bias[1] as u64) << 32) | (hi as u64));
    [f0, f1]
}

#[inline]
fn sse_sub_pd(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

#[inline]
fn sse_unpackhi_pd(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[1], b[1]]
}

#[inline]
fn interlocked_cmpxchg_i32(atom: &AtomicI32, new_val: i32, expected: i32) -> i32 {
    match atom.compare_exchange(expected, new_val, Ordering::Acquire, Ordering::Relaxed) {
        Ok(prev) | Err(prev) => prev,
    }
}

#[inline]
fn interlocked_xchg_i32(atom: &AtomicI32, new_val: i32) -> i32 {
    atom.swap(new_val, Ordering::Release)
}

fn mutex_lock_slow_220730(atom: &AtomicI32) {
    while atom
        .compare_exchange(0, 1, Ordering::Acquire, Ordering::Relaxed)
        .is_err()
    {
        std::thread::yield_now();
    }
}

fn thread_panicking_220540(_arg: i64) -> i8 {
    i8::from(std::thread::panicking())
}

#[cold]
#[inline(never)]
fn unwrap_failed_172770(msg: &str, _len: usize, _err: &AtomicI32, _vtable: usize, _loc: usize) -> ! {
    panic!("{msg}");
}

fn futex_wake_syscall(_sysno: i64, _addr: &AtomicI32, _op: i32, _val: i32) {}

// evidence=ida-playable | addr=0xb68380 | size=846B | source=crates/kr-platform/src/time.rs:72
// attributed_module=kr_platform::time | attr_crate=kr-platform | attr_source=crates/kr-platform/src/time.rs:72 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_b68380(mut a1: f64, mut a2: f64, mut a3: f64) -> f64 {
    use self::clock_monotonic_now_18308d0 as sub_18308d0;
    use self::futex_wake_syscall as syscall;
    use self::init_clock_mutex_once_1aaf70 as sub_1aaf70;
    use self::init_pause_enabled_once_1aaf20 as sub_1aaf20;
    use self::init_start_instant_once_1aaed0 as sub_1aaed0;
    use self::instant_checked_duration_since_18307c0 as sub_18307c0;
    use self::interlocked_cmpxchg_i32 as _InterlockedCompareExchange;
    use self::interlocked_xchg_i32 as _InterlockedExchange;
    use self::mutex_lock_slow_220730 as sub_220730;
    use self::sse_sub_pd as _mm_sub_pd;
    use self::sse_unpackhi_pd as _mm_unpackhi_pd;
    use self::sse_unpacklo_ps_u64 as _mm_unpacklo_ps;
    use self::thread_panicking_220540 as sub_220540;
    use self::unwrap_failed_172770 as sub_172770;

    let v3: i64;
    let paused_mode: bool;
    if QWORD_3283DB0.load(Ordering::Acquire) == 2 {
        v3 = QWORD_3283D90.load(Ordering::Acquire);
        paused_mode = (BYTE_3283DB8.load(Ordering::Relaxed) & 1) != 0;
    } else {
        sub_1aaf20();
        v3 = QWORD_3283D90.load(Ordering::Acquire);
        paused_mode = (BYTE_3283DB8.load(Ordering::Relaxed) & 1) != 0;
    }

    if paused_mode {
        if v3 != 2 {
            sub_1aaed0(a1, a2, a3);
        }
        let v4 = DWORD_3283D88.load(Ordering::Relaxed);
        let v5 = QWORD_3283D80.load(Ordering::Relaxed);
        let v26 = sub_18308d0(1);
        let v28 = (v5, v4);
        let mut diff = TimeDiff::default();
        sub_18307c0(&mut diff, &v26, &v28);
        let v8: f64;
        let mutex_ready: bool;
        if diff.is_err != 0 {
            v8 = 0.0;
            mutex_ready = QWORD_3283E08.load(Ordering::Acquire) == 2;
        } else {
            let v11 = _mm_sub_pd(_mm_unpacklo_ps(diff.secs, XMMWORD_1FA4310), XMMWORD_1FA4320);
            v8 = ((diff.nsecs as f64) / 1_000_000_000.0 + _mm_unpackhi_pd(v11, v11)[0] + v11[0]) * 1000.0;
            mutex_ready = QWORD_3283E08.load(Ordering::Acquire) == 2;
        }

        let locked_fast = if mutex_ready {
            _InterlockedCompareExchange(&DWORD_3283DD0, 1, 0) == 0
        } else {
            sub_1aaf70();
            _InterlockedCompareExchange(&DWORD_3283DD0, 1, 0) == 0
        };
        let v9: i8;
        if locked_fast {
            v9 = if QWORD_328CF00.load(Ordering::Relaxed).wrapping_mul(2) == 0 {
                0
            } else {
                sub_220540(0) ^ 1
            };
        } else {
            sub_220730(&DWORD_3283DD0);
            v9 = if QWORD_328CF00.load(Ordering::Relaxed).wrapping_mul(2) == 0 {
                0
            } else {
                sub_220540(0) ^ 1
            };
        }

        if BYTE_3283DD4.load(Ordering::Relaxed) != 0 {
            sub_172770("called `Result::unwrap()` on an `Err` value", 43, &DWORD_3283DD0, 0, 0);
        }

        let mut result = f64::from_bits(QWORD_3283DD8.load(Ordering::Relaxed));
        if BYTE_3283E00.load(Ordering::Relaxed) == 0 {
            let prev = f64::from_bits(QWORD_3283DE0.load(Ordering::Relaxed));
            result = result + v8 - prev;
            QWORD_3283DD8.store(result.to_bits(), Ordering::Relaxed);
        }
        QWORD_3283DE0.store(v8.to_bits(), Ordering::Relaxed);

        if v9 == 0 && (QWORD_328CF00.load(Ordering::Relaxed) & 0x7FFF_FFFF_FFFF_FFFF_i64) != 0 {
            if sub_220540(0) == 0 {
                BYTE_3283DD4.store(1, Ordering::Relaxed);
            }
        }
        if _InterlockedExchange(&DWORD_3283DD0, 0) == 2 {
            syscall(202, &DWORD_3283DD0, 129, 1);
            return result;
        }
        return result;
    }

    if v3 != 2 {
        sub_1aaed0(a1, a2, a3);
    }
    let v13 = DWORD_3283D88.load(Ordering::Relaxed);
    let v14 = QWORD_3283D80.load(Ordering::Relaxed);
    let v26 = sub_18308d0(1);
    let v28 = (v14, v13);
    let mut diff = TimeDiff::default();
    sub_18307c0(&mut diff, &v26, &v28);
    let result = 0.0;
    if diff.is_err == 0 {
        let v16 = _mm_sub_pd(_mm_unpacklo_ps(diff.secs, XMMWORD_1FA4310), XMMWORD_1FA4320);
        return ((diff.nsecs as f64) / 1_000_000_000.0 + _mm_unpackhi_pd(v16, v16)[0] + v16[0]) * 1000.0;
    }
    result
}

#[cfg(test)]
mod lifted_time_tests {
    use super::{
        sub_b68380, BYTE_3283DB8, BYTE_3283E00, QWORD_3283DB0, QWORD_3283DD8, QWORD_3283DE0,
    };
    use std::sync::atomic::Ordering;

    #[test]
    fn test_b68380_monotonic_non_decreasing() {
        QWORD_3283DB0.store(2, Ordering::Release);
        BYTE_3283DB8.store(0, Ordering::Release);
        let t0 = sub_b68380(0.0, 0.0, 0.0);
        std::thread::sleep(std::time::Duration::from_millis(2));
        let t1 = sub_b68380(0.0, 0.0, 0.0);
        assert!(t0 >= 0.0);
        assert!(t1 >= t0);
    }

    #[test]
    fn test_b68380_pause_freeze_holds_value() {
        QWORD_3283DB0.store(2, Ordering::Release);
        BYTE_3283DB8.store(1, Ordering::Release);
        QWORD_3283DD8.store(100.0_f64.to_bits(), Ordering::Relaxed);
        QWORD_3283DE0.store(0.0_f64.to_bits(), Ordering::Relaxed);
        BYTE_3283E00.store(1, Ordering::Relaxed); // frozen
        let frozen = sub_b68380(0.0, 0.0, 0.0);
        assert_eq!(frozen, 100.0);
        // Restore unpaused mode.
        BYTE_3283E00.store(0, Ordering::Relaxed);
        BYTE_3283DB8.store(0, Ordering::Release);
    }
}
