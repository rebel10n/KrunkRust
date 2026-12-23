//! Persistent account sessions and account-aware player resume.
//!
//! Two problems this solves:
//!
//! 1. **Fast login.** `POST /v1/auth/login` used to mint a brand new `frvrId` on every
//!    call, so every client launch paid a full anonymous registration round trip and threw
//!    the previous identity away. This module keeps the issued identity on disk keyed by
//!    the `frvrId`, so a client that presents the same `frvrId` again gets the same
//!    `accessToken`/`refreshToken` back and never re-registers.
//!
//! 2. **Resume.** When a client reconnects to a room it presents `at=<jwt>` (the access
//!    token) and `clientKey=<uuid>`. The room can then rebind the reconnecting socket to
//!    the player slot that was already in the match, keeping position, health, score and
//!    loadout, instead of spawning a fresh player with a fresh spawn point.
//!
//! The on-disk format is one JSON-ish line per session, `frvrId|accessToken|refreshToken|
//! issued_at_unix`, appended and rewritten atomically. It is deliberately a flat text
//! format so the file can be inspected with `cat` when a login misbehaves.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// A FRVR account identity plus its current token pair.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountSession {
    pub frvr_id: String,
    pub access_token: String,
    pub refresh_token: String,
    pub issued_at_unix: u64,
}

impl AccountSession {
    pub fn new(
        frvr_id: impl Into<String>,
        access_token: impl Into<String>,
        refresh_token: impl Into<String>,
        issued_at_unix: u64,
    ) -> Self {
        Self {
            frvr_id: frvr_id.into(),
            access_token: access_token.into(),
            refresh_token: refresh_token.into(),
            issued_at_unix,
        }
    }
}

/// On-disk session store. Sessions live in memory for the hot path and are mirrored to
/// `path` so a server restart does not force every client to log in again.
#[derive(Debug, Default)]
pub struct SessionStore {
    path: Option<PathBuf>,
    by_frvr_id: HashMap<String, AccountSession>,
    by_access_token: HashMap<String, String>,
}

impl SessionStore {
    /// Open a store backed by `path`. A missing file is not an error: the store starts
    /// empty and the first login creates it.
    pub fn open(path: Option<impl Into<PathBuf>>) -> Self {
        let path = path.map(Into::into);
        let mut store = Self {
            path,
            by_frvr_id: HashMap::new(),
            by_access_token: HashMap::new(),
        };
        store.load();
        store
    }

    /// An in-memory store with no disk backing (used by tests and by servers started
    /// without `KR_SESSION_FILE`).
    pub fn in_memory() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.by_frvr_id.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_frvr_id.is_empty()
    }

    pub fn get(&self, frvr_id: &str) -> Option<&AccountSession> {
        self.by_frvr_id.get(frvr_id)
    }

    pub fn get_by_access_token(&self, access_token: &str) -> Option<&AccountSession> {
        self.by_access_token
            .get(access_token)
            .and_then(|frvr_id| self.by_frvr_id.get(frvr_id))
    }

    /// Insert or replace a session and mirror it to disk.
    pub fn put(&mut self, session: AccountSession) {
        self.by_access_token
            .insert(session.access_token.clone(), session.frvr_id.clone());
        if !session.refresh_token.is_empty() {
            self.by_access_token
                .insert(session.refresh_token.clone(), session.frvr_id.clone());
        }
        self.by_frvr_id
            .insert(session.frvr_id.clone(), session);
        self.save();
    }

    /// Drop every session whose access token matches `token`.
    pub fn revoke_access_token(&mut self, token: &str) -> bool {
        let Some(frvr_id) = self.by_access_token.remove(token) else {
            return false;
        };
        if let Some(session) = self.by_frvr_id.get(&frvr_id) {
            self.by_access_token.remove(&session.access_token);
            self.by_access_token.remove(&session.refresh_token);
        }
        self.by_frvr_id.remove(&frvr_id);
        self.save();
        true
    }

    /// Read the persisted sessions back into memory. Malformed lines are skipped so one
    /// corrupt record cannot stop the server from booting.
    fn load(&mut self) {
        let Some(path) = self.path.as_ref() else {
            return;
        };
        let Ok(text) = fs::read_to_string(path) else {
            return;
        };
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let parts: Vec<&str> = line.split('|').collect();
            if parts.len() < 4 {
                continue;
            }
            let issued = parts[3].parse::<u64>().unwrap_or(0);
            let session = AccountSession::new(parts[0], parts[1], parts[2], issued);
            self.by_access_token
                .insert(session.access_token.clone(), session.frvr_id.clone());
            if !session.refresh_token.is_empty() {
                self.by_access_token
                    .insert(session.refresh_token.clone(), session.frvr_id.clone());
            }
            self.by_frvr_id.insert(session.frvr_id.clone(), session);
        }
    }

    /// Rewrite the session file atomically. A failed write leaves the previous file in
    /// place rather than a truncated one.
    fn save(&self) {
        let Some(path) = self.path.as_ref() else {
            return;
        };
        let mut body = String::new();
        let mut sessions: Vec<&AccountSession> = self.by_frvr_id.values().collect();
        sessions.sort_by(|a, b| a.frvr_id.cmp(&b.frvr_id));
        for s in sessions {
            body.push_str(&format!(
                "{}|{}|{}|{}\n",
                s.frvr_id, s.access_token, s.refresh_token, s.issued_at_unix
            ));
        }
        let tmp = path.with_extension("tmp");
        if fs::write(&tmp, body.as_bytes()).is_ok() {
            let _ = fs::rename(&tmp, path);
        }
    }
}

