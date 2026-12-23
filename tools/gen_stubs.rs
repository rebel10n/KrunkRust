// Pure Rust stub generator for krunker-rs.
// Reads `_meta/FUNCTION-MANIFEST.json` and `_meta/wasm-rust-names.json`,
// emits typed Rust stubs into the exact recovered crate/source files,
// populates crate `lib.rs` WASM API surfaces, preserves `pub mod` declarations
// and hand-decompiled function bodies, and writes `_meta/stub-stats.{json,tsv}`
// using a hand-rolled JSON parser/serializer (zero external dependencies).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

const WORKSPACE_ROOT: &str = "/home/dev/src/krunker-rs";
const STUB_MARKER: &str = "// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---";

// Addresses of the 5 Hex-Rays hand-decompiled functions (skipped in stub emission
// because their real Rust implementations live in those files).
const HAND_DECOMPILED_ADDRS: &[&str] = &[
    "0x8379a0", // crates/kr-net/src/client_manager.rs:326
    "0xb7e0e0", // crates/kr-protocol/src/demo.rs:484
    "0x8f4ae0", // crates/kr-assets/src/geometry.rs:108
    "0x6846c0", // crates/kr-render/src/scene.rs:723
    "0x8bab80", // crates/kr-services/src/entrypoints.rs:89
];

#[derive(Clone, Debug)]
struct ManifestEntry {
    crate_name: String,
    source_file: Option<String>,
    line: Option<u64>,
    name: String,
    export_name: Option<String>,
    wasm_kind: Option<String>,
    wasm_index: Option<u64>,
    addr: Option<String>,
    size: Option<u64>,
    signature: Option<String>,
    confidence: String,
    locations_count: Option<u64>,
    source: String,
}

#[derive(Default)]
struct CrateStubStats {
    wasm_export: usize,
    native_exact: usize,
    native_neighbor: usize,
    hand_decompiled: usize,
    total_stubs: usize,
    files_touched: usize,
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

/// Parse a single-line flat JSON object `{"k": v, ...}` into key -> raw value token.
fn parse_flat_json_obj(line: &str) -> Option<BTreeMap<String, String>> {
    let s = line.trim().trim_end_matches(',');
    if !s.starts_with('{') || !s.ends_with('}') {
        return None;
    }
    let bytes = s.as_bytes();
    let mut i = 1usize;
    let n = bytes.len() - 1;
    let mut map = BTreeMap::new();

    while i < n {
        while i < n && (bytes[i].is_ascii_whitespace() || bytes[i] == b',') {
            i += 1;
        }
        if i >= n {
            break;
        }
        if bytes[i] != b'"' {
            return None;
        }
        let (key, next_i) = parse_json_string(s, i)?;
        i = next_i;
        while i < n && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= n || bytes[i] != b':' {
            return None;
        }
        i += 1;
        while i < n && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= n {
            return None;
        }
        if bytes[i] == b'"' {
            let (val, next_i) = parse_json_string(s, i)?;
            map.insert(key, format!("\"{}\"", val));
            i = next_i;
        } else {
            let start = i;
            while i < n && bytes[i] != b',' && bytes[i] != b'}' {
                i += 1;
            }
            map.insert(key, s[start..i].trim().to_string());
        }
    }
    Some(map)
}

fn parse_json_string(s: &str, start: usize) -> Option<(String, usize)> {
    let bytes = s.as_bytes();
    if bytes.get(start) != Some(&b'"') {
        return None;
    }
    let mut i = start + 1;
    let mut out = String::new();
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'"' {
            return Some((out, i + 1));
        }
        if b == b'\\' {
            i += 1;
            if i >= bytes.len() {
                return None;
            }
            match bytes[i] {
                b'"' => out.push('"'),
                b'\\' => out.push('\\'),
                b'/' => out.push('/'),
                b'n' => out.push('\n'),
                b'r' => out.push('\r'),
                b't' => out.push('\t'),
                other => out.push(other as char),
            }
            i += 1;
        } else {
            // Safe UTF-8 char extraction
            let ch = s[i..].chars().next()?;
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    None
}

fn get_str(m: &BTreeMap<String, String>, k: &str) -> Option<String> {
    let v = m.get(k)?;
    if v == "null" {
        return None;
    }
    if v.starts_with('"') && v.ends_with('"') && v.len() >= 2 {
        Some(v[1..v.len() - 1].to_string())
    } else {
        Some(v.clone())
    }
}

fn get_u64(m: &BTreeMap<String, String>, k: &str) -> Option<u64> {
    let v = m.get(k)?;
    if v == "null" {
        return None;
    }
    v.parse::<u64>().ok()
}

fn parse_manifest(path: &Path) -> Vec<ManifestEntry> {
    let text = fs::read_to_string(path).expect("read FUNCTION-MANIFEST.json");
    let mut out = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with("{\"crate\":") {
            continue;
        }
        if let Some(m) = parse_flat_json_obj(trimmed) {
            let crate_name = match get_str(&m, "crate") {
                Some(c) => c,
                None => continue,
            };
            let name = match get_str(&m, "name") {
                Some(n) => n,
                None => continue,
            };
            let confidence = get_str(&m, "confidence").unwrap_or_else(|| "unknown".to_string());
            let source = get_str(&m, "source").unwrap_or_else(|| "unknown".to_string());
            out.push(ManifestEntry {
                crate_name,
                source_file: get_str(&m, "source_file"),
                line: get_u64(&m, "line"),
                name,
                export_name: get_str(&m, "export_name"),
                wasm_kind: get_str(&m, "wasm_kind"),
                wasm_index: get_u64(&m, "wasm_index"),
                addr: get_str(&m, "addr"),
                size: get_u64(&m, "size"),
                signature: get_str(&m, "signature"),
                confidence,
                locations_count: get_u64(&m, "locations_count"),
                source,
            });
        }
    }
    out
}

fn parse_wasm_evidence(path: &Path) -> BTreeMap<String, String> {
    let text = fs::read_to_string(path).expect("read wasm-rust-names.json");
    let mut out = BTreeMap::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with("{\"export_name\":") {
            continue;
        }
        if let Some(m) = parse_flat_json_obj(trimmed) {
            if let (Some(exp), Some(ev)) = (get_str(&m, "export_name"), get_str(&m, "evidence")) {
                out.insert(exp, ev);
            }
        }
    }
    out
}

