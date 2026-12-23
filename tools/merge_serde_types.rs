// Pure Rust merger for IDA-recovered serde layouts into rust-types.json.
// Zero external dependencies. Reads:
//   - /home/dev/src/krunker-beta/decompile/types/rust-types.json
//   - /home/dev/src/krunker-beta/decompile/types/serde-recovered.json
// Enriches ONLY name-only serde structs (size == null && fields.is_empty())
// and empty-variant enums (variants.is_empty()). Never modifies pinned native,
// ABI, or WGSL structs, nor PrefabGen.
// Writes updated rust-types.json back and copies it to
// /home/dev/src/krunker-rs/_meta/rust-types.json.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

const RUST_TYPES_PATH: &str = "/home/dev/src/krunker-beta/decompile/types/rust-types.json";
const RECOVERED_PATH: &str = "/home/dev/src/krunker-beta/decompile/types/serde-recovered.json";
const META_OUT_PATH: &str = "/home/dev/src/krunker-rs/_meta/rust-types.json";

#[derive(Debug, Clone)]
enum JsonVal {
    Null,
    Bool(bool),
    Int(i64),
    Str(String),
    Arr(Vec<JsonVal>),
    Obj(Vec<(String, JsonVal)>),
}

impl JsonVal {
    fn as_obj(&self) -> Option<&[(String, JsonVal)]> {
        match self {
            JsonVal::Obj(v) => Some(v),
            _ => None,
        }
    }
    fn as_obj_mut(&mut self) -> Option<&mut Vec<(String, JsonVal)>> {
        match self {
            JsonVal::Obj(v) => Some(v),
            _ => None,
        }
    }
    fn as_arr(&self) -> Option<&[JsonVal]> {
        match self {
            JsonVal::Arr(v) => Some(v),
            _ => None,
        }
    }
    fn as_arr_mut(&mut self) -> Option<&mut Vec<JsonVal>> {
        match self {
            JsonVal::Arr(v) => Some(v),
            _ => None,
        }
    }
    fn as_str(&self) -> Option<&str> {
        match self {
            JsonVal::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }
    fn is_null(&self) -> bool {
        matches!(self, JsonVal::Null)
    }
    fn get(&self, key: &str) -> Option<&JsonVal> {
        let pairs = self.as_obj()?;
        for (k, v) in pairs {
            if k == key {
                return Some(v);
            }
        }
        None
    }
    fn set(&mut self, key: &str, val: JsonVal) {
        if let Some(pairs) = self.as_obj_mut() {
            for (k, v) in pairs.iter_mut() {
                if k == key {
                    *v = val;
                    return;
                }
            }
            pairs.push((key.to_string(), val));
        }
    }
}

struct JsonParser<'a> {
    src: &'a str,
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn new(src: &'a str) -> Self {
        Self {
            src,
            bytes: src.as_bytes(),
            pos: 0,
        }
    }
    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }
    fn parse_value(&mut self) -> Result<JsonVal, String> {
        self.skip_ws();
        match self.peek() {
            Some(b'{') => self.parse_object(),
            Some(b'[') => self.parse_array(),
            Some(b'"') => self.parse_string().map(JsonVal::Str),
            Some(b't') => {
                if self.src[self.pos..].starts_with("true") {
                    self.pos += 4;
                    Ok(JsonVal::Bool(true))
                } else {
                    Err(format!("expected true at {}", self.pos))
                }
            }
            Some(b'f') => {
                if self.src[self.pos..].starts_with("false") {
                    self.pos += 5;
                    Ok(JsonVal::Bool(false))
                } else {
                    Err(format!("expected false at {}", self.pos))
                }
            }
            Some(b'n') => {
                if self.src[self.pos..].starts_with("null") {
                    self.pos += 4;
                    Ok(JsonVal::Null)
                } else {
                    Err(format!("expected null at {}", self.pos))
                }
            }
            Some(b'-') | Some(b'0'..=b'9') => self.parse_number(),
            other => Err(format!("unexpected byte {:?} at {}", other, self.pos)),
        }
    }
    fn parse_string(&mut self) -> Result<String, String> {
        if self.peek() != Some(b'"') {
            return Err(format!("expected '\"' at {}", self.pos));
        }
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if b == b'"' {
                self.pos += 1;
                return Ok(out);
            }
            if b == b'\\' {
                self.pos += 1;
                if self.pos >= self.bytes.len() {
                    return Err("unterminated escape".to_string());
                }
                match self.bytes[self.pos] {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'b' => out.push('\u{0008}'),
                    b'f' => out.push('\u{000c}'),
                    b'u' => {
                        if self.pos + 4 >= self.bytes.len() {
                            return Err("truncated unicode escape".to_string());
                        }
                        let hex = &self.src[self.pos + 1..self.pos + 5];
                        let code = u32::from_str_radix(hex, 16)
                            .map_err(|_| format!("bad unicode escape {}", hex))?;
                        if let Some(ch) = char::from_u32(code) {
                            out.push(ch);
                        }
                        self.pos += 4;
                    }
                    other => out.push(other as char),
                }
                self.pos += 1;
            } else {
                let ch = self.src[self.pos..]
                    .chars()
                    .next()
                    .ok_or_else(|| "invalid utf8".to_string())?;
                out.push(ch);
                self.pos += ch.len_utf8();
            }
        }
        Err("unterminated string".to_string())
    }
    fn parse_number(&mut self) -> Result<JsonVal, String> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        while let Some(b) = self.peek() {
            if b.is_ascii_digit() || b == b'.' || b == b'e' || b == b'E' || b == b'+' || b == b'-'
            {
                self.pos += 1;
            } else {
                break;
            }
        }
        let tok = &self.src[start..self.pos];
        let val = tok
            .parse::<i64>()
            .map_err(|_| format!("bad integer {} at {}", tok, start))?;
        Ok(JsonVal::Int(val))
    }
    fn parse_array(&mut self) -> Result<JsonVal, String> {
        self.pos += 1;
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(JsonVal::Arr(items));
        }
        loop {
            items.push(self.parse_value()?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    break;
                }
                other => return Err(format!("expected ',' or ']' got {:?} at {}", other, self.pos)),
            }
        }
        Ok(JsonVal::Arr(items))
    }
    fn parse_object(&mut self) -> Result<JsonVal, String> {
        self.pos += 1;
        let mut pairs = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(JsonVal::Obj(pairs));
        }
        loop {
            self.skip_ws();
            let key = self.parse_string()?;
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err(format!("expected ':' at {}", self.pos));
            }
            self.pos += 1;
            let val = self.parse_value()?;
            pairs.push((key, val));
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    break;
                }
                other => return Err(format!("expected ',' or '}}' got {:?} at {}", other, self.pos)),
            }
        }
        Ok(JsonVal::Obj(pairs))
    }
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn is_inline_obj(v: &JsonVal) -> bool {
    match v {
        JsonVal::Obj(pairs) => {
            // Render compact field objects on a single line
            pairs.len() <= 6
                && pairs.iter().all(|(_, val)| {
                    matches!(
                        val,
                        JsonVal::Null | JsonVal::Bool(_) | JsonVal::Int(_) | JsonVal::Str(_)
                    )
                })
                && pairs.iter().any(|(k, _)| k == "rust_type")
        }
        _ => false,
    }
}

