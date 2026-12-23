// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Synthesized module root: crates/kr-services/src/lib.rs (not emitted directly in binary .rodata/.rdata)

pub mod account;
pub mod ads;
pub mod analytics;
pub mod battlepass;
pub mod boot;
pub mod chatbot;
pub mod discord;
pub mod entrypoints;
pub mod flow;
pub mod ftue;
pub mod ingame;
pub mod items;
pub mod loadout;
pub mod missions;
pub mod native_auth;
pub mod notices;
pub mod notifications;
pub mod progression;
pub mod referral;
pub mod rewards;
pub mod rt;
pub mod seasonal;
pub mod shop;
pub mod social;
pub mod spin_wheels;
pub mod store_labels;
pub mod tournament;

#[inline]
pub(crate) unsafe fn alloc_raw_aligned(align: i64, size: i64) -> i64 {
    if size <= 0 {
        return align;
    }
    let align_usize = if align <= 0 { 1 } else { align as usize };
    let layout = std::alloc::Layout::from_size_align(size as usize, align_usize)
        .expect("invalid allocation layout");
    let ptr = std::alloc::alloc(layout);
    if ptr.is_null() {
        std::alloc::handle_alloc_error(layout);
    }
    ptr as i64
}

#[inline]
pub(crate) unsafe fn dealloc_bytes_raw(cap: i64, ptr: i64) -> i64 {
    if cap > 0 && ptr != 0 {
        let layout = std::alloc::Layout::from_size_align_unchecked(cap as usize, 1);
        std::alloc::dealloc(ptr as *mut u8, layout);
    }
    0
}

#[inline]
pub(crate) unsafe fn interlocked_increment_i64(ptr: i64) -> i64 {
    use std::sync::atomic::{AtomicI64, Ordering};
    (*(ptr as *const AtomicI64))
        .fetch_add(1, Ordering::Relaxed)
        .wrapping_add(1)
}

#[inline(never)]
pub(crate) fn bug_trap() -> ! {
    panic!("Arc reference count overflow")
}
