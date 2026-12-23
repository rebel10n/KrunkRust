// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-platform/src/abi.rs

// --- GENERATED TYPES BEGIN (from _meta/rust-types.json) ---

/// Placeholder type for unrecovered serde struct fields whose native Rust type is unknown.
pub type Unresolved = u64;

/// Recovered `RustVec` (`alloc::vec`, kind: `abi_struct`, confidence: `exact`, size: 24 bytes).
/// Source: linux-x64 ELF ABI (sub_B7E0E0, sub_8F4AE0, sub_6846C0)
/// Notes: Rust 1.99 Vec<T> layout: (cap, ptr, len) confirmed across every Vec allocation and growth check
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RustVec {
    pub cap: usize, // +0x0 (0)
    pub ptr: *mut u8, // +0x8 (8)
    pub len: usize, // +0x10 (16)
}
const _: () = assert!(core::mem::size_of::<RustVec>() == core::mem::size_of::<usize>() * 3);

/// Recovered `RustString` (`alloc::string`, kind: `abi_struct`, confidence: `exact`, size: 24 bytes).
/// Source: linux-x64 ELF ABI (sub_8BAB80, sub_8379A0, sub_8F4AE0)
/// Notes: Rust 1.99 String layout (wrapper over Vec<u8>); Option<String> uses cap == -1 (0xFFFFFFFFFFFFFFFF) niche
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RustString {
    pub cap: usize, // +0x0 (0)
    pub ptr: *mut u8, // +0x8 (8)
    pub len: usize, // +0x10 (16)
}
const _: () = assert!(core::mem::size_of::<RustString>() == core::mem::size_of::<usize>() * 3);

/// Recovered `RustSlice` (`core::slice`, kind: `abi_struct`, confidence: `exact`, size: 16 bytes).
/// Source: linux-x64 ELF .data.rel.ro
/// Notes: Rust fat pointer &[T] / &str
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RustSlice {
    pub ptr: *const u8, // +0x0 (0)
    pub len: usize, // +0x8 (8)
}
const _: () = assert!(core::mem::size_of::<RustSlice>() == core::mem::size_of::<usize>() * 2);

/// Recovered `RustPanicLocation` (`core::panic`, kind: `abi_struct`, confidence: `exact`, size: 24 bytes).
/// Source: linux-x64 ELF .data.rel.ro (3,302 kr-* instances)
/// Notes: core::panic::Location<'static>
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RustPanicLocation {
    pub file_ptr: *const u8, // +0x0 (0)
    pub file_len: usize, // +0x8 (8)
    pub line: u32, // +0x10 (16)
    pub col: u32, // +0x14 (20)
}
const _: () = assert!(core::mem::size_of::<RustPanicLocation>() == core::mem::size_of::<usize>() * 2 + 8);

// --- GENERATED TYPES END ---
