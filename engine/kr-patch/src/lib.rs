//! Safe cross-platform binary string patcher for Krunker builds (ELF, PE/COFF, Mach-O).
//!
//! Exit code contract:
//! - `0`: patched and post-patch container verification succeeded
//! - `2`: target string not found (no match)
//! - `3`: refused (replacement longer than original without relocation, checksum mismatch, or invalid binary)

pub mod elf;
pub mod macho;
pub mod pe;
pub mod string_patch;

pub use string_patch::{
    detect_format, patch_binary, sha256_hex, BinaryFormat, PatchError, PatchMode, PatchOptions,
    PatchReport, PatchSite, KNOWN_FRONTEND_URLS, KNOWN_SERVER_URLS,
};
