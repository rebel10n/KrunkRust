//! Pure-`std` `KRSNAP01` boot-asset snapshot container format, zero-copy reader, and builder.

use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Exact 8-byte magic header for `KRSNAP01` snapshots.
pub const MAGIC: [u8; 8] = *b"KRSNAP01";
/// Current container format version.
pub const FORMAT_VERSION: u32 = 1;
/// Fixed header size in bytes (before `build_id`).
pub const HEADER_SIZE: usize = 56;
/// Maximum allowed `build_id` byte length.
pub const MAX_BUILD_ID_LEN: usize = 128;
/// Fixed per-entry prefix size: `path_len(2) + content_type_len(2) + offset(8) + length(8) + sha256(32)`.
pub const ENTRY_FIXED_SIZE: usize = 52;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SnapshotError {
    Truncated(&'static str),
    BadMagic([u8; 8]),
    UnsupportedVersion(u32),
    InvalidBuildId,
    InvalidOffsets,
    InvalidUtf8(&'static str),
    OutOfBounds { path: String },
    ChecksumMismatch { path: String },
    Io(String),
}

impl fmt::Display for SnapshotError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncated(ctx) => write!(f, "snapshot truncated while reading {ctx}"),
            Self::BadMagic(m) => write!(f, "invalid snapshot magic: {m:?}"),
            Self::UnsupportedVersion(v) => write!(f, "unsupported snapshot version: {v}"),
            Self::InvalidBuildId => write!(f, "invalid build_id in snapshot header"),
            Self::InvalidOffsets => write!(f, "inconsistent table/payload offsets in snapshot header"),
            Self::InvalidUtf8(field) => write!(f, "invalid UTF-8 in {field}"),
            Self::OutOfBounds { path } => write!(f, "asset payload out of bounds: {path}"),
            Self::ChecksumMismatch { path } => write!(f, "SHA-256 mismatch for asset: {path}"),
            Self::Io(msg) => write!(f, "I/O error: {msg}"),
        }
    }
}

impl std::error::Error for SnapshotError {}

impl From<io::Error> for SnapshotError {
    fn from(e: io::Error) -> Self {
        Self::Io(e.to_string())
    }
}

/// Decoded `KRSNAP01` header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnapshotHeader {
    pub version: u32,
    pub flags: u32,
    pub build_id: String,
    pub asset_count: u32,
    pub table_offset: u64,
    pub payload_offset: u64,
    pub payload_len: u64,
    pub created_unix_s: u64,
}

/// Decoded per-asset entry metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnapshotEntry {
    pub path: String,
    pub content_type: String,
    pub offset: u64,
    pub length: u64,
    pub sha256: [u8; 32],
}

impl SnapshotEntry {
    pub fn sha256_hex(&self) -> String {
        hex_lower(&self.sha256)
    }
}

/// Zero-copy reader over a `KRSNAP01` byte slice.
#[derive(Debug)]
pub struct SnapshotReader<'a> {
    data: &'a [u8],
    header: SnapshotHeader,
    entries: Vec<SnapshotEntry>,
}

