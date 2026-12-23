// KrunkRust Fidelity Gate (pure Rust, std-only)
//
// Modes:
//   check_fidelity [--root <dir>]            Verify no PORTED_1TO1 regressions and no UNVERIFIED.md crate growth (exit 1 on violation).
//   check_fidelity --generate [--root <dir>] Generate engine/FIDELITY.md, engine/UNVERIFIED.md, and engine/manifest.lock.tsv
//                                            from meta/verify-1to1.tsv and meta/ida-playable/MANIFEST.tsv.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fmt::Write as FmtWrite;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;

#[derive(Clone, Debug)]
struct LockRow {
    addr: String,
    crate_name: String,
    fn_name: String,
    status: String,
}

#[derive(Clone, Debug, Default)]
struct CrateCounts {
    total: usize,
    ported_1to1: usize,
    ported_partial: usize,
    missing: usize,
    stub_todo: usize,
    thunk: usize,
    unmapped: usize,
}

impl CrateCounts {
    fn unverified(&self) -> usize {
        self.total.saturating_sub(self.ported_1to1)
    }

    fn record(&mut self, status: &str) {
        self.total += 1;
        match status {
            "PORTED_1TO1" => self.ported_1to1 += 1,
            "PORTED_PARTIAL" => self.ported_partial += 1,
            "MISSING" => self.missing += 1,
            "STUB_TODO" => self.stub_todo += 1,
            "THUNK" => self.thunk += 1,
            "UNMAPPED" => self.unmapped += 1,
            _ => {}
        }
    }
}

