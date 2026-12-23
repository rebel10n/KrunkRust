// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-render/src/particles.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=native-exact | addr=0x7c9d10 | size=136687B | source=crates/kr-render/src/particles.rs:264 | panic_locs=20
// attributed_module=kr_render::primitives | attr_crate=kr-render | attr_source=crates/kr-render/src/primitives.rs:262 | confidence=low (uncertain)
pub fn sub_7c9d10() {
    todo!()
}

// evidence=native-exact | addr=0xc64a40 | size=1532B | source=crates/kr-render/src/particles.rs:633 | panic_locs=1
// attributed_module=kr_render::particles | attr_crate=kr-render | attr_source=crates/kr-render/src/particles.rs:633 | confidence=high
pub fn sub_c64a40() {
    todo!()
}

// evidence=native-exact | addr=0xc65660 | size=2988B | source=crates/kr-render/src/particles.rs:659 | panic_locs=1
pub fn sub_c65660() {
    todo!()
}

// evidence=native-exact | addr=0xc66210 | size=25422B | source=crates/kr-render/src/particles.rs:1067 | panic_locs=17
// attributed_module=kr_render::particles | attr_crate=kr-render | attr_source=crates/kr-render/src/particles.rs:851 | confidence=high
pub fn sub_c66210() {
    todo!()
}

std::thread_local! {
    static PARTICLE_RNG_STATE: core::cell::Cell<u64> = const { core::cell::Cell::new(0x9E37_79B9_7F4A_7C15) };
}

#[inline]
fn next_particle_rand() -> u64 {
    PARTICLE_RNG_STATE.with(|cell| {
        let mut x = cell.get();
        if x == 0 {
            x = 0x9E37_79B9_7F4A_7C15;
        }
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        cell.set(x);
        x
    })
}

#[inline]
unsafe fn grow_particle_vec(hdr: *mut u64) {
    let cap = hdr.read_unaligned() as usize;
    let ptr = hdr.add(1).read_unaligned() as *mut u8;
    let len = hdr.add(2).read_unaligned() as usize;
    let elem_size = 36usize;
    let new_cap = if cap == 0 { 4 } else { cap * 2 };
    let new_layout = std::alloc::Layout::from_size_align(new_cap * elem_size, 4).unwrap();
    let new_ptr = if cap == 0 {
        std::alloc::alloc(new_layout)
    } else {
        let old_layout = std::alloc::Layout::from_size_align(cap * elem_size, 4).unwrap();
        std::alloc::realloc(ptr, old_layout, new_layout.size())
    };
    if new_ptr.is_null() {
        std::alloc::handle_alloc_error(new_layout);
    }
    hdr.write_unaligned(new_cap as u64);
    hdr.add(1).write_unaligned(new_ptr as u64);
    hdr.add(2).write_unaligned(len as u64);
}

