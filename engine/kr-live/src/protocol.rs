//! MessagePack wire codec and Krunker packet ID table.
//!
//! Decoder rules are reconstructed 1:1 from IDA Hex-Rays bodies in
//! `/home/dev/src/krunker-rs/_meta/ida-playable/`:
//! - `0xb781b0` (`crates/kr-protocol/src/read.rs:79`): `take_bytes`
//! - `0xb78210` (`crates/kr-protocol/src/read.rs:79`): `read_be16`
//! - `0xb78270` (`crates/kr-protocol/src/read.rs:79`): `read_be32`
//! - `0xb77720` (`crates/kr-protocol/src/read.rs:121`): `read_tag`
//! - `0xb77c00` (`crates/kr-protocol/src/read.rs`): `read_value`
//! - `0xb76c10` (`crates/kr-protocol/src/js.rs:124`): `js_number_to_string`
//!
//! Packet wire names and `ahNum` 2-byte trailer rules are grounded in
//! `/home/dev/src/KrunkNative/shared/include/krunker_build.h` (schema 1) and
//! `/home/dev/src/KrunkNative/shared/src/krunker_proto.c`.

use std::fmt;

/// Every C2S frame is `msgpack([wire_name, ...args])` followed by 2 trailer bytes
/// `[ah_num >> 4 & 0x0f, ah_num & 0x0f]`.
/// Before every send except `cptR`: `ah_num = ah_num.wrapping_add(KRUNKER_AHNUM_STEP)`.
/// - Shipped 10.0.11 beta binary (`IDA 0xb79180:41-58` & `0xb792d0:1122-1139`):
///   `KRUNKER_AHNUM_STEP = 0x02` (`add ah_num, 2`, exempt ONLY `"cptR"` `0x52747063`).
/// - Older 10.0.7r1 JS bundle (`krunker_build.h:18-19`): `KRUNKER_AHKEY = 0x43e1`, step `0xe1`.
pub const KRUNKER_AHKEY: u16 = 0x0002;
pub const KRUNKER_AHNUM_STEP: u8 = 0x02;
pub const KRUNKER_AHNUM_EXEMPT_WIRE: &str = "cptR";

/// Flat player-list stride for S2C `"0"` (`ADD_PLAYERS`) from `krunker_build.h`.
pub const ADD_PLAYERS_STRIDE: usize = 53;
/// Flat player-list stride for S2C `"k"` (`UPDATE_PLAYERS`) from `krunker_build.h`.
pub const UPDATE_PLAYERS_STRIDE: usize = 13;
/// Minimum state array length for S2C `"l"` (`SYNC_PLAYER`) from `krunker_build.h`.
pub const SYNC_PLAYER_MIN_FIELDS: usize = 26;

/// Server-to-client heartbeat (`pi` -> `po`) interval in ms (`NET_PING_INTERVAL = 5.0f`,
/// `io_po setTimeout 5e3`; IDA `0x801070:3541`, `0x7bfb60:1046`, `0x2cbac0:415`).
pub const HEARTBEAT_INTERVAL_MS: u64 = 5_000;
/// Stale heartbeat retry interval in ms (`io_po` retry).
pub const HEARTBEAT_RETRY_MS: u64 = 10_000;
/// Client-side stall / sync-failure watchdog threshold in ms
/// (IDA `0x7bfb60` line 1046 `<= 5000.0`, `0x2cbac0` line 415 `+ 5000.0`, `krunker_link.c:3140`).
pub const HEARTBEAT_WATCHDOG_MS: u64 = 5_000;
/// Lobby / flow connection timeout in ms (IDA `0x810470` line 619 `<= 15000.0`).
pub const FLOW_TIMEOUT_MS: u64 = 15_000;
/// Client input pump tick budget in ms (~60 Hz, IDA `0x7bfb60` line 1026 `> 16.0`).
pub const INPUT_TICK_MS: u64 = 16;

/// Range of numeric S2C opcodes in `sub_B807D0` (`0x00..=0x9A`; `sub_863CA0` switches on `0x08..=0x84`).
pub const S2C_NUMERIC_OPCODE_MIN: u8 = 0x08;
pub const S2C_NUMERIC_OPCODE_MAX: u8 = 0x84;
/// Default 2-byte S2C frame trailer stripped by `sub_B7FF40` (`buf[0..len-2]`).
pub const S2C_DEFAULT_TRAILER: [u8; 2] = [0x00, 0x00];

/// Tracks the per-connection `ahNum` 2-byte frame trailer counter.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AhNumState {
    ah_num: u8,
}

impl AhNumState {
    pub fn new() -> Self {
        Self { ah_num: 0 }
    }

    pub fn current(&self) -> u8 {
        self.ah_num
    }

    /// Advance `ah_num` unless `wire_name == "cptR"` and return the 2-byte trailer.
    pub fn next_trailer(&mut self, wire_name: &str) -> [u8; 2] {
        if wire_name != KRUNKER_AHNUM_EXEMPT_WIRE {
            self.ah_num = self.ah_num.wrapping_add(KRUNKER_AHNUM_STEP);
        }
        [(self.ah_num >> 4) & 0x0f, self.ah_num & 0x0f]
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProtocolError {
    EmptyFrame,
    Truncated,
    InvalidPacket(String),
    UnexpectedType { expected: &'static str, got: &'static str },
}

impl fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProtocolError::EmptyFrame => write!(f, "empty msgpack frame"),
            ProtocolError::Truncated => write!(f, "truncated msgpack stream"),
            ProtocolError::InvalidPacket(msg) => write!(f, "invalid packet: {msg}"),
            ProtocolError::UnexpectedType { expected, got } => {
                write!(f, "unexpected msgpack type: expected {expected}, got {got}")
            }
        }
    }
}

