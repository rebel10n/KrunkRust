// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-net/src/util.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

static UTIL_MONO_EPOCH: OnceLock<Instant> = OnceLock::new();

#[repr(C)]
struct TimerHandleStub {
    refcount: AtomicI64,
    _pad: [u8; 968],
}

#[cold]
#[inline(never)]
fn panic_resumed_1728f0(_loc: usize) -> ! {
    panic!("async fn resumed after completion (crates/kr-net/src/util.rs:14)");
}

#[cold]
#[inline(never)]
fn panic_msg_172730(msg: &str, _len: usize, _loc: usize, _a4: usize, _a5: i64, _a6: i64) -> ! {
    panic!("{msg}");
}

fn duration_from_secs_f64_2d20b0(secs: f64) -> (u64, i32) {
    let d = Duration::try_from_secs_f64(secs).unwrap_or(Duration::ZERO);
    (d.as_secs(), d.subsec_nanos() as i32)
}

fn clock_monotonic_18308d0(_clock_id: i32) -> (i64, i32) {
    let epoch = UTIL_MONO_EPOCH.get_or_init(Instant::now);
    let d = epoch.elapsed();
    (d.as_secs() as i64, d.subsec_nanos() as i32)
}

#[inline]
fn ofadd_i64(a: i64, b: i64) -> bool {
    a.overflowing_add(b).1
}

fn acquire_timer_handle_19c3080(_loc: usize) -> (i64, *mut u8) {
    let boxed = Box::new(TimerHandleStub {
        refcount: AtomicI64::new(1),
        _pad: [0u8; 968],
    });
    let ptr = Box::into_raw(boxed) as *mut u8;
    (0, ptr)
}

unsafe fn poll_sleep_entry_19d1480(sleep_ptr: *const u8) -> u8 {
    // Sleep deadline stored at a1+96 (sleep_ptr+88) and a1+104 (sleep_ptr+96).
    let deadline_sec = (sleep_ptr.add(88) as *const i64).read_unaligned();
    let deadline_nsec = (sleep_ptr.add(96) as *const u32).read_unaligned();
    let (now_sec, now_nsec) = clock_monotonic_18308d0(1);
    if now_sec > deadline_sec || (now_sec == deadline_sec && (now_nsec as u32) >= deadline_nsec) {
        0
    } else {
        1
    }
}

unsafe fn cancel_sleep_entry_19d3120(_sleep_ptr: *mut u8) {}

#[inline]
unsafe fn interlocked_dec64(ptr: *const AtomicI64) -> i64 {
    (*ptr).fetch_sub(1, Ordering::AcqRel) - 1
}

unsafe fn drop_timer_handle_a_19bfb10(ptr: *mut u8) {
    if !ptr.is_null() {
        let _ = Box::from_raw(ptr as *mut TimerHandleStub);
    }
}

unsafe fn drop_timer_handle_b_19bf9c0(ptr: *mut u8) {
    if !ptr.is_null() {
        let _ = Box::from_raw(ptr as *mut TimerHandleStub);
    }
}

