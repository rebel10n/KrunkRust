// KrunkRust Ledger Truth Recomputer (pure Rust, std-only)
//
// Reads meta/verify-1to1.tsv, locates each claimed Rust function body (and any
// split `_partN` helpers) under engine/<crate>/src/, classifies the actual Rust
// implementation, and writes meta/verify-1to1.truth.tsv with honest statuses
// and file:line evidence.
//
// Build (either works):
//   rustc -O tools/ledger_truth/src/main.rs -o /tmp/kr-ledger-truth/ledger_truth
//   CARGO_TARGET_DIR=/tmp/kr-ledger-truth cargo build --release --manifest-path tools/ledger_truth/Cargo.toml
//
// Run:
//   /tmp/kr-ledger-truth/ledger_truth [--root <dir>] [--in <tsv>] [--out <tsv>] [--inspect-real]

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fmt::Write as FmtWrite;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{self, Command};

/// Minimum rust_stmts / c_stmts ratio required to qualify as a full-function
/// PORTED_1TO1 port rather than a sub-expression extract (PORTED_PARTIAL).
const MIN_FULL_PORT_STMT_RATIO: f64 = 0.50;

#[derive(Clone, Debug)]
struct TsvRow {
    addr: String,
    crate_name: String,
    module: String,
    fn_name: String,
    old_status: String,
    rust_file: String,
    rust_line: usize,
    c_stmts: usize,
    rust_stmts: usize,
    literal_match: f64,
    call_match: f64,
    coverage: f64,
}

#[derive(Clone, Debug)]
struct FnSpan {
    rel_file: String,
    fn_name: String,
    start_line: usize, // 1-indexed line of `fn ...`
    body_start_line: usize,
    body: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BodyClass {
    RealPort,
    TranspileWithStubs,
    Empty,
    DeadCode,
    Thunk,
    NotPresent,
}

impl BodyClass {
    fn as_str(self) -> &'static str {
        match self {
            BodyClass::RealPort => "REAL_PORT",
            BodyClass::TranspileWithStubs => "TRANSPILE_WITH_STUBS",
            BodyClass::Empty => "EMPTY",
            BodyClass::DeadCode => "DEAD_CODE",
            BodyClass::Thunk => "THUNK",
            BodyClass::NotPresent => "NOT_PRESENT",
        }
    }
}

#[derive(Clone, Debug, Default)]
struct StubScan {
    xor_closures: Vec<(String, String, usize)>, // (callee_name, rel_file, line)
    panic_closures: Vec<(String, String, usize)>,
    dropped_writes: Vec<(String, usize)>,       // (rel_file, line)
    unrecovered_variants: Vec<(String, usize)>, // (rel_file, line)
    const_dead_branches: Vec<(String, usize)>,  // (rel_file, line)
    commented_c_calls: Vec<(String, usize)>,    // (rel_file, line)
    todo_macros: Vec<(String, usize)>,          // (rel_file, line)
    stripped_ptr_derefs: usize,
    dropped_lookup_tables: Vec<String>,
    has_non_empty_code: bool,
}

#[derive(Clone, Debug)]
struct TruthRow {
    src: TsvRow,
    body_class: BodyClass,
    new_status: String,
    xor_count: usize,
    dropped_write_count: usize,
    unrecovered_count: usize,
    dead_branch_count: usize,
    commented_c_count: usize,
    evidence: String,
    reason: String,
}

#[derive(Clone, Debug, Default)]
struct StatusCounts {
    total: usize,
    ported_1to1: usize,
    ported_partial: usize,
    stubbed: usize,
    empty: usize,
    thunk: usize,
    unmapped: usize,
    stub_todo: usize,
    missing: usize,
}

impl StatusCounts {
    fn add(&mut self, status: &str) {
        self.total += 1;
        match status {
            "PORTED_1TO1" => self.ported_1to1 += 1,
            "PORTED_PARTIAL" => self.ported_partial += 1,
            "STUBBED" => self.stubbed += 1,
            "EMPTY" => self.empty += 1,
            "THUNK" => self.thunk += 1,
            "UNMAPPED" => self.unmapped += 1,
            "STUB_TODO" => self.stub_todo += 1,
            "MISSING" => self.missing += 1,
            _ => {}
        }
    }
}

fn find_repo_root() -> PathBuf {
    let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let mut cur = cwd.as_path();
    loop {
        if cur.join("engine").is_dir() && cur.join("meta").is_dir() {
            return cur.to_path_buf();
        }
        match cur.parent() {
            Some(p) => cur = p,
            None => return cwd,
        }
    }
}

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_'
}

