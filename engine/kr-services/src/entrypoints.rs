// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Decompiled function: sub_8bab80 at 0x8bab80 (4597B), crates/kr-services/src/entrypoints.rs:89
// Source path: crates/kr-services/src/entrypoints.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

use std::collections::BTreeMap;

/// Numeric payload inside the recovered tagged JSON value (`case 2` in `sub_8BAB80`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum JsonNumber {
    PosInt(u64),
    NegInt(i64),
    Float(f64),
}

impl JsonNumber {
    pub fn as_f64(self) -> f64 {
        match self {
            JsonNumber::PosInt(v) => v as f64,
            JsonNumber::NegInt(v) => v as f64,
            JsonNumber::Float(v) => v,
        }
    }
}

/// Tagged JSON value matching discriminants `0=Null, 1=Bool, 2=Number, 3=String, 4=Array, 5=Object`.
#[derive(Debug, Clone, PartialEq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Number(JsonNumber),
    String(String),
    Array(Vec<JsonValue>),
    Object(BTreeMap<String, JsonValue>),
}

#[derive(Debug, Default, Clone)]
pub struct EntrypointsContext {
    pub cancelled: bool,
    pub active: bool,
    pub campaign_enabled: bool,
    pub last_key_len: usize,
}

/// Hand-translated from Hex-Rays `sub_8BAB80` (`0x8bab80`, 4597B, `entrypoints.rs:89`),
/// wired to the ELF-pinned `EntrypointRequest` and `RustString` layouts.
/// Dispatches an entrypoint request: aborts if `cancelled`, checks `req.payload_tag == 0xFF`
/// (`Option::None` niche), inspects `req.key` (`ptr`/`len`) and `req.payload_tag`
/// (`0=Null, 1=Bool, 2=Number, 3=String, 4=Array, 5=Object`), and reports truthiness.
pub fn sub_8bab80<FOnCancel, FOnResult>(
    req: &EntrypointRequest,
    ctx: &mut EntrypointsContext,
    cancelled: bool,
    mut on_cancel: FOnCancel,
    mut on_result: FOnResult,
) where
    FOnCancel: FnMut(&mut EntrypointsContext),
    FOnResult: FnMut(&mut EntrypointsContext, bool),
{
    if !req.key.ptr.is_null() {
        ctx.last_key_len = req.key.len;
    }

    if cancelled {
        ctx.cancelled = true;
        on_cancel(ctx);
        return;
    }

    // `payload_tag == 0xFF` is the `Option::None` niche in `EntrypointRequest`.
    if req.payload_tag == 0xFF {
        ctx.active = false;
        on_result(ctx, false);
        return;
    }

    let truthy = match req.payload_tag {
        0 => false,                                     // Null
        1 => req.payload_flags != 0,                    // Bool
        2 => req.payload_arg != 0,                      // Number
        3 => req.payload_arg != 0,                      // String (non-empty len)
        4 => true,                                      // Array
        5 => {
            ctx.campaign_enabled = req.payload_flags != 0;
            true
        }
        _ => false,
    };

    ctx.active = truthy;
    on_result(ctx, truthy);
}

// --- GENERATED TYPES BEGIN (from _meta/rust-types.json) ---
use kr_platform::abi::RustString;

/// Recovered `EntrypointRequest` (`kr-services::entrypoints`, kind: `struct`, confidence: `offset-inferred`, size: 40 bytes).
/// Source: linux-x64 ELF sub_8BAB80 (crates/kr-services/src/entrypoints.rs:89)
/// Notes: First argument (a1) to sub_8BAB80; payload_tag == 0xFF is Option::None niche
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EntrypointRequest {
    pub key: RustString, // +0x0 (0) | Rust type: String
    pub payload_tag: u8, // +0x18 (24)
    pub payload_flags: u8, // +0x19 (25)
    pub _pad_0: [u8; 6], // +0x1a
    pub payload_arg: u64, // +0x20 (32)
}
#[cfg(target_pointer_width = "64")]
const _: () = assert!(core::mem::size_of::<EntrypointRequest>() == 40);

// --- GENERATED TYPES END ---