// evidence=ida-playable | addr=0x626590 | size=424B | source=crates/kr-net/src/util.rs:14
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_626590(mut a1: i64) -> i8 {
    use self::acquire_timer_handle_19c3080 as sub_19c3080;
    use self::cancel_sleep_entry_19d3120 as sub_19d3120;
    use self::clock_monotonic_18308d0 as sub_18308d0;
    use self::drop_timer_handle_a_19bfb10 as sub_19bfb10;
    use self::drop_timer_handle_b_19bf9c0 as sub_19bf9c0;
    use self::duration_from_secs_f64_2d20b0 as sub_2d20b0;
    use self::interlocked_dec64 as _InterlockedDecrement64;
    use self::ofadd_i64 as __OFADD__;
    use self::panic_msg_172730 as sub_172730;
    use self::panic_resumed_1728f0 as sub_1728f0;
    use self::poll_sleep_entry_19d1480 as sub_19d1480;

    unsafe {
        let base = a1 as *mut u8;
        let state = *base.add(112);

        if state != 0 {
            if state != 3 {
                sub_1728f0(0);
            }
        } else {
            let ms = (base as *const f64).read_unaligned();
            if ms <= 0.0 {
                *base.add(112) = 1;
                return 0;
            }

            let (v2, mut v4) = sub_2d20b0(ms / 1000.0);
            let (v8, v5) = sub_18308d0(1);
            let mut v9 = v2 >= 0x3864_0901_u64;
            if v2 == 946_080_000 {
                v9 = v4 != 0;
            }
            let v10: i64 = if !v9 { v2 as i64 } else { 946_080_000 };
            let v11 = __OFADD__(v10, v8);
            let mut v12 = v10.wrapping_add(v8);
            if v11 ^ (v10 < 0) {
                sub_172730("overflow when adding duration to instant", 40, 0x2e1126f, 0, 0, 0);
            }

            if v9 {
                v4 = 0;
            }
            let mut v13 = (v5 as u32).wrapping_add(v4 as u32);
            if v13 >= 0x3B9A_CA00_u32 {
                let ov = __OFADD__(1, v12);
                v12 = v12.wrapping_add(1);
                if ov {
                    sub_172730("overflow when adding duration to instant", 40, 0x2e1126f, 0, 0, 0);
                }
                v13 -= 1_000_000_000;
            }

            let (v14, v15) = sub_19c3080(0);
            let v18 = if (v14 & 1) != 0 {
                v15.add(968) as *const i32
            } else {
                v15.add(720) as *const i32
            };
            if v18.read_unaligned() == -1 {
                sub_172730(
                    "A Tokio 1.x context was found, but timers are disabled. Call `enable_time` on the runtime builder to enable timers.",
                    115,
                    0,
                    v18 as usize,
                    0,
                    0,
                );
            }
            (base.add(8) as *mut i64).write_unaligned(v14);
            (base.add(16) as *mut usize).write_unaligned(v15 as usize);
            (base.add(24) as *mut u64).write_unaligned(0);
            (base.add(96) as *mut i64).write_unaligned(v12);
            (base.add(104) as *mut u32).write_unaligned(v13);
        }

        if sub_19d1480(base.add(8)) == 0 {
            sub_19d3120(base.add(8));
            if *base.add(8) != 0 {
                if _InterlockedDecrement64(
                    (base.add(16) as *const *const AtomicI64).read_unaligned(),
                ) == 0
                {
                    sub_19bfb10((base.add(16) as *const *mut u8).read_unaligned());
                }
            } else if _InterlockedDecrement64(
                (base.add(16) as *const *const AtomicI64).read_unaligned(),
            ) == 0
            {
                sub_19bf9c0((base.add(16) as *const *mut u8).read_unaligned());
            }
            if (base.add(24) as *const u64).read_unaligned() != 0 {
                let v21 = (base.add(64) as *const usize).read_unaligned();
                if v21 != 0 {
                    let drop_waker: unsafe extern "C" fn(usize) =
                        core::mem::transmute(((v21 as *const u8).add(24) as *const usize).read_unaligned());
                    let data = (base.add(72) as *const usize).read_unaligned();
                    drop_waker(data);
                }
            }
            *base.add(112) = 1;
            return 0;
        }

        *base.add(112) = 3;
        1
    }
}

#[cfg(test)]
mod lifted_util_tests {
    use super::sub_626590;

    #[test]
    fn test_626590_zero_or_negative_ms_ready_immediately() {
        let mut fut = [0u8; 128];
        fut[0..8].copy_from_slice(&0.0_f64.to_le_bytes());
        assert_eq!(sub_626590(fut.as_mut_ptr() as i64), 0);
        assert_eq!(fut[112], 1);

        // Polling again after completion must panic.
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            sub_626590(fut.as_mut_ptr() as i64);
        }));
        assert!(res.is_err());
    }

    #[test]
    fn test_626590_positive_ms_pends_then_completes() {
        let mut fut = [0u8; 128];
        fut[0..8].copy_from_slice(&5.0_f64.to_le_bytes());
        let first = sub_626590(fut.as_mut_ptr() as i64);
        if first == 1 {
            assert_eq!(fut[112], 3);
            std::thread::sleep(std::time::Duration::from_millis(10));
            assert_eq!(sub_626590(fut.as_mut_ptr() as i64), 0);
        }
        assert_eq!(fut[112], 1);
    }
}
