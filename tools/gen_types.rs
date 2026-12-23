// Pure Rust type emitter for krunker-rs.
// Reads `rust-types.json` (zero external dependencies, hand-rolled JSON parser),
// emits Rust type definitions into the recovered crate/module files, creates
// missing module files and `pub mod` declarations in parent `lib.rs` files,
// and writes `_meta/type-stats.{json,tsv}` and `_meta/TYPES.md`.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const WORKSPACE_ROOT: &str = "/home/dev/src/krunker-rs";
const DEFAULT_INPUT: &str = "/home/dev/src/krunker-beta/decompile/types/rust-types.json";
const TYPES_BEGIN: &str = "// --- GENERATED TYPES BEGIN (from _meta/rust-types.json) ---";
const TYPES_END: &str = "// --- GENERATED TYPES END ---";
const STUB_MARKER: &str = "// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---";

#[derive(Debug, Clone)]
enum JsonVal {
    Null,
    Bool(#[allow(dead_code)] bool),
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
    fn as_arr(&self) -> Option<&[JsonVal]> {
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
    fn as_u64(&self) -> Option<u64> {
        match self {
            JsonVal::Int(n) if *n >= 0 => Some(*n as u64),
            _ => None,
        }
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
        self.pos += 1; // '['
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
                Some(b',') => {
                    self.pos += 1;
                }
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
        self.pos += 1; // '{'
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
                Some(b',') => {
                    self.pos += 1;
                }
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

#[derive(Debug, Clone)]
struct FieldSpec {
    name: String,
    offset: Option<u64>,
    size: Option<u64>,
    rust_type: String,
    c_type: String,
}

#[derive(Debug, Clone)]
struct TypeSpec {
    name: String,
    orig_crate: String,
    orig_module: String,
    kind: String,
    size: Option<u64>,
    confidence: String,
    source: String,
    notes: String,
    variants: Vec<String>,
    fields: Vec<FieldSpec>,
}

#[derive(Debug, Clone)]
struct EmittedRecord {
    emitted_name: String,
    orig_name: String,
    target_crate: String,
    target_module: String,
    target_file: String,
    kind: String,
    field_count: usize,
    typed_serde_fields: usize,
    unresolved_serde_fields: usize,
    pinned: bool,
    confidence: String,
    size: Option<u64>,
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

fn parse_types_json(path: &Path) -> Vec<TypeSpec> {
    let text = fs::read_to_string(path).expect("read rust-types.json");
    let mut parser = JsonParser::new(&text);
    let root = parser.parse_value().expect("parse rust-types.json");
    let types_arr = root
        .get("types")
        .and_then(|v| v.as_arr())
        .expect("types array");

    let mut out = Vec::with_capacity(types_arr.len());
    for item in types_arr {
        let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let orig_crate = item.get("crate").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let orig_module = item.get("module").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let kind = item.get("kind").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let size = item.get("size").and_then(|v| v.as_u64());
        let confidence = item
            .get("confidence")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_string();
        let source = item
            .get("source")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let notes = item
            .get("notes")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let mut variants = Vec::new();
        if let Some(varr) = item.get("variants").and_then(|v| v.as_arr()) {
            for v in varr {
                if let Some(s) = v.as_str() {
                    variants.push(s.to_string());
                }
            }
        }

        let mut fields = Vec::new();
        if let Some(farr) = item.get("fields").and_then(|v| v.as_arr()) {
            for f in farr {
                let fname = f.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
                let offset = f.get("offset").and_then(|v| v.as_u64());
                let fsize = f.get("size").and_then(|v| v.as_u64());
                let rust_type = f
                    .get("rust_type")
                    .and_then(|v| v.as_str())
                    .unwrap_or("u64")
                    .to_string();
                let c_type = f
                    .get("c_type")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                fields.push(FieldSpec {
                    name: fname,
                    offset,
                    size: fsize,
                    rust_type,
                    c_type,
                });
            }
        }

        out.push(TypeSpec {
            name,
            orig_crate,
            orig_module,
            kind,
            size,
            confidence,
            source,
            notes,
            variants,
            fields,
        });
    }
    out
}

fn route_type(t: &TypeSpec) -> (String, String, String) {
    if t.kind == "abi_struct" || t.orig_crate == "alloc" || t.orig_crate == "core" {
        return (
            "kr-platform".to_string(),
            "abi".to_string(),
            "crates/kr-platform/src/abi.rs".to_string(),
        );
    }
    let module = if t.orig_module == "unknown" || t.orig_module.is_empty() {
        "serde_types".to_string()
    } else {
        t.orig_module.clone()
    };
    let rel_path = format!("crates/{}/src/{}.rs", t.orig_crate, module);
    (t.orig_crate.clone(), module, rel_path)
}

fn sanitize_field_ident(raw: &str) -> String {
    match raw {
        "self" | "Self" | "super" | "crate" => format!("{}_", raw),
        "type" | "match" | "fn" | "mod" | "pub" | "impl" | "struct" | "enum" | "loop" | "in"
        | "ref" | "move" | "use" | "as" | "where" | "async" | "await" | "dyn" | "break"
        | "const" | "continue" | "else" | "extern" | "false" | "for" | "if" | "let" | "mut"
        | "return" | "static" | "trait" | "true" | "unsafe" | "while" | "abstract" | "become"
        | "box" | "do" | "final" | "macro" | "override" | "priv" | "try" | "typeof"
        | "unsized" | "virtual" | "yield" | "gen" => format!("r#{}", raw),
        _ => raw.to_string(),
    }
}

fn needs_allow_camel(name: &str) -> bool {
    name.contains('_')
        || name
            .chars()
            .next()
            .map(|c| !c.is_ascii_uppercase())
            .unwrap_or(false)
}

fn map_wgsl_field_type(f: &FieldSpec) -> (String, Option<String>) {
    if f.size.is_none() {
        if f.rust_type.contains("mat4x4<f32>") {
            return (
                "*const [[f32; 4]; 4]".to_string(),
                Some(format!("WGSL runtime-sized {}", f.rust_type)),
            );
        }
        if f.rust_type.contains("vec4<f32>") {
            return (
                "*const [f32; 4]".to_string(),
                Some(format!("WGSL runtime-sized {}", f.rust_type)),
            );
        }
        return (
            "*const core::ffi::c_void".to_string(),
            Some(format!("WGSL runtime-sized {}", f.rust_type)),
        );
    }
    if f.rust_type == "bool" && f.size == Some(4) {
        return ("u32".to_string(), Some("WGSL bool (4 bytes)".to_string()));
    }
    if f.rust_type.starts_with("array<") && f.size == Some(4) {
        return (
            "u32".to_string(),
            Some(format!("WGSL {}", f.rust_type)),
        );
    }
    (f.rust_type.clone(), None)
}

fn map_native_field_type(f: &FieldSpec) -> (String, Option<String>) {
    match f.c_type.as_str() {
        "RustVec" => (
            "RustVec".to_string(),
            Some(format!("Rust type: {}", f.rust_type)),
        ),
        "RustString" => (
            "RustString".to_string(),
            Some(format!("Rust type: {}", f.rust_type)),
        ),
        "RustSlice" => (
            "RustSlice".to_string(),
            Some(format!("Rust type: {}", f.rust_type)),
        ),
        _ => (f.rust_type.clone(), None),
    }
}

fn ensure_mod_in_lib(root: &Path, crate_name: &str, module_name: &str) {
    let lib_path = root.join(format!("crates/{}/src/lib.rs", crate_name));
    let content = fs::read_to_string(&lib_path).expect("read crate lib.rs");
    let decl = format!("pub mod {};", module_name);
    if content.lines().any(|l| l.trim() == decl) {
        return;
    }

    let (before_stub, after_stub) = match content.find(STUB_MARKER) {
        Some(pos) => (&content[..pos], Some(&content[pos..])),
        None => (content.as_str(), None),
    };

    let mut header_lines: Vec<String> = Vec::new();
    let mut mod_lines: Vec<String> = Vec::new();
    let mut tail_lines: Vec<String> = Vec::new();
    let mut seen_mod = false;

    for line in before_stub.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("pub mod ") && trimmed.ends_with(';') {
            seen_mod = true;
            mod_lines.push(trimmed.to_string());
        } else if !seen_mod {
            header_lines.push(line.to_string());
        } else {
            tail_lines.push(line.to_string());
        }
    }

    mod_lines.push(decl);
    mod_lines.sort();
    mod_lines.dedup();

    let mut out = String::new();
    while header_lines.last().map(|s| s.trim().is_empty()).unwrap_or(false) {
        header_lines.pop();
    }
    for l in &header_lines {
        out.push_str(l);
        out.push('\n');
    }
    if !header_lines.is_empty() {
        out.push('\n');
    }
    for m in &mod_lines {
        out.push_str(m);
        out.push('\n');
    }
    let tail_joined = tail_lines.join("\n");
    let tail_trimmed = tail_joined.trim();
    if !tail_trimmed.is_empty() {
        out.push('\n');
        out.push_str(tail_trimmed);
        out.push('\n');
    }
    if let Some(stub_part) = after_stub {
        out.push('\n');
        out.push_str(stub_part.trim_start_matches('\n'));
    }

    fs::write(&lib_path, &out).expect("write updated lib.rs");
}

fn emit_file_block(
    target_crate: &str,
    target_module: &str,
    target_file: &str,
    types: &[TypeSpec],
    records: &mut Vec<EmittedRecord>,
) -> String {
    let mut body = String::new();
    let mut uses_rust_vec = false;
    let mut uses_rust_string = false;
    let mut uses_unresolved = false;
    let mut seen_names: BTreeMap<String, usize> = BTreeMap::new();

    // Helper type for kr-protocol::demo where DemoFrame references `*const DemoEvent`.
    if target_crate == "kr-protocol" && target_module == "demo" {
        body.push_str("/// 40-byte decoded demo event element referenced by `DemoFrame::events_ptr`.\n");
        body.push_str("#[repr(C)]\n");
        body.push_str("#[derive(Debug, Clone, Copy, PartialEq, Eq)]\n");
        body.push_str("pub struct DemoEvent {\n");
        body.push_str("    pub raw: [u8; 40],\n");
        body.push_str("}\n");
        body.push_str("const _: () = assert!(core::mem::size_of::<DemoEvent>() == 40);\n\n");
    }

    if target_crate == "kr-platform" && target_module == "abi" {
        body.push_str(
            "/// Placeholder type for unrecovered serde struct fields whose native Rust type is unknown.\n",
        );
        body.push_str("pub type Unresolved = u64;\n\n");
    }

    for t in types {
        let count = seen_names.entry(t.name.clone()).or_insert(0);
        *count += 1;
        let emitted_name = if *count == 1 {
            t.name.clone()
        } else {
            format!("{}{}", t.name, *count)
        };

        let pinned = t.confidence == "exact" || t.confidence == "offset-inferred";
        let mut emitted_field_count = 0usize;
        let mut typed_serde_fields = 0usize;
        let mut unresolved_serde_fields = 0usize;

        // Doc comments
        body.push_str(&format!(
            "/// Recovered `{}` (`{}::{}`, kind: `{}`, confidence: `{}`",
            t.name, t.orig_crate, t.orig_module, t.kind, t.confidence
        ));
        if let Some(sz) = t.size {
            body.push_str(&format!(", size: {} bytes", sz));
        } else {
            body.push_str(", size: unknown");
        }
        body.push_str(").\n");
        if !t.source.is_empty() {
            body.push_str(&format!("/// Source: {}\n", t.source));
        }
        if !t.notes.is_empty() {
            body.push_str(&format!("/// Notes: {}\n", t.notes));
        }
        if emitted_name != t.name {
            body.push_str(&format!(
                "/// Disambiguated from duplicate WGSL/type name `{}`.\n",
                t.name
            ));
        }

        if needs_allow_camel(&emitted_name) {
            body.push_str("#[allow(non_camel_case_types)]\n");
        }

        match t.kind.as_str() {
            "abi_struct" => {
                body.push_str("#[repr(C)]\n");
                body.push_str("#[derive(Debug, Clone, Copy, PartialEq)]\n");
                body.push_str(&format!("pub struct {} {{\n", emitted_name));
                for f in &t.fields {
                    let fname = sanitize_field_ident(&f.name);
                    let off = f.offset.unwrap_or(0);
                    body.push_str(&format!(
                        "    pub {}: {}, // +0x{:x} ({})\n",
                        fname, f.rust_type, off, off
                    ));
                    emitted_field_count += 1;
                }
                body.push_str("}\n");
                if let Some(sz) = t.size {
                    body.push_str(&format!(
                        "const _: () = assert!(core::mem::size_of::<{}>() == {});\n",
                        emitted_name, sz
                    ));
                }
                body.push('\n');
            }
            "struct" if pinned && !t.fields.is_empty() => {
                body.push_str("#[repr(C)]\n");
                body.push_str("#[derive(Debug, Clone, Copy, PartialEq)]\n");
                body.push_str(&format!("pub struct {} {{\n", emitted_name));

                let mut sorted_fields = t.fields.clone();
                sorted_fields.sort_by_key(|f| f.offset.unwrap_or(0));

                let mut cur_off = 0u64;
                let mut pad_idx = 0usize;

                for f in &sorted_fields {
                    let off = f.offset.unwrap_or(cur_off);
                    let fsize = f.size.unwrap_or(0);
                    let (rust_ty, comment_opt) = map_native_field_type(f);

                    if off < cur_off {
                        body.push_str(&format!(
                            "    // union overlap at +0x{:x} ({}): {} ({})\n",
                            off, off, f.name, f.rust_type
                        ));
                        emitted_field_count += 1;
                        continue;
                    }

                    if rust_ty == "RustVec" {
                        uses_rust_vec = true;
                    } else if rust_ty == "RustString" {
                        uses_rust_string = true;
                    }

                    if off > cur_off {
                        let gap = off - cur_off;
                        body.push_str(&format!(
                            "    pub _pad_{}: [u8; {}], // +0x{:x}\n",
                            pad_idx, gap, cur_off
                        ));
                        pad_idx += 1;
                    }

                    let fname = sanitize_field_ident(&f.name);
                    if let Some(note) = comment_opt {
                        body.push_str(&format!(
                            "    pub {}: {}, // +0x{:x} ({}) | {}\n",
                            fname, rust_ty, off, off, note
                        ));
                    } else {
                        body.push_str(&format!(
                            "    pub {}: {}, // +0x{:x} ({})\n",
                            fname, rust_ty, off, off
                        ));
                    }
                    cur_off = off + fsize;
                    emitted_field_count += 1;
                }

                if let Some(sz) = t.size {
                    if cur_off < sz {
                        let tail = sz - cur_off;
                        body.push_str(&format!(
                            "    pub _pad_tail: [u8; {}], // +0x{:x}..+0x{:x}\n",
                            tail, cur_off, sz
                        ));
                    }
                }
                body.push_str("}\n");
                if let Some(sz) = t.size {
                    body.push_str(&format!(
                        "const _: () = assert!(core::mem::size_of::<{}>() == {});\n",
                        emitted_name, sz
                    ));
                }
                body.push('\n');
            }
            "wgsl_struct" => {
                body.push_str("#[repr(C)]\n");
                body.push_str("#[derive(Debug, Clone, Copy, PartialEq)]\n");
                body.push_str(&format!("pub struct {} {{\n", emitted_name));

                let mut cur_off = 0u64;
                let mut pad_idx = 0usize;
                let fixed_size = t.size.is_some();

                for f in &t.fields {
                    let off = f.offset.unwrap_or(cur_off);
                    let (rust_ty, note_opt) = map_wgsl_field_type(f);
                    if fixed_size && off > cur_off {
                        let gap = off - cur_off;
                        body.push_str(&format!(
                            "    pub _pad_{}: [u8; {}], // +0x{:x}\n",
                            pad_idx, gap, cur_off
                        ));
                        pad_idx += 1;
                    }
                    let fname = sanitize_field_ident(&f.name);
                    if let Some(note) = note_opt {
                        body.push_str(&format!(
                            "    pub {}: {}, // +0x{:x} ({}) | {}\n",
                            fname, rust_ty, off, off, note
                        ));
                    } else {
                        body.push_str(&format!(
                            "    pub {}: {}, // +0x{:x} ({})\n",
                            fname, rust_ty, off, off
                        ));
                    }
                    if let Some(fsz) = f.size {
                        if off + fsz > cur_off {
                            cur_off = off + fsz;
                        }
                    }
                    emitted_field_count += 1;
                }

                if let Some(sz) = t.size {
                    if cur_off < sz {
                        let tail = sz - cur_off;
                        body.push_str(&format!(
                            "    pub _pad_tail: [u8; {}], // +0x{:x}..+0x{:x}\n",
                            tail, cur_off, sz
                        ));
                    }
                }
                body.push_str("}\n");
                if let Some(sz) = t.size {
                    body.push_str(&format!(
                        "const _: () = assert!(core::mem::size_of::<{}>() == {});\n",
                        emitted_name, sz
                    ));
                }
                body.push('\n');
            }
            "enum" => {
                body.push_str("#[repr(u32)]\n");
                body.push_str("#[derive(Debug, Clone, Copy, PartialEq, Eq)]\n");
                body.push_str(&format!("pub enum {} {{\n", emitted_name));
                if t.variants.is_empty() {
                    body.push_str(
                        "    /// No variant names recovered from WASM/ELF rodata yet.\n",
                    );
                    body.push_str("    Unknown = 0,\n");
                } else {
                    for (idx, var) in t.variants.iter().enumerate() {
                        body.push_str(&format!("    {} = {},\n", var, idx));
                    }
                }
                body.push_str("}\n\n");
                emitted_field_count = t.variants.len();
            }
            _ => {
                // Name-only serde struct
                let has_non_snake = t.fields.iter().any(|f| {
                    f.name.chars().any(|c| c.is_ascii_uppercase()) || f.name.contains("__")
                });
                if has_non_snake {
                    body.push_str("#[allow(dead_code, non_snake_case)]\n");
                } else {
                    body.push_str("#[allow(dead_code)]\n");
                }
                body.push_str("#[derive(Debug, Default, Clone)]\n");
                body.push_str(&format!("pub struct {} {{\n", emitted_name));
                if t.fields.is_empty() {
                    uses_unresolved = true;
                    body.push_str(
                        "    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).\n",
                    );
                    body.push_str("    pub _unresolved: Unresolved,\n");
                } else {
                    let mut seen_fields: BTreeMap<String, usize> = BTreeMap::new();
                    for f in &t.fields {
                        let base_ident = sanitize_field_ident(&f.name);
                        let fcount = seen_fields.entry(base_ident.clone()).or_insert(0);
                        *fcount += 1;
                        let fname = if *fcount == 1 {
                            base_ident
                        } else {
                            format!("{}_{}", base_ident.trim_start_matches("r#"), *fcount)
                        };

                        let is_unresolved = f.rust_type.is_empty() || f.rust_type == "Unresolved";
                        let rust_ty = if is_unresolved {
                            uses_unresolved = true;
                            unresolved_serde_fields += 1;
                            "Unresolved"
                        } else {
                            if f.rust_type.contains("Unresolved") {
                                uses_unresolved = true;
                            }
                            typed_serde_fields += 1;
                            f.rust_type.as_str()
                        };

                        let comment = if is_unresolved {
                            "serde field name recovered; type unknown"
                        } else {
                            "serde field recovered from IDA visit_map"
                        };
                        body.push_str(&format!(
                            "    pub {}: {}, // {}\n",
                            fname, rust_ty, comment
                        ));
                        emitted_field_count += 1;
                    }
                }
                body.push_str("}\n\n");
            }
        }

        records.push(EmittedRecord {
            emitted_name,
            orig_name: t.name.clone(),
            target_crate: target_crate.to_string(),
            target_module: target_module.to_string(),
            target_file: target_file.to_string(),
            kind: t.kind.clone(),
            field_count: emitted_field_count,
            typed_serde_fields,
            unresolved_serde_fields,
            pinned,
            confidence: t.confidence.clone(),
            size: t.size,
        });
    }

    let mut out = String::new();
    out.push_str(TYPES_BEGIN);
    out.push('\n');

    let mut imports = Vec::new();
    if target_crate != "kr-platform" || target_module != "abi" {
        if uses_rust_string {
            imports.push("RustString");
        }
        if uses_rust_vec {
            imports.push("RustVec");
        }
        if uses_unresolved {
            imports.push("Unresolved");
        }
    }
    if !imports.is_empty() {
        if imports.len() == 1 {
            out.push_str(&format!("use kr_platform::abi::{};\n\n", imports[0]));
        } else {
            out.push_str(&format!(
                "use kr_platform::abi::{{{}}};\n\n",
                imports.join(", ")
            ));
        }
    } else {
        out.push('\n');
    }

    out.push_str(&body);
    out.push_str(TYPES_END);
    out
}

fn splice_types_into_file(path: &Path, block: &str, rel_file: &str) {
    if !path.exists() {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create parent dirs");
        }
        let content = format!(
            "// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE\n// Source path: {}\n\n{}\n",
            rel_file, block
        );
        fs::write(path, content).expect("write new module file");
        return;
    }

    let existing = fs::read_to_string(path).expect("read existing .rs file");

    // If markers already exist, replace between them (idempotent).
    if let (Some(bpos), Some(epos)) = (existing.find(TYPES_BEGIN), existing.find(TYPES_END)) {
        let after_end = epos + TYPES_END.len();
        let mut updated = String::new();
        updated.push_str(&existing[..bpos]);
        updated.push_str(block);
        updated.push_str(&existing[after_end..]);
        fs::write(path, updated).expect("update types block");
        return;
    }

    // Otherwise insert right before STUB_MARKER if present, or append at end.
    if let Some(spos) = existing.find(STUB_MARKER) {
        let before = existing[..spos].trim_end();
        let after = &existing[spos..];
        let updated = format!("{}\n\n{}\n\n{}", before, block, after);
        fs::write(path, updated).expect("insert types block before stubs");
    } else {
        let trimmed = existing.trim_end();
        let updated = format!("{}\n\n{}\n", trimmed, block);
        fs::write(path, updated).expect("append types block");
    }
}

fn write_metadata(root: &Path, records: &[EmittedRecord]) {
    let meta = root.join("_meta");

    // 1. type-stats.tsv
    let mut tsv = String::new();
    tsv.push_str("type\tcrate\tmodule\tkind\tfields\tpinned\tconfidence\n");
    for r in records {
        tsv.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            r.emitted_name,
            r.target_crate,
            r.target_module,
            r.kind,
            r.field_count,
            if r.pinned { "yes" } else { "no" },
            r.confidence
        ));
    }
    fs::write(meta.join("type-stats.tsv"), &tsv).expect("write type-stats.tsv");

    // Aggregate stats
    let mut by_crate: BTreeMap<String, usize> = BTreeMap::new();
    let mut by_kind: BTreeMap<String, usize> = BTreeMap::new();
    let mut by_conf: BTreeMap<String, usize> = BTreeMap::new();
    let mut total_fields = 0usize;
    let mut pinned_count = 0usize;
    let mut unresolved_count = 0usize;
    let mut files_touched: BTreeSet<String> = BTreeSet::new();

    for r in records {
        *by_crate.entry(r.target_crate.clone()).or_insert(0) += 1;
        *by_kind.entry(r.kind.clone()).or_insert(0) += 1;
        *by_conf.entry(r.confidence.clone()).or_insert(0) += 1;
        total_fields += r.field_count;
        if r.pinned {
            pinned_count += 1;
        } else {
            unresolved_count += 1;
        }
        files_touched.insert(r.target_file.clone());
    }

    // 2. type-stats.json
    let mut js = String::new();
    js.push_str("{\n");
    js.push_str("  \"summary\": {\n");
    js.push_str(&format!("    \"total_types\": {},\n", records.len()));
    js.push_str(&format!("    \"pinned_types\": {},\n", pinned_count));
    js.push_str(&format!("    \"unresolved_types\": {},\n", unresolved_count));
    js.push_str(&format!("    \"total_fields\": {},\n", total_fields));
    js.push_str(&format!("    \"files_touched\": {}\n", files_touched.len()));
    js.push_str("  },\n");

    js.push_str("  \"by_crate\": {\n");
    let nc = by_crate.len();
    for (i, (c, cnt)) in by_crate.iter().enumerate() {
        let comma = if i + 1 < nc { "," } else { "" };
        js.push_str(&format!("    {}: {}{}\n", json_escape(c), cnt, comma));
    }
    js.push_str("  },\n");

    js.push_str("  \"by_kind\": {\n");
    let nk = by_kind.len();
    for (i, (k, cnt)) in by_kind.iter().enumerate() {
        let comma = if i + 1 < nk { "," } else { "" };
        js.push_str(&format!("    {}: {}{}\n", json_escape(k), cnt, comma));
    }
    js.push_str("  },\n");

    js.push_str("  \"by_confidence\": {\n");
    let nf = by_conf.len();
    for (i, (k, cnt)) in by_conf.iter().enumerate() {
        let comma = if i + 1 < nf { "," } else { "" };
        js.push_str(&format!("    {}: {}{}\n", json_escape(k), cnt, comma));
    }
    js.push_str("  },\n");

    js.push_str("  \"types\": [\n");
    let nr = records.len();
    for (i, r) in records.iter().enumerate() {
        let comma = if i + 1 < nr { "," } else { "" };
        let size_tok = match r.size {
            Some(sz) => sz.to_string(),
            None => "null".to_string(),
        };
        js.push_str(&format!(
            "    {{\"type\": {}, \"orig_name\": {}, \"crate\": {}, \"module\": {}, \"file\": {}, \"kind\": {}, \"fields\": {}, \"pinned\": {}, \"confidence\": {}, \"size\": {}}}{}\n",
            json_escape(&r.emitted_name),
            json_escape(&r.orig_name),
            json_escape(&r.target_crate),
            json_escape(&r.target_module),
            json_escape(&r.target_file),
            json_escape(&r.kind),
            r.field_count,
            if r.pinned { "true" } else { "false" },
            json_escape(&r.confidence),
            size_tok,
            comma
        ));
    }
    js.push_str("  ]\n");
    js.push_str("}\n");
    fs::write(meta.join("type-stats.json"), &js).expect("write type-stats.json");

    // 3. TYPES.md
    let mut md = String::new();
    md.push_str("# Reconstructed Rust types in `krunker-rs`\n\n");
    md.push_str("Generated by `_tools/gen_types.rs` from `/home/dev/src/krunker-beta/decompile/types/rust-types.json`.\n\n");
    md.push_str("## Summary\n\n");
    md.push_str("| Metric | Count |\n");
    md.push_str("| --- | --- |\n");
    md.push_str(&format!("| Total types emitted | {} |\n", records.len()));
    md.push_str(&format!("| Pinned layout types (`exact` + `offset-inferred`) | {} |\n", pinned_count));
    md.push_str(&format!("| Name-only serde types (`name-only`) | {} |\n", unresolved_count));
    md.push_str(&format!("| Total recovered fields/variants emitted | {} |\n", total_fields));
    md.push_str(&format!("| Source files populated | {} |\n\n", files_touched.len()));

    md.push_str("## Types by kind\n\n");
    md.push_str("| Kind | Count |\n");
    md.push_str("| --- | --- |\n");
    for (k, cnt) in &by_kind {
        md.push_str(&format!("| `{}` | {} |\n", k, cnt));
    }
    md.push('\n');

    md.push_str("## Types by crate\n\n");
    md.push_str("| Crate | Count |\n");
    md.push_str("| --- | --- |\n");
    for (c, cnt) in &by_crate {
        md.push_str(&format!("| `{}` | {} |\n", c, cnt));
    }
    md.push('\n');

    md.push_str("## Layout verification\n\n");
    md.push_str("- The 4 Rust 1.99 x86-64 ABI structs (`RustVec`, `RustString`, `RustSlice`, `RustPanicLocation`) live in `crates/kr-platform/src/abi.rs` as `#[repr(C)]` with compile-time `size_of` assertions.\n");
    md.push_str("- All 12 ELF-pinned native structs (`DemoFrame`, `DemoOutputPacket`, `DemoPlayer`, `DrawGroup`, `GeometryVertex`, `MorphTarget`, `Geometry`, `SceneNode`, `SceneSlot`, `RenderSceneState`, `EntrypointRequest`, `ClientManagerFuture`) are emitted as `#[repr(C)]` with explicit `_pad_*` byte arrays and compile-time `size_of` assertions matching `rust-types.h`.\n");
    md.push_str("- All 40 WGSL shader structs live in `crates/kr-render/src/shaders.rs` as `#[repr(C)]`; the 36 fixed-size WGSL structs carry compile-time `size_of` assertions, and duplicate shader struct names (`Inst`, `VOut`, `ShadowOut`) are disambiguated with a `2` suffix.\n");
    md.push_str("- The 5 hand-decompiled functions (`kr-net/src/client_manager.rs`, `kr-protocol/src/demo.rs`, `kr-assets/src/geometry.rs`, `kr-render/src/scene.rs`, `kr-services/src/entrypoints.rs`) are wired directly to these pinned types.\n\n");

    let mut serde_structs_total = 0usize;
    let mut serde_structs_enriched = 0usize;
    let mut serde_fields_typed = 0usize;
    let mut serde_fields_unresolved = 0usize;
    for r in records {
        if !r.pinned && r.kind == "struct" {
            serde_structs_total += 1;
            if r.field_count > 0 {
                serde_structs_enriched += 1;
            }
            serde_fields_typed += r.typed_serde_fields;
            serde_fields_unresolved += r.unresolved_serde_fields;
        }
    }
    let serde_structs_empty = serde_structs_total.saturating_sub(serde_structs_enriched);
    let serde_fields_total = serde_fields_typed + serde_fields_unresolved;

    md.push_str("## What stayed unresolved\n\n");
    md.push_str(&format!(
        "- **{} name-only serde structs**: {}/{} structs now carry {} recovered serde fields ({} directly typed, {} `Unresolved` placeholders), and {} structs still have empty `fields: []` emitted with `pub _unresolved: Unresolved` (`kr_platform::abi::Unresolved = u64`). Native Rust field offsets remain unknown (`size: null`).\n",
        serde_structs_total,
        serde_structs_enriched,
        serde_structs_total,
        serde_fields_total,
        serde_fields_typed,
        serde_fields_unresolved,
        serde_structs_empty
    ));
    md.push_str("- **3 serde enums**: `PrefabGen` (`kr-assets::prefab`) has 5 recovered variants (`CustomAsset = 0` .. `Unknown = 4`). `PrefabGencrates` (`kr-data::serde_types`) and `RewardDefinition` (`kr-services::shop`) have no recovered variant strings in `rust-types.json` and carry a placeholder `Unknown = 0` variant.\n");
    md.push_str("- **59 `kr-data` types with `module: unknown`**: placed in `crates/kr-data/src/serde_types.rs` until their exact module paths are recovered from `Deserialize` visitors.\n");
    md.push_str("- **Unreferenced padding and async union overlap**: gaps inside `DemoPlayer`, `Geometry`, `SceneNode`, `SceneSlot`, `RenderSceneState`, and `ClientManagerFuture` remain explicit `_pad_*` arrays; `ClientManagerFuture`'s overlapping async states (`opt_token`, `host_str`, `path_str` inside `active_params`) are documented in comments.\n");
    md.push_str("- **4 variable-size WGSL structs**: `Material`, `Joints`, `PostU`, and `Frame` contain WGSL runtime-sized storage arrays (`array<vec4<f32>>`, `array<mat4x4<f32>>`) represented as raw pointers without a fixed `size_of` assertion.\n");

    fs::write(meta.join("TYPES.md"), &md).expect("write TYPES.md");
}

fn main() {
    let input_path = env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(DEFAULT_INPUT));
    let root = PathBuf::from(WORKSPACE_ROOT);

    let types = parse_types_json(&input_path);

    // Group types by (target_crate, target_module, target_file)
    let mut grouped: BTreeMap<(String, String, String), Vec<TypeSpec>> = BTreeMap::new();
    for t in types {
        let key = route_type(&t);
        grouped.entry(key).or_default().push(t);
    }

    let mut records: Vec<EmittedRecord> = Vec::new();
    let mut files_written = 0usize;

    for ((target_crate, target_module, target_file), list) in &grouped {
        let full_path = root.join(target_file);
        let existed = full_path.exists();
        let block = emit_file_block(target_crate, target_module, target_file, list, &mut records);
        splice_types_into_file(&full_path, &block, target_file);
        if !existed {
            ensure_mod_in_lib(&root, target_crate, target_module);
        }
        files_written += 1;
    }

    write_metadata(&root, &records);

    println!(
        "Emitted {} types across {} files into {}",
        records.len(),
        files_written,
        WORKSPACE_ROOT
    );
}