fn is_inline_arr(v: &JsonVal) -> bool {
    match v {
        JsonVal::Arr(items) => {
            items.is_empty()
                || items
                    .iter()
                    .all(|x| matches!(x, JsonVal::Str(_) | JsonVal::Int(_) | JsonVal::Bool(_)))
        }
        _ => false,
    }
}

fn write_json(val: &JsonVal, indent: usize, out: &mut String) {
    match val {
        JsonVal::Null => out.push_str("null"),
        JsonVal::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        JsonVal::Int(n) => out.push_str(&n.to_string()),
        JsonVal::Str(s) => out.push_str(&json_escape(s)),
        JsonVal::Arr(items) => {
            if items.is_empty() {
                out.push_str("[]");
                return;
            }
            if is_inline_arr(val) {
                out.push('[');
                for (i, it) in items.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    write_json(it, indent, out);
                }
                out.push(']');
                return;
            }
            out.push_str("[\n");
            let child_indent = indent + 2;
            for (i, it) in items.iter().enumerate() {
                for _ in 0..child_indent {
                    out.push(' ');
                }
                write_json(it, child_indent, out);
                if i + 1 < items.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            for _ in 0..indent {
                out.push(' ');
            }
            out.push(']');
        }
        JsonVal::Obj(pairs) => {
            if pairs.is_empty() {
                out.push_str("{}");
                return;
            }
            if is_inline_obj(val) {
                out.push('{');
                for (i, (k, v)) in pairs.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    out.push_str(&json_escape(k));
                    out.push_str(": ");
                    write_json(v, indent, out);
                }
                out.push('}');
                return;
            }
            out.push_str("{\n");
            let child_indent = indent + 2;
            for (i, (k, v)) in pairs.iter().enumerate() {
                for _ in 0..child_indent {
                    out.push(' ');
                }
                out.push_str(&json_escape(k));
                out.push_str(": ");
                write_json(v, child_indent, out);
                if i + 1 < pairs.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            for _ in 0..indent {
                out.push(' ');
            }
            out.push('}');
        }
    }
}

