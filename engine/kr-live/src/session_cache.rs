//! Fast login: a persistent anonymous-credential cache.
//!
//! Every launch of the client used to pay a full anonymous registration round trip
//! (`POST /v1/auth/login`) before it could talk to the matchmaker. With this cache the
//! client keeps the `frvrId` and the token pair it was given, and the next launch sends
//! the `frvrId` back with the login request. The server then hands back the same
//! identity and token instead of minting a new account, so the login costs one small
//! round trip instead of a registration.
//!
//! The cache also carries the account identity into the game WebSocket handshake: the
//! `at=` query parameter is the access token, and the server reads the account identity
//! out of it to decide whether a reconnecting client may resume its previous player
//! slot.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::json::{parse_json, JsonError, JsonValue};

/// Default cache path: `<data_dir>/session.json`, where `data_dir` is
/// `~/.local/share/krunker-beta`.
pub const DEFAULT_SESSION_FILE: &str = "session.json";

/// The credentials of one anonymous account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredCredential {
    pub frvr_id: String,
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub host: String,
    pub updated_at_unix: u64,
}

impl StoredCredential {
    pub fn new(
        frvr_id: impl Into<String>,
        access_token: impl Into<String>,
        refresh_token: Option<String>,
        host: impl Into<String>,
    ) -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        Self {
            frvr_id: frvr_id.into(),
            access_token: access_token.into(),
            refresh_token,
            host: host.into(),
            updated_at_unix: now,
        }
    }

    fn to_json(&self) -> JsonValue {
        let mut obj = BTreeMap::new();
        obj.insert("frvr_id".to_string(), JsonValue::String(self.frvr_id.clone()));
        obj.insert(
            "access_token".to_string(),
            JsonValue::String(self.access_token.clone()),
        );
        if let Some(ref r) = self.refresh_token {
            obj.insert("refresh_token".to_string(), JsonValue::String(r.clone()));
        }
        obj.insert("host".to_string(), JsonValue::String(self.host.clone()));
        obj.insert(
            "updated_at_unix".to_string(),
            JsonValue::Number(self.updated_at_unix as f64),
        );
        JsonValue::Object(obj)
    }

    fn from_json(value: &JsonValue) -> Result<Self, SessionCacheError> {
        let obj = value
            .as_object()
            .ok_or_else(|| SessionCacheError::Format("expected credential object".to_string()))?;
        let frvr_id = obj
            .get("frvr_id")
            .and_then(JsonValue::as_str)
            .ok_or_else(|| SessionCacheError::Format("missing frvr_id".to_string()))?
            .to_string();
        let access_token = obj
            .get("access_token")
            .and_then(JsonValue::as_str)
            .ok_or_else(|| SessionCacheError::Format("missing access_token".to_string()))?
            .to_string();
        let refresh_token = obj
            .get("refresh_token")
            .and_then(JsonValue::as_str)
            .map(str::to_string);
        let host = obj
            .get("host")
            .and_then(JsonValue::as_str)
            .unwrap_or("krunker.io")
            .to_string();
        let updated_at_unix = obj
            .get("updated_at_unix")
            .and_then(JsonValue::as_u64)
            .unwrap_or(0);
        Ok(Self {
            frvr_id,
            access_token,
            refresh_token,
            host,
            updated_at_unix,
        })
    }
}

/// Errors from the session cache.
#[derive(Debug)]
pub enum SessionCacheError {
    Io(io::Error),
    Json(JsonError),
    Format(String),
}

impl fmt::Display for SessionCacheError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SessionCacheError::Io(e) => write!(f, "session cache io error: {e}"),
            SessionCacheError::Json(e) => write!(f, "session cache json error: {e}"),
            SessionCacheError::Format(msg) => write!(f, "invalid session cache format: {msg}"),
        }
    }
}

impl std::error::Error for SessionCacheError {}

impl From<io::Error> for SessionCacheError {
    fn from(e: io::Error) -> Self {
        SessionCacheError::Io(e)
    }
}

impl From<JsonError> for SessionCacheError {
    fn from(e: JsonError) -> Self {
        SessionCacheError::Json(e)
    }
}

