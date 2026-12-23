//! Persistent client-side HTTP cache (`ETag` / `If-None-Match` -> `304 Not Modified`,
//! `Last-Modified`, `Cache-Control: max-age=... / immutable`) using only `std`.
//!
//! Storage layout on disk:
//! - `<cache_dir>/index.tsv`: `key\tsha256\tetag\tlast_modified\tmax_age_s\timmutable\tfetched_unix_s\tcontent_type`
//! - `<cache_dir>/blobs/<sha256>.bin`: content-addressed immutable payload bytes.

use flate2::read::GzDecoder;
use std::collections::HashMap;
use std::fs;
use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Default TTL for mutable `/data/*` endpoints (`Cache-Control: public, max-age=3600`).
pub const DEFAULT_DATA_MAX_AGE_S: u64 = 3600;
/// Long TTL for hashed `/builds/<buildId>/` immutable assets (1 year).
pub const IMMUTABLE_MAX_AGE_S: u64 = 31_536_000;

/// Cached asset metadata persisted in `<cache_dir>/index.tsv`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CacheMeta {
    pub key: String,
    pub sha256: String,
    pub etag: String,
    pub last_modified: String,
    pub max_age_s: u64,
    pub immutable: bool,
    pub fetched_unix_s: u64,
    pub content_type: String,
}

impl CacheMeta {
    pub fn is_fresh(&self, now_unix_s: u64) -> bool {
        if self.immutable {
            return true;
        }
        now_unix_s.saturating_sub(self.fetched_unix_s) < self.max_age_s
    }
}

/// Outcome of a cached fetch operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CacheHitKind {
    /// Served directly from local persistent store with 0 network requests.
    WarmLocalHit,
    /// Conditional `If-None-Match` revalidation returned `304 Not Modified` (0 body bytes transferred).
    Revalidated304,
    /// Full `200 OK` fetch stored into the persistent cache.
    ColdMiss200,
}

/// Result returned by [`DiskCache::fetch_http_plain`].
#[derive(Debug, Clone)]
pub struct CachedFetchResult {
    pub bytes: Vec<u8>,
    pub meta: CacheMeta,
    pub hit: CacheHitKind,
    pub network_requests: usize,
    pub network_body_bytes: usize,
}

/// Persistent content-addressed HTTP cache backed by `<cache_dir>/index.tsv` + `blobs/<sha256>.bin`.
#[derive(Debug)]
pub struct DiskCache {
    root: PathBuf,
    entries: HashMap<String, CacheMeta>,
}

