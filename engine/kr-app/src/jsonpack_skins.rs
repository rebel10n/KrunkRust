// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// 1:1 IDA Pro 9.4 Hex-Rays port of the shipped binary's jsonpack decoder & skin/spin catalog loader:
//   - IDA 0xa5f550 (crates/kr-data/src/spins.rs:88, 11,417 B): 4-section '^' split, '|' dict/int/float parse, AST tokenizer
//   - IDA 0xa621f0 (crates/kr-data/src/spins.rs): recursive AST builder ('@' array, '$' object, ']' close)
//   - IDA 0xa628f0 (crates/kr-data/src/spins.rs): sentinel resolver (-1=true, -2=false, -3/-5=null, -4="", >=0=dict[i])
//   - IDA 0x1350390 (crates/kr-uijs/src/lib.rs:784): `/data/skins` HTTP fetch hook

use serde_json::{Map, Number, Value};

/// AST token emitted by `0xa5f550` tokenizer for `part[3]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AstToken {
    /// Tag 0: signed base-36 index or sentinel (`-1`..=`-5`)
    Index(i64),
    /// Tag 1: `$` object start
    ObjectStart,
    /// Tag 2: `@` array start
    ArrayStart,
    /// Tag 3: `]` container end
    Close,
}

/// IDA 0xa5f550 (lines 685-920) | Decodes a jsonpack string dictionary entry:
/// `'+'` (43) -> `' '` (32), and ONLY the 4 exact 3-byte percent escapes:
/// `"%2B"` -> `'+'`, `"%7C"` -> `'|'`, `"%5E"` -> `'^'`, `"%25"` -> `'%'`.
fn decode_dict_string(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        // C: if ( v87 == 37 ) { check %2B, %7C, %5E, %25 }
        if b == b'%' && i + 3 <= bytes.len() {
            match &bytes[i..i + 3] {
                b"%2B" => {
                    out.push(b'+');
                    i += 3;
                    continue;
                }
                b"%7C" => {
                    out.push(b'|');
                    i += 3;
                    continue;
                }
                b"%5E" => {
                    out.push(b'^');
                    i += 3;
                    continue;
                }
                b"%25" => {
                    out.push(b'%');
                    i += 3;
                    continue;
                }
                _ => {}
            }
        }
        // C: if ( v87 == 43 ) out.push(32);
        if b == b'+' {
            out.push(b' ');
        } else {
            out.push(b);
        }
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())
}

/// IDA 0xa5f550 (lines 1165-1230) | Parses a signed base-36 integer (`0-9`, `A-Z`, `a-z`).
fn parse_base36_i64(s: &str) -> Option<i64> {
    if s.is_empty() {
        return None;
    }
    let bytes = s.as_bytes();
    let (neg, start) = match bytes[0] {
        b'-' => {
            if bytes.len() == 1 {
                return None;
            }
            (true, 1)
        }
        b'+' => {
            if bytes.len() == 1 {
                return None;
            }
            (false, 1)
        }
        _ => (false, 0),
    };
    let mut acc: i64 = 0;
    for &b in &bytes[start..] {
        let d: i64 = match b {
            b'0'..=b'9' => (b - b'0') as i64,
            b'A'..=b'Z' => (b - b'A') as i64 + 10,
            b'a'..=b'z' => (b - b'a') as i64 + 10,
            _ => return None,
        };
        acc = acc.checked_mul(36)?;
        if neg {
            acc = acc.checked_sub(d)?;
        } else {
            acc = acc.checked_add(d)?;
        }
    }
    Some(acc)
}

/// IDA 0xa628f0 | Resolves a scalar AST index or negative sentinel against `dict`.
fn sub_a628f0(dict: &[Value], idx: i64) -> Value {
    // C: switch ( a3 ) { case -5: case -3: Null; case -4: ""; case -2: false; case -1: true; default: dict[a3] }
    match idx {
        -1 => Value::Bool(true),
        -2 => Value::Bool(false),
        -3 | -5 => Value::Null,
        -4 => Value::String(String::new()),
        n if n >= 0 => dict.get(n as usize).cloned().unwrap_or(Value::Null),
        _ => Value::Null,
    }
}