impl std::error::Error for ProtocolError {}

/// Raw MessagePack tag produced by `sub_B77720` (`crates/kr-protocol/src/read.rs:121`).
#[derive(Debug, Clone, PartialEq)]
pub enum MpTag<'a> {
    Nil,                   // tag 0
    Bool(bool),            // tag 1
    Int(i64),              // tag 2
    Uint(u64),             // tag 3
    F32(f32),              // tag 4
    F64(f64),              // tag 5
    Str(&'a [u8]),         // tag 6
    Bin(&'a [u8]),         // tag 7
    Array(u32),            // tag 8
    Map(u32),              // tag 9
    Ext(i8, &'a [u8]),     // tag 10
}

/// Owned MessagePack value produced by `sub_B77C00` (`crates/kr-protocol/src/read.rs`).
#[derive(Debug, Clone, PartialEq)]
pub enum MpValue {
    Nil,
    Bool(bool),
    Int(i64),
    Uint(u64),
    F32(f32),
    F64(f64),
    Str(String),
    Bin(Vec<u8>),
    Array(Vec<MpValue>),
    Map(Vec<(MpValue, MpValue)>),
    Ext(i8, Vec<u8>),
}

/// Alias matching `kr-protocol`'s JS-interop value view.
pub type JsVal = MpValue;

impl MpValue {
    pub fn kind(&self) -> &'static str {
        match self {
            MpValue::Nil => "nil",
            MpValue::Bool(_) => "bool",
            MpValue::Int(_) => "int",
            MpValue::Uint(_) => "uint",
            MpValue::F32(_) => "f32",
            MpValue::F64(_) => "f64",
            MpValue::Str(_) => "str",
            MpValue::Bin(_) => "bin",
            MpValue::Array(_) => "array",
            MpValue::Map(_) => "map",
            MpValue::Ext(_, _) => "ext",
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            MpValue::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            MpValue::Bool(b) => Some(*b),
            MpValue::Int(n) => Some(*n != 0),
            MpValue::Uint(n) => Some(*n != 0),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            MpValue::F64(x) => Some(*x),
            MpValue::F32(x) => Some(f64::from(*x)),
            MpValue::Int(x) => Some(*x as f64),
            MpValue::Uint(x) => Some(*x as f64),
            MpValue::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
            _ => None,
        }
    }

    pub fn as_f32(&self) -> Option<f32> {
        self.as_f64().map(|v| v as f32)
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            MpValue::Int(x) => Some(*x),
            MpValue::Uint(x) => i64::try_from(*x).ok(),
            MpValue::F64(x) if x.is_finite() => Some(*x as i64),
            MpValue::F32(x) if x.is_finite() => Some(*x as i64),
            _ => None,
        }
    }

    pub fn as_u64(&self) -> Option<u64> {
        match self {
            MpValue::Uint(x) => Some(*x),
            MpValue::Int(x) if *x >= 0 => Some(*x as u64),
            MpValue::F64(x) if x.is_finite() && *x >= 0.0 => Some(*x as u64),
            MpValue::F32(x) if x.is_finite() && *x >= 0.0 => Some(*x as u64),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[MpValue]> {
        match self {
            MpValue::Array(v) => Some(v.as_slice()),
            _ => None,
        }
    }

    pub fn map_get(&self, key: &str) -> Option<&MpValue> {
        let pairs = match self {
            MpValue::Map(p) => p,
            _ => return None,
        };
        let mut found = None;
        for (k, v) in pairs {
            if let Some(ks) = k.as_str() {
                if ks == key {
                    found = Some(v);
                }
            }
        }
        found
    }
}

/// Cursor layout matching `sub_B781B0` / `sub_B77720`:
/// `[0]: ptr, [8]: len, [16]: pos, [24]: eof_or_err (bool)`.
#[derive(Debug, Clone)]
pub struct MpReader<'a> {
    data: &'a [u8],
    pos: usize,
    err: bool,
}

impl<'a> MpReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            pos: 0,
            err: false,
        }
    }

    pub fn pos(&self) -> usize {
        self.pos
    }

    pub fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.pos)
    }

    pub fn is_err(&self) -> bool {
        self.err
    }

    // IDA 0xb781b0
    // C: if (*(_BYTE *)(a1 + 24) != 0 || (v3 = *(_QWORD *)(a1 + 16), v2 - v3 < a2)) {
    // C:   *(_BYTE *)(a1 + 24) = 1; *(_QWORD *)(a1 + 16) = v2; return empty;
    // C: }
    // C: result = *(_QWORD *)a1 + v3; *(_QWORD *)(a1 + 16) = v3 + a2;
    pub fn take_bytes(&mut self, n: usize) -> &'a [u8] {
        let len = self.data.len();
        if self.err || len.saturating_sub(self.pos) < n {
            self.err = true;
            self.pos = len;
            return &[];
        }
        let start = self.pos;
        let end = start + n;
        self.pos = end;
        &self.data[start..end]
    }

    // IDA 0xb78210
    // C: if (*((_BYTE *)a1 + 24) != 0 || (v2 = a1[2], v1 - v2 <= 1)) {
    // C:   *((_BYTE *)a1 + 24) = 1; a1[2] = v1; return 0;
    // C: }
    // C: a1[2] = v2 + 2; return __ROL2__(*(_WORD *)(*a1 + v2), 8);
    pub fn read_be16(&mut self) -> u16 {
        let len = self.data.len();
        if self.err || len.saturating_sub(self.pos) <= 1 {
            self.err = true;
            self.pos = len;
            return 0;
        }
        let start = self.pos;
        self.pos = start + 2;
        u16::from_be_bytes([self.data[start], self.data[start + 1]])
    }

    // IDA 0xb78270
    // C: if (*((_BYTE *)a1 + 24) != 0 || (v2 = a1[2], v1 - v2 <= 3)) {
    // C:   *((_BYTE *)a1 + 24) = 1; a1[2] = v1; return 0;
    // C: }
    // C: a1[2] = v2 + 4; return _byteswap_ulong(*(_DWORD *)(*a1 + v2));
    pub fn read_be32(&mut self) -> u32 {
        let len = self.data.len();
        if self.err || len.saturating_sub(self.pos) <= 3 {
            self.err = true;
            self.pos = len;
            return 0;
        }
        let start = self.pos;
        self.pos = start + 4;
        u32::from_be_bytes([
            self.data[start],
            self.data[start + 1],
            self.data[start + 2],
            self.data[start + 3],
        ])
    }

    // IDA 0xb77720
    // C: if (*((_BYTE *)a2 + 24) == 1 || a2[2] >= a2[1]) {
    // C:   *((_BYTE *)a2 + 24) = 1; a2[2] = a2[1]; return tag 0 (Nil);
    // C: }
    // C: v6 = data[pos++]; dispatch fixint/fixmap/fixarray/fixstr/0xc0..0xdf/negfixint.
    pub fn read_tag(&mut self) -> MpTag<'a> {
        let len = self.data.len();
        if self.err || self.pos >= len {
            self.err = true;
            self.pos = len;
            return MpTag::Nil;
        }
        let b = self.data[self.pos];
        self.pos += 1;

        // C: if ((v6 & 0x80u) == 0) -> positive fixint (result = 3, Uint)
        if b & 0x80 == 0 {
            return MpTag::Uint(u64::from(b));
        }
        // C: if (v6 < 0x90) -> fixmap (result = 9, len = v6 & 0xF)
        if b < 0x90 {
            return MpTag::Map(u32::from(b & 0x0f));
        }
        // C: if (v6 < 0xA0) -> fixarray (result = 8, len = v6 & 0xF)
        if b < 0xa0 {
            return MpTag::Array(u32::from(b & 0x0f));
        }
        // C: if (v6 < 0xC0) -> fixstr (result = 6, len = v6 & 0x1F)
        if b < 0xc0 {
            let s = self.take_bytes(usize::from(b & 0x1f));
            return MpTag::Str(s);
        }

        // C: switch (v6) for 0xC0..0xFF
        match b {
            // C: case 192 (0xC0): nil
            0xc0 => MpTag::Nil,
            // C: case 194 (0xC2): false
            0xc2 => MpTag::Bool(false),
            // C: case 195 (0xC3): true
            0xc3 => MpTag::Bool(true),
            // C: case 196..198 (0xC4..0xC6): bin8, bin16, bin32
            0xc4 => {
                let n = self.take_bytes(1).first().copied().unwrap_or(0) as usize;
                MpTag::Bin(self.take_bytes(n))
            }
            0xc5 => {
                let n = usize::from(self.read_be16());
                MpTag::Bin(self.take_bytes(n))
            }
            0xc6 => {
                let n = self.read_be32() as usize;
                MpTag::Bin(self.take_bytes(n))
            }
            // C: case 199..201 (0xC7..0xC9): ext8, ext16, ext32
            0xc7 => {
                let n = self.take_bytes(1).first().copied().unwrap_or(0) as usize;
                let ty = self.take_bytes(1).first().copied().unwrap_or(0) as i8;
                MpTag::Ext(ty, self.take_bytes(n))
            }
            0xc8 => {
                let n = usize::from(self.read_be16());
                let ty = self.take_bytes(1).first().copied().unwrap_or(0) as i8;
                MpTag::Ext(ty, self.take_bytes(n))
            }
            0xc9 => {
                let n = self.read_be32() as usize;
                let ty = self.take_bytes(1).first().copied().unwrap_or(0) as i8;
                MpTag::Ext(ty, self.take_bytes(n))
            }
            // C: case 202 (0xCA): float32
            0xca => MpTag::F32(f32::from_bits(self.read_be32())),
            // C: case 203 (0xCB): float64 (_byteswap_uint64)
            0xcb => {
                let raw = self.take_bytes(8);
                let bits = if raw.len() == 8 {
                    u64::from_be_bytes([
                        raw[0], raw[1], raw[2], raw[3], raw[4], raw[5], raw[6], raw[7],
                    ])
                } else {
                    0
                };
                MpTag::F64(f64::from_bits(bits))
            }
            // C: case 204..207 (0xCC..0xCF): uint8, uint16, uint32, uint64
            0xcc => {
                let v = self.take_bytes(1).first().copied().unwrap_or(0);
                MpTag::Uint(u64::from(v))
            }
            0xcd => MpTag::Uint(u64::from(self.read_be16())),
            0xce => MpTag::Uint(u64::from(self.read_be32())),
            0xcf => {
                let raw = self.take_bytes(8);
                let v = if raw.len() == 8 {
                    u64::from_be_bytes([
                        raw[0], raw[1], raw[2], raw[3], raw[4], raw[5], raw[6], raw[7],
                    ])
                } else {
                    0
                };
                MpTag::Uint(v)
            }
            // C: case 208..211 (0xD0..0xD3): int8, int16, int32, int64
            0xd0 => {
                let v = self.take_bytes(1).first().copied().unwrap_or(0) as i8;
                MpTag::Int(i64::from(v))
            }
            0xd1 => MpTag::Int(i64::from(self.read_be16() as i16)),
            0xd2 => MpTag::Int(i64::from(self.read_be32() as i32)),
            0xd3 => {
                let raw = self.take_bytes(8);
                let v = if raw.len() == 8 {
                    i64::from_be_bytes([
                        raw[0], raw[1], raw[2], raw[3], raw[4], raw[5], raw[6], raw[7],
                    ])
                } else {
                    0
                };
                MpTag::Int(v)
            }
            // C: case 212..216 (0xD4..0xD8): fixext1, fixext2, fixext4, fixext8, fixext16
            0xd4 => {
                let ty = self.take_bytes(1).first().copied().unwrap_or(0) as i8;
                MpTag::Ext(ty, self.take_bytes(1))
            }
            0xd5 => {
                let ty = self.take_bytes(1).first().copied().unwrap_or(0) as i8;
                MpTag::Ext(ty, self.take_bytes(2))
            }
            0xd6 => {
                let ty = self.take_bytes(1).first().copied().unwrap_or(0) as i8;
                MpTag::Ext(ty, self.take_bytes(4))
            }
            0xd7 => {
                let ty = self.take_bytes(1).first().copied().unwrap_or(0) as i8;
                MpTag::Ext(ty, self.take_bytes(8))
            }
            0xd8 => {
                let ty = self.take_bytes(1).first().copied().unwrap_or(0) as i8;
                MpTag::Ext(ty, self.take_bytes(16))
            }
            // C: case 217..219 (0xD9..0xDB): str8, str16, str32
            0xd9 => {
                let n = self.take_bytes(1).first().copied().unwrap_or(0) as usize;
                MpTag::Str(self.take_bytes(n))
            }
            0xda => {
                let n = usize::from(self.read_be16());
                MpTag::Str(self.take_bytes(n))
            }
            0xdb => {
                let n = self.read_be32() as usize;
                MpTag::Str(self.take_bytes(n))
            }
            // C: case 220..221 (0xDC..0xDD): array16, array32
            0xdc => MpTag::Array(u32::from(self.read_be16())),
            0xdd => MpTag::Array(self.read_be32()),
            // C: case 222..223 (0xDE..0xDF): map16, map32
            0xde => MpTag::Map(u32::from(self.read_be16())),
            0xdf => MpTag::Map(self.read_be32()),
            // C: default: if (v6 > 0xDF) -> negative fixint (char)v6; else err=1, pos=len, Nil
            0xe0..=0xff => MpTag::Int(i64::from(b as i8)),
            // 0xC1 (never used in MessagePack) or unreachable < 0xC0
            _ => {
                self.err = true;
                self.pos = len;
                MpTag::Nil
            }
        }
    }

    // IDA 0xb77c00
    // C: switch (*(_BYTE *)a3) { 0->Nil, 1->Bool, 2->Int, 3->Uint, 4->F32, 5->F64,
    // C:   6->Str (UTF-8 lossy fallback), 7->Bin, 8->Array (loop while !err),
    // C:   9->Map (loop while !err), 10->Ext }
    pub fn read_value(&mut self) -> MpValue {
        let tag = self.read_tag();
        self.materialize_tag(tag)
    }

    fn materialize_tag(&mut self, tag: MpTag<'a>) -> MpValue {
        match tag {
            MpTag::Nil => MpValue::Nil,
            MpTag::Bool(b) => MpValue::Bool(b),
            MpTag::Int(n) => MpValue::Int(n),
            MpTag::Uint(n) => MpValue::Uint(n),
            MpTag::F32(x) => MpValue::F32(x),
            MpTag::F64(x) => MpValue::F64(x),
            MpTag::Str(bytes) => MpValue::Str(String::from_utf8_lossy(bytes).into_owned()),
            MpTag::Bin(bytes) => MpValue::Bin(bytes.to_vec()),
            MpTag::Array(count) => {
                // C: v25 = min(remaining, count) preallocation guard in sub_B77C00
                let cap = self.remaining().min(count as usize);
                let mut out = Vec::with_capacity(cap);
                for _ in 0..count {
                    if self.err {
                        break;
                    }
                    out.push(self.read_value());
                }
                MpValue::Array(out)
            }
            MpTag::Map(count) => {
                // C: v7 = min(remaining, count) preallocation guard in sub_B77C00
                let cap = self.remaining().min(count as usize);
                let mut out = Vec::with_capacity(cap);
                for _ in 0..count {
                    if self.err {
                        break;
                    }
                    let k = self.read_value();
                    let v = self.read_value();
                    out.push((k, v));
                }
                MpValue::Map(out)
            }
            MpTag::Ext(ty, bytes) => MpValue::Ext(ty, bytes.to_vec()),
        }
    }
}