impl DiskCache {
    pub fn open(root: impl AsRef<Path>) -> io::Result<Self> {
        let root = root.as_ref().to_path_buf();
        fs::create_dir_all(root.join("blobs"))?;
        let mut entries = HashMap::new();
        let index_path = root.join("index.tsv");
        if index_path.is_file() {
            let text = fs::read_to_string(&index_path)?;
            for line in text.lines() {
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                let cols: Vec<&str> = line.split('\t').collect();
                if cols.len() >= 8 {
                    let meta = CacheMeta {
                        key: cols[0].to_string(),
                        sha256: cols[1].to_string(),
                        etag: cols[2].to_string(),
                        last_modified: cols[3].to_string(),
                        max_age_s: cols[4].parse().unwrap_or(0),
                        immutable: cols[5] == "1",
                        fetched_unix_s: cols[6].parse().unwrap_or(0),
                        content_type: cols[7].to_string(),
                    };
                    entries.insert(meta.key.clone(), meta);
                }
            }
        }
        Ok(Self { root, entries })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn get_meta(&self, key: &str) -> Option<&CacheMeta> {
        self.entries.get(key)
    }

    pub fn read_blob(&self, key: &str) -> io::Result<Option<(CacheMeta, Vec<u8>)>> {
        let Some(meta) = self.entries.get(key).cloned() else {
            return Ok(None);
        };
        let blob_path = self.root.join("blobs").join(format!("{}.bin", meta.sha256));
        if !blob_path.is_file() {
            return Ok(None);
        }
        let bytes = fs::read(&blob_path)?;
        Ok(Some((meta, bytes)))
    }

    /// Store `bytes` under `key` with SHA-256 content addressing and flush `index.tsv`.
    pub fn put(
        &mut self,
        key: impl Into<String>,
        bytes: &[u8],
        etag: Option<String>,
        last_modified: Option<String>,
        max_age_s: u64,
        immutable: bool,
        content_type: impl Into<String>,
        now_unix_s: u64,
    ) -> io::Result<CacheMeta> {
        let key = key.into();
        let sha = sha256_hex(bytes);
        let blob_path = self.root.join("blobs").join(format!("{sha}.bin"));
        if !blob_path.is_file() {
            let tmp_path = self.root.join("blobs").join(format!("{sha}.tmp"));
            fs::write(&tmp_path, bytes)?;
            fs::rename(&tmp_path, &blob_path)?;
        }
        let meta = CacheMeta {
            key: key.clone(),
            etag: etag.unwrap_or_else(|| format!("\"{sha}\"")),
            last_modified: last_modified.unwrap_or_default(),
            sha256: sha,
            max_age_s,
            immutable,
            fetched_unix_s: now_unix_s,
            content_type: content_type.into(),
        };
        self.entries.insert(key, meta.clone());
        self.flush_index()?;
        Ok(meta)
    }

    /// Batch-insert without flushing `index.tsv` on every item (used by snapshot hydration).
    pub(crate) fn put_deferred(
        &mut self,
        key: String,
        bytes: &[u8],
        sha256_hex_precomputed: String,
        max_age_s: u64,
        immutable: bool,
        content_type: String,
        now_unix_s: u64,
    ) -> io::Result<()> {
        let blob_path = self
            .root
            .join("blobs")
            .join(format!("{sha256_hex_precomputed}.bin"));
        if !blob_path.is_file() {
            fs::write(&blob_path, bytes)?;
        }
        let etag = format!("\"{sha256_hex_precomputed}\"");
        self.entries.insert(
            key.clone(),
            CacheMeta {
                key,
                sha256: sha256_hex_precomputed,
                etag,
                last_modified: String::new(),
                max_age_s,
                immutable,
                fetched_unix_s: now_unix_s,
                content_type,
            },
        );
        Ok(())
    }

    pub fn flush_index(&self) -> io::Result<()> {
        let mut out = String::from("# key\tsha256\tetag\tlast_modified\tmax_age_s\timmutable\tfetched_unix_s\tcontent_type\n");
        let mut keys: Vec<&String> = self.entries.keys().collect();
        keys.sort();
        for k in keys {
            let m = &self.entries[k];
            out.push_str(&format!(
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                m.key,
                m.sha256,
                m.etag,
                m.last_modified,
                m.max_age_s,
                if m.immutable { 1 } else { 0 },
                m.fetched_unix_s,
                m.content_type
            ));
        }
        let tmp = self.root.join("index.tsv.tmp");
        let dst = self.root.join("index.tsv");
        fs::write(&tmp, out)?;
        fs::rename(&tmp, &dst)?;
        Ok(())
    }

    /// Fetch an HTTP resource over plain TCP (`http://host:port/path`) using real
    /// `Cache-Control`, `ETag` / `If-None-Match` -> `304 Not Modified`, and `Last-Modified`.
    /// Returns with `network_requests == 0` when a fresh or immutable local entry exists.
    pub fn fetch_http_plain(
        &mut self,
        host: &str,
        port: u16,
        path: &str,
        now_unix_s: u64,
        timeout: Option<Duration>,
    ) -> io::Result<CachedFetchResult> {
        let key = path.to_string();
        if let Some((meta, bytes)) = self.read_blob(&key)? {
            if meta.is_fresh(now_unix_s) {
                return Ok(CachedFetchResult {
                    bytes,
                    meta,
                    hit: CacheHitKind::WarmLocalHit,
                    network_requests: 0,
                    network_body_bytes: 0,
                });
            }
        }

        let existing = self.entries.get(&key).cloned();
        let mut stream = TcpStream::connect((host, port))?;
        let _ = stream.set_nodelay(true);
        if let Some(t) = timeout {
            let _ = stream.set_read_timeout(Some(t));
            let _ = stream.set_write_timeout(Some(t));
        }

        let mut req = format!(
            "GET {path} HTTP/1.1\r\nHost: {host}:{port}\r\nConnection: close\r\nAccept: */*\r\nAccept-Encoding: gzip\r\n"
        );
        if let Some(ref m) = existing {
            if !m.etag.is_empty() {
                req.push_str(&format!("If-None-Match: {}\r\n", m.etag));
            }
            if !m.last_modified.is_empty() {
                req.push_str(&format!("If-Modified-Since: {}\r\n", m.last_modified));
            }
        }
        req.push_str("\r\n");
        stream.write_all(req.as_bytes())?;
        stream.flush()?;

        let mut raw = Vec::new();
        stream.read_to_end(&mut raw)?;
        let header_end = raw
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "malformed http response"))?;
        let head_str = std::str::from_utf8(&raw[..header_end])
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "non-utf8 http headers"))?;
        let body = &raw[header_end + 4..];

        let mut lines = head_str.split("\r\n");
        let status_line = lines.next().unwrap_or("");
        let status_code: u16 = status_line
            .split_whitespace()
            .nth(1)
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);

        let mut etag = None;
        let mut last_modified = None;
        let mut cache_control = String::new();
        let mut content_type = "application/octet-stream".to_string();
        let mut content_encoding = String::new();
        for line in lines {
            if let Some((k, v)) = line.split_once(':') {
                let kl = k.trim().to_ascii_lowercase();
                let vt = v.trim();
                match kl.as_str() {
                    "etag" => etag = Some(vt.to_string()),
                    "last-modified" => last_modified = Some(vt.to_string()),
                    "cache-control" => cache_control = vt.to_string(),
                    "content-type" => content_type = vt.to_string(),
                    "content-encoding" => content_encoding = vt.to_ascii_lowercase(),
                    _ => {}
                }
            }
        }

        let (cc_max_age, cc_immutable) = parse_cache_control(&cache_control);
        let default_immutable = path.starts_with("/builds/") || path.starts_with("/snapshot/");
        let immutable = cc_immutable || default_immutable;
        let max_age_s = cc_max_age.unwrap_or(if immutable {
            IMMUTABLE_MAX_AGE_S
        } else {
            DEFAULT_DATA_MAX_AGE_S
        });

        if status_code == 304 {
            let (mut meta, bytes) = self.read_blob(&key)?.ok_or_else(|| {
                io::Error::new(io::ErrorKind::NotFound, "304 received without cached blob")
            })?;
            meta.fetched_unix_s = now_unix_s;
            meta.max_age_s = max_age_s;
            meta.immutable = immutable;
            if let Some(et) = etag {
                meta.etag = et;
            }
            if let Some(lm) = last_modified {
                meta.last_modified = lm;
            }
            self.entries.insert(key, meta.clone());
            self.flush_index()?;
            return Ok(CachedFetchResult {
                bytes,
                meta,
                hit: CacheHitKind::Revalidated304,
                network_requests: 1,
                network_body_bytes: 0,
            });
        }

        if status_code != 200 {
            return Err(io::Error::other(format!(
                "unexpected HTTP status {status_code} for {path}"
            )));
        }

        let wire_body_bytes = body.len();
        let decoded_body: Vec<u8> = match content_encoding.as_str() {
            "" | "identity" => body.to_vec(),
            "gzip" | "x-gzip" => {
                let mut dec = GzDecoder::new(body);
                let mut out = Vec::new();
                dec.read_to_end(&mut out)?;
                out
            }
            other => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("unsupported Content-Encoding '{other}' for {path}"),
                ));
            }
        };

        let meta = self.put(
            key,
            &decoded_body,
            etag,
            last_modified,
            max_age_s,
            immutable,
            content_type,
            now_unix_s,
        )?;
        Ok(CachedFetchResult {
            bytes: decoded_body,
            meta,
            hit: CacheHitKind::ColdMiss200,
            network_requests: 1,
            network_body_bytes: wire_body_bytes,
        })
    }
}

pub fn now_unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn parse_cache_control(header: &str) -> (Option<u64>, bool) {
    let mut max_age = None;
    let mut immutable = false;
    for part in header.split(',') {
        let p = part.trim().to_ascii_lowercase();
        if p == "immutable" {
            immutable = true;
        } else if let Some(rest) = p.strip_prefix("max-age=") {
            if let Ok(secs) = rest.trim().parse::<u64>() {
                max_age = Some(secs);
            }
        }
    }
    (max_age, immutable)
}

/// Pure-Rust SHA-256 (FIPS 180-4) returning 32 raw bytes.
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
    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..(i + 1) * 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

pub fn sha256_hex(data: &[u8]) -> String {
    let bytes = sha256_bytes(data);
    hex_lower(&bytes)
}

pub fn hex_lower(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}
