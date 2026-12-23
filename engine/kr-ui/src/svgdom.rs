// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-ui/src/svgdom.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-hexrays | addr=0x112dd20 | size=392B | source=crates/kr-ui/src/svgdom.rs:56
pub unsafe fn sub_112dd20(a1: *const u64, a2: *mut usize, _a3: f64, _a4: f64) -> bool {
    let bytes_ptr = *a1 as usize as *const u8;
    let bytes_len = *a1.add(1) as usize;
    let mut start = *a2;
    let mut pos = start;
    while start < bytes_len {
        let b = *bytes_ptr.add(start);
        if b > 0x2D {
            break;
        }
        let ws_or_comma = (0x1001_0000_3600_u64 >> b) & 1 != 0;
        if !ws_or_comma {
            let is_sign = (0x2800_0000_0000_u64 >> b) & 1 != 0;
            if !is_sign {
                break;
            }
            pos = start + 1;
            *a2 = pos;
            break;
        }
        start += 1;
        *a2 = start;
        pos = start;
        if start == bytes_len {
            return false;
        }
    }
    let mut seen_dot = false;
    while pos < bytes_len {
        let b = *bytes_ptr.add(pos);
        if b.wrapping_sub(b'0') <= 9 {
            pos += 1;
            *a2 = pos;
            continue;
        }
        if b == b'.' && !seen_dot {
            seen_dot = true;
            pos += 1;
            *a2 = pos;
            continue;
        }
        if (b | 0x20) == b'e' {
            pos += 1;
            *a2 = pos;
            if pos < bytes_len {
                let s = *bytes_ptr.add(pos);
                if s == b'-' || s == b'+' {
                    pos += 1;
                    *a2 = pos;
                }
            }
            while pos < bytes_len && (*bytes_ptr.add(pos)).wrapping_sub(b'0') <= 9 {
                pos += 1;
                *a2 = pos;
            }
        }
        break;
    }
    if pos == start {
        return false;
    }
    let str_ptr = *a1.add(2) as usize as *const u8;
    let str_len = *a1.add(3) as usize;
    let full = core::str::from_utf8(core::slice::from_raw_parts(str_ptr, str_len))
        .expect("invalid utf-8 in svg number slice");
    full[start..pos].parse::<f64>().is_ok()
}

#[cfg(test)]
mod svgdom_lifted_tests {
    use super::*;

    #[test]
    fn test_112dd20_scans_svg_numbers() {
        let text = " , -12.34e+2 56";
        let desc = [
            text.as_ptr() as usize as u64,
            text.len() as u64,
            text.as_ptr() as usize as u64,
            text.len() as u64,
        ];
        let mut cursor = 0_usize;
        unsafe {
            assert!(sub_112dd20(desc.as_ptr(), &mut cursor, 0.0, 0.0));
            assert_eq!(&text[..cursor], " , -12.34e+2");
            assert!(sub_112dd20(desc.as_ptr(), &mut cursor, 0.0, 0.0));
            assert_eq!(cursor, text.len());
            assert!(!sub_112dd20(desc.as_ptr(), &mut cursor, 0.0, 0.0));
        }
    }
}

// evidence=native-exact | addr=0x11263c0 | size=4698B | source=crates/kr-ui/src/svgdom.rs:317 | panic_locs=3
// attributed_module=kr_ui::svgdom | attr_crate=kr-ui | attr_source=crates/kr-ui/src/svgdom.rs:239 | confidence=high
pub fn sub_11263c0() {
    todo!()
}