/// Format an IEEE-754 `f64` using the exact JS `String(n)` branches in `sub_B76C10`.
// IDA 0xb76c10
// C: if (fabs(a2) == INFINITY) return a2 <= 0.0 ? "-Infinity" : "Infinity";
// C: if (a2 == 0.0) return "0";
// C: if (trunc(a2) == a2 && fabs(a2) <= 9.007199254740991e15) format integer;
// C: if (fabs(a2) < 1e21 && fabs(a2) >= 1e-6) format fixed decimal;
// C: else format scientific with explicit `e+` / `e-`.
pub fn js_number_to_string(v: f64) -> String {
    if v.is_nan() {
        return "NaN".to_string();
    }
    if v.is_infinite() {
        return if v.is_sign_negative() {
            "-Infinity".to_string()
        } else {
            "Infinity".to_string()
        };
    }
    if v == 0.0 {
        return "0".to_string();
    }
    let abs = v.abs();
    if v.trunc() == v && abs <= 9_007_199_254_740_991.0 {
        return format!("{}", v as i64);
    }
    if (1e-6..1e21).contains(&abs) {
        return format!("{v}");
    }
    let raw = format!("{v:e}");
    if let Some((mantissa, exp)) = raw.split_once('e') {
        if exp.starts_with('-') {
            format!("{mantissa}e{exp}")
        } else {
            format!("{mantissa}e+{exp}")
        }
    } else {
        raw
    }
}

