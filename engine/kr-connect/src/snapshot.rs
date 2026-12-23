//! Zero-copy `KRSNAP01` snapshot container reader and [`DiskCache`] hydrator.
//!
//! Byte-for-byte compatible with Subagent E's `crates/kr-snapshot` (`KRSNAP01`, v1,
//! 56-byte fixed header + `build_id`, sorted 52-byte fixed entry table + UTF-8
//! path/content_type, single contiguous payload blob with per-entry SHA-256).
//!
//! Replaces the shipped `IDA 0x796500` boot-asset sequence (up to 60 per-asset HTTP
//! requests + 6,000 ms flush timer + `kro_boot_assets` storage key) with ONE snapshot
//! fetch that hydrates the entire local persistent cache.

use crate::cache::{
    hex_lower, sha256_bytes, DiskCache, DEFAULT_DATA_MAX_AGE_S, IMMUTABLE_MAX_AGE_S,
};
use flate2::read::GzDecoder;
use std::fmt;
use std::io::{self, Read};

/// Decompress gzip-wrapped bytes (`1f 8b` magic) if needed, returning uncompressed `KRSNAP01` bytes.
pub fn maybe_gunzip_snapshot(raw: &[u8]) -> Result<Vec<u8>, SnapReadError> {
    if raw.len() >= 2 && raw[0] == 0x1f && raw[1] == 0x8b {
        let mut dec = GzDecoder::new(raw);
        let mut out = Vec::new();
        dec.read_to_end(&mut out)?;
        Ok(out)
    } else {
        Ok(raw.to_vec())
    }
}

pub const KRSNAP_MAGIC: [u8; 8] = *b"KRSNAP01";
pub const KRSNAP_VERSION: u32 = 1;
pub const KRSNAP_HEADER_SIZE: usize = 56;
pub const KRSNAP_ENTRY_FIXED_SIZE: usize = 52;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SnapReadError {
    Truncated(&'static str),
    BadMagic([u8; 8]),
    UnsupportedVersion(u32),
    InvalidOffsets,
    InvalidUtf8(&'static str),
    ChecksumMismatch(String),
    Io(String),
}

impl fmt::Display for SnapReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncated(s) => write!(f, "snapshot truncated at {s}"),
            Self::BadMagic(m) => write!(f, "bad snapshot magic: {m:?}"),
            Self::UnsupportedVersion(v) => write!(f, "unsupported snapshot version {v}"),
            Self::InvalidOffsets => write!(f, "invalid snapshot table/payload offsets"),
            Self::InvalidUtf8(s) => write!(f, "invalid utf-8 in {s}"),
            Self::ChecksumMismatch(p) => write!(f, "sha256 mismatch for snapshot asset {p}"),
            Self::Io(s) => write!(f, "io error: {s}"),
        }
    }
}

impl std::error::Error for SnapReadError {}

