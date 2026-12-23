//! Real Krunker `jsonpack` decoder ported 1:1 from `crates/kr-data/src/spins.rs:88`
//! (`IDA 0xa5f550` + recursive AST builder `0xa621f0`), used by both `/data/skins`
//! (`jsonpack_parse` / `nativeJsonpack`) and `/data/spins` (`0x1350390`).
//!
//! Wire format: 4 `^`-delimited sections (`strings^ints^floats^ast`):
//! - Section 0 (strings): `|`-delimited, `+` -> `' '`, escapes `%2B` (`+`), `%7C` (`|`),
//!   `%5E` (`^`), `%25` (`%`); any other `%` sequence is kept literal (per `0xa5f550`).
//! - Section 1 (ints): `|`-delimited signed base-36 integers (`0-9A-Za-z`).
//! - Section 2 (floats): `|`-delimited decimal finite `f64` values (NaN/Inf -> `Null`).
//! - Section 3 (ast): `$` (object open), `@` (array open), `]` (close), `|` (separator),
//!   and signed base-36 atoms:
//!   - `-1` = `true`, `-2` = `false`, `-3` = `null`, `-4` = `""`, `-5` = `[]`, `-6` = `{}`
//!   - `0..` = index into unified dictionary `[strings..., ints..., floats...]`.

use std::fmt;

/// Decoded JSON value preserving exact object key order as emitted by `jsonpack`.
#[derive(Debug, Clone, PartialEq)]
pub enum JsonPackValue {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Array(Vec<JsonPackValue>),
    Object(Vec<(String, JsonPackValue)>),
}

impl JsonPackValue {
    pub fn as_array(&self) -> Option<&[JsonPackValue]> {
        match self {
            Self::Array(v) => Some(v),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&[(String, JsonPackValue)]> {
        match self {
            Self::Object(v) => Some(v),
            _ => None,
        }
    }

    pub fn get(&self, key: &str) -> Option<&JsonPackValue> {
        self.as_object()?
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Int(n) => Some(*n),
            Self::Float(f) => Some(*f as i64),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            _ => None,
        }
    }
}

/// Statistics from a single `jsonpack` decode pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonPackStats {
    pub strings_count: usize,
    pub ints_count: usize,
    pub floats_count: usize,
    pub ast_tokens_count: usize,
    pub ast_tokens_consumed: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JsonPackError {
    InvalidSectionCount(usize),
    InvalidBase36Atom(String),
    IndexOutOfBounds { index: i64, dict_len: usize },
    UnexpectedToken(String),
    UnexpectedEof,
    TrailingTokens(usize),
}

impl fmt::Display for JsonPackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSectionCount(n) => {
                write!(f, "expected 4 '^'-delimited jsonpack sections, got {n}")
            }
            Self::InvalidBase36Atom(s) => write!(f, "invalid base-36 atom: {s:?}"),
            Self::IndexOutOfBounds { index, dict_len } => {
                write!(f, "dictionary index {index} out of bounds (len {dict_len})")
            }
            Self::UnexpectedToken(s) => write!(f, "unexpected ast token: {s}"),
            Self::UnexpectedEof => write!(f, "unexpected EOF in jsonpack AST"),
            Self::TrailingTokens(n) => write!(f, "{n} trailing unconsumed AST tokens"),
        }
    }
}

impl std::error::Error for JsonPackError {}

/// Token emitted by the AST scanner in `0xa5f550` (`*(_QWORD *)(v316 + 16 * i)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AstToken {
    /// Tag 0: signed base-36 index or literal code (`-6..=-1` or `>= 0`)
    Index(i64),
    /// Tag 1: `$` object start
    ObjStart,
    /// Tag 2: `@` array start
    ArrStart,
    /// Tag 3: `]` container end
    End,
}