fn is_ident_cont(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn skip_rust_non_code(bytes: &[u8], i: usize) -> Option<usize> {
    let n = bytes.len();
    if i >= n {
        return None;
    }
    if i + 1 < n && bytes[i] == b'/' && bytes[i + 1] == b'/' {
        let mut j = i + 2;
        while j < n && bytes[j] != b'\n' {
            j += 1;
        }
        return Some(j);
    }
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

fn strip_comments_rust(src: &str) -> String {
    let bytes = src.as_bytes();
    let n = bytes.len();
    let mut out = Vec::with_capacity(n);
    let mut i = 0usize;
    while i < n {
        if i + 1 < n && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            i += 2;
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
            out.push(b' ');
            continue;
        }
        if bytes[i] == b'"' {
            out.push(bytes[i]);
            i += 1;
            while i < n {
                out.push(bytes[i]);
                if bytes[i] == b'\\' && i + 1 < n {
                    i += 1;
                    out.push(bytes[i]);
                    i += 1;
                } else if bytes[i] == b'"' {
                    i += 1;
                    break;
                } else {
                    i += 1;
                }
            }
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn normalize_addr_hex(hex: &str) -> String {
    let trimmed = hex.trim().trim_start_matches("0x").trim_start_matches("0X");
    let no_lead = trimmed.trim_start_matches('0');
    if no_lead.is_empty() {
        "0x0".to_string()
    } else {
        format!("0x{}", no_lead.to_ascii_lowercase())
    }
}

fn classify_sub_fn_name(name: &str) -> Option<(bool, String)> {
    let rest = name.strip_prefix("sub_")?;
    if let Some((hex, part)) = rest.split_once("_part") {
        if !hex.is_empty()
            && hex.bytes().all(|b| b.is_ascii_hexdigit())
            && !part.is_empty()
            && part.bytes().all(|b| b.is_ascii_digit())
        {
            return Some((false, normalize_addr_hex(hex)));
        }
        return None;
    }
    if !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Some((true, normalize_addr_hex(rest)));
    }
    None
}

/// Index all `fn sub_<hex>` and `fn sub_<hex>_part<N>` definitions in a single file.
fn index_file_sub_fns(rel_file: &str, content: &str) -> BTreeMap<String, Vec<FnSpan>> {
    let mut out: BTreeMap<String, Vec<FnSpan>> = BTreeMap::new();
    let bytes = content.as_bytes();
    let n = bytes.len();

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
    while i < n {
        if let Some(next) = skip_rust_non_code(bytes, i) {
            i = next;
            continue;
        }
        if is_ident_start(bytes[i]) {
            let start = i;
            let mut j = i + 1;
            while j < n && is_ident_cont(bytes[j]) {
                j += 1;
            }
            if &content[start..j] == "fn" {
                // Skip whitespace to function name
                let mut k = j;
                while k < n && bytes[k].is_ascii_whitespace() {
                    k += 1;
                }
                let nstart = k;
                while k < n && is_ident_cont(bytes[k]) {
                    k += 1;
                }
                let fname = &content[nstart..k];
                if let Some((_is_primary, addr)) = classify_sub_fn_name(fname) {
                    // Find opening brace of function body (skipping params, return type, where clause)
                    let mut p = k;
                    let mut open_brace = None;
                    let mut paren_depth = 0usize;
                    while p < n {
                        if let Some(next) = skip_rust_non_code(bytes, p) {
                            p = next;
                            continue;
                        }
                        match bytes[p] {
                            b'(' => paren_depth += 1,
                            b')' => paren_depth = paren_depth.saturating_sub(1),
                            b'{' if paren_depth == 0 => {
                                open_brace = Some(p);
                                break;
                            }
                            b';' if paren_depth == 0 => break,
                            _ => {}
                        }
                        p += 1;
                    }
                    if let Some(ob) = open_brace {
                        let cb = find_matching_brace_rust(bytes, ob);
                        let body = if cb > ob {
                            content[ob + 1..cb].to_string()
                        } else {
                            String::new()
                        };
                        let span = FnSpan {
                            rel_file: rel_file.to_string(),
                            fn_name: fname.to_string(),
                            start_line: byte_to_line(start),
                            body_start_line: byte_to_line(ob),
                            body,
                        };
                        out.entry(addr).or_default().push(span);
                        i = cb + 1;
                        continue;
                    }
                }
            }
            i = j;
            continue;
        }
        i += 1;
    }
    out
}

fn extract_let_ident(line: &str) -> Option<String> {
    let idx = line.find("let ")?;
    let rest = line[idx + 4..].trim_start();
    let rest = rest.strip_prefix("mut ").unwrap_or(rest).trim_start();
    let end = rest
        .bytes()
        .position(|b| !is_ident_cont(b))
        .unwrap_or(rest.len());
    if end == 0 {
        None
    } else {
        Some(rest[..end].to_string())
    }
}

fn scan_fn_spans(spans: &[FnSpan]) -> StubScan {
    let mut scan = StubScan::default();
    for span in spans {
        let stripped = strip_comments_rust(&span.body);
        if !stripped.trim().is_empty() {
            scan.has_non_empty_code = true;
        }
        for (offset, raw_line) in span.body.lines().enumerate() {
            let line_no = span.body_start_line + offset;
            let trimmed = raw_line.trim();
            if trimmed.is_empty() {
                continue;
            }
            // Commented-out C calls / asm / pointer derefs (from retdec/decomp fallback)
            if trimmed.starts_with("//") {
                let comment_body = trimmed.trim_start_matches('/').trim_start();
                if comment_body.starts_with("function_")
                    || comment_body.starts_with("sub_")
                    || comment_body.starts_with("__asm_")
                    || comment_body.starts_with('*')
                {
                    scan.commented_c_calls
                        .push((span.rel_file.clone(), line_no));
                }
                continue;
            }
            if trimmed.contains("/* unrecovered variant")
                || trimmed.contains("/* unrecovered default arm")
            {
                scan.unrecovered_variants
                    .push((span.rel_file.clone(), line_no));
            }
            if trimmed.contains("_r ^= v") {
                let cname = extract_let_ident(trimmed).unwrap_or_else(|| "unknown".to_string());
                scan.xor_closures
                    .push((cname, span.rel_file.clone(), line_no));
            } else if trimmed.contains("|_a: &[i64]| -> i64 {") {
                let cname = extract_let_ident(trimmed).unwrap_or_else(|| "unknown".to_string());
                scan.panic_closures
                    .push((cname, span.rel_file.clone(), line_no));
            }
            if trimmed.contains("let _ = (") {
                scan.dropped_writes.push((span.rel_file.clone(), line_no));
            }
            if trimmed.contains("(0_i64 & ")
                || trimmed.contains("(0_i64 != 0_i64)")
                || trimmed.contains("(0_i64 == 0_i64)")
                || trimmed.contains("(0_i64 == 1_i64)")
            {
                scan.const_dead_branches
                    .push((span.rel_file.clone(), line_no));
            }
            if trimmed.contains("todo!(") || trimmed.contains("unimplemented!(") {
                scan.todo_macros.push((span.rel_file.clone(), line_no));
            }
        }
    }
    scan
}

fn count_c_ptr_derefs(c_stripped: &str) -> usize {
    let patterns = [
        "*(_BYTE *)",
        "*(_WORD *)",
        "*(_DWORD *)",
        "*(_QWORD *)",
        "*(_OWORD *)",
        "*(u8*)",
        "*(u16*)",
        "*(u32*)",
        "*(u64*)",
        "*(i8*)",
        "*(i16*)",
        "*(i32*)",
        "*(i64*)",
        "*(u8 *)",
        "*(u16 *)",
        "*(u32 *)",
        "*(u64 *)",
        "*(int8_t *)",
        "*(int16_t *)",
        "*(int32_t *)",
        "*(int64_t *)",
        "*(uint8_t *)",
        "*(uint16_t *)",
        "*(uint32_t *)",
        "*(uint64_t *)",
        "*(char *)",
        "*(unsigned __int",
        "*(__int",
        "*(float *)",
        "*(double *)",
    ];
    let mut total = 0usize;
    for pat in &patterns {
        total += c_stripped.matches(pat).count();
    }
    total
}

fn is_rodata_table_ident(ident: &str) -> bool {
    ident.starts_with("byte_")
        || ident.starts_with("word_")
        || ident.starts_with("dword_")
        || ident.starts_with("qword_")
        || ident.starts_with("off_")
        || ident.starts_with("unk_")
        || ident.starts_with("xmmword_")
        || ident.starts_with("flt_")
        || ident.starts_with("dbl_")
        || ident == "table"
        || ident.ends_with("_table")
        || ident.ends_with("_lut")
}

fn extract_c_rodata_tables(c_stripped: &str) -> Vec<String> {
    let bytes = c_stripped.as_bytes();
    let n = bytes.len();
    let mut found: BTreeSet<String> = BTreeSet::new();
    let mut i = 0usize;
    while i < n {
        if is_ident_start(bytes[i]) {
            let start = i;
            let mut j = i + 1;
            while j < n && is_ident_cont(bytes[j]) {
                j += 1;
            }
            let ident = &c_stripped[start..j];
            let mut k = j;
            while k < n && bytes[k].is_ascii_whitespace() {
                k += 1;
            }
            if k < n && bytes[k] == b'[' && is_rodata_table_ident(ident) {
                found.insert(ident.to_string());
            }
            i = j;
            continue;
        }
        i += 1;
    }
    found.into_iter().collect()
}

fn rust_has_array_lookup(rust_stripped: &str) -> bool {
    let bytes = rust_stripped.as_bytes();
    let n = bytes.len();
    for i in 0..n {
        if bytes[i] == b'[' {
            // Ignore slice-literal arguments like `&[...]`
            let prev = if i > 0 { bytes[i - 1] } else { 0 };
            if prev != b'&' {
                return true;
            }
        }
    }
    false
}

/// Detector 1 (stripped pointer deref): C body performs typed pointer
/// dereferences (`*(_BYTE *)(a1 + 8)`, `*(int64_t *)...`, etc.), while the Rust
/// body has no pointer dereference / unsafe memory read and only performs
/// integer `wrapping_add`/`wrapping_sub` arithmetic on the parameter.
fn detect_stripped_ptr_deref(c_body: &str, spans: &[FnSpan]) -> usize {
    let c_stripped = strip_comments_rust(c_body);
    let c_derefs = count_c_ptr_derefs(&c_stripped);
    if c_derefs == 0 {
        return 0;
    }
    let mut rust_all = String::new();
    for s in spans {
        rust_all.push_str(&strip_comments_rust(&s.body));
        rust_all.push('\n');
    }
    let has_real_ptr_ops = rust_all.contains("*const")
        || rust_all.contains("*mut")
        || rust_all.contains("unsafe")
        || rust_all.contains(".read(")
        || rust_all.contains(".read_unaligned(")
        || rust_all.contains(".write(");
    let has_int_ptr_math =
        rust_all.contains(".wrapping_add(") || rust_all.contains(".wrapping_sub(");
    if !has_real_ptr_ops && has_int_ptr_math {
        c_derefs
    } else {
        0
    }
}

/// Detector 2 (dropped lookup table): C body indexes a `.rodata` / global table
/// (`byte_2E8CAE0[a1]`, `byte_2E8C7A0[v1]`, `table[v1]`), while the Rust body
/// has no array/table indexing and returns a zero constant (`return 0_i64;`) or
/// zero-base offset (`0_i64.wrapping_add(...)`).
fn detect_dropped_lookup_tables(c_body: &str, spans: &[FnSpan]) -> Vec<String> {
    let c_stripped = strip_comments_rust(c_body);
    let tables = extract_c_rodata_tables(&c_stripped);
    if tables.is_empty() {
        return Vec::new();
    }
    let mut rust_all = String::new();
    for s in spans {
        rust_all.push_str(&strip_comments_rust(&s.body));
        rust_all.push('\n');
    }
    if rust_has_array_lookup(&rust_all) {
        return Vec::new();
    }
    let zero_folded = rust_all.contains("0_i64.wrapping_add(")
        || rust_all.contains("return 0_i64;")
        || rust_all.contains("return 0_i8;")
        || rust_all.contains("return 0_u8;")
        || rust_all.contains("return 0_i16;")
        || rust_all.contains("return 0_i32;")
        || rust_all.contains("return (0_i64 as ");
    if zero_folded {
        tables
    } else {
        Vec::new()
    }
}

fn load_c_bodies(root: &Path) -> BTreeMap<String, String> {
    let mut bodies = BTreeMap::new();
    let manifest_path = root.join("meta/ida-playable/MANIFEST.tsv");
    let tarball_path = root.join("meta/ida-playable/bodies.tar.gz");
    let Ok(manifest_text) = fs::read_to_string(&manifest_path) else {
        return bodies;
    };
    let mut addr_to_file: BTreeMap<String, String> = BTreeMap::new();
    for (idx, line) in manifest_text.lines().enumerate() {
        if idx == 0 || line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() >= 8 {
            let addr = normalize_addr_hex(cols[0]);
            if let Some(fname) = Path::new(cols[7]).file_name().and_then(|s| s.to_str()) {
                addr_to_file.insert(addr, fname.to_string());
            }
        }
    }
    if !tarball_path.is_file() {
        return bodies;
    }
    let tmp_dir = env::temp_dir().join(format!("ledger-truth-bodies-{}", process::id()));
    let _ = fs::remove_dir_all(&tmp_dir);
    if fs::create_dir_all(&tmp_dir).is_err() {
        return bodies;
    }
    let status = Command::new("tar")
        .arg("-xzf")
        .arg(&tarball_path)
        .arg("-C")
        .arg(&tmp_dir)
        .status();
    if status.map(|s| s.success()).unwrap_or(false) {
        for (addr, fname) in &addr_to_file {
            if let Ok(text) = fs::read_to_string(tmp_dir.join(fname)) {
                bodies.insert(addr.clone(), text);
            }
        }
    }
    let _ = fs::remove_dir_all(&tmp_dir);
    bodies
}

fn parse_tsv(path: &Path) -> Result<Vec<TsvRow>, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("read {}: {}", path.display(), e))?;
    let mut rows = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        if idx == 0 || line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 15 {
            return Err(format!(
                "{}:{}: expected >= 15 columns, got {}",
                path.display(),
                idx + 1,
                cols.len()
            ));
        }
        rows.push(TsvRow {
            addr: normalize_addr_hex(cols[0]),
            crate_name: cols[1].to_string(),
            module: cols[2].to_string(),
            fn_name: cols[3].to_string(),
            old_status: cols[7].to_string(),
            rust_file: cols[8].to_string(),
            rust_line: cols[9].parse().unwrap_or(0),
            c_stmts: cols[10].parse().unwrap_or(0),
            rust_stmts: cols[11].parse().unwrap_or(0),
            literal_match: cols[12].parse().unwrap_or(0.0),
            call_match: cols[13].parse().unwrap_or(0.0),
            coverage: cols[14].parse().unwrap_or(0.0),
        });
    }
    Ok(rows)
}