impl<'a> SnapshotReader<'a> {
    /// Parse a `KRSNAP01` buffer and validate header + entry table bounds.
    pub fn parse(data: &'a [u8]) -> Result<Self, SnapshotError> {
        if data.len() < HEADER_SIZE {
            return Err(SnapshotError::Truncated("header"));
        }
        let mut magic = [0u8; 8];
        magic.copy_from_slice(&data[0..8]);
        if magic != MAGIC {
            return Err(SnapshotError::BadMagic(magic));
        }

        let version = read_u32_le(data, 8)?;
        if version != FORMAT_VERSION {
            return Err(SnapshotError::UnsupportedVersion(version));
        }
        let flags = read_u32_le(data, 12)?;
        let build_id_len = read_u32_le(data, 16)? as usize;
        let asset_count = read_u32_le(data, 20)?;
        let table_offset = read_u64_le(data, 24)?;
        let payload_offset = read_u64_le(data, 32)?;
        let payload_len = read_u64_le(data, 40)?;
        let created_unix_s = read_u64_le(data, 48)?;

        if build_id_len == 0 || build_id_len > MAX_BUILD_ID_LEN {
            return Err(SnapshotError::InvalidBuildId);
        }
        let build_id_end = HEADER_SIZE
            .checked_add(build_id_len)
            .ok_or(SnapshotError::InvalidBuildId)?;
        if build_id_end > data.len() {
            return Err(SnapshotError::Truncated("build_id"));
        }
        let build_id = std::str::from_utf8(&data[HEADER_SIZE..build_id_end])
            .map_err(|_| SnapshotError::InvalidUtf8("build_id"))?
            .to_string();

        if table_offset as usize != build_id_end {
            return Err(SnapshotError::InvalidOffsets);
        }
        let total_expected = payload_offset
            .checked_add(payload_len)
            .ok_or(SnapshotError::InvalidOffsets)?;
        if payload_offset < table_offset || total_expected as usize != data.len() {
            return Err(SnapshotError::InvalidOffsets);
        }

        let mut cursor = table_offset as usize;
        let payload_start = payload_offset as usize;
        let mut entries = Vec::with_capacity(asset_count as usize);

        for _ in 0..asset_count {
            if cursor + ENTRY_FIXED_SIZE > payload_start {
                return Err(SnapshotError::Truncated("entry_fixed"));
            }
            let path_len = read_u16_le(data, cursor)? as usize;
            let ct_len = read_u16_le(data, cursor + 2)? as usize;
            let offset = read_u64_le(data, cursor + 4)?;
            let length = read_u64_le(data, cursor + 12)?;
            let mut sha256 = [0u8; 32];
            sha256.copy_from_slice(&data[cursor + 20..cursor + 52]);
            cursor += ENTRY_FIXED_SIZE;

            let strings_end = cursor
                .checked_add(path_len)
                .and_then(|v| v.checked_add(ct_len))
                .ok_or(SnapshotError::Truncated("entry_strings"))?;
            if strings_end > payload_start {
                return Err(SnapshotError::Truncated("entry_strings"));
            }

            let path = std::str::from_utf8(&data[cursor..cursor + path_len])
                .map_err(|_| SnapshotError::InvalidUtf8("entry.path"))?
                .to_string();
            cursor += path_len;
            let content_type = std::str::from_utf8(&data[cursor..cursor + ct_len])
                .map_err(|_| SnapshotError::InvalidUtf8("entry.content_type"))?
                .to_string();
            cursor += ct_len;

            let rel_end = offset
                .checked_add(length)
                .ok_or_else(|| SnapshotError::OutOfBounds { path: path.clone() })?;
            if rel_end > payload_len {
                return Err(SnapshotError::OutOfBounds { path });
            }

            entries.push(SnapshotEntry {
                path,
                content_type,
                offset,
                length,
                sha256,
            });
        }

        if cursor != payload_start {
            return Err(SnapshotError::InvalidOffsets);
        }

        Ok(Self {
            data,
            header: SnapshotHeader {
                version,
                flags,
                build_id,
                asset_count,
                table_offset,
                payload_offset,
                payload_len,
                created_unix_s,
            },
            entries,
        })
    }

    pub fn header(&self) -> &SnapshotHeader {
        &self.header
    }

    pub fn entries(&self) -> &[SnapshotEntry] {
        &self.entries
    }

    /// Look up an asset entry by normalized relative path (leading `/` is stripped if present).
    pub fn get(&self, path: &str) -> Option<(&SnapshotEntry, &'a [u8])> {
        let key = path.strip_prefix('/').unwrap_or(path);
        let idx = self
            .entries
            .binary_search_by(|e| e.path.as_str().cmp(key))
            .ok()?;
        let entry = &self.entries[idx];
        Some((entry, self.payload(entry)))
    }

    /// Return the zero-copy raw payload slice for a parsed entry.
    pub fn payload(&self, entry: &SnapshotEntry) -> &'a [u8] {
        let start = (self.header.payload_offset + entry.offset) as usize;
        let end = start + (entry.length as usize);
        &self.data[start..end]
    }

    /// Verify the SHA-256 digest of a single entry.
    pub fn verify_entry(&self, entry: &SnapshotEntry) -> bool {
        sha256_bytes(self.payload(entry)) == entry.sha256
    }

    /// Verify every entry's SHA-256 digest in the snapshot.
    pub fn verify_all(&self) -> Result<(), SnapshotError> {
        for entry in &self.entries {
            if !self.verify_entry(entry) {
                return Err(SnapshotError::ChecksumMismatch {
                    path: entry.path.clone(),
                });
            }
        }
        Ok(())
    }
}

struct PendingAsset {
    path: String,
    content_type: String,
    bytes: Vec<u8>,
}

/// Builder that packs assets into a `KRSNAP01` container.
pub struct SnapshotBuilder {
    build_id: String,
    created_unix_s: u64,
    assets: Vec<PendingAsset>,
}