#[derive(Clone, Debug, Default)]
struct RustSubFn {
    crate_name: String,
    rel_file: String,
    line: usize,
    body: String,
    has_todo: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Lit {
    Int(i128),
    Str(String),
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

fn normalize_source_path(p: &str) -> String {
    if let Some(rest) = p.strip_prefix("crates/") {
        format!("engine/{}", rest)
    } else {
        p.to_string()
    }
}

fn generate_fidelity_files(root: &Path) -> Result<(), String> {
    let verify_tsv_path = root.join("meta/verify-1to1.tsv");
    let manifest_tsv_path = root.join("meta/ida-playable/MANIFEST.tsv");

    let verify_text = fs::read_to_string(&verify_tsv_path)
        .map_err(|e| format!("failed to read {}: {}", verify_tsv_path.display(), e))?;
    let manifest_text = fs::read_to_string(&manifest_tsv_path)
        .map_err(|e| format!("failed to read {}: {}", manifest_tsv_path.display(), e))?;

    // Index verified statuses by (addr, crate) and addr
    let mut status_by_addr: BTreeMap<String, (String, String, String)> = BTreeMap::new();
    let mut crate_counts: BTreeMap<String, CrateCounts> = BTreeMap::new();
    let mut ported_1to1_rows: Vec<(String, String, String, String, String, String)> = Vec::new();

    // Seed all crates present under engine/
    if let Ok(entries) = fs::read_dir(root.join("engine")) {
        for entry in entries.flatten() {
            if entry.path().is_dir() {
                if let Some(name) = entry.file_name().to_str() {
                    if name.starts_with("kr-") {
                        crate_counts.entry(name.to_string()).or_default();
                    }
                }
            }
        }
    }

    for (idx, line) in verify_text.lines().enumerate() {
        if idx == 0 || line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 10 {
            continue;
        }
        let addr = cols[0].trim().to_ascii_lowercase();
        let crate_name = cols[1].trim().to_string();
        let module = cols[2].trim().to_string();
        let fn_name = cols[3].trim().to_string();
        let status = cols[7].trim().to_string();
        let rust_file = normalize_source_path(cols[8].trim());
        let rust_line = cols[9].trim().to_string();

        crate_counts.entry(crate_name.clone()).or_default().record(&status);
        status_by_addr.insert(
            addr.clone(),
            (status.clone(), rust_file.clone(), rust_line.clone()),
        );
        if status == "PORTED_1TO1" {
            ported_1to1_rows.push((addr, crate_name, module, fn_name, rust_file, rust_line));
        }
    }

    // 1. Write engine/manifest.lock.tsv from MANIFEST.tsv enriched with verified status
    let mut lock_out = String::from("addr\tcrate\tmodule\tfn\tsource_file\tline\tstatus\n");
    let mut lock_count = 0usize;
    for (idx, line) in manifest_text.lines().enumerate() {
        if idx == 0 || line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 9 {
            continue;
        }
        let addr = cols[0].trim().to_ascii_lowercase();
        let crate_name = cols[1].trim();
        let module = cols[2].trim();
        let fn_name = cols[3].trim();
        let source_file = normalize_source_path(cols[4].trim());
        let src_line = cols[5].trim();
        let verified_status = status_by_addr
            .get(&addr)
            .map(|(s, _, _)| s.as_str())
            .unwrap_or("UNMAPPED");
        let _ = writeln!(
            lock_out,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}",
            addr, crate_name, module, fn_name, source_file, src_line, verified_status
        );
        lock_count += 1;
    }
    let lock_path = root.join("engine/manifest.lock.tsv");
    fs::write(&lock_path, lock_out)
        .map_err(|e| format!("failed to write {}: {}", lock_path.display(), e))?;

    // 2. Write engine/FIDELITY.md
    let mut fid = String::new();
    let _ = writeln!(fid, "# KrunkRust 1:1 fidelity ledger");
    let _ = writeln!(fid);
    let _ = writeln!(
        fid,
        "Generated from `meta/verify-1to1.tsv` by `tools/check_fidelity.rs --generate`."
    );
    let _ = writeln!(
        fid,
        "Only functions in the `PORTED_1TO1` list below are confirmed 1:1 engine ports."
    );
    let _ = writeln!(fid);
    let _ = writeln!(fid, "## Per-crate summary");
    let _ = writeln!(fid);
    let _ = writeln!(
        fid,
        "| Crate | Total | PORTED_1TO1 | PORTED_PARTIAL | MISSING | STUB_TODO | THUNK | UNMAPPED |"
    );
    let _ = writeln!(fid, "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |");

    let mut totals = CrateCounts::default();
    for (crate_name, c) in &crate_counts {
        totals.total += c.total;
        totals.ported_1to1 += c.ported_1to1;
        totals.ported_partial += c.ported_partial;
        totals.missing += c.missing;
        totals.stub_todo += c.stub_todo;
        totals.thunk += c.thunk;
        totals.unmapped += c.unmapped;
        let _ = writeln!(
            fid,
            "| `{}` | {} | {} | {} | {} | {} | {} | {} |",
            crate_name,
            c.total,
            c.ported_1to1,
            c.ported_partial,
            c.missing,
            c.stub_todo,
            c.thunk,
            c.unmapped
        );
    }
    let _ = writeln!(
        fid,
        "| **Total** | **{}** | **{}** | **{}** | **{}** | **{}** | **{}** | **{}** |",
        totals.total,
        totals.ported_1to1,
        totals.ported_partial,
        totals.missing,
        totals.stub_todo,
        totals.thunk,
        totals.unmapped
    );

    let _ = writeln!(fid);
    let _ = writeln!(
        fid,
        "## Confirmed PORTED_1TO1 functions ({})",
        ported_1to1_rows.len()
    );
    let _ = writeln!(fid);
    let _ = writeln!(fid, "| Addr | Crate | Module | Function | Rust location |");
    let _ = writeln!(fid, "| --- | --- | --- | --- | --- |");
    for (addr, crate_name, module, fn_name, rust_file, rust_line) in &ported_1to1_rows {
        let _ = writeln!(
            fid,
            "| `{}` | `{}` | `{}` | `{}` | `{}:{}` |",
            addr, crate_name, module, fn_name, rust_file, rust_line
        );
    }

    let fid_path = root.join("engine/FIDELITY.md");
    fs::write(&fid_path, fid)
        .map_err(|e| format!("failed to write {}: {}", fid_path.display(), e))?;

    // 3. Write engine/UNVERIFIED.md
    let all_locked_fns: BTreeSet<String> = manifest_text
        .lines()
        .skip(1)
        .filter_map(|l| l.split('\t').nth(3).map(|s| s.trim().to_string()))
        .collect();
    let sub_fns = index_engine_sub_fns(root);
    let mut untracked_by_crate: BTreeMap<String, usize> = BTreeMap::new();
    for (fn_name, rf) in &sub_fns {
        if !all_locked_fns.contains(fn_name) {
            *untracked_by_crate.entry(rf.crate_name.clone()).or_insert(0) += 1;
        }
    }

    let mut unv = String::new();
    let _ = writeln!(unv, "# Unverified engine crates");
    let _ = writeln!(unv);
    let _ = writeln!(
        unv,
        "Every crate listed below still has functions that are not `PORTED_1TO1`."
    );
    let _ = writeln!(
        unv,
        "`tools/check_fidelity.rs` reads the `Unverified` and `Untracked_sub` baseline columns from this file and exits `1` if any crate grows."
    );
    let _ = writeln!(unv);
    let _ = writeln!(
        unv,
        "| Crate | Total | PORTED_1TO1 | Unverified | Untracked_sub | PORTED_PARTIAL | MISSING | STUB_TODO | THUNK | UNMAPPED |"
    );
    let _ = writeln!(
        unv,
        "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    );
    for (crate_name, c) in &crate_counts {
        if c.unverified() > 0 {
            let untracked = *untracked_by_crate.get(crate_name).unwrap_or(&0);
            let _ = writeln!(
                unv,
                "| `{}` | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
                crate_name,
                c.total,
                c.ported_1to1,
                c.unverified(),
                untracked,
                c.ported_partial,
                c.missing,
                c.stub_todo,
                c.thunk,
                c.unmapped
            );
        }
    }

    let unv_path = root.join("engine/UNVERIFIED.md");
    fs::write(&unv_path, unv)
        .map_err(|e| format!("failed to write {}: {}", unv_path.display(), e))?;

    println!(
        "generated: {} ({} rows), {}, {}",
        lock_path.display(),
        lock_count,
        fid_path.display(),
        unv_path.display()
    );
    Ok(())
}

fn parse_lock_tsv(path: &Path) -> Result<Vec<LockRow>, String> {
    let text = fs::read_to_string(path)
        .map_err(|e| format!("failed to read {}: {}", path.display(), e))?;
    let mut rows = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        if idx == 0 || line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 7 {
            continue;
        }
        rows.push(LockRow {
            addr: cols[0].trim().to_ascii_lowercase(),
            crate_name: cols[1].trim().to_string(),
            fn_name: cols[3].trim().to_string(),
            status: cols[6].trim().to_string(),
        });
    }
    Ok(rows)
}

fn parse_unverified_md(path: &Path) -> Result<BTreeMap<String, (usize, usize)>, String> {
    let text = fs::read_to_string(path)
        .map_err(|e| format!("failed to read {}: {}", path.display(), e))?;
    let mut map = BTreeMap::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with("| `kr-") {
            continue;
        }
        let parts: Vec<&str> = trimmed.split('|').map(|s| s.trim()).collect();
        // | `kr-foo` | total | ported | unverified | untracked_sub | ...
        if parts.len() >= 6 {
            let crate_name = parts[1].trim_matches('`').to_string();
            if let (Ok(unv), Ok(untracked)) = (parts[4].parse::<usize>(), parts[5].parse::<usize>()) {
                map.insert(crate_name, (unv, untracked));
            }
        }
    }
    Ok(map)
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect_rs_files(&p, out);
        } else if p.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(p);
        }
    }
}

