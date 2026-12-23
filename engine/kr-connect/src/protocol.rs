//! MessagePack wire decoder/encoder and V8-compatible `Number::toString()`
//! ported 1:1 from `crates/kr-protocol/src/read.rs` and `js.rs` IDA bodies.

use std::fmt;

/// Cursor over a MessagePack byte slice matching the 32-byte reader state in IDA
/// (`a1[0] = ptr`, `a1[1] = len`, `a1[2] = pos`, `byte[24] = eof`).
#[derive(Debug, Clone)]
pub struct MsgPackReader<'a> {
    data: &'a [u8],
    pos: usize,
    eof: bool,
}

impl<'a> MsgPackReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            pos: 0,
            eof: false,
        }
    }

    pub fn pos(&self) -> usize {
        self.pos
    }

    pub fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.pos)
    }

    pub fn is_eof(&self) -> bool {
        self.eof
    }

    // IDA 0xb781b0
    // C: __int64 __fastcall sub_B781B0(__int64 a1, unsigned __int64 a2)
    // crates/kr-protocol/src/read.rs:79
    pub fn read_bytes(&mut self, n: usize) -> &'a [u8] {
        let len = self.data.len();
        if self.eof || len.saturating_sub(self.pos) < n {
            // C: *(_BYTE *)(a1 + 24) = 1; *(_QWORD *)(a1 + 16) = v2; return 1;
            self.eof = true;
            self.pos = len;
            return &[];
        }
        let start = self.pos;
        let end = start + n;
        self.pos = end;
        &self.data[start..end]
    }

    // IDA 0xb78210
    // C: __int16 __fastcall sub_B78210(__int64 *a1)
    // crates/kr-protocol/src/read.rs:79
    pub fn read_be_u16(&mut self) -> u16 {
        let len = self.data.len();
        if self.eof || len.saturating_sub(self.pos) <= 1 {
            // C: *((_BYTE *)a1 + 24) = 1; a1[2] = v1; return 0;
            self.eof = true;
            self.pos = len;
            return 0;
        }
        let start = self.pos;
        self.pos = start + 2;
        // C: return __ROL2__(*(_WORD *)(v5 + v2), 8);
        u16::from_be_bytes([self.data[start], self.data[start + 1]])
    }

    // IDA 0xb78270
    // C: __int64 __fastcall sub_B78270(__int64 *a1)
    // crates/kr-protocol/src/read.rs:79
    pub fn read_be_u32(&mut self) -> u32 {
        let len = self.data.len();
        if self.eof || len.saturating_sub(self.pos) <= 3 {
            // C: *((_BYTE *)a1 + 24) = 1; a1[2] = v1; return 0;
            self.eof = true;
            self.pos = len;
            return 0;
        }
        let start = self.pos;
        self.pos = start + 4;
        // C: return _byteswap_ulong(*(_DWORD *)(v5 + v2));
        u32::from_be_bytes([
            self.data[start],
            self.data[start + 1],
            self.data[start + 2],
            self.data[start + 3],
        ])
    }

    fn read_be_u64(&mut self) -> u64 {
        let bytes = self.read_bytes(8);
        if bytes.len() < 8 {
            return 0;
        }
        u64::from_be_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ])
    }
}