// IDA 0xa5f550 (lines 740-940)
// C: '+' (43) -> ' ' (32); "%2B" -> '+', "%7C" -> '|', "%5E" -> '^', "%25" -> '%', else literal '%'
fn decode_jsonpack_string(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 3 <= bytes.len() => {
                let seq = &bytes[i..i + 3];
                if seq.eq_ignore_ascii_case(b"%2B") {
                    out.push(b'+');
                    i += 3;
                } else if seq.eq_ignore_ascii_case(b"%7C") {
                    out.push(b'|');
                    i += 3;
                } else if seq.eq_ignore_ascii_case(b"%5E") {
                    out.push(b'^');
                    i += 3;
                } else if seq.eq_ignore_ascii_case(b"%25") {
                    out.push(b'%');
                    i += 3;
                } else {
                    out.push(b'%');
                    i += 1;
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

// IDA 0xa5f550 (lines 1185-1240, 1595-1745)
// C: signed base-36 parser (radix 36, optional leading '+' or '-')
fn parse_base36_i64(s: &str) -> Option<i64> {
    if s.is_empty() {
        return None;
    }
    let (neg, digits) = if let Some(rest) = s.strip_prefix('-') {
        (true, rest)
    } else if let Some(rest) = s.strip_prefix('+') {
        (false, rest)
    } else {
        (false, s)
    };
    if digits.is_empty() {
        return None;
    }
    let mut acc: i64 = 0;
    for &b in digits.as_bytes() {
        let d: i64 = match b {
            b'0'..=b'9' => (b - b'0') as i64,
            b'A'..=b'Z' => (b - b'A' + 10) as i64,
            b'a'..=b'z' => (b - b'a' + 10) as i64,
            _ => return None,
        };
        acc = acc.checked_mul(36)?;
        acc = if neg {
            acc.checked_sub(d)?
        } else {
            acc.checked_add(d)?
        };
    }
    Some(acc)
}

// IDA 0xa5f550 (lines 1465-1745)
// C: tokenizes section 3 into AstToken list using delimiters '$', '@', ']', '|'
fn tokenize_ast(ast: &str) -> Result<Vec<AstToken>, JsonPackError> {
    let mut tokens = Vec::new();
    let mut atom = String::new();

    for ch in ast.chars() {
        let is_delim = matches!(ch, '$' | '@' | ']' | '|');
        if is_delim {
            if !atom.is_empty() {
                let n = parse_base36_i64(&atom)
                    .ok_or_else(|| JsonPackError::InvalidBase36Atom(atom.clone()))?;
                tokens.push(AstToken::Index(n));
                atom.clear();
            }
            match ch {
                '$' => tokens.push(AstToken::ObjStart),
                '@' => tokens.push(AstToken::ArrStart),
                ']' => tokens.push(AstToken::End),
                '|' => {}
                _ => unreachable!(),
            }
        } else {
            atom.push(ch);
        }
    }

    if !atom.is_empty() {
        let n = parse_base36_i64(&atom)
            .ok_or_else(|| JsonPackError::InvalidBase36Atom(atom.clone()))?;
        tokens.push(AstToken::Index(n));
    }

    Ok(tokens)
}

// IDA 0xa621f0 (called by 0xa5f550 line 1438)
// C: recursive AST materializer resolving tokens against unified dict `[strings..., ints..., floats...]`
fn build_ast(
    tokens: &[AstToken],
    pos: &mut usize,
    dict: &[JsonPackValue],
) -> Result<JsonPackValue, JsonPackError> {
    let tok = *tokens.get(*pos).ok_or(JsonPackError::UnexpectedEof)?;
    *pos += 1;
    match tok {
        AstToken::Index(code) => match code {
            -1 => Ok(JsonPackValue::Bool(true)),
            -2 => Ok(JsonPackValue::Bool(false)),
            -3 => Ok(JsonPackValue::Null),
            -4 => Ok(JsonPackValue::Str(String::new())),
            -5 => Ok(JsonPackValue::Array(Vec::new())),
            -6 => Ok(JsonPackValue::Object(Vec::new())),
            idx if idx >= 0 => dict
                .get(idx as usize)
                .cloned()
                .ok_or(JsonPackError::IndexOutOfBounds {
                    index: idx,
                    dict_len: dict.len(),
                }),
            other => Err(JsonPackError::IndexOutOfBounds {
                index: other,
                dict_len: dict.len(),
            }),
        },
        AstToken::ObjStart => {
            let mut entries = Vec::new();
            while *pos < tokens.len() {
                if tokens[*pos] == AstToken::End {
                    *pos += 1;
                    return Ok(JsonPackValue::Object(entries));
                }
                let key_val = build_ast(tokens, pos, dict)?;
                let key = match key_val {
                    JsonPackValue::Str(s) => s,
                    JsonPackValue::Int(n) => n.to_string(),
                    JsonPackValue::Float(f) => f.to_string(),
                    other => {
                        return Err(JsonPackError::UnexpectedToken(format!(
                            "non-string object key: {other:?}"
                        )))
                    }
                };
                let val = build_ast(tokens, pos, dict)?;
                entries.push((key, val));
            }
            Err(JsonPackError::UnexpectedEof)
        }
        AstToken::ArrStart => {
            let mut items = Vec::new();
            while *pos < tokens.len() {
                if tokens[*pos] == AstToken::End {
                    *pos += 1;
                    return Ok(JsonPackValue::Array(items));
                }
                items.push(build_ast(tokens, pos, dict)?);
            }
            Err(JsonPackError::UnexpectedEof)
        }
        AstToken::End => Err(JsonPackError::UnexpectedToken("unexpected ']'".into())),
    }
}

/// Decode a `jsonpack` payload (e.g. `/data/skins` or `/data/spins`) using the exact
/// `IDA 0xa5f550` + `0xa621f0` algorithm.
// IDA 0xa5f550
// C: __int64 __fastcall sub_A5F550(__int128 a1, ...)
pub fn decode_jsonpack(raw: &str) -> Result<(JsonPackValue, JsonPackStats), JsonPackError> {
    let parts: Vec<&str> = raw.split('^').collect();
    // C: if ( v45 < 4 ) return None;
    if parts.len() != 4 {
        return Err(JsonPackError::InvalidSectionCount(parts.len()));
    }

    let mut dict: Vec<JsonPackValue> = Vec::new();

    let strings_count = if parts[0].is_empty() {
        0
    } else {
        let mut n = 0;
        for s in parts[0].split('|') {
            dict.push(JsonPackValue::Str(decode_jsonpack_string(s)));
            n += 1;
        }
        n
    };

    let ints_count = if parts[1].is_empty() {
        0
    } else {
        let mut n = 0;
        for s in parts[1].split('|') {
            match parse_base36_i64(s) {
                Some(v) => dict.push(JsonPackValue::Int(v)),
                None => dict.push(JsonPackValue::Null),
            }
            n += 1;
        }
        n
    };

    let floats_count = if parts[2].is_empty() {
        0
    } else {
        let mut n = 0;
        for s in parts[2].split('|') {
            match s.parse::<f64>() {
                Ok(v) if v.is_finite() => dict.push(JsonPackValue::Float(v)),
                _ => dict.push(JsonPackValue::Null),
            }
            n += 1;
        }
        n
    };

    let tokens = tokenize_ast(parts[3])?;
    let mut pos = 0;
    let value = build_ast(&tokens, &mut pos, &dict)?;
    if pos != tokens.len() {
        return Err(JsonPackError::TrailingTokens(tokens.len() - pos));
    }

    Ok((
        value,
        JsonPackStats {
            strings_count,
            ints_count,
            floats_count,
            ast_tokens_count: tokens.len(),
            ast_tokens_consumed: pos,
        },
    ))
}

/// Heterogeneous skin identifier matching real `/data/skins` payloads:
/// 6,628 skins have integer `id`, 16 have string `id`, and 1,565 pattern/animated skins omit `id`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SkinId {
    Int(i64),
    Str(String),
    None,
}

/// Client-side skin entry decoded from `/data/skins` without dropping pattern or string-id skins.
#[derive(Debug, Clone, PartialEq)]
pub struct SkinEntry {
    pub index: usize,
    pub id: SkinId,
    pub name: String,
    pub rarity: Option<i64>,
    pub seas: Option<i64>,
    pub weapon: Option<i64>,
    pub tradable: Option<bool>,
    pub thumbnail: Option<String>,
    /// Pattern index for pattern/animated skins (1,565 entries with `SkinId::None`).
    pub pat: Option<i64>,
    /// Texture path for pattern/animated skins (e.g. `"weapons/pat/0"`).
    pub tex: Option<String>,
    /// Texture scroll/animation speed for animated skins.
    pub mov_t: Option<f64>,
    /// Same-glow flag for animated/contraband skins.
    pub same_glow: Option<bool>,
}

impl SkinEntry {
    /// Rewrite FRVR asset CDN hosts inside `thumbnail` to our rehosted asset host
    /// (default: `https://assets.krunk.io`) so `<img src>` never leaks traffic to FRVR DNS.
    pub fn rewrite_thumbnail_host(&mut self, replacement_origin: &str) {
        let repl = replacement_origin.trim_end_matches('/');
        if let Some(ref mut thumb) = self.thumbnail {
            for frvr_origin in [
                "https://assets.beta.krunker.io",
                "https://assets.krunker.io",
            ] {
                if let Some(rest) = thumb.strip_prefix(frvr_origin) {
                    *thumb = format!("{repl}{rest}");
                    break;
                }
            }
        }
    }
}

/// Parse the decoded `/data/skins` root array into typed [`SkinEntry`] items,
/// accepting all 8,209 skins (int-id, string-id, and pattern/no-id) and rewriting
/// thumbnail URLs to `asset_origin` when provided.
pub fn parse_skins_catalog(
    root: &JsonPackValue,
    asset_origin: Option<&str>,
) -> Result<Vec<SkinEntry>, JsonPackError> {
    let arr = root
        .as_array()
        .ok_or_else(|| JsonPackError::UnexpectedToken("expected root skins array".into()))?;
    let mut out = Vec::with_capacity(arr.len());
    for (index, item) in arr.iter().enumerate() {
        if item.as_object().is_none() {
            return Err(JsonPackError::UnexpectedToken(format!(
                "skin[{index}] is not an object"
            )));
        }
        let id = match item.get("id") {
            Some(JsonPackValue::Int(n)) => SkinId::Int(*n),
            Some(JsonPackValue::Str(s)) => SkinId::Str(s.clone()),
            _ => SkinId::None,
        };
        let name = item
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let mov_t = match item.get("movT") {
            Some(JsonPackValue::Float(f)) => Some(*f),
            Some(JsonPackValue::Int(n)) => Some(*n as f64),
            _ => None,
        };
        let mut entry = SkinEntry {
            index,
            id,
            name,
            rarity: item.get("rarity").and_then(|v| v.as_i64()),
            seas: item.get("seas").and_then(|v| v.as_i64()),
            weapon: item.get("weapon").and_then(|v| v.as_i64()),
            tradable: item.get("tradable").and_then(|v| v.as_bool()),
            thumbnail: item
                .get("thumbnail")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string()),
            pat: item.get("pat").and_then(|v| v.as_i64()),
            tex: item
                .get("tex")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string()),
            mov_t,
            same_glow: item.get("sameGlow").and_then(|v| v.as_bool()),
        };
        if let Some(origin) = asset_origin {
            entry.rewrite_thumbnail_host(origin);
        }
        out.push(entry);
    }
    Ok(out)
}