/// Encode a `MpValue` using `@msgpack/msgpack` rules (matching `krunker_proto.c`).
pub fn encode_value(val: &MpValue, out: &mut Vec<u8>) {
    match val {
        MpValue::Nil => out.push(0xc0),
        MpValue::Bool(false) => out.push(0xc2),
        MpValue::Bool(true) => out.push(0xc3),
        MpValue::Uint(u) => encode_uint(*u, out),
        MpValue::Int(i) => encode_int(*i, out),
        MpValue::F32(x) => {
            out.push(0xca);
            out.extend_from_slice(&x.to_bits().to_be_bytes());
        }
        MpValue::F64(d) => {
            if d.is_finite() && d.trunc() == *d && d.abs() <= 9_007_199_254_740_991.0 {
                if *d >= 0.0 {
                    encode_uint(*d as u64, out);
                } else {
                    encode_int(*d as i64, out);
                }
            } else {
                out.push(0xcb);
                out.extend_from_slice(&d.to_bits().to_be_bytes());
            }
        }
        MpValue::Str(s) => {
            let bytes = s.as_bytes();
            let len = bytes.len();
            if len < 0x20 {
                out.push(0xa0 | (len as u8));
            } else if len <= u8::MAX as usize {
                out.push(0xd9);
                out.push(len as u8);
            } else if len <= u16::MAX as usize {
                out.push(0xda);
                out.extend_from_slice(&(len as u16).to_be_bytes());
            } else {
                out.push(0xdb);
                out.extend_from_slice(&(len as u32).to_be_bytes());
            }
            out.extend_from_slice(bytes);
        }
        MpValue::Bin(bytes) => {
            let len = bytes.len();
            if len <= u8::MAX as usize {
                out.push(0xc4);
                out.push(len as u8);
            } else if len <= u16::MAX as usize {
                out.push(0xc5);
                out.extend_from_slice(&(len as u16).to_be_bytes());
            } else {
                out.push(0xc6);
                out.extend_from_slice(&(len as u32).to_be_bytes());
            }
            out.extend_from_slice(bytes);
        }
        MpValue::Array(items) => {
            let len = items.len();
            if len < 0x10 {
                out.push(0x90 | (len as u8));
            } else if len <= u16::MAX as usize {
                out.push(0xdc);
                out.extend_from_slice(&(len as u16).to_be_bytes());
            } else {
                out.push(0xdd);
                out.extend_from_slice(&(len as u32).to_be_bytes());
            }
            for item in items {
                encode_value(item, out);
            }
        }
        MpValue::Map(pairs) => {
            let len = pairs.len();
            if len < 0x10 {
                out.push(0x80 | (len as u8));
            } else if len <= u16::MAX as usize {
                out.push(0xde);
                out.extend_from_slice(&(len as u16).to_be_bytes());
            } else {
                out.push(0xdf);
                out.extend_from_slice(&(len as u32).to_be_bytes());
            }
            for (k, v) in pairs {
                encode_value(k, out);
                encode_value(v, out);
            }
        }
        MpValue::Ext(ty, bytes) => {
            let len = bytes.len();
            match len {
                1 => out.push(0xd4),
                2 => out.push(0xd5),
                4 => out.push(0xd6),
                8 => out.push(0xd7),
                16 => out.push(0xd8),
                n if n <= u8::MAX as usize => {
                    out.push(0xc7);
                    out.push(n as u8);
                }
                n if n <= u16::MAX as usize => {
                    out.push(0xc8);
                    out.extend_from_slice(&(n as u16).to_be_bytes());
                }
                n => {
                    out.push(0xc9);
                    out.extend_from_slice(&(n as u32).to_be_bytes());
                }
            }
            out.push(*ty as u8);
            out.extend_from_slice(bytes);
        }
    }
}