// evidence=native-exact | addr=0xc63590 | size=684B | source=crates/kr-render/src/particles.rs:1181 | panic_locs=1
// attributed_module=kr_render::particles | attr_crate=kr-render | attr_source=crates/kr-render/src/particles.rs:1181 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_c63590(a1: *mut u8, a2: *const f32, a3: f32) -> *mut u8 {
    let t = a3.powf(2.5);
    let size = (a1.add(60) as *const f32).read_unaligned() * t
        + (a1.add(56) as *const f32).read_unaligned();
    let speed = (1.0 - t) * (a1.add(68) as *const f32).read_unaligned()
        + (a1.add(64) as *const f32).read_unaligned();

    const SCALE: f32 = 5.9604645e-8;
    let r0 = next_particle_rand();
    let dx = ((r0 >> 40) as f32) * SCALE - 0.5;
    let r1 = next_particle_rand();
    let dy = ((r1 >> 40) as f32) * SCALE - 0.5;
    let r2 = next_particle_rand();
    let dz = ((r2 >> 40) as f32) * SCALE - 0.5;

    let len = (dz * dz + (dy * dy + dx * dx)).sqrt();
    let inv = 1.0 / len;
    let (nx, ny, nz) = if inv.is_finite() && inv != 0.0 {
        (dx * inv, dy * inv, dz * inv)
    } else {
        (0.0, 0.0, 0.0)
    };

    let ring_cap = (a1.add(48) as *const u64).read_unaligned();
    if ring_cap == 0 {
        panic!("attempt to calculate the remainder with a divisor of zero");
    }
    let mut cursor = (a1.add(40) as *const u64).read_unaligned();
    let slot = cursor % ring_cap;
    let life = t * 3.0 + 2.2;
    let vx = nx * speed;
    let vy = ny * speed;
    let vz = nz * speed;

    let mut len_vec = (a1.add(16) as *const u64).read_unaligned();
    let dst_idx = if slot >= len_vec {
        if len_vec == (a1 as *const u64).read_unaligned() {
            grow_particle_vec(a1 as *mut u64);
            cursor = (a1.add(40) as *const u64).read_unaligned();
        }
        (a1.add(16) as *mut u64).write_unaligned(len_vec + 1);
        len_vec
    } else {
        slot
    };

    let base = (a1.add(8) as *const u64).read_unaligned() as *mut u8;
    let elem = base.add((dst_idx as usize) * 36);
    (elem as *mut f32).write_unaligned(0.0);
    (elem.add(4) as *mut f32).write_unaligned(life);
    (elem.add(8) as *mut f32).write_unaligned(size);
    (elem.add(12) as *mut u64).write_unaligned((a2 as *const u64).read_unaligned());
    (elem.add(20) as *mut u32).write_unaligned((a2.add(2) as *const u32).read_unaligned());
    (elem.add(24) as *mut f32).write_unaligned(vx);
    (elem.add(28) as *mut f32).write_unaligned(vy);
    (elem.add(32) as *mut f32).write_unaligned(vz);
    (a1.add(40) as *mut u64).write_unaligned(cursor + 1);
    base
}

#[cfg(test)]
mod particles_lift_tests {
    use super::*;

    #[test]
    fn particle_emit_writes_and_wraps_ring_slot() {
        let mut storage = [0u64; 18]; // 144 bytes = 4 * 36 bytes
        let mut emitter = [0u64; 10]; // 80 bytes
        emitter[0] = 4; // cap
        emitter[1] = storage.as_mut_ptr() as u64; // ptr
        emitter[2] = 0; // len
        emitter[5] = 0; // cursor
        emitter[6] = 2; // ring_cap
        unsafe {
            let eb = emitter.as_mut_ptr() as *mut u8;
            (eb.add(56) as *mut f32).write_unaligned(1.0); // base size
            (eb.add(60) as *mut f32).write_unaligned(4.0); // size delta
            (eb.add(64) as *mut f32).write_unaligned(2.0); // base speed
            (eb.add(68) as *mut f32).write_unaligned(8.0); // speed delta

            let pos: [f32; 3] = [10.0, 20.0, 30.0];
            sub_c63590(eb, pos.as_ptr(), 1.0);
            assert_eq!(emitter[2], 1);
            assert_eq!(emitter[5], 1);
            let p0 = storage.as_ptr() as *const u8;
            assert!(((p0.add(4) as *const f32).read_unaligned() - 5.2).abs() < 1e-5);
            assert!(((p0.add(8) as *const f32).read_unaligned() - 5.0).abs() < 1e-5);
            assert_eq!((p0.add(12) as *const f32).read_unaligned(), 10.0);
            assert_eq!((p0.add(16) as *const f32).read_unaligned(), 20.0);
            assert_eq!((p0.add(20) as *const f32).read_unaligned(), 30.0);

            // Second and third emits: cursor 2 wraps to slot 0 without growing len past 2.
            sub_c63590(eb, pos.as_ptr(), 0.0);
            sub_c63590(eb, pos.as_ptr(), 0.0);
            assert_eq!(emitter[2], 2);
            assert_eq!(emitter[5], 3);
            assert!(((p0.add(4) as *const f32).read_unaligned() - 2.2).abs() < 1e-5);
            assert!(((p0.add(8) as *const f32).read_unaligned() - 1.0).abs() < 1e-5);
        }
    }
}