fn format_evidence(scan: &StubScan, row: &TsvRow, primary_line: usize) -> String {
    let mut parts = Vec::new();
    if !scan.xor_closures.is_empty() {
        let mut names: BTreeSet<&str> = BTreeSet::new();
        for (n, _, _) in &scan.xor_closures {
            names.insert(n.as_str());
        }
        let sample: Vec<&str> = names.iter().copied().take(5).collect();
        let (_, f, l) = &scan.xor_closures[0];
        let extra = if names.len() > 5 {
            format!("(+{} more)", names.len() - 5)
        } else {
            String::new()
        };
        parts.push(format!(
            "xor_stub={}({}{})@{}:{}",
            scan.xor_closures.len(),
            sample.join(","),
            extra,
            f,
            l
        ));
    }
    if !scan.panic_closures.is_empty() {
        let mut names: BTreeSet<&str> = BTreeSet::new();
        for (n, _, _) in &scan.panic_closures {
            names.insert(n.as_str());
        }
        let sample: Vec<&str> = names.iter().copied().take(5).collect();
        let (_, f, l) = &scan.panic_closures[0];
        parts.push(format!(
            "synth_closure={}({})@{}:{}",
            scan.panic_closures.len(),
            sample.join(","),
            f,
            l
        ));
    }
    if !scan.dropped_writes.is_empty() {
        let (f, l) = &scan.dropped_writes[0];
        parts.push(format!(
            "dropped_writes={}@{}:{}",
            scan.dropped_writes.len(),
            f,
            l
        ));
    }
    if !scan.unrecovered_variants.is_empty() {
        let (f, l) = &scan.unrecovered_variants[0];
        parts.push(format!(
            "unrecovered_variant={}@{}:{}",
            scan.unrecovered_variants.len(),
            f,
            l
        ));
    }
    if !scan.const_dead_branches.is_empty() {
        let (f, l) = &scan.const_dead_branches[0];
        parts.push(format!(
            "const_dead_branch={}@{}:{}",
            scan.const_dead_branches.len(),
            f,
            l
        ));
    }
    if !scan.commented_c_calls.is_empty() {
        let (f, l) = &scan.commented_c_calls[0];
        parts.push(format!(
            "commented_c_stmt={}@{}:{}",
            scan.commented_c_calls.len(),
            f,
            l
        ));
    }
    if !scan.todo_macros.is_empty() {
        let (f, l) = &scan.todo_macros[0];
        parts.push(format!("todo_macro={}@{}:{}", scan.todo_macros.len(), f, l));
    }
    if scan.stripped_ptr_derefs > 0 {
        parts.push(format!(
            "stripped_ptr_deref(c_derefs={})@{}:{}",
            scan.stripped_ptr_derefs,
            row.rust_file,
            if primary_line > 0 {
                primary_line
            } else {
                row.rust_line
            }
        ));
    }
    if !scan.dropped_lookup_tables.is_empty() {
        parts.push(format!(
            "dropped_lookup_table({})@{}:{}",
            scan.dropped_lookup_tables.join(","),
            row.rust_file,
            if primary_line > 0 {
                primary_line
            } else {
                row.rust_line
            }
        ));
    }
    if parts.is_empty() && !scan.has_non_empty_code && !row.rust_file.is_empty() {
        parts.push(format!(
            "empty_body@{}:{}",
            row.rust_file,
            if primary_line > 0 {
                primary_line
            } else {
                row.rust_line
            }
        ));
    }
    parts.join("; ")
}