/// Low-level MessagePack token matching the discriminant tags (`0..=10`) written
/// to `*(_BYTE *)a1` by `sub_B77720` (`IDA 0xb77720`).
#[derive(Debug, Clone, PartialEq)]
pub enum MsgPackToken<'a> {
    /// Tag 0: nil or EOF
    Nil,
    /// Tag 1: boolean
    Bool(bool),
    /// Tag 2: signed integer (sign-extended i64)
    Int(i64),
    /// Tag 3: unsigned integer (u64)
    Uint(u64),
    /// Tag 4: IEEE 754 f32
    F32(f32),
    /// Tag 5: IEEE 754 f64
    F64(f64),
    /// Tag 6: raw UTF-8 string bytes
    Str(&'a [u8]),
    /// Tag 7: binary payload bytes
    Bin(&'a [u8]),
    /// Tag 8: array header with element count
    Array(u32),
    /// Tag 9: map header with pair count
    Map(u32),
    /// Tag 10: ext type id + payload bytes
    Ext(i8, &'a [u8]),
}

// IDA 0xb77720
// C: char __fastcall sub_B77720(__int64 a1, __int64 *a2)
// crates/kr-protocol/src/read.rs:121
pub fn decode_token<'a>(reader: &mut MsgPackReader<'a>) -> MsgPackToken<'a> {
    if reader.eof || reader.pos >= reader.data.len() {
        reader.eof = true;
        reader.pos = reader.data.len();
        return MsgPackToken::Nil;
    }
    let tag = reader.data[reader.pos];
    reader.pos += 1;

    // C: if ( (v6 & 0x80u) == 0LL ) -> tag 3 (Uint)
    if (tag & 0x80) == 0 {
        return MsgPackToken::Uint(tag as u64);
    }
    // C: if ( v6 < 0x90 ) -> fixmap, tag 9
    if tag < 0x90 {
        return MsgPackToken::Map((tag & 0x0f) as u32);
    }
    // C: if ( v6 < 0xA0 ) -> fixarray, tag 8
    if tag < 0xA0 {
        return MsgPackToken::Array((tag & 0x0f) as u32);
    }
    // C: if ( v6 < 0xC0 ) -> fixstr, tag 6
    if tag < 0xC0 {
        let len = (tag & 0x1f) as usize;
        let bytes = reader.read_bytes(len);
        return MsgPackToken::Str(bytes);
    }

    match tag {
        // C: case 192 (0xC0): nil -> tag 0
        0xC0 => MsgPackToken::Nil,
        // C: case 194 (0xC2): false -> tag 1
        0xC2 => MsgPackToken::Bool(false),
        // C: case 195 (0xC3): true -> tag 1
        0xC3 => MsgPackToken::Bool(true),
        // C: case 196..=198 (0xC4..=0xC6): bin8, bin16, bin32 -> tag 7
        0xC4 => {
            let b = reader.read_bytes(1);
            let len = b.first().copied().unwrap_or(0) as usize;
            MsgPackToken::Bin(reader.read_bytes(len))
        }
        0xC5 => {
            let len = reader.read_be_u16() as usize;
            MsgPackToken::Bin(reader.read_bytes(len))
        }
        0xC6 => {
            let len = reader.read_be_u32() as usize;
            MsgPackToken::Bin(reader.read_bytes(len))
        }
        // C: case 199..=201 (0xC7..=0xC9): ext8, ext16, ext32 -> tag 10
        0xC7 => {
            let b = reader.read_bytes(1);
            let len = b.first().copied().unwrap_or(0) as usize;
            let ty = reader.read_bytes(1).first().copied().unwrap_or(0) as i8;
            MsgPackToken::Ext(ty, reader.read_bytes(len))
        }
        0xC8 => {
            let len = reader.read_be_u16() as usize;
            let ty = reader.read_bytes(1).first().copied().unwrap_or(0) as i8;
            MsgPackToken::Ext(ty, reader.read_bytes(len))
        }
        0xC9 => {
            let len = reader.read_be_u32() as usize;
            let ty = reader.read_bytes(1).first().copied().unwrap_or(0) as i8;
            MsgPackToken::Ext(ty, reader.read_bytes(len))
        }
        // C: case 202 (0xCA): float32 -> tag 4
        0xCA => MsgPackToken::F32(f32::from_bits(reader.read_be_u32())),
        // C: case 203 (0xCB): float64 -> tag 5
        0xCB => MsgPackToken::F64(f64::from_bits(reader.read_be_u64())),
        // C: case 204..=207 (0xCC..=0xCF): uint8, uint16, uint32, uint64 -> tag 3
        0xCC => {
            let b = reader.read_bytes(1);
            MsgPackToken::Uint(b.first().copied().unwrap_or(0) as u64)
        }
        0xCD => MsgPackToken::Uint(reader.read_be_u16() as u64),
        0xCE => MsgPackToken::Uint(reader.read_be_u32() as u64),
        0xCF => MsgPackToken::Uint(reader.read_be_u64()),
        // C: case 208..=211 (0xD0..=0xD3): int8, int16, int32, int64 -> tag 2
        0xD0 => {
            let b = reader.read_bytes(1);
            MsgPackToken::Int(b.first().copied().unwrap_or(0) as i8 as i64)
        }
        0xD1 => MsgPackToken::Int(reader.read_be_u16() as i16 as i64),
        0xD2 => MsgPackToken::Int(reader.read_be_u32() as i32 as i64),
        0xD3 => MsgPackToken::Int(reader.read_be_u64() as i64),
        // C: case 212..=216 (0xD4..=0xD8): fixext 1, 2, 4, 8, 16 -> tag 10
        0xD4 => {
            let ty = reader.read_bytes(1).first().copied().unwrap_or(0) as i8;
            MsgPackToken::Ext(ty, reader.read_bytes(1))
        }
        0xD5 => {
            let ty = reader.read_bytes(1).first().copied().unwrap_or(0) as i8;
            MsgPackToken::Ext(ty, reader.read_bytes(2))
        }
        0xD6 => {
            let ty = reader.read_bytes(1).first().copied().unwrap_or(0) as i8;
            MsgPackToken::Ext(ty, reader.read_bytes(4))
        }
        0xD7 => {
            let ty = reader.read_bytes(1).first().copied().unwrap_or(0) as i8;
            MsgPackToken::Ext(ty, reader.read_bytes(8))
        }
        0xD8 => {
            let ty = reader.read_bytes(1).first().copied().unwrap_or(0) as i8;
            MsgPackToken::Ext(ty, reader.read_bytes(16))
        }
        // C: case 217..=219 (0xD9..=0xDB): str8, str16, str32 -> tag 6
        0xD9 => {
            let b = reader.read_bytes(1);
            let len = b.first().copied().unwrap_or(0) as usize;
            MsgPackToken::Str(reader.read_bytes(len))
        }
        0xDA => {
            let len = reader.read_be_u16() as usize;
            MsgPackToken::Str(reader.read_bytes(len))
        }
        0xDB => {
            let len = reader.read_be_u32() as usize;
            MsgPackToken::Str(reader.read_bytes(len))
        }
        // C: case 220..=221 (0xDC..=0xDD): array16, array32 -> tag 8
        0xDC => MsgPackToken::Array(reader.read_be_u16() as u32),
        0xDD => MsgPackToken::Array(reader.read_be_u32()),
        // C: case 222..=223 (0xDE..=0xDF): map16, map32 -> tag 9
        0xDE => MsgPackToken::Map(reader.read_be_u16() as u32),
        0xDF => MsgPackToken::Map(reader.read_be_u32()),
        // C: default: if v6 > 0xDF -> neg fixint (signed i8); else 0xC1 -> set eof & Nil
        0xE0..=0xFF => MsgPackToken::Int(tag as i8 as i64),
        0xC1 => {
            reader.eof = true;
            reader.pos = reader.data.len();
            MsgPackToken::Nil
        }
        0x00..=0xBF => unreachable!(),
    }
}