/// IDA 0xa621f0 | Recursively builds `serde_json::Value` from the tokenized AST stream.
fn sub_a621f0(tokens: &[AstToken], pos: &mut usize, dict: &[Value]) -> Result<Value, String> {
    if *pos >= tokens.len() {
        return Err("jsonpack: malformed (unexpected EOF)".to_string());
    }
    let tok = tokens[*pos];
    *pos += 1;
    match tok {
        AstToken::Index(idx) => Ok(sub_a628f0(dict, idx)),
        AstToken::ObjectStart => {
            let mut map = Map::new();
            while *pos < tokens.len() {
                match tokens[*pos] {
                    AstToken::Close => {
                        *pos += 1;
                        return Ok(Value::Object(map));
                    }
                    AstToken::Index(key_idx) => {
                        *pos += 1;
                        // C (0xa621f0 line 102): v20 == -4 => empty string key ""
                        let key = if key_idx == -4 {
                            String::new()
                        } else if key_idx >= 0 {
                            match dict.get(key_idx as usize) {
                                Some(Value::String(s)) => s.clone(),
                                Some(Value::Number(n)) => n.to_string(),
                                _ => {
                                    return Err(format!(
                                        "jsonpack: malformed object key index {key_idx}"
                                    ))
                                }
                            }
                        } else {
                            return Err(format!("jsonpack: invalid negative key index {key_idx}"));
                        };
                        let val = sub_a621f0(tokens, pos, dict)?;
                        map.insert(key, val);
                    }
                    other => {
                        return Err(format!(
                            "jsonpack: malformed object expected key, got {other:?}"
                        ))
                    }
                }
            }
            Ok(Value::Object(map))
        }
        AstToken::ArrayStart => {
            let mut arr = Vec::new();
            while *pos < tokens.len() {
                if tokens[*pos] == AstToken::Close {
                    *pos += 1;
                    return Ok(Value::Array(arr));
                }
                let val = sub_a621f0(tokens, pos, dict)?;
                arr.push(val);
            }
            Ok(Value::Array(arr))
        }
        AstToken::Close => Err("jsonpack: malformed unexpected ']'".to_string()),
    }
}

/// IDA 0xa5f550 | `crates/kr-data/src/spins.rs:88` (`jsonpack::unpack`)
/// Decodes Krunker's 4-section `^`-delimited jsonpack payload (`/data/skins`, `/data/spins`).
pub fn unpack_jsonpack(input: &str) -> Result<Value, String> {
    // C (0xa5f550 line 471): split on '^' (94 / 0x5E); require >= 4 parts
    let parts: Vec<&str> = input.split('^').collect();
    if parts.len() < 4 {
        return Err("jsonpack: malformed (fewer than 4 '^' sections)".to_string());
    }

    let mut dict: Vec<Value> = Vec::new();

    // Section 0: string dictionary (split on '|' 0x7C)
    if !parts[0].is_empty() {
        for raw in parts[0].split('|') {
            dict.push(Value::String(decode_dict_string(raw)));
        }
    }

    // Section 1: base-36 integer dictionary (split on '|')
    if !parts[1].is_empty() {
        for raw in parts[1].split('|') {
            match parse_base36_i64(raw) {
                Some(n) => dict.push(Value::Number(Number::from(n))),
                None => dict.push(Value::Null),
            }
        }
    }

    // Section 2: f64 float dictionary (split on '|', reject NaN/Inf)
    if !parts[2].is_empty() {
        for raw in parts[2].split('|') {
            match raw.parse::<f64>().ok().and_then(Number::from_f64) {
                Some(n) => dict.push(Value::Number(n)),
                None => dict.push(Value::Null),
            }
        }
    }

    // Section 3: AST tokenizer (0xa5f550 line 1465: delimiters '@', '$', ']', '|')
    let mut tokens: Vec<AstToken> = Vec::new();
    let mut buf = String::new();
    for ch in parts[3].chars() {
        match ch {
            '@' | '$' | ']' | '|' => {
                if !buf.is_empty() {
                    let idx = parse_base36_i64(&buf)
                        .ok_or_else(|| format!("jsonpack: bad AST token '{buf}'"))?;
                    tokens.push(AstToken::Index(idx));
                    buf.clear();
                }
                match ch {
                    '@' => tokens.push(AstToken::ArrayStart),
                    '$' => tokens.push(AstToken::ObjectStart),
                    ']' => tokens.push(AstToken::Close),
                    '|' => {}
                    _ => unreachable!(),
                }
            }
            other => buf.push(other),
        }
    }
    if !buf.is_empty() {
        let idx = parse_base36_i64(&buf)
            .ok_or_else(|| format!("jsonpack: bad trailing AST token '{buf}'"))?;
        tokens.push(AstToken::Index(idx));
    }

    let mut pos = 0;
    sub_a621f0(&tokens, &mut pos, &dict)
}

