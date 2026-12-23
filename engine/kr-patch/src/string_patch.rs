//! Safe in-place binary string patcher with SHA-256 verification and JSON reporting.

use crate::{elf, macho, pe};
use std::fmt;

/// Canonical rehosted frontend URL (`https://beta.krunk.io/`, 22 bytes - fits in-place
/// inside `https://beta.krunker.io/` (24 bytes at ELF `0x24bc6e3`)).
pub const DEFAULT_REHOST_FRONTEND_URL: &str = "https://beta.krunk.io/";

/// Known shipped frontend base URLs in `krunker-linux` (`IDA 0x7b0a90` + `.rodata`).
pub const KNOWN_FRONTEND_URLS: &[(&str, &str)] = &[
    ("https://beta.krunker.io/", "0x24bc6e3"),
    ("https://krunker.io/", "0x24bc094 / 0x27b35c6"),
    ("https://gamefrontend.svc.krunker.io", "0x24bc000 / 0x2899884"),
    ("https://gamefrontend.beta.krunker.io", "0x24bbfda / 0x28999a8"),
    ("https://assets.krunker.io/", "0x24aa742 / 0x2899b02"),
    ("https://assets.beta.krunker.io/", "0x24aa75c / 0x2899ae3"),
];

/// Known shipped server / API / WebSocket URLs in `krunker-linux`.
pub const KNOWN_SERVER_URLS: &[(&str, &str)] = &[
    ("https://matchmaker.krunker.io", "0x24bc224 / 0x28997d8"),
    ("https://matchmaker.beta.krunker.io", "0x24bc1e8 / 0x289990f"),
    ("https://api.krunker.io", "0x24bc241 / 0x25b6248 / 0x274fc1f / 0x28997fe"),
    ("https://api.beta.krunker.io", "0x24bc20c / 0x25b625f / 0x274fc36 / 0x2899934"),
    ("https://gapi.svc.krunker.io", "0x24bbf9e / 0x289981e"),
    ("https://gapi.beta.krunker.io", "0x24bbf81 / 0x2899950"),
    ("wss://event-bus.svc.krunker.io", "0x28998c7"),
    ("wss://event-bus.beta.krunker.io", "0x28999d0"),
];

/// Detected executable container format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryFormat {
    Elf64,
    PeCoff,
    MachO64,
}

impl BinaryFormat {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Elf64 => "elf64",
            Self::PeCoff => "pe",
            Self::MachO64 => "macho64",
        }
    }
}

/// Patch mode selecting the category of endpoint being rewritten.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatchMode {
    /// Rewrite game server / matchmaker / API endpoint string.
    ServerEndpoint,
    /// Rewrite frontend base URL / asset CDN string to point at a rehosted frontend.
    FrontendBase,
    /// Rewrite an arbitrary literal string.
    Custom,
}

impl PatchMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ServerEndpoint => "server",
            Self::FrontendBase => "frontend",
            Self::Custom => "custom",
        }
    }
}

/// Optional length-prefix patching mode for length-prefixed string literals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LengthPrefix {
    None,
    /// Patch a 1-byte unsigned length immediately preceding the string.
    U8Before,
    /// Patch a 4-byte little-endian u32 length immediately preceding the string.
    U32LeBefore,
}

/// Configuration for [`patch_binary`].
#[derive(Debug, Clone)]
pub struct PatchOptions {
    pub mode: PatchMode,
    pub original: String,
    pub replacement: String,
    pub expected_sha256: Option<String>,
    pub allow_grow: bool,
    pub length_prefix: LengthPrefix,
}

impl PatchOptions {
    pub fn new(mode: PatchMode, original: impl Into<String>, replacement: impl Into<String>) -> Self {
        Self {
            mode,
            original: original.into(),
            replacement: replacement.into(),
            expected_sha256: None,
            allow_grow: false,
            length_prefix: LengthPrefix::None,
        }
    }
}

