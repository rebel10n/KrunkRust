//! Challenge/response protocol matching `anticheat-a909c9a68542.js` and the
//! desktop binaries (`KRUNK3R_AC`, `deriveKey`, `encryptPayload`, `decryptPayload`,
//! `hashResults`, `cheatCheck` / `handleCheatCheck`).

use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use base64::Engine as _;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Shared obfuscation secret `_s = [0x4b, 0x52, 0x55, 0x4e, 0x4b, 0x33, 0x52, 0x5f, 0x41, 0x43]`.
pub const AC_SECRET: [u8; 10] = *b"KRUNK3R_AC";

/// Errors returned by challenge/response encoding, decoding, or evaluation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProtocolError {
    EmptyChallengeId,
    InvalidBase64(String),
    InvalidUtf8(String),
    InvalidJson(String),
}

impl core::fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::EmptyChallengeId => write!(f, "challenge_id must not be empty"),
            Self::InvalidBase64(e) => write!(f, "invalid base64: {e}"),
            Self::InvalidUtf8(e) => write!(f, "invalid utf-8: {e}"),
            Self::InvalidJson(e) => write!(f, "invalid json: {e}"),
        }
    }
}

impl std::error::Error for ProtocolError {}

/// Derive the repeating XOR keystream for `challenge_id` of length `len`.
///
/// Exact 1:1 port of `deriveKey(a, b)` in `anticheat-a909c9a68542.js`:
/// `d[e] = ((a.charCodeAt(e % a.length) ^ _s[e % _s.length]) + e) & 0xff`.
pub fn derive_key(challenge_id: &str, len: usize) -> Vec<u8> {
    let units: Vec<u16> = challenge_id.encode_utf16().collect();
    if units.is_empty() {
        return vec![0u8; len];
    }
    let mut out = Vec::with_capacity(len);
    for e in 0..len {
        let ch = units[e % units.len()] as u32;
        let sec = AC_SECRET[e % AC_SECRET.len()] as u32;
        let byte = ((ch ^ sec).wrapping_add(e as u32) & 0xff) as u8;
        out.push(byte);
    }
    out
}

/// Encrypt a pre-serialized JSON string with `derive_key(challenge_id, len)` and Base64-encode it.
///
/// Matches `encryptPayload` in `anticheat-a909c9a68542.js` byte-for-byte.
pub fn encrypt_payload_json(json: &str, challenge_id: &str) -> String {
    let bytes = json.as_bytes();
    let key = derive_key(challenge_id, bytes.len());
    let xored: Vec<u8> = bytes.iter().zip(key.iter()).map(|(&b, &k)| b ^ k).collect();
    BASE64_STANDARD.encode(&xored)
}

/// Serialize `value` as compact JSON and encrypt it for `challenge_id`.
pub fn encrypt_payload<T: Serialize>(
    value: &T,
    challenge_id: &str,
) -> Result<String, ProtocolError> {
    let json = serde_json::to_string(value).map_err(|e| ProtocolError::InvalidJson(e.to_string()))?;
    Ok(encrypt_payload_json(&json, challenge_id))
}

/// Base64-decode and XOR-decrypt a payload into its UTF-8 JSON string.
///
/// Matches `decryptPayload` in `anticheat-a909c9a68542.js` byte-for-byte.
pub fn decrypt_payload_json(encoded_b64: &str, challenge_id: &str) -> Result<String, ProtocolError> {
    let cipher = BASE64_STANDARD
        .decode(encoded_b64)
        .map_err(|e| ProtocolError::InvalidBase64(e.to_string()))?;
    let key = derive_key(challenge_id, cipher.len());
    let plain: Vec<u8> = cipher.iter().zip(key.iter()).map(|(&b, &k)| b ^ k).collect();
    String::from_utf8(plain).map_err(|e| ProtocolError::InvalidUtf8(e.to_string()))
}

/// Decrypt a Base64+XOR payload and deserialize it from JSON.
pub fn decrypt_payload<T: DeserializeOwned>(
    encoded_b64: &str,
    challenge_id: &str,
) -> Result<T, ProtocolError> {
    let json = decrypt_payload_json(encoded_b64, challenge_id)?;
    serde_json::from_str(&json).map_err(|e| ProtocolError::InvalidJson(e.to_string()))
}