/// 40-byte tagged JS/MessagePack value matching `sub_B77C00` (`IDA 0xb77c00`).
#[derive(Debug, Clone, PartialEq)]
pub enum JsValue {
    /// Discriminant `0x8000000000000000`
    Null,
    /// Discriminant `0x8000000000000001`
    Bool(bool),
    /// Discriminant `0x8000000000000002` (signed or unsigned 64-bit integer stored in i128)
    Int(i128),
    /// Discriminant `0x8000000000000003`
    F32(f32),
    /// Discriminant `0x8000000000000004`
    F64(f64),
    /// Discriminant `-1` (`0xFFFFFFFFFFFFFFFF`): lossy UTF-8 string
    Str(String),
    /// Discriminant `0x8000000000000006`
    Bin(Vec<u8>),
    /// Discriminant `0x8000000000000007`
    Array(Vec<JsValue>),
    /// Discriminant `0x8000000000000008`
    Map(Vec<(JsValue, JsValue)>),
    /// Discriminant `0x8000000000000009`
    Ext(i8, Vec<u8>),
}

impl JsValue {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            JsValue::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[JsValue]> {
        match self {
            JsValue::Array(v) => Some(v.as_slice()),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            JsValue::Int(n) => i64::try_from(*n).ok(),
            JsValue::F32(f) => Some(*f as i64),
            JsValue::F64(f) => Some(*f as i64),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            JsValue::Int(n) => Some(*n as f64),
            JsValue::F32(f) => Some(*f as f64),
            JsValue::F64(f) => Some(*f),
            _ => None,
        }
    }
}