fn classify_row(row: &TsvRow, spans: Option<&Vec<FnSpan>>, c_body: Option<&str>) -> TruthRow {
    if row.old_status == "THUNK" {
        return TruthRow {
            src: row.clone(),
            body_class: BodyClass::Thunk,
            new_status: "THUNK".to_string(),
            xor_count: 0,
            dropped_write_count: 0,
            unrecovered_count: 0,
            dead_branch_count: 0,
            commented_c_count: 0,
            evidence: format!("thunk@{}:{}", row.rust_file, row.rust_line),
            reason: "legit_thunk_shim".to_string(),
        };
    }
    if row.old_status == "UNMAPPED" {
        return TruthRow {
            src: row.clone(),
            body_class: BodyClass::NotPresent,
            new_status: "UNMAPPED".to_string(),
            xor_count: 0,
            dropped_write_count: 0,
            unrecovered_count: 0,
            dead_branch_count: 0,
            commented_c_count: 0,
            evidence: format!("unmapped@{}:{}", row.rust_file, row.rust_line),
            reason: "unmapped_code_in_manifest".to_string(),
        };
    }

    let Some(spans) = spans else {
        let new_status = if row.old_status == "STUB_TODO" {
            "STUB_TODO"
        } else {
            "MISSING"
        };
        return TruthRow {
            src: row.clone(),
            body_class: BodyClass::NotPresent,
            new_status: new_status.to_string(),
            xor_count: 0,
            dropped_write_count: 0,
            unrecovered_count: 0,
            dead_branch_count: 0,
            commented_c_count: 0,
            evidence: format!("not_found@{}", row.rust_file),
            reason: "fn_not_found_in_rust_file".to_string(),
        };
    };

    let primary_line = spans
        .iter()
        .find(|s| s.fn_name == row.fn_name)
        .map(|s| s.start_line)
        .unwrap_or(row.rust_line);

    let mut scan = scan_fn_spans(spans);
    if let Some(cb) = c_body {
        scan.stripped_ptr_derefs = detect_stripped_ptr_deref(cb, spans);
        scan.dropped_lookup_tables = detect_dropped_lookup_tables(cb, spans);
    }
    let evidence = format_evidence(&scan, row, primary_line);

    if row.old_status == "STUB_TODO" || !scan.todo_macros.is_empty() {
        return TruthRow {
            src: row.clone(),
            body_class: BodyClass::Empty,
            new_status: "STUB_TODO".to_string(),
            xor_count: scan.xor_closures.len(),
            dropped_write_count: scan.dropped_writes.len(),
            unrecovered_count: scan.unrecovered_variants.len(),
            dead_branch_count: scan.const_dead_branches.len(),
            commented_c_count: scan.commented_c_calls.len(),
            evidence,
            reason: "todo_stub_body".to_string(),
        };
    }

    if !scan.has_non_empty_code || row.rust_stmts == 0 {
        return TruthRow {
            src: row.clone(),
            body_class: BodyClass::Empty,
            new_status: "EMPTY".to_string(),
            xor_count: scan.xor_closures.len(),
            dropped_write_count: scan.dropped_writes.len(),
            unrecovered_count: scan.unrecovered_variants.len(),
            dead_branch_count: scan.const_dead_branches.len(),
            commented_c_count: scan.commented_c_calls.len(),
            evidence: if evidence.is_empty() {
                format!("empty_body@{}:{}", row.rust_file, primary_line)
            } else {
                evidence
            },
            reason: format!(
                "comment_only_or_zero_stmts(c_stmts={},rust_stmts={})",
                row.c_stmts, row.rust_stmts
            ),
        };
    }

    let has_transpile_stubs = !scan.xor_closures.is_empty()
        || !scan.panic_closures.is_empty()
        || !scan.dropped_writes.is_empty()
        || !scan.unrecovered_variants.is_empty()
        || scan.stripped_ptr_derefs > 0
        || !scan.dropped_lookup_tables.is_empty();

    if has_transpile_stubs {
        let mut reasons = Vec::new();
        if !scan.xor_closures.is_empty() {
            reasons.push(format!("xor_stub_closures({})", scan.xor_closures.len()));
        }
        if !scan.panic_closures.is_empty() {
            reasons.push(format!("synth_closures({})", scan.panic_closures.len()));
        }
        if !scan.dropped_writes.is_empty() {
            reasons.push(format!("dropped_writes({})", scan.dropped_writes.len()));
        }
        if !scan.unrecovered_variants.is_empty() {
            reasons.push(format!(
                "unrecovered_variants({})",
                scan.unrecovered_variants.len()
            ));
        }
        if scan.stripped_ptr_derefs > 0 {
            reasons.push(format!("stripped_ptr_deref({})", scan.stripped_ptr_derefs));
        }
        if !scan.dropped_lookup_tables.is_empty() {
            reasons.push(format!(
                "dropped_lookup_table({})",
                scan.dropped_lookup_tables.len()
            ));
        }
        if !scan.const_dead_branches.is_empty() {
            reasons.push(format!(
                "const_dead_branches({})",
                scan.const_dead_branches.len()
            ));
        }
        if !scan.commented_c_calls.is_empty() {
            reasons.push(format!(
                "commented_c_stmts({})",
                scan.commented_c_calls.len()
            ));
        }
        return TruthRow {
            src: row.clone(),
            body_class: BodyClass::TranspileWithStubs,
            new_status: "STUBBED".to_string(),
            xor_count: scan.xor_closures.len(),
            dropped_write_count: scan.dropped_writes.len(),
            unrecovered_count: scan.unrecovered_variants.len(),
            dead_branch_count: scan.const_dead_branches.len(),
            commented_c_count: scan.commented_c_calls.len(),
            evidence,
            reason: reasons.join("+"),
        };
    }

    let has_dead_code = !scan.const_dead_branches.is_empty() || !scan.commented_c_calls.is_empty();
    if has_dead_code {
        let mut reasons = Vec::new();
        if !scan.const_dead_branches.is_empty() {
            reasons.push(format!(
                "const_dead_branches({})",
                scan.const_dead_branches.len()
            ));
        }
        if !scan.commented_c_calls.is_empty() {
            reasons.push(format!(
                "commented_c_stmts({})",
                scan.commented_c_calls.len()
            ));
        }
        return TruthRow {
            src: row.clone(),
            body_class: BodyClass::DeadCode,
            new_status: "STUBBED".to_string(),
            xor_count: 0,
            dropped_write_count: 0,
            unrecovered_count: 0,
            dead_branch_count: scan.const_dead_branches.len(),
            commented_c_count: scan.commented_c_calls.len(),
            evidence,
            reason: reasons.join("+"),
        };
    }

    // No stub/dead-code markers detected: REAL_PORT.
    // Enforce full-function coverage: rust_stmts / c_stmts >= MIN_FULL_PORT_STMT_RATIO
    // so sub-expression extracts cannot pass as PORTED_1TO1.
    let stmt_ratio = if row.c_stmts > 0 {
        (row.rust_stmts as f64) / (row.c_stmts as f64)
    } else {
        0.0
    };
    let ratio_ok = stmt_ratio >= MIN_FULL_PORT_STMT_RATIO;
    let is_1to1 = row.c_stmts > 0
        && ratio_ok
        && (row.call_match - 1.0).abs() < 1e-9
        && (row.literal_match - 1.0).abs() < 1e-9
        && (row.coverage - 1.0).abs() < 1e-9;

    let new_status = if is_1to1 {
        "PORTED_1TO1"
    } else {
        "PORTED_PARTIAL"
    };
    let reason = if is_1to1 {
        "verified_real_port_1to1".to_string()
    } else if !ratio_ok && row.c_stmts > 0 {
        format!(
            "sub_expression_ratio(rust_stmts={},c_stmts={},ratio={:.2}<{:.2})",
            row.rust_stmts, row.c_stmts, stmt_ratio, MIN_FULL_PORT_STMT_RATIO
        )
    } else {
        format!(
            "real_port_partial(lit={:.4},call={:.4},cov={:.4})",
            row.literal_match, row.call_match, row.coverage
        )
    };

    TruthRow {
        src: row.clone(),
        body_class: BodyClass::RealPort,
        new_status: new_status.to_string(),
        xor_count: 0,
        dropped_write_count: 0,
        unrecovered_count: 0,
        dead_branch_count: 0,
        commented_c_count: 0,
        evidence: format!("clean@{}:{}", row.rust_file, primary_line),
        reason,
    }
}

