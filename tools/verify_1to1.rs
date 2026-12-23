// Krunk 1:1 Verification Harness
// Pure-Rust (std-only) verifier comparing Hex-Rays C ground truth in
// _meta/ida-playable/ against ported Rust functions in crates/*/src/**.
//
// CLI:
//   verify_1to1 [--manifest <path>] [--crates a,b,c] [--out <tsv>] [--md <md>] [--root <dir>] [--strict]

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fmt::Write as FmtWrite;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;

#[derive(Clone, Debug)]
struct ManifestRow {
    addr: String, // lowercase 0x...
    crate_name: String,
    module: String,
    fn_name: String,
    source_file: String,
    line: String,
    size: u64,
    c_path: String,
    manifest_status: String, // ok | disasm_fallback | thunk | unmapped_code
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Lit {
    Int(i128),
    Float(String), // canonical decimal/scientific representation
    Str(String),
}

impl Lit {
    fn display(&self) -> String {
        match self {
            Lit::Int(v) => {
                if *v > 0xffff || *v < -0xffff {
                    if *v >= 0 {
                        format!("0x{:x}", *v)
                    } else {
                        format!("-0x{:x}", -*v)
                    }
                } else {
                    format!("{}", v)
                }
            }
            Lit::Float(s) => s.clone(),
            Lit::Str(s) => {
                let trunc: String = s.chars().take(40).collect();
                if s.chars().count() > 40 {
                    format!("\"{}...\"", trunc.replace('\n', "\\n").replace('\t', "\\t"))
                } else {
                    format!("\"{}\"", trunc.replace('\n', "\\n").replace('\t', "\\t"))
                }
            }
        }
    }
}

#[derive(Clone, Debug)]
struct CStmtInfo {
    literals: Vec<Lit>,
    calls: Vec<String>,
    kind: StmtKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum StmtKind {
    Call,
    Return,
    Branch,
    Assign,
    Other,
}

#[derive(Clone, Debug, Default)]
struct CFuncMetrics {
    stmts: Vec<CStmtInfo>,
    literals: BTreeMap<Lit, usize>,
    calls: BTreeMap<String, usize>,
}

#[derive(Clone, Debug, Default)]
struct RustSubFn {
    crate_name: String,
    rel_file: String,
    line: usize,
    fn_name: String,
    primary_body: String,
    part_bodies: Vec<String>,
    leading_comments: String,
    has_todo: bool,
    has_primary: bool,
}

#[derive(Clone, Debug)]
struct InventedFn {
    crate_name: String,
    rel_file: String,
    line: usize,
    fn_name: String,
    in_impl: bool,
    in_test_mod: bool,
    ida_addrs: Vec<String>,
}

#[derive(Clone, Debug)]
struct RustFuncMetrics {
    stmts: usize,
    c_annotated_lines: usize,
    literals: BTreeMap<Lit, usize>,
    calls: BTreeMap<String, usize>,
    stmt_kinds: BTreeSet<StmtKind>,
    smell_invented_idents: BTreeSet<String>,
    smell_todo_comments: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum VerifyStatus {
    Ported1To1,
    PortedPartial,
    Stubbed,
    Missing,
    StubTodo,
    Thunk,
    Unmapped,
}

impl VerifyStatus {
    fn as_str(&self) -> &'static str {
        match self {
            VerifyStatus::Ported1To1 => "PORTED_1TO1",
            VerifyStatus::PortedPartial => "PORTED_PARTIAL",
            VerifyStatus::Stubbed => "STUBBED",
            VerifyStatus::Missing => "MISSING",
            VerifyStatus::StubTodo => "STUB_TODO",
            VerifyStatus::Thunk => "THUNK",
            VerifyStatus::Unmapped => "UNMAPPED",
        }
    }
}

#[derive(Clone, Debug)]
struct RowResult {
    row: ManifestRow,
    status: VerifyStatus,
    strict_ok: bool,
    rust_file: String,
    rust_line: usize,
    c_stmts: usize,
    rust_stmts: usize,
    literal_match: f64,
    call_match: f64,
    coverage: f64,
    missing_lits: Vec<String>,
    missing_calls: Vec<String>,
    extra_num_lits: Vec<String>,
    smell_idents: Vec<String>,
    smell_todos: usize,
    notes: String,
}

struct Config {
    root: PathBuf,
    manifest: PathBuf,
    crates_filter: Option<BTreeSet<String>>,
    out_tsv: PathBuf,
    out_md: PathBuf,
    strict: bool,
}

fn parse_args() -> Config {
    let mut root = PathBuf::from("/home/dev/src/krunker-rs");
    let mut manifest: Option<PathBuf> = None;
    let mut crates_filter: Option<BTreeSet<String>> = None;
    let mut out_tsv: Option<PathBuf> = None;
    let mut out_md: Option<PathBuf> = None;
    let mut strict = false;

    let args: Vec<String> = env::args().collect();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--root" => {
                i += 1;
                if i < args.len() {
                    root = PathBuf::from(&args[i]);
                }
            }
            "--manifest" => {
                i += 1;
                if i < args.len() {
                    manifest = Some(PathBuf::from(&args[i]));
                }
            }
            "--crates" => {
                i += 1;
                if i < args.len() {
                    let set: BTreeSet<String> = args[i]
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                    crates_filter = Some(set);
                }
            }
            "--out" => {
                i += 1;
                if i < args.len() {
                    out_tsv = Some(PathBuf::from(&args[i]));
                }
            }
            "--md" => {
                i += 1;
                if i < args.len() {
                    out_md = Some(PathBuf::from(&args[i]));
                }
            }
            "--strict" => {
                strict = true;
            }
            "-h" | "--help" => {
                eprintln!(
                    "Usage: verify_1to1 [--root <dir>] [--manifest <path>] [--crates a,b,c] [--out <tsv>] [--md <md>] [--strict]"
                );
                process::exit(0);
            }
            other => {
                eprintln!("Unknown argument: {}", other);
                process::exit(2);
            }
        }
        i += 1;
    }

    let manifest = manifest.unwrap_or_else(|| root.join("_meta/ida-playable/MANIFEST.tsv"));
    let out_tsv = out_tsv.unwrap_or_else(|| root.join("_meta/verify-1to1.tsv"));
    let out_md = out_md.unwrap_or_else(|| root.join("_meta/VERIFY-1TO1.md"));

    Config {
        root,
        manifest,
        crates_filter,
        out_tsv,
        out_md,
        strict,
    }
}

fn normalize_addr(s: &str) -> String {
    let trimmed = s.trim().to_ascii_lowercase();
    let hex = trimmed.strip_prefix("0x").unwrap_or(&trimmed);
    let hex = hex.trim_start_matches('0');
    if hex.is_empty() {
        "0x0".to_string()
    } else {
        format!("0x{}", hex)
    }
}

fn parse_manifest(path: &Path) -> Result<Vec<ManifestRow>, String> {
    let content = fs::read_to_string(path)
        .map_err(|e| format!("Failed to read manifest {}: {}", path.display(), e))?;
    let mut rows = Vec::new();
    for (idx, line) in content.lines().enumerate() {
        if idx == 0 || line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 9 {
            continue;
        }
        let size = cols[6].trim().parse::<u64>().unwrap_or(0);
        rows.push(ManifestRow {
            addr: normalize_addr(cols[0]),
            crate_name: cols[1].trim().to_string(),
            module: cols[2].trim().to_string(),
            fn_name: cols[3].trim().to_string(),
            source_file: cols[4].trim().to_string(),
            line: cols[5].trim().to_string(),
            size,
            c_path: cols[7].trim().to_string(),
            manifest_status: cols[8].trim().to_string(),
        });
    }
    Ok(rows)
}

fn extract_hex_addrs_from_text(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let bytes = text.as_bytes();
    let n = bytes.len();
    let mut i = 0;
    while i + 2 < n {
        if bytes[i] == b'0' && (bytes[i + 1] == b'x' || bytes[i + 1] == b'X') {
            let start = i + 2;
            let mut j = start;
            while j < n && bytes[j].is_ascii_hexdigit() {
                j += 1;
            }
            if j > start {
                let hex = &text[start..j];
                out.insert(normalize_addr(hex));
            }
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    let mut paths: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|x| x.path())).collect();
    paths.sort();
    for p in paths {
        if p.is_dir() {
            collect_rs_files(&p, out);
        } else if p.extension().and_then(|s| s.to_str()) == Some("rs") {
            out.push(p);
        }
    }
}

/// Returns (is_sub_primary, is_sub_part, normalized_addr)
fn classify_sub_name(name: &str) -> Option<(bool, String)> {
    let rest = name.strip_prefix("sub_")?;
    if let Some((hex, part)) = rest.split_once("_part") {
        if !hex.is_empty()
            && hex.bytes().all(|b| b.is_ascii_hexdigit())
            && !part.is_empty()
            && part.bytes().all(|b| b.is_ascii_digit())
        {
            return Some((false, normalize_addr(hex)));
        }
        return None;
    }
    if !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Some((true, normalize_addr(rest)));
    }
    None
}

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_'
}