/// On-disk cache of the client's anonymous credentials, keyed by host.
#[derive(Debug, Clone)]
pub struct SessionCache {
    path: PathBuf,
    entries: BTreeMap<String, StoredCredential>,
}

impl SessionCache {
    /// Open (or create) the cache at `path`. A missing file yields an empty cache.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, SessionCacheError> {
        let path = path.as_ref().to_path_buf();
        if !path.exists() {
            return Ok(Self {
                path,
                entries: BTreeMap::new(),
            });
        }
        let raw = fs::read_to_string(&path)?;
        let val = parse_json(&raw)?;
        let obj = val
            .as_object()
            .ok_or_else(|| SessionCacheError::Format("expected root object".to_string()))?;
        let mut entries = BTreeMap::new();
        if let Some(list) = obj.get("sessions").and_then(JsonValue::as_array) {
            for item in list {
                let cred = StoredCredential::from_json(item)?;
                entries.insert(cred.host.clone(), cred);
            }
        }
        Ok(Self { path, entries })
    }

    /// The cache path inside the platform data directory.
    pub fn default_path() -> Option<PathBuf> {
        if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
            if !xdg.is_empty() {
                return Some(PathBuf::from(xdg).join("krunker-beta").join(DEFAULT_SESSION_FILE));
            }
        }
        std::env::var_os("HOME").map(|h| {
            PathBuf::from(h)
                .join(".local/share/krunker-beta")
                .join(DEFAULT_SESSION_FILE)
        })
    }

    /// Open the cache at the default platform path, if one can be determined.
    pub fn open_default() -> Option<Result<Self, SessionCacheError>> {
        Self::default_path().map(|p| Self::open(p))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The credential stored for `host`, if any.
    pub fn get(&self, host: &str) -> Option<&StoredCredential> {
        self.entries.get(host)
    }

    /// Store (or replace) the credential for a host.
    pub fn put(&mut self, cred: StoredCredential) {
        self.entries.insert(cred.host.clone(), cred);
    }

    /// Forget the credential for a host.
    pub fn remove(&mut self, host: &str) -> Option<StoredCredential> {
        self.entries.remove(host)
    }

    /// Persist the cache atomically with `0600` permissions on Unix.
    pub fn save(&self) -> Result<(), SessionCacheError> {
        if let Some(parent) = self.path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let mut root = BTreeMap::new();
        root.insert("version".to_string(), JsonValue::Number(1.0));
        let list = self.entries.values().map(StoredCredential::to_json).collect();
        root.insert("sessions".to_string(), JsonValue::Array(list));
        let serialized = JsonValue::Object(root).to_json_string();

        let tmp = self.path.with_extension("json.tmp");
        fs::write(&tmp, serialized.as_bytes())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600));
        }
        fs::rename(&tmp, &self.path)?;
        Ok(())
    }
}

/// Build the login request body for a cached credential.
///
/// A cached credential sends its `frvrId` so the server reuses the same account. Without
/// a cached credential the body asks for a fresh anonymous account.
pub fn login_body(cached: Option<&StoredCredential>) -> String {
    match cached {
        Some(cred) => format!(
            r#"{{"platform":"anonymous","frvrId":"{}"}}"#,
            cred.frvr_id
        ),
        None => r#"{"platform":"anonymous"}"#.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caches_and_reloads_a_credential() {
        let dir = std::env::temp_dir().join(format!("kr-session-cache-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create dir");
        let path = dir.join("session.json");

        let mut cache = SessionCache::open(&path).expect("open new cache");
        cache.put(StoredCredential::new(
            "frvr-1",
            "at-1",
            Some("rt-1".to_string()),
            "krunker.io",
        ));
        cache.save().expect("save");

        let reloaded = SessionCache::open(&path).expect("reload cache");
        let cred = reloaded.get("krunker.io").expect("credential survived reload");
        assert_eq!(cred.frvr_id, "frvr-1");
        assert_eq!(cred.access_token, "at-1");
        assert_eq!(cred.refresh_token.as_deref(), Some("rt-1"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn login_body_carries_the_cached_identity() {
        let cred = StoredCredential::new("frvr-9", "at-9", None, "krunker.io");
        let body = login_body(Some(&cred));
        assert!(body.contains("frvr-9"));
        assert!(login_body(None).contains("anonymous"));
    }
}
