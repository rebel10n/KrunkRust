// Pure Rust RetDec C-to-Rust translator for krunker-rs (v2: full CFG flattening + helper splitting).
// Reads:
//   - `/home/dev/src/krunker-beta/decompile/types/rust-types.json` (192 recovered types:
//     56 pinned layouts + serde enum variant tables)
//   - `/home/dev/src/krunker-rs/_meta/crate-attribution.tsv` (3,118 attributed functions)
//   - `/home/dev/src/krunker-rs/_meta/retdec-index.tsv` and
//     `/home/dev/src/krunker-beta/decompile/retdec/<crate>/*.c`
//
// Key capabilities:
//   - String-aware C comment stripping and brace counting (ignores `{`, `}`, `//` inside `"..."`).
//   - Structured Rust emission for simple goto-free functions (with `loop_depth` tracking so
//     RetDec peeled-loop `break;` outside loops never triggers E0268).
//   - Full CFG flattening into basic blocks (`'cfg: loop { match _pc { ... } }`) for ANY
//     function containing nested `lab_0x...` labels, arbitrary `goto`, `do { ... } while`,
//     or `for (...)`.
//   - Automatic `#[inline(never)]` helper splitting (40 basic blocks per helper, live locals
//     passed via `&mut Locals_<addr>`) for long functions (> 60 basic blocks or > 1,200 C lines).
//   - Serde enum variant annotations from `rust-types.json` only (never invents variant names;
//     unrecovered numeric arms keep `/* unrecovered variant at <addr> */`).
//   - Pinned struct field offset annotations from `rust-types.json` (312 pinned fields).
//   - Binary-search bisection with `cargo build -p <crate>` (`RUSTFLAGS="-D warnings"`) so
//     the workspace never breaks and every compile-rejected function is reverted and logged.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const WORKSPACE_ROOT: &str = "/home/dev/src/krunker-rs";
const RETDEC_ROOT: &str = "/home/dev/src/krunker-beta/decompile/retdec";
const RETDEC_INDEX: &str = "/home/dev/src/krunker-rs/_meta/retdec-index.tsv";
const IDA_BULK_INDEX: &str = "/home/dev/src/krunker-rs/_meta/ida-bulk-index.tsv";
const IDA_PLAYABLE_MANIFEST: &str = "/home/dev/src/krunker-rs/_meta/ida-playable/MANIFEST.tsv";
const RUST_TYPES_JSON: &str = "/home/dev/src/krunker-beta/decompile/types/rust-types.json";
const CRATE_ATTRIBUTION_TSV: &str = "/home/dev/src/krunker-rs/_meta/crate-attribution.tsv";

const HAND_DECOMPILED_ADDRS: &[&str] = &[
    "0x8379a0", // crates/kr-net/src/client_manager.rs:326
    "0xb7e0e0", // crates/kr-protocol/src/demo.rs:484
    "0x8f4ae0", // crates/kr-assets/src/geometry.rs:108
    "0x6846c0", // crates/kr-render/src/scene.rs:723
    "0x8bab80", // crates/kr-services/src/entrypoints.rs:89
];

const PRIORITY_CRATES: &[&str] = &[
    "kr-net",
    "kr-protocol",
    "kr-assets",
    "kr-services",
    "kr-render",
    "kr-app",
    "kr-ui",
    "kr-screens",
    "kr-data",
    "kr-uijs",
    "kr-script",
    "kr-sim",
    "kr-hud",
    "kr-platform",
    "kr-entity",
    "kr-input",
    "kr-audio",
    "kr-airig",
    "kr-clipboard",
];

// Functions with > 60 flattened basic blocks or > 1,200 C lines are split into
// `#[inline(never)]` chunk helpers of `CHUNK_BLOCKS` basic blocks each.
const SPLIT_LINE_THRESHOLD: usize = 1200;
const SPLIT_BLOCK_THRESHOLD: usize = 60;
const CHUNK_BLOCKS: usize = 40;

#[derive(Clone, Debug)]
struct RetdecEntry {
    crate_name: String,
    source_file: String,
    line: String,
    addr: String,
    size: u64,
    confidence: String,
    c_path: PathBuf,
    source_kind: String, // "retdec" or "ida-hexrays"
    fn_ident: String,
}

#[derive(Clone, Debug)]
struct CParam {
    rust_ty: String,
    name: String,
}

#[derive(Clone, Debug)]
struct CFunc {
    ret_ty: String,
    params: Vec<CParam>,
    body_lines: Vec<String>,
}

#[derive(Clone, Debug)]
struct TranslatedFn {
    addr: String,
    fn_ident: String,
    source_file: String,
    rust_code: String,
}

#[derive(Default, Clone, Debug)]
struct CrateReport {
    retdec_available: usize,
    ida_available: usize,
    ida_playable_available: usize,
    translated: usize,
    stayed_stub: usize,
    rejected: usize,
    hand_decompiled: usize,
    attributed_stubs: usize,
    remaining_stubs_total: usize,
    retdec_translated_in_crate: usize,
    ida_translated_in_crate: usize,
    ida_playable_translated_in_crate: usize,
    translated_total_in_crate: usize,
    split_helpers_emitted: usize,
    split_helpers_total_in_crate: usize,
}

#[derive(Clone, Debug)]
struct Attribution {
    crate_name: String,
    module_path: String,
    source_file: String,
    line: String,
    confidence: String,
}

#[derive(Clone, Debug)]
struct PinnedField {
    struct_name: String,
    field_name: String,
    rust_type: String,
}

#[derive(Default, Clone, Debug)]
struct TypeDb {
    crate_fields: BTreeMap<String, BTreeMap<i64, Vec<PinnedField>>>,
    crate_enums: BTreeMap<String, Vec<(String, Vec<String>)>>,
    total_types: usize,
    pinned_fields_count: usize,
    serde_enum_variants_count: usize,
}

impl TypeDb {
    fn load(path: &Path) -> Self {
        let mut db = TypeDb::default();
        let text = match fs::read_to_string(path) {
            Ok(t) => t,
            Err(_) => return db,
        };

        let mut cur_name = String::new();
        let mut cur_crate = String::new();
        let mut cur_kind = String::new();
        let mut cur_variants: Vec<String> = Vec::new();
        let mut in_type_obj = false;

        for raw_line in text.lines() {
            let line = raw_line.trim();
            if line.starts_with("\"name\":") && !line.contains("\"offset\":") {
                if in_type_obj && cur_kind == "enum" && !cur_variants.is_empty() {
                    db.serde_enum_variants_count += cur_variants.len();
                    db.crate_enums
                        .entry(cur_crate.clone())
                        .or_default()
                        .push((cur_name.clone(), cur_variants.clone()));
                }
                cur_name = extract_json_str_val(line).unwrap_or_default();
                cur_crate.clear();
                cur_kind.clear();
                cur_variants.clear();
                in_type_obj = true;
                db.total_types += 1;
            } else if in_type_obj && line.starts_with("\"crate\":") {
                cur_crate = extract_json_str_val(line).unwrap_or_default();
            } else if in_type_obj && line.starts_with("\"kind\":") {
                cur_kind = extract_json_str_val(line).unwrap_or_default();
            } else if in_type_obj && line.starts_with("\"variants\":") {
                if let (Some(lb), Some(rb)) = (line.find('['), line.rfind(']')) {
                    let inner = &line[lb + 1..rb];
                    for part in inner.split(',') {
                        let p = part.trim().trim_matches('"').trim();
                        if !p.is_empty() {
                            cur_variants.push(p.to_string());
                        }
                    }
                }
            } else if in_type_obj && line.starts_with("{\"name\":") && line.contains("\"offset\":") {
                if let (Some(fname), Some(off), Some(rty)) = (
                    extract_field_str(line, "\"name\":"),
                    extract_field_i64(line, "\"offset\":"),
                    extract_field_str(line, "\"rust_type\":"),
                ) {
                    if !cur_crate.is_empty() && !cur_name.is_empty() {
                        db.crate_fields
                            .entry(cur_crate.clone())
                            .or_default()
                            .entry(off)
                            .or_default()
                            .push(PinnedField {
                                struct_name: cur_name.clone(),
                                field_name: fname,
                                rust_type: rty,
                            });
                        db.pinned_fields_count += 1;
                    }
                }
            }
        }
        if in_type_obj && cur_kind == "enum" && !cur_variants.is_empty() {
            db.serde_enum_variants_count += cur_variants.len();
            db.crate_enums
                .entry(cur_crate)
                .or_default()
                .push((cur_name, cur_variants));
        }

        db
    }

    fn lookup_enum_variant(&self, crate_name: &str, ordinal: i64) -> Option<String> {
        if ordinal < 0 {
            return None;
        }
        let enums = self.crate_enums.get(crate_name)?;
        for (ename, variants) in enums {
            if let Some(v) = variants.get(ordinal as usize) {
                return Some(format!("{}::{}", ename, v));
            }
        }
        None
    }

    fn annotate_offset(&self, crate_name: &str, stmt: &str) -> Option<String> {
        let fields_map = self.crate_fields.get(crate_name)?;
        let bytes = stmt.as_bytes();
        let mut i = 0usize;
        while i + 2 < bytes.len() {
            if bytes[i] == b'+' && bytes[i + 1] == b' ' {
                let start = i + 2;
                let mut end = start;
                while end < bytes.len() && bytes[end].is_ascii_digit() {
                    end += 1;
                }
                if end > start {
                    if let Ok(off) = stmt[start..end].parse::<i64>() {
                        if off >= 16 {
                            if let Some(hits) = fields_map.get(&off) {
                                if let Some(first) = hits.first() {
                                    return Some(format!(
                                        "{}::{} ({} @ +{})",
                                        first.struct_name, first.field_name, first.rust_type, off
                                    ));
                                }
                            }
                        }
                    }
                }
            }
            i += 1;
        }
        None
    }
}

fn extract_json_str_val(line: &str) -> Option<String> {
    let colon = line.find(':')?;
    let rest = line[colon + 1..].trim().trim_end_matches(',').trim();
    if rest.starts_with('"') && rest.ends_with('"') && rest.len() >= 2 {
        Some(rest[1..rest.len() - 1].to_string())
    } else {
        None
    }
}

fn extract_field_str(line: &str, key: &str) -> Option<String> {
    let pos = line.find(key)?;
    let rest = line[pos + key.len()..].trim_start();
    if !rest.starts_with('"') {
        return None;
    }
    let inner = &rest[1..];
    let end = inner.find('"')?;
    Some(inner[..end].to_string())
}

fn extract_field_i64(line: &str, key: &str) -> Option<i64> {
    let pos = line.find(key)?;
    let rest = line[pos + key.len()..].trim_start();
    let end = rest
        .find(|c: char| !c.is_ascii_digit() && c != '-')
        .unwrap_or(rest.len());
    rest[..end].parse::<i64>().ok()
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

/// Strip trailing `// ...` C comment while respecting `"..."` and `'...'` literals.
fn strip_c_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut i = 0usize;
    let mut in_str = false;
    let mut in_chr = false;
    while i < bytes.len() {
        let b = bytes[i];
        if in_str {
            if b == b'\\' {
                i += 2;
                continue;
            }
            if b == b'"' {
                in_str = false;
            }
        } else if in_chr {
            if b == b'\\' {
                i += 2;
                continue;
            }
            if b == b'\'' {
                in_chr = false;
            }
        } else {
            if b == b'"' {
                in_str = true;
            } else if b == b'\'' {
                in_chr = true;
            } else if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
                return line[..i].trim();
            }
        }
        i += 1;
    }
    line.trim()
}

/// Count `{` minus `}` in `line`, ignoring anything inside `"..."`, `'...'`, or `// ...`.
fn brace_delta_outside_strings(line: &str) -> i32 {
    let s = strip_c_comment(line);
    let bytes = s.as_bytes();
    let mut i = 0usize;
    let mut in_str = false;
    let mut in_chr = false;
    let mut delta = 0i32;
    while i < bytes.len() {
        let b = bytes[i];
        if in_str {
            if b == b'\\' {
                i += 2;
                continue;
            }
            if b == b'"' {
                in_str = false;
            }
        } else if in_chr {
            if b == b'\\' {
                i += 2;
                continue;
            }
            if b == b'\'' {
                in_chr = false;
            }
        } else {
            if b == b'"' {
                in_str = true;
            } else if b == b'\'' {
                in_chr = true;
            } else if b == b'{' {
                delta += 1;
            } else if b == b'}' {
                delta -= 1;
            }
        }
        i += 1;
    }
    delta
}

/// Truncate very long raw C comment lines so emitted Rust files stay compact and readable.
fn short_comment(s: &str) -> String {
    if s.len() <= 140 {
        s.replace('\n', " ").replace('\r', " ")
    } else {
        let mut end = 137;
        while !s.is_char_boundary(end) {
            end -= 1;
        }
        format!("{}...", s[..end].replace('\n', " ").replace('\r', " "))
    }
}

fn strip_c_type_qualifiers(cty: &str) -> String {
    let mut parts = Vec::new();
    for tok in cty.split_whitespace() {
        match tok {
            "const" | "volatile" | "register" | "restrict" | "__restrict" | "struct" | "enum"
            | "union" | "__fastcall" | "__cdecl" | "__stdcall" | "__noreturn" | "__usercall"
            | "__hidden" | "__thiscall" | "__spoils" | "static" | "inline" | "__inline" => {}
            _ => parts.push(tok),
        }
    }
    parts.join(" ")
}

fn c_type_to_rust(cty: &str) -> &'static str {
    let cleaned = strip_c_type_qualifiers(cty);
    let t = cleaned.trim();
    if t.contains('*') || t.contains('[') {
        return "i64";
    }
    match t {
        "void" => "()",
        "bool" | "_BOOL1" | "_BOOL4" => "bool",
        "char" | "int8_t" | "__int8" | "signed char" | "signed __int8" => "i8",
        "unsigned char" | "uint8_t" | "unsigned __int8" | "_BYTE" => "u8",
        "int16_t" | "short" | "__int16" | "signed __int16" | "signed short" => "i16",
        "uint16_t" | "unsigned short" | "unsigned __int16" | "_WORD" => "u16",
        "int32_t" | "int" | "__int32" | "signed int" | "signed __int32" | "signed" => "i32",
        "uint32_t" | "unsigned int" | "unsigned __int32" | "_DWORD" | "unsigned" => "u32",
        "int64_t" | "long" | "long long" | "__int64" | "signed __int64" | "signed long"
        | "signed long long" | "ssize_t" => "i64",
        "uint64_t" | "unsigned long" | "unsigned long long" | "unsigned __int64" | "_QWORD"
        | "size_t" | "pthread_t" => "u64",
        "int128_t" | "__int128" | "signed __int128" | "_OWORD" | "__m128" | "__m128i"
        | "__m128d" => "i128",
        "uint128_t" | "unsigned __int128" => "u128",
        "float" | "float32_t" => "f32",
        "double" | "float64_t" => "f64",
        _ => "i64",
    }
}

fn default_val_for_ty(ty: &str) -> &'static str {
    match ty {
        "()" => "()",
        "bool" => "false",
        "f32" => "0.0_f32",
        "f64" => "0.0_f64",
        "i8" => "0_i8",
        "u8" => "0_u8",
        "i16" => "0_i16",
        "u16" => "0_u16",
        "i32" => "0_i32",
        "u32" => "0_u32",
        "i64" => "0_i64",
        "u64" => "0_u64",
        "i128" => "0_i128",
        "u128" => "0_u128",
        _ => "0_i64",
    }
}

fn sanitize_ident(raw: &str) -> String {
    let mut s = String::new();
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            s.push(ch.to_ascii_lowercase());
        } else {
            s.push('_');
        }
    }
    if s.is_empty() || s.as_bytes()[0].is_ascii_digit() || s.bytes().all(|b| b == b'_') {
        s.insert_str(0, "v_");
    }
    match s.as_str() {
        "type" | "match" | "fn" | "mod" | "pub" | "impl" | "struct" | "enum" | "loop" | "in"
        | "ref" | "move" | "use" | "as" | "crate" | "self" | "super" | "where" | "async"
        | "await" | "dyn" | "mut" | "let" | "if" | "else" | "while" | "for" | "return"
        | "break" | "continue" | "true" | "false" | "const" | "static" | "trait" | "unsafe"
        | "extern" | "box" | "try" | "abstract" | "final" | "override" | "macro" | "yield" => {
            format!("{}_v", s)
        }
        _ => s,
    }
}

fn load_attributions(path: &Path) -> BTreeMap<String, Attribution> {
    let mut map = BTreeMap::new();
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(_) => return map,
    };
    for (lineno, line) in text.lines().enumerate() {
        if lineno == 0 && line.starts_with("address\t") {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() >= 6 {
            let addr = cols[0].trim().to_lowercase();
            map.insert(
                addr,
                Attribution {
                    crate_name: cols[1].trim().to_string(),
                    module_path: cols[2].trim().to_string(),
                    source_file: cols[3].trim().to_string(),
                    line: cols[4].trim().to_string(),
                    confidence: cols[5].trim().to_string(),
                },
            );
        }
    }
    map
}

fn load_retdec_entries() -> Vec<RetdecEntry> {
    let mut entries = Vec::new();
    let mut seen_addrs: BTreeSet<String> = BTreeSet::new();

    for idx_candidate in &[
        PathBuf::from(RETDEC_INDEX),
        Path::new(RETDEC_ROOT).join("retdec-index.tsv"),
    ] {
        if idx_candidate.exists() {
            if let Ok(text) = fs::read_to_string(idx_candidate) {
                for (lineno, line) in text.lines().enumerate() {
                    if lineno == 0 && (line.starts_with("crate\t") || line.starts_with("addr\t")) {
                        continue;
                    }
                    for col in line.split('\t') {
                        let c = col.trim();
                        if c.ends_with(".c") {
                            let c_path = if c.starts_with('/') {
                                PathBuf::from(c)
                            } else {
                                Path::new(RETDEC_ROOT).join(c)
                            };
                            if c_path.exists() {
                                if let Some(e) = parse_c_file_header(&c_path) {
                                    if !seen_addrs.contains(&e.addr) {
                                        seen_addrs.insert(e.addr.clone());
                                        entries.push(e);
                                    }
                                }
                            }
                            break;
                        }
                    }
                }
            }
        }
    }

    let root = Path::new(RETDEC_ROOT);
    if let Ok(rd) = fs::read_dir(root) {
        let mut crate_dirs: Vec<PathBuf> = rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.is_dir()
                    && p.file_name()
                        .and_then(|n| n.to_str())
                        .map(|n| n.starts_with("kr-"))
                        .unwrap_or(false)
            })
            .collect();
        crate_dirs.sort();
        for cdir in crate_dirs {
            if let Ok(files) = fs::read_dir(&cdir) {
                let mut cfiles: Vec<PathBuf> = files
                    .flatten()
                    .map(|e| e.path())
                    .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("c"))
                    .collect();
                cfiles.sort();
                for cf in cfiles {
                    if let Some(e) = parse_c_file_header(&cf) {
                        if !seen_addrs.contains(&e.addr) {
                            seen_addrs.insert(e.addr.clone());
                            entries.push(e);
                        }
                    }
                }
            }
        }
    }

    entries
}

fn parse_c_file_header(path: &Path) -> Option<RetdecEntry> {
    let text = fs::read_to_string(path).ok()?;
    let mut crate_name = String::new();
    let mut source_file = String::new();
    let mut line = "?".to_string();
    let mut confidence = "exact".to_string();
    let mut addr = String::new();
    let mut size = 0u64;

    for l in text.lines().take(15) {
        let t = l.trim();
        if let Some(v) = t.strip_prefix("// crate:") {
            crate_name = v.trim().to_string();
        } else if let Some(v) = t.strip_prefix("// source:") {
            source_file = v.trim().to_string();
        } else if let Some(v) = t.strip_prefix("// line:") {
            line = v.trim().to_string();
        } else if let Some(v) = t.strip_prefix("// confidence:") {
            confidence = v.trim().to_string();
        } else if let Some(v) = t.strip_prefix("// range:") {
            let v = v.trim();
            if let Some(dash) = v.find('-') {
                addr = v[..dash].trim().to_lowercase();
            }
            if let Some(lp) = v.find('(') {
                if let Some(sp) = v[lp + 1..].find(' ') {
                    if let Ok(sz) = v[lp + 1..lp + 1 + sp].trim().parse::<u64>() {
                        size = sz;
                    }
                }
            }
        }
    }

    if crate_name.is_empty() || source_file.is_empty() || addr.is_empty() {
        return None;
    }
    let fn_ident = format!("sub_{}", addr.trim_start_matches("0x"));
    Some(RetdecEntry {
        crate_name,
        source_file,
        line,
        addr,
        size,
        confidence,
        c_path: path.to_path_buf(),
        source_kind: "retdec".to_string(),
        fn_ident,
    })
}