fn is_ident_cont(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Skip a Rust string, raw string, char literal, or comment starting at `i`.
/// Returns new index if something was skipped, else None.
fn skip_rust_non_code(bytes: &[u8], i: usize) -> Option<usize> {
    let n = bytes.len();
    if i >= n {
        return None;
    }
    // Line comment
    if i + 1 < n && bytes[i] == b'/' && bytes[i + 1] == b'/' {
        let mut j = i + 2;
        while j < n && bytes[j] != b'\n' {
            j += 1;
        }
        return Some(j);
    }
    // Nested block comment
    if i + 1 < n && bytes[i] == b'/' && bytes[i + 1] == b'*' {
        let mut j = i + 2;
        let mut depth = 1usize;
        while j + 1 < n && depth > 0 {
            if bytes[j] == b'/' && bytes[j + 1] == b'*' {
                depth += 1;
                j += 2;
            } else if bytes[j] == b'*' && bytes[j + 1] == b'/' {
                depth -= 1;
                j += 2;
            } else {
                j += 1;
            }
        }
        return Some(j);
    }
    // Raw string: r"..." or r#"..."# or br#"..."#
    if bytes[i] == b'r' || (bytes[i] == b'b' && i + 1 < n && bytes[i + 1] == b'r') {
        let start_r = if bytes[i] == b'b' { i + 1 } else { i };
        let mut j = start_r + 1;
        let mut hashes = 0usize;
        while j < n && bytes[j] == b'#' {
            hashes += 1;
            j += 1;
        }
        if j < n && bytes[j] == b'"' {
            j += 1;
            while j < n {
                if bytes[j] == b'"' {
                    let mut k = j + 1;
                    let mut matched = 0usize;
                    while matched < hashes && k < n && bytes[k] == b'#' {
                        matched += 1;
                        k += 1;
                    }
                    if matched == hashes {
                        return Some(k);
                    }
                }
                j += 1;
            }
            return Some(n);
        }
    }
    // Normal string or byte string
    if bytes[i] == b'"' || (bytes[i] == b'b' && i + 1 < n && bytes[i + 1] == b'"') {
        let mut j = if bytes[i] == b'b' { i + 2 } else { i + 1 };
        while j < n {
            if bytes[j] == b'\\' {
                j += 2;
            } else if bytes[j] == b'"' {
                return Some(j + 1);
            } else {
                j += 1;
            }
        }
        return Some(n);
    }
    // Char literal (distinguish from lifetime like 'a or 'cfg)
    if bytes[i] == b'\'' {
        if i + 2 < n && bytes[i + 1] == b'\\' {
            let mut j = i + 3;
            while j < n && bytes[j] != b'\'' && bytes[j] != b'\n' && j < i + 12 {
                j += 1;
            }
            if j < n && bytes[j] == b'\'' {
                return Some(j + 1);
            }
        } else if i + 2 < n && bytes[i + 2] == b'\'' && bytes[i + 1] != b'\'' {
            return Some(i + 3);
        }
    }
    None
}

fn find_matching_brace_rust(bytes: &[u8], open_brace: usize) -> usize {
    let n = bytes.len();
    let mut i = open_brace;
    let mut depth = 0usize;
    while i < n {
        if let Some(next) = skip_rust_non_code(bytes, i) {
            i = next;
            continue;
        }
        if bytes[i] == b'{' {
            depth += 1;
        } else if bytes[i] == b'}' {
            depth -= 1;
            if depth == 0 {
                return i;
            }
        }
        i += 1;
    }
    n.saturating_sub(1)
}

fn extract_leading_comments(lines: &[&str], fn_line_idx: usize) -> String {
    let mut start = fn_line_idx;
    let mut steps = 0usize;
    while start > 0 && steps < 20 {
        let prev = lines[start - 1].trim();
        if prev.starts_with("//") || prev.starts_with("#[") {
            start -= 1;
            steps += 1;
        } else {
            break;
        }
    }
    lines[start..fn_line_idx].join("\n")
}

fn extract_ida_markers(text: &str) -> Vec<String> {
    let mut found = BTreeSet::new();
    for line in text.lines() {
        let lower = line.to_ascii_lowercase();
        for pat in ["addr=0x", "ida 0x", "ida: 0x", "ida(0x"] {
            let mut start = 0;
            while let Some(pos) = lower[start..].find(pat) {
                let hex_start = start + pos + pat.len();
                let bytes = lower.as_bytes();
                let mut end = hex_start;
                while end < bytes.len() && bytes[end].is_ascii_hexdigit() {
                    end += 1;
                }
                if end > hex_start {
                    found.insert(normalize_addr(&lower[hex_start..end]));
                }
                start = end;
            }
        }
    }
    found.into_iter().collect()
}

fn index_rust_crates(
    root: &Path,
    crates_filter: &Option<BTreeSet<String>>,
    manifest_fn_names: &BTreeSet<String>,
) -> (
    BTreeMap<String, RustSubFn>,
    BTreeMap<String, Vec<InventedFn>>,
    Vec<InventedFn>,
) {
    let mut sub_fns: BTreeMap<String, RustSubFn> = BTreeMap::new();
    let mut ida_named_fns: BTreeMap<String, Vec<InventedFn>> = BTreeMap::new();
    let mut invented_fns: Vec<InventedFn> = Vec::new();

    let crates_dir = if root.join("engine").is_dir() {
        root.join("engine")
    } else {
        root.join("crates")
    };
    let entries = match fs::read_dir(&crates_dir) {
        Ok(e) => e,
        Err(_) => return (sub_fns, ida_named_fns, invented_fns),
    };
    let mut crate_dirs: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| p.is_dir())
        .collect();
    crate_dirs.sort();

    for cdir in crate_dirs {
        let crate_name = match cdir.file_name().and_then(|s| s.to_str()) {
            Some(s) => s.to_string(),
            None => continue,
        };
        if let Some(filter) = crates_filter {
            if !filter.contains(&crate_name) {
                continue;
            }
        }
        let src_dir = cdir.join("src");
        if !src_dir.exists() {
            continue;
        }
        let mut rs_files = Vec::new();
        collect_rs_files(&src_dir, &mut rs_files);

        for file_path in rs_files {
            let content = match fs::read_to_string(&file_path) {
                Ok(c) => c,
                Err(_) => continue,
            };
            let rel_file = file_path
                .strip_prefix(root)
                .unwrap_or(&file_path)
                .to_string_lossy()
                .to_string();

            scan_rust_file(
                &crate_name,
                &rel_file,
                &content,
                manifest_fn_names,
                &mut sub_fns,
                &mut ida_named_fns,
                &mut invented_fns,
            );
        }
    }

    (sub_fns, ida_named_fns, invented_fns)
}

fn scan_rust_file(
    crate_name: &str,
    rel_file: &str,
    content: &str,
    manifest_fn_names: &BTreeSet<String>,
    sub_fns: &mut BTreeMap<String, RustSubFn>,
    ida_named_fns: &mut BTreeMap<String, Vec<InventedFn>>,
    invented_fns: &mut Vec<InventedFn>,
) {
    let bytes = content.as_bytes();
    let n = bytes.len();
    let lines: Vec<&str> = content.lines().collect();

    // Precompute line start byte offsets for fast line number lookup
    let mut line_starts = vec![0usize];
    for (idx, &b) in bytes.iter().enumerate() {
        if b == b'\n' {
            line_starts.push(idx + 1);
        }
    }
    let byte_to_line = |pos: usize| -> usize {
        match line_starts.binary_search(&pos) {
            Ok(i) => i + 1,
            Err(i) => i,
        }
    };

    let mut i = 0usize;
    let mut brace_depth = 0usize;
    let mut impl_depths: Vec<usize> = Vec::new();
    let mut test_mod_depths: Vec<usize> = Vec::new();
    let mut pending_cfg_test = false;
    let mut pending_impl = false;
    let mut pending_mod_tests = false;

    while i < n {
        if let Some(next) = skip_rust_non_code(bytes, i) {
            i = next;
            continue;
        }
        let b = bytes[i];
        if b == b'#' && i + 1 < n && bytes[i + 1] == b'[' {
            // Check attribute for #[cfg(test)]
            let mut j = i + 2;
            let mut bracket = 1usize;
            while j < n && bracket > 0 {
                if bytes[j] == b'[' {
                    bracket += 1;
                } else if bytes[j] == b']' {
                    bracket -= 1;
                }
                j += 1;
            }
            let attr = &content[i..j.min(n)];
            if attr.contains("cfg(test)") {
                pending_cfg_test = true;
            }
            i = j;
            continue;
        }
        if b == b'{' {
            brace_depth += 1;
            if pending_impl {
                impl_depths.push(brace_depth);
                pending_impl = false;
            }
            if pending_mod_tests {
                test_mod_depths.push(brace_depth);
                pending_mod_tests = false;
            }
            i += 1;
            continue;
        }
        if b == b'}' {
            if impl_depths.last() == Some(&brace_depth) {
                impl_depths.pop();
            }
            if test_mod_depths.last() == Some(&brace_depth) {
                test_mod_depths.pop();
            }
            brace_depth = brace_depth.saturating_sub(1);
            i += 1;
            continue;
        }
        if b == b';' {
            pending_impl = false;
            pending_mod_tests = false;
            pending_cfg_test = false;
            i += 1;
            continue;
        }

        if is_ident_start(b) {
            let start = i;
            let mut j = i + 1;
            while j < n && is_ident_cont(bytes[j]) {
                j += 1;
            }
            let kw = &content[start..j];
            if kw == "impl" {
                pending_impl = true;
            } else if kw == "mod" {
                // peek next ident
                let mut k = j;
                while k < n && bytes[k].is_ascii_whitespace() {
                    k += 1;
                }
                let mstart = k;
                while k < n && is_ident_cont(bytes[k]) {
                    k += 1;
                }
                let mname = &content[mstart..k];
                if pending_cfg_test || mname == "tests" {
                    pending_mod_tests = true;
                    pending_cfg_test = false;
                }
            } else if kw == "fn" {
                // Only treat as fn definition if not preceded by `dyn `, `impl `, `: `, `-> `, `(`, `,`
                // i.e., check next token is an identifier followed by `<` or `(`.
                let mut k = j;
                while k < n && bytes[k].is_ascii_whitespace() {
                    k += 1;
                }
                if k < n && is_ident_start(bytes[k]) {
                    let nstart = k;
                    while k < n && is_ident_cont(bytes[k]) {
                        k += 1;
                    }
                    let fn_name = &content[nstart..k];
                    let mut p = k;
                    while p < n && bytes[p].is_ascii_whitespace() {
                        p += 1;
                    }
                    if p < n && (bytes[p] == b'(' || bytes[p] == b'<') {
                        // Scan forward to `{` or `;` at paren/angle depth 0
                        let mut q = p;
                        let mut paren = 0usize;
                        let mut angle = 0usize;
                        let mut found_brace = None;
                        while q < n {
                            if let Some(next) = skip_rust_non_code(bytes, q) {
                                q = next;
                                continue;
                            }
                            match bytes[q] {
                                b'(' => paren += 1,
                                b')' => paren = paren.saturating_sub(1),
                                b'<' if paren == 0 => angle += 1,
                                b'>' if paren == 0 => {
                                    // ignore -> arrow
                                    if q > 0 && bytes[q - 1] == b'-' {
                                    } else {
                                        angle = angle.saturating_sub(1);
                                    }
                                }
                                b'{' if paren == 0 && angle == 0 => {
                                    found_brace = Some(q);
                                    break;
                                }
                                b';' if paren == 0 && angle == 0 => {
                                    break;
                                }
                                _ => {}
                            }
                            q += 1;
                        }

                        if let Some(open_b) = found_brace {
                            let close_b = find_matching_brace_rust(bytes, open_b);
                            let line_no = byte_to_line(start);
                            let leading = extract_leading_comments(&lines, line_no.saturating_sub(1));
                            let body = &content[open_b + 1..close_b];
                            let in_impl = !impl_depths.is_empty();
                            let in_test_mod = !test_mod_depths.is_empty() || pending_cfg_test;
                            pending_cfg_test = false;

                            if let Some((is_primary, addr)) = classify_sub_name(fn_name) {
                                let entry = sub_fns.entry(addr).or_default();
                                if is_primary {
                                    entry.crate_name = crate_name.to_string();
                                    entry.rel_file = rel_file.to_string();
                                    entry.line = line_no;
                                    entry.fn_name = fn_name.to_string();
                                    entry.primary_body = body.to_string();
                                    entry.leading_comments = leading;
                                    entry.has_todo = body_has_todo(body);
                                    entry.has_primary = true;
                                } else {
                                    if !entry.has_primary {
                                        entry.crate_name = crate_name.to_string();
                                        entry.rel_file = rel_file.to_string();
                                        entry.line = line_no;
                                    }
                                    entry.part_bodies.push(body.to_string());
                                }
                            } else if !manifest_fn_names.contains(fn_name) {
                                let mut ida_addrs = extract_ida_markers(&leading);
                                for a in extract_ida_markers(body) {
                                    if !ida_addrs.contains(&a) {
                                        ida_addrs.push(a);
                                    }
                                }
                                let inv = InventedFn {
                                    crate_name: crate_name.to_string(),
                                    rel_file: rel_file.to_string(),
                                    line: line_no,
                                    fn_name: fn_name.to_string(),
                                    in_impl,
                                    in_test_mod,
                                    ida_addrs: ida_addrs.clone(),
                                };
                                for a in &ida_addrs {
                                    ida_named_fns.entry(a.clone()).or_default().push(inv.clone());
                                }
                                invented_fns.push(inv);
                            }

                            // Advance past function body so nested closures/inner fns inside sub_* don't confuse outer depth
                            // Note: we skip past close_b for sub_* and sub_*_part*; for normal fns we also skip past close_b.
                            i = close_b + 1;
                            continue;
                        }
                    }
                }
            }
            i = j;
            continue;
        }
        i += 1;
    }
}