fn encode_uint(u: u64, out: &mut Vec<u8>) {
    if u < 0x80 {
        out.push(u as u8);
    } else if u <= u64::from(u8::MAX) {
        out.push(0xcc);
        out.push(u as u8);
    } else if u <= u64::from(u16::MAX) {
        out.push(0xcd);
        out.extend_from_slice(&(u as u16).to_be_bytes());
    } else if u <= u64::from(u32::MAX) {
        out.push(0xce);
        out.extend_from_slice(&(u as u32).to_be_bytes());
    } else {
        out.push(0xcf);
        out.extend_from_slice(&u.to_be_bytes());
    }
}

fn encode_int(i: i64, out: &mut Vec<u8>) {
    if i >= 0 {
        encode_uint(i as u64, out);
    } else if i >= -32 {
        out.push(i as i8 as u8);
    } else if i >= i64::from(i8::MIN) {
        out.push(0xd0);
        out.push(i as i8 as u8);
    } else if i >= i64::from(i16::MIN) {
        out.push(0xd1);
        out.extend_from_slice(&(i as i16).to_be_bytes());
    } else if i >= i64::from(i32::MIN) {
        out.push(0xd2);
        out.extend_from_slice(&(i as i32).to_be_bytes());
    } else {
        out.push(0xd3);
        out.extend_from_slice(&i.to_be_bytes());
    }
}