/// Single patched byte offset inside the binary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatchSite {
    pub offset: usize,
    pub original_len: usize,
    pub replacement_len: usize,
}

/// JSON-serializable patch report emitted after a successful patch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatchReport {
    pub format: BinaryFormat,
    pub mode: PatchMode,
    pub original: String,
    pub replacement: String,
    pub sites: Vec<PatchSite>,
    pub sha256_before: String,
    pub sha256_after: String,
}

impl PatchReport {
    pub fn to_json(&self) -> String {
        let first_offset = self.sites.first().map(|s| s.offset).unwrap_or(0);
        let offsets: Vec<String> = self
            .sites
            .iter()
            .map(|s| format!("0x{:x}", s.offset))
            .collect();
        format!(
            "{{\"format\":\"{}\",\"mode\":\"{}\",\"offset\":{},\"offsets\":[{}],\"original\":\"{}\",\"replacement\":\"{}\",\"sha256_before\":\"{}\",\"sha256_after\":\"{}\"}}",
            self.format.as_str(),
            self.mode.as_str(),
            first_offset,
            offsets
                .iter()
                .map(|o| format!("\"{o}\""))
                .collect::<Vec<_>>()
                .join(","),
            escape_json(&self.original),
            escape_json(&self.replacement),
            self.sha256_before,
            self.sha256_after
        )
    }
}

/// Structured error with explicit CLI exit code mapping (2 = no match, 3 = refused).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatchError {
    /// Target string not found anywhere in the binary's parsed sections (exit code 2).
    NoMatch(String),
    /// Replacement is longer than original without relocation, or checksum/container invalid (exit code 3).
    Refused(String),
}

impl PatchError {
    pub fn exit_code(&self) -> i32 {
        match self {
            Self::NoMatch(_) => 2,
            Self::Refused(_) => 3,
        }
    }
}

impl fmt::Display for PatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoMatch(s) => write!(f, "no match: {s}"),
            Self::Refused(s) => write!(f, "refused: {s}"),
        }
    }
}

impl std::error::Error for PatchError {}

/// Detect whether `data` is ELF64, PE/COFF, or Mach-O 64-bit.
pub fn detect_format(data: &[u8]) -> Result<BinaryFormat, PatchError> {
    if elf::is_elf(data) {
        Ok(BinaryFormat::Elf64)
    } else if pe::is_pe(data) {
        Ok(BinaryFormat::PeCoff)
    } else if macho::is_macho64(data) {
        Ok(BinaryFormat::MachO64)
    } else {
        Err(PatchError::Refused(
            "unrecognized executable format (expected ELF64, PE/COFF, or Mach-O 64-bit)".into(),
        ))
    }
}

fn validate_container(format: BinaryFormat, data: &[u8]) -> Result<Vec<(usize, usize)>, PatchError> {
    match format {
        BinaryFormat::Elf64 => {
            let info = elf::parse_elf64(data).map_err(PatchError::Refused)?;
            if info.sections.is_empty() {
                Ok(vec![(0, data.len())])
            } else {
                Ok(info
                    .sections
                    .into_iter()
                    .map(|s| (s.offset, s.offset + s.size))
                    .collect())
            }
        }
        BinaryFormat::PeCoff => {
            let info = pe::parse_pe(data).map_err(PatchError::Refused)?;
            Ok(info
                .sections
                .into_iter()
                .map(|s| (s.raw_offset, s.raw_offset + s.raw_size))
                .collect())
        }
        BinaryFormat::MachO64 => {
            let info = macho::parse_macho64(data).map_err(PatchError::Refused)?;
            Ok(info
                .sections
                .into_iter()
                .map(|s| (s.offset, s.offset + s.size))
                .collect())
        }
    }
}