fn body_has_todo(body: &str) -> bool {
    let stripped = strip_comments_rust(body);
    stripped.contains("todo!(") || stripped.contains("unimplemented!(")
}

fn strip_comments_rust(src: &str) -> String {
    let bytes = src.as_bytes();
    let n = bytes.len();
    let mut out = String::with_capacity(n);
    let mut i = 0;
    while i < n {
        if i + 1 < n && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            while i < n && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if i + 1 < n && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            i += 2;
            let mut depth = 1usize;
            while i + 1 < n && depth > 0 {
                if bytes[i] == b'/' && bytes[i + 1] == b'*' {
                    depth += 1;
                    i += 2;
                } else if bytes[i] == b'*' && bytes[i + 1] == b'/' {
                    depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
            out.push(' ');
            continue;
        }
        if bytes[i] == b'"' {
            out.push('"');
            i += 1;
            while i < n {
                let c = bytes[i] as char;
                out.push(c);
                if bytes[i] == b'\\' && i + 1 < n {
                    i += 1;
                    out.push(bytes[i] as char);
                    i += 1;
                    continue;
                }
                if bytes[i] == b'"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            continue;
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    out
}

fn strip_comments_c(src: &str) -> String {
    let bytes = src.as_bytes();
    let n = bytes.len();
    let mut out = String::with_capacity(n);
    let mut i = 0;
    while i < n {
        if i + 1 < n && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            while i < n && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if i + 1 < n && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < n && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(n);
            out.push(' ');
            continue;
        }
        if bytes[i] == b'"' || bytes[i] == b'\'' {
            let quote = bytes[i];
            out.push(quote as char);
            i += 1;
            while i < n {
                out.push(bytes[i] as char);
                if bytes[i] == b'\\' && i + 1 < n {
                    i += 1;
                    out.push(bytes[i] as char);
                    i += 1;
                    continue;
                }
                if bytes[i] == quote {
                    i += 1;
                    break;
                }
                i += 1;
            }
            continue;
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    out
}

fn extract_outer_c_body(stripped: &str) -> &str {
    let bytes = stripped.as_bytes();
    let n = bytes.len();
    let mut i = 0;
    let mut first_open = None;
    while i < n {
        if bytes[i] == b'"' || bytes[i] == b'\'' {
            let q = bytes[i];
            i += 1;
            while i < n {
                if bytes[i] == b'\\' {
                    i += 2;
                } else if bytes[i] == q {
                    i += 1;
                    break;
                } else {
                    i += 1;
                }
            }
            continue;
        }
        if bytes[i] == b'{' {
            first_open = Some(i);
            break;
        }
        i += 1;
    }
    let open = match first_open {
        Some(o) => o,
        None => return stripped,
    };
    let mut depth = 0usize;
    let mut j = open;
    while j < n {
        if bytes[j] == b'"' || bytes[j] == b'\'' {
            let q = bytes[j];
            j += 1;
            while j < n {
                if bytes[j] == b'\\' {
                    j += 2;
                } else if bytes[j] == q {
                    j += 1;
                    break;
                } else {
                    j += 1;
                }
            }
            continue;
        }
        if bytes[j] == b'{' {
            depth += 1;
        } else if bytes[j] == b'}' {
            depth -= 1;
            if depth == 0 {
                return &stripped[open + 1..j];
            }
        }
        j += 1;
    }
    &stripped[open + 1..]
}

fn split_logical_stmts(body: &str) -> Vec<String> {
    let bytes = body.as_bytes();
    let n = bytes.len();
    let mut stmts = Vec::new();
    let mut cur = String::new();
    let mut paren = 0usize;
    let mut i = 0;
    while i < n {
        let b = bytes[i];
        if b == b'"' || b == b'\'' {
            let q = b;
            cur.push(q as char);
            i += 1;
            while i < n {
                cur.push(bytes[i] as char);
                if bytes[i] == b'\\' && i + 1 < n {
                    i += 1;
                    cur.push(bytes[i] as char);
                    i += 1;
                    continue;
                }
                if bytes[i] == q {
                    i += 1;
                    break;
                }
                i += 1;
            }
            continue;
        }
        if b == b'(' {
            paren += 1;
            cur.push('(');
            i += 1;
            continue;
        }
        if b == b')' {
            paren = paren.saturating_sub(1);
            cur.push(')');
            i += 1;
            continue;
        }
        if paren == 0 && (b == b';' || b == b'{' || b == b'}') {
            let trimmed = cur.trim();
            if !trimmed.is_empty() {
                stmts.push(trimmed.to_string());
            }
            cur.clear();
            i += 1;
            continue;
        }
        cur.push(b as char);
        i += 1;
    }
    let trimmed = cur.trim();
    if !trimmed.is_empty() {
        stmts.push(trimmed.to_string());
    }
    stmts
}

fn is_c_pure_var_decl(stmt: &str) -> bool {
    let s = stmt.trim();
    if s.is_empty() {
        return true;
    }
    // Labels like LABEL_9: or default:
    if s.ends_with(':') && !s.contains('(') && !s.contains('=') {
        return true;
    }
    if s.contains('=') || s.contains('(') {
        return false;
    }
    let first = s.split_whitespace().next().unwrap_or("");
    if matches!(
        first,
        "return" | "goto" | "break" | "continue" | "if" | "else" | "while" | "for" | "switch" | "do" | "case" | "default"
    ) {
        return false;
    }
    // Otherwise it's a pure declaration like "__int64 v3" or "unsigned __int64 v5" or "_BYTE v12[16]"
    true
}

fn is_c_non_call_ident(ident: &str) -> bool {
    matches!(
        ident,
        "if" | "else"
            | "while"
            | "for"
            | "switch"
            | "return"
            | "sizeof"
            | "typeof"
            | "defined"
            | "__attribute__"
            | "LODWORD"
            | "HIDWORD"
            | "LOWORD"
            | "HIWORD"
            | "LOBYTE"
            | "HIBYTE"
            | "SLODWORD"
            | "SHIDWORD"
            | "SLOWORD"
            | "SHIWORD"
            | "SLOBYTE"
            | "SHIBYTE"
            | "BYTE1"
            | "BYTE2"
            | "BYTE3"
            | "BYTE4"
            | "BYTE5"
            | "BYTE6"
            | "BYTE7"
            | "BYTE8"
            | "BYTE9"
            | "BYTE10"
            | "BYTE11"
            | "BYTE12"
            | "BYTE13"
            | "BYTE14"
            | "BYTE15"
            | "SBYTE1"
            | "SBYTE2"
            | "SBYTE3"
            | "SBYTE4"
            | "SBYTE5"
            | "SBYTE6"
            | "SBYTE7"
            | "WORD1"
            | "WORD2"
            | "WORD3"
            | "WORD4"
            | "WORD5"
            | "WORD6"
            | "WORD7"
            | "SWORD1"
            | "SWORD2"
            | "SWORD3"
            | "DWORD1"
            | "DWORD2"
            | "DWORD3"
            | "COERCE_FLOAT"
            | "COERCE_DOUBLE"
            | "COERCE_UNSIGNED_INT"
            | "COERCE_UNSIGNED_INT64"
            | "COERCE_INT"
            | "COERCE_INT64"
            | "MAKEWORD"
            | "MAKELONG"
            | "MAKEDWORD"
            | "MAKEQWORD"
            | "__PAIR__"
            | "__PAIR16__"
            | "__PAIR32__"
            | "__PAIR64__"
            | "__PAIR128__"
            | "__ROL1__"
            | "__ROL2__"
            | "__ROL4__"
            | "__ROL8__"
            | "__ROR1__"
            | "__ROR2__"
            | "__ROR4__"
            | "__ROR8__"
            | "__CFADD__"
            | "__OFADD__"
            | "__CFSUB__"
            | "__OFSUB__"
            | "__CFSHL__"
            | "__CFSHR__"
            | "_byteswap_ushort"
            | "_byteswap_ulong"
            | "_byteswap_uint64"
            | "CONTAINING_RECORD"
            | "MK_FP"
            | "ADJ"
            | "va_start"
            | "va_end"
            | "int"
            | "char"
            | "short"
            | "long"
            | "float"
            | "double"
            | "void"
            | "bool"
            | "unsigned"
            | "signed"
            | "struct"
            | "enum"
            | "union"
            | "size_t"
            | "ssize_t"
            | "int64_t"
            | "uint64_t"
            | "int32_t"
            | "uint32_t"
            | "int16_t"
            | "uint16_t"
            | "int8_t"
            | "uint8_t"
            | "uintptr_t"
            | "intptr_t"
    ) || ident.starts_with("_mm_")
        || ident.starts_with("_mm256_")
        || ident.starts_with("__int")
        || ident.starts_with("_QWORD")
        || ident.starts_with("_DWORD")
        || ident.starts_with("_WORD")
        || ident.starts_with("_BYTE")
        || ident.starts_with("_OWORD")
        || ident.starts_with("def_")
}

fn is_rust_non_call_ident(ident: &str) -> bool {
    matches!(
        ident,
        "if" | "else"
            | "while"
            | "for"
            | "match"
            | "loop"
            | "return"
            | "let"
            | "mut"
            | "Some"
            | "None"
            | "Ok"
            | "Err"
            | "Box"
            | "Vec"
            | "String"
            | "wrapping_add"
            | "wrapping_sub"
            | "wrapping_mul"
            | "wrapping_div"
            | "wrapping_rem"
            | "wrapping_neg"
            | "wrapping_shl"
            | "wrapping_shr"
            | "rotate_left"
            | "rotate_right"
            | "overflowing_add"
            | "overflowing_sub"
            | "saturating_add"
            | "saturating_sub"
            | "checked_add"
            | "checked_sub"
            | "to_bits"
            | "from_bits"
            | "to_le_bytes"
            | "from_le_bytes"
            | "to_be_bytes"
            | "from_be_bytes"
            | "swap_bytes"
            | "leading_zeros"
            | "trailing_zeros"
            | "count_ones"
            | "as_ptr"
            | "as_mut_ptr"
            | "into"
            | "from"
            | "clone"
            | "unwrap"
            | "expect"
            | "min"
            | "max"
            | "abs"
            | "sqrt"
            | "floor"
            | "ceil"
            | "round"
            | "clamp"
            | "is_nan"
            | "is_infinite"
            | "is_finite"
    )
}

fn normalize_call_name(ident: &str) -> String {
    if let Some(rest) = ident.strip_prefix("sub_") {
        if !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_hexdigit()) {
            let trimmed = rest.to_ascii_lowercase();
            let trimmed = trimmed.trim_start_matches('0');
            if trimmed.is_empty() {
                return "sub_0".to_string();
            }
            return format!("sub_{}", trimmed);
        }
    }
    ident.to_string()
}

fn parse_number_token(raw: &str, is_neg: bool) -> Option<Lit> {
    let cleaned: String = raw.chars().filter(|&c| c != '_').collect();
    let lower = cleaned.to_ascii_lowercase();

    // Hex integer
    if let Some(hex_body) = lower.strip_prefix("0x") {
        let digits: String = hex_body
            .chars()
            .take_while(|c| c.is_ascii_hexdigit())
            .collect();
        if digits.is_empty() {
            return None;
        }
        let val = u128::from_str_radix(&digits, 16).ok()?;
        let signed = if is_neg {
            -(val as i128)
        } else if val <= u64::MAX as u128 && val >= (i64::MAX as u128) + 1 {
            // Represent 64-bit two's complement negative constants consistently
            (val as u64 as i64) as i128
        } else {
            val as i128
        };
        return Some(Lit::Int(signed));
    }

    // Binary integer
    if let Some(bin_body) = lower.strip_prefix("0b") {
        let digits: String = bin_body
            .chars()
            .take_while(|&c| c == '0' || c == '1')
            .collect();
        if digits.is_empty() {
            return None;
        }
        let val = u128::from_str_radix(&digits, 2).ok()? as i128;
        return Some(Lit::Int(if is_neg { -val } else { val }));
    }

    // Strip Rust/C numeric suffixes for float/int parsing
    let num_part = strip_num_suffix(&lower);
    if num_part.contains('.') || num_part.contains('e') {
        let f: f64 = num_part.parse().ok()?;
        let f = if is_neg { -f } else { f };
        if f.is_nan() {
            return Some(Lit::Float("NaN".to_string()));
        }
        // Canonicalize -0.0 to 0.0
        let f = if f == 0.0 { 0.0 } else { f };
        return Some(Lit::Float(format!("{:.12e}", f)));
    }

    let val: u128 = num_part.parse().ok()?;
    let signed = if is_neg {
        -(val as i128)
    } else if val <= u64::MAX as u128 && val >= (i64::MAX as u128) + 1 {
        (val as u64 as i64) as i128
    } else {
        val as i128
    };
    Some(Lit::Int(signed))
}

fn strip_num_suffix(s: &str) -> &str {
    // Strip Rust suffixes: i8,i16,i32,i64,i128,isize,u8,u16,u32,u64,u128,usize,f32,f64
    // Strip C suffixes: ull, ll, ul, lu, u, l, f, ui64, i64
    for suf in [
        "isize", "usize", "i128", "u128", "ui64", "i64", "u64", "i32", "u32", "i16", "u16", "f64",
        "f32", "i8", "u8", "ull", "llu", "ll", "ul", "lu", "u", "l", "f",
    ] {
        if let Some(prefix) = s.strip_suffix(suf) {
            if !prefix.is_empty() && prefix.as_bytes()[prefix.len() - 1].is_ascii_digit() {
                return prefix;
            }
        }
    }
    s
}

fn unescape_string(inner: &str) -> String {
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(esc) = chars.next() {
                match esc {
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    '\\' => out.push('\\'),
                    '"' => out.push('"'),
                    '\'' => out.push('\''),
                    '0' => out.push('\0'),
                    other => {
                        out.push('\\');
                        out.push(other);
                    }
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn extract_lits_and_calls(stmt: &str, is_c: bool) -> (Vec<Lit>, Vec<String>, StmtKind) {
    let bytes = stmt.as_bytes();
    let n = bytes.len();
    let mut lits = Vec::new();
    let mut calls = Vec::new();
    let mut i = 0usize;
    let mut prev_non_ws: Option<u8> = None;

    let trimmed = stmt.trim();
    let mut kind = if trimmed.starts_with("return") {
        StmtKind::Return
    } else if trimmed.starts_with("if")
        || trimmed.starts_with("while")
        || trimmed.starts_with("for")
        || trimmed.starts_with("switch")
        || trimmed.starts_with("match")
    {
        StmtKind::Branch
    } else if trimmed.contains('=') {
        StmtKind::Assign
    } else {
        StmtKind::Other
    };

    while i < n {
        let b = bytes[i];
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        // String literal
        if b == b'"' {
            let start = i + 1;
            i += 1;
            while i < n {
                if bytes[i] == b'\\' && i + 1 < n {
                    i += 2;
                } else if bytes[i] == b'"' {
                    break;
                } else {
                    i += 1;
                }
            }
            let inner = &stmt[start..i.min(n)];
            lits.push(Lit::Str(unescape_string(inner)));
            if i < n {
                i += 1;
            }
            prev_non_ws = Some(b'"');
            continue;
        }
        // Char literal in C (e.g. 'x')
        if is_c && b == b'\'' {
            let mut j = i + 1;
            while j < n {
                if bytes[j] == b'\\' && j + 1 < n {
                    j += 2;
                } else if bytes[j] == b'\'' {
                    break;
                } else {
                    j += 1;
                }
            }
            if j > i + 1 && j < n {
                let ch_str = &stmt[i + 1..j];
                if ch_str.len() == 1 {
                    lits.push(Lit::Int(ch_str.as_bytes()[0] as i128));
                }
            }
            i = (j + 1).min(n);
            prev_non_ws = Some(b'\'');
            continue;
        }
        // Number literal (with optional unary minus)
        let unary_minus = b == b'-'
            && i + 1 < n
            && bytes[i + 1].is_ascii_digit()
            && !matches!(
                prev_non_ws,
                Some(b')') | Some(b']') | Some(b'"') | Some(b'\'')
            )
            && !prev_non_ws.map(is_ident_cont).unwrap_or(false);

        if b.is_ascii_digit() || unary_minus {
            let is_neg = unary_minus;
            let start = if is_neg { i + 1 } else { i };
            let mut j = start;
            if j + 1 < n && bytes[j] == b'0' && (bytes[j + 1] == b'x' || bytes[j + 1] == b'X' || bytes[j + 1] == b'b' || bytes[j + 1] == b'B') {
                j += 2;
                while j < n && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_') {
                    j += 1;
                }
            } else {
                while j < n && (bytes[j].is_ascii_digit() || bytes[j] == b'_') {
                    j += 1;
                }
                if j < n && bytes[j] == b'.' && (j + 1 >= n || bytes[j + 1] != b'.') && (j + 1 >= n || !bytes[j + 1].is_ascii_alphabetic()) {
                    j += 1;
                    while j < n && (bytes[j].is_ascii_digit() || bytes[j] == b'_') {
                        j += 1;
                    }
                }
                if j < n && (bytes[j] == b'e' || bytes[j] == b'E') {
                    let save = j;
                    j += 1;
                    if j < n && (bytes[j] == b'+' || bytes[j] == b'-') {
                        j += 1;
                    }
                    if j < n && bytes[j].is_ascii_digit() {
                        while j < n && (bytes[j].is_ascii_digit() || bytes[j] == b'_') {
                            j += 1;
                        }
                    } else {
                        j = save;
                    }
                }
                // Trailing type suffix
                while j < n && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_') {
                    j += 1;
                }
            }
            let raw = &stmt[start..j];
            if let Some(lit) = parse_number_token(raw, is_neg) {
                lits.push(lit);
            }
            i = j;
            prev_non_ws = Some(b'0');
            continue;
        }

        // Identifier (check for call)
        if is_ident_start(b) {
            let start = i;
            let mut j = i + 1;
            while j < n && is_ident_cont(bytes[j]) {
                j += 1;
            }
            let ident = &stmt[start..j];
            let mut k = j;
            while k < n && bytes[k].is_ascii_whitespace() {
                k += 1;
            }
            if k < n && bytes[k] == b'(' {
                // Skip Rust macros like panic!(...) or format!(...)
                let is_macro = j < n && bytes[j] == b'!';
                let is_part_helper = ident.starts_with("sub_") && ident.contains("_part");
                let is_c_loc_jmp = is_c && ident.starts_with("loc_");
                if !is_macro && !is_part_helper && !is_c_loc_jmp {
                    let skip = if is_c {
                        is_c_non_call_ident(ident)
                    } else {
                        is_rust_non_call_ident(ident)
                    };
                    if !skip {
                        calls.push(normalize_call_name(ident));
                        if kind == StmtKind::Other {
                            kind = StmtKind::Call;
                        }
                    }
                }
            }
            i = j;
            prev_non_ws = Some(b'a');
            continue;
        }

        prev_non_ws = Some(b);
        i += 1;
    }

    (lits, calls, kind)
}

fn analyze_c_file(path: &Path) -> Result<CFuncMetrics, String> {
    let raw = fs::read_to_string(path)
        .map_err(|e| format!("Failed to read C file {}: {}", path.display(), e))?;
    let stripped = strip_comments_c(&raw);
    let body = extract_outer_c_body(&stripped);
    let raw_stmts = split_logical_stmts(body);

    let mut metrics = CFuncMetrics::default();
    for s in raw_stmts {
        if is_c_pure_var_decl(&s) {
            continue;
        }
        let (lits, calls, kind) = extract_lits_and_calls(&s, true);
        for l in &lits {
            *metrics.literals.entry(l.clone()).or_insert(0) += 1;
        }
        for c in &calls {
            *metrics.calls.entry(c.clone()).or_insert(0) += 1;
        }
        metrics.stmts.push(CStmtInfo {
            literals: lits,
            calls,
            kind,
        });
    }
    Ok(metrics)
}

fn is_cfg_boilerplate_stmt(s: &str) -> bool {
    let t = s.trim();
    if t.is_empty() {
        return true;
    }
    if t.starts_with("let mut _pc")
        || t.starts_with("let mut _steps")
        || t.starts_with("let mut l = Locals")
        || t.starts_with("_steps = _steps.wrapping_add")
        || t.starts_with("if _steps >")
        || t.starts_with("break 'cfg")
        || t.starts_with("'cfg: loop")
        || t.starts_with("match _pc")
        || t.starts_with("match pc")
        || t.starts_with("match next")
        || t.starts_with("let next = match _pc")
        || t.starts_with("Some(n) => _pc = n")
        || t.starts_with("None => break")
        || t.starts_with("_ => break")
        || t.starts_with("_ => None")
        || t == "return None"
        || t == "return"
    {
        return true;
    }
    // Pure zero-initialized local var declaration: `let mut v10: i64 = 0_i64`
    if t.starts_with("let mut ") && (t.ends_with("= 0_i64") || t.ends_with("= 0_u64") || t.ends_with("= 0_i32") || t.ends_with("= 0_u32") || t.ends_with("= 0_i16") || t.ends_with("= 0_u16") || t.ends_with("= 0_i8") || t.ends_with("= 0_u8") || t.ends_with("= 0_i128") || t.ends_with("= 0_u128") || t.ends_with("= 0.0_f64") || t.ends_with("= 0.0_f32") || t.ends_with("= false") || t.ends_with("= 0")) {
        return true;
    }
    // Match arm header like `40 =>` or `0 => sub_be9b00_part0(&mut l, _pc),`
    if let Some((lhs, rhs)) = t.split_once("=>") {
        let lhs_t = lhs.trim();
        let rhs_t = rhs.trim();
        if lhs_t.bytes().all(|b| b.is_ascii_digit()) && (rhs_t.is_empty() || rhs_t.contains("_part")) {
            return true;
        }
    }
    // Pure block jump: `_pc = 11` or `return Some(93)`
    if let Some(rest) = t.strip_prefix("_pc = ") {
        if rest.trim().bytes().all(|b| b.is_ascii_digit()) {
            return true;
        }
    }
    if let Some(rest) = t.strip_prefix("return Some(").and_then(|r| r.strip_suffix(')')) {
        if rest.trim().bytes().all(|b| b.is_ascii_digit()) {
            return true;
        }
    }
    false
}

/// Normalize CFG branch lines like `_pc = if <cond> { N1 } else { N2 };` or
/// `return Some(if <cond> { N1 } else { N2 });` BEFORE splitting on `{`/`}` so
/// block target IDs N1/N2 do not leak as standalone numeric literals.
fn preclean_rust_cfg_lines(stripped: &str) -> String {
    let mut out = String::with_capacity(stripped.len());
    for line in stripped.lines() {
        let t = line.trim();
        let mut replaced = false;
        for prefix in ["_pc = if ", "return Some(if "] {
            if let Some(rest) = t.strip_prefix(prefix) {
                if let Some(brace_pos) = rest.find('{') {
                    out.push_str("if ");
                    out.push_str(rest[..brace_pos].trim());
                    out.push_str(";\n");
                    replaced = true;
                    break;
                }
            }
        }
        if !replaced {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

fn scan_rust_smells(body: &str, idents_out: &mut BTreeSet<String>, todo_comments: &mut usize) {
    for line in body.lines() {
        if let Some(pos) = line.find("//") {
            let comment = line[pos + 2..].to_ascii_uppercase();
            if comment.contains("TODO") || comment.contains("FIXME") {
                *todo_comments += 1;
            }
        }
    }
    let stripped = strip_comments_rust(body);
    let bytes = stripped.as_bytes();
    let n = bytes.len();
    let mut i = 0;
    while i < n {
        if bytes[i] == b'"' {
            i += 1;
            while i < n {
                if bytes[i] == b'\\' && i + 1 < n {
                    i += 2;
                } else if bytes[i] == b'"' {
                    i += 1;
                    break;
                } else {
                    i += 1;
                }
            }
            continue;
        }
        if is_ident_start(bytes[i]) {
            let start = i;
            i += 1;
            while i < n && is_ident_cont(bytes[i]) {
                i += 1;
            }
            let ident = &stripped[start..i];
            let lower = ident.to_ascii_lowercase();
            if lower.starts_with("fake_")
                || lower.starts_with("dummy_")
                || lower.starts_with("placeholder")
                || lower.starts_with("todo_")
                || lower.starts_with("mock_")
                || lower.starts_with("stub_")
                || lower.contains("placeholder")
            {
                idents_out.insert(ident.to_string());
            }
            continue;
        }
        i += 1;
    }
}

fn analyze_rust_sub(rfn: &RustSubFn) -> RustFuncMetrics {
    let mut metrics = RustFuncMetrics {
        stmts: 0,
        c_annotated_lines: 0,
        literals: BTreeMap::new(),
        calls: BTreeMap::new(),
        stmt_kinds: BTreeSet::new(),
        smell_invented_idents: BTreeSet::new(),
        smell_todo_comments: 0,
    };

    let mut bodies: Vec<&str> = Vec::with_capacity(1 + rfn.part_bodies.len());
    bodies.push(&rfn.primary_body);
    for pb in &rfn.part_bodies {
        bodies.push(pb);
    }

    let mut exec_stmts = 0usize;
    for body in bodies {
        for line in body.lines() {
            if line.trim_start().starts_with("// C:") {
                metrics.c_annotated_lines += 1;
            }
        }
        scan_rust_smells(body, &mut metrics.smell_invented_idents, &mut metrics.smell_todo_comments);

        let stripped = strip_comments_rust(body);
        let precleaned = preclean_rust_cfg_lines(&stripped);
        let raw_stmts = split_logical_stmts(&precleaned);
        for rs in raw_stmts {
            if is_cfg_boilerplate_stmt(&rs) {
                continue;
            }
            let cleaned = rs.trim();
            if cleaned.is_empty() || is_cfg_boilerplate_stmt(cleaned) {
                continue;
            }
            // Skip pure struct field initializer lines inside Locals struct literal (e.g. `v10: 0_i64,`)
            if cleaned.contains(": 0_") && cleaned.contains(',') && !cleaned.contains('(') && !cleaned.contains('=') {
                continue;
            }
            exec_stmts += 1;
            let (lits, calls, kind) = extract_lits_and_calls(cleaned, false);
            metrics.stmt_kinds.insert(kind);
            for l in lits {
                *metrics.literals.entry(l).or_insert(0) += 1;
            }
            for c in calls {
                *metrics.calls.entry(c).or_insert(0) += 1;
            }
        }
    }

    metrics.stmts = if metrics.c_annotated_lines > 0 {
        metrics.c_annotated_lines
    } else {
        exec_stmts
    };
    metrics
}

fn multiset_overlap<K: Ord>(a: &BTreeMap<K, usize>, b: &BTreeMap<K, usize>) -> (usize, usize) {
    let mut total_a = 0usize;
    let mut matched = 0usize;
    for (k, &ca) in a {
        total_a += ca;
        if let Some(&cb) = b.get(k) {
            matched += ca.min(cb);
        }
    }
    (matched, total_a)
}

fn verify_row(
    row: &ManifestRow,
    sub_fns: &BTreeMap<String, RustSubFn>,
    ida_named_fns: &BTreeMap<String, Vec<InventedFn>>,
    linebyline_addrs: &BTreeSet<String>,
) -> RowResult {
    let rfn = sub_fns.get(&row.addr);
    let named_refs = ida_named_fns.get(&row.addr);

    let (rust_file, rust_line) = if let Some(r) = rfn {
        (r.rel_file.clone(), r.line)
    } else if let Some(nrefs) = named_refs.and_then(|v| v.first()) {
        (nrefs.rel_file.clone(), nrefs.line)
    } else {
        (String::new(), 0)
    };

    // Handle THUNK rows
    if row.manifest_status == "thunk" {
        let has_shim = rfn.map(|r| r.has_primary && !r.has_todo).unwrap_or(false);
        let documented = linebyline_addrs.contains(&row.addr);
        let strict_ok = has_shim || documented;
        let notes = if has_shim {
            "legit_thunk_shim".to_string()
        } else if documented {
            "documented_thunk".to_string()
        } else if rfn.map(|r| r.has_todo).unwrap_or(false) {
            "unverified_thunk: todo!() stub remains".to_string()
        } else {
            "unverified_thunk: missing Rust shim".to_string()
        };
        return RowResult {
            row: row.clone(),
            status: VerifyStatus::Thunk,
            strict_ok,
            rust_file,
            rust_line,
            c_stmts: 0,
            rust_stmts: 0,
            literal_match: 1.0,
            call_match: 1.0,
            coverage: 1.0,
            missing_lits: Vec::new(),
            missing_calls: Vec::new(),
            extra_num_lits: Vec::new(),
            smell_idents: Vec::new(),
            smell_todos: 0,
            notes,
        };
    }

    // Handle UNMAPPED rows
    if row.manifest_status == "unmapped_code" {
        let documented = linebyline_addrs.contains(&row.addr);
        let has_impl = rfn.map(|r| r.has_primary && !r.has_todo).unwrap_or(false);
        let notes = if documented {
            "documented_in_IDA-LINEBYLINE.md".to_string()
        } else if has_impl {
            "undocumented_in_IDA-LINEBYLINE.md (has lifted Rust body)".to_string()
        } else {
            "undocumented_in_IDA-LINEBYLINE.md".to_string()
        };
        return RowResult {
            row: row.clone(),
            status: VerifyStatus::Unmapped,
            strict_ok: documented,
            rust_file,
            rust_line,
            c_stmts: 0,
            rust_stmts: 0,
            literal_match: 1.0,
            call_match: 1.0,
            coverage: 1.0,
            missing_lits: Vec::new(),
            missing_calls: Vec::new(),
            extra_num_lits: Vec::new(),
            smell_idents: Vec::new(),
            smell_todos: 0,
            notes,
        };
    }

    // Parse C ground truth
    let c_metrics = if !row.c_path.is_empty() && Path::new(&row.c_path).exists() {
        analyze_c_file(Path::new(&row.c_path)).unwrap_or_default()
    } else {
        CFuncMetrics::default()
    };

    // Check MISSING / STUB_TODO
    let rfn = match rfn {
        Some(r) if r.has_primary => r,
        _ => {
            let mut notes = "no fn sub_<addr> found in crates/".to_string();
            if let Some(nrefs) = named_refs {
                let names: Vec<String> = nrefs.iter().map(|x| format!("{} ({}:{})", x.fn_name, x.rel_file, x.line)).collect();
                notes.push_str(&format!("; named IDA ref: {}", names.join(", ")));
            }
            return RowResult {
                row: row.clone(),
                status: VerifyStatus::Missing,
                strict_ok: false,
                rust_file,
                rust_line,
                c_stmts: c_metrics.stmts.len(),
                rust_stmts: 0,
                literal_match: 0.0,
                call_match: 0.0,
                coverage: 0.0,
                missing_lits: format_missing_lits(&c_metrics.literals, &BTreeMap::new()),
                missing_calls: format_missing_calls(&c_metrics.calls, &BTreeMap::new()),
                extra_num_lits: Vec::new(),
                smell_idents: Vec::new(),
                smell_todos: 0,
                notes,
            };
        }
    };

    if rfn.has_todo {
        let mut notes = "todo!() stub remains".to_string();
        if let Some(nrefs) = named_refs {
            let names: Vec<String> = nrefs.iter().map(|x| format!("{} ({}:{})", x.fn_name, x.rel_file, x.line)).collect();
            notes.push_str(&format!("; named IDA ref: {}", names.join(", ")));
        }
        return RowResult {
            row: row.clone(),
            status: VerifyStatus::StubTodo,
            strict_ok: false,
            rust_file,
            rust_line,
            c_stmts: c_metrics.stmts.len(),
            rust_stmts: 0,
            literal_match: 0.0,
            call_match: 0.0,
            coverage: 0.0,
            missing_lits: format_missing_lits(&c_metrics.literals, &BTreeMap::new()),
            missing_calls: format_missing_calls(&c_metrics.calls, &BTreeMap::new()),
            extra_num_lits: Vec::new(),
            smell_idents: Vec::new(),
            smell_todos: 0,
            notes,
        };
    }

    // Compare C and Rust metrics
    let r_metrics = analyze_rust_sub(rfn);
    let (lit_matched, lit_total) = multiset_overlap(&c_metrics.literals, &r_metrics.literals);
    let literal_match = if lit_total == 0 {
        1.0
    } else {
        lit_matched as f64 / lit_total as f64
    };

    let (call_matched, call_total) = multiset_overlap(&c_metrics.calls, &r_metrics.calls);
    let call_match = if call_total == 0 {
        1.0
    } else {
        call_matched as f64 / call_total as f64
    };

    // Statement coverage
    let mut covered = 0usize;
    let mut rem_lits = r_metrics.literals.clone();
    let mut rem_calls = r_metrics.calls.clone();
    for cs in &c_metrics.stmts {
        if cs.literals.is_empty() && cs.calls.is_empty() {
            if r_metrics.stmts > 0
                && (r_metrics.stmt_kinds.contains(&cs.kind) || !r_metrics.stmt_kinds.is_empty())
            {
                covered += 1;
            }
        } else {
            let mut ok = true;
            for l in &cs.literals {
                if rem_lits.get(l).copied().unwrap_or(0) == 0 {
                    ok = false;
                    break;
                }
            }
            if ok {
                for c in &cs.calls {
                    if rem_calls.get(c).copied().unwrap_or(0) == 0 {
                        ok = false;
                        break;
                    }
                }
            }
            if ok {
                for l in &cs.literals {
                    if let Some(v) = rem_lits.get_mut(l) {
                        *v -= 1;
                    }
                }
                for c in &cs.calls {
                    if let Some(v) = rem_calls.get_mut(c) {
                        *v -= 1;
                    }
                }
                covered += 1;
            }
        }
    }
    let coverage = if c_metrics.stmts.is_empty() {
        1.0
    } else {
        covered as f64 / c_metrics.stmts.len() as f64
    };

    let missing_lits = format_missing_lits(&c_metrics.literals, &r_metrics.literals);
    let missing_calls = format_missing_calls(&c_metrics.calls, &r_metrics.calls);

    // Extra hardcoded numeric literals in Rust with no matching C literal (excluding 0 and 1 which come from CFG/bool lowering)
    let mut extra_num_lits = Vec::new();
    for (lit, &rc) in &r_metrics.literals {
        let cc = c_metrics.literals.get(lit).copied().unwrap_or(0);
        if rc > cc {
            match lit {
                Lit::Int(0) | Lit::Int(1) => {}
                Lit::Int(_) | Lit::Float(_) => {
                    extra_num_lits.push(format!("{}(+{})", lit.display(), rc - cc));
                }
                Lit::Str(_) => {}
            }
        }
    }

    let truncated_c = c_metrics.stmts.is_empty() && row.size > 32;
    let stub_markers = detect_stub_markers(rfn, r_metrics.stmts);
    let is_1to1 = !truncated_c
        && stub_markers.is_empty()
        && lit_matched == lit_total
        && call_matched == call_total
        && coverage >= 0.9;
    let status = if !stub_markers.is_empty() {
        VerifyStatus::Stubbed
    } else if is_1to1 {
        VerifyStatus::Ported1To1
    } else {
        VerifyStatus::PortedPartial
    };

    let mut note_parts = Vec::new();
    if !stub_markers.is_empty() {
        note_parts.push(format!("stub_markers=[{}]", stub_markers.join(", ")));
    }
    if truncated_c {
        note_parts.push("truncated_c_dump (0 executable C stmts)".to_string());
    }
    if row.manifest_status == "disasm_fallback" {
        note_parts.push("disasm_fallback".to_string());
    }
    if !missing_calls.is_empty() {
        let sample: Vec<&str> = missing_calls.iter().take(6).map(|s| s.as_str()).collect();
        let more = if missing_calls.len() > 6 {
            format!(" (+{} more)", missing_calls.len() - 6)
        } else {
            String::new()
        };
        note_parts.push(format!("missing_calls=[{}]{}", sample.join(", "), more));
    }
    if !missing_lits.is_empty() {
        let sample: Vec<&str> = missing_lits.iter().take(6).map(|s| s.as_str()).collect();
        let more = if missing_lits.len() > 6 {
            format!(" (+{} more)", missing_lits.len() - 6)
        } else {
            String::new()
        };
        note_parts.push(format!("missing_lits=[{}]{}", sample.join(", "), more));
    }
    if !extra_num_lits.is_empty() {
        let sample: Vec<&str> = extra_num_lits.iter().take(4).map(|s| s.as_str()).collect();
        note_parts.push(format!("extra_rust_lits=[{}]", sample.join(", ")));
    }
    if !r_metrics.smell_invented_idents.is_empty() {
        let sample: Vec<&str> = r_metrics.smell_invented_idents.iter().take(4).map(|s| s.as_str()).collect();
        note_parts.push(format!("invented_idents=[{}]", sample.join(", ")));
    }
    if r_metrics.smell_todo_comments > 0 {
        note_parts.push(format!("todo_comments={}", r_metrics.smell_todo_comments));
    }

    RowResult {
        row: row.clone(),
        status,
        strict_ok: is_1to1,
        rust_file,
        rust_line,
        c_stmts: c_metrics.stmts.len(),
        rust_stmts: r_metrics.stmts,
        literal_match,
        call_match,
        coverage,
        missing_lits,
        missing_calls,
        extra_num_lits,
        smell_idents: r_metrics.smell_invented_idents.into_iter().collect(),
        smell_todos: r_metrics.smell_todo_comments,
        notes: note_parts.join("; "),
    }
}

fn has_commented_sub_call(line: &str) -> bool {
    let mut rest = line;
    while let Some(idx) = rest.find("sub_") {
        let after = &rest[idx + 4..];
        let hex_len = after.bytes().take_while(|b| b.is_ascii_hexdigit()).count();
        if hex_len >= 4 && after.as_bytes().get(hex_len) == Some(&b'(') {
            return true;
        }
        rest = after;
    }
    false
}

/// Detect mechanical transpile placeholders that disqualify a function from `PORTED_1TO1`.
fn detect_stub_markers(rfn: &RustSubFn, rust_stmts: usize) -> Vec<String> {
    let mut markers = Vec::new();
    let mut has_xor = false;
    let mut has_discarded_write = false;
    let mut has_unrecovered_variant = false;
    let mut has_dead_const_branch = false;
    let mut has_commented_call = false;

    for body in std::iter::once(&rfn.primary_body).chain(rfn.part_bodies.iter()) {
        if body.contains("_a: &[i64]| -> i64") || body.contains("_r ^= v") {
            has_xor = true;
        }
        if body.contains("/* unrecovered variant") {
            has_unrecovered_variant = true;
        }
        if body.contains("(0_i64 & ") || body.contains("((0_i64 & ") {
            has_dead_const_branch = true;
        }
        for line in body.lines() {
            let t = line.trim();
            if t.starts_with("let _ = (") || t.contains("{ let _ = (") {
                has_discarded_write = true;
            }
            if t.starts_with("//")
                && (t.contains("function_")
                    || t.contains("__asm_")
                    || t.contains("*(int")
                    || t.contains("*(uint")
                    || t.contains("*(float")
                    || t.contains("*(double")
                    || t.starts_with("// *")
                    || has_commented_sub_call(t))
            {
                has_commented_call = true;
            }
        }
    }

    if has_xor {
        markers.push("xor_stub_closure".to_string());
    }
    if has_discarded_write {
        markers.push("discarded_write".to_string());
    }
    if has_unrecovered_variant {
        markers.push("unrecovered_variant".to_string());
    }
    if rust_stmts == 0 {
        markers.push("empty_body".to_string());
    }
    if has_dead_const_branch {
        markers.push("dead_const_branch".to_string());
    }
    if has_commented_call {
        markers.push("commented_c_call".to_string());
    }
    markers
}

fn format_missing_lits(c_lits: &BTreeMap<Lit, usize>, r_lits: &BTreeMap<Lit, usize>) -> Vec<String> {
    let mut out = Vec::new();
    for (lit, &cc) in c_lits {
        let rc = r_lits.get(lit).copied().unwrap_or(0);
        if cc > rc {
            let diff = cc - rc;
            if diff > 1 {
                out.push(format!("{}x{}", lit.display(), diff));
            } else {
                out.push(lit.display());
            }
        }
    }
    out
}

fn format_missing_calls(c_calls: &BTreeMap<String, usize>, r_calls: &BTreeMap<String, usize>) -> Vec<String> {
    let mut out = Vec::new();
    for (call, &cc) in c_calls {
        let rc = r_calls.get(call).copied().unwrap_or(0);
        if cc > rc {
            let diff = cc - rc;
            if diff > 1 {
                out.push(format!("{}x{}", call, diff));
            } else {
                out.push(call.clone());
            }
        }
    }
    out
}

fn write_tsv(path: &Path, results: &[RowResult]) -> Result<(), String> {
    let mut out = String::with_capacity(results.len() * 160);
    out.push_str("addr\tcrate\tmodule\tfn\tsource_file\tline\tsize\tstatus\trust_file\trust_line\tc_stmts\trust_stmts\tliteral_match\tcall_match\tcoverage\tnotes\n");
    for r in results {
        let clean_notes = r.notes.replace('\t', " ").replace('\n', " ");
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.4}\t{:.4}\t{:.4}\t{}",
            r.row.addr,
            r.row.crate_name,
            r.row.module,
            r.row.fn_name,
            r.row.source_file,
            r.row.line,
            r.row.size,
            r.status.as_str(),
            r.rust_file,
            r.rust_line,
            r.c_stmts,
            r.rust_stmts,
            r.literal_match,
            r.call_match,
            r.coverage,
            clean_notes
        );
    }
    fs::write(path, out).map_err(|e| format!("Failed to write {}: {}", path.display(), e))
}

#[derive(Default)]
struct CrateSummary {
    total: usize,
    ported_1to1: usize,
    ported_partial: usize,
    stubbed: usize,
    missing: usize,
    stub_todo: usize,
    thunk: usize,
    thunk_legit: usize,
    unmapped: usize,
    unmapped_doc: usize,
    invented_fns: usize,
    invented_prod_fns: usize,
}

fn write_md(
    path: &Path,
    results: &[RowResult],
    invented_fns: &[InventedFn],
) -> Result<(), String> {
    let mut per_crate: BTreeMap<String, CrateSummary> = BTreeMap::new();
    let mut total = CrateSummary::default();

    for r in results {
        let e = per_crate.entry(r.row.crate_name.clone()).or_default();
        e.total += 1;
        total.total += 1;
        match r.status {
            VerifyStatus::Ported1To1 => {
                e.ported_1to1 += 1;
                total.ported_1to1 += 1;
            }
            VerifyStatus::PortedPartial => {
                e.ported_partial += 1;
                total.ported_partial += 1;
            }
            VerifyStatus::Stubbed => {
                e.stubbed += 1;
                total.stubbed += 1;
            }
            VerifyStatus::Missing => {
                e.missing += 1;
                total.missing += 1;
            }
            VerifyStatus::StubTodo => {
                e.stub_todo += 1;
                total.stub_todo += 1;
            }
            VerifyStatus::Thunk => {
                e.thunk += 1;
                total.thunk += 1;
                if r.strict_ok {
                    e.thunk_legit += 1;
                    total.thunk_legit += 1;
                }
            }
            VerifyStatus::Unmapped => {
                e.unmapped += 1;
                total.unmapped += 1;
                if r.strict_ok {
                    e.unmapped_doc += 1;
                    total.unmapped_doc += 1;
                }
            }
        }
    }

    for inv in invented_fns {
        let e = per_crate.entry(inv.crate_name.clone()).or_default();
        e.invented_fns += 1;
        total.invented_fns += 1;
        if !inv.in_test_mod {
            e.invented_prod_fns += 1;
            total.invented_prod_fns += 1;
        }
    }

    let mut md = String::with_capacity(256 * 1024);
    md.push_str("# Krunker-rs 1:1 Verification Report\n\n");
    md.push_str("Generated by `_tools/verify_1to1.rs` against `_meta/ida-playable/MANIFEST.tsv` and `crates/*/src/**`.\n\n");

    md.push_str("## Per-crate summary\n\n");
    md.push_str("| Crate | Total | PORTED_1TO1 | PORTED_PARTIAL | STUBBED | MISSING | STUB_TODO | THUNK | UNMAPPED | INVENTED_MODULE_FN (prod/all) |\n");
    md.push_str("| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n");
    for (cname, s) in &per_crate {
        let _ = writeln!(
            md,
            "| `{}` | {} | {} | {} | {} | {} | {} | {} ({} ok) | {} ({} doc) | {} / {} |",
            cname,
            s.total,
            s.ported_1to1,
            s.ported_partial,
            s.stubbed,
            s.missing,
            s.stub_todo,
            s.thunk,
            s.thunk_legit,
            s.unmapped,
            s.unmapped_doc,
            s.invented_prod_fns,
            s.invented_fns
        );
    }
    let _ = writeln!(
        md,
        "| **Total** | **{}** | **{}** | **{}** | **{}** | **{}** | **{}** | **{} ({} ok)** | **{} ({} doc)** | **{} / {}** |\n",
        total.total,
        total.ported_1to1,
        total.ported_partial,
        total.stubbed,
        total.missing,
        total.stub_todo,
        total.thunk,
        total.thunk_legit,
        total.unmapped,
        total.unmapped_doc,
        total.invented_prod_fns,
        total.invented_fns
    );

    // Top 20 highest-impact fidelity gaps (sorted by binary size desc among non-strict_ok rows)
    let mut gaps: Vec<&RowResult> = results.iter().filter(|r| !r.strict_ok).collect();
    gaps.sort_by(|a, b| b.row.size.cmp(&a.row.size).then_with(|| a.row.addr.cmp(&b.row.addr)));

    md.push_str("## Top 20 highest-impact fidelity gaps (by binary size)\n\n");
    md.push_str("| # | Crate | Addr | Fn | Size (B) | Status | Lit% | Call% | Cov% | Rust file | Missing summary |\n");
    md.push_str("| ---: | --- | --- | --- | ---: | --- | ---: | ---: | ---: | --- | --- |\n");
    for (idx, g) in gaps.iter().take(20).enumerate() {
        let rloc = if g.rust_file.is_empty() {
            "-".to_string()
        } else {
            format!("{}:{}", g.rust_file, g.rust_line)
        };
        let short_notes: String = g.notes.chars().take(120).collect();
        let _ = writeln!(
            md,
            "| {} | `{}` | `{}` | `{}` | {} | `{}` | {:.1}% | {:.1}% | {:.1}% | `{}` | {} |",
            idx + 1,
            g.row.crate_name,
            g.row.addr,
            g.row.fn_name,
            g.row.size,
            g.status.as_str(),
            g.literal_match * 100.0,
            g.call_match * 100.0,
            g.coverage * 100.0,
            rloc,
            short_notes.replace('|', "\\|")
        );
    }
    md.push('\n');

    // INVENTED_MODULE_FN full list
    let _ = writeln!(
        md,
        "## INVENTED_MODULE_FN ({} total: {} non-test, {} in tests)\n",
        invented_fns.len(),
        total.invented_prod_fns,
        invented_fns.len().saturating_sub(total.invented_prod_fns)
    );
    md.push_str("Every Rust `fn` in `crates/*/src/**` whose name does not appear in `MANIFEST.tsv` and is not `sub_<hex>` (or `sub_<hex>_part<N>`).\n\n");
    md.push_str("| Crate | File:Line | Function | Kind | IDA Annotation |\n");
    md.push_str("| --- | --- | --- | --- | --- |\n");
    for inv in invented_fns {
        let kind = match (inv.in_test_mod, inv.in_impl) {
            (true, _) => "test",
            (false, true) => "impl_method",
            (false, false) => "free_fn",
        };
        let ida = if inv.ida_addrs.is_empty() {
            "-".to_string()
        } else {
            inv.ida_addrs.join(", ")
        };
        let _ = writeln!(
            md,
            "| `{}` | `{}:{}` | `{}` | {} | {} |",
            inv.crate_name, inv.rel_file, inv.line, inv.fn_name, kind, ida
        );
    }
    md.push('\n');

    // INVENTED-CODE smells in sub_* functions
    let smell_rows: Vec<&RowResult> = results
        .iter()
        .filter(|r| !r.extra_num_lits.is_empty() || !r.smell_idents.is_empty() || r.smell_todos > 0)
        .collect();
    let _ = writeln!(
        md,
        "## INVENTED-CODE smells in `sub_*` functions ({} functions flagged)\n",
        smell_rows.len()
    );
    if smell_rows.is_empty() {
        md.push_str("None detected.\n\n");
    } else {
        md.push_str("| Crate | Addr | File:Line | Extra numeric literals | Invented idents | TODO comments |\n");
        md.push_str("| --- | --- | --- | --- | --- | ---: |\n");
        for r in &smell_rows {
            let ex: Vec<&str> = r.extra_num_lits.iter().take(8).map(|s| s.as_str()).collect();
            let ex_str = if r.extra_num_lits.len() > 8 {
                format!("{} (+{} more)", ex.join(", "), r.extra_num_lits.len() - 8)
            } else if ex.is_empty() {
                "-".to_string()
            } else {
                ex.join(", ")
            };
            let id_str = if r.smell_idents.is_empty() {
                "-".to_string()
            } else {
                r.smell_idents.join(", ")
            };
            let _ = writeln!(
                md,
                "| `{}` | `{}` | `{}:{}` | {} | {} | {} |",
                r.row.crate_name,
                r.row.addr,
                r.rust_file,
                r.rust_line,
                ex_str.replace('|', "\\|"),
                id_str.replace('|', "\\|"),
                r.smell_todos
            );
        }
        md.push('\n');
    }

    // Actionable work list grouped by crate
    md.push_str("## Actionable work list by crate\n\n");
    let mut by_crate_gaps: BTreeMap<String, Vec<&RowResult>> = BTreeMap::new();
    for r in results {
        if !r.strict_ok {
            by_crate_gaps
                .entry(r.row.crate_name.clone())
                .or_default()
                .push(r);
        }
    }
    let mut by_crate_inv: BTreeMap<String, Vec<&InventedFn>> = BTreeMap::new();
    for inv in invented_fns {
        by_crate_inv
            .entry(inv.crate_name.clone())
            .or_default()
            .push(inv);
    }

    let mut all_crates: BTreeSet<String> = BTreeSet::new();
    for k in by_crate_gaps.keys() {
        all_crates.insert(k.clone());
    }
    for k in by_crate_inv.keys() {
        all_crates.insert(k.clone());
    }

    for cname in all_crates {
        let cgaps = by_crate_gaps.get(&cname).map(|v| v.as_slice()).unwrap_or(&[]);
        let cinv = by_crate_inv.get(&cname).map(|v| v.as_slice()).unwrap_or(&[]);
        let _ = writeln!(
            md,
            "### `{}` ({} non-1:1 manifest rows, {} INVENTED_MODULE_FN)\n",
            cname,
            cgaps.len(),
            cinv.len()
        );
        for r in cgaps {
            let file_loc = if r.rust_file.is_empty() {
                r.row.source_file.clone()
            } else {
                format!("{}:{}", r.rust_file, r.rust_line)
            };
            let mut fix_parts = Vec::new();
            match r.status {
                VerifyStatus::Missing => {
                    fix_parts.push(format!("port `{}` from `{}`", r.row.fn_name, r.row.c_path));
                }
                VerifyStatus::StubTodo => {
                    fix_parts.push(format!("replace `todo!()` with 1:1 port from `{}`", r.row.c_path));
                }
                VerifyStatus::Thunk => {
                    fix_parts.push("add tail-call shim or document thunk in `_meta/IDA-LINEBYLINE.md`".to_string());
                }
                VerifyStatus::Unmapped => {
                    fix_parts.push("document unmapped address (data vs code-in-other-fn) in `_meta/IDA-LINEBYLINE.md`".to_string());
                }
                VerifyStatus::Stubbed => {
                    fix_parts.push(format!("replace stubbed/mechanical transpile markers with real Rust port from `{}`", r.row.c_path));
                }
                VerifyStatus::PortedPartial => {
                    if !r.missing_calls.is_empty() {
                        let s: Vec<&str> = r.missing_calls.iter().take(10).map(|x| x.as_str()).collect();
                        let more = if r.missing_calls.len() > 10 {
                            format!(" (+{} more)", r.missing_calls.len() - 10)
                        } else {
                            String::new()
                        };
                        fix_parts.push(format!("restore missing calls: `{}`{}", s.join("`, `"), more));
                    }
                    if !r.missing_lits.is_empty() {
                        let s: Vec<&str> = r.missing_lits.iter().take(10).map(|x| x.as_str()).collect();
                        let more = if r.missing_lits.len() > 10 {
                            format!(" (+{} more)", r.missing_lits.len() - 10)
                        } else {
                            String::new()
                        };
                        fix_parts.push(format!("restore missing literals: `{}`{}", s.join("`, `"), more));
                    }
                    if r.coverage < 0.9 {
                        fix_parts.push(format!("raise statement coverage ({:.1}% -> >=90%)", r.coverage * 100.0));
                    }
                }
                VerifyStatus::Ported1To1 => {}
            }
            let _ = writeln!(
                md,
                "- `[{}]` `{}` `{}` (`{}` | {} B | lit={:.0}% call={:.0}% cov={:.0}%): {}",
                r.status.as_str(),
                r.row.addr,
                r.row.fn_name,
                file_loc,
                r.row.size,
                r.literal_match * 100.0,
                r.call_match * 100.0,
                r.coverage * 100.0,
                fix_parts.join("; ")
            );
        }
        if !cinv.is_empty() {
            let _ = writeln!(md, "- `INVENTED_MODULE_FN` ({} entries to replace/bind to `sub_*` or remove):", cinv.len());
            for inv in cinv {
                let tag = if inv.in_test_mod {
                    " [test]"
                } else if !inv.ida_addrs.is_empty() {
                    " [IDA-annotated]"
                } else {
                    ""
                };
                let _ = writeln!(
                    md,
                    "  - `{}:{}` `fn {}`{}",
                    inv.rel_file, inv.line, inv.fn_name, tag
                );
            }
        }
        md.push('\n');
    }

    fs::write(path, md).map_err(|e| format!("Failed to write {}: {}", path.display(), e))
}

fn main() {
    let cfg = parse_args();

    let all_rows = match parse_manifest(&cfg.manifest) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: {}", e);
            process::exit(2);
        }
    };

    let rows: Vec<ManifestRow> = if let Some(ref filter) = cfg.crates_filter {
        all_rows
            .into_iter()
            .filter(|r| filter.contains(&r.crate_name))
            .collect()
    } else {
        all_rows
    };

    let manifest_fn_names: BTreeSet<String> = rows.iter().map(|r| r.fn_name.clone()).collect();

    let linebyline_path = if cfg.root.join("meta/IDA-LINEBYLINE.md").is_file() {
        cfg.root.join("meta/IDA-LINEBYLINE.md")
    } else {
        cfg.root.join("_meta/IDA-LINEBYLINE.md")
    };
    let linebyline_addrs = fs::read_to_string(&linebyline_path)
        .map(|s| extract_hex_addrs_from_text(&s))
        .unwrap_or_default();

    let (sub_fns, ida_named_fns, invented_fns) =
        index_rust_crates(&cfg.root, &cfg.crates_filter, &manifest_fn_names);

    let mut results = Vec::with_capacity(rows.len());
    for row in &rows {
        results.push(verify_row(row, &sub_fns, &ida_named_fns, &linebyline_addrs));
    }

    if let Err(e) = write_tsv(&cfg.out_tsv, &results) {
        eprintln!("error: {}", e);
        process::exit(2);
    }
    if let Err(e) = write_md(&cfg.out_md, &results, &invented_fns) {
        eprintln!("error: {}", e);
        process::exit(2);
    }

    // Print concise stdout summary
    let mut c_1to1 = 0usize;
    let mut c_partial = 0usize;
    let mut c_stubbed = 0usize;
    let mut c_missing = 0usize;
    let mut c_stub = 0usize;
    let mut c_thunk = 0usize;
    let mut c_unmapped = 0usize;
    let mut strict_failures = 0usize;
    for r in &results {
        match r.status {
            VerifyStatus::Ported1To1 => c_1to1 += 1,
            VerifyStatus::PortedPartial => c_partial += 1,
            VerifyStatus::Stubbed => c_stubbed += 1,
            VerifyStatus::Missing => c_missing += 1,
            VerifyStatus::StubTodo => c_stub += 1,
            VerifyStatus::Thunk => c_thunk += 1,
            VerifyStatus::Unmapped => c_unmapped += 1,
        }
        if !r.strict_ok {
            strict_failures += 1;
        }
    }
    let inv_prod = invented_fns.iter().filter(|x| !x.in_test_mod).count();
    println!(
        "verify_1to1: total={} PORTED_1TO1={} PORTED_PARTIAL={} STUBBED={} MISSING={} STUB_TODO={} THUNK={} UNMAPPED={} INVENTED_MODULE_FN={}(prod:{}) strict_failures={}",
        results.len(),
        c_1to1,
        c_partial,
        c_stubbed,
        c_missing,
        c_stub,
        c_thunk,
        c_unmapped,
        invented_fns.len(),
        inv_prod,
        strict_failures
    );
    println!("  tsv: {}", cfg.out_tsv.display());
    println!("  md:  {}", cfg.out_md.display());

    if cfg.strict && strict_failures > 0 {
        process::exit(1);
    }
}