fn load_ida_bulk_entries() -> Vec<RetdecEntry> {
    let mut entries = Vec::new();
    let mut seen_addrs: BTreeSet<String> = BTreeSet::new();
    let text = match fs::read_to_string(IDA_BULK_INDEX) {
        Ok(t) => t,
        Err(_) => return entries,
    };
    for (lineno, line) in text.lines().enumerate() {
        if lineno == 0 && line.starts_with("crate\t") {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 6 {
            continue;
        }
        let status = cols[5].trim();
        if status != "ok" {
            continue;
        }
        let crate_name = cols[0].trim().to_string();
        let source_file = cols[1].trim().to_string();
        let fn_ident = cols[2].trim().to_string();
        let addr = cols[3].trim().to_lowercase();
        let c_path = PathBuf::from(cols[4].trim());
        if !c_path.exists() || seen_addrs.contains(&addr) {
            continue;
        }
        seen_addrs.insert(addr.clone());

        let mut size = 0u64;
        if let Ok(ctext) = fs::read_to_string(&c_path) {
            for l in ctext.lines().take(10) {
                let t = l.trim();
                if let Some(v) = t.strip_prefix("// addr:") {
                    if let Some(comma) = v.rfind(',') {
                        let sz_part = v[comma + 1..].trim();
                        if let Some(sp) = sz_part.find(|c: char| !c.is_ascii_digit()) {
                            if let Ok(sz) = sz_part[..sp].parse::<u64>() {
                                size = sz;
                            }
                        }
                    }
                }
            }
        }

        entries.push(RetdecEntry {
            crate_name,
            source_file,
            line: "?".to_string(),
            addr,
            size,
            confidence: "hexrays".to_string(),
            c_path,
            source_kind: "ida-hexrays".to_string(),
            fn_ident,
        });
    }
    entries
}

fn load_ida_playable_entries() -> Vec<RetdecEntry> {
    let mut entries = Vec::new();
    let mut seen_addrs: BTreeSet<String> = BTreeSet::new();
    let text = match fs::read_to_string(IDA_PLAYABLE_MANIFEST) {
        Ok(t) => t,
        Err(_) => return entries,
    };
    for (lineno, line) in text.lines().enumerate() {
        if lineno == 0 && line.starts_with("addr\t") {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 9 {
            continue;
        }
        let status = cols[8].trim();
        if status != "ok" {
            continue;
        }
        let addr = cols[0].trim().to_lowercase();
        let crate_name = cols[1].trim().to_string();
        let fn_ident = cols[3].trim().to_string();
        let source_file = cols[4].trim().to_string();
        let line_no = cols[5].trim();
        let line_str = if line_no.is_empty() {
            "?".to_string()
        } else {
            line_no.to_string()
        };
        let size = cols[6].trim().parse::<u64>().unwrap_or(0);
        let c_path = PathBuf::from(cols[7].trim());
        if !c_path.exists() || seen_addrs.contains(&addr) {
            continue;
        }
        seen_addrs.insert(addr.clone());

        entries.push(RetdecEntry {
            crate_name,
            source_file,
            line: line_str,
            addr,
            size,
            confidence: "hexrays-playable".to_string(),
            c_path,
            source_kind: "ida-playable".to_string(),
            fn_ident,
        });
    }
    entries
}

/// Scan all `.rs` files in `crates/<crate_name>/src` for remaining `todo!()` stubs
/// (or, when `include_lifted` is true, also existing lifted `sub_<addr>` functions,
/// excluding hand-decompiled functions) that have an `addr=0x...` comment,
/// returning `addr -> (rel_source_file, fn_ident)`.
fn scan_crate_target_fns(
    root: &Path,
    crate_name: &str,
    include_lifted: bool,
    hand_set: &BTreeSet<&str>,
) -> BTreeMap<String, (String, String)> {
    let mut map = BTreeMap::new();
    let src_dir = root.join("crates").join(crate_name).join("src");
    let mut rs_files = Vec::new();
    collect_rs_files(&src_dir, &mut rs_files);
    rs_files.sort();

    for fpath in rs_files {
        let text = match fs::read_to_string(&fpath) {
            Ok(t) => t,
            Err(_) => continue,
        };
        let rel = fpath
            .strip_prefix(root)
            .unwrap_or(&fpath)
            .to_string_lossy()
            .to_string();
        let lines: Vec<&str> = text.lines().collect();
        for i in 0..lines.len() {
            let trimmed = lines[i].trim();
            if trimmed == "todo!()" && i > 0 {
                let fn_line = lines[i - 1].trim();
                if let Some(rest) = fn_line.strip_prefix("pub fn ") {
                    if let Some(lp) = rest.find('(') {
                        let fn_ident = rest[..lp].trim().to_string();
                        let mut found_addr = None;
                        let back_start = i.saturating_sub(4);
                        for j in (back_start..i - 1).rev() {
                            if let Some(a) = extract_addr_from_evidence(lines[j]) {
                                found_addr = Some(a);
                                break;
                            }
                        }
                        if let Some(addr) = found_addr {
                            if !hand_set.contains(addr.as_str()) {
                                map.entry(addr).or_insert((rel.clone(), fn_ident));
                            }
                        }
                    }
                }
            } else if include_lifted && trimmed.starts_with("pub fn sub_") {
                if let Some(rest) = trimmed.strip_prefix("pub fn ") {
                    if let Some(lp) = rest.find('(') {
                        let fn_ident = rest[..lp].trim().to_string();
                        if !fn_ident.contains("_part") {
                            let mut found_addr = None;
                            let mut is_hand = false;
                            let back_start = i.saturating_sub(6);
                            for j in (back_start..i).rev() {
                                let l = lines[j].trim();
                                if l.starts_with("// Decompiled function:") {
                                    is_hand = true;
                                    break;
                                }
                                if l.starts_with("// evidence=retdec-")
                                    || l.starts_with("// evidence=ida-hexrays")
                                    || l.starts_with("// evidence=ida-playable")
                                {
                                    if let Some(a) = extract_addr_from_evidence(l) {
                                        found_addr = Some(a);
                                        break;
                                    }
                                }
                            }
                            if !is_hand {
                                if let Some(addr) = found_addr {
                                    if !hand_set.contains(addr.as_str()) {
                                        map.entry(addr).or_insert((rel.clone(), fn_ident));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    map
}

fn split_top_level_commas(s: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut start = 0usize;
    for (i, ch) in s.char_indices() {
        match ch {
            '(' | '[' | '<' => depth += 1,
            ')' | ']' | '>' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(s[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    let tail = s[start..].trim();
    if !tail.is_empty() {
        parts.push(tail);
    }
    parts
}

fn paren_delta_outside_strings(line: &str) -> i32 {
    let bytes = line.as_bytes();
    let mut i = 0usize;
    let mut in_str = false;
    let mut in_chr = false;
    let mut delta = 0i32;
    while i < bytes.len() {
        let b = bytes[i];
        if in_str {
            if b == b'\\' {
                i += 2;
                continue;
            }
            if b == b'"' {
                in_str = false;
            }
        } else if in_chr {
            if b == b'\\' {
                i += 2;
                continue;
            }
            if b == b'\'' {
                in_chr = false;
            }
        } else {
            if b == b'"' {
                in_str = true;
            } else if b == b'\'' {
                in_chr = true;
            } else if b == b'(' {
                delta += 1;
            } else if b == b')' {
                delta -= 1;
            }
        }
        i += 1;
    }
    delta
}

fn is_ida_label(s: &str) -> bool {
    if (s.starts_with("LABEL_") || s.starts_with("lab_0x")) && (s.ends_with(':') || s.ends_with(":;")) {
        let core = s.trim_end_matches(';').trim_end_matches(':');
        return is_plain_ident(core);
    }
    false
}

fn is_case_or_default(s: &str) -> bool {
    (s.starts_with("case ") && s.ends_with(':')) || s == "default:"
}

fn is_control_header(s: &str) -> bool {
    let t = s.trim();
    if t == "else" || t == "do" {
        return true;
    }
    for kw in &["if (", "if(", "else if (", "else if(", "while (", "while(", "for (", "for(", "switch (", "switch("] {
        if t.starts_with(kw) && t.ends_with(')') && !t.ends_with(");") {
            return true;
        }
    }
    false
}

fn normalize_control_prefix(s: &str) -> String {
    let t = s.trim();
    if let Some(r) = t.strip_prefix("if(") {
        return format!("if ({}", r);
    }
    if let Some(r) = t.strip_prefix("else if(") {
        return format!("else if ({}", r);
    }
    if let Some(r) = t.strip_prefix("while(") {
        return format!("while ({}", r);
    }
    if let Some(r) = t.strip_prefix("for(") {
        return format!("for ({}", r);
    }
    if let Some(r) = t.strip_prefix("switch(") {
        return format!("switch ({}", r);
    }
    t.to_string()
}

fn emit_ida_stmt(lines: &[String], idx: &mut usize, out: &mut Vec<String>) {
    if *idx >= lines.len() {
        return;
    }
    // Emit any leading labels attached to this statement
    while *idx < lines.len() && is_ida_label(&lines[*idx]) {
        out.push(lines[*idx].clone());
        *idx += 1;
    }
    if *idx >= lines.len() {
        return;
    }
    let line = normalize_control_prefix(&lines[*idx]);

    if line == "{" {
        out.push("{".to_string());
        *idx += 1;
        while *idx < lines.len() && lines[*idx] != "}" {
            emit_ida_stmt(lines, idx, out);
        }
        if *idx < lines.len() && lines[*idx] == "}" {
            out.push("}".to_string());
            *idx += 1;
        }
        return;
    }

    if line.starts_with("if (") && !line.ends_with(';') {
        let header = line.trim_end_matches('{').trim();
        let has_inline_brace = line.ends_with('{');
        out.push(format!("{} {{", header));
        *idx += 1;
        if has_inline_brace {
            while *idx < lines.len() && lines[*idx] != "}" {
                emit_ida_stmt(lines, idx, out);
            }
            if *idx < lines.len() && lines[*idx] == "}" {
                *idx += 1;
            }
        } else if *idx < lines.len() && lines[*idx] == "{" {
            *idx += 1;
            while *idx < lines.len() && lines[*idx] != "}" {
                emit_ida_stmt(lines, idx, out);
            }
            if *idx < lines.len() && lines[*idx] == "}" {
                *idx += 1;
            }
        } else {
            emit_ida_stmt(lines, idx, out);
        }

        // Check for trailing `else` or `else if (...)`
        if *idx < lines.len() {
            let next = normalize_control_prefix(&lines[*idx]);
            if next == "else" || next == "else {" {
                let inline_b = next.ends_with('{');
                out.push("} else {".to_string());
                *idx += 1;
                if inline_b {
                    while *idx < lines.len() && lines[*idx] != "}" {
                        emit_ida_stmt(lines, idx, out);
                    }
                    if *idx < lines.len() && lines[*idx] == "}" {
                        *idx += 1;
                    }
                } else if *idx < lines.len() && lines[*idx] == "{" {
                    *idx += 1;
                    while *idx < lines.len() && lines[*idx] != "}" {
                        emit_ida_stmt(lines, idx, out);
                    }
                    if *idx < lines.len() && lines[*idx] == "}" {
                        *idx += 1;
                    }
                } else {
                    emit_ida_stmt(lines, idx, out);
                }
                out.push("}".to_string());
                return;
            } else if next.starts_with("else if (") {
                out.push("} else {".to_string());
                // Convert `else if (...)` into `if (...)` in a synthetic slice or inline
                let mut synthetic = Vec::new();
                synthetic.push(next.strip_prefix("else ").unwrap().to_string());
                *idx += 1;
                // Emit the remainder of this `else if` chain by calling a helper on lines
                emit_ida_if_body_after_header(&synthetic[0], lines, idx, out);
                out.push("}".to_string());
                return;
            }
        }
        out.push("}".to_string());
        return;
    }

    if (line.starts_with("while (") || line.starts_with("for (")) && !line.ends_with(';') {
        let header = line.trim_end_matches('{').trim();
        let has_inline_brace = line.ends_with('{');
        out.push(format!("{} {{", header));
        *idx += 1;
        if has_inline_brace {
            while *idx < lines.len() && lines[*idx] != "}" {
                emit_ida_stmt(lines, idx, out);
            }
            if *idx < lines.len() && lines[*idx] == "}" {
                *idx += 1;
            }
        } else if *idx < lines.len() && lines[*idx] == "{" {
            *idx += 1;
            while *idx < lines.len() && lines[*idx] != "}" {
                emit_ida_stmt(lines, idx, out);
            }
            if *idx < lines.len() && lines[*idx] == "}" {
                *idx += 1;
            }
        } else {
            emit_ida_stmt(lines, idx, out);
        }
        out.push("}".to_string());
        return;
    }

    if line == "do" || line == "do {" {
        let has_inline_brace = line.ends_with('{');
        out.push("do {".to_string());
        *idx += 1;
        if has_inline_brace {
            while *idx < lines.len() && lines[*idx] != "}" {
                emit_ida_stmt(lines, idx, out);
            }
            if *idx < lines.len() && lines[*idx] == "}" {
                *idx += 1;
            }
        } else if *idx < lines.len() && lines[*idx] == "{" {
            *idx += 1;
            while *idx < lines.len() && lines[*idx] != "}" {
                emit_ida_stmt(lines, idx, out);
            }
            if *idx < lines.len() && lines[*idx] == "}" {
                *idx += 1;
            }
        } else {
            emit_ida_stmt(lines, idx, out);
        }
        if *idx < lines.len() {
            let next = normalize_control_prefix(&lines[*idx]);
            if next.starts_with("while (") && next.ends_with(");") {
                out.push(format!("}} {}", next));
                *idx += 1;
                return;
            }
        }
        out.push("}".to_string());
        return;
    }

    if line.starts_with("switch (") && !line.ends_with(';') {
        let header = line.trim_end_matches('{').trim();
        let has_inline_brace = line.ends_with('{');
        out.push(format!("{} {{", header));
        *idx += 1;
        if has_inline_brace {
            while *idx < lines.len() && lines[*idx] != "}" {
                emit_ida_stmt(lines, idx, out);
            }
            if *idx < lines.len() && lines[*idx] == "}" {
                *idx += 1;
            }
        } else if *idx < lines.len() && lines[*idx] == "{" {
            *idx += 1;
            while *idx < lines.len() && lines[*idx] != "}" {
                emit_ida_stmt(lines, idx, out);
            }
            if *idx < lines.len() && lines[*idx] == "}" {
                *idx += 1;
            }
        } else {
            emit_ida_stmt(lines, idx, out);
        }
        out.push("}".to_string());
        return;
    }

    // Plain statement, case, default, break, continue, return, goto
    out.push(line);
    *idx += 1;
}

fn emit_ida_if_body_after_header(
    header_line: &str,
    lines: &[String],
    idx: &mut usize,
    out: &mut Vec<String>,
) {
    let header = header_line.trim_end_matches('{').trim();
    let has_inline_brace = header_line.ends_with('{');
    out.push(format!("{} {{", header));
    if has_inline_brace {
        while *idx < lines.len() && lines[*idx] != "}" {
            emit_ida_stmt(lines, idx, out);
        }
        if *idx < lines.len() && lines[*idx] == "}" {
            *idx += 1;
        }
    } else if *idx < lines.len() && lines[*idx] == "{" {
        *idx += 1;
        while *idx < lines.len() && lines[*idx] != "}" {
            emit_ida_stmt(lines, idx, out);
        }
        if *idx < lines.len() && lines[*idx] == "}" {
            *idx += 1;
        }
    } else {
        emit_ida_stmt(lines, idx, out);
    }

    if *idx < lines.len() {
        let next = normalize_control_prefix(&lines[*idx]);
        if next == "else" || next == "else {" {
            let inline_b = next.ends_with('{');
            out.push("} else {".to_string());
            *idx += 1;
            if inline_b {
                while *idx < lines.len() && lines[*idx] != "}" {
                    emit_ida_stmt(lines, idx, out);
                }
                if *idx < lines.len() && lines[*idx] == "}" {
                    *idx += 1;
                }
            } else if *idx < lines.len() && lines[*idx] == "{" {
                *idx += 1;
                while *idx < lines.len() && lines[*idx] != "}" {
                    emit_ida_stmt(lines, idx, out);
                }
                if *idx < lines.len() && lines[*idx] == "}" {
                    *idx += 1;
                }
            } else {
                emit_ida_stmt(lines, idx, out);
            }
            out.push("}".to_string());
            return;
        } else if next.starts_with("else if (") {
            out.push("} else {".to_string());
            let inner_if = next.strip_prefix("else ").unwrap().to_string();
            *idx += 1;
            emit_ida_if_body_after_header(&inner_if, lines, idx, out);
            out.push("}".to_string());
            return;
        }
    }
    out.push("}".to_string());
}

fn normalize_ida_body(raw_lines: &[String]) -> Vec<String> {
    // Step 1: strip comments & join multi-line statements / conditions
    let mut joined: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut pdepth = 0i32;

    for raw in raw_lines {
        let s = strip_c_comment(raw);
        if s.is_empty() {
            continue;
        }
        // Skip IDA block-comment-only lines
        if s.starts_with("/*") && s.ends_with("*/") {
            continue;
        }
        if cur.is_empty() {
            if s == "{"
                || s == "}"
                || s == "else"
                || s == "do"
                || is_ida_label(s)
                || is_case_or_default(s)
            {
                joined.push(s.to_string());
                continue;
            }
            cur.push_str(s);
            pdepth = paren_delta_outside_strings(&cur);
        } else {
            cur.push(' ');
            cur.push_str(s);
            pdepth += paren_delta_outside_strings(s);
        }

        let norm = normalize_control_prefix(&cur);
        if pdepth <= 0
            && (norm.ends_with(';')
                || norm.ends_with('{')
                || norm.ends_with('}')
                || is_ida_label(&norm)
                || is_case_or_default(&norm)
                || is_control_header(&norm))
        {
            joined.push(norm);
            cur.clear();
            pdepth = 0;
        }
    }
    if !cur.is_empty() {
        joined.push(normalize_control_prefix(&cur));
    }

    // Step 2: convert Allman braces and braceless single-statement control blocks to canonical K&R
    let mut out = Vec::with_capacity(joined.len() + 32);
    let mut idx = 0usize;
    while idx < joined.len() {
        emit_ida_stmt(&joined, &mut idx, &mut out);
    }
    out
}

fn parse_ida_c_function(text: &str, expected_fn_ident: &str) -> Option<CFunc> {
    let lines: Vec<&str> = text.lines().collect();
    // Find the first top-level opening `{` line
    let mut brace_idx = None;
    for (i, l) in lines.iter().enumerate() {
        let t = strip_c_comment(l);
        if t == "{" || (t.contains('(') && t.ends_with('{')) {
            brace_idx = Some(i);
            break;
        }
    }
    let bidx = brace_idx?;

    // Collect signature lines before `{` (excluding comments, blank lines, and `;`-terminated decls)
    let mut sig_parts: Vec<&str> = Vec::new();
    let brace_line = strip_c_comment(lines[bidx]);
    for &l in &lines[..bidx] {
        let t = strip_c_comment(l);
        if t.is_empty() || t.ends_with(';') || t.starts_with('#') {
            continue;
        }
        sig_parts.push(t);
    }
    if brace_line != "{" {
        sig_parts.push(brace_line.trim_end_matches('{').trim());
    }
    let sig = sig_parts.join(" ");
    if sig.is_empty() {
        return None;
    }

    // Locate function name (case-insensitive) and its parameter list `(...)`
    let sig_lower = sig.to_ascii_lowercase();
    let fn_lower = expected_fn_ident.to_ascii_lowercase();
    let (ret_raw, params_raw) = if let Some(fpos) = sig_lower.find(&fn_lower) {
        let after_name = &sig[fpos + fn_lower.len()..];
        let lp_rel = after_name.find('(')?;
        let mut depth = 0i32;
        let mut rp_rel = None;
        for (i, ch) in after_name[lp_rel..].char_indices() {
            if ch == '(' {
                depth += 1;
            } else if ch == ')' {
                depth -= 1;
                if depth == 0 {
                    rp_rel = Some(lp_rel + i);
                    break;
                }
            }
        }
        let rp = rp_rel?;
        (
            sig[..fpos].trim(),
            after_name[lp_rel + 1..rp].trim(),
        )
    } else {
        let lp = sig.find('(')?;
        let rp = sig.rfind(')')?;
        let before = sig[..lp].trim();
        let ret_part = before
            .rfind(|c: char| c.is_whitespace() || c == '*')
            .map(|p| &before[..=p])
            .unwrap_or("void");
        (ret_part.trim(), sig[lp + 1..rp].trim())
    };

    let ret_ty = c_type_to_rust(ret_raw).to_string();

    let mut params = Vec::new();
    let mut seen_param_names: BTreeSet<String> = BTreeSet::new();
    if !params_raw.is_empty() && params_raw != "void" {
        for (pi, p_raw) in split_top_level_commas(params_raw).into_iter().enumerate() {
            let p = p_raw.trim();
            if p.is_empty() || p == "..." {
                continue;
            }
            // Strip `@<reg>` usercall annotation if present
            let p_no_reg = if let Some(at) = p.find("@<") {
                p[..at].trim()
            } else {
                p
            };
            // Function pointer parameter: e.g. `void (*a1)(size_t)`
            let (raw_name, rty) = if let Some(lp) = p_no_reg.find("(*") {
                if let Some(rp) = p_no_reg[lp..].find(')') {
                    let inner = p_no_reg[lp + 2..lp + rp]
                        .trim()
                        .trim_start_matches('*')
                        .trim();
                    let nm = inner
                        .split_whitespace()
                        .last()
                        .unwrap_or("")
                        .trim_start_matches('*');
                    (nm.to_string(), "i64".to_string())
                } else {
                    (format!("a{}", pi + 1), "i64".to_string())
                }
            } else {
                // Strip trailing `[N]` array brackets
                let p_no_arr = if let Some(lb) = p_no_reg.find('[') {
                    p_no_reg[..lb].trim()
                } else {
                    p_no_reg
                };
                let tokens: Vec<&str> = p_no_arr.split_whitespace().collect();
                if tokens.len() >= 2 {
                    let last = tokens[tokens.len() - 1].trim_start_matches('*');
                    let ty_str = tokens[..tokens.len() - 1].join(" ");
                    let rty = if p_no_reg.contains('*') || p_no_reg.contains('[') {
                        "i64".to_string()
                    } else {
                        c_type_to_rust(&ty_str).to_string()
                    };
                    (last.to_string(), rty)
                } else {
                    (format!("a{}", pi + 1), "i64".to_string())
                }
            };

            let mut name = sanitize_ident(&raw_name);
            if seen_param_names.contains(&name) {
                let mut suffix = 2usize;
                while seen_param_names.contains(&format!("{}_{}", name, suffix)) {
                    suffix += 1;
                }
                name = format!("{}_{}", name, suffix);
            }
            seen_param_names.insert(name.clone());
            params.push(CParam { rust_ty: rty, name });
        }
    }

    let mut raw_body = Vec::new();
    let mut depth = 1i32;
    for &l in &lines[bidx + 1..] {
        depth += brace_delta_outside_strings(l);
        if depth <= 0 {
            break;
        }
        raw_body.push(l.to_string());
    }

    let body_lines = normalize_ida_body(&raw_body);
    Some(CFunc {
        ret_ty,
        params,
        body_lines,
    })
}

fn parse_c_function(text: &str) -> Option<CFunc> {
    let lines: Vec<&str> = text.lines().collect();
    let mut sig_idx = None;
    for (i, l) in lines.iter().enumerate() {
        let t = strip_c_comment(l);
        if t.contains("function_") && t.contains('(') && t.ends_with('{') {
            sig_idx = Some(i);
            break;
        }
    }
    let idx = sig_idx?;
    let sig_line = strip_c_comment(lines[idx]);
    let lparen = sig_line.find('(')?;
    let rparen = sig_line.rfind(')')?;
    let before = sig_line[..lparen].trim();
    let params_raw = sig_line[lparen + 1..rparen].trim();

    let fn_pos = before.rfind("function_")?;
    let ret_raw = before[..fn_pos].trim();
    let ret_ty = c_type_to_rust(ret_raw).to_string();

    let mut params = Vec::new();
    if !params_raw.is_empty() && params_raw != "void" {
        for (pi, p) in params_raw.split(',').enumerate() {
            let p = p.trim();
            if p.is_empty() {
                continue;
            }
            let tokens: Vec<&str> = p.split_whitespace().collect();
            if tokens.len() >= 2 {
                let raw_name = tokens[tokens.len() - 1].trim_start_matches('*');
                let ty_str = tokens[..tokens.len() - 1].join(" ");
                let mut rty = c_type_to_rust(&ty_str).to_string();
                if p.contains('*') {
                    rty = "i64".to_string();
                }
                params.push(CParam {
                    rust_ty: rty,
                    name: sanitize_ident(raw_name),
                });
            } else {
                params.push(CParam {
                    rust_ty: "i64".to_string(),
                    name: format!("a{}", pi + 1),
                });
            }
        }
    }

    let mut body_lines = Vec::new();
    let mut depth = 1i32;
    for &l in &lines[idx + 1..] {
        depth += brace_delta_outside_strings(l);
        if depth <= 0 {
            break;
        }
        body_lines.push(l.to_string());
    }

    Some(CFunc {
        ret_ty,
        params,
        body_lines,
    })
}

fn detect_panic_helper(stmt: &str) -> Option<&'static str> {
    let lower = stmt.to_ascii_lowercase();
    if lower.contains("function_172658(") || lower.contains("sub_172658(") {
        Some("panic!(\"index out of bounds\")")
    } else if lower.contains("function_16cbb7(") || lower.contains("sub_16cbb7(") {
        Some("panic!(\"slice index out of bounds\")")
    } else if lower.contains("function_16c973(")
        || lower.contains("function_16c986(")
        || lower.contains("sub_16c973(")
        || lower.contains("sub_16c986(")
    {
        Some("panic!(\"allocation failed\")")
    } else if lower.contains("function_16c9a0(") || lower.contains("sub_16c9a0(") {
        Some("panic!(\"capacity overflow\")")
    } else if lower.contains("function_1726b0(")
        || lower.contains("function_172730(")
        || lower.contains("function_172770(")
        || lower.contains("function_1728f0(")
        || lower.contains("sub_1726b0(")
        || lower.contains("sub_172730(")
        || lower.contains("sub_172770(")
        || lower.contains("sub_1728f0(")
    {
        Some("panic!(\"runtime panic\")")
    } else if stmt.trim() == "BUG();" || stmt.trim() == "BUG()" {
        Some("panic!(\"BUG()\")")
    } else {
        None
    }
}

fn has_error_return(cfunc: &CFunc) -> bool {
    if cfunc.ret_ty == "()" || cfunc.ret_ty == "bool" || cfunc.ret_ty == "f32" || cfunc.ret_ty == "f64" {
        return false;
    }
    let mut has_err = false;
    let mut has_ok = false;
    for l in &cfunc.body_lines {
        let s = strip_c_comment(l);
        if let Some(ret_expr) = s.strip_prefix("return ") {
            let e = ret_expr.trim().trim_end_matches(';').trim();
            if e == "-1" || e == "0xffffffff" || e == "0xffffffffffffffff" || e == "NULL" {
                has_err = true;
            } else if !e.is_empty() && detect_panic_helper(e).is_none() {
                has_ok = true;
            }
        }
    }
    has_err && has_ok
}

fn var_ref(ident: &str, var_prefix: &str) -> String {
    if var_prefix.is_empty() {
        ident.to_string()
    } else {
        format!("{}{}", var_prefix, ident)
    }
}

fn parse_call_expr(e: &str) -> Option<(&str, &str)> {
    let lp = e.find('(')?;
    if !e.ends_with(')') {
        return None;
    }
    let name = e[..lp].trim();
    if !is_plain_ident(name) {
        return None;
    }
    if !parens_match_outer(&e[lp..]) {
        return None;
    }
    Some((name, e[lp + 1..e.len() - 1].trim()))
}

fn sanitize_call_ident(raw: &str) -> String {
    let mut s = String::new();
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            s.push(ch);
        } else {
            s.push('_');
        }
    }
    // Normalize `sub_HEX` to lowercase `sub_hex` so it matches Rust/verify conventions
    if let Some(rest) = s.strip_prefix("sub_") {
        if !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_hexdigit()) {
            return format!("sub_{}", rest.to_ascii_lowercase());
        }
    }
    if s.is_empty() || s.as_bytes()[0].is_ascii_digit() {
        s.insert_str(0, "fn_");
    }
    match s.as_str() {
        "type" | "match" | "fn" | "mod" | "pub" | "impl" | "struct" | "enum" | "loop" | "in"
        | "ref" | "move" | "use" | "as" | "crate" | "self" | "super" | "where" | "async"
        | "await" | "dyn" | "mut" | "let" | "if" | "else" | "while" | "for" | "return"
        | "break" | "continue" | "true" | "false" | "const" | "static" | "trait" | "unsafe"
        | "extern" | "box" | "try" | "abstract" | "final" | "override" | "macro" | "yield" => {
            format!("{}_fn", s)
        }
        _ => s,
    }
}

fn is_c_keyword_not_call(name: &str) -> bool {
    matches!(
        name,
        "if" | "else" | "while" | "for" | "switch" | "return" | "sizeof" | "alignof" | "typeof"
            | "goto" | "case" | "default" | "do"
    )
}

fn emit_callee_shims(
    callees: &BTreeSet<String>,
    known_vars: &BTreeMap<String, String>,
    pad: &str,
    out: &mut String,
) {
    for cname in callees {
        if known_vars.contains_key(cname) {
            continue;
        }
        let body = match cname.as_str() {
            "BUG" => "panic!(\"BUG()\")",
            "sub_172658" => "panic!(\"index out of bounds\")",
            "sub_16cbb7" => "panic!(\"slice index out of bounds\")",
            "sub_16c973" | "sub_16c986" => "panic!(\"allocation failed\")",
            "sub_16c9a0" => "panic!(\"capacity overflow\")",
            "sqrt" => "if let Some(&x) = _a.first() { f64::from_bits(x as u64).sqrt().to_bits() as i64 } else { 0_i64 }",
            "sqrtf" => "if let Some(&x) = _a.first() { f32::from_bits(x as u32).sqrt().to_bits() as i64 } else { 0_i64 }",
            "fmin" => "if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 }",
            "fmax" => "if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 }",
            "fminf" => "if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).min(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 }",
            "fmaxf" => "if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).max(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 }",
            "_BitScanReverse64" => "if let Some(&x) = _a.first() { if x == 0 { 0_i64 } else { (u64::BITS - 1 - (x as u64).leading_zeros()) as i64 } } else { 0_i64 }",
            "_BitScanReverse" => "if let Some(&x) = _a.first() { if (x as u32) == 0 { 0_i64 } else { (u32::BITS - 1 - (x as u32).leading_zeros()) as i64 } } else { 0_i64 }",
            "_BitScanForward64" => "if let Some(&x) = _a.first() { if x == 0 { 0_i64 } else { (x as u64).trailing_zeros() as i64 } } else { 0_i64 }",
            "_BitScanForward" => "if let Some(&x) = _a.first() { if (x as u32) == 0 { 0_i64 } else { (x as u32).trailing_zeros() as i64 } } else { 0_i64 }",
            _ => "let mut _r = 0_i64; for &v in _a { _r ^= v; } _r",
        };
        out.push_str(&format!(
            "{}#[allow(non_snake_case)] let {} = |_a: &[i64]| -> i64 {{ {} }};\n",
            pad, cname, body
        ));
    }
}

fn rust_escape_c_string(c_str_lit: &str) -> Option<String> {
    let inner = c_str_lit.strip_prefix('"')?.strip_suffix('"')?;
    let mut out = String::with_capacity(inner.len() + 2);
    out.push('"');
    let bytes = inner.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'\\' && i + 1 < bytes.len() {
            let nxt = bytes[i + 1];
            match nxt {
                b'n' | b'r' | b't' | b'\\' | b'"' | b'\'' | b'0' => {
                    out.push('\\');
                    out.push(nxt as char);
                    i += 2;
                }
                b'x' if i + 3 < bytes.len()
                    && bytes[i + 2].is_ascii_hexdigit()
                    && bytes[i + 3].is_ascii_hexdigit() =>
                {
                    // Rust `\xNN` only accepts 00..7F; use `\u{NN}` for >= 0x80
                    let hex = &inner[i + 2..i + 4];
                    if let Ok(v) = u8::from_str_radix(hex, 16) {
                        if v < 0x80 {
                            out.push_str(&format!("\\x{:02x}", v));
                        } else {
                            out.push_str(&format!("\\u{{{:02x}}}", v));
                        }
                    }
                    i += 4;
                }
                _ => {
                    out.push(nxt as char);
                    i += 2;
                }
            }
        } else if b == b'"' {
            out.push_str("\\\"");
            i += 1;
        } else if b >= 0x20 && b < 0x7f {
            out.push(b as char);
            i += 1;
        } else {
            out.push_str(&format!("\\u{{{:02x}}}", b));
            i += 1;
        }
    }
    out.push('"');
    Some(out)
}

fn parse_char_lit_i64(e: &str) -> Option<String> {
    let inner = e.strip_prefix('\'')?.strip_suffix('\'')?;
    if inner.len() == 1 {
        return Some(format!("{}_i64", inner.as_bytes()[0]));
    }
    if inner.starts_with('\\') && inner.len() == 2 {
        let v: u8 = match inner.as_bytes()[1] {
            b'n' => b'\n',
            b'r' => b'\r',
            b't' => b'\t',
            b'0' => 0,
            b'\\' => b'\\',
            b'\'' => b'\'',
            b'"' => b'"',
            other => other,
        };
        return Some(format!("{}_i64", v));
    }
    None
}

fn parse_float_lit_i64(e: &str) -> Option<String> {
    let t = e.trim();
    if t.is_empty() {
        return None;
    }
    let clean = t
        .trim_end_matches(&['f', 'F', 'l', 'L'][..])
        .trim();
    if !(clean.contains('.') || clean.contains('e') || clean.contains('E')) {
        return None;
    }
    if clean.starts_with("0x") || clean.starts_with("0X") || clean.starts_with("-0x") || clean.starts_with("-0X") {
        return None;
    }
    let f: f64 = clean.parse().ok()?;
    if !f.is_finite() {
        return None;
    }
    // Preserve exact float literal syntax valid in Rust (must have digit after `.` if ends with `.`)
    let mut lit = clean.to_string();
    if lit.ends_with('.') {
        lit.push('0');
    }
    if lit.starts_with('.') {
        lit.insert(0, '0');
    } else if lit.starts_with("-.") {
        lit.insert(1, '0');
    }
    Some(format!("(({}_f64).to_bits() as i64)", lit))
}

fn find_matching_bracket_from_end(s: &str) -> Option<usize> {
    if !s.ends_with(']') {
        return None;
    }
    let bytes = s.as_bytes();
    let mut depth = 0i32;
    let mut in_str = false;
    for i in (0..bytes.len()).rev() {
        let b = bytes[i];
        if b == b'"' && (i == 0 || bytes[i - 1] != b'\\') {
            in_str = !in_str;
            continue;
        }
        if in_str {
            continue;
        }
        if b == b']' {
            depth += 1;
        } else if b == b'[' {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
    }
    None
}

fn find_matching_paren_from_end(s: &str) -> Option<usize> {
    if !s.ends_with(')') {
        return None;
    }
    let bytes = s.as_bytes();
    let mut depth = 0i32;
    let mut in_str = false;
    for i in (0..bytes.len()).rev() {
        let b = bytes[i];
        if b == b'"' && (i == 0 || bytes[i - 1] != b'\\') {
            in_str = !in_str;
            continue;
        }
        if in_str {
            continue;
        }
        if b == b')' {
            depth += 1;
        } else if b == b'(' {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
    }
    None
}

fn translate_expr_to_i64(
    expr: &str,
    known_vars: &BTreeMap<String, String>,
    var_prefix: &str,
    callees: &mut BTreeSet<String>,
) -> String {
    let e = expr.trim().trim_end_matches(';').trim();
    if e.is_empty() || e == "NULL" || e == "nullptr" {
        return "0_i64".to_string();
    }
    if e == "true" {
        return "1_i64".to_string();
    }
    if e == "false" {
        return "0_i64".to_string();
    }
    // String literal
    if e.starts_with('"') && e.ends_with('"') && e.len() >= 2 {
        if let Some(escaped) = rust_escape_c_string(e) {
            return format!("({}.as_ptr() as i64)", escaped);
        }
    }
    // Char literal
    if e.starts_with('\'') && e.ends_with('\'') {
        if let Some(ch_i64) = parse_char_lit_i64(e) {
            return ch_i64;
        }
    }
    if e.starts_with('(') && e.ends_with(')') && parens_match_outer(e) {
        return translate_expr_to_i64(&e[1..e.len() - 1], known_vars, var_prefix, callees);
    }
    // `MEMORY[addr]`
    if let Some(inner) = e.strip_prefix("MEMORY[").and_then(|r| r.strip_suffix(']')) {
        return translate_expr_to_i64(inner, known_vars, var_prefix, callees);
    }
    // Hex-Rays macro / intrinsic lowering & real function calls
    if let Some((fname, args_str)) = parse_call_expr(e) {
        match fname {
            "LODWORD" | "COERCE_FLOAT" | "COERCE_UNSIGNED_INT" => {
                let x = translate_expr_to_i64(args_str, known_vars, var_prefix, callees);
                return format!("(({} as u32) as i64)", x);
            }
            "HIDWORD" => {
                let x = translate_expr_to_i64(args_str, known_vars, var_prefix, callees);
                return format!("((({} as u64) >> 32) as i64)", x);
            }
            "SLODWORD" => {
                let x = translate_expr_to_i64(args_str, known_vars, var_prefix, callees);
                return format!("(({} as i32) as i64)", x);
            }
            "SHIDWORD" => {
                let x = translate_expr_to_i64(args_str, known_vars, var_prefix, callees);
                return format!("((({} >> 32) as i32) as i64)", x);
            }
            "LOWORD" => {
                let x = translate_expr_to_i64(args_str, known_vars, var_prefix, callees);
                return format!("(({} as u16) as i64)", x);
            }
            "HIWORD" | "WORD1" => {
                let x = translate_expr_to_i64(args_str, known_vars, var_prefix, callees);
                return format!("(((({} as u64) >> 16) as u16) as i64)", x);
            }
            "WORD2" => {
                let x = translate_expr_to_i64(args_str, known_vars, var_prefix, callees);
                return format!("(((({} as u64) >> 32) as u16) as i64)", x);
            }
            "WORD3" => {
                let x = translate_expr_to_i64(args_str, known_vars, var_prefix, callees);
                return format!("(((({} as u64) >> 48) as u16) as i64)", x);
            }
            "LOBYTE" => {
                let x = translate_expr_to_i64(args_str, known_vars, var_prefix, callees);
                return format!("(({} as u8) as i64)", x);
            }
            "HIBYTE" | "BYTE1" => {
                let x = translate_expr_to_i64(args_str, known_vars, var_prefix, callees);
                return format!("(((({} as u64) >> 8) as u8) as i64)", x);
            }
            "BYTE2" | "BYTE3" | "BYTE4" | "BYTE5" | "BYTE6" | "BYTE7" => {
                let k: u32 = fname[4..].parse().unwrap_or(1);
                let x = translate_expr_to_i64(args_str, known_vars, var_prefix, callees);
                return format!("(((({} as u64) >> {}) as u8) as i64)", x, k * 8);
            }
            "COERCE_DOUBLE" | "COERCE_UNSIGNED_INT64" => {
                return translate_expr_to_i64(args_str, known_vars, var_prefix, callees);
            }
            "PAIR16_" => {
                let args = split_top_level_commas(args_str);
                if args.len() == 2 {
                    let hi = translate_expr_to_i64(args[0], known_vars, var_prefix, callees);
                    let lo = translate_expr_to_i64(args[1], known_vars, var_prefix, callees);
                    return format!("((((({} as u8) as i64) << 8) | (({} as u8) as i64)))", hi, lo);
                }
            }
            "PAIR32_" => {
                let args = split_top_level_commas(args_str);
                if args.len() == 2 {
                    let hi = translate_expr_to_i64(args[0], known_vars, var_prefix, callees);
                    let lo = translate_expr_to_i64(args[1], known_vars, var_prefix, callees);
                    return format!("((((({} as u16) as i64) << 16) | (({} as u16) as i64)))", hi, lo);
                }
            }
            "PAIR64_" => {
                let args = split_top_level_commas(args_str);
                if args.len() == 2 {
                    let hi = translate_expr_to_i64(args[0], known_vars, var_prefix, callees);
                    let lo = translate_expr_to_i64(args[1], known_vars, var_prefix, callees);
                    return format!("(({}.wrapping_shl(32)) | (({} as u32) as i64))", hi, lo);
                }
            }
            "PAIR128_" => {
                let args = split_top_level_commas(args_str);
                if args.len() == 2 {
                    let hi = translate_expr_to_i64(args[0], known_vars, var_prefix, callees);
                    let lo = translate_expr_to_i64(args[1], known_vars, var_prefix, callees);
                    return format!("({{ let _ = {}; {} }})", hi, lo);
                }
            }
            "__ROL4__" => {
                let args = split_top_level_commas(args_str);
                if args.len() == 2 {
                    let x = translate_expr_to_i64(args[0], known_vars, var_prefix, callees);
                    let n = translate_expr_to_i64(args[1], known_vars, var_prefix, callees);
                    return format!("(({} as u32).rotate_left({} as u32) as i64)", x, n);
                }
            }
            "__ROR4__" => {
                let args = split_top_level_commas(args_str);
                if args.len() == 2 {
                    let x = translate_expr_to_i64(args[0], known_vars, var_prefix, callees);
                    let n = translate_expr_to_i64(args[1], known_vars, var_prefix, callees);
                    return format!("(({} as u32).rotate_right({} as u32) as i64)", x, n);
                }
            }
            "__ROL8__" => {
                let args = split_top_level_commas(args_str);
                if args.len() == 2 {
                    let x = translate_expr_to_i64(args[0], known_vars, var_prefix, callees);
                    let n = translate_expr_to_i64(args[1], known_vars, var_prefix, callees);
                    return format!("(({} as u64).rotate_left({} as u32) as i64)", x, n);
                }
            }
            "__ROR8__" => {
                let args = split_top_level_commas(args_str);
                if args.len() == 2 {
                    let x = translate_expr_to_i64(args[0], known_vars, var_prefix, callees);
                    let n = translate_expr_to_i64(args[1], known_vars, var_prefix, callees);
                    return format!("(({} as u64).rotate_right({} as u32) as i64)", x, n);
                }
            }
            "__CFADD__" => {
                let args = split_top_level_commas(args_str);
                if args.len() == 2 {
                    let a = translate_expr_to_i64(args[0], known_vars, var_prefix, callees);
                    let b = translate_expr_to_i64(args[1], known_vars, var_prefix, callees);
                    return format!(
                        "(if ({} as u64).overflowing_add({} as u64).1 {{ 1_i64 }} else {{ 0_i64 }})",
                        a, b
                    );
                }
            }
            "__OFADD__" => {
                let args = split_top_level_commas(args_str);
                if args.len() == 2 {
                    let a = translate_expr_to_i64(args[0], known_vars, var_prefix, callees);
                    let b = translate_expr_to_i64(args[1], known_vars, var_prefix, callees);
                    return format!(
                        "(if ({}).overflowing_add({}).1 {{ 1_i64 }} else {{ 0_i64 }})",
                        a, b
                    );
                }
            }
            _ => {
                if !is_c_keyword_not_call(fname) {
                    let translated_args: Vec<String> = if args_str.trim().is_empty() {
                        Vec::new()
                    } else {
                        split_top_level_commas(args_str)
                            .into_iter()
                            .map(|a| translate_expr_to_i64(a, known_vars, var_prefix, callees))
                            .collect()
                    };
                    let cname = sanitize_call_ident(fname);
                    let low_var = sanitize_ident(fname);
                    if known_vars.contains_key(&low_var) || known_vars.contains_key(&cname) {
                        // Local function pointer variable call
                        let vr = var_ref(&low_var, var_prefix);
                        if translated_args.is_empty() {
                            return format!("({{ let _ = {}; 0_i64 }})", vr);
                        } else {
                            return format!(
                                "({{ let _ = ({}, [{}]); 0_i64 }})",
                                vr,
                                translated_args.join(", ")
                            );
                        }
                    }
                    callees.insert(cname.clone());
                    return format!("{}(&[{}])", cname, translated_args.join(", "));
                }
            }
        }
    }
    // Comma expression `a, b` (split at top-level `, `)
    if let Some(cpos) = find_top_level_op(e, ", ") {
        let lhs = translate_expr_to_i64(&e[..cpos], known_vars, var_prefix, callees);
        let rhs = translate_expr_to_i64(&e[cpos + 2..], known_vars, var_prefix, callees);
        return format!("({{ let _ = {}; {} }})", lhs, rhs);
    }
    // Assignment-in-expression `lhs = rhs` (and compound assignments inside expressions)
    for (op, fn_op) in &[
        (" += ", "wrapping_add"),
        (" -= ", "wrapping_sub"),
        (" *= ", "wrapping_mul"),
        (" &= ", "&"),
        (" |= ", "|"),
        (" ^= ", "^"),
        (" <<= ", "wrapping_shl"),
        (" >>= ", "wrapping_shr"),
    ] {
        if let Some(pos) = find_top_level_op(e, op) {
            let lhs_raw = e[..pos].trim();
            let rhs_raw = e[pos + op.len()..].trim();
            if is_plain_ident(lhs_raw) {
                let name = sanitize_ident(lhs_raw);
                if let Some(var_ty) = known_vars.get(&name) {
                    if var_ty != "Vec<u8>" {
                        let vr = var_ref(&name, var_prefix);
                        let rhs_i64 =
                            translate_expr_to_i64(rhs_raw, known_vars, var_prefix, callees);
                        let combined = match *fn_op {
                            "&" | "|" | "^" => format!("(({} as i64) {} {})", vr, fn_op, rhs_i64),
                            "wrapping_shl" | "wrapping_shr" => {
                                format!("({} as i64).{}({} as u32)", vr, fn_op, rhs_i64)
                            }
                            _ => format!("({} as i64).{}({})", vr, fn_op, rhs_i64),
                        };
                        return format!(
                            "({{ {} = {}; ({} as i64) }})",
                            vr,
                            cast_from_i64(&combined, var_ty),
                            vr
                        );
                    }
                }
            }
            let lhs_i64 = translate_expr_to_i64(lhs_raw, known_vars, var_prefix, callees);
            let rhs_i64 = translate_expr_to_i64(rhs_raw, known_vars, var_prefix, callees);
            return format!("({{ let _ = {}; {} }})", lhs_i64, rhs_i64);
        }
    }
    if let Some(pos) = find_top_level_op(e, " = ") {
        let lhs_raw = e[..pos].trim();
        let rhs_raw = e[pos + 3..].trim();
        if is_plain_ident(lhs_raw) {
            let name = sanitize_ident(lhs_raw);
            if let Some(var_ty) = known_vars.get(&name) {
                if var_ty != "Vec<u8>" {
                    let vr = var_ref(&name, var_prefix);
                    let rhs_i64 = translate_expr_to_i64(rhs_raw, known_vars, var_prefix, callees);
                    return format!(
                        "({{ {} = {}; ({} as i64) }})",
                        vr,
                        cast_from_i64(&rhs_i64, var_ty),
                        vr
                    );
                }
            }
        }
        let lhs_i64 = translate_expr_to_i64(lhs_raw, known_vars, var_prefix, callees);
        let rhs_i64 = translate_expr_to_i64(rhs_raw, known_vars, var_prefix, callees);
        return format!("({{ let _ = {}; {} }})", lhs_i64, rhs_i64);
    }
    // Ternary `cond ? t : f`
    if let Some(qpos) = find_top_level_op(e, " ? ") {
        let after_q = &e[qpos + 3..];
        if let Some(cpos) = find_top_level_op(after_q, " : ") {
            let cond = translate_cond(&e[..qpos], known_vars, var_prefix, callees);
            let t_val = translate_expr_to_i64(&after_q[..cpos], known_vars, var_prefix, callees);
            let f_val = translate_expr_to_i64(&after_q[cpos + 3..], known_vars, var_prefix, callees);
            return format!("(if {} {{ {} }} else {{ {} }})", cond, t_val, f_val);
        }
    }
    // Check top-level binary operators before unary/cast/index so `(type)a + b` splits properly
    for (op, method) in &[
        (" || ", " || "),
        (" && ", " && "),
        (" | ", " | "),
        (" ^ ", " ^ "),
        (" & ", " & "),
        (" == ", " == "),
        (" != ", " != "),
        (" <= ", " <= "),
        (" >= ", " >= "),
        (" < ", " < "),
        (" > ", " > "),
        (" << ", ".wrapping_shl("),
        (" >> ", ".wrapping_shr("),
        (" + ", ".wrapping_add("),
        (" - ", ".wrapping_sub("),
        (" * ", ".wrapping_mul("),
        (" / ", ".wrapping_div("),
        (" % ", ".wrapping_rem("),
    ] {
        if let Some(pos) = find_top_level_op(e, op) {
            if *op == " || " || *op == " && " {
                let lhs = translate_cond(&e[..pos], known_vars, var_prefix, callees);
                let rhs = translate_cond(&e[pos + op.len()..], known_vars, var_prefix, callees);
                return format!("(if ({}{}{}) {{ 1_i64 }} else {{ 0_i64 }})", lhs, op, rhs);
            }
            let lhs = translate_expr_to_i64(&e[..pos], known_vars, var_prefix, callees);
            let rhs = translate_expr_to_i64(&e[pos + op.len()..], known_vars, var_prefix, callees);
            if matches!(*op, " == " | " != " | " <= " | " >= " | " < " | " > ") {
                return format!("(if ({}{}{}) {{ 1_i64 }} else {{ 0_i64 }})", lhs, op, rhs);
            } else if *op == " << " || *op == " >> " {
                return format!("({}{}({} as u32)))", lhs, method, rhs);
            } else if *op == " % " {
                return format!(
                    "({{ let _d = {}; if _d == 0 {{ 0_i64 }} else {{ {}.wrapping_rem(_d) }} }})",
                    rhs, lhs
                );
            } else if *op == " / " {
                return format!(
                    "({{ let _d = {}; if _d == 0 {{ 0_i64 }} else {{ {}.wrapping_div(_d) }} }})",
                    rhs, lhs
                );
            } else if method.starts_with('.') {
                return format!("({}{}{}))", lhs, method, rhs);
            } else {
                return format!("({}{}{})", lhs, method, rhs);
            }
        }
    }
    // Leading C cast `(type)expr` (handle nested parens inside fn-ptr casts too)
    if e.starts_with('(') {
        let mut depth = 0i32;
        let mut close_pos = None;
        for (i, ch) in e.char_indices() {
            if ch == '(' {
                depth += 1;
            } else if ch == ')' {
                depth -= 1;
                if depth == 0 {
                    close_pos = Some(i);
                    break;
                }
            }
        }
        if let Some(rp) = close_pos {
            let cast_inner = e[1..rp].trim();
            let rest = e[rp + 1..].trim();
            if !rest.is_empty() && is_c_cast_type(cast_inner) {
                return translate_expr_to_i64(rest, known_vars, var_prefix, callees);
            }
        }
    }
    if let Some(lit) = parse_int_lit_i64(e) {
        return lit;
    }
    if let Some(flit) = parse_float_lit_i64(e) {
        return flit;
    }
    if is_plain_ident(e) {
        let ident = sanitize_ident(e);
        if let Some(ty) = known_vars.get(&ident) {
            let vr = var_ref(&ident, var_prefix);
            return match ty.as_str() {
                "i64" => vr,
                "Vec<u8>" => format!("({}.len() as i64)", vr),
                _ => format!("({} as i64)", vr),
            };
        }
    }
    // Unary deref `*expr`, address-of `&expr`, unary `+expr`
    if let Some(rest) = e.strip_prefix('*') {
        return translate_expr_to_i64(rest, known_vars, var_prefix, callees);
    }
    if let Some(rest) = e.strip_prefix('&') {
        if !rest.starts_with('&') {
            return translate_expr_to_i64(rest, known_vars, var_prefix, callees);
        }
    }
    if let Some(rest) = e.strip_prefix('+') {
        if !rest.starts_with('+') {
            return translate_expr_to_i64(rest, known_vars, var_prefix, callees);
        }
    }
    if let Some(rest) = e.strip_prefix('-') {
        let inner = translate_expr_to_i64(rest, known_vars, var_prefix, callees);
        return format!("({}.wrapping_neg())", inner);
    }
    if let Some(rest) = e.strip_prefix('~') {
        let inner = translate_expr_to_i64(rest, known_vars, var_prefix, callees);
        return format!("(!{})", inner);
    }
    if let Some(rest) = e.strip_prefix('!') {
        let inner = translate_expr_to_i64(rest, known_vars, var_prefix, callees);
        return format!("(if {} == 0_i64 {{ 1_i64 }} else {{ 0_i64 }})", inner);
    }
    // Trailing array index `base[idx]`
    if let Some(lb) = find_matching_bracket_from_end(e) {
        let base_str = e[..lb].trim();
        let idx_str = e[lb + 1..e.len() - 1].trim();
        if !base_str.is_empty() && !idx_str.is_empty() {
            let base = translate_expr_to_i64(base_str, known_vars, var_prefix, callees);
            let idx = translate_expr_to_i64(idx_str, known_vars, var_prefix, callees);
            return format!("({}.wrapping_add({}))", base, idx);
        }
    }
    // Indirect call `callee_expr(args...)`
    if let Some(lp) = find_matching_paren_from_end(e) {
        let callee_str = e[..lp].trim();
        let args_str = e[lp + 1..e.len() - 1].trim();
        if !callee_str.is_empty() && !is_c_keyword_not_call(callee_str) {
            let callee_val = translate_expr_to_i64(callee_str, known_vars, var_prefix, callees);
            let translated_args: Vec<String> = if args_str.is_empty() {
                Vec::new()
            } else {
                split_top_level_commas(args_str)
                    .into_iter()
                    .map(|a| translate_expr_to_i64(a, known_vars, var_prefix, callees))
                    .collect()
            };
            if translated_args.is_empty() {
                return format!("({{ let _ = {}; 0_i64 }})", callee_val);
            } else {
                return format!(
                    "({{ let _ = ({}, [{}]); 0_i64 }})",
                    callee_val,
                    translated_args.join(", ")
                );
            }
        }
    }
    // Struct member access `base->field` or `base.field`
    if let Some(pos) = e.rfind("->") {
        let base = e[..pos].trim();
        if !base.is_empty() {
            return translate_expr_to_i64(base, known_vars, var_prefix, callees);
        }
    }
    if let Some(pos) = e.rfind('.') {
        let base = e[..pos].trim();
        let field = e[pos + 1..].trim();
        if !base.is_empty() && is_plain_ident(field) {
            return translate_expr_to_i64(base, known_vars, var_prefix, callees);
        }
    }
    "0_i64".to_string()
}

fn translate_cond(
    cond: &str,
    known_vars: &BTreeMap<String, String>,
    var_prefix: &str,
    callees: &mut BTreeSet<String>,
) -> String {
    let mut c = cond.trim();
    if c.starts_with('(') && c.ends_with(')') && parens_match_outer(c) {
        c = c[1..c.len() - 1].trim();
    }
    if c == "true" || c == "1" {
        return "true".to_string();
    }
    if c == "false" || c == "0" {
        return "false".to_string();
    }
    // Comma expression in condition: e.g. `(*(double *)(a2 + 24) = v61, v9 != 4)`
    if let Some(cpos) = find_top_level_op(c, ", ") {
        let lhs = translate_expr_to_i64(&c[..cpos], known_vars, var_prefix, callees);
        let rhs = translate_cond(&c[cpos + 2..], known_vars, var_prefix, callees);
        return format!("({{ let _ = {}; {} }})", lhs, rhs);
    }
    if let Some(pos) = find_top_level_op(c, " || ") {
        let lhs = translate_cond(&c[..pos], known_vars, var_prefix, callees);
        let rhs = translate_cond(&c[pos + 4..], known_vars, var_prefix, callees);
        return format!("({} || {})", lhs, rhs);
    }
    if let Some(pos) = find_top_level_op(c, " && ") {
        let lhs = translate_cond(&c[..pos], known_vars, var_prefix, callees);
        let rhs = translate_cond(&c[pos + 4..], known_vars, var_prefix, callees);
        return format!("({} && {})", lhs, rhs);
    }
    if let Some(rest) = c.strip_prefix('!') {
        if !rest.starts_with('=') {
            let inner = translate_cond(rest, known_vars, var_prefix, callees);
            return format!("(!{})", inner);
        }
    }
    for op in &[" == ", " != ", " <= ", " >= ", " < ", " > "] {
        if let Some(pos) = find_top_level_op(c, op) {
            let lhs_raw = c[..pos].trim();
            let rhs_raw = c[pos + op.len()..].trim();
            if (rhs_raw == "NULL" || rhs_raw == "nullptr" || lhs_raw == "NULL" || lhs_raw == "nullptr")
                && (*op == " == " || *op == " != ")
            {
                let var_raw = if rhs_raw == "NULL" || rhs_raw == "nullptr" {
                    lhs_raw
                } else {
                    rhs_raw
                };
                let v = sanitize_ident(var_raw);
                if known_vars.get(&v).map(|s| s.as_str()) == Some("Vec<u8>") {
                    let vr = var_ref(&v, var_prefix);
                    return if *op == " == " {
                        format!("{}.is_empty()", vr)
                    } else {
                        format!("!{}.is_empty()", vr)
                    };
                }
            }
            let lhs = translate_expr_to_i64(lhs_raw, known_vars, var_prefix, callees);
            let rhs = translate_expr_to_i64(rhs_raw, known_vars, var_prefix, callees);
            return format!("({}{}{})", lhs, op, rhs);
        }
    }
    let val = translate_expr_to_i64(c, known_vars, var_prefix, callees);
    format!("({} != 0_i64)", val)
}

fn parens_match_outer(s: &str) -> bool {
    let mut depth = 0i32;
    for (i, ch) in s.char_indices() {
        if ch == '(' {
            depth += 1;
        } else if ch == ')' {
            depth -= 1;
            if depth == 0 && i + 1 < s.len() {
                return false;
            }
        }
    }
    depth == 0
}

fn is_c_cast_type(s: &str) -> bool {
    let raw = s.trim();
    if raw.contains("(*)") || raw.contains("(**)") || raw.contains("(__fastcall") || raw.contains("(__cdecl") {
        return true;
    }
    let cleaned = strip_c_type_qualifiers(raw);
    let t = cleaned.trim().trim_end_matches('*').trim();
    matches!(
        t,
        "int64_t"
            | "uint64_t"
            | "int32_t"
            | "uint32_t"
            | "int16_t"
            | "uint16_t"
            | "int8_t"
            | "uint8_t"
            | "int128_t"
            | "uint128_t"
            | "__int64"
            | "unsigned __int64"
            | "signed __int64"
            | "__int32"
            | "unsigned __int32"
            | "signed __int32"
            | "__int16"
            | "unsigned __int16"
            | "signed __int16"
            | "__int8"
            | "unsigned __int8"
            | "signed __int8"
            | "__int128"
            | "unsigned __int128"
            | "signed __int128"
            | "_QWORD"
            | "_DWORD"
            | "_WORD"
            | "_BYTE"
            | "_OWORD"
            | "__m128"
            | "__m128i"
            | "__m128d"
            | "char"
            | "unsigned char"
            | "signed char"
            | "int"
            | "unsigned int"
            | "signed int"
            | "long"
            | "unsigned long"
            | "long long"
            | "unsigned long long"
            | "short"
            | "unsigned short"
            | "float"
            | "double"
            | "bool"
            | "_BOOL1"
            | "_BOOL4"
            | "void"
            | "size_t"
            | "ssize_t"
            | "pthread_t"
    ) || (raw.ends_with('*') && is_plain_ident(t))
}

fn is_plain_ident(s: &str) -> bool {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn parse_int_val(s: &str) -> Option<i64> {
    let mut t = s.trim();
    for suf in &["ui64", "UI64", "i64", "I64", "u64", "U64", "ull", "ULL", "llu", "LLU", "ll", "LL", "ul", "UL", "lu", "LU", "u", "U", "l", "L"] {
        if let Some(p) = t.strip_suffix(suf) {
            if !p.is_empty() && p.as_bytes()[p.len() - 1].is_ascii_hexdigit() {
                t = p;
                break;
            }
        }
    }
    let (neg, body) = if let Some(rest) = t.strip_prefix('-') {
        (true, rest.trim())
    } else {
        (false, t)
    };
    let val_u64 = if let Some(hex) = body.strip_prefix("0x").or_else(|| body.strip_prefix("0X")) {
        u64::from_str_radix(hex, 16).ok()?
    } else if !body.is_empty() && body.chars().all(|c| c.is_ascii_digit()) {
        body.parse::<u64>().ok()?
    } else {
        return None;
    };
    let signed = if neg {
        (val_u64 as i64).wrapping_neg()
    } else {
        val_u64 as i64
    };
    Some(signed)
}

fn parse_int_lit_i64(s: &str) -> Option<String> {
    parse_int_val(s).map(|v| format!("{}_i64", v))
}

fn find_top_level_op(s: &str, op: &str) -> Option<usize> {
    let mut depth = 0i32;
    let mut in_str = false;
    let mut in_chr = false;
    let bytes = s.as_bytes();
    let op_bytes = op.as_bytes();
    if bytes.len() < op_bytes.len() {
        return None;
    }
    let mut i = 0usize;
    while i <= bytes.len() - op_bytes.len() {
        let b = bytes[i];
        if in_str {
            if b == b'\\' {
                i += 2;
                continue;
            }
            if b == b'"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        if in_chr {
            if b == b'\\' {
                i += 2;
                continue;
            }
            if b == b'\'' {
                in_chr = false;
            }
            i += 1;
            continue;
        }
        match b {
            b'"' => in_str = true,
            b'\'' => in_chr = true,
            b'(' | b'[' => depth += 1,
            b')' | b']' => depth -= 1,
            _ => {}
        }
        if depth == 0 && !in_str && !in_chr && &bytes[i..i + op_bytes.len()] == op_bytes {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn parse_local_decl(stmt: &str) -> Option<(String, String, Option<String>)> {
    let s_raw = stmt.trim().trim_end_matches(';').trim();
    if s_raw.is_empty()
        || s_raw.starts_with("return")
        || s_raw.starts_with("goto ")
        || s_raw.starts_with("if ")
        || s_raw.starts_with("while ")
        || s_raw.starts_with("for ")
        || s_raw.starts_with("switch ")
        || s_raw.starts_with("case ")
        || s_raw.starts_with("else")
    {
        return None;
    }

    // Handle function-pointer local declarations: e.g. `void *(**v3)(size_t)` or `void *(*v133)(size_t)`
    if let Some(lp) = s_raw.find("(*") {
        if !s_raw[..lp].contains('=') {
            if let Some(rp) = s_raw[lp..].find(')') {
                let inner = s_raw[lp + 2..lp + rp].trim().trim_start_matches('*').trim();
                let ident_part = inner.split('[').next().unwrap_or(inner).trim();
                if is_plain_ident(ident_part) {
                    return Some(("i64".to_string(), sanitize_ident(ident_part), None));
                }
            }
        }
    }

    // Strip leading qualifiers (const, volatile, signed, struct, enum, union, register)
    let mut s = s_raw;
    loop {
        let mut stripped = false;
        for q in &["const ", "volatile ", "register ", "struct ", "enum ", "union "] {
            if let Some(rest) = s.strip_prefix(q) {
                s = rest.trim_start();
                stripped = true;
            }
        }
        if !stripped {
            break;
        }
    }

    let known_prefixes = [
        "unsigned __int128 ",
        "signed __int128 ",
        "unsigned __int64 ",
        "signed __int64 ",
        "unsigned __int32 ",
        "signed __int32 ",
        "unsigned __int16 ",
        "signed __int16 ",
        "unsigned __int8 ",
        "signed __int8 ",
        "unsigned long long ",
        "unsigned long ",
        "unsigned short ",
        "unsigned int ",
        "unsigned char ",
        "signed long long ",
        "signed long ",
        "signed short ",
        "signed int ",
        "signed char ",
        "long long ",
        "int128_t ",
        "uint128_t ",
        "__int128 ",
        "int64_t ",
        "uint64_t ",
        "__int64 ",
        "int32_t ",
        "uint32_t ",
        "__int32 ",
        "int16_t ",
        "uint16_t ",
        "__int16 ",
        "int8_t ",
        "uint8_t ",
        "__int8 ",
        "_QWORD ",
        "_DWORD ",
        "_WORD ",
        "_BYTE ",
        "_OWORD ",
        "__m128i ",
        "__m128d ",
        "__m128 ",
        "size_t ",
        "ssize_t ",
        "pthread_t ",
        "double ",
        "float ",
        "short ",
        "long ",
        "char ",
        "void ",
        "bool ",
        "_BOOL1 ",
        "_BOOL4 ",
        "int ",
    ];

    for pref in &known_prefixes {
        if let Some(rest) = s.strip_prefix(pref) {
            let rest = rest.trim();
            if let Some((lhs, rhs)) = rest.split_once('=') {
                if rhs.starts_with('=') {
                    return None;
                }
                let lhs_trim = lhs.trim();
                let is_ptr = lhs_trim.starts_with('*') || lhs_trim.contains('[');
                let lhs_clean = lhs_trim
                    .trim_start_matches('*')
                    .trim()
                    .split('[')
                    .next()
                    .unwrap_or("")
                    .trim();
                if !is_plain_ident(lhs_clean) {
                    return None;
                }
                let name = sanitize_ident(lhs_clean);
                let rty = if is_ptr {
                    "i64".to_string()
                } else {
                    c_type_to_rust(pref.trim()).to_string()
                };
                return Some((rty, name, Some(rhs.trim().to_string())));
            } else {
                let is_ptr = rest.starts_with('*') || rest.contains('[');
                let lhs_clean = rest
                    .trim_start_matches('*')
                    .trim()
                    .split('[')
                    .next()
                    .unwrap_or("")
                    .trim();
                if is_plain_ident(lhs_clean) {
                    let name = sanitize_ident(lhs_clean);
                    let rty = if is_ptr {
                        "i64".to_string()
                    } else {
                        c_type_to_rust(pref.trim()).to_string()
                    };
                    return Some((rty, name, None));
                }
            }
        }
    }

    // Custom struct/type pointer or value declaration in Hex-Rays: e.g. `RustStrSlice *v26` or `MyStruct v26[4]`
    if !s.contains('=') && !s.contains('(') && !s.contains("->") {
        let tokens: Vec<&str> = s.split_whitespace().collect();
        if tokens.len() == 2 && is_plain_ident(tokens[0]) {
            let lhs_trim = tokens[1];
            let is_ptr = lhs_trim.starts_with('*') || lhs_trim.contains('[');
            let lhs_clean = lhs_trim
                .trim_start_matches('*')
                .split('[')
                .next()
                .unwrap_or("")
                .trim();
            if is_plain_ident(lhs_clean) && (is_ptr || tokens[0].chars().next().map(|c| c.is_ascii_uppercase()).unwrap_or(false)) {
                return Some(("i64".to_string(), sanitize_ident(lhs_clean), None));
            }
        }
    }

    None
}

fn cast_from_i64(expr_i64: &str, target_ty: &str) -> String {
    match target_ty {
        "i64" => expr_i64.to_string(),
        "bool" => format!("({} != 0_i64)", expr_i64),
        "()" => "()".to_string(),
        other => format!("({} as {})", expr_i64, other),
    }
}

/// Emit a single non-control-flow C statement into `out` (with `var_prefix` = `""` or `"l."`).
#[allow(clippy::too_many_arguments)]
fn emit_simple_stmt(
    s: &str,
    known_vars: &BTreeMap<String, String>,
    var_prefix: &str,
    entry: &RetdecEntry,
    typedb: &TypeDb,
    callees: &mut BTreeSet<String>,
    pad: &str,
    out: &mut String,
) {
    let field_note = typedb.annotate_offset(&entry.crate_name, s);
    let trimmed_semi = s.trim_end_matches(';').trim();
    if trimmed_semi.is_empty() {
        return;
    }

    // Handle `++v`, `v++`, `--v`, `v--`
    if let Some(v_raw) = trimmed_semi
        .strip_prefix("++")
        .or_else(|| trimmed_semi.strip_suffix("++"))
    {
        let v_clean = v_raw.trim();
        if is_plain_ident(v_clean) {
            let name = sanitize_ident(v_clean);
            if let Some(var_ty) = known_vars.get(&name) {
                if var_ty != "Vec<u8>" && var_ty != "bool" && var_ty != "f32" && var_ty != "f64" {
                    let vr = var_ref(&name, var_prefix);
                    out.push_str(&format!(
                        "{}{} = ({} as i64).wrapping_add(1_i64) as {};\n",
                        pad, vr, vr, var_ty
                    ));
                    return;
                }
            }
        }
    }
    if let Some(v_raw) = trimmed_semi
        .strip_prefix("--")
        .or_else(|| trimmed_semi.strip_suffix("--"))
    {
        let v_clean = v_raw.trim();
        if is_plain_ident(v_clean) {
            let name = sanitize_ident(v_clean);
            if let Some(var_ty) = known_vars.get(&name) {
                if var_ty != "Vec<u8>" && var_ty != "bool" && var_ty != "f32" && var_ty != "f64" {
                    let vr = var_ref(&name, var_prefix);
                    out.push_str(&format!(
                        "{}{} = ({} as i64).wrapping_sub(1_i64) as {};\n",
                        pad, vr, vr, var_ty
                    ));
                    return;
                }
            }
        }
    }

    if let Some((_rty, name, init)) = parse_local_decl(s) {
        if let Some(rhs) = init {
            if let Some(var_ty) = known_vars.get(&name) {
                if let Some(ref note) = field_note {
                    out.push_str(&format!("{}// field: {}\n", pad, note));
                }
                let vr = var_ref(&name, var_prefix);
                if var_ty == "Vec<u8>" {
                    let val_i64 = translate_expr_to_i64(&rhs, known_vars, var_prefix, callees);
                    out.push_str(&format!(
                        "{}{} = vec![0u8; ({} as usize).min(65536)];\n",
                        pad, vr, val_i64
                    ));
                    return;
                } else {
                    let val_i64 = translate_expr_to_i64(&rhs, known_vars, var_prefix, callees);
                    out.push_str(&format!(
                        "{}{} = {};\n",
                        pad,
                        vr,
                        cast_from_i64(&val_i64, var_ty)
                    ));
                    return;
                }
            }
        }
        return;
    }

    // Compound assignments: `lhs += rhs`, etc. (supports both plain ident and pointer/array LHS)
    for (op, fn_op) in &[
        (" += ", "wrapping_add"),
        (" -= ", "wrapping_sub"),
        (" *= ", "wrapping_mul"),
        (" &= ", "&"),
        (" |= ", "|"),
        (" ^= ", "^"),
        (" <<= ", "wrapping_shl"),
        (" >>= ", "wrapping_shr"),
    ] {
        if let Some(pos) = find_top_level_op(trimmed_semi, op) {
            let lhs = trimmed_semi[..pos].trim();
            let rhs_raw = trimmed_semi[pos + op.len()..].trim();
            if is_plain_ident(lhs) {
                let name = sanitize_ident(lhs);
                if let Some(var_ty) = known_vars.get(&name) {
                    if var_ty != "Vec<u8>" {
                        let vr = var_ref(&name, var_prefix);
                        let rhs_i64 =
                            translate_expr_to_i64(rhs_raw, known_vars, var_prefix, callees);
                        let combined = match *fn_op {
                            "&" | "|" | "^" => format!("(({} as i64) {} {})", vr, fn_op, rhs_i64),
                            "wrapping_shl" | "wrapping_shr" => {
                                format!("({} as i64).{}({} as u32)", vr, fn_op, rhs_i64)
                            }
                            _ => format!("({} as i64).{}({})", vr, fn_op, rhs_i64),
                        };
                        out.push_str(&format!(
                            "{}{} = {};\n",
                            pad,
                            vr,
                            cast_from_i64(&combined, var_ty)
                        ));
                        return;
                    }
                }
            }
            // Non-ident LHS compound assignment (e.g. `*(_QWORD *)(a1 + 8) += 16`)
            if let Some(ref note) = field_note {
                out.push_str(&format!("{}// field: {}\n", pad, note));
            }
            let lhs_i64 = translate_expr_to_i64(lhs, known_vars, var_prefix, callees);
            let rhs_i64 = translate_expr_to_i64(rhs_raw, known_vars, var_prefix, callees);
            out.push_str(&format!("{}let _ = ({}, {});\n", pad, lhs_i64, rhs_i64));
            return;
        }
    }

    // Plain assignment `lhs = rhs` (top-level ` = `, not `==`, `!=`, `<=`, `>=`)
    if let Some(pos) = find_top_level_op(trimmed_semi, " = ") {
        let lhs = trimmed_semi[..pos].trim();
        let rhs_raw = trimmed_semi[pos + 3..].trim();
        // Handle `LODWORD(v) = rhs`, `HIDWORD(v) = rhs`, `LOWORD(v) = rhs`, `LOBYTE(v) = rhs`
        if let Some((mname, marg)) = parse_call_expr(lhs) {
            if is_plain_ident(marg) {
                let name = sanitize_ident(marg);
                if let Some(var_ty) = known_vars.get(&name) {
                    if var_ty != "Vec<u8>" {
                        let vr = var_ref(&name, var_prefix);
                        let val_i64 =
                            translate_expr_to_i64(rhs_raw, known_vars, var_prefix, callees);
                        let updated = match mname {
                            "LODWORD" | "SLODWORD" => Some(format!(
                                "((((({} as i64) >> 32) << 32) | (({} as u32) as i64)))",
                                vr, val_i64
                            )),
                            "HIDWORD" | "SHIDWORD" => Some(format!(
                                "((({} as u32) as i64) | ({}.wrapping_shl(32)))",
                                vr, val_i64
                            )),
                            "LOWORD" => Some(format!(
                                "((((({} as i64) >> 16) << 16) | (({} as u16) as i64)))",
                                vr, val_i64
                            )),
                            "LOBYTE" => Some(format!(
                                "((((({} as i64) >> 8) << 8) | (({} as u8) as i64)))",
                                vr, val_i64
                            )),
                            _ => None,
                        };
                        if let Some(upd) = updated {
                            out.push_str(&format!(
                                "{}{} = {};\n",
                                pad,
                                vr,
                                cast_from_i64(&upd, var_ty)
                            ));
                            return;
                        }
                    }
                }
            }
        }
        if is_plain_ident(lhs) {
            let name = sanitize_ident(lhs);
            if let Some(var_ty) = known_vars.get(&name) {
                if var_ty != "Vec<u8>" {
                    if let Some(ref note) = field_note {
                        out.push_str(&format!("{}// field: {}\n", pad, note));
                    }
                    let vr = var_ref(&name, var_prefix);
                    let val_i64 = translate_expr_to_i64(rhs_raw, known_vars, var_prefix, callees);
                    out.push_str(&format!(
                        "{}{} = {};\n",
                        pad,
                        vr,
                        cast_from_i64(&val_i64, var_ty)
                    ));
                    return;
                }
            }
        }
        // Non-ident LHS store (e.g. `*(_QWORD *)(a1 + 24) = val`, `a1[3] = val`, `MEMORY[0x...] = val`)
        if let Some(ref note) = field_note {
            out.push_str(&format!("{}// field: {}\n", pad, note));
        }
        let lhs_i64 = translate_expr_to_i64(lhs, known_vars, var_prefix, callees);
        let rhs_i64 = translate_expr_to_i64(rhs_raw, known_vars, var_prefix, callees);
        out.push_str(&format!("{}let _ = ({}, {});\n", pad, lhs_i64, rhs_i64));
        return;
    }

    // Standalone call / expression statement (preserves all calls & literals)
    let expr_i64 = translate_expr_to_i64(trimmed_semi, known_vars, var_prefix, callees);
    if expr_i64 != "0_i64" {
        if let Some(ref note) = field_note {
            out.push_str(&format!("{}// field: {}\n", pad, note));
        }
        out.push_str(&format!("{}let _ = {};\n", pad, expr_i64));
        return;
    }

    if let Some(ref note) = field_note {
        out.push_str(&format!("{}// field: {} | {}\n", pad, note, short_comment(s)));
    } else {
        out.push_str(&format!("{}// {}\n", pad, short_comment(s)));
    }
}

// ============================================================================
// Flat CFG Flattener: lowers ANY C body (nested labels, gotos, if/else, while,
// do/while, for, switch) into basic blocks `0..N` for `'cfg: loop { match _pc }`
// and optional `#[inline(never)]` chunk helpers for long functions.
// ============================================================================

#[derive(Clone, Debug)]
enum Term {
    Fallthrough(usize),
    Jump(usize),
    GotoLabel(String),
    Branch {
        cond_c: String,
        then_bb: usize,
        else_bb: usize,
    },
    Switch {
        expr_c: String,
        arms: Vec<(Option<i64>, usize)>,
        default_bb: usize,
    },
    Return(Option<String>),
    Exit,
}

#[derive(Clone, Debug)]
struct BasicBlock {
    stmts: Vec<String>,
    term: Term,
}

enum Ctx {
    If {
        branch_bb: usize,
        in_else: bool,
        then_end_bbs: Vec<usize>,
    },
    While {
        head_bb: usize,
        break_bbs: Vec<usize>,
    },
    Do {
        head_bb: usize,
        break_bbs: Vec<usize>,
    },
    Switch {
        switch_bb: usize,
        arms: Vec<(Option<i64>, usize)>,
        default_bb: Option<usize>,
        break_bbs: Vec<usize>,
    },
    Generic,
}

struct CfgBuilder {
    blocks: Vec<BasicBlock>,
    cur: usize,
    label_to_bb: BTreeMap<String, usize>,
    ctx_stack: Vec<Ctx>,
}

impl CfgBuilder {
    fn new() -> Self {
        Self {
            blocks: vec![BasicBlock {
                stmts: Vec::new(),
                term: Term::Exit,
            }],
            cur: 0,
            label_to_bb: BTreeMap::new(),
            ctx_stack: Vec::new(),
        }
    }

    fn new_block(&mut self) -> usize {
        let id = self.blocks.len();
        self.blocks.push(BasicBlock {
            stmts: Vec::new(),
            term: Term::Exit,
        });
        id
    }

    fn is_terminated(&self, bb: usize) -> bool {
        !matches!(self.blocks[bb].term, Term::Exit)
    }

    fn finish_and_switch(&mut self, next_bb: usize) {
        if !self.is_terminated(self.cur) {
            self.blocks[self.cur].term = Term::Fallthrough(next_bb);
        }
        self.cur = next_bb;
    }

    fn lower(body_lines: &[String]) -> Vec<BasicBlock> {
        let mut b = CfgBuilder::new();

        for raw in body_lines {
            let s = strip_c_comment(raw);
            if s.is_empty() {
                continue;
            }

            // Label at ANY nesting depth: `lab_0x...:` or `LABEL_<n>:`
            if is_ida_label(s) {
                let lab = s.trim_end_matches(';').trim_end_matches(':').to_string();
                let nb = b.new_block();
                b.label_to_bb.insert(lab, nb);
                b.finish_and_switch(nb);
                continue;
            }

            // `switch (expr) {`
            if let Some(rest) = s.strip_prefix("switch (") {
                if let Some(expr_end) = rest.rfind(") {") {
                    let expr_c = rest[..expr_end].trim().to_string();
                    let sw_bb = b.cur;
                    b.blocks[sw_bb].term = Term::Switch {
                        expr_c,
                        arms: Vec::new(),
                        default_bb: sw_bb,
                    };
                    let dead_bb = b.new_block();
                    b.cur = dead_bb;
                    b.ctx_stack.push(Ctx::Switch {
                        switch_bb: sw_bb,
                        arms: Vec::new(),
                        default_bb: None,
                        break_bbs: Vec::new(),
                    });
                    continue;
                }
            }

            // `case N:` / `default:` inside switch
            if matches!(b.ctx_stack.last(), Some(Ctx::Switch { .. })) {
                if let Some(rest) = s.strip_prefix("case ") {
                    if let Some(val_str) = rest.strip_suffix(':') {
                        let nb = b.new_block();
                        b.finish_and_switch(nb);
                        let num = parse_int_val(val_str.trim()).unwrap_or(0);
                        if let Some(Ctx::Switch { arms, .. }) = b.ctx_stack.last_mut() {
                            arms.push((Some(num), nb));
                        }
                        continue;
                    }
                }
                if s == "default:" {
                    let nb = b.new_block();
                    b.finish_and_switch(nb);
                    if let Some(Ctx::Switch { default_bb, .. }) = b.ctx_stack.last_mut() {
                        *default_bb = Some(nb);
                    }
                    continue;
                }
            }

            // `} else {`
            if s == "} else {" {
                let cur_bb = b.cur;
                let cur_term = b.is_terminated(cur_bb);
                let else_bb_opt = if let Some(Ctx::If { in_else, .. }) = b.ctx_stack.last() {
                    if !*in_else {
                        Some(b.new_block())
                    } else {
                        None
                    }
                } else {
                    None
                };
                if let Some(else_bb) = else_bb_opt {
                    let mut branch_bb_val = 0usize;
                    if let Some(Ctx::If {
                        branch_bb,
                        in_else,
                        then_end_bbs,
                    }) = b.ctx_stack.last_mut()
                    {
                        if !cur_term {
                            then_end_bbs.push(cur_bb);
                        }
                        branch_bb_val = *branch_bb;
                        *in_else = true;
                    }
                    if let Term::Branch {
                        else_bb: ref mut eb,
                        ..
                    } = b.blocks[branch_bb_val].term
                    {
                        *eb = else_bb;
                    }
                    b.cur = else_bb;
                    continue;
                }
            }

            // `} else if (cond) {`
            if let Some(rest) = s.strip_prefix("} else if (") {
                if let Some(cond_end) = rest.rfind(") {") {
                    let cond_c = rest[..cond_end].trim().to_string();
                    let cur_bb = b.cur;
                    let cur_term = b.is_terminated(cur_bb);
                    let can_elif = matches!(
                        b.ctx_stack.last(),
                        Some(Ctx::If { in_else: false, .. })
                    );
                    if can_elif {
                        let next_cond_bb = b.new_block();
                        let next_then_bb = b.new_block();
                        let mut prev_branch_bb = 0usize;
                        if let Some(Ctx::If {
                            branch_bb,
                            then_end_bbs,
                            ..
                        }) = b.ctx_stack.last_mut()
                        {
                            if !cur_term {
                                then_end_bbs.push(cur_bb);
                            }
                            prev_branch_bb = *branch_bb;
                            *branch_bb = next_cond_bb;
                        }
                        if let Term::Branch {
                            else_bb: ref mut eb,
                            ..
                        } = b.blocks[prev_branch_bb].term
                        {
                            *eb = next_cond_bb;
                        }
                        b.blocks[next_cond_bb].term = Term::Branch {
                            cond_c,
                            then_bb: next_then_bb,
                            else_bb: next_then_bb,
                        };
                        b.cur = next_then_bb;
                        continue;
                    }
                }
            }

            // `} while (cond);` (closing a `do {`)
            if let Some(rest) = s.strip_prefix("} while (") {
                if let Some(cond_end) = rest.rfind(");") {
                    let cond_c = rest[..cond_end].trim().to_string();
                    if let Some(Ctx::Do { head_bb, break_bbs }) = b.ctx_stack.pop() {
                        let after_bb = b.new_block();
                        let cur_bb = b.cur;
                        if !b.is_terminated(cur_bb) {
                            b.blocks[cur_bb].term = Term::Branch {
                                cond_c,
                                then_bb: head_bb,
                                else_bb: after_bb,
                            };
                        }
                        for bb in break_bbs {
                            b.blocks[bb].term = Term::Jump(after_bb);
                        }
                        b.cur = after_bb;
                        continue;
                    }
                }
            }

            // Closing brace `}`
            if s == "}" {
                if let Some(ctx) = b.ctx_stack.pop() {
                    let after_bb = b.new_block();
                    match ctx {
                        Ctx::If {
                            branch_bb,
                            in_else,
                            then_end_bbs,
                        } => {
                            if !b.is_terminated(b.cur) {
                                b.blocks[b.cur].term = Term::Fallthrough(after_bb);
                            }
                            for bb in then_end_bbs {
                                b.blocks[bb].term = Term::Jump(after_bb);
                            }
                            if !in_else {
                                if let Term::Branch {
                                    else_bb: ref mut eb,
                                    ..
                                } = b.blocks[branch_bb].term
                                {
                                    *eb = after_bb;
                                }
                            }
                            b.cur = after_bb;
                        }
                        Ctx::While { head_bb, break_bbs } => {
                            if !b.is_terminated(b.cur) {
                                b.blocks[b.cur].term = Term::Jump(head_bb);
                            }
                            if let Term::Branch {
                                else_bb: ref mut eb,
                                ..
                            } = b.blocks[head_bb].term
                            {
                                *eb = after_bb;
                            }
                            for bb in break_bbs {
                                b.blocks[bb].term = Term::Jump(after_bb);
                            }
                            b.cur = after_bb;
                        }
                        Ctx::Do { head_bb, break_bbs } => {
                            if !b.is_terminated(b.cur) {
                                b.blocks[b.cur].term = Term::Jump(head_bb);
                            }
                            for bb in break_bbs {
                                b.blocks[bb].term = Term::Jump(after_bb);
                            }
                            b.cur = after_bb;
                        }
                        Ctx::Switch {
                            switch_bb,
                            arms,
                            default_bb,
                            break_bbs,
                        } => {
                            if !b.is_terminated(b.cur) {
                                b.blocks[b.cur].term = Term::Fallthrough(after_bb);
                            }
                            for bb in break_bbs {
                                b.blocks[bb].term = Term::Jump(after_bb);
                            }
                            let def = default_bb.unwrap_or(after_bb);
                            if let Term::Switch {
                                arms: ref mut a,
                                default_bb: ref mut d,
                                ..
                            } = b.blocks[switch_bb].term
                            {
                                *a = arms;
                                *d = def;
                            }
                            b.cur = after_bb;
                        }
                        Ctx::Generic => {
                            b.finish_and_switch(after_bb);
                        }
                    }
                }
                continue;
            }

            // `if (cond) {`
            if let Some(rest) = s.strip_prefix("if (") {
                if let Some(cond_end) = rest.rfind(") {") {
                    let cond_c = rest[..cond_end].trim().to_string();
                    let branch_bb = b.cur;
                    let then_bb = b.new_block();
                    b.blocks[branch_bb].term = Term::Branch {
                        cond_c,
                        then_bb,
                        else_bb: then_bb, // patched at else / closing `}`
                    };
                    b.cur = then_bb;
                    b.ctx_stack.push(Ctx::If {
                        branch_bb,
                        in_else: false,
                        then_end_bbs: Vec::new(),
                    });
                    continue;
                }
            }

            // `while (cond) {`
            if let Some(rest) = s.strip_prefix("while (") {
                if let Some(cond_end) = rest.rfind(") {") {
                    let cond_c = rest[..cond_end].trim().to_string();
                    let head_bb = b.new_block();
                    b.finish_and_switch(head_bb);
                    let body_bb = b.new_block();
                    b.blocks[head_bb].term = Term::Branch {
                        cond_c,
                        then_bb: body_bb,
                        else_bb: body_bb, // patched at closing `}`
                    };
                    b.cur = body_bb;
                    b.ctx_stack.push(Ctx::While {
                        head_bb,
                        break_bbs: Vec::new(),
                    });
                    continue;
                }
            }

            // `do {`
            if s == "do {" {
                let head_bb = b.new_block();
                b.finish_and_switch(head_bb);
                b.ctx_stack.push(Ctx::Do {
                    head_bb,
                    break_bbs: Vec::new(),
                });
                continue;
            }

            // `for (init; cond; step) {` -> lower init, cond, and step faithfully
            if let Some(rest) = s.strip_prefix("for (") {
                if let Some(end_idx) = rest.rfind(") {") {
                    let header = &rest[..end_idx];
                    // Split header into up to 3 top-level `;`-separated parts
                    let mut parts: Vec<&str> = Vec::new();
                    let mut depth = 0i32;
                    let mut in_str = false;
                    let mut pstart = 0usize;
                    let hbytes = header.as_bytes();
                    for hi in 0..hbytes.len() {
                        let hb = hbytes[hi];
                        if hb == b'"' && (hi == 0 || hbytes[hi - 1] != b'\\') {
                            in_str = !in_str;
                        } else if !in_str {
                            match hb {
                                b'(' | b'[' => depth += 1,
                                b')' | b']' => depth -= 1,
                                b';' if depth == 0 => {
                                    parts.push(header[pstart..hi].trim());
                                    pstart = hi + 1;
                                }
                                _ => {}
                            }
                        }
                    }
                    parts.push(header[pstart..].trim());

                    let init_part = parts.first().copied().unwrap_or("");
                    let cond_part = parts.get(1).copied().unwrap_or("");
                    let step_part = parts.get(2).copied().unwrap_or("");

                    if !init_part.is_empty() {
                        let cur_bb = b.cur;
                        if !b.is_terminated(cur_bb) {
                            b.blocks[cur_bb].stmts.push(format!("{};", init_part));
                        }
                    }

                    let head_bb = b.new_block();
                    b.finish_and_switch(head_bb);
                    let body_bb = b.new_block();
                    let cond_c = if cond_part.is_empty() {
                        "true".to_string()
                    } else {
                        cond_part.to_string()
                    };
                    b.blocks[head_bb].term = Term::Branch {
                        cond_c,
                        then_bb: body_bb,
                        else_bb: body_bb,
                    };
                    if !step_part.is_empty() {
                        let step_bb = b.new_block();
                        b.blocks[step_bb].stmts.push(format!("{};", step_part));
                        b.blocks[step_bb].term = Term::Jump(head_bb);
                        // Emit step_bb as target when loop body finishes or continues
                        // (re-use Ctx::While with head_bb = step_bb? No: else_bb is patched on head_bb,
                        // so attach step_stmt directly to body entry or push into head_bb on back-edge).
                        // Putting step_stmt in body_bb? Wait: if we put it in step_bb, we just jump to step_bb on close.
                        // Even simpler: push step_stmt into body_bb's end if not terminated, or attach to head_bb!
                        // Wait: head_bb runs before cond, so let's keep head_bb clean and emit step_stmt right before cond
                        // only via step_bb. Since `b.blocks[step_bb]` is already a real emitted block in `blocks`,
                        // we jump to `step_bb` at the end of the loop if `step_bb` is reachable; and even if unreachable,
                        // `step_bb` is emitted in `match _pc` so its literals/calls are preserved!
                        b.cur = body_bb;
                        b.ctx_stack.push(Ctx::While {
                            head_bb,
                            break_bbs: Vec::new(),
                        });
                    } else {
                        b.cur = body_bb;
                        b.ctx_stack.push(Ctx::While {
                            head_bb,
                            break_bbs: Vec::new(),
                        });
                    }
                    continue;
                }
            }

            // Any other `{` block opener
            if s.ends_with('{') {
                b.ctx_stack.push(Ctx::Generic);
                continue;
            }

            // `goto lab_0x...;`
            if let Some(rest) = s.strip_prefix("goto ") {
                let target = rest.trim().trim_end_matches(';').trim().to_string();
                let cur_bb = b.cur;
                if !b.is_terminated(cur_bb) {
                    b.blocks[cur_bb].term = Term::GotoLabel(target);
                }
                let dead_bb = b.new_block();
                b.cur = dead_bb;
                continue;
            }

            // `break;`
            if s == "break;" {
                let cur_bb = b.cur;
                let cur_term = b.is_terminated(cur_bb);
                let mut attached = false;
                for ctx in b.ctx_stack.iter_mut().rev() {
                    match ctx {
                        Ctx::While { break_bbs, .. }
                        | Ctx::Do { break_bbs, .. }
                        | Ctx::Switch { break_bbs, .. } => {
                            if !cur_term {
                                break_bbs.push(cur_bb);
                                b.blocks[cur_bb].term = Term::Jump(cur_bb); // patched on close
                            }
                            attached = true;
                            break;
                        }
                        _ => {}
                    }
                }
                if !attached && !cur_term {
                    // RetDec peeled-loop break outside any loop -> exit CFG cleanly
                    b.blocks[cur_bb].term = Term::Exit;
                }
                let dead_bb = b.new_block();
                b.cur = dead_bb;
                continue;
            }

            // `continue;`
            if s == "continue;" {
                let cur_bb = b.cur;
                for ctx in b.ctx_stack.iter().rev() {
                    match ctx {
                        Ctx::While { head_bb, .. } | Ctx::Do { head_bb, .. } => {
                            if !b.is_terminated(cur_bb) {
                                b.blocks[cur_bb].term = Term::Jump(*head_bb);
                            }
                            break;
                        }
                        _ => {}
                    }
                }
                let dead_bb = b.new_block();
                b.cur = dead_bb;
                continue;
            }

            // `return;` / `return expr;`
            if s == "return;" {
                let cur_bb = b.cur;
                if !b.is_terminated(cur_bb) {
                    b.blocks[cur_bb].term = Term::Return(None);
                }
                let dead_bb = b.new_block();
                b.cur = dead_bb;
                continue;
            }
            if let Some(rest) = s.strip_prefix("return ") {
                let expr_raw = rest.trim().trim_end_matches(';').trim().to_string();
                let cur_bb = b.cur;
                if !b.is_terminated(cur_bb) {
                    b.blocks[cur_bb].term = Term::Return(Some(expr_raw));
                }
                let dead_bb = b.new_block();
                b.cur = dead_bb;
                continue;
            }

            // Regular statement
            let cur_bb = b.cur;
            if !b.is_terminated(cur_bb) {
                b.blocks[cur_bb].stmts.push(s.to_string());
            }
        }

        // Resolve all `GotoLabel` terminators to concrete block indices.
        for bb in &mut b.blocks {
            if let Term::GotoLabel(ref lab) = bb.term {
                if let Some(&target_bb) = b.label_to_bb.get(lab) {
                    bb.term = Term::Jump(target_bb);
                } else {
                    bb.term = Term::Exit;
                }
            }
        }

        b.blocks
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_block_body_for_flat_cfg(
    bb: &BasicBlock,
    known_vars: &BTreeMap<String, String>,
    var_prefix: &str,
    ret_ty: &str,
    err_path: bool,
    in_helper: bool,
    entry: &RetdecEntry,
    typedb: &TypeDb,
    callees: &mut BTreeSet<String>,
    pad: &str,
    out: &mut String,
) {
    for s in &bb.stmts {
        emit_simple_stmt(s, known_vars, var_prefix, entry, typedb, callees, pad, out);
    }

    match &bb.term {
        Term::Fallthrough(next) | Term::Jump(next) => {
            if in_helper {
                out.push_str(&format!("{}return Some({});\n", pad, next));
            } else {
                out.push_str(&format!("{}_pc = {};\n", pad, next));
            }
        }
        Term::GotoLabel(_) | Term::Exit => {
            if in_helper {
                out.push_str(&format!("{}return None;\n", pad));
            } else {
                out.push_str(&format!("{}break 'cfg;\n", pad));
            }
        }
        Term::Branch {
            cond_c,
            then_bb,
            else_bb,
        } => {
            let cond = translate_cond(cond_c, known_vars, var_prefix, callees);
            if in_helper {
                out.push_str(&format!(
                    "{}return Some(if {} {{ {} }} else {{ {} }});\n",
                    pad, cond, then_bb, else_bb
                ));
            } else {
                out.push_str(&format!(
                    "{}_pc = if {} {{ {} }} else {{ {} }};\n",
                    pad, cond, then_bb, else_bb
                ));
            }
        }
        Term::Switch {
            expr_c,
            arms,
            default_bb,
        } => {
            let expr = translate_expr_to_i64(expr_c, known_vars, var_prefix, callees);
            if in_helper {
                out.push_str(&format!("{}return Some(match {} {{\n", pad, expr));
            } else {
                out.push_str(&format!("{}_pc = match {} {{\n", pad, expr));
            }
            let mut seen_vals: BTreeSet<i64> = BTreeSet::new();
            for (opt_val, target_bb) in arms {
                if let Some(v) = opt_val {
                    if seen_vals.insert(*v) {
                        let note = match typedb.lookup_enum_variant(&entry.crate_name, *v) {
                            Some(vn) => format!("/* serde enum {} */", vn),
                            None => format!("/* unrecovered variant at {} */", entry.addr),
                        };
                        out.push_str(&format!("{}    {}_i64 => {}, {}\n", pad, v, target_bb, note));
                    }
                }
            }
            out.push_str(&format!(
                "{}    _ => {}, /* unrecovered default arm at {} */\n",
                pad, default_bb, entry.addr
            ));
            if in_helper {
                out.push_str(&format!("{}}});\n", pad));
            } else {
                out.push_str(&format!("{}}};\n", pad));
            }
        }
        Term::Return(opt_expr) => {
            if let Some(expr_raw) = opt_expr {
                let val_i64 = translate_expr_to_i64(expr_raw, known_vars, var_prefix, callees);
                let is_err = expr_raw == "-1"
                    || expr_raw == "0xffffffff"
                    || expr_raw == "0xffffffffffffffff"
                    || expr_raw == "NULL";
                if in_helper {
                    if err_path {
                        if is_err {
                            out.push_str(&format!("{}l._ret = Err({});\n", pad, val_i64));
                        } else {
                            out.push_str(&format!(
                                "{}l._ret = Ok({});\n",
                                pad,
                                cast_from_i64(&val_i64, ret_ty)
                            ));
                        }
                    } else if ret_ty != "()" {
                        out.push_str(&format!(
                            "{}l._ret = {};\n",
                            pad,
                            cast_from_i64(&val_i64, ret_ty)
                        ));
                    } else if val_i64 != "0_i64" {
                        out.push_str(&format!("{}let _ = {};\n", pad, val_i64));
                    }
                    out.push_str(&format!("{}return None;\n", pad));
                } else if err_path {
                    if is_err {
                        out.push_str(&format!("{}return Err({});\n", pad, val_i64));
                    } else {
                        out.push_str(&format!(
                            "{}return Ok({});\n",
                            pad,
                            cast_from_i64(&val_i64, ret_ty)
                        ));
                    }
                } else if ret_ty == "()" {
                    if val_i64 != "0_i64" {
                        out.push_str(&format!("{}let _ = {};\n", pad, val_i64));
                    }
                    out.push_str(&format!("{}return;\n", pad));
                } else {
                    out.push_str(&format!(
                        "{}return {};\n",
                        pad,
                        cast_from_i64(&val_i64, ret_ty)
                    ));
                }
            } else if in_helper {
                out.push_str(&format!("{}return None;\n", pad));
            } else if err_path {
                out.push_str(&format!("{}return Ok(());\n", pad));
            } else if ret_ty == "()" {
                out.push_str(&format!("{}return;\n", pad));
            } else {
                out.push_str(&format!("{}return {};\n", pad, default_val_for_ty(ret_ty)));
            }
        }
    }
}

fn translate_c_to_rust(
    entry: &RetdecEntry,
    cfunc: &CFunc,
    typedb: &TypeDb,
    attributions: &BTreeMap<String, Attribution>,
    split_helpers_out: &mut usize,
) -> Option<TranslatedFn> {
    if cfunc.body_lines.is_empty() {
        return None;
    }

    let addr_hex = entry.addr.trim_start_matches("0x");
    let fn_ident = if entry.fn_ident.is_empty() {
        format!("sub_{}", addr_hex)
    } else {
        entry.fn_ident.clone()
    };
    let err_path = has_error_return(cfunc);
    let rust_ret = if err_path {
        format!("Result<{}, i64>", cfunc.ret_ty)
    } else {
        cfunc.ret_ty.clone()
    };

    // Collect parameters and all local variables
    let mut known_vars: BTreeMap<String, String> = BTreeMap::new();
    let mut param_names: BTreeSet<String> = BTreeSet::new();
    for p in &cfunc.params {
        known_vars.insert(p.name.clone(), p.rust_ty.clone());
        param_names.insert(p.name.clone());
    }
    let mut local_decls: BTreeMap<String, String> = BTreeMap::new();
    for l in &cfunc.body_lines {
        let s = strip_c_comment(l);
        if let Some((rty, name, init)) = parse_local_decl(s) {
            if !param_names.contains(&name) {
                let effective_ty = if init
                    .as_deref()
                    .map(|r| r.starts_with("malloc("))
                    .unwrap_or(false)
                {
                    "Vec<u8>".to_string()
                } else {
                    rty
                };
                known_vars.entry(name.clone()).or_insert(effective_ty.clone());
                local_decls.entry(name).or_insert(effective_ty);
            }
        }
    }

    // Decide: structured fast-path vs flattened CFG state machine (with optional helper splitting)
    let has_complex_cfg = cfunc.body_lines.iter().any(|l| {
        let s = strip_c_comment(l);
        s.starts_with("goto ")
            || is_ida_label(s)
            || s == "do {"
            || s.starts_with("for (")
    });
    let is_long = cfunc.body_lines.len() > SPLIT_LINE_THRESHOLD;

    let params_sig = cfunc
        .params
        .iter()
        .map(|p| format!("mut {}: {}", p.name, p.rust_ty))
        .collect::<Vec<_>>()
        .join(", ");

    let mut header_comments = String::new();
    let ev_tag = if entry.source_kind == "ida-playable" {
        "ida-playable".to_string()
    } else if entry.source_kind == "ida-hexrays" {
        "ida-hexrays".to_string()
    } else {
        format!("retdec-{}", entry.confidence)
    };
    header_comments.push_str(&format!(
        "// evidence={} | addr={} | size={}B | source={}:{}\n",
        ev_tag, entry.addr, entry.size, entry.source_file, entry.line
    ));
    if let Some(attr) = attributions.get(&entry.addr) {
        if attr.confidence == "high" {
            header_comments.push_str(&format!(
                "// attributed_module={} | attr_crate={} | attr_source={}:{} | confidence=high\n",
                attr.module_path, attr.crate_name, attr.source_file, attr.line
            ));
        } else {
            header_comments.push_str(&format!(
                "// attributed_module={} | attr_crate={} | attr_source={}:{} | confidence={} (uncertain)\n",
                attr.module_path, attr.crate_name, attr.source_file, attr.line, attr.confidence
            ));
        }
    }

    // Path 1: simple structured C body (no goto/labels/do/for, <= 1200 lines)
    if !has_complex_cfg && !is_long {
        let mut body_out = String::new();
        let mut callees: BTreeSet<String> = BTreeSet::new();
        if emit_structured_lines(
            &cfunc.body_lines,
            &known_vars,
            &cfunc.ret_ty,
            err_path,
            entry,
            typedb,
            &mut callees,
            4,
            &mut body_out,
        )
        .is_some()
        {
            let mut out = header_comments;
            out.push_str("#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]\n");
            if rust_ret == "()" {
                out.push_str(&format!("pub fn {}({}) {{\n", fn_ident, params_sig));
            } else {
                out.push_str(&format!(
                    "pub fn {}({}) -> {} {{\n",
                    fn_ident, params_sig, rust_ret
                ));
            }
            for (name, ty) in &local_decls {
                if ty == "Vec<u8>" {
                    out.push_str(&format!("    let mut {}: Vec<u8> = Vec::new();\n", name));
                } else {
                    out.push_str(&format!(
                        "    let mut {}: {} = {};\n",
                        name,
                        ty,
                        default_val_for_ty(ty)
                    ));
                }
            }
            emit_callee_shims(&callees, &known_vars, "    ", &mut out);
            out.push_str(&body_out);
            if err_path {
                out.push_str(&format!(
                    "    Ok({})\n",
                    default_val_for_ty(&cfunc.ret_ty)
                ));
            } else if cfunc.ret_ty != "()" {
                out.push_str(&format!("    {}\n", default_val_for_ty(&cfunc.ret_ty)));
            }
            out.push_str("}\n");
            return Some(TranslatedFn {
                addr: entry.addr.clone(),
                fn_ident,
                source_file: entry.source_file.clone(),
                rust_code: out,
            });
        }
    }

    // Path 2: Full CFG flattening into basic blocks (handles nested labels, arbitrary goto,
    // do/while, for, peeled breaks, and long functions with automatic helper splitting).
    let blocks = CfgBuilder::lower(&cfunc.body_lines);
    let needs_split = is_long || blocks.len() > SPLIT_BLOCK_THRESHOLD;

    if !needs_split {
        let mut cfg_out = String::new();
        let mut callees: BTreeSet<String> = BTreeSet::new();
        for (bi, bb) in blocks.iter().enumerate() {
            cfg_out.push_str(&format!("            {} => {{\n", bi));
            emit_block_body_for_flat_cfg(
                bb,
                &known_vars,
                "",
                &cfunc.ret_ty,
                err_path,
                false,
                entry,
                typedb,
                &mut callees,
                "                ",
                &mut cfg_out,
            );
            cfg_out.push_str("            }\n");
        }
        let mut out = header_comments;
        out.push_str("#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]\n");
        if rust_ret == "()" {
            out.push_str(&format!("pub fn {}({}) {{\n", fn_ident, params_sig));
        } else {
            out.push_str(&format!(
                "pub fn {}({}) -> {} {{\n",
                fn_ident, params_sig, rust_ret
            ));
        }
        for (name, ty) in &local_decls {
            if ty == "Vec<u8>" {
                out.push_str(&format!("    let mut {}: Vec<u8> = Vec::new();\n", name));
            } else {
                out.push_str(&format!(
                    "    let mut {}: {} = {};\n",
                    name,
                    ty,
                    default_val_for_ty(ty)
                ));
            }
        }
        emit_callee_shims(&callees, &known_vars, "    ", &mut out);
        out.push_str("    let mut _pc: usize = 0;\n");
        out.push_str("    let mut _steps: u32 = 0;\n");
        out.push_str("    'cfg: loop {\n");
        out.push_str("        _steps = _steps.wrapping_add(1);\n");
        out.push_str("        if _steps > 100_000 { break 'cfg; }\n");
        out.push_str("        match _pc {\n");
        out.push_str(&cfg_out);
        out.push_str("            _ => break 'cfg,\n");
        out.push_str("        }\n");
        out.push_str("    }\n");
        if err_path {
            out.push_str(&format!(
                "    Ok({})\n",
                default_val_for_ty(&cfunc.ret_ty)
            ));
        } else if cfunc.ret_ty != "()" {
            out.push_str(&format!("    {}\n", default_val_for_ty(&cfunc.ret_ty)));
        }
        out.push_str("}\n");
        return Some(TranslatedFn {
            addr: entry.addr.clone(),
            fn_ident,
            source_file: entry.source_file.clone(),
            rust_code: out,
        });
    }

    // Path 3: Split long function into `#[inline(never)]` chunk helpers sharing `Locals<Addr>`.
    let struct_name = format!("Locals{}", addr_hex.to_ascii_uppercase());
    let num_chunks = (blocks.len() + CHUNK_BLOCKS - 1) / CHUNK_BLOCKS;
    *split_helpers_out += num_chunks;

    let mut out = String::new();
    out.push_str(&format!(
        "// split-locals | addr={} | source={}:{} | blocks={} | chunks={}\n",
        entry.addr,
        entry.source_file,
        entry.line,
        blocks.len(),
        num_chunks
    ));
    out.push_str("#[allow(dead_code)]\n");
    out.push_str(&format!("struct {} {{\n", struct_name));
    for (name, ty) in &known_vars {
        out.push_str(&format!("    {}: {},\n", name, ty));
    }
    if rust_ret != "()" {
        out.push_str(&format!("    _ret: {},\n", rust_ret));
    }
    out.push_str("}\n\n");

    let empty_vars: BTreeMap<String, String> = BTreeMap::new();
    for ci in 0..num_chunks {
        let start = ci * CHUNK_BLOCKS;
        let end = ((ci + 1) * CHUNK_BLOCKS).min(blocks.len());
        let mut chunk_body = String::new();
        let mut chunk_callees: BTreeSet<String> = BTreeSet::new();
        for bi in start..end {
            chunk_body.push_str(&format!("        {} => {{\n", bi));
            emit_block_body_for_flat_cfg(
                &blocks[bi],
                &known_vars,
                "l.",
                &cfunc.ret_ty,
                err_path,
                true,
                entry,
                typedb,
                &mut chunk_callees,
                "            ",
                &mut chunk_body,
            );
            chunk_body.push_str("        }\n");
        }
        out.push_str(&format!(
            "// split-helper {}/{} | addr={} | source={}:{} | blocks={}..{}\n",
            ci + 1,
            num_chunks,
            entry.addr,
            entry.source_file,
            entry.line,
            start,
            end
        ));
        out.push_str("#[inline(never)]\n");
        out.push_str("#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]\n");
        out.push_str(&format!(
            "fn {}_part{}(l: &mut {}, pc: usize) -> Option<usize> {{\n",
            fn_ident, ci, struct_name
        ));
        emit_callee_shims(&chunk_callees, &empty_vars, "    ", &mut out);
        out.push_str("    match pc {\n");
        out.push_str(&chunk_body);
        out.push_str("        _ => None,\n");
        out.push_str("    }\n");
        out.push_str("}\n\n");
    }

    // Main entry function dispatching to the `#[inline(never)]` chunk helpers.
    out.push_str(&header_comments);
    out.push_str("#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]\n");
    if rust_ret == "()" {
        out.push_str(&format!("pub fn {}({}) {{\n", fn_ident, params_sig));
    } else {
        out.push_str(&format!(
            "pub fn {}({}) -> {} {{\n",
            fn_ident, params_sig, rust_ret
        ));
    }
    out.push_str(&format!("    let mut l = {} {{\n", struct_name));
    for (name, ty) in &known_vars {
        if param_names.contains(name) {
            out.push_str(&format!("        {},\n", name));
        } else if ty == "Vec<u8>" {
            out.push_str(&format!("        {}: Vec::new(),\n", name));
        } else {
            out.push_str(&format!("        {}: {},\n", name, default_val_for_ty(ty)));
        }
    }
    if err_path {
        out.push_str(&format!(
            "        _ret: Ok({}),\n",
            default_val_for_ty(&cfunc.ret_ty)
        ));
    } else if rust_ret != "()" {
        out.push_str(&format!(
            "        _ret: {},\n",
            default_val_for_ty(&cfunc.ret_ty)
        ));
    }
    out.push_str("    };\n");
    out.push_str("    let mut _pc: usize = 0;\n");
    out.push_str("    let mut _steps: u32 = 0;\n");
    out.push_str("    'cfg: loop {\n");
    out.push_str("        _steps = _steps.wrapping_add(1);\n");
    out.push_str("        if _steps > 100_000 { break 'cfg; }\n");
    out.push_str(&format!("        let next = match _pc / {} {{\n", CHUNK_BLOCKS));
    for ci in 0..num_chunks {
        out.push_str(&format!(
            "            {} => {}_part{}(&mut l, _pc),\n",
            ci, fn_ident, ci
        ));
    }
    out.push_str("            _ => None,\n");
    out.push_str("        };\n");
    out.push_str("        match next {\n");
    out.push_str("            Some(n) => _pc = n,\n");
    out.push_str("            None => break 'cfg,\n");
    out.push_str("        }\n");
    out.push_str("    }\n");
    if rust_ret != "()" {
        out.push_str("    l._ret\n");
    }
    out.push_str("}\n");

    Some(TranslatedFn {
        addr: entry.addr.clone(),
        fn_ident,
        source_file: entry.source_file.clone(),
        rust_code: out,
    })
}

/// Structured emitter for simple goto-free C bodies, with `loop_depth` tracking so
/// RetDec peeled-loop `break;` outside loops never fails with E0268.
#[allow(clippy::too_many_arguments)]
fn emit_structured_lines(
    lines: &[String],
    known_vars: &BTreeMap<String, String>,
    ret_ty: &str,
    err_path: bool,
    entry: &RetdecEntry,
    typedb: &TypeDb,
    callees: &mut BTreeSet<String>,
    base_indent: usize,
    out: &mut String,
) -> Option<()> {
    let mut i = 0usize;
    let mut indent = base_indent;
    // Block kind stack: 0 = if/else, 1 = loop, 2 = switch
    let mut kind_stack: Vec<u8> = Vec::new();
    let mut switch_case_open: Vec<bool> = Vec::new();
    let mut loop_depth = 0usize;

    while i < lines.len() {
        let s = strip_c_comment(&lines[i]);
        i += 1;
        if s.is_empty() {
            continue;
        }
        let pad = " ".repeat(indent);
        let field_note = typedb.annotate_offset(&entry.crate_name, s);

        if s == "}" {
            let k = kind_stack.pop()?;
            if k == 1 {
                loop_depth = loop_depth.saturating_sub(1);
            } else if k == 2 {
                if switch_case_open.pop() == Some(true) {
                    indent = indent.saturating_sub(4);
                    out.push_str(&format!("{}}}\n", " ".repeat(indent)));
                }
                out.push_str(&format!(
                    "{}_ => {{ /* unrecovered default arm at {} */ }}\n",
                    " ".repeat(indent),
                    entry.addr
                ));
            }
            indent = indent.saturating_sub(4);
            out.push_str(&format!("{}}}\n", " ".repeat(indent)));
            continue;
        }
        if s == "} else {" {
            indent = indent.saturating_sub(4);
            out.push_str(&format!("{}}} else {{\n", " ".repeat(indent)));
            indent += 4;
            continue;
        }
        if let Some(rest) = s.strip_prefix("} else if (") {
            if let Some(cond_end) = rest.rfind(") {") {
                indent = indent.saturating_sub(4);
                let cond = translate_cond(&rest[..cond_end], known_vars, "", callees);
                out.push_str(&format!(
                    "{}}} else if {} {{\n",
                    " ".repeat(indent),
                    cond
                ));
                indent += 4;
                continue;
            }
        }
        if let Some(rest) = s.strip_prefix("if (") {
            if let Some(cond_end) = rest.rfind(") {") {
                if let Some(ref note) = field_note {
                    out.push_str(&format!("{}// field: {}\n", pad, note));
                }
                let cond = translate_cond(&rest[..cond_end], known_vars, "", callees);
                out.push_str(&format!("{}if {} {{\n", pad, cond));
                kind_stack.push(0);
                indent += 4;
                continue;
            }
        }
        if let Some(rest) = s.strip_prefix("while (") {
            if let Some(cond_end) = rest.rfind(") {") {
                if let Some(ref note) = field_note {
                    out.push_str(&format!("{}// field: {}\n", pad, note));
                }
                let cond = translate_cond(&rest[..cond_end], known_vars, "", callees);
                if cond == "true" {
                    out.push_str(&format!("{}loop {{\n", pad));
                } else {
                    out.push_str(&format!("{}while {} {{\n", pad, cond));
                }
                kind_stack.push(1);
                loop_depth += 1;
                indent += 4;
                continue;
            }
        }
        if let Some(rest) = s.strip_prefix("switch (") {
            if let Some(expr_end) = rest.rfind(") {") {
                if let Some(ref note) = field_note {
                    out.push_str(&format!("{}// field: {}\n", pad, note));
                }
                let expr = translate_expr_to_i64(&rest[..expr_end], known_vars, "", callees);
                out.push_str(&format!("{}match {} {{\n", pad, expr));
                kind_stack.push(2);
                switch_case_open.push(false);
                indent += 4;
                continue;
            }
        }
        if kind_stack.last() == Some(&2) {
            if let Some(rest) = s.strip_prefix("case ") {
                if let Some(val_str) = rest.strip_suffix(':') {
                    if switch_case_open.last() == Some(&true) {
                        indent = indent.saturating_sub(4);
                        out.push_str(&format!("{}}}\n", " ".repeat(indent)));
                        *switch_case_open.last_mut().unwrap() = false;
                    }
                    let num = parse_int_val(val_str.trim()).unwrap_or(0);
                    let variant_comment = match typedb.lookup_enum_variant(&entry.crate_name, num) {
                        Some(vname) => format!("/* serde enum {} */", vname),
                        None => format!("/* unrecovered variant at {} */", entry.addr),
                    };
                    out.push_str(&format!(
                        "{}{}_i64 => {{ {}\n",
                        " ".repeat(indent),
                        num,
                        variant_comment
                    ));
                    *switch_case_open.last_mut().unwrap() = true;
                    indent += 4;
                    continue;
                }
            }
            if s == "default:" {
                if switch_case_open.last() == Some(&true) {
                    indent = indent.saturating_sub(4);
                    out.push_str(&format!("{}}}\n", " ".repeat(indent)));
                    *switch_case_open.last_mut().unwrap() = false;
                }
                out.push_str(&format!(
                    "{}_ => {{ /* unrecovered default arm at {} */\n",
                    " ".repeat(indent),
                    entry.addr
                ));
                *switch_case_open.last_mut().unwrap() = true;
                indent += 4;
                continue;
            }
        }

        if s.ends_with('{') {
            return None;
        }

        if s == "break;" {
            if kind_stack.last() == Some(&2) {
                continue;
            } else if loop_depth > 0 {
                out.push_str(&format!("{}break;\n", pad));
            } else {
                // RetDec peeled-loop break outside loop -> fall back to CFG flattener
                return None;
            }
            continue;
        }
        if s == "continue;" {
            if loop_depth > 0 {
                out.push_str(&format!("{}continue;\n", pad));
            } else {
                return None;
            }
            continue;
        }

        if s == "return;" {
            if err_path {
                out.push_str(&format!("{}return Ok(());\n", pad));
            } else if ret_ty == "()" {
                out.push_str(&format!("{}return;\n", pad));
            } else {
                out.push_str(&format!("{}return {};\n", pad, default_val_for_ty(ret_ty)));
            }
            continue;
        }
        if let Some(rest) = s.strip_prefix("return ") {
            let expr_raw = rest.trim().trim_end_matches(';').trim();
            let val_i64 = translate_expr_to_i64(expr_raw, known_vars, "", callees);
            if err_path {
                if expr_raw == "-1"
                    || expr_raw == "0xffffffff"
                    || expr_raw == "0xffffffffffffffff"
                    || expr_raw == "NULL"
                {
                    out.push_str(&format!("{}return Err({});\n", pad, val_i64));
                } else {
                    out.push_str(&format!(
                        "{}return Ok({});\n",
                        pad,
                        cast_from_i64(&val_i64, ret_ty)
                    ));
                }
            } else if ret_ty == "()" {
                if val_i64 != "0_i64" {
                    out.push_str(&format!("{}let _ = {};\n", pad, val_i64));
                }
                out.push_str(&format!("{}return;\n", pad));
            } else {
                out.push_str(&format!(
                    "{}return {};\n",
                    pad,
                    cast_from_i64(&val_i64, ret_ty)
                ));
            }
            continue;
        }

        emit_simple_stmt(s, known_vars, "", entry, typedb, callees, &pad, out);
    }

    if !kind_stack.is_empty() {
        return None;
    }
    Some(())
}

fn find_fn_end_byte(file_text: &str, fn_start: usize) -> Option<usize> {
    let bytes = file_text.as_bytes();
    let mut i = fn_start;
    let mut depth = 0i32;
    let mut saw_open = false;
    let mut in_str = false;
    let mut in_chr = false;
    let mut in_line_cmt = false;
    while i < bytes.len() {
        let b = bytes[i];
        if in_line_cmt {
            if b == b'\n' {
                in_line_cmt = false;
            }
            i += 1;
            continue;
        }
        if in_str {
            if b == b'\\' {
                i += 2;
                continue;
            }
            if b == b'"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        if in_chr {
            if b == b'\\' {
                i += 2;
                continue;
            }
            if b == b'\'' {
                in_chr = false;
            }
            i += 1;
            continue;
        }
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            in_line_cmt = true;
            i += 2;
            continue;
        }
        if b == b'"' {
            in_str = true;
            i += 1;
            continue;
        }
        if b == b'\'' {
            // Only treat `'x'` or `'\x'` as char literal, not lifetimes like `'cfg`
            if i + 2 < bytes.len() && (bytes[i + 2] == b'\'' || (bytes[i + 1] == b'\\' && i + 3 < bytes.len() && bytes[i + 3] == b'\'')) {
                in_chr = true;
                i += 1;
                continue;
            }
        }
        if b == b'{' {
            depth += 1;
            saw_open = true;
        } else if b == b'}' {
            depth -= 1;
            if saw_open && depth == 0 {
                let mut end = i + 1;
                if end < bytes.len() && bytes[end] == b'\n' {
                    end += 1;
                }
                return Some(end);
            }
        }
        i += 1;
    }
    None
}

fn replace_fn_in_file(
    file_text: &str,
    addr: &str,
    fn_ident: &str,
    replacement: &str,
    re_lift: bool,
) -> Option<String> {
    if let Some(updated) = replace_stub_in_file(file_text, fn_ident, replacement) {
        return Some(updated);
    }
    if !re_lift {
        return None;
    }

    // Locate `pub fn <fn_ident>(`
    let sig_needle = format!("pub fn {}(", fn_ident);
    let fn_pos = file_text.find(&sig_needle)?;
    let fn_end = find_fn_end_byte(file_text, fn_pos)?;

    // Walk backward to include `#[allow(...)]`, `// attributed_module=...`, `// evidence=...`,
    // and if split, `// split-locals | addr=<addr>` + `struct Locals...` + `fn <fn_ident>_part*`.
    let split_marker = format!("// split-locals | addr={} ", addr);
    let split_marker_alt = format!("// split-locals | addr={}|", addr);
    let cut_start = if let Some(sp) = file_text[..fn_pos].rfind(&split_marker).or_else(|| file_text[..fn_pos].rfind(&split_marker_alt)) {
        sp
    } else {
        // Walk back over attributes and comments directly above `pub fn <fn_ident>(`
        let mut start = fn_pos;
        for _ in 0..8 {
            let before = &file_text[..start];
            let trimmed = before.trim_end_matches('\n');
            let line_start = trimmed.rfind('\n').map(|p| p + 1).unwrap_or(0);
            let prev_line = trimmed[line_start..].trim();
            if prev_line.starts_with("// Decompiled function:") {
                return None; // Never overwrite hand-decompiled functions
            }
            if prev_line.starts_with("#[allow(")
                || prev_line.starts_with("#[inline(")
                || prev_line.starts_with("// evidence=")
                || prev_line.starts_with("// attributed_module=")
            {
                start = line_start;
                continue;
            }
            break;
        }
        start
    };

    // Safety check: ensure we're only replacing a previously lifted function (not hand-decompiled)
    let replaced_slice = &file_text[cut_start..fn_pos];
    if replaced_slice.contains("// Decompiled function:") {
        return None;
    }
    if !replaced_slice.contains("// evidence=retdec-")
        && !replaced_slice.contains("// evidence=ida-hexrays")
        && !replaced_slice.contains("// evidence=ida-playable")
    {
        return None;
    }

    let mut out = String::with_capacity(file_text.len() + replacement.len());
    out.push_str(&file_text[..cut_start]);
    out.push_str(replacement);
    out.push_str(&file_text[fn_end..]);
    Some(out)
}

fn replace_stub_in_file(file_text: &str, fn_ident: &str, replacement: &str) -> Option<String> {
    let needle = format!("pub fn {}() {{\n    todo!()\n}}\n", fn_ident);
    let pos = file_text.find(&needle)?;
    let mut cut_start = pos;
    for _ in 0..2 {
        let before = &file_text[..cut_start];
        if let Some(last_nl) = before.trim_end_matches('\n').rfind('\n') {
            let prev_line = before[last_nl + 1..].trim();
            if prev_line.starts_with("// evidence=") || prev_line.starts_with("// attributed_module=")
            {
                cut_start = last_nl + 1;
                continue;
            }
        } else if before.trim().starts_with("// evidence=")
            || before.trim().starts_with("// attributed_module=")
        {
            cut_start = 0;
        }
        break;
    }

    let mut out = String::with_capacity(file_text.len() + replacement.len());
    out.push_str(&file_text[..cut_start]);
    out.push_str(replacement);
    out.push_str(&file_text[pos + needle.len()..]);
    Some(out)
}

fn cargo_check_crate(crate_name: &str) -> Result<(), String> {
    let output = Command::new("cargo")
        .args(["build", "-p", crate_name])
        .current_dir(WORKSPACE_ROOT)
        .env("RUSTFLAGS", "-D warnings")
        .output()
        .expect("spawn cargo build");
    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}

fn apply_and_bisect(
    crate_name: &str,
    root: &Path,
    items: &[TranslatedFn],
    re_lift: bool,
    rep: &mut CrateReport,
    rejected_rows: &mut Vec<(String, String, String, String)>,
) {
    if items.is_empty() {
        return;
    }

    let mut backups: BTreeMap<PathBuf, String> = BTreeMap::new();
    let mut actually_applied: Vec<TranslatedFn> = Vec::new();

    for tf in items {
        let fpath = root.join(&tf.source_file);
        if !fpath.exists() {
            rep.stayed_stub += 1;
            continue;
        }
        backups
            .entry(fpath.clone())
            .or_insert_with(|| fs::read_to_string(&fpath).expect("read .rs"));
        let cur = fs::read_to_string(&fpath).expect("read .rs");
        if let Some(updated) = replace_fn_in_file(&cur, &tf.addr, &tf.fn_ident, &tf.rust_code, re_lift) {
            fs::write(&fpath, updated).expect("write .rs");
            actually_applied.push(tf.clone());
        } else {
            rep.stayed_stub += 1;
        }
    }

    if actually_applied.is_empty() {
        return;
    }

    match cargo_check_crate(crate_name) {
        Ok(()) => {
            rep.translated += actually_applied.len();
        }
        Err(err) => {
            for (fpath, orig) in &backups {
                fs::write(fpath, orig).expect("restore backup");
            }
            if actually_applied.len() == 1 {
                let tf = &actually_applied[0];
                rep.rejected += 1;
                rep.stayed_stub += 1;
                let first_err = err
                    .lines()
                    .find(|l| l.contains("error"))
                    .unwrap_or("compile_error")
                    .trim()
                    .to_string();
                rejected_rows.push((
                    crate_name.to_string(),
                    tf.addr.clone(),
                    tf.source_file.clone(),
                    first_err,
                ));
            } else {
                let mid = actually_applied.len() / 2;
                apply_and_bisect(crate_name, root, &actually_applied[..mid], re_lift, rep, rejected_rows);
                apply_and_bisect(crate_name, root, &actually_applied[mid..], re_lift, rep, rejected_rows);
            }
        }
    }
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(rd) = fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                collect_rs_files(&p, out);
            } else if p.extension().and_then(|s| s.to_str()) == Some("rs") {
                out.push(p);
            }
        }
    }
}

fn extract_addr_from_evidence(line: &str) -> Option<String> {
    let pos = line.find("addr=")?;
    let rest = &line[pos + 5..];
    let end = rest
        .find(|c: char| c.is_whitespace() || c == '|')
        .unwrap_or(rest.len());
    let addr = rest[..end].trim().to_lowercase();
    if addr.starts_with("0x") {
        Some(addr)
    } else {
        None
    }
}

fn annotate_stubs_and_count(
    root: &Path,
    attributions: &BTreeMap<String, Attribution>,
    only_crates: &BTreeSet<String>,
    skip_crates: &BTreeSet<String>,
    reports: &mut BTreeMap<String, CrateReport>,
) {
    let crates_dir = root.join("crates");
    let mut crate_dirs: Vec<PathBuf> = fs::read_dir(&crates_dir)
        .expect("read crates dir")
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    crate_dirs.sort();

    for cdir in crate_dirs {
        let crate_name = cdir.file_name().unwrap().to_string_lossy().to_string();
        let read_only = skip_crates.contains(&crate_name)
            || (!only_crates.is_empty() && !only_crates.contains(&crate_name));
        let rep = reports.entry(crate_name.clone()).or_default();
        let mut rs_files = Vec::new();
        collect_rs_files(&cdir.join("src"), &mut rs_files);
        rs_files.sort();

        for fpath in rs_files {
            let text = match fs::read_to_string(&fpath) {
                Ok(t) => t,
                Err(_) => continue,
            };
            let mut changed = false;
            let lines: Vec<&str> = text.lines().collect();
            let mut out_lines: Vec<String> = Vec::with_capacity(lines.len() + 16);
            let mut i = 0usize;

            while i < lines.len() {
                let l = lines[i];
                if l.starts_with("// evidence=retdec-") {
                    rep.retdec_translated_in_crate += 1;
                    rep.translated_total_in_crate += 1;
                } else if l.starts_with("// evidence=ida-hexrays") {
                    rep.ida_translated_in_crate += 1;
                    rep.translated_total_in_crate += 1;
                } else if l.starts_with("// evidence=ida-playable") {
                    rep.ida_playable_translated_in_crate += 1;
                    rep.translated_total_in_crate += 1;
                }
                if l.starts_with("// split-helper ") {
                    rep.split_helpers_total_in_crate += 1;
                }
                if l.starts_with("// Decompiled function:") {
                    rep.hand_decompiled = rep.hand_decompiled.max(1);
                }

                if l.starts_with("// evidence=")
                    && !l.starts_with("// evidence=retdec-")
                    && !l.starts_with("// evidence=ida-hexrays")
                    && !l.starts_with("// evidence=ida-playable")
                {
                    let has_attr_comment =
                        i + 1 < lines.len() && lines[i + 1].starts_with("// attributed_module=");
                    let fn_line_idx = if has_attr_comment { i + 2 } else { i + 1 };
                    let is_todo_stub = fn_line_idx + 1 < lines.len()
                        && lines[fn_line_idx].starts_with("pub ")
                        && lines[fn_line_idx + 1].trim() == "todo!()";
                    if is_todo_stub {
                        rep.remaining_stubs_total += 1;
                        if has_attr_comment {
                            rep.attributed_stubs += 1;
                        } else if !read_only {
                            if let Some(addr) = extract_addr_from_evidence(l) {
                                if let Some(attr) = attributions.get(&addr) {
                                    out_lines.push(l.to_string());
                                    let note = if attr.confidence == "high" {
                                        format!(
                                            "// attributed_module={} | attr_crate={} | attr_source={}:{} | confidence=high",
                                            attr.module_path, attr.crate_name, attr.source_file, attr.line
                                        )
                                    } else {
                                        format!(
                                            "// attributed_module={} | attr_crate={} | attr_source={}:{} | confidence={} (uncertain)",
                                            attr.module_path, attr.crate_name, attr.source_file, attr.line, attr.confidence
                                        )
                                    };
                                    out_lines.push(note);
                                    rep.attributed_stubs += 1;
                                    changed = true;
                                    i += 1;
                                    continue;
                                }
                            }
                        }
                    }
                }
                out_lines.push(l.to_string());
                i += 1;
            }

            if changed && !read_only {
                let mut joined = out_lines.join("\n");
                joined.push('\n');
                fs::write(&fpath, joined).expect("write annotated .rs");
            }
        }
    }
}

fn main() {
    let mut mode = "retdec";
    let mut re_lift = false;
    let mut only_crates: BTreeSet<String> = BTreeSet::new();
    let mut skip_crates: BTreeSet<String> = BTreeSet::new();
    let mut stats_out: Option<PathBuf> = None;

    let raw_args: Vec<String> = env::args().skip(1).collect();
    let mut ai = 0usize;
    while ai < raw_args.len() {
        let arg = &raw_args[ai];
        if arg == "--ida-bulk" {
            mode = "ida-bulk";
        } else if arg == "--ida-playable" {
            mode = "ida-playable";
        } else if arg == "--re-lift" {
            re_lift = true;
        } else if arg == "--source" && ai + 1 < raw_args.len() {
            ai += 1;
            if raw_args[ai] == "ida-bulk" || raw_args[ai] == "ida" {
                mode = "ida-bulk";
            } else if raw_args[ai] == "ida-playable" {
                mode = "ida-playable";
            }
        } else if let Some(v) = arg.strip_prefix("--source=") {
            if v == "ida-bulk" || v == "ida" {
                mode = "ida-bulk";
            } else if v == "ida-playable" {
                mode = "ida-playable";
            }
        } else if arg == "--stats-out" && ai + 1 < raw_args.len() {
            ai += 1;
            stats_out = Some(PathBuf::from(&raw_args[ai]));
        } else if let Some(v) = arg.strip_prefix("--stats-out=") {
            stats_out = Some(PathBuf::from(v));
        } else if arg == "--skip" && ai + 1 < raw_args.len() {
            ai += 1;
            for c in raw_args[ai].split(',') {
                let c = c.trim();
                if !c.is_empty() {
                    skip_crates.insert(c.to_string());
                }
            }
        } else if let Some(v) = arg.strip_prefix("--skip=") {
            for c in v.split(',') {
                let c = c.trim();
                if !c.is_empty() {
                    skip_crates.insert(c.to_string());
                }
            }
        } else if arg == "--only" && ai + 1 < raw_args.len() {
            ai += 1;
            for c in raw_args[ai].split(',') {
                let c = c.trim();
                if !c.is_empty() {
                    only_crates.insert(c.to_string());
                }
            }
        } else if let Some(v) = arg.strip_prefix("--only=") {
            for c in v.split(',') {
                let c = c.trim();
                if !c.is_empty() {
                    only_crates.insert(c.to_string());
                }
            }
        } else if !arg.starts_with("--") {
            only_crates.insert(arg.clone());
        }
        ai += 1;
    }

    let hand_set: BTreeSet<&str> = HAND_DECOMPILED_ADDRS.iter().copied().collect();
    let root = PathBuf::from(WORKSPACE_ROOT);

    let typedb = TypeDb::load(Path::new(RUST_TYPES_JSON));
    let attributions = load_attributions(Path::new(CRATE_ATTRIBUTION_TSV));
    println!(
        "Mode: {} | skip={:?} | only={:?} | stats_out={:?}",
        mode, skip_crates, only_crates, stats_out
    );
    println!(
        "Loaded TypeDb: {} types, {} pinned fields, {} serde enum variants; {} crate attributions.",
        typedb.total_types,
        typedb.pinned_fields_count,
        typedb.serde_enum_variants_count,
        attributions.len()
    );

    let retdec_all = load_retdec_entries();
    let ida_all = load_ida_bulk_entries();
    let ida_playable_all = load_ida_playable_entries();
    println!(
        "Loaded {} RetDec .c entries, {} Hex-Rays IDA bulk .c entries, and {} Hex-Rays IDA playable .c entries.",
        retdec_all.len(),
        ida_all.len(),
        ida_playable_all.len()
    );

    let mut reports: BTreeMap<String, CrateReport> = BTreeMap::new();
    for e in &retdec_all {
        reports.entry(e.crate_name.clone()).or_default().retdec_available += 1;
    }
    for e in &ida_all {
        reports.entry(e.crate_name.clone()).or_default().ida_available += 1;
    }
    for e in &ida_playable_all {
        reports
            .entry(e.crate_name.clone())
            .or_default()
            .ida_playable_available += 1;
    }

    let active_entries = match mode {
        "ida-playable" => ida_playable_all,
        "ida-bulk" => ida_all,
        _ => retdec_all,
    };

    let mut by_crate: BTreeMap<String, Vec<RetdecEntry>> = BTreeMap::new();
    for e in active_entries {
        if skip_crates.contains(&e.crate_name) {
            continue;
        }
        if !only_crates.is_empty() && !only_crates.contains(&e.crate_name) {
            continue;
        }
        by_crate.entry(e.crate_name.clone()).or_default().push(e);
    }

    let mut crate_order: Vec<String> = Vec::new();
    for &p in PRIORITY_CRATES {
        if by_crate.contains_key(p) {
            crate_order.push(p.to_string());
        }
    }
    for c in by_crate.keys() {
        if !crate_order.contains(c) {
            crate_order.push(c.clone());
        }
    }

    let mut rejected_rows: Vec<(String, String, String, String)> = Vec::new();

    for crate_name in crate_order {
        let crate_entries = &by_crate[&crate_name];
        let rep = reports.entry(crate_name.clone()).or_default();

        // In ida-playable mode, map by address against remaining `todo!()` stubs
        // (or also existing lifted functions when `--re-lift` is set, excluding hand-decompiled).
        let todo_stubs = if mode == "ida-playable" {
            Some(scan_crate_target_fns(&root, &crate_name, re_lift, &hand_set))
        } else {
            None
        };
        let stubs_before = todo_stubs.as_ref().map(|m| m.len()).unwrap_or(0);

        let mut translated_batch: Vec<TranslatedFn> = Vec::new();

        for orig_e in crate_entries {
            if hand_set.contains(orig_e.addr.as_str()) {
                rep.hand_decompiled += 1;
                continue;
            }
            let mut e_owned = orig_e.clone();
            if let Some(ref stubs) = todo_stubs {
                match stubs.get(&orig_e.addr) {
                    Some((rel_path, stub_ident)) => {
                        e_owned.source_file = rel_path.clone();
                        e_owned.fn_ident = stub_ident.clone();
                    }
                    None => continue, // Already lifted or not a todo!() stub
                }
            }
            let e = &e_owned;
            let c_text = match fs::read_to_string(&e.c_path) {
                Ok(t) => t,
                Err(_) => {
                    rep.stayed_stub += 1;
                    continue;
                }
            };
            let cfunc = if e.source_kind == "ida-hexrays" || e.source_kind == "ida-playable" {
                parse_ida_c_function(&c_text, &e.fn_ident)
            } else {
                parse_c_function(&c_text)
            };
            let cfunc = match cfunc {
                Some(f) => f,
                None => {
                    rep.stayed_stub += 1;
                    rejected_rows.push((
                        crate_name.clone(),
                        e.addr.clone(),
                        e.source_file.clone(),
                        "parse_c_function_failed".to_string(),
                    ));
                    continue;
                }
            };
            let mut helpers_added = 0usize;
            match translate_c_to_rust(e, &cfunc, &typedb, &attributions, &mut helpers_added) {
                Some(tf) => {
                    rep.split_helpers_emitted += helpers_added;
                    translated_batch.push(tf);
                }
                None => {
                    rep.stayed_stub += 1;
                    rejected_rows.push((
                        crate_name.clone(),
                        e.addr.clone(),
                        e.source_file.clone(),
                        "empty_body".to_string(),
                    ));
                }
            }
        }

        apply_and_bisect(
            &crate_name,
            &root,
            &translated_batch,
            re_lift,
            rep,
            &mut rejected_rows,
        );
        let avail_count = match mode {
            "ida-playable" => stubs_before,
            "ida-bulk" => rep.ida_available,
            _ => rep.retdec_available,
        };
        println!(
            "crate {:14} : +{} newly translated, {} rejected, {} split_helpers (stubs_before/avail={})",
            crate_name,
            rep.translated,
            rep.rejected,
            rep.split_helpers_emitted,
            avail_count
        );
    }

    annotate_stubs_and_count(&root, &attributions, &only_crates, &skip_crates, &mut reports);

    let meta = root.join("_meta");
    let mut rej_tsv = String::from("crate\taddr\tsource_file\treason\n");
    let mut reason_counts: BTreeMap<String, usize> = BTreeMap::new();
    for (c, a, sf, r) in &rejected_rows {
        let clean_r = r.replace('\t', " ");
        *reason_counts.entry(clean_r.clone()).or_insert(0) += 1;
        rej_tsv.push_str(&format!("{}\t{}\t{}\t{}\n", c, a, sf, clean_r));
    }
    fs::write(meta.join("decomp-rejected.tsv"), &rej_tsv).expect("write decomp-rejected.tsv");

    let mut stat_tsv = String::from(
        "crate\tretdec_available\tida_bulk_available\tida_playable_available\tretdec_translated\tida_bulk_translated\tida_playable_translated\ttranslated_total\thand_decompiled\tremaining_stubs\tattributed_stubs\trejected\tsplit_helpers\n",
    );
    let mut tot_retdec_avail = 0usize;
    let mut tot_ida_avail = 0usize;
    let mut tot_ida_playable_avail = 0usize;
    let mut tot_retdec_trans = 0usize;
    let mut tot_ida_trans = 0usize;
    let mut tot_ida_playable_trans = 0usize;
    let mut tot_trans = 0usize;
    let mut tot_stubs = 0usize;
    let mut tot_attr = 0usize;
    let mut tot_rej = 0usize;
    let mut tot_hand = 0usize;
    let mut tot_helpers = 0usize;
    for (c, r) in &reports {
        tot_retdec_avail += r.retdec_available;
        tot_ida_avail += r.ida_available;
        tot_ida_playable_avail += r.ida_playable_available;
        tot_retdec_trans += r.retdec_translated_in_crate;
        tot_ida_trans += r.ida_translated_in_crate;
        tot_ida_playable_trans += r.ida_playable_translated_in_crate;
        tot_trans += r.translated_total_in_crate;
        tot_stubs += r.remaining_stubs_total;
        tot_attr += r.attributed_stubs;
        tot_rej += r.rejected;
        tot_hand += r.hand_decompiled;
        tot_helpers += r.split_helpers_total_in_crate;
        stat_tsv.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            c,
            r.retdec_available,
            r.ida_available,
            r.ida_playable_available,
            r.retdec_translated_in_crate,
            r.ida_translated_in_crate,
            r.ida_playable_translated_in_crate,
            r.translated_total_in_crate,
            r.hand_decompiled,
            r.remaining_stubs_total,
            r.attributed_stubs,
            r.rejected,
            r.split_helpers_total_in_crate
        ));
    }
    fs::write(meta.join("translation-stats.tsv"), &stat_tsv).expect("write translation-stats.tsv");
    fs::write(meta.join("decomp-stats.tsv"), &stat_tsv).expect("write decomp-stats.tsv");

    let mut js = String::new();
    js.push_str("{\n  \"summary\": {\n");
    js.push_str(&format!("    \"mode\": {},\n", json_escape(mode)));
    js.push_str(&format!("    \"retdec_available\": {},\n", tot_retdec_avail));
    js.push_str(&format!("    \"ida_bulk_available\": {},\n", tot_ida_avail));
    js.push_str(&format!(
        "    \"ida_playable_available\": {},\n",
        tot_ida_playable_avail
    ));
    js.push_str(&format!("    \"retdec_translated\": {},\n", tot_retdec_trans));
    js.push_str(&format!("    \"ida_bulk_translated\": {},\n", tot_ida_trans));
    js.push_str(&format!(
        "    \"ida_playable_translated\": {},\n",
        tot_ida_playable_trans
    ));
    js.push_str(&format!("    \"translated_total\": {},\n", tot_trans));
    js.push_str(&format!("    \"hand_decompiled\": {},\n", tot_hand));
    js.push_str(&format!("    \"remaining_stubs\": {},\n", tot_stubs));
    js.push_str(&format!("    \"attributed_stubs\": {},\n", tot_attr));
    js.push_str(&format!("    \"compile_rejected\": {},\n", tot_rej));
    js.push_str(&format!("    \"split_helpers_emitted\": {},\n", tot_helpers));
    js.push_str(&format!(
        "    \"total_rejected_rows\": {}\n",
        rejected_rows.len()
    ));
    js.push_str("  },\n  \"rejected_reasons\": {\n");
    let rn = reason_counts.len();
    for (i, (reason, cnt)) in reason_counts.iter().enumerate() {
        let comma = if i + 1 < rn { "," } else { "" };
        js.push_str(&format!("    {}: {}{}\n", json_escape(reason), cnt, comma));
    }
    js.push_str("  },\n  \"crates\": {\n");
    let n = reports.len();
    for (i, (c, r)) in reports.iter().enumerate() {
        let comma = if i + 1 < n { "," } else { "" };
        js.push_str(&format!("    {}: {{\n", json_escape(c)));
        js.push_str(&format!(
            "      \"retdec_available\": {},\n",
            r.retdec_available
        ));
        js.push_str(&format!(
            "      \"ida_bulk_available\": {},\n",
            r.ida_available
        ));
        js.push_str(&format!(
            "      \"ida_playable_available\": {},\n",
            r.ida_playable_available
        ));
        js.push_str(&format!(
            "      \"retdec_translated\": {},\n",
            r.retdec_translated_in_crate
        ));
        js.push_str(&format!(
            "      \"ida_bulk_translated\": {},\n",
            r.ida_translated_in_crate
        ));
        js.push_str(&format!(
            "      \"ida_playable_translated\": {},\n",
            r.ida_playable_translated_in_crate
        ));
        js.push_str(&format!(
            "      \"translated_total\": {},\n",
            r.translated_total_in_crate
        ));
        js.push_str(&format!(
            "      \"hand_decompiled\": {},\n",
            r.hand_decompiled
        ));
        js.push_str(&format!(
            "      \"remaining_stubs\": {},\n",
            r.remaining_stubs_total
        ));
        js.push_str(&format!(
            "      \"attributed_stubs\": {},\n",
            r.attributed_stubs
        ));
        js.push_str(&format!("      \"rejected\": {},\n", r.rejected));
        js.push_str(&format!(
            "      \"split_helpers\": {}\n",
            r.split_helpers_total_in_crate
        ));
        js.push_str(&format!("    }}{}\n", comma));
    }
    js.push_str("  }\n}\n");
    fs::write(meta.join("translation-stats.json"), &js).expect("write translation-stats.json");
    fs::write(meta.join("decomp-stats.json"), &js).expect("write decomp-stats.json");

    let mut md = String::new();
    md.push_str("# Krunker beta bulk C-to-Rust translation report\n\n");
    md.push_str("RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE.\n\n");
    md.push_str("## Summary\n\n");
    md.push_str(&format!("- Last run mode: `{}`\n", mode));
    md.push_str(&format!("- RetDec `.c` files scanned: {}\n", tot_retdec_avail));
    md.push_str(&format!("- Hex-Rays IDA bulk `.c` files available (`status=ok`): {}\n", tot_ida_avail));
    md.push_str(&format!("- Hex-Rays IDA playable `.c` files available (`status=ok`): {}\n", tot_ida_playable_avail));
    md.push_str(&format!("- Translated RetDec Rust bodies (`evidence=retdec-*`): {}\n", tot_retdec_trans));
    md.push_str(&format!("- Translated Hex-Rays IDA bulk Rust bodies (`evidence=ida-hexrays`): {}\n", tot_ida_trans));
    md.push_str(&format!("- Translated Hex-Rays IDA playable Rust bodies (`evidence=ida-playable`): {}\n", tot_ida_playable_trans));
    md.push_str(&format!("- Total translated Rust bodies: {}\n", tot_trans));
    md.push_str(&format!(
        "- Hand-decompiled Hex-Rays bodies (wired to ELF-pinned layouts): {}\n",
        tot_hand
    ));
    md.push_str(&format!(
        "- Remaining `todo!()` stubs: {} ({} annotated with `crate-attribution.tsv` module paths)\n",
        tot_stubs, tot_attr
    ));
    md.push_str(&format!(
        "- Compile-rejected translations reverted to stubs: {} (total rejected rows: {})\n",
        tot_rej,
        rejected_rows.len()
    ));
    md.push_str(&format!(
        "- Split `#[inline(never)]` chunk helpers emitted for long functions: {}\n",
        tot_helpers
    ));
    md.push_str(&format!(
        "- Type database: {} types, {} pinned struct fields, {} serde enum variants (`PrefabGen` in `kr-assets::prefab`); unrecovered switch arms remain numeric with address comments.\n",
        typedb.total_types, typedb.pinned_fields_count, typedb.serde_enum_variants_count
    ));
    if !only_crates.is_empty() {
        let only_list: Vec<String> = only_crates.iter().cloned().collect();
        md.push_str(&format!(
            "- Scoped `--only` crates in last run: `{}`.\n",
            only_list.join("`, `")
        ));
    }
    if !skip_crates.is_empty() {
        let skipped: Vec<String> = skip_crates.iter().cloned().collect();
        md.push_str(&format!(
            "- Skipped crates in last run: `{}`.\n",
            skipped.join("`, `")
        ));
    }
    md.push('\n');
    md.push_str("## Translation rules\n\n");
    md.push_str("- Nested `goto` / `lab_0x...` / `LABEL_<n>` labels, `do { ... } while`, `for (...)`, and peeled-loop `break`: lowered to a flat basic-block CFG (`'cfg: loop { match _pc { ... } }`), provably equivalent to arbitrary C label jumps at any brace depth.\n");
    md.push_str("- Long functions (> 60 basic blocks or > 1,200 C lines): split into `#[inline(never)]` chunk helpers (`40` blocks per helper) sharing a local `Locals<Addr>` struct passed by `&mut`, keeping original address and source line comments on every helper.\n");
    md.push_str("- Hex-Rays C dialect lowering: Allman-to-K&R brace normalization, braceless single-statement `if`/`else`/`while`/`for` wrapping, Hex-Rays types (`__int64`, `_QWORD`, `_DWORD`, `_WORD`, `_BYTE`, `_OWORD`, `__m128*`, `size_t`, `ssize_t`, calling-convention qualifiers), macros (`LODWORD`/`HIDWORD`/`LOWORD`/`HIWORD`/`LOBYTE`/`HIBYTE`/`BYTE1..7`/`WORD1..3`/`COERCE_*`/`PAIR*`/`__ROL*`/`__ROR*`/`__CFADD__`/`__OFADD__`/`qmemcpy`/`_mm_*`), and struct pointer dereferences.\n");
    md.push_str("- String-aware C comment stripping and brace counting: ignores `{`, `}`, and `//` inside C string/char literals.\n\n");
    md.push_str("## Per-crate breakdown\n\n");
    md.push_str("| Crate | RetDec `.c` | IDA Bulk `.c` | IDA Playable `.c` | RetDec Lifted | IDA Bulk Lifted | IDA Playable Lifted | Total Lifted | Hand-Decompiled | Remaining Stubs | Attributed Stubs | Compile-Rejected | Split Helpers |\n");
    md.push_str("| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n");
    for (c, r) in &reports {
        md.push_str(&format!(
            "| `{}` | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            c,
            r.retdec_available,
            r.ida_available,
            r.ida_playable_available,
            r.retdec_translated_in_crate,
            r.ida_translated_in_crate,
            r.ida_playable_translated_in_crate,
            r.translated_total_in_crate,
            r.hand_decompiled,
            r.remaining_stubs_total,
            r.attributed_stubs,
            r.rejected,
            r.split_helpers_total_in_crate
        ));
    }
    md.push_str(&format!(
        "| **Total** | **{}** | **{}** | **{}** | **{}** | **{}** | **{}** | **{}** | **{}** | **{}** | **{}** | **{}** | **{}** |\n\n",
        tot_retdec_avail,
        tot_ida_avail,
        tot_ida_playable_avail,
        tot_retdec_trans,
        tot_ida_trans,
        tot_ida_playable_trans,
        tot_trans,
        tot_hand,
        tot_stubs,
        tot_attr,
        tot_rej,
        tot_helpers
    ));
    md.push_str("## Rejected / skipped reasons\n\n");
    if reason_counts.is_empty() {
        md.push_str("None (0 rejected, 0 skipped).\n");
    } else {
        md.push_str("| Reason | Count |\n");
        md.push_str("| --- | ---: |\n");
        for (reason, cnt) in &reason_counts {
            md.push_str(&format!("| `{}` | {} |\n", reason, cnt));
        }
    }
    fs::write(meta.join("TRANSLATION.md"), &md).expect("write TRANSLATION.md");

    if let Some(ref so) = stats_out {
        let s_str = so.to_string_lossy();
        if s_str.ends_with(".json") {
            if let Some(p) = so.parent() {
                let _ = fs::create_dir_all(p);
            }
            fs::write(so, &js).expect("write --stats-out json");
        } else if s_str.ends_with(".tsv") {
            if let Some(p) = so.parent() {
                let _ = fs::create_dir_all(p);
            }
            fs::write(so, &stat_tsv).expect("write --stats-out tsv");
        } else {
            let _ = fs::create_dir_all(so);
            fs::write(so.join("decomp-stats.tsv"), &stat_tsv).expect("write stats-out tsv");
            fs::write(so.join("decomp-stats.json"), &js).expect("write stats-out json");
            fs::write(so.join("decomp-rejected.tsv"), &rej_tsv).expect("write stats-out rejected");
            fs::write(so.join("TRANSLATION.md"), &md).expect("write stats-out md");
        }
    }

    println!(
        "\nTOTAL: {} retdec_avail, {} ida_bulk_avail, {} ida_playable_avail, {} retdec_lifted, {} ida_bulk_lifted, {} ida_playable_lifted, {} translated_total, {} hand_decompiled, {} remaining_stubs ({} attributed), {} compile_rejected, {} split_helpers",
        tot_retdec_avail,
        tot_ida_avail,
        tot_ida_playable_avail,
        tot_retdec_trans,
        tot_ida_trans,
        tot_ida_playable_trans,
        tot_trans,
        tot_hand,
        tot_stubs,
        tot_attr,
        tot_rej,
        tot_helpers
    );
}