/// Summary returned after writing a snapshot file.
#[derive(Debug, Clone)]
pub struct BuildReport {
    pub build_id: String,
    pub asset_count: usize,
    pub byte_size: u64,
    pub sha256_hex: String,
}

impl SnapshotBuilder {
    pub fn new(build_id: impl Into<String>) -> Self {
        Self {
            build_id: build_id.into(),
            created_unix_s: 0,
            assets: Vec::new(),
        }
    }

    pub fn with_timestamp(mut self, created_unix_s: u64) -> Self {
        self.created_unix_s = created_unix_s;
        self
    }

    /// Add one asset from raw bytes. Path is normalized to POSIX relative (no leading `/`).
    pub fn add_bytes(
        &mut self,
        path: impl Into<String>,
        content_type: impl Into<String>,
        bytes: Vec<u8>,
    ) {
        let raw = path.into().replace('\\', "/");
        let norm = raw.trim_start_matches('/').to_string();
        self.assets.push(PendingAsset {
            path: norm,
            content_type: content_type.into(),
            bytes,
        });
    }

    /// Recursively add all regular files from `root_dir`, skipping relative paths matching any prefix in `exclude_prefixes`.
    pub fn add_directory(
        &mut self,
        root_dir: &Path,
        exclude_prefixes: &[&str],
    ) -> Result<usize, SnapshotError> {
        let mut files = Vec::new();
        collect_files_recursive(root_dir, root_dir, exclude_prefixes, &mut files)?;
        files.sort();
        let count = files.len();
        for (rel, full) in files {
            let bytes = fs::read(&full)?;
            let ct = content_type_for_path(&rel).to_string();
            self.add_bytes(rel, ct, bytes);
        }
        Ok(count)
    }

    /// Encode the complete `KRSNAP01` container into memory.
    pub fn build_vec(mut self) -> Result<(Vec<u8>, BuildReport), SnapshotError> {
        if self.build_id.is_empty() || self.build_id.len() > MAX_BUILD_ID_LEN {
            return Err(SnapshotError::InvalidBuildId);
        }
        self.assets.sort_by(|a, b| a.path.cmp(&b.path));

        let build_id_bytes = self.build_id.as_bytes();
        let table_offset = (HEADER_SIZE + build_id_bytes.len()) as u64;

        let mut table_len: u64 = 0;
        let mut payload_len: u64 = 0;
        let mut entries = Vec::with_capacity(self.assets.len());
        let mut unique_payloads: Vec<usize> = Vec::new();
        let mut dedup: HashMap<([u8; 32], u64), u64> = HashMap::new();

        for (idx, asset) in self.assets.iter().enumerate() {
            if asset.path.len() > u16::MAX as usize || asset.content_type.len() > u16::MAX as usize {
                return Err(SnapshotError::InvalidOffsets);
            }
            let sha256 = sha256_bytes(&asset.bytes);
            let length = asset.bytes.len() as u64;
            let offset = if let Some(&existing_offset) = dedup.get(&(sha256, length)) {
                existing_offset
            } else {
                let off = payload_len;
                payload_len = payload_len
                    .checked_add(length)
                    .ok_or(SnapshotError::InvalidOffsets)?;
                dedup.insert((sha256, length), off);
                unique_payloads.push(idx);
                off
            };
            table_len += (ENTRY_FIXED_SIZE + asset.path.len() + asset.content_type.len()) as u64;
            entries.push(SnapshotEntry {
                path: asset.path.clone(),
                content_type: asset.content_type.clone(),
                offset,
                length,
                sha256,
            });
        }

        let payload_offset = table_offset
            .checked_add(table_len)
            .ok_or(SnapshotError::InvalidOffsets)?;
        let total_len = payload_offset
            .checked_add(payload_len)
            .ok_or(SnapshotError::InvalidOffsets)?;

        let mut out = Vec::with_capacity(total_len as usize);
        // Header (56 bytes)
        out.extend_from_slice(&MAGIC);
        out.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes()); // flags
        out.extend_from_slice(&(build_id_bytes.len() as u32).to_le_bytes());
        out.extend_from_slice(&(entries.len() as u32).to_le_bytes());
        out.extend_from_slice(&table_offset.to_le_bytes());
        out.extend_from_slice(&payload_offset.to_le_bytes());
        out.extend_from_slice(&payload_len.to_le_bytes());
        out.extend_from_slice(&self.created_unix_s.to_le_bytes());
        // Build ID
        out.extend_from_slice(build_id_bytes);
        // Entry table
        for e in &entries {
            out.extend_from_slice(&(e.path.len() as u16).to_le_bytes());
            out.extend_from_slice(&(e.content_type.len() as u16).to_le_bytes());
            out.extend_from_slice(&e.offset.to_le_bytes());
            out.extend_from_slice(&e.length.to_le_bytes());
            out.extend_from_slice(&e.sha256);
            out.extend_from_slice(e.path.as_bytes());
            out.extend_from_slice(e.content_type.as_bytes());
        }
        // Contiguous deduplicated payload blob
        for idx in unique_payloads {
            out.extend_from_slice(&self.assets[idx].bytes);
        }