fn sanitize_snake_ident(raw: &str) -> String {
    let mut out = String::new();
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if ch == '_' {
            out.push('_');
        }
    }
    if out.is_empty() || out.as_bytes()[0].is_ascii_digit() {
        out.insert_str(0, "fn_");
    }
    // Avoid Rust keywords
    match out.as_str() {
        "type" | "match" | "fn" | "mod" | "pub" | "impl" | "struct" | "enum" | "loop" | "in"
        | "ref" | "move" | "use" | "as" | "crate" | "self" | "super" | "where" | "async"
        | "await" | "dyn" => format!("{}_fn", out),
        _ => out,
    }
}

/// Convert a recovered signature string into a valid, warning-free Rust `pub fn` header.
fn build_fn_header(entry: &ManifestEntry, fn_ident: &str) -> String {
    if let Some(sig) = &entry.signature {
        let s = sig.trim();
        // Case 1: `pub extern "C" fn krs_acos(f64) -> f64`
        if let Some(rest) = s.strip_prefix("pub extern \"C\" fn ") {
            if let Some(lparen) = rest.find('(') {
                if let Some(rparen) = rest.find(')') {
                    let params_raw = rest[lparen + 1..rparen].trim();
                    let ret_raw = rest[rparen + 1..].trim();
                    let named_params = name_bare_params(params_raw);
                    return if ret_raw.is_empty() || ret_raw == "-> ()" {
                        format!("pub extern \"C\" fn {}({})", fn_ident, named_params)
                    } else {
                        format!("pub extern \"C\" fn {}({}) {}", fn_ident, named_params, ret_raw)
                    };
                }
            }
        }
        // Case 2: `pub fn is_threaded_build() -> bool` or `pub fn on_message(msg: JsValue) -> Result<(), JsValue>`
        if let Some(rest) = s.strip_prefix("pub fn ") {
            if let Some(lparen) = rest.find('(') {
                if let Some(rparen) = rest.find(')') {
                    let params_raw = rest[lparen + 1..rparen].trim();
                    let ret_raw = rest[rparen + 1..].trim();
                    let named_params = prefix_unused_param_names(params_raw);
                    return if ret_raw.is_empty() || ret_raw == "-> ()" {
                        format!("pub fn {}({})", fn_ident, named_params)
                    } else {
                        format!("pub fn {}({}) {}", fn_ident, named_params, ret_raw)
                    };
                }
            }
        }
        // Case 3: raw WASM signature `fn(i32, i32) -> i32` or `fn(i32) -> ()`
        if let Some(rest) = s.strip_prefix("fn(") {
            if let Some(rparen) = rest.find(')') {
                let params_raw = rest[..rparen].trim();
                let ret_raw = rest[rparen + 1..].trim();
                let named_params = name_bare_params(params_raw);
                let ret_clean = if ret_raw.is_empty() || ret_raw == "-> ()" {
                    String::new()
                } else {
                    format!(" {}", ret_raw.replace("externref", "u32"))
                };
                return format!("pub fn {}({}){}", fn_ident, named_params, ret_clean);
            }
        }
    }
    format!("pub fn {}()", fn_ident)
}