/// Patch all occurrences of `opts.original` inside `buf` in place, verifying container
/// structure before and after patching, and returning a [`PatchReport`].
pub fn patch_binary(buf: &mut [u8], opts: &PatchOptions) -> Result<PatchReport, PatchError> {
    if opts.original.is_empty() {
        return Err(PatchError::Refused("original string must not be empty".into()));
    }
    let orig_bytes = opts.original.as_bytes();
    let repl_bytes = opts.replacement.as_bytes();

    if repl_bytes.len() > orig_bytes.len() {
        if opts.allow_grow {
            return Err(PatchError::Refused(format!(
                "in-place grow from {} to {} bytes requires a section relocation pass not yet enabled for raw slice patching",
                orig_bytes.len(),
                repl_bytes.len()
            )));
        }
        return Err(PatchError::Refused(format!(
            "replacement ({} bytes) is longer than original ({} bytes); refusing to overwrite adjacent rodata",
            repl_bytes.len(),
            orig_bytes.len()
        )));
    }

    let sha256_before = sha256_hex(buf);
    if let Some(ref expected) = opts.expected_sha256 {
        if !expected.eq_ignore_ascii_case(&sha256_before) {
            return Err(PatchError::Refused(format!(
                "sha256 mismatch: expected {expected}, got {sha256_before}"
            )));
        }
    }

    let format = detect_format(buf)?;
    let ranges = validate_container(format, buf)?;

    let mut sites = Vec::new();
    for (start, end) in ranges {
        let mut cursor = start;
        while cursor + orig_bytes.len() <= end {
            if let Some(rel) = find_subslice(&buf[cursor..end], orig_bytes) {
                let abs = cursor + rel;
                sites.push(PatchSite {
                    offset: abs,
                    original_len: orig_bytes.len(),
                    replacement_len: repl_bytes.len(),
                });
                cursor = abs + orig_bytes.len();
            } else {
                break;
            }
        }
    }

    if sites.is_empty() {
        return Err(PatchError::NoMatch(format!(
            "string {:?} not found in {} sections",
            opts.original,
            format.as_str()
        )));
    }

    for site in &sites {
        // Patch optional preceding length prefix
        match opts.length_prefix {
            LengthPrefix::None => {}
            LengthPrefix::U8Before => {
                if site.offset >= 1 && buf[site.offset - 1] as usize == orig_bytes.len() {
                    buf[site.offset - 1] = repl_bytes.len() as u8;
                }
            }
            LengthPrefix::U32LeBefore => {
                if site.offset >= 4 {
                    let prev = u32::from_le_bytes([
                        buf[site.offset - 4],
                        buf[site.offset - 3],
                        buf[site.offset - 2],
                        buf[site.offset - 1],
                    ]) as usize;
                    if prev == orig_bytes.len() {
                        let new_len = (repl_bytes.len() as u32).to_le_bytes();
                        buf[site.offset - 4..site.offset].copy_from_slice(&new_len);
                    }
                }
            }
        }

        // Write replacement and zero-pad remainder
        buf[site.offset..site.offset + repl_bytes.len()].copy_from_slice(repl_bytes);
        for b in &mut buf[site.offset + repl_bytes.len()..site.offset + orig_bytes.len()] {
            *b = 0;
        }
    }

    // Re-parse container after patching to guarantee structural integrity
    validate_container(format, buf)?;
    let sha256_after = sha256_hex(buf);

    Ok(PatchReport {
        format,
        mode: opts.mode,
        original: opts.original.clone(),
        replacement: opts.replacement.clone(),
        sites,
        sha256_before,
        sha256_after,
    })
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return None;
    }
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn escape_json(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Pure-Rust SHA-256 (FIPS 180-4) hex digest.
pub fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];

    let bit_len = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    let mut w = [0u32; 64];
    for chunk in msg.chunks_exact(64) {
        for (i, word) in chunk.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut hex = String::with_capacity(64);
    for word in h {
        hex.push_str(&format!("{word:08x}"));
    }
    hex
}