        debug_assert_eq!(out.len() as u64, total_len);
        let file_sha = sha256_bytes(&out);
        let report = BuildReport {
            build_id: self.build_id,
            asset_count: entries.len(),
            byte_size: total_len,
            sha256_hex: hex_lower(&file_sha),
        };
        Ok((out, report))
    }

    /// Encode and atomically write the `KRSNAP01` file to `out_path`.
    pub fn write_to_file(self, out_path: &Path) -> Result<BuildReport, SnapshotError> {
        let (bytes, report) = self.build_vec()?;
        if let Some(parent) = out_path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let tmp_path = out_path.with_extension("snap.tmp");
        {
            let mut f = fs::File::create(&tmp_path)?;
            f.write_all(&bytes)?;
            f.sync_all()?;
        }
        fs::rename(&tmp_path, out_path)?;
        Ok(report)
    }
}

fn collect_files_recursive(
    root: &Path,
    dir: &Path,
    exclude_prefixes: &[&str],
    out: &mut Vec<(String, PathBuf)>,
) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let meta = fs::metadata(&path)?;
        let rel = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        if exclude_prefixes
            .iter()
            .any(|p| rel == *p || rel.starts_with(&format!("{p}/")))
        {
            continue;
        }
        if meta.is_dir() {
            collect_files_recursive(root, &path, exclude_prefixes, out)?;
        } else if meta.is_file() {
            out.push((rel, path));
        }
    }
    Ok(())
}

/// Infer MIME content-type from file extension.
pub fn content_type_for_path(path: &str) -> &'static str {
    let lower = path.to_ascii_lowercase();
    if let Some((_, ext)) = lower.rsplit_once('.') {
        match ext {
            "wasm" => "application/wasm",
            "js" | "mjs" | "cjs" => "application/javascript; charset=utf-8",
            "html" | "htm" => "text/html; charset=utf-8",
            "css" | "kst" => "text/css; charset=utf-8",
            "json" => "application/json; charset=utf-8",
            "jsonpack" => "text/plain; charset=utf-8",
            "png" => "image/png",
            "webp" => "image/webp",
            "jpg" | "jpeg" => "image/jpeg",
            "gif" => "image/gif",
            "svg" => "image/svg+xml",
            "ico" => "image/x-icon",
            "woff2" => "font/woff2",
            "woff" => "font/woff",
            "ttf" => "font/ttf",
            "otf" => "font/otf",
            "mp3" => "audio/mpeg",
            "ogg" => "audio/ogg",
            "wav" => "audio/wav",
            "glb" => "model/gltf-binary",
            "gltf" => "model/gltf+json",
            "obj" => "text/plain; charset=utf-8",
            "txt" | "tsv" | "md" => "text/plain; charset=utf-8",
            "xml" => "application/xml; charset=utf-8",
            "snap" => "application/octet-stream",
            _ => "application/octet-stream",
        }
    } else {
        "application/octet-stream"
    }
}

fn read_u16_le(data: &[u8], off: usize) -> Result<u16, SnapshotError> {
    let slice: [u8; 2] = data
        .get(off..off + 2)
        .ok_or(SnapshotError::Truncated("u16"))?
        .try_into()
        .map_err(|_| SnapshotError::Truncated("u16"))?;
    Ok(u16::from_le_bytes(slice))
}

fn read_u32_le(data: &[u8], off: usize) -> Result<u32, SnapshotError> {
    let slice: [u8; 4] = data
        .get(off..off + 4)
        .ok_or(SnapshotError::Truncated("u32"))?
        .try_into()
        .map_err(|_| SnapshotError::Truncated("u32"))?;
    Ok(u32::from_le_bytes(slice))
}

fn read_u64_le(data: &[u8], off: usize) -> Result<u64, SnapshotError> {
    let slice: [u8; 8] = data
        .get(off..off + 8)
        .ok_or(SnapshotError::Truncated("u64"))?
        .try_into()
        .map_err(|_| SnapshotError::Truncated("u64"))?;
    Ok(u64::from_le_bytes(slice))
}