/// Hash `(result_json, challenge_id)` matching `hashResults(a, b)` in `anticheat-a909c9a68542.js`
/// byte-for-byte.
///
/// Note: JavaScript computes `d = d * 0x1000193 | 0` in IEEE-754 `f64` arithmetic before
/// truncating via ECMAScript `ToInt32`. Using `f64` multiply + `(prod as i64) as i32` preserves
/// exact bit-for-bit parity with the shipped browser script.
pub fn hash_results_json(result_json: &str, challenge_id: &str) -> String {
    let mut d: i32 = 0x811c_9dc5_u32 as i32;
    for unit in challenge_id.encode_utf16().chain(result_json.encode_utf16()) {
        d ^= unit as i32;
        let prod = (d as f64) * (0x0100_0193_u32 as f64);
        d = (prod as i64) as i32;
    }
    format!("{:08x}", d as u32)
}

/// Serialize `result` as compact JSON and compute its `hashResults` digest for `challenge_id`.
pub fn hash_results<T: Serialize>(result: &T, challenge_id: &str) -> Result<String, ProtocolError> {
    let json =
        serde_json::to_string(result).map_err(|e| ProtocolError::InvalidJson(e.to_string()))?;
    Ok(hash_results_json(&json, challenge_id))
}

/// Exact 32-bit integer FNV-1a (without JS f64 rounding), for reference and native diagnostics.
pub fn fnv1a_32_exact(result_json: &str, challenge_id: &str) -> String {
    let mut h: u32 = 0x811c_9dc5;
    for b in challenge_id.bytes().chain(result_json.bytes()) {
        h ^= b as u32;
        h = h.wrapping_mul(0x0100_0193);
    }
    format!("{h:08x}")
}

/// Wire tuple `[challenge_id, encrypted_result, hash]` returned by `cheatCheck` /
/// `handleCheatCheck`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheatCheckResponse {
    pub challenge_id: String,
    pub encrypted_result: String,
    pub hash: String,
}

impl CheatCheckResponse {
    /// Convert to the 3-element JSON array `[challenge_id, encrypted_result, hash]` expected by
    /// the game server.
    pub fn into_wire_tuple(self) -> [String; 3] {
        [self.challenge_id, self.encrypted_result, self.hash]
    }
}

/// Build the error object `{"r":null,"e":{"_eval":message}}` used when challenge evaluation fails.
pub fn eval_error_value(message: &str) -> Value {
    let msg = if message.is_empty() {
        "eval_error"
    } else {
        message
    };
    serde_json::json!({
        "r": Value::Null,
        "e": { "_eval": msg }
    })
}

/// Decrypt an incoming anti-cheat challenge, execute `evaluator` on the decrypted payload,
/// encrypt and hash the result, and return `[challenge_id, encrypted_result, hash]`.
///
/// Mirrors `cheatCheck(a, b)` in `anticheat-a909c9a68542.js` and `handleCheatCheck` in the
/// desktop clients. Returns `None` if outer decryption/encoding fails.
pub fn handle_cheat_check<F>(
    challenge_id: &str,
    encrypted_b64: &str,
    evaluator: F,
) -> Option<CheatCheckResponse>
where
    F: FnOnce(&Value) -> Result<Value, String>,
{
    let payload: Value = decrypt_payload(encrypted_b64, challenge_id).ok()?;
    let result_value = match evaluator(&payload) {
        Ok(v) => v,
        Err(msg) => eval_error_value(&msg),
    };
    let result_json = serde_json::to_string(&result_value).ok()?;
    let encrypted_result = encrypt_payload_json(&result_json, challenge_id);
    let hash = hash_results_json(&result_json, challenge_id);
    Some(CheatCheckResponse {
        challenge_id: challenge_id.to_owned(),
        encrypted_result,
        hash,
    })
}

/// Alias matching the JS export name `cheatCheck(challenge_id, encrypted_b64)`.
pub fn cheat_check<F>(
    challenge_id: &str,
    encrypted_b64: &str,
    evaluator: F,
) -> Option<[String; 3]>
where
    F: FnOnce(&Value) -> Result<Value, String>,
{
    handle_cheat_check(challenge_id, encrypted_b64, evaluator).map(CheatCheckResponse::into_wire_tuple)
}