fn extract_balanced_braces(src: &str, open_brace: usize) -> Option<usize> {
    let bytes = src.as_bytes();
    let mut i = open_brace;
    let mut depth = 0i32;
    let mut in_str = false;
    let mut in_line_comment = false;
    let mut in_block_comment = 0usize;

    while i < bytes.len() {
        let b = bytes[i];
        if in_line_comment {
            if b == b'\n' {
                in_line_comment = false;
            }
            i += 1;
            continue;
        }
        if in_block_comment > 0 {
            if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
                in_block_comment += 1;
                i += 2;
                continue;
            }
            if b == b'*' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
                in_block_comment -= 1;
                i += 2;
                continue;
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
        if b == b'/' && i + 1 < bytes.len() {
            if bytes[i + 1] == b'/' {
                in_line_comment = true;
                i += 2;
                continue;
            }
            if bytes[i + 1] == b'*' {
                in_block_comment = 1;
                i += 2;
                continue;
            }
        }
        if b == b'"' {
            in_str = true;
            i += 1;
            continue;
        }
        if b == b'{' {
            depth += 1;
        } else if b == b'}' {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

fn index_engine_sub_fns(root: &Path) -> BTreeMap<String, RustSubFn> {
    let mut map: BTreeMap<String, RustSubFn> = BTreeMap::new();
    let engine_dir = root.join("engine");
    let Ok(entries) = fs::read_dir(&engine_dir) else {
        return map;
    };

    for entry in entries.flatten() {
        let crate_dir = entry.path();
        if !crate_dir.is_dir() {
            continue;
        }
        let Some(crate_name) = entry.file_name().to_str().map(|s| s.to_string()) else {
            continue;
        };
        let src_dir = crate_dir.join("src");
        if !src_dir.is_dir() {
            continue;
        }
        let mut files = Vec::new();
        collect_rs_files(&src_dir, &mut files);
        for file in files {
            let Ok(text) = fs::read_to_string(&file) else {
                continue;
            };
            let rel_file = file
                .strip_prefix(root)
                .unwrap_or(&file)
                .to_string_lossy()
                .replace('\\', "/");

            let bytes = text.as_bytes();
            let mut line_no = 1usize;
            let mut i = 0usize;
            while i < bytes.len() {
                if bytes[i] == b'\n' {
                    line_no += 1;
                    i += 1;
                    continue;
                }
                if bytes[i..].starts_with(b"fn sub_") {
                    let prev_ok = i == 0 || !bytes[i - 1].is_ascii_alphanumeric() && bytes[i - 1] != b'_';
                    if prev_ok {
                        let name_start = i + 3;
                        let mut name_end = name_start;
                        while name_end < bytes.len()
                            && (bytes[name_end].is_ascii_alphanumeric() || bytes[name_end] == b'_')
                        {
                            name_end += 1;
                        }
                        let fn_name = &text[name_start..name_end];
                        if let Some(brace_rel) = bytes[name_end..].iter().position(|&b| b == b'{') {
                            let open_brace = name_end + brace_rel;
                            if let Some(close_brace) = extract_balanced_braces(&text, open_brace) {
                                let body = text[open_brace + 1..close_brace].to_string();
                                let has_todo =
                                    body.contains("todo!(") || body.contains("unimplemented!(");
                                if !fn_name.contains("_part") {
                                    map.insert(
                                        fn_name.to_string(),
                                        RustSubFn {
                                            crate_name: crate_name.clone(),
                                            rel_file: rel_file.clone(),
                                            line: line_no,
                                            body,
                                            has_todo,
                                        },
                                    );
                                }
                            }
                        }
                    }
                }
                i += 1;
            }
        }
    }
    map
}

fn strip_comments_and_extract(code: &str, is_c: bool) -> (BTreeSet<Lit>, BTreeSet<String>, usize) {
    let mut lits = BTreeSet::new();
    let mut calls = BTreeSet::new();
    let mut stmts = 0usize;

    let bytes = code.as_bytes();
    let mut i = 0usize;
    let mut clean = String::with_capacity(code.len());

    while i < bytes.len() {
        if bytes[i] == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if bytes[i] == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(bytes.len());
            continue;
        }
        if bytes[i] == b'"' {
            i += 1;
            let mut s = String::new();
            while i < bytes.len() && bytes[i] != b'"' {
                if bytes[i] == b'\\' && i + 1 < bytes.len() {
                    s.push(bytes[i + 1] as char);
                    i += 2;
                } else {
                    s.push(bytes[i] as char);
                    i += 1;
                }
            }
            if i < bytes.len() {
                i += 1;
            }
            lits.insert(Lit::Str(s));
            clean.push(' ');
            continue;
        }
        clean.push(bytes[i] as char);
        i += 1;
    }

    for line in clean.lines() {
        let t = line.trim();
        if t.is_empty() || t == "{" || t == "}" {
            continue;
        }
        stmts += 1;
    }

    let cbytes = clean.as_bytes();
    let mut j = 0usize;
    let keywords: [&str; 12] = [
        "if", "for", "while", "switch", "return", "sizeof", "match", "loop", "let", "mut", "as",
        "unsafe",
    ];
    while j < cbytes.len() {
        if cbytes[j].is_ascii_alphabetic() || cbytes[j] == b'_' {
            let start = j;
            while j < cbytes.len() && (cbytes[j].is_ascii_alphanumeric() || cbytes[j] == b'_') {
                j += 1;
            }
            let ident = &clean[start..j];
            let mut k = j;
            while k < cbytes.len() && cbytes[k].is_ascii_whitespace() {
                k += 1;
            }
            if k < cbytes.len() && cbytes[k] == b'(' && !keywords.contains(&ident) {
                if ident.starts_with("sub_") || (!is_c && ident.contains("sub_")) {
                    calls.insert(ident.to_string());
                }
            }
            continue;
        }
        if cbytes[j].is_ascii_digit() {
            let start = j;
            if j + 1 < cbytes.len() && cbytes[j] == b'0' && (cbytes[j + 1] == b'x' || cbytes[j + 1] == b'X') {
                j += 2;
                while j < cbytes.len() && (cbytes[j].is_ascii_hexdigit() || cbytes[j] == b'_') {
                    j += 1;
                }
                let hex = clean[start + 2..j].replace('_', "");
                if let Ok(v) = i128::from_str_radix(&hex, 16) {
                    lits.insert(Lit::Int(v));
                }
            } else {
                while j < cbytes.len() && (cbytes[j].is_ascii_digit() || cbytes[j] == b'_') {
                    j += 1;
                }
                let dec = clean[start..j].replace('_', "");
                if let Ok(v) = dec.parse::<i128>() {
                    lits.insert(Lit::Int(v));
                }
            }
            continue;
        }
        j += 1;
    }

    (lits, calls, stmts)
}

fn find_c_ground_truth(root: &Path, addr: &str) -> Option<PathBuf> {
    let prefix = format!("{}_", addr);
    for dir in [
        root.join("meta/ida-playable"),
        PathBuf::from("/home/dev/src/krunker-rs/_meta/ida-playable"),
    ] {
        if let Ok(entries) = fs::read_dir(&dir) {
            for entry in entries.flatten() {
                if let Some(name) = entry.file_name().to_str() {
                    if name.starts_with(&prefix) && name.ends_with(".c") {
                        return Some(entry.path());
                    }
                }
            }
        }
    }
    None
}

fn check_fidelity(root: &Path) -> Result<(), String> {
    let lock_path = root.join("engine/manifest.lock.tsv");
    let unv_path = root.join("engine/UNVERIFIED.md");

    let lock_rows = parse_lock_tsv(&lock_path)?;
    let unv_baselines = parse_unverified_md(&unv_path)?;
    let sub_fns = index_engine_sub_fns(root);

    let mut regressions: Vec<String> = Vec::new();
    let mut locked_1to1_count = 0usize;
    let mut verified_1to1_count = 0usize;

    // Track all known locked sub_* across the entire workspace (a function may be
    // attributed to crate A in MANIFEST.tsv while its Rust body lives in crate B).
    let mut all_locked_fns: BTreeSet<String> = BTreeSet::new();
    let mut locked_unverified_by_crate: BTreeMap<String, usize> = BTreeMap::new();

    for row in &lock_rows {
        all_locked_fns.insert(row.fn_name.clone());

        if row.status == "PORTED_1TO1" {
            locked_1to1_count += 1;
            let Some(rf) = sub_fns.get(&row.fn_name) else {
                regressions.push(format!(
                    "REGRESSION {} ({} in {}): function missing from engine/*/src/**",
                    row.addr, row.fn_name, row.crate_name
                ));
                continue;
            };
            if rf.has_todo {
                regressions.push(format!(
                    "REGRESSION {} ({} at {}:{}): contains todo!()/unimplemented!() stub",
                    row.addr, row.fn_name, rf.rel_file, rf.line
                ));
                continue;
            }
            if let Some(c_path) = find_c_ground_truth(root, &row.addr) {
                if let Ok(c_text) = fs::read_to_string(&c_path) {
                    if let Some(open) = c_text.find('{') {
                        if let Some(close) = extract_balanced_braces(&c_text, open) {
                            let c_body = &c_text[open + 1..close];
                            let (c_lits, c_calls, c_stmts) = strip_comments_and_extract(c_body, true);
                            let (r_lits, r_calls, r_stmts) = strip_comments_and_extract(&rf.body, false);

                            let missing_lits: Vec<_> = c_lits.difference(&r_lits).collect();
                            let missing_calls: Vec<_> = c_calls.difference(&r_calls).collect();
                            let cov_ok = c_stmts == 0 || (r_stmts as f64) / (c_stmts as f64) >= 0.9;

                            if !missing_lits.is_empty() || !missing_calls.is_empty() || !cov_ok {
                                regressions.push(format!(
                                    "REGRESSION {} ({} at {}:{}): missing_lits={} missing_calls={} stmts={}/{}",
                                    row.addr,
                                    row.fn_name,
                                    rf.rel_file,
                                    rf.line,
                                    missing_lits.len(),
                                    missing_calls.len(),
                                    r_stmts,
                                    c_stmts
                                ));
                                continue;
                            }
                        }
                    }
                }
            }
            verified_1to1_count += 1;
        } else {
            *locked_unverified_by_crate
                .entry(row.crate_name.clone())
                .or_insert(0) += 1;
        }
    }

    // Check if any crate listed in engine/UNVERIFIED.md grew (manifest unverified or extra untracked sub_* functions)
    let mut growth_errors: Vec<String> = Vec::new();
    for (crate_name, (base_unv, base_untracked)) in &unv_baselines {
        let locked_unv = *locked_unverified_by_crate.get(crate_name).unwrap_or(&0);
        let mut extra_untracked = 0usize;
        for (fn_name, rf) in &sub_fns {
            if &rf.crate_name == crate_name && !all_locked_fns.contains(fn_name) {
                extra_untracked += 1;
            }
        }
        if locked_unv > *base_unv || extra_untracked > *base_untracked {
            growth_errors.push(format!(
                "UNVERIFIED GROWTH {}: locked_unverified={}/{} untracked_sub={}/{}",
                crate_name, locked_unv, base_unv, extra_untracked, base_untracked
            ));
        }
    }

    println!(
        "check_fidelity: locked_total={} PORTED_1TO1={}/{} unverified_crates={} regressions={} growth_errors={}",
        lock_rows.len(),
        verified_1to1_count,
        locked_1to1_count,
        unv_baselines.len(),
        regressions.len(),
        growth_errors.len()
    );

    for r in &regressions {
        eprintln!("  {}", r);
    }
    for g in &growth_errors {
        eprintln!("  {}", g);
    }

    if !regressions.is_empty() || !growth_errors.is_empty() {
        return Err(format!(
            "fidelity gate failed ({} regressions, {} unverified crate growth violations)",
            regressions.len(),
            growth_errors.len()
        ));
    }

    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut generate = false;
    let mut root_override: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--generate" => generate = true,
            "--root" => {
                if i + 1 < args.len() {
                    root_override = Some(PathBuf::from(&args[i + 1]));
                    i += 1;
                }
            }
            "-h" | "--help" => {
                println!("Usage: check_fidelity [--generate] [--root <dir>]");
                process::exit(0);
            }
            other => {
                eprintln!("unknown argument: {}", other);
                process::exit(2);
            }
        }
        i += 1;
    }

    let root = root_override.unwrap_or_else(find_repo_root);
    let res = if generate {
        generate_fidelity_files(&root)
    } else {
        check_fidelity(&root)
    };

    if let Err(e) = res {
        eprintln!("error: {}", e);
        process::exit(1);
    }
}