/// Lowercase 64-character hex string for a 32-byte digest.
pub fn hex_lower(bytes: &[u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(64);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

/// Pure-`std` FIPS 180-4 SHA-256 returning lowercase hex.
pub fn sha256_hex(data: &[u8]) -> String {
    hex_lower(&sha256_bytes(data))
}

/// Pure-`std` FIPS 180-4 SHA-256 returning raw 32 bytes.
pub fn sha256_bytes(data: &[u8]) -> [u8; 32] {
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
    let mut full_chunks = data.chunks_exact(64);
    for chunk in &mut full_chunks {
        compress_block(&mut h, chunk, &K);
    }

    let rem = full_chunks.remainder();
    let mut tail = [0u8; 128];
    tail[..rem.len()].copy_from_slice(rem);
    tail[rem.len()] = 0x80;
    let pad_len = if rem.len() < 56 { 64 } else { 128 };
    tail[pad_len - 8..pad_len].copy_from_slice(&bit_len.to_be_bytes());
    compress_block(&mut h, &tail[..64], &K);
    if pad_len == 128 {
        compress_block(&mut h, &tail[64..128], &K);
    }

    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        out[4 * i..4 * i + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

#[inline]
fn compress_block(h: &mut [u32; 8], chunk: &[u8], k: &[u32; 64]) {
    let mut w = [0u32; 64];
    for i in 0..16 {
        w[i] = u32::from_be_bytes([
            chunk[4 * i],
            chunk[4 * i + 1],
            chunk[4 * i + 2],
            chunk[4 * i + 3],
        ]);
    }
    for i in 16..64 {
        let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
        let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
        w[i] = w[i - 16]
            .wrapping_add(s0)
            .wrapping_add(w[i - 7])
            .wrapping_add(s1);
    }

    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = *h;
    for i in 0..64 {
        let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let ch = (e & f) ^ ((!e) & g);
        let temp1 = hh
            .wrapping_add(s1)
            .wrapping_add(ch)
            .wrapping_add(k[i])
            .wrapping_add(w[i]);
        let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let maj = (a & b) ^ (a & c) ^ (b & c);
        let temp2 = s0.wrapping_add(maj);

        hh = g;
        g = f;
        f = e;
        e = d.wrapping_add(temp1);
        d = c;
        c = b;
        b = a;
        a = temp1.wrapping_add(temp2);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_matches_nist_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn round_trip_encode_decode_and_verify() {
        let mut b = SnapshotBuilder::new("3262787acff73bc4").with_timestamp(1798012345);
        b.add_bytes(
            "pkg-gl/kr_app_bg-7257fffe446c.wasm",
            "application/wasm",
            vec![0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00],
        );
        b.add_bytes(
            "index.html",
            "text/html; charset=utf-8",
            b"<!doctype html>".to_vec(),
        );
        let (buf, report) = b.build_vec().expect("build");
        assert_eq!(report.asset_count, 2);
        assert_eq!(report.byte_size as usize, buf.len());

        let reader = SnapshotReader::parse(&buf).expect("parse");
        assert_eq!(reader.header().version, FORMAT_VERSION);
        assert_eq!(reader.header().build_id, "3262787acff73bc4");
        assert_eq!(reader.header().asset_count, 2);
        assert_eq!(reader.header().created_unix_s, 1798012345);
        reader.verify_all().expect("verify_all");

        let (entry, payload) = reader.get("/index.html").expect("get index.html");
        assert_eq!(entry.content_type, "text/html; charset=utf-8");
        assert_eq!(payload, b"<!doctype html>");

        let (wasm_entry, wasm_bytes) = reader
            .get("pkg-gl/kr_app_bg-7257fffe446c.wasm")
            .expect("get wasm");
        assert_eq!(wasm_entry.content_type, "application/wasm");
        assert_eq!(wasm_bytes.len(), 8);
    }

    #[test]
    fn detects_corrupted_payload() {
        let mut b = SnapshotBuilder::new("deadbeef");
        b.add_bytes("a.txt", "text/plain; charset=utf-8", b"hello world".to_vec());
        let (mut buf, _) = b.build_vec().expect("build");
        let last = buf.len() - 1;
        buf[last] ^= 0xff;
        let reader = SnapshotReader::parse(&buf).expect("parse");
        assert!(matches!(
            reader.verify_all(),
            Err(SnapshotError::ChecksumMismatch { .. })
        ));
    }
}