fn write_truth_tsv(path: &Path, rows: &[TruthRow]) -> Result<(), String> {
    let mut out = String::with_capacity(rows.len() * 200);
    out.push_str(
        "addr\tcrate\tmodule\tfn\trust_file\trust_line\tc_stmts\trust_stmts\tliteral_match\tcall_match\tcoverage\told_status\tbody_class\tnew_status\txor_stubs\tdropped_writes\tunrecovered\tdead_branches\tcommented_c\tevidence\treason\n",
    );
    for r in rows {
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.4}\t{:.4}\t{:.4}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            r.src.addr,
            r.src.crate_name,
            r.src.module,
            r.src.fn_name,
            r.src.rust_file,
            r.src.rust_line,
            r.src.c_stmts,
            r.src.rust_stmts,
            r.src.literal_match,
            r.src.call_match,
            r.src.coverage,
            r.src.old_status,
            r.body_class.as_str(),
            r.new_status,
            r.xor_count,
            r.dropped_write_count,
            r.unrecovered_count,
            r.dead_branch_count,
            r.commented_c_count,
            r.evidence,
            r.reason
        );
    }
    fs::write(path, out).map_err(|e| format!("write {}: {}", path.display(), e))
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut root = find_repo_root();
    let mut in_path: Option<PathBuf> = None;
    let mut out_path: Option<PathBuf> = None;
    let mut inspect_real = false;

    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "--root" => {
                i += 1;
                if i < args.len() {
                    root = PathBuf::from(&args[i]);
                }
            }
            "--in" => {
                i += 1;
                if i < args.len() {
                    in_path = Some(PathBuf::from(&args[i]));
                }
            }
            "--out" => {
                i += 1;
                if i < args.len() {
                    out_path = Some(PathBuf::from(&args[i]));
                }
            }
            "--inspect-real" => {
                inspect_real = true;
            }
            other => {
                eprintln!("unknown argument: {}", other);
                process::exit(2);
            }
        }
        i += 1;
    }

    let tsv_in = in_path.unwrap_or_else(|| root.join("meta/verify-1to1.tsv"));
    let tsv_out = out_path.unwrap_or_else(|| root.join("meta/verify-1to1.truth.tsv"));

    let rows = match parse_tsv(&tsv_in) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: {}", e);
            process::exit(1);
        }
    };

    // Index every unique rust_file referenced in the TSV once
    let mut file_cache: BTreeMap<String, BTreeMap<String, Vec<FnSpan>>> = BTreeMap::new();
    for r in &rows {
        if r.rust_file.is_empty() || file_cache.contains_key(&r.rust_file) {
            continue;
        }
        let abs = root.join(&r.rust_file);
        let indexed = match fs::read_to_string(&abs) {
            Ok(content) => index_file_sub_fns(&r.rust_file, &content),
            Err(_) => BTreeMap::new(),
        };
        file_cache.insert(r.rust_file.clone(), indexed);
    }

    let c_bodies = load_c_bodies(&root);

    let mut truth_rows = Vec::with_capacity(rows.len());
    let mut old_totals = StatusCounts::default();
    let mut new_totals = StatusCounts::default();
    let mut per_crate_new: BTreeMap<String, StatusCounts> = BTreeMap::new();
    let mut per_crate_old_1to1: BTreeMap<String, usize> = BTreeMap::new();
    let mut body_class_counts: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut total_xor_in_rows = 0usize;
    let mut total_dropped_in_rows = 0usize;

    for r in &rows {
        old_totals.add(&r.old_status);
        if r.old_status == "PORTED_1TO1" {
            *per_crate_old_1to1.entry(r.crate_name.clone()).or_insert(0) += 1;
        }
        let spans = file_cache
            .get(&r.rust_file)
            .and_then(|m| m.get(&r.addr));
        let c_body = c_bodies.get(&r.addr).map(|s| s.as_str());
        let tr = classify_row(r, spans, c_body);
        new_totals.add(&tr.new_status);
        per_crate_new
            .entry(r.crate_name.clone())
            .or_default()
            .add(&tr.new_status);
        *body_class_counts.entry(tr.body_class.as_str()).or_insert(0) += 1;
        total_xor_in_rows += tr.xor_count;
        total_dropped_in_rows += tr.dropped_write_count;
        truth_rows.push(tr);
    }

    if let Err(e) = write_truth_tsv(&tsv_out, &truth_rows) {
        eprintln!("error: {}", e);
        process::exit(1);
    }

    println!("Wrote {} ({} rows)", tsv_out.display(), truth_rows.len());
    println!();
    println!("=== TOTALS: OLD vs TRUTH ===");
    println!(
        "{:<16} {:>6} {:>6}",
        "status", "old", "truth"
    );
    println!("{:<16} {:>6} {:>6}", "TOTAL", old_totals.total, new_totals.total);
    println!("{:<16} {:>6} {:>6}", "PORTED_1TO1", old_totals.ported_1to1, new_totals.ported_1to1);
    println!("{:<16} {:>6} {:>6}", "PORTED_PARTIAL", old_totals.ported_partial, new_totals.ported_partial);
    println!("{:<16} {:>6} {:>6}", "STUBBED", old_totals.stubbed, new_totals.stubbed);
    println!("{:<16} {:>6} {:>6}", "EMPTY", old_totals.empty, new_totals.empty);
    println!("{:<16} {:>6} {:>6}", "STUB_TODO", old_totals.stub_todo, new_totals.stub_todo);
    println!("{:<16} {:>6} {:>6}", "THUNK", old_totals.thunk, new_totals.thunk);
    println!("{:<16} {:>6} {:>6}", "UNMAPPED", old_totals.unmapped, new_totals.unmapped);
    println!("{:<16} {:>6} {:>6}", "MISSING", old_totals.missing, new_totals.missing);
    println!();
    println!("=== BODY CLASSES ===");
    for (k, v) in &body_class_counts {
        println!("{:<24} {:>6}", k, v);
    }
    println!(
        "in_ledger_xor_stubs={} in_ledger_dropped_writes={}",
        total_xor_in_rows, total_dropped_in_rows
    );
    println!();
    println!("=== PER-CRATE BREAKDOWN ===");
    println!(
        "{:<16} {:>5} {:>7} {:>7} {:>7} {:>7} {:>5} {:>5} {:>5} {:>5}",
        "crate", "total", "old1to1", "new1to1", "partial", "stubbed", "empty", "todo", "thunk", "unmap"
    );
    let mut honest_1to1_crates = Vec::new();
    for (k, c) in &per_crate_new {
        let old1 = *per_crate_old_1to1.get(k).unwrap_or(&0);
        println!(
            "{:<16} {:>5} {:>7} {:>7} {:>7} {:>7} {:>5} {:>5} {:>5} {:>5}",
            k,
            c.total,
            old1,
            c.ported_1to1,
            c.ported_partial,
            c.stubbed,
            c.empty,
            c.stub_todo,
            c.thunk,
            c.unmapped
        );
        if c.total > 0 && c.ported_1to1 + c.thunk == c.total && c.ported_1to1 > 0 {
            honest_1to1_crates.push((k.clone(), c.ported_1to1, c.total));
        }
    }
    println!();
    println!("=== HONEST 100% 1:1 CRATES ===");
    if honest_1to1_crates.is_empty() {
        println!("(none)");
    } else {
        for (k, p, t) in &honest_1to1_crates {
            println!("{}: {}/{}", k, p, t);
        }
    }

    if inspect_real {
        println!();
        println!("=== REAL_PORT SAMPLE (first 40 PORTED_1TO1) ===");
        for tr in truth_rows
            .iter()
            .filter(|t| t.new_status == "PORTED_1TO1")
            .take(40)
        {
            println!(
                "{} {} {}:{} c_stmts={} rust_stmts={}",
                tr.src.addr,
                tr.src.crate_name,
                tr.src.rust_file,
                tr.src.rust_line,
                tr.src.c_stmts,
                tr.src.rust_stmts
            );
        }
    }
}