/// Extract the `frvrId` claim from a token minted by `make_frvr_jwt`.
///
/// The token is `header.payload.signature`, where the payload is base64url without
/// padding. Only the `sub` claim is read, so a malformed token simply yields `None`
/// instead of failing the whole handshake.
pub fn frvr_id_from_token(token: &str) -> Option<String> {
    let payload = token.split('.').nth(1)?;
    let decoded = base64url_decode(payload)?;
    let text = String::from_utf8(decoded).ok()?;
    let key = "\"sub\":\"";
    let start = text.find(key)? + key.len();
    let rest = &text[start..];
    let end = rest.find('"')?;
    let frvr_id = rest[..end].to_string();
    if frvr_id.is_empty() {
        None
    } else {
        Some(frvr_id)
    }
}

/// Decode standard base64 (with or without padding) into bytes.
pub fn base64_decode(input: &str) -> Option<Vec<u8>> {
    const LUT: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut acc: u32 = 0;
    let mut bits = 0u32;
    let mut out = Vec::with_capacity(input.len() * 3 / 4 + 3);
    for byte in input.bytes() {
        if byte == b'=' {
            break;
        }
        if byte == b'\n' || byte == b'\r' {
            continue;
        }
        let idx = LUT.iter().position(|c| *c == byte)? as u32;
        acc = (acc << 6) | idx;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((acc >> bits) & 0xFF) as u8);
        }
    }
    Some(out)
}

/// Decode base64url (`-` and `_` instead of `+` and `/`, padding stripped).
pub fn base64url_decode(input: &str) -> Option<Vec<u8>> {
    let swapped: String = input
        .chars()
        .map(|c| match c {
            '-' => '+',
            '_' => '/',
            other => other,
        })
        .collect();
    base64_decode(&swapped)
}

/// Seconds since the Unix epoch, or 0 if the clock is before it.
pub fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Expand `~` so a session file can be configured as `~/...` in an env var.
pub fn expand_home(path: &str) -> PathBuf {
    if let Some(rest) = path.strip_prefix("~/") {
        if let Some(home) = std::env::var_os("HOME") {
            return Path::new(&home).join(rest);
        }
    }
    PathBuf::from(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrips_a_session_through_disk() {
        let dir = std::env::temp_dir().join(format!("kr-session-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create dir");
        let path = dir.join("sessions.txt");

        let mut store = SessionStore::open(Some(path.clone()));
        store.put(AccountSession::new("frvr-1", "at-1", "rt-1", 100));

        let reloaded = SessionStore::open(Some(path.clone()));
        let session = reloaded.get("frvr-1").expect("session survived reload");
        assert_eq!(session.access_token, "at-1");
        assert_eq!(session.refresh_token, "rt-1");
        assert_eq!(session.issued_at_unix, 100);
        assert_eq!(reloaded.get_by_access_token("at-1").map(|s| s.frvr_id.as_str()), Some("frvr-1"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn skips_malformed_lines() {
        let dir = std::env::temp_dir().join(format!("kr-session-bad-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create dir");
        let path = dir.join("sessions.txt");
        fs::write(&path, "garbage\nfrvr-2|at-2|rt-2|7\n").expect("write");

        let store = SessionStore::open(Some(path.clone()));
        assert_eq!(store.len(), 1);
        assert!(store.get("frvr-2").is_some());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn reads_the_sub_claim_out_of_a_jwt() {
        let payload = "{\"sub\":\"94a5732a-efe9-4be6-8dd8-105eae7f7f7b\",\"iss\":\"FRVR\"}";
        let encoded = base64url_encode(payload.as_bytes());
        let token = format!("eyJhbGciOiJSUzI1NiJ9.{encoded}.sig");
        assert_eq!(
            frvr_id_from_token(&token).as_deref(),
            Some("94a5732a-efe9-4be6-8dd8-105eae7f7f7b")
        );
        assert_eq!(frvr_id_from_token("not-a-jwt"), None);
    }

    #[test]
    fn revokes_by_access_token() {
        let mut store = SessionStore::in_memory();
        store.put(AccountSession::new("frvr-3", "at-3", "rt-3", 1));
        assert!(store.revoke_access_token("at-3"));
        assert!(store.get("frvr-3").is_none());
        assert!(!store.revoke_access_token("at-3"));
    }

    fn base64url_encode(input: &[u8]) -> String {
        const LUT: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
        let mut out = String::new();
        for chunk in input.chunks(3) {
            let b0 = chunk[0] as u32;
            let b1 = *chunk.get(1).unwrap_or(&0) as u32;
            let b2 = *chunk.get(2).unwrap_or(&0) as u32;
            let triple = (b0 << 16) | (b1 << 8) | b2;
            out.push(LUT[((triple >> 18) & 0x3F) as usize] as char);
            out.push(LUT[((triple >> 12) & 0x3F) as usize] as char);
            if chunk.len() > 1 {
                out.push(LUT[((triple >> 6) & 0x3F) as usize] as char);
            }
            if chunk.len() > 2 {
                out.push(LUT[(triple & 0x3F) as usize] as char);
            }
        }
        out
    }
}