fn sanitize_rust_field_name(raw: &str, used: &mut BTreeSet<String>) -> String {
    let mut s = String::with_capacity(raw.len() + 2);
    for (idx, ch) in raw.chars().enumerate() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            if idx == 0 && ch.is_ascii_digit() {
                s.push('_');
            }
            s.push(ch);
        } else {
            s.push('_');
        }
    }
    if s.is_empty() || s == "_" {
        s = "_field".to_string();
    }
    let base = s.clone();
    let mut suffix = 2usize;
    while used.contains(&s) {
        s = format!("{}_{}", base, suffix);
        suffix += 1;
    }
    used.insert(s.clone());
    s
}

struct RecoveredField {
    name: String,
    rust_type: String,
}

struct RecoveredStruct {
    visit_map_ea: String,
    fields: Vec<RecoveredField>,
}

struct RecoveredEnum {
    variants: Vec<String>,
    evidence: String,
}

fn main() {
    let rt_text = fs::read_to_string(RUST_TYPES_PATH).expect("read rust-types.json");
    let rec_text = fs::read_to_string(RECOVERED_PATH).expect("read serde-recovered.json");

    let mut rt_root = JsonParser::new(&rt_text)
        .parse_value()
        .expect("parse rust-types.json");
    let rec_root = JsonParser::new(&rec_text)
        .parse_value()
        .expect("parse serde-recovered.json");

    // Load recovered structs
    let mut rec_structs: BTreeMap<String, RecoveredStruct> = BTreeMap::new();
    if let Some(pairs) = rec_root.get("structs").and_then(|v| v.as_obj()) {
        for (name, obj) in pairs {
            if obj.get("status").and_then(|v| v.as_str()) != Some("recovered") {
                continue;
            }
            let visit_map_ea = obj
                .get("visit_map_ea")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let mut fields = Vec::new();
            if let Some(farr) = obj.get("fields").and_then(|v| v.as_arr()) {
                for f in farr {
                    let fname = f.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
                    let rty = f
                        .get("rust_type")
                        .and_then(|v| v.as_str())
                        .unwrap_or("Unresolved")
                        .to_string();
                    if !fname.is_empty() {
                        fields.push(RecoveredField {
                            name: fname,
                            rust_type: rty,
                        });
                    }
                }
            }
            if !fields.is_empty() {
                rec_structs.insert(name.clone(), RecoveredStruct { visit_map_ea, fields });
            }
        }
    }

    // Load recovered enums
    let mut rec_enums: BTreeMap<String, RecoveredEnum> = BTreeMap::new();
    if let Some(pairs) = rec_root.get("enums").and_then(|v| v.as_obj()) {
        for (name, obj) in pairs {
            let mut variants = Vec::new();
            if let Some(varr) = obj.get("variants").and_then(|v| v.as_arr()) {
                for v in varr {
                    if let Some(s) = v.as_str() {
                        variants.push(s.to_string());
                    }
                }
            }
            let evidence = obj
                .get("evidence")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            rec_enums.insert(name.clone(), RecoveredEnum { variants, evidence });
        }
    }

    let mut structs_checked = 0usize;
    let mut structs_enriched = 0usize;
    let mut total_fields_merged = 0usize;
    let mut typed_fields_merged = 0usize;
    let mut unresolved_fields_merged = 0usize;
    let mut enums_checked = 0usize;
    let mut enums_enriched = 0usize;

    // Enrich types array in place
    if let Some(types_val) = rt_root
        .as_obj_mut()
        .and_then(|pairs| pairs.iter_mut().find(|(k, _)| k == "types").map(|(_, v)| v))
    {
        if let Some(types_arr) = types_val.as_arr_mut() {
            for item in types_arr.iter_mut() {
                let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
                let kind = item.get("kind").and_then(|v| v.as_str()).unwrap_or("").to_string();
                let confidence = item
                    .get("confidence")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let size_is_null = item.get("size").map(|v| v.is_null()).unwrap_or(true);
                let fields_empty = item
                    .get("fields")
                    .and_then(|v| v.as_arr())
                    .map(|a| a.is_empty())
                    .unwrap_or(true);
                let variants_empty = item
                    .get("variants")
                    .and_then(|v| v.as_arr())
                    .map(|a| a.is_empty())
                    .unwrap_or(true);

                // Never overwrite pinned native/ABI/WGSL structs or PrefabGen
                if kind == "struct" && confidence == "name-only" && size_is_null && fields_empty {
                    structs_checked += 1;
                    if let Some(rec) = rec_structs.get(&name) {
                        let mut used_names = BTreeSet::new();
                        let mut field_vals = Vec::with_capacity(rec.fields.len());
                        let mut renamed_notes = Vec::new();
                        for rf in &rec.fields {
                            let safe_name = sanitize_rust_field_name(&rf.name, &mut used_names);
                            if safe_name != rf.name {
                                renamed_notes.push(format!("{}->{}", rf.name, safe_name));
                            }
                            if rf.rust_type != "Unresolved" {
                                typed_fields_merged += 1;
                            } else {
                                unresolved_fields_merged += 1;
                            }
                            total_fields_merged += 1;
                            field_vals.push(JsonVal::Obj(vec![
                                ("name".to_string(), JsonVal::Str(safe_name)),
                                ("offset".to_string(), JsonVal::Null),
                                ("size".to_string(), JsonVal::Null),
                                ("rust_type".to_string(), JsonVal::Str(rf.rust_type.clone())),
                                ("c_type".to_string(), JsonVal::Str(String::new())),
                            ]));
                        }
                        item.set("fields", JsonVal::Arr(field_vals));
                        let old_source = item
                            .get("source")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        if !old_source.contains("IDA visit_map") {
                            item.set(
                                "source",
                                JsonVal::Str(format!(
                                    "{}; IDA visit_map {}",
                                    old_source, rec.visit_map_ea
                                )),
                            );
                        }
                        let old_notes = item
                            .get("notes")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        let mut extra = format!(
                            "IDA recovered {} serde fields from {}",
                            rec.fields.len(),
                            rec.visit_map_ea
                        );
                        if !renamed_notes.is_empty() {
                            extra.push_str(&format!(" (wire renames: {})", renamed_notes.join(", ")));
                        }
                        if !old_notes.contains("IDA recovered") {
                            item.set("notes", JsonVal::Str(format!("{}; {}", old_notes, extra)));
                        }
                        structs_enriched += 1;
                    }
                } else if kind == "enum" && variants_empty && name != "PrefabGen" {
                    enums_checked += 1;
                    if let Some(rec) = rec_enums.get(&name) {
                        if !rec.variants.is_empty() {
                            let vvals = rec
                                .variants
                                .iter()
                                .map(|s| JsonVal::Str(s.clone()))
                                .collect();
                            item.set("variants", JsonVal::Arr(vvals));
                            enums_enriched += 1;
                        }
                        if !rec.evidence.is_empty() {
                            let old_notes = item
                                .get("notes")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string();
                            if !old_notes.contains(&rec.evidence) {
                                item.set(
                                    "notes",
                                    JsonVal::Str(format!("{}; IDA check: {}", old_notes, rec.evidence)),
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    // Update meta counters
    if let Some(meta_val) = rt_root
        .as_obj_mut()
        .and_then(|pairs| pairs.iter_mut().find(|(k, _)| k == "meta").map(|(_, v)| v))
    {
        meta_val.set(
            "ida_serde_enriched_structs",
            JsonVal::Int(structs_enriched as i64),
        );
        meta_val.set(
            "ida_serde_fields_recovered",
            JsonVal::Int(total_fields_merged as i64),
        );
        meta_val.set(
            "ida_serde_typed_fields",
            JsonVal::Int(typed_fields_merged as i64),
        );
    }

    let mut out_json = String::with_capacity(rt_text.len() + 65536);
    write_json(&rt_root, 0, &mut out_json);
    out_json.push('\n');

    // Re-parse our own output to guarantee valid JSON before writing
    JsonParser::new(&out_json)
        .parse_value()
        .expect("validate generated rust-types.json");

    fs::write(RUST_TYPES_PATH, &out_json).expect("write rust-types.json");
    if let Some(parent) = Path::new(META_OUT_PATH).parent() {
        fs::create_dir_all(parent).expect("create _meta dir");
    }
    fs::write(META_OUT_PATH, &out_json).expect("write _meta/rust-types.json");

    println!(
        "merge_serde_types: checked={} structs, enriched={} structs, fields={} (typed={}, unresolved={}), enums_checked={}, enums_enriched={}",
        structs_checked,
        structs_enriched,
        total_fields_merged,
        typed_fields_merged,
        unresolved_fields_merged,
        enums_checked,
        enums_enriched
    );
}