/// Core client-to-server Krunker wire packet IDs (`KRUNKER_C2S_PACKETS` in `krunker_build.h`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum C2sPacketId {
    Ping,               // "po"
    EnterGame,          // "en"
    Input,              // "q"
    Pong,               // "v"
    ChatMessage,        // "ct"
    Load,               // "load"
    Interact,           // "int"
    SecondaryInteract,  // "intSec"
    DropWeapon,         // "drpw"
    Spray,              // "spry"
    VoteKick,           // "v2k"
    MapVote,            // "vote"
    MatchVote,          // "maVote"
    ForcePing,          // "fp"
    CaptchaReply,       // "cptR" (exempt from ahNum step)
    CheatCheckResponse, // "ccr"
    Rpc,                // "_0"
    Custom(String),
}

impl C2sPacketId {
    pub fn wire_name(&self) -> &str {
        match self {
            C2sPacketId::Ping => "po",
            C2sPacketId::EnterGame => "en",
            C2sPacketId::Input => "q",
            C2sPacketId::Pong => "v",
            C2sPacketId::ChatMessage => "ct",
            C2sPacketId::Load => "load",
            C2sPacketId::Interact => "int",
            C2sPacketId::SecondaryInteract => "intSec",
            C2sPacketId::DropWeapon => "drpw",
            C2sPacketId::Spray => "spry",
            C2sPacketId::VoteKick => "v2k",
            C2sPacketId::MapVote => "vote",
            C2sPacketId::MatchVote => "maVote",
            C2sPacketId::ForcePing => "fp",
            C2sPacketId::CaptchaReply => "cptR",
            C2sPacketId::CheatCheckResponse => "ccr",
            C2sPacketId::Rpc => "_0",
            C2sPacketId::Custom(s) => s.as_str(),
        }
    }
}

/// Core server-to-client Krunker wire packet IDs (`KRUNKER_S2C_PACKETS` in `krunker_build.h`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum S2cPacketId {
    IoInit,        // "io-init"
    InitLoad,      // "load"
    InitGame,      // "init"
    Ready,         // "ready"
    StartGame,     // "start"
    EnterGame,     // "frs"
    EndGame,       // "end"
    Disconnect,    // "dc"
    Error,         // "error"
    AddPlayers,    // "0"
    UpdateNames,   // "00"
    UpdatePlayers, // "k"
    RemovePlayer,  // "2"
    SyncPlayer,    // "l"
    SyncFailed,    // "f"
    KillPlayer,    // "3"
    DoDamage,      // "4"
    GetScore,      // "5"
    GetKill,       // "6"
    UpdateLeaders, // "7"
    ShowTracer,    // "9"
    GetAssist,     // "10"
    ChangeHealth,  // "h"
    UpdateTimer,   // "t"
    TeamScore,     // "ts"
    UpdateAmmo,    // "uamo"
    SocketPing,    // "pi"
    ForcePing,     // "fp"
    AddChat,       // "ch"
    AddChatI18n,   // "chi"
    ConsoleLog,    // "clog"
    ScriptLog,     // "ksL"
    CheatCheck,    // "cc"
    RpcSuccess,    // "_0"
    RpcError,      // "_1"
    /// Numeric S2C opcode from `kr_services_ingame_sub_863ca0` (`0x08..=0x84`) or raw uint ID.
    Numeric(u8),
    Unknown(String),
}

impl S2cPacketId {
    /// Map a numeric S2C discriminant from `sub_B807D0` (`0x00..=0x9A`, covering all 125
    /// `kr_services_ingame_sub_863ca0` slots `0x08..=0x84`) to its canonical `S2cPacketId`.
    pub fn from_numeric(opcode: u8) -> Self {
        match opcode {
            0x00 => S2cPacketId::IoInit,
            0x03 => S2cPacketId::RpcSuccess,
            0x04 => S2cPacketId::RpcError,
            0x07 => S2cPacketId::AddPlayers,
            0x08 => S2cPacketId::UpdateNames,
            0x09 => S2cPacketId::UpdatePlayers,
            0x0d => S2cPacketId::InitGame,
            0x0f => S2cPacketId::InitLoad,
            0x11 => S2cPacketId::Ready,
            0x12 => S2cPacketId::StartGame,
            0x18 => S2cPacketId::TeamScore,
            0x19 => S2cPacketId::UpdateTimer,
            0x1a => S2cPacketId::Error,
            0x1b => S2cPacketId::Disconnect,
            0x1e => S2cPacketId::SyncPlayer,
            0x1f => S2cPacketId::SyncFailed,
            0x28 => S2cPacketId::UpdateLeaders,
            0x2a => S2cPacketId::AddChat,
            0x2b => S2cPacketId::AddChatI18n,
            0x2c => S2cPacketId::ShowTracer,
            0x2d => S2cPacketId::GetAssist,
            0x2e => S2cPacketId::ChangeHealth,
            0x31 => S2cPacketId::GetKill,
            0x39 => S2cPacketId::DoDamage,
            0x3a => S2cPacketId::GetScore,
            0x3f => S2cPacketId::UpdateAmmo,
            0x44 => S2cPacketId::RemovePlayer,
            0x45 => S2cPacketId::KillPlayer,
            0x54 => S2cPacketId::SocketPing,
            0x56 => S2cPacketId::EnterGame,
            0x78 => S2cPacketId::EndGame,
            0x7c => S2cPacketId::ScriptLog,
            0x93 => S2cPacketId::CheatCheck,
            other => S2cPacketId::Numeric(other),
        }
    }