impl fmt::Display for JsValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JsValue::Null => f.write_str("null"),
            JsValue::Bool(b) => write!(f, "{b}"),
            JsValue::Int(n) => write!(f, "{n}"),
            JsValue::F32(v) => f.write_str(&js_number_to_string(*v as f64)),
            JsValue::F64(v) => f.write_str(&js_number_to_string(*v)),
            JsValue::Str(s) => f.write_str(s),
            JsValue::Bin(b) => write!(f, "<bin {}B>", b.len()),
            JsValue::Array(arr) => {
                f.write_str("[")?;
                for (i, item) in arr.iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{item}")?;
                }
                f.write_str("]")
            }
            JsValue::Map(entries) => {
                f.write_str("{")?;
                for (i, (k, v)) in entries.iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{k}: {v}")?;
                }
                f.write_str("}")
            }
            JsValue::Ext(ty, b) => write!(f, "<ext({ty}) {}B>", b.len()),
        }
    }
}

// IDA 0xb77c00
// C: void *__fastcall sub_B77C00(__int64 a1, __int64 a2, __int64 a3)
// crates/kr-protocol/src/read.rs
pub fn token_to_js_value(reader: &mut MsgPackReader<'_>, tok: MsgPackToken<'_>) -> JsValue {
    match tok {
        // C: case 0 -> 0x8000000000000000
        MsgPackToken::Nil => JsValue::Null,
        // C: case 1 -> 0x8000000000000001
        MsgPackToken::Bool(b) => JsValue::Bool(b),
        // C: case 2 -> sign flag = v12 >> 63, payload = v12
        MsgPackToken::Int(v) => JsValue::Int(v as i128),
        // C: case 3 -> sign flag = 0, payload = v12
        MsgPackToken::Uint(v) => JsValue::Int(v as i128),
        // C: case 4 -> 0x8000000000000003
        MsgPackToken::F32(v) => JsValue::F32(v),
        // C: case 5 -> 0x8000000000000004
        MsgPackToken::F64(v) => JsValue::F64(v),
        // C: case 6 -> sub_34EA90 (from_utf8) fallback sub_30B8B0 (from_utf8_lossy)
        MsgPackToken::Str(bytes) => JsValue::Str(String::from_utf8_lossy(bytes).into_owned()),
        // C: case 7 -> 0x8000000000000006
        MsgPackToken::Bin(bytes) => JsValue::Bin(bytes.to_vec()),
        // C: case 8 -> preallocate min(remaining, count) * 40 bytes, loop while !eof
        MsgPackToken::Array(count) => {
            let cap = reader.remaining().min(count as usize);
            let mut out = Vec::with_capacity(cap);
            for _ in 0..count {
                if reader.is_eof() {
                    break;
                }
                let next = decode_token(reader);
                out.push(token_to_js_value(reader, next));
            }
            JsValue::Array(out)
        }
        // C: case 9 -> preallocate min(remaining, count) * 80 bytes, loop key/val while !eof
        MsgPackToken::Map(count) => {
            let cap = reader.remaining().min(count as usize);
            let mut out = Vec::with_capacity(cap);
            for _ in 0..count {
                if reader.is_eof() {
                    break;
                }
                let k_tok = decode_token(reader);
                let k = token_to_js_value(reader, k_tok);
                let v_tok = decode_token(reader);
                let v = token_to_js_value(reader, v_tok);
                out.push((k, v));
            }
            JsValue::Map(out)
        }
        // C: case 0xA -> 0x8000000000000009
        MsgPackToken::Ext(ty, bytes) => JsValue::Ext(ty, bytes.to_vec()),
    }
}

/// Decode a single MessagePack value from `bytes` using `sub_B77720` + `sub_B77C00`.
pub fn decode_js_value(bytes: &[u8]) -> JsValue {
    let mut reader = MsgPackReader::new(bytes);
    let tok = decode_token(&mut reader);
    token_to_js_value(&mut reader, tok)
}