impl From<io::Error> for SnapReadError {
    fn from(e: io::Error) -> Self {
        Self::Io(e.to_string())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnapHeader {
    pub version: u32,
    pub flags: u32,
    pub build_id: String,
    pub asset_count: u32,
    pub table_offset: u64,
    pub payload_offset: u64,
    pub payload_len: u64,
    pub created_unix_s: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnapEntry {
    pub path: String,
    pub content_type: String,
    pub offset: u64,
    pub length: u64,
    pub sha256: [u8; 32],
}

/// Zero-copy `KRSNAP01` reader.
#[derive(Debug)]
pub struct SnapReader<'a> {
    data: &'a [u8],
    pub header: SnapHeader,
    pub entries: Vec<SnapEntry>,
}

impl<'a> SnapReader<'a> {
    pub fn parse(data: &'a [u8]) -> Result<Self, SnapReadError> {
        if data.len() < KRSNAP_HEADER_SIZE {
            return Err(SnapReadError::Truncated("header"));
        }
        let mut magic = [0u8; 8];
        magic.copy_from_slice(&data[0..8]);
        if magic != KRSNAP_MAGIC {
            return Err(SnapReadError::BadMagic(magic));
        }
        let version = u32::from_le_bytes([data[8], data[9], data[10], data[11]]);
        if version != KRSNAP_VERSION {
            return Err(SnapReadError::UnsupportedVersion(version));
        }
        let flags = u32::from_le_bytes([data[12], data[13], data[14], data[15]]);
        let build_id_len = u32::from_le_bytes([data[16], data[17], data[18], data[19]]) as usize;
        let asset_count = u32::from_le_bytes([data[20], data[21], data[22], data[23]]);
        let table_offset = u64::from_le_bytes(data[24..32].try_into().unwrap());
        let payload_offset = u64::from_le_bytes(data[32..40].try_into().unwrap());
        let payload_len = u64::from_le_bytes(data[40..48].try_into().unwrap());
        let created_unix_s = u64::from_le_bytes(data[48..56].try_into().unwrap());

        let build_id_end = KRSNAP_HEADER_SIZE + build_id_len;
        if build_id_len == 0 || build_id_end > data.len() {
            return Err(SnapReadError::Truncated("build_id"));
        }
        let build_id = std::str::from_utf8(&data[KRSNAP_HEADER_SIZE..build_id_end])
            .map_err(|_| SnapReadError::InvalidUtf8("build_id"))?
            .to_string();

        if table_offset as usize != build_id_end
            || payload_offset < table_offset
            || (payload_offset + payload_len) as usize != data.len()
        {
            return Err(SnapReadError::InvalidOffsets);
        }

        let mut cursor = table_offset as usize;
        let payload_start = payload_offset as usize;
        let mut entries = Vec::with_capacity(asset_count as usize);
        for _ in 0..asset_count {
            if cursor + KRSNAP_ENTRY_FIXED_SIZE > payload_start {
                return Err(SnapReadError::Truncated("entry_fixed"));
            }
            let path_len = u16::from_le_bytes([data[cursor], data[cursor + 1]]) as usize;
            let ct_len = u16::from_le_bytes([data[cursor + 2], data[cursor + 3]]) as usize;
            let offset = u64::from_le_bytes(data[cursor + 4..cursor + 12].try_into().unwrap());
            let length = u64::from_le_bytes(data[cursor + 12..cursor + 20].try_into().unwrap());
            let mut sha256 = [0u8; 32];
            sha256.copy_from_slice(&data[cursor + 20..cursor + 52]);
            cursor += KRSNAP_ENTRY_FIXED_SIZE;

            if cursor + path_len + ct_len > payload_start {
                return Err(SnapReadError::Truncated("entry_strings"));
            }
            let path = std::str::from_utf8(&data[cursor..cursor + path_len])
                .map_err(|_| SnapReadError::InvalidUtf8("path"))?
                .to_string();
            cursor += path_len;
            let content_type = std::str::from_utf8(&data[cursor..cursor + ct_len])
                .map_err(|_| SnapReadError::InvalidUtf8("content_type"))?
                .to_string();
            cursor += ct_len;

            if offset + length > payload_len {
                return Err(SnapReadError::InvalidOffsets);
            }
            entries.push(SnapEntry {
                path,
                content_type,
                offset,
                length,
                sha256,
            });
        }
        if cursor != payload_start {
            return Err(SnapReadError::InvalidOffsets);
        }

        Ok(Self {
            data,
            header: SnapHeader {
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

    pub fn payload(&self, entry: &SnapEntry) -> &'a [u8] {
        let start = (self.header.payload_offset + entry.offset) as usize;
        let end = start + (entry.length as usize);
        &self.data[start..end]
    }

    pub fn get(&self, path: &str) -> Option<(&SnapEntry, &'a [u8])> {
        let key = path.strip_prefix('/').unwrap_or(path);
        let idx = self
            .entries
            .binary_search_by(|e| e.path.as_str().cmp(key))
            .ok()?;
        let entry = &self.entries[idx];
        Some((entry, self.payload(entry)))
    }
}

/// Summary of hydrating a [`DiskCache`] from a `KRSNAP01` snapshot container.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HydrationReport {
    pub build_id: String,
    pub assets_hydrated: usize,
    pub total_payload_bytes: u64,
}

/// Hydrate a [`DiskCache`] from a `KRSNAP01` snapshot, verifying every entry's SHA-256
/// when `verify_sha256` is true, and flushing `index.tsv` once at the end.
pub fn hydrate_cache_from_snapshot(
    cache: &mut DiskCache,
    snap: &SnapReader<'_>,
    now_unix_s: u64,
    verify_sha256: bool,
) -> Result<HydrationReport, SnapReadError> {
    let mut total_bytes = 0u64;
    for entry in &snap.entries {
        let payload = snap.payload(entry);
        if verify_sha256 && sha256_bytes(payload) != entry.sha256 {
            return Err(SnapReadError::ChecksumMismatch(entry.path.clone()));
        }
        let key = format!("/{}", entry.path.trim_start_matches('/'));
        let is_immutable = key.starts_with("/builds/") || key.starts_with("/snapshot/");
        let max_age_s = if is_immutable {
            IMMUTABLE_MAX_AGE_S
        } else {
            DEFAULT_DATA_MAX_AGE_S
        };
        cache.put_deferred(
            key,
            payload,
            hex_lower(&entry.sha256),
            max_age_s,
            is_immutable,
            entry.content_type.clone(),
            now_unix_s,
        )?;
        total_bytes += entry.length;
    }
    cache.flush_index()?;
    Ok(HydrationReport {
        build_id: snap.header.build_id.clone(),
        assets_hydrated: snap.entries.len(),
        total_payload_bytes: total_bytes,
    })
}

/// Complete boot-sequence replacement for `IDA 0x796500` (which issued up to 60 per-asset
/// HTTP requests + 6,000 ms flush timer + `kro_boot_assets`).
///
/// Fetches `/snapshot/<build_id>.snap` ONCE via `DiskCache::fetch_http_plain` (`Accept-Encoding: gzip`),
/// verifies `sha256(uncompressed) == ETag`, and hydrates all assets into the persistent `DiskCache`.
/// Subsequent warm boots issue **0** network requests.
pub fn boot_hydrate_from_snapshot_http(
    cache: &mut DiskCache,
    host: &str,
    port: u16,
    build_id: &str,
    now_unix_s: u64,
    verify_sha256: bool,
) -> Result<(crate::cache::CachedFetchResult, HydrationReport), SnapReadError> {
    let snap_path = format!("/snapshot/{build_id}.snap");
    let fetch = cache.fetch_http_plain(
        host,
        port,
        &snap_path,
        now_unix_s,
        Some(std::time::Duration::from_secs(30)),
    )?;
    let snap = SnapReader::parse(&fetch.bytes)?;
    let report = if fetch.hit == crate::cache::CacheHitKind::WarmLocalHit
        && cache.len() >= snap.entries.len()
    {
        HydrationReport {
            build_id: snap.header.build_id.clone(),
            assets_hydrated: snap.entries.len(),
            total_payload_bytes: snap.entries.iter().map(|e| e.length).sum(),
        }
    } else {
        hydrate_cache_from_snapshot(cache, &snap, now_unix_s, verify_sha256)?
    };
    Ok((fetch, report))
}