    pub fn from_wire(wire: &str) -> Self {
        match wire {
            "io-init" => S2cPacketId::IoInit,
            "load" => S2cPacketId::InitLoad,
            "init" => S2cPacketId::InitGame,
            "ready" => S2cPacketId::Ready,
            "start" => S2cPacketId::StartGame,
            "frs" => S2cPacketId::EnterGame,
            "end" => S2cPacketId::EndGame,
            "dc" => S2cPacketId::Disconnect,
            "error" => S2cPacketId::Error,
            "0" => S2cPacketId::AddPlayers,
            "00" => S2cPacketId::UpdateNames,
            "k" => S2cPacketId::UpdatePlayers,
            "2" => S2cPacketId::RemovePlayer,
            "l" => S2cPacketId::SyncPlayer,
            "f" => S2cPacketId::SyncFailed,
            "3" => S2cPacketId::KillPlayer,
            "4" => S2cPacketId::DoDamage,
            "5" => S2cPacketId::GetScore,
            "6" => S2cPacketId::GetKill,
            "7" => S2cPacketId::UpdateLeaders,
            "9" => S2cPacketId::ShowTracer,
            "10" => S2cPacketId::GetAssist,
            "h" => S2cPacketId::ChangeHealth,
            "t" => S2cPacketId::UpdateTimer,
            "ts" => S2cPacketId::TeamScore,
            "uamo" => S2cPacketId::UpdateAmmo,
            "pi" => S2cPacketId::SocketPing,
            "fp" => S2cPacketId::ForcePing,
            "ch" => S2cPacketId::AddChat,
            "chi" => S2cPacketId::AddChatI18n,
            "clog" => S2cPacketId::ConsoleLog,
            "ksL" => S2cPacketId::ScriptLog,
            "cc" => S2cPacketId::CheatCheck,
            "_0" => S2cPacketId::RpcSuccess,
            "_1" => S2cPacketId::RpcError,
            other => S2cPacketId::Unknown(other.to_string()),
        }
    }

    pub fn wire_name(&self) -> &str {
        match self {
            S2cPacketId::IoInit => "io-init",
            S2cPacketId::InitLoad => "load",
            S2cPacketId::InitGame => "init",
            S2cPacketId::Ready => "ready",
            S2cPacketId::StartGame => "start",
            S2cPacketId::EnterGame => "frs",
            S2cPacketId::EndGame => "end",
            S2cPacketId::Disconnect => "dc",
            S2cPacketId::Error => "error",
            S2cPacketId::AddPlayers => "0",
            S2cPacketId::UpdateNames => "00",
            S2cPacketId::UpdatePlayers => "k",
            S2cPacketId::RemovePlayer => "2",
            S2cPacketId::SyncPlayer => "l",
            S2cPacketId::SyncFailed => "f",
            S2cPacketId::KillPlayer => "3",
            S2cPacketId::DoDamage => "4",
            S2cPacketId::GetScore => "5",
            S2cPacketId::GetKill => "6",
            S2cPacketId::UpdateLeaders => "7",
            S2cPacketId::ShowTracer => "9",
            S2cPacketId::GetAssist => "10",
            S2cPacketId::ChangeHealth => "h",
            S2cPacketId::UpdateTimer => "t",
            S2cPacketId::TeamScore => "ts",
            S2cPacketId::UpdateAmmo => "uamo",
            S2cPacketId::SocketPing => "pi",
            S2cPacketId::ForcePing => "fp",
            S2cPacketId::AddChat => "ch",
            S2cPacketId::AddChatI18n => "chi",
            S2cPacketId::ConsoleLog => "clog",
            S2cPacketId::ScriptLog => "ksL",
            S2cPacketId::CheatCheck => "cc",
            S2cPacketId::RpcSuccess => "_0",
            S2cPacketId::RpcError => "_1",
            S2cPacketId::Numeric(_) => "<numeric>",
            S2cPacketId::Unknown(s) => s.as_str(),
        }
    }

