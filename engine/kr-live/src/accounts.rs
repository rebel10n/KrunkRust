//! On-disk account and session token store with atomic writes.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::json::{parse_json, JsonError, JsonValue};

#[derive(Debug)]
pub enum StoreError {
    Io(io::Error),
    Json(JsonError),
    InvalidFormat(String),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::Io(e) => write!(f, "account store io error: {e}"),
            StoreError::Json(e) => write!(f, "account store json error: {e}"),
            StoreError::InvalidFormat(msg) => write!(f, "invalid account store format: {msg}"),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<io::Error> for StoreError {
    fn from(e: io::Error) -> Self {
        StoreError::Io(e)
    }
}

impl From<JsonError> for StoreError {
    fn from(e: JsonError) -> Self {
        StoreError::Json(e)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountRecord {
    pub username: String,
    pub email: Option<String>,
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub channel: String,
    pub host: String,
    pub updated_at_unix: u64,
}

impl AccountRecord {
    pub fn new(
        username: impl Into<String>,
        access_token: impl Into<String>,
        host: impl Into<String>,
    ) -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        Self {
            username: username.into(),
            email: None,
            access_token: access_token.into(),
            refresh_token: None,
            channel: "web".to_string(),
            host: host.into(),
            updated_at_unix: now,
        }
    }

    fn to_json(&self) -> JsonValue {
        let mut obj = BTreeMap::new();
        obj.insert("username".to_string(), JsonValue::String(self.username.clone()));
        if let Some(ref e) = self.email {
            obj.insert("email".to_string(), JsonValue::String(e.clone()));
        }
        obj.insert(
            "access_token".to_string(),
            JsonValue::String(self.access_token.clone()),
        );
        if let Some(ref r) = self.refresh_token {
            obj.insert("refresh_token".to_string(), JsonValue::String(r.clone()));
        }
        obj.insert("channel".to_string(), JsonValue::String(self.channel.clone()));
        obj.insert("host".to_string(), JsonValue::String(self.host.clone()));
        obj.insert(
            "updated_at_unix".to_string(),
            JsonValue::Number(self.updated_at_unix as f64),
        );
        JsonValue::Object(obj)
    }

    fn from_json(val: &JsonValue) -> Result<Self, StoreError> {
        let obj = val
            .as_object()
            .ok_or_else(|| StoreError::InvalidFormat("expected account object".to_string()))?;
        let username = obj
            .get("username")
            .and_then(JsonValue::as_str)
            .ok_or_else(|| StoreError::InvalidFormat("missing username".to_string()))?
            .to_string();
        let access_token = obj
            .get("access_token")
            .and_then(JsonValue::as_str)
            .ok_or_else(|| StoreError::InvalidFormat("missing access_token".to_string()))?
            .to_string();
        let email = obj.get("email").and_then(JsonValue::as_str).map(str::to_string);
        let refresh_token = obj
            .get("refresh_token")
            .and_then(JsonValue::as_str)
            .map(str::to_string);
        let channel = obj
            .get("channel")
            .and_then(JsonValue::as_str)
            .unwrap_or("web")
            .to_string();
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
            username,
            email,
            access_token,
            refresh_token,
            channel,
            host,
            updated_at_unix,
        })
    }
}

/// Persistent JSON store of saved Krunker accounts on disk.
#[derive(Debug, Clone)]
pub struct AccountStore {
    path: PathBuf,
    active: Option<String>,
    accounts: BTreeMap<String, AccountRecord>,
}

impl AccountStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StoreError> {
        let path = path.as_ref().to_path_buf();
        if !path.exists() {
            return Ok(Self {
                path,
                active: None,
                accounts: BTreeMap::new(),
            });
        }
        let raw = fs::read_to_string(&path)?;
        let val = parse_json(&raw)?;
        let obj = val
            .as_object()
            .ok_or_else(|| StoreError::InvalidFormat("expected root object".to_string()))?;
        let active = obj
            .get("active")
            .and_then(JsonValue::as_str)
            .map(str::to_string);
        let mut accounts = BTreeMap::new();
        if let Some(list) = obj.get("accounts").and_then(JsonValue::as_array) {
            for item in list {
                let rec = AccountRecord::from_json(item)?;
                accounts.insert(rec.username.clone(), rec);
            }
        }
        Ok(Self {
            path,
            active,
            accounts,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn upsert(&mut self, record: AccountRecord, set_active: bool) {
        let name = record.username.clone();
        self.accounts.insert(name.clone(), record);
        if set_active || self.active.is_none() {
            self.active = Some(name);
        }
    }

    pub fn remove(&mut self, username: &str) -> Option<AccountRecord> {
        let removed = self.accounts.remove(username);
        if self.active.as_deref() == Some(username) {
            self.active = self.accounts.keys().next().cloned();
        }
        removed
    }

    pub fn get(&self, username: &str) -> Option<&AccountRecord> {
        self.accounts.get(username)
    }

    pub fn active(&self) -> Option<&AccountRecord> {
        self.active.as_deref().and_then(|k| self.accounts.get(k))
    }

    pub fn list(&self) -> Vec<&AccountRecord> {
        self.accounts.values().collect()
    }

    /// Atomically persist the store to disk (`<path>.tmp` -> rename) with `0600` mode on Unix.
    pub fn save(&self) -> Result<(), StoreError> {
        if let Some(parent) = self.path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let mut root = BTreeMap::new();
        root.insert("version".to_string(), JsonValue::Number(1.0));
        if let Some(ref act) = self.active {
            root.insert("active".to_string(), JsonValue::String(act.clone()));
        }
        let list = self.accounts.values().map(AccountRecord::to_json).collect();
        root.insert("accounts".to_string(), JsonValue::Array(list));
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
