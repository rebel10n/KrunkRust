// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-hud/src/reticles.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

extern "C" {
    fn malloc(size: usize) -> *mut u8;
    fn realloc(ptr: *mut u8, size: usize) -> *mut u8;
    fn free(ptr: *mut u8);
}

#[inline(never)]
fn panic_reticles_alloc(align: usize, size: usize) -> ! {
    panic!("reticles allocation failed: align={align} size={size}");
}

#[inline(never)]
fn panic_reticles_utf8(len: usize, start: usize, end: usize) -> ! {
    panic!("invalid UTF-8 slice in reticles parser: len={len} start={start} end={end}");
}

#[inline]
unsafe fn heap_free_reticles(ptr: *mut u8) {
    if !ptr.is_null() {
        free(ptr);
    }
}

#[inline]
unsafe fn copy_reticles_bytes(dst: *mut u8, src: *const u8, len: usize) {
    core::ptr::copy_nonoverlapping(src, dst, len);
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RawStrReticle {
    cap: usize,
    ptr: *mut u8,
    len: usize,
}

impl RawStrReticle {
    #[inline]
    fn empty() -> Self {
        Self {
            cap: 0,
            ptr: 1usize as *mut u8,
            len: 0,
        }
    }

    unsafe fn push_char(&mut self, ch: char) {
        let mut enc = [0u8; 4];
        let s = ch.encode_utf8(&mut enc);
        let bytes = s.as_bytes();
        let need = self.len + bytes.len();
        if need > self.cap {
            let new_cap = need.max(self.cap.saturating_mul(2)).max(8);
            let new_ptr = if self.cap == 0 {
                malloc(new_cap)
            } else {
                realloc(self.ptr, new_cap)
            };
            if new_ptr.is_null() {
                panic_reticles_alloc(1, new_cap);
            }
            self.ptr = new_ptr;
            self.cap = new_cap;
        }
        copy_reticles_bytes(self.ptr.add(self.len), bytes.as_ptr(), bytes.len());
        self.len = need;
    }

    unsafe fn clone_raw(&self) -> Self {
        if self.len == 0 {
            return Self::empty();
        }
        let buf = malloc(self.len);
        if buf.is_null() {
            panic_reticles_alloc(1, self.len);
        }
        copy_reticles_bytes(buf, self.ptr, self.len);
        Self {
            cap: self.len,
            ptr: buf,
            len: self.len,
        }
    }

    unsafe fn drop_raw(&mut self) {
        if self.cap != 0 {
            heap_free_reticles(self.ptr);
            self.cap = 0;
            self.ptr = 1usize as *mut u8;
            self.len = 0;
        }
    }
}

#[repr(C)]
struct RawPairVec {
    cap: usize,
    ptr: *mut (RawStrReticle, RawStrReticle),
    len: usize,
}

impl RawPairVec {
    #[inline]
    fn empty() -> Self {
        Self {
            cap: 0,
            ptr: 8usize as *mut (RawStrReticle, RawStrReticle),
            len: 0,
        }
    }

    unsafe fn push(&mut self, pair: (RawStrReticle, RawStrReticle)) {
        if self.len == self.cap {
            let new_cap = if self.cap == 0 { 4 } else { self.cap * 2 };
            let bytes = new_cap * core::mem::size_of::<(RawStrReticle, RawStrReticle)>();
            let new_ptr = if self.cap == 0 {
                malloc(bytes)
            } else {
                realloc(self.ptr as *mut u8, bytes)
            } as *mut (RawStrReticle, RawStrReticle);
            if new_ptr.is_null() {
                panic_reticles_alloc(8, bytes);
            }
            self.ptr = new_ptr;
            self.cap = new_cap;
        }
        self.ptr.add(self.len).write(pair);
        self.len += 1;
    }
}

/// Trim ASCII whitespace matching `sub_a05910`.
fn trim_reticles_bytes(bytes: &[u8]) -> &[u8] {
    let mut start = 0;
    let mut end = bytes.len();
    while start < end && bytes[start].is_ascii_whitespace() {
        start += 1;
    }
    while end > start && bytes[end - 1].is_ascii_whitespace() {
        end -= 1;
    }
    &bytes[start..end]
}

/// Decode one UTF-8 scalar from `bytes[pos..]`, returning `(codepoint, next_pos)`.
fn decode_utf8_step(bytes: &[u8], pos: usize) -> (u32, usize) {
    let b0 = bytes[pos] as u32;
    if (b0 & 0x80) == 0 {
        return (b0, pos + 1);
    }
    let b1 = (bytes.get(pos + 1).copied().unwrap_or(0) & 0x3F) as u32;
    if b0 <= 0xDF {
        return (((b0 & 0x1F) << 6) | b1, pos + 2);
    }
    let b2 = (bytes.get(pos + 2).copied().unwrap_or(0) & 0x3F) as u32;
    if b0 < 0xF0 {
        return (((b0 & 0x0F) << 12) | (b1 << 6) | b2, pos + 3);
    }
    let b3 = (bytes.get(pos + 3).copied().unwrap_or(0) & 0x3F) as u32;
    (((b0 & 0x07) << 18) | (b1 << 12) | (b2 << 6) | b3, pos + 4)
}

/// Extract the next quoted JSON string (`"..."`) starting at `*cursor`, matching `sub_aee2d0`.
unsafe fn next_quoted_string_reticle(bytes: &[u8], cursor: &mut usize) -> Option<RawStrReticle> {
    let len = bytes.len();
    while *cursor < len && bytes[*cursor] != b'"' {
        *cursor += 1;
    }
    if *cursor >= len {
        return None;
    }
    *cursor += 1; // skip opening '"'
    let mut out = RawStrReticle::empty();
    let mut escaped = false;
    while *cursor < len {
        let b = bytes[*cursor];
        *cursor += 1;
        if escaped {
            let ch = match b {
                b'n' => '\n',
                b'r' => '\r',
                b't' => '\t',
                b'\\' => '\\',
                b'"' => '"',
                other => other as char,
            };
            out.push_char(ch);
            escaped = false;
        } else if b == b'\\' {
            escaped = true;
        } else if b == b'"' {
            return Some(out);
        } else {
            out.push_char(b as char);
        }
    }
    Some(out)
}

// evidence=native-exact | addr=0xaed750 | size=2938B | source=crates/kr-hud/src/reticles.rs:76 | panic_locs=1
// attributed_module=kr_hud::reticles | attr_crate=kr-hud | attr_source=crates/kr-hud/src/reticles.rs:76 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_aed750(a1: *mut u64, a2: *const u8, a3: usize) {
    let (owned_input, input_ptr, input_len) = if a2.is_null() || a3 == 0 {
        let buf = malloc(2);
        if buf.is_null() {
            panic_reticles_alloc(1, 2);
        }
        // "[]" = 0x5D5B (23899)
        *(buf as *mut u16) = 23899;
        (true, buf as *const u8, 2usize)
    } else {
        (false, a2, a3)
    };

    let mut out_pairs = RawPairVec::empty();
    let raw_bytes = core::slice::from_raw_parts(input_ptr, input_len);
    let trimmed = trim_reticles_bytes(raw_bytes);

    if trimmed.is_empty() || trimmed[0] != b'[' {
        *a1 = out_pairs.cap as u64;
        *a1.add(1) = out_pairs.ptr as u64;
        *a1.add(2) = out_pairs.len as u64;
        if owned_input {
            heap_free_reticles(input_ptr as *mut u8);
        }
        return;
    }

    let last = trimmed.len() - 1;
    if trimmed.len() == 1 || (trimmed[1] as i8) < -64 || (trimmed[last] as i8) <= -65 {
        if owned_input {
            heap_free_reticles(input_ptr as *mut u8);
        }
        panic_reticles_utf8(trimmed.len(), 1, last);
    }

    if trimmed.len() > 2 {
        let inner = &trimmed[1..last];
        let mut current = RawStrReticle::empty();
        let mut entries: Vec<RawStrReticle> = Vec::new();
        let mut depth: i32 = 0;
        let mut in_string = false;
        let mut escaped = false;
        let mut pos = 0usize;

        while pos < inner.len() {
            let (cp, next_pos) = decode_utf8_step(inner, pos);
            pos = next_pos;
            let ch = char::from_u32(cp).unwrap_or('\u{FFFD}');

            if in_string {
                current.push_char(ch);
                if escaped {
                    escaped = false;
                } else if cp == 34 {
                    in_string = false;
                } else if cp == 92 {
                    escaped = true;
                }
                continue;
            }

            match cp {
                34 => {
                    current.push_char('"');
                    in_string = true;
                }
                91 => {
                    depth += 1;
                    current.push_char('[');
                }
                93 => {
                    depth -= 1;
                    current.push_char(']');
                    if depth == 0 {
                        entries.push(current);
                        current = RawStrReticle::empty();
                        in_string = false;
                        depth = 0;
                    }
                }
                44 => {
                    if depth > 0 {
                        current.push_char(',');
                    }
                }
                _ => {
                    if depth > 0 {
                        current.push_char(ch);
                    }
                }
            }
        }
        current.drop_raw();

        for mut entry in entries {
            let entry_slice = if entry.len == 0 {
                &[][..]
            } else {
                core::slice::from_raw_parts(entry.ptr, entry.len)
            };
            let mut cursor = 0usize;
            let mut quoted: Vec<RawStrReticle> = Vec::new();
            while let Some(s) = next_quoted_string_reticle(entry_slice, &mut cursor) {
                quoted.push(s);
            }
            if quoted.len() > 1 {
                let first = quoted[0].clone_raw();
                let second = quoted[1].clone_raw();
                out_pairs.push((first, second));
            }
            for mut q in quoted {
                q.drop_raw();
            }
            entry.drop_raw();
        }
    }

    *a1 = out_pairs.cap as u64;
    *a1.add(1) = out_pairs.ptr as u64;
    *a1.add(2) = out_pairs.len as u64;
    if owned_input {
        heap_free_reticles(input_ptr as *mut u8);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aed750_parse_reticle_pairs() {
        let json = br#"  [["Dot", "https://example.com/dot.png"], ["Cross", "a\"b.png"]]  "#;
        let mut out = [0u64; 3];
        unsafe {
            sub_aed750(out.as_mut_ptr(), json.as_ptr(), json.len());
            let cap = out[0] as usize;
            let ptr = out[1] as *mut (RawStrReticle, RawStrReticle);
            let len = out[2] as usize;
            assert_eq!(len, 2);

            let p0 = &mut *ptr.add(0);
            assert_eq!(core::slice::from_raw_parts(p0.0.ptr, p0.0.len), b"Dot");
            assert_eq!(
                core::slice::from_raw_parts(p0.1.ptr, p0.1.len),
                b"https://example.com/dot.png"
            );
            let p1 = &mut *ptr.add(1);
            assert_eq!(core::slice::from_raw_parts(p1.0.ptr, p1.0.len), b"Cross");
            assert_eq!(core::slice::from_raw_parts(p1.1.ptr, p1.1.len), b"a\"b.png");

            p0.0.drop_raw();
            p0.1.drop_raw();
            p1.0.drop_raw();
            p1.1.drop_raw();
            if cap != 0 {
                free(ptr as *mut u8);
            }
        }
    }

    #[test]
    fn test_aed750_null_and_non_array() {
        let mut out = [0u64; 3];
        unsafe {
            sub_aed750(out.as_mut_ptr(), core::ptr::null(), 0);
            assert_eq!(out[2], 0);
            sub_aed750(out.as_mut_ptr(), b"invalid".as_ptr(), 7);
            assert_eq!(out[2], 0);
        }
    }
}