/// Real decoded skin entry from `/data/skins` (preserves all 218 recovered fields in `raw`).
#[derive(Debug, Clone)]
pub struct SkinEntry {
    pub id: i64,
    pub name: String,
    pub rarity: i64,
    pub seas: Option<i64>,
    pub weapon: Option<i64>,
    pub thumbnail: Option<String>,
    pub tradable: bool,
    pub creator: Option<String>,
    pub raw: Map<String, Value>,
}

// ADAPTER wrapping IDA 0xa5f550, 0x1350390 (/data/skins jsonpack -> Vec<SkinEntry>)
pub fn decode_skins_catalog(jsonpack: &str) -> Result<Vec<SkinEntry>, String> {
    let val = unpack_jsonpack(jsonpack)?;
    let arr = val
        .as_array()
        .ok_or_else(|| "skins jsonpack root is not an array".to_string())?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        if let Some(obj) = item.as_object() {
            out.push(SkinEntry {
                id: obj.get("id").and_then(Value::as_i64).unwrap_or(-1),
                name: obj
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                rarity: obj.get("rarity").and_then(Value::as_i64).unwrap_or(0),
                seas: obj.get("seas").and_then(Value::as_i64),
                weapon: obj.get("weapon").and_then(Value::as_i64),
                thumbnail: obj
                    .get("thumbnail")
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned),
                tradable: obj.get("tradable").and_then(Value::as_bool).unwrap_or(false),
                creator: obj
                    .get("creator")
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned),
                raw: obj.clone(),
            });
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::Path;

    #[test]
    fn test_decode_real_skins_jsonpack() {
        let pack_path = Path::new("/home/dev/src/krunker-frontend/traffic/skins.jsonpack");
        let json_path = Path::new("/home/dev/src/krunker-frontend/traffic/skins.json");
        if !pack_path.exists() {
            return;
        }
        let raw_pack = fs::read_to_string(pack_path).expect("read skins.jsonpack");
        assert_eq!(raw_pack.len(), 1_304_360);

        let decoded = unpack_jsonpack(&raw_pack).expect("unpack skins.jsonpack");
        let skins = decode_skins_catalog(&raw_pack).expect("decode skins catalog");
        assert_eq!(skins.len(), 8_209);
        assert_eq!(skins[0].id, 0);
        assert_eq!(skins[0].name, "Arctic Hunt");
        assert_eq!(skins[0].rarity, 1);
        assert!(skins[0].tradable);
        assert_eq!(skins[500].name, "Arctic");
        assert_eq!(skins[500].creator.as_deref(), Some("Blitz-."));

        if json_path.exists() {
            let expected: Value =
                serde_json::from_str(&fs::read_to_string(json_path).expect("read skins.json"))
                    .expect("parse reference skins.json");
            assert_eq!(decoded, expected, "decoded skins.jsonpack must match skins.json 100%");
        }
    }

    #[test]
    fn test_decode_real_spins_jsonpack() {
        let pack_path = Path::new("/home/dev/src/krunker-frontend/traffic/spins.jsonpack");
        let json_path = Path::new("/home/dev/src/krunker-frontend/traffic/spins.json");
        if !pack_path.exists() {
            return;
        }
        let raw_pack = fs::read_to_string(pack_path).expect("read spins.jsonpack");
        assert_eq!(raw_pack.len(), 15_786);

        let decoded = unpack_jsonpack(&raw_pack).expect("unpack spins.jsonpack");
        let obj = decoded.as_object().expect("spins root is object");
        assert!(obj.contains_key("itemPools"));
        assert!(obj.contains_key("wheels"));

        if json_path.exists() {
            let expected: Value =
                serde_json::from_str(&fs::read_to_string(json_path).expect("read spins.json"))
                    .expect("parse reference spins.json");
            assert_eq!(decoded, expected, "decoded spins.jsonpack must match spins.json 100%");
        }
    }
}
