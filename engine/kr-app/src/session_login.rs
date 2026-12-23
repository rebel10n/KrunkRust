//! Fast login for the client: reuse the cached anonymous identity across launches.
//!
//! The client keeps its `frvrId` and token pair in `<data_dir>/session.json`. On launch
//! it reads that cache, asks the server to log the same identity in (one small round
//! trip instead of a fresh registration), and writes the returned token pair back. The
//! access token then rides in the game WebSocket handshake as `at=`, which is how the
//! server recognises the account and resumes the player slot the client left behind.

use kr_live::session_cache::{SessionCache, StoredCredential};
use kr_net::client::{login, LoginCredentials};

/// The cache file name inside the platform data directory.
const SESSION_FILE: &str = "session.json";

/// The account identity the client presents to the matchmaker host.
fn cache_host(base: Option<&str>) -> String {
    match base {
        Some(b) if !b.is_empty() => {
            // Strip the scheme and any path so `http://host:8080` and `http://host` share
            // one cache entry.
            let without_scheme = b
                .split_once("://")
                .map(|(_, rest)| rest)
                .unwrap_or(b)
                .trim_end_matches('/');
            without_scheme
                .split('/')
                .next()
                .unwrap_or(without_scheme)
                .to_string()
        }
        _ => "krunker.io".to_string(),
    }
}

/// The platform data directory, matching `kr_platform::storage::data_dir`.
fn data_dir() -> Option<std::path::PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        if !xdg.is_empty() {
            return Some(std::path::PathBuf::from(xdg).join("krunker-beta"));
        }
    }
    std::env::var_os("HOME")
        .map(|h| std::path::PathBuf::from(h).join(".local/share/krunker-beta"))
}

/// The session cache path.
pub fn session_cache_path() -> Option<std::path::PathBuf> {
    data_dir().map(|d| d.join(SESSION_FILE))
}

/// Load the cached credential for a host, if there is one.
pub fn load_credential(base: Option<&str>) -> Option<StoredCredential> {
    let path = session_cache_path()?;
    let cache = SessionCache::open(path).ok()?;
    cache.get(&cache_host(base)).cloned()
}

/// Write the credential back into the cache.
pub fn save_credential(cred: &LoginCredentials) -> Result<(), String> {
    let path = session_cache_path().ok_or_else(|| "no data directory".to_string())?;
    let mut cache = SessionCache::open(&path).map_err(|e| e.to_string())?;
    cache.put(StoredCredential::new(
        cred.frvr_id.clone(),
        cred.access_token.clone(),
        cred.refresh_token.clone(),
        cache_host(None),
    ));
    cache.save().map_err(|e| e.to_string())
}

/// Log in with the cached identity when one exists and return the access token.
///
/// A login failure is not fatal: the client continues without a token, which still lets
/// it play, it just cannot resume a previous player slot.
pub fn load_or_refresh_credential(base: Option<&str>) -> (Option<String>, Option<LoginCredentials>) {
    let cached = load_credential(base);
    let known_frvr_id = cached.as_ref().map(|c| c.frvr_id.clone());
    let login_base = base.unwrap_or("http://127.0.0.1:3000");

    match login(login_base, known_frvr_id.as_deref()) {
        Ok(creds) => {
            let token = Some(creds.access_token.clone());
            (token, Some(creds))
        }
        Err(err) => {
            eprintln!("fast login failed ({login_base}): {err}; continuing with cached token");
            let token = cached.map(|c| c.access_token);
            (token, None)
        }
    }
}