    /// Return the `sub_B807D0` numeric discriminant (`0x00..=0x9A`) when known.
    pub fn numeric_opcode(&self) -> Option<u8> {
        match self {
            S2cPacketId::IoInit => Some(0x00),
            S2cPacketId::RpcSuccess => Some(0x03),
            S2cPacketId::RpcError => Some(0x04),
            S2cPacketId::AddPlayers => Some(0x07),
            S2cPacketId::UpdateNames => Some(0x08),
            S2cPacketId::UpdatePlayers => Some(0x09),
            S2cPacketId::InitGame => Some(0x0d),
            S2cPacketId::InitLoad => Some(0x0f),
            S2cPacketId::Ready => Some(0x11),
            S2cPacketId::StartGame => Some(0x12),
            S2cPacketId::TeamScore => Some(0x18),
            S2cPacketId::UpdateTimer => Some(0x19),
            S2cPacketId::Error => Some(0x1a),
            S2cPacketId::Disconnect => Some(0x1b),
            S2cPacketId::SyncPlayer => Some(0x1e),
            S2cPacketId::SyncFailed => Some(0x1f),
            S2cPacketId::UpdateLeaders => Some(0x28),
            S2cPacketId::AddChat => Some(0x2a),
            S2cPacketId::AddChatI18n => Some(0x2b),
            S2cPacketId::ShowTracer => Some(0x2c),
            S2cPacketId::GetAssist => Some(0x2d),
            S2cPacketId::ChangeHealth => Some(0x2e),
            S2cPacketId::GetKill => Some(0x31),
            S2cPacketId::DoDamage => Some(0x39),
            S2cPacketId::GetScore => Some(0x3a),
            S2cPacketId::UpdateAmmo => Some(0x3f),
            S2cPacketId::RemovePlayer => Some(0x44),
            S2cPacketId::KillPlayer => Some(0x45),
            S2cPacketId::SocketPing => Some(0x54),
            S2cPacketId::EnterGame => Some(0x56),
            S2cPacketId::EndGame => Some(0x78),
            S2cPacketId::ScriptLog => Some(0x7c),
            S2cPacketId::CheatCheck => Some(0x93),
            S2cPacketId::Numeric(op) => Some(*op),
            _ => None,
        }
    }
}

/// Encode an S2C Krunker packet `[wire_name, ...args]` plus the mandatory 2-byte trailer
/// expected by `sub_B7FF40` (`buf[0..len-2]` MessagePack + 2 trailer bytes).
pub fn encode_s2c_frame(id: &S2cPacketId, args: &[MpValue]) -> Vec<u8> {
    let mut arr = Vec::with_capacity(1 + args.len());
    match id {
        S2cPacketId::Numeric(op) => arr.push(MpValue::Uint(u64::from(*op))),
        other => arr.push(MpValue::Str(other.wire_name().to_string())),
    }
    arr.extend_from_slice(args);
    let mut out = Vec::with_capacity(34);
    encode_value(&MpValue::Array(arr), &mut out);
    out.extend_from_slice(&S2C_DEFAULT_TRAILER);
    out
}

/// Encode a C2S Krunker packet `[wire_name, ...args]` plus the 2-byte `ahNum` trailer.
pub fn encode_c2s_frame(
    id: &C2sPacketId,
    args: &[MpValue],
    ah: &mut AhNumState,
) -> Vec<u8> {
    let wire = id.wire_name();
    let mut arr = Vec::with_capacity(1 + args.len());
    arr.push(MpValue::Str(wire.to_string()));
    arr.extend_from_slice(args);

    let mut out = Vec::with_capacity(32);
    encode_value(&MpValue::Array(arr), &mut out);
    let trailer = ah.next_trailer(wire);
    out.extend_from_slice(&trailer);
    out
}

/// Decode a raw C2S binary WebSocket frame into `(wire_name, args, ah_trailer)` (for server use).
pub fn decode_c2s_frame(bytes: &[u8]) -> Result<(String, Vec<MpValue>, Vec<u8>), ProtocolError> {
    if bytes.is_empty() {
        return Err(ProtocolError::EmptyFrame);
    }
    let mut reader = MpReader::new(bytes);
    let root = reader.read_value();
    if reader.is_err() {
        return Err(ProtocolError::Truncated);
    }
    let trailer = bytes[reader.pos()..].to_vec();
    let items = match root {
        MpValue::Array(v) => v,
        other => {
            return Err(ProtocolError::UnexpectedType {
                expected: "array",
                got: other.kind(),
            })
        }
    };
    if items.is_empty() {
        return Err(ProtocolError::InvalidPacket(
            "empty c2s packet array".to_string(),
        ));
    }
    let wire = items[0]
        .as_str()
        .ok_or_else(|| ProtocolError::UnexpectedType {
            expected: "str",
            got: items[0].kind(),
        })?
        .to_string();
    Ok((wire, items[1..].to_vec(), trailer))
}

/// Decode a raw binary S2C WebSocket frame into `(packet_id, args, trailing_bytes)`.
/// Supports BOTH symbolic MessagePack string IDs (`["k", ...]`) and numeric S2C opcodes
/// (`[0x08..=0x84, ...]` from `kr_services_ingame_sub_863ca0`).
pub fn decode_s2c_frame(bytes: &[u8]) -> Result<(S2cPacketId, Vec<MpValue>, Vec<u8>), ProtocolError> {
    if bytes.is_empty() {
        return Err(ProtocolError::EmptyFrame);
    }
    let mut reader = MpReader::new(bytes);
    let root = reader.read_value();
    if reader.is_err() {
        return Err(ProtocolError::Truncated);
    }
    let trailer = bytes[reader.pos()..].to_vec();
    let items = match root {
        MpValue::Array(v) => v,
        other => {
            return Err(ProtocolError::UnexpectedType {
                expected: "array",
                got: other.kind(),
            })
        }
    };
    if items.is_empty() {
        return Err(ProtocolError::InvalidPacket(
            "empty packet array".to_string(),
        ));
    }
    let id = match &items[0] {
        MpValue::Str(wire) => S2cPacketId::from_wire(wire),
        MpValue::Uint(n) if *n <= u64::from(u8::MAX) => S2cPacketId::from_numeric(*n as u8),
        MpValue::Int(n) if (0..=i64::from(u8::MAX)).contains(n) => {
            S2cPacketId::from_numeric(*n as u8)
        }
        other => {
            return Err(ProtocolError::UnexpectedType {
                expected: "str or u8 opcode",
                got: other.kind(),
            })
        }
    };
    Ok((id, items[1..].to_vec(), trailer))
}
