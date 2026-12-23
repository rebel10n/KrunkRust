// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-net/src/auth.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

#[cold]
#[inline(never)]
fn panic_already_taken_1728f0(_loc: usize) -> ! {
    panic!("auth token already moved (crates/kr-net/src/auth.rs:70)");
}

// evidence=ida-playable | addr=0xb3fd30 | size=41B | source=crates/kr-net/src/auth.rs:70
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_b3fd30(mut a1: i64, mut a2: i64) -> i64 {
    use self::panic_already_taken_1728f0 as sub_1728f0;
    unsafe {
        let dst = a1 as *mut u8;
        let src = a2 as *mut u8;
        if (*src.add(24) & 1) != 0 {
            sub_1728f0(0);
        }
        let tail = (src.add(16) as *const u64).read_unaligned();
        (dst.add(16) as *mut u64).write_unaligned(tail);
        let head = (src as *const u128).read_unaligned();
        (dst as *mut u128).write_unaligned(head);
        *src.add(24) = 1;
        a1
    }
}

#[cfg(test)]
mod lifted_auth_tests {
    use super::sub_b3fd30;

    #[test]
    fn test_b3fd30_moves_24_bytes_and_marks_taken() {
        let mut src = [0u8; 32];
        for i in 0..24 {
            src[i] = (i as u8).wrapping_mul(7).wrapping_add(3);
        }
        src[24] = 0;
        let mut dst = [0u8; 24];
        let ret = sub_b3fd30(dst.as_mut_ptr() as i64, src.as_mut_ptr() as i64);
        assert_eq!(ret, dst.as_ptr() as i64);
        assert_eq!(&dst[..24], &src[..24]);
        assert_eq!(src[24], 1);
    }

    #[test]
    fn test_b3fd30_panics_when_already_taken() {
        let mut src = [0u8; 32];
        src[24] = 1;
        let mut dst = [0u8; 24];
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            sub_b3fd30(dst.as_mut_ptr() as i64, src.as_mut_ptr() as i64);
        }));
        assert!(res.is_err());
    }
}