/// Symmetric MessagePack encoder matching the wire format decoded by `sub_B77720`.
pub fn encode_js_value(val: &JsValue, out: &mut Vec<u8>) {
    match val {
        JsValue::Null => out.push(0xC0),
        JsValue::Bool(false) => out.push(0xC2),
        JsValue::Bool(true) => out.push(0xC3),
        JsValue::Int(n) => {
            let n = *n;
            if n >= 0 {
                let u = n as u64;
                if u <= 0x7F {
                    out.push(u as u8);
                } else if u <= 0xFF {
                    out.push(0xCC);
                    out.push(u as u8);
                } else if u <= 0xFFFF {
                    out.push(0xCD);
                    out.extend_from_slice(&(u as u16).to_be_bytes());
                } else if u <= 0xFFFF_FFFF {
                    out.push(0xCE);
                    out.extend_from_slice(&(u as u32).to_be_bytes());
                } else {
                    out.push(0xCF);
                    out.extend_from_slice(&u.to_be_bytes());
                }
            } else if n >= -32 {
                out.push(n as i8 as u8);
            } else if n >= i8::MIN as i128 {
                out.push(0xD0);
                out.push(n as i8 as u8);
            } else if n >= i16::MIN as i128 {
                out.push(0xD1);
                out.extend_from_slice(&(n as i16).to_be_bytes());
            } else if n >= i32::MIN as i128 {
                out.push(0xD2);
                out.extend_from_slice(&(n as i32).to_be_bytes());
            } else {
                out.push(0xD3);
                out.extend_from_slice(&(n as i64).to_be_bytes());
            }
        }
        JsValue::F32(v) => {
            out.push(0xCA);
            out.extend_from_slice(&v.to_bits().to_be_bytes());
        }
        JsValue::F64(v) => {
            if v.is_finite() && v.trunc() == *v && v.abs() <= 9_007_199_254_740_991.0 {
                encode_js_value(&JsValue::Int(*v as i128), out);
            } else {
                out.push(0xCB);
                out.extend_from_slice(&v.to_bits().to_be_bytes());
            }
        }
        JsValue::Str(s) => {
            let bytes = s.as_bytes();
            let len = bytes.len();
            if len <= 31 {
                out.push(0xA0 | (len as u8));
            } else if len <= 0xFF {
                out.push(0xD9);
                out.push(len as u8);
            } else if len <= 0xFFFF {
                out.push(0xDA);
                out.extend_from_slice(&(len as u16).to_be_bytes());
            } else {
                out.push(0xDB);
                out.extend_from_slice(&(len as u32).to_be_bytes());
            }
            out.extend_from_slice(bytes);
        }
        JsValue::Bin(bytes) => {
            let len = bytes.len();
            if len <= 0xFF {
                out.push(0xC4);
                out.push(len as u8);
            } else if len <= 0xFFFF {
                out.push(0xC5);
                out.extend_from_slice(&(len as u16).to_be_bytes());
            } else {
                out.push(0xC6);
                out.extend_from_slice(&(len as u32).to_be_bytes());
            }
            out.extend_from_slice(bytes);
        }
        JsValue::Array(items) => {
            let len = items.len();
            if len <= 15 {
                out.push(0x90 | (len as u8));
            } else if len <= 0xFFFF {
                out.push(0xDC);
                out.extend_from_slice(&(len as u16).to_be_bytes());
            } else {
                out.push(0xDD);
                out.extend_from_slice(&(len as u32).to_be_bytes());
            }
            for item in items {
                encode_js_value(item, out);
            }
        }
        JsValue::Map(entries) => {
            let len = entries.len();
            if len <= 15 {
                out.push(0x80 | (len as u8));
            } else if len <= 0xFFFF {
                out.push(0xDE);
                out.extend_from_slice(&(len as u16).to_be_bytes());
            } else {
                out.push(0xDF);
                out.extend_from_slice(&(len as u32).to_be_bytes());
            }
            for (k, v) in entries {
                encode_js_value(k, out);
                encode_js_value(v, out);
            }
        }
        JsValue::Ext(ty, bytes) => {
            match bytes.len() {
                1 => out.push(0xD4),
                2 => out.push(0xD5),
                4 => out.push(0xD6),
                8 => out.push(0xD7),
                16 => out.push(0xD8),
                n if n <= 0xFF => {
                    out.push(0xC7);
                    out.push(n as u8);
                }
                n if n <= 0xFFFF => {
                    out.push(0xC8);
                    out.extend_from_slice(&(n as u16).to_be_bytes());
                }
                n => {
                    out.push(0xC9);
                    out.extend_from_slice(&(n as u32).to_be_bytes());
                }
            }
            out.push(*ty as u8);
            out.extend_from_slice(bytes);
        }
    }
}