fn name_bare_params(params_raw: &str) -> String {
    if params_raw.is_empty() {
        return String::new();
    }
    params_raw
        .split(',')
        .enumerate()
        .map(|(idx, ty)| {
            let t = ty.trim().replace("externref", "u32");
            if t.contains(':') {
                prefix_single_param(&t)
            } else {
                format!("_a{}: {}", idx, t)
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn prefix_unused_param_names(params_raw: &str) -> String {
    if params_raw.is_empty() {
        return String::new();
    }
    params_raw
        .split(',')
        .map(|p| prefix_single_param(p.trim()))
        .collect::<Vec<_>>()
        .join(", ")
}

fn prefix_single_param(p: &str) -> String {
    if let Some((name, ty)) = p.split_once(':') {
        let n = name.trim();
        let t = ty.trim();
        if n.starts_with('_') {
            format!("{}: {}", n, t)
        } else {
            format!("_{}: {}", n, t)
        }
    } else {
        p.to_string()
    }
}

fn main() {
    let root = PathBuf::from(WORKSPACE_ROOT);
    let meta = root.join("_meta");

    // Collect valid workspace crates from `crates/` directory
    let mut workspace_crates: BTreeSet<String> = BTreeSet::new();
    for entry in fs::read_dir(root.join("crates")).expect("read crates dir") {
        let entry = entry.expect("dir entry");
        if entry.path().is_dir() {
            if let Some(name) = entry.file_name().to_str() {
                workspace_crates.insert(name.to_string());
            }
        }
    }

    let manifest = parse_manifest(&meta.join("FUNCTION-MANIFEST.json"));
    let wasm_ev = parse_wasm_evidence(&meta.join("wasm-rust-names.json"));
    let hand_set: BTreeSet<&str> = HAND_DECOMPILED_ADDRS.iter().copied().collect();

    // Group entries by target relative file path (e.g. `crates/kr-net/src/http.rs`)
    let mut by_file: BTreeMap<String, Vec<ManifestEntry>> = BTreeMap::new();
    let mut stats: BTreeMap<String, CrateStubStats> = BTreeMap::new();
    for c in &workspace_crates {
        stats.insert(c.clone(), CrateStubStats::default());
    }

    let mut skipped_non_kr = 0usize;
    let mut skipped_non_func = 0usize;
    let mut skipped_hand = 0usize;

    for mut e in manifest {
        if !workspace_crates.contains(&e.crate_name) {
            skipped_non_kr += 1;
            continue;
        }
        if let Some(ref wk) = e.wasm_kind {
            if wk != "func" {
                skipped_non_func += 1;
                continue;
            }
        }
        if let Some(ref addr) = e.addr {
            if hand_set.contains(addr.as_str()) {
                skipped_hand += 1;
                if let Some(st) = stats.get_mut(&e.crate_name) {
                    st.hand_decompiled += 1;
                }
                continue;
            }
        }

        // Route exact WASM `kr-app` exports to `crates/kr-app/src/lib.rs` so the crate
        // library API surface exposes them (while `src/main.rs` remains the native entry).
        let target_file = if e.source == "wasm-export"
            && e.crate_name == "kr-app"
            && e.confidence == "exact"
        {
            "crates/kr-app/src/lib.rs".to_string()
        } else {
            match &e.source_file {
                Some(sf) => sf.clone(),
                None => format!("crates/{}/src/lib.rs", e.crate_name),
            }
        };

        // Ensure target file exists in workspace; fall back to crate lib.rs if needed
        let target_file = if root.join(&target_file).exists() {
            target_file
        } else {
            format!("crates/{}/src/lib.rs", e.crate_name)
        };

        e.source_file = Some(target_file.clone());
        by_file.entry(target_file).or_default().push(e);
    }

    // Add the recovered `kr-ac` WASM export (`start(i32, i32)`) from `kr_ac_bg.objdump-x.txt`
    // if `kr-ac/src/lib.rs` has no entries from FUNCTION-MANIFEST.json.
    let kr_ac_file = "crates/kr-ac/src/lib.rs".to_string();
    if !by_file.contains_key(&kr_ac_file) {
        by_file.insert(
            kr_ac_file.clone(),
            vec![ManifestEntry {
                crate_name: "kr-ac".to_string(),
                source_file: Some(kr_ac_file),
                line: None,
                name: "kr_ac::start".to_string(),
                export_name: Some("start".to_string()),
                wasm_kind: Some("func".to_string()),
                wasm_index: Some(0),
                addr: None,
                size: None,
                signature: Some("pub extern \"C\" fn start(i32, i32) -> ()".to_string()),
                confidence: "exact".to_string(),
                locations_count: None,
                source: "wasm-export".to_string(),
            }],
        );
    }

    let mut total_stubs = 0usize;
    let mut total_files_written = 0usize;
    let mut total_bytes_written = 0usize;

    for (rel_file, mut entries) in by_file {
        // Deterministic ordering: wasm-exports first (by export name), then native by (line, addr)
        entries.sort_by(|a, b| {
            let ak = if a.source == "wasm-export" { 0 } else { 1 };
            let bk = if b.source == "wasm-export" { 0 } else { 1 };
            ak.cmp(&bk)
                .then_with(|| a.line.unwrap_or(u64::MAX).cmp(&b.line.unwrap_or(u64::MAX)))
                .then_with(|| a.addr.cmp(&b.addr))
                .then_with(|| a.name.cmp(&b.name))
        });

        let full_path = root.join(&rel_file);
        let existing = fs::read_to_string(&full_path).expect("read existing .rs file");

        // Keep everything before STUB_MARKER so re-runs are idempotent and preserve
        // headers, `pub mod` declarations, and hand-decompiled code.
        let prefix = match existing.find(STUB_MARKER) {
            Some(pos) => existing[..pos].trim_end().to_string(),
            None => existing.trim_end().to_string(),
        };

        let mut out = String::new();
        out.push_str(&prefix);
        out.push_str("\n\n");
        out.push_str(STUB_MARKER);
        out.push('\n');

        // If this is `kr-app/src/lib.rs`, define a minimal `JsValue` placeholder type
        // so the recovered `#[wasm_bindgen]` signatures compile without external crates.
        if rel_file == "crates/kr-app/src/lib.rs" {
            out.push_str("\n/// Placeholder opaque handle for recovered `wasm_bindgen::JsValue` signatures.\n");
            out.push_str("#[derive(Debug, Default, Clone, PartialEq, Eq)]\n");
            out.push_str("pub struct JsValue;\n");
        }

        let mut used_names: BTreeSet<String> = BTreeSet::new();
        // Reserve module names declared via `pub mod <name>;` in prefix so no fn collides with a module
        for line in prefix.lines() {
            if let Some(rest) = line.trim().strip_prefix("pub mod ") {
                if let Some(m) = rest.strip_suffix(';') {
                    used_names.insert(m.trim().to_string());
                }
            }
        }

        let crate_name = entries[0].crate_name.clone();
        let st = stats.get_mut(&crate_name).unwrap();
        st.files_touched += 1;

        for e in &entries {
            let evidence_kind = if e.source == "wasm-export" {
                st.wasm_export += 1;
                "wasm-export"
            } else if e.confidence == "exact" {
                st.native_exact += 1;
                "native-exact"
            } else {
                st.native_neighbor += 1;
                "native-neighbor"
            };
            st.total_stubs += 1;
            total_stubs += 1;

            // Choose clean Rust function identifier
            let raw_ident = if e.source == "wasm-export" {
                if e.confidence == "exact" {
                    e.name
                        .rsplit("::")
                        .next()
                        .unwrap_or(&e.name)
                        .to_string()
                } else {
                    let exp = e.export_name.as_deref().unwrap_or(&e.name);
                    let idx = e.wasm_index.unwrap_or(0);
                    format!("wasm_export_{}_{}", sanitize_snake_ident(exp), idx)
                }
            } else {
                sanitize_snake_ident(&e.name)
            };

            let mut fn_ident = sanitize_snake_ident(&raw_ident);
            if used_names.contains(&fn_ident) {
                let suffix = e
                    .addr
                    .as_deref()
                    .map(|a| a.trim_start_matches("0x").to_string())
                    .or_else(|| e.wasm_index.map(|i| i.to_string()))
                    .unwrap_or_else(|| "dup".to_string());
                fn_ident = format!("{}_{}", fn_ident, suffix);
            }
            used_names.insert(fn_ident.clone());

            let header = build_fn_header(e, &fn_ident);

            out.push('\n');
            // Doc/metadata comment carrying address, size, source file/line, and evidence
            if e.source == "wasm-export" {
                let exp = e.export_name.as_deref().unwrap_or("");
                let idx = e.wasm_index.unwrap_or(0);
                let ev_note = wasm_ev
                    .get(exp)
                    .map(|s| s.as_str())
                    .unwrap_or("wasm export table");
                out.push_str(&format!(
                    "// evidence={} | confidence={} | wasm_index={} | export={:?} | symbol={}\n",
                    evidence_kind, e.confidence, idx, exp, e.name
                ));
                out.push_str(&format!("// detail: {}\n", ev_note));
            } else {
                let addr = e.addr.as_deref().unwrap_or("unknown");
                let size = e.size.unwrap_or(0);
                let line_str = e
                    .line
                    .map(|l| l.to_string())
                    .unwrap_or_else(|| "?".to_string());
                let locs = e.locations_count.unwrap_or(0);
                out.push_str(&format!(
                    "// evidence={} | addr={} | size={}B | source={}:{} | panic_locs={}\n",
                    evidence_kind, addr, size, rel_file, line_str, locs
                ));
            }

            out.push_str(&format!("{} {{\n    todo!()\n}}\n", header));
        }

        fs::write(&full_path, &out).expect("write stubbed .rs file");
        total_files_written += 1;
        total_bytes_written += out.len();
    }

    // Write _meta/stub-stats.tsv
    let mut tsv = String::new();
    tsv.push_str("crate\twasm_export\tnative_exact\tnative_neighbor\thand_decompiled\ttotal_stubs\tfiles_touched\n");
    for (c, st) in &stats {
        tsv.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            c,
            st.wasm_export,
            st.native_exact,
            st.native_neighbor,
            st.hand_decompiled,
            st.total_stubs,
            st.files_touched
        ));
    }
    fs::write(meta.join("stub-stats.tsv"), &tsv).expect("write stub-stats.tsv");

    // Write _meta/stub-stats.json (hand-rolled JSON)
    let mut js = String::new();
    js.push_str("{\n");
    js.push_str("  \"summary\": {\n");
    js.push_str(&format!("    \"total_stubs\": {},\n", total_stubs));
    js.push_str(&format!("    \"hand_decompiled\": {},\n", skipped_hand));
    js.push_str(&format!(
        "    \"total_functions_in_workspace\": {},\n",
        total_stubs + skipped_hand
    ));
    js.push_str(&format!(
        "    \"files_written\": {},\n",
        total_files_written
    ));
    js.push_str(&format!(
        "    \"bytes_written\": {},\n",
        total_bytes_written
    ));
    js.push_str(&format!(
        "    \"skipped_non_kr_entries\": {},\n",
        skipped_non_kr
    ));
    js.push_str(&format!(
        "    \"skipped_non_func_wasm_exports\": {}\n",
        skipped_non_func
    ));
    js.push_str("  },\n");
    js.push_str("  \"crates\": {\n");
    let n = stats.len();
    for (i, (c, st)) in stats.iter().enumerate() {
        let comma = if i + 1 < n { "," } else { "" };
        js.push_str(&format!("    {}: {{\n", json_escape(c)));
        js.push_str(&format!("      \"wasm_export\": {},\n", st.wasm_export));
        js.push_str(&format!("      \"native_exact\": {},\n", st.native_exact));
        js.push_str(&format!(
            "      \"native_neighbor\": {},\n",
            st.native_neighbor
        ));
        js.push_str(&format!(
            "      \"hand_decompiled\": {},\n",
            st.hand_decompiled
        ));
        js.push_str(&format!("      \"total_stubs\": {},\n", st.total_stubs));
        js.push_str(&format!("      \"files_touched\": {}\n", st.files_touched));
        js.push_str(&format!("    }}{}\n", comma));
    }
    js.push_str("  }\n");
    js.push_str("}\n");
    fs::write(meta.join("stub-stats.json"), &js).expect("write stub-stats.json");

    println!(
        "Generated {} stubs across {} files ({} bytes); skipped {} hand-decompiled, {} non-kr, {} non-func wasm.",
        total_stubs, total_files_written, total_bytes_written, skipped_hand, skipped_non_kr, skipped_non_func
    );
}