// IDA 0xb76c10
// C: void __fastcall sub_B76C10(_QWORD *a1, __m128d a2)
// crates/kr-protocol/src/js.rs:124
pub fn js_number_to_string(v: f64) -> String {
    if v.is_nan() {
        return "NaN".to_string();
    }
    // C: if ( fabs(a2) == INFINITY )
    if v.is_infinite() {
        return if v.is_sign_negative() {
            "-Infinity".to_string()
        } else {
            "Infinity".to_string()
        };
    }
    // C: if ( a2 == 0.0 ) -> "0" (covers -0.0 as well)
    if v == 0.0 {
        return "0".to_string();
    }
    let abs = v.abs();
    // C: if ( trunc(a2) == a2 && abs <= 9.007199254740991e15 )
    if v.trunc() == v && abs <= 9_007_199_254_740_991.0 {
        return format!("{}", v as i64);
    }
    // C: if ( abs < 1.0e21 && abs >= 0.000001 ) -> plain decimal
    if (0.000_001..1.0e21).contains(&abs) {
        return format!("{v}");
    }
    // C: scientific notation via sub_35D570 (`{:e}`), inserting '+' after 'e' when exponent is non-negative
    let sci = format!("{v:e}");
    if let Some(e_idx) = sci.find('e') {
        let mantissa = &sci[..e_idx];
        let exp = &sci[e_idx + 1..];
        if exp.starts_with('-') {
            format!("{mantissa}e{exp}")
        } else {
            format!("{mantissa}e+{exp}")
        }
    } else {
        sci
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_all_msgpack_types() {
        let original = JsValue::Array(vec![
            JsValue::Str("etr".to_string()),
            JsValue::Null,
            JsValue::Bool(true),
            JsValue::Bool(false),
            JsValue::Int(42),
            JsValue::Int(-17),
            JsValue::Int(70_000),
            JsValue::Int(-100_000),
            JsValue::F32(3.5),
            JsValue::F64(123456.789),
            JsValue::Bin(vec![1, 2, 3, 4]),
            JsValue::Map(vec![(
                JsValue::Str("region".to_string()),
                JsValue::Str("de-fra".to_string()),
            )]),
            JsValue::Ext(5, vec![0xDE, 0xAD]),
        ]);
        let mut buf = Vec::new();
        encode_js_value(&original, &mut buf);
        let decoded = decode_js_value(&buf);
        assert_eq!(decoded, original);
    }

    #[test]
    fn f64_integral_coercion_matches_shipped_msgpack() {
        let mut buf_int = Vec::new();
        encode_js_value(&JsValue::F64(42.0), &mut buf_int);
        assert_eq!(buf_int, vec![0x2a]);

        let mut buf_neg = Vec::new();
        encode_js_value(&JsValue::F64(-40.0), &mut buf_neg);
        assert_eq!(buf_neg, vec![0xd0, 0xd8]);

        let mut buf_frac = Vec::new();
        encode_js_value(&JsValue::F64(1.5), &mut buf_frac);
        assert_eq!(
            buf_frac,
            vec![0xcb, 0x3f, 0xf8, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]
        );
    }

    #[test]
    fn v8_number_to_string_matches_ida() {
        assert_eq!(js_number_to_string(0.0), "0");
        assert_eq!(js_number_to_string(-0.0), "0");
        assert_eq!(js_number_to_string(f64::INFINITY), "Infinity");
        assert_eq!(js_number_to_string(f64::NEG_INFINITY), "-Infinity");
        assert_eq!(js_number_to_string(f64::NAN), "NaN");
        assert_eq!(js_number_to_string(42.0), "42");
        assert_eq!(js_number_to_string(-999.0), "-999");
        assert_eq!(js_number_to_string(1.5e22), "1.5e+22");
        assert_eq!(js_number_to_string(1.0e-7), "1e-7");
    }
}
