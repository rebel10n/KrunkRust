// KrunkRust Fidelity Gate (pure Rust, std-only)
//
// Modes:
//   check_fidelity [--root <dir>]            Unpacks meta/ida-playable/bodies.tar.gz, runs tools/verify_1to1.rs
//                                            against engine/*/src/**, and exits 1 if any PORTED_1TO1 function
//                                            regresses or any crate listed in engine/UNVERIFIED.md grows.
//   check_fidelity --generate [--root <dir>] Regenerates engine/FIDELITY.md, engine/UNVERIFIED.md, and
//                                            engine/manifest.lock.tsv from meta/verify-1to1.tsv and MANIFEST.tsv.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fmt::Write as FmtWrite;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{self, Command};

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
    stubbed: usize,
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
            "STUBBED" => self.stubbed += 1,
            "MISSING" => self.missing += 1,
            "STUB_TODO" => self.stub_todo += 1,
            "THUNK" => self.thunk += 1,
            "UNMAPPED" => self.unmapped += 1,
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

fn normalize_source_path(p: &str) -> String {
    if let Some(rest) = p.strip_prefix("crates/") {
        format!("engine/{}", rest)
    } else {
        p.to_string()
    }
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

fn index_engine_sub_fn_crates(root: &Path) -> BTreeMap<String, String> {
    let mut map: BTreeMap<String, String> = BTreeMap::new();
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
            let bytes = text.as_bytes();
            let mut i = 0usize;
            while i < bytes.len() {
                if bytes[i..].starts_with(b"fn sub_") {
                    let prev_ok =
                        i == 0 || (!bytes[i - 1].is_ascii_alphanumeric() && bytes[i - 1] != b'_');
                    if prev_ok {
                        let name_start = i + 3;
                        let mut name_end = name_start;
                        while name_end < bytes.len()
                            && (bytes[name_end].is_ascii_alphanumeric() || bytes[name_end] == b'_')
                        {
                            name_end += 1;
                        }
                        let fn_name = &text[name_start..name_end];
                        if !fn_name.contains("_part") {
                            map.insert(fn_name.to_string(), crate_name.clone());
                        }
                    }
                }
                i += 1;
            }
        }
    }
    map
}

fn generate_fidelity_files(root: &Path) -> Result<(), String> {
    let verify_tsv_path = root.join("meta/verify-1to1.tsv");
    let manifest_tsv_path = root.join("meta/ida-playable/MANIFEST.tsv");

    let verify_text = fs::read_to_string(&verify_tsv_path)
        .map_err(|e| format!("failed to read {}: {}", verify_tsv_path.display(), e))?;
    let manifest_text = fs::read_to_string(&manifest_tsv_path)
        .map_err(|e| format!("failed to read {}: {}", manifest_tsv_path.display(), e))?;

    let mut status_by_addr: BTreeMap<String, (String, String, String)> = BTreeMap::new();
    let mut crate_counts: BTreeMap<String, CrateCounts> = BTreeMap::new();
    let mut ported_1to1_rows: Vec<(String, String, String, String, String, String)> = Vec::new();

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

    // 1. Write engine/manifest.lock.tsv
    let mut lock_out = String::from("addr\tcrate\tmodule\tfn\tsource_file\tline\tstatus\n");
    let mut lock_count = 0usize;
    let mut all_locked_fns: BTreeSet<String> = BTreeSet::new();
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
        all_locked_fns.insert(fn_name.to_string());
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
        "Only functions in the `PORTED_1TO1` list below pass literal, call, coverage, and stub/placeholder checks."
    );
    let _ = writeln!(fid);
    let _ = writeln!(fid, "## What 1:1 means here");
    let _ = writeln!(fid);
    let _ = writeln!(
        fid,
        "A mechanical Hex-Rays transpile translates C syntax into compiling Rust with placeholder callee closures (`|_a: &[i64]| -> i64 {{ let mut _r = 0_i64; for &v in _a {{ _r ^= v; }} _r }}`), discarded tuple writes (`let _ = ((...));`), `/* unrecovered variant */` branches, empty comment-only bodies (`rust_stmts == 0`), constant-folded dead branches (`(0_i64 & ...)`), or commented-out C calls (`// function_...`, `// sub_...(...)`, `// __asm_...`, `// *(int...`). Those rows are classified `STUBBED` and rejected from `PORTED_1TO1` by `tools/verify_1to1.rs` and `tools/check_fidelity.rs`."
    );
    let _ = writeln!(
        fid,
        "A row is `PORTED_1TO1` only when it contains none of those placeholder markers and matches the C body literals, calls, and >=90% statement coverage. Even that automated gate checks structural match rather than runtime equivalence: `3` of the `4` remaining `PORTED_1TO1` rows (`0xa78aa0` via `(0_i64 == 0_i64)` at `engine/kr-entity/src/sys.rs:20568`, `0xb023e0`, `0x10e5ff0`) are mechanical arithmetic, dead-branch, or `return 0_i64;` bodies, leaving only `0xf0e0c4` (`loadout.rs:349`, pure range check) as plausibly real logic and **`0` hand-verified executable 1:1 ports** confirmed against the shipped binary. Independent classification in `meta/verify-1to1.truth.tsv` (final idempotent run `2a81463`) reports `PORTED_1TO1=3`, `PORTED_PARTIAL=60`, `STUBBED=2325` (`1395 TRANSPILE_WITH_STUBS` + `930 DEAD_CODE`), `EMPTY=4` (`0x68c570`, `0x71c020`, `0xf65920`, `0xdaacbb`, folded into `STUBBED` below), `STUB_TODO=442`, `THUNK=13`, `UNMAPPED=10`, with `xor_stubs=37119`, `dropped_writes=72737`, `unrecovered=5988`, `dead_branches=9636`, and `commented_c=57135`. In-house `kr-server` (`46` `PORTED_PARTIAL`, `59` `UNMAPPED`) and `kr-snapshot` (`31` `UNMAPPED`) routines are tracked in `meta/server-snapshot-ledger.tsv` (`PORTED_1TO1 = 0`)."
    );
    let _ = writeln!(fid);
    let _ = writeln!(fid, "## Per-crate summary");
    let _ = writeln!(fid);
    let _ = writeln!(
        fid,
        "| Crate | Total | PORTED_1TO1 | PORTED_PARTIAL | STUBBED | MISSING | STUB_TODO | THUNK | UNMAPPED |"
    );
    let _ = writeln!(fid, "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |");

    let mut totals = CrateCounts::default();
    for (crate_name, c) in &crate_counts {
        totals.total += c.total;
        totals.ported_1to1 += c.ported_1to1;
        totals.ported_partial += c.ported_partial;
        totals.stubbed += c.stubbed;
        totals.missing += c.missing;
        totals.stub_todo += c.stub_todo;
        totals.thunk += c.thunk;
        totals.unmapped += c.unmapped;
        let _ = writeln!(
            fid,
            "| `{}` | {} | {} | {} | {} | {} | {} | {} | {} |",
            crate_name,
            c.total,
            c.ported_1to1,
            c.ported_partial,
            c.stubbed,
            c.missing,
            c.stub_todo,
            c.thunk,
            c.unmapped
        );
    }
    let _ = writeln!(
        fid,
        "| **Total** | **{}** | **{}** | **{}** | **{}** | **{}** | **{}** | **{}** | **{}** |",
        totals.total,
        totals.ported_1to1,
        totals.ported_partial,
        totals.stubbed,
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
    let sub_fn_crates = index_engine_sub_fn_crates(root);
    let mut untracked_by_crate: BTreeMap<String, usize> = BTreeMap::new();
    for (fn_name, crate_name) in &sub_fn_crates {
        if !all_locked_fns.contains(fn_name) {
            *untracked_by_crate.entry(crate_name.clone()).or_insert(0) += 1;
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
        "| Crate | Total | PORTED_1TO1 | Unverified | Untracked_sub | PORTED_PARTIAL | STUBBED | MISSING | STUB_TODO | THUNK | UNMAPPED |"
    );
    let _ = writeln!(
        unv,
        "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    );
    for (crate_name, c) in &crate_counts {
        if c.unverified() > 0 {
            let untracked = *untracked_by_crate.get(crate_name).unwrap_or(&0);
            let _ = writeln!(
                unv,
                "| `{}` | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
                crate_name,
                c.total,
                c.ported_1to1,
                c.unverified(),
                untracked,
                c.ported_partial,
                c.stubbed,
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
        if parts.len() >= 6 {
            let crate_name = parts[1].trim_matches('`').to_string();
            if let (Ok(unv), Ok(untracked)) =
                (parts[4].parse::<usize>(), parts[5].parse::<usize>())
            {
                map.insert(crate_name, (unv, untracked));
            }
        }
    }
    Ok(map)
}

fn run_self_contained_verify(root: &Path, tmp_dir: &Path) -> Result<PathBuf, String> {
    let bodies_dir = tmp_dir.join("ida-playable");
    fs::create_dir_all(&bodies_dir)
        .map_err(|e| format!("failed to create {}: {}", bodies_dir.display(), e))?;

    let archive = root.join("meta/ida-playable/bodies.tar.gz");
    if !archive.is_file() {
        return Err(format!("missing self-contained C archive {}", archive.display()));
    }
    let tar_status = Command::new("tar")
        .arg("-xzf")
        .arg(&archive)
        .arg("-C")
        .arg(&bodies_dir)
        .status()
        .map_err(|e| format!("failed to execute tar: {}", e))?;
    if !tar_status.success() {
        return Err(format!("tar failed unpacking {}", archive.display()));
    }

    // Rewrite MANIFEST.tsv c_path entries to point to unpacked bodies_dir
    let orig_manifest = root.join("meta/ida-playable/MANIFEST.tsv");
    let manifest_text = fs::read_to_string(&orig_manifest)
        .map_err(|e| format!("failed to read {}: {}", orig_manifest.display(), e))?;
    let rewritten_manifest = tmp_dir.join("MANIFEST.tsv");
    let mut out = String::with_capacity(manifest_text.len());
    for (idx, line) in manifest_text.lines().enumerate() {
        if idx == 0 || line.trim().is_empty() {
            out.push_str(line);
            out.push('\n');
            continue;
        }
        let mut cols: Vec<String> = line.split('\t').map(|s| s.to_string()).collect();
        if cols.len() >= 8 {
            let fname = Path::new(&cols[7])
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or(&cols[7]);
            cols[7] = bodies_dir.join(fname).to_string_lossy().to_string();
        }
        out.push_str(&cols.join("\t"));
        out.push('\n');
    }
    fs::write(&rewritten_manifest, out)
        .map_err(|e| format!("failed to write {}: {}", rewritten_manifest.display(), e))?;

    // Compile tools/verify_1to1.rs into tmp_dir and run it against root
    let verify_src = root.join("tools/verify_1to1.rs");
    let verify_bin = tmp_dir.join(if cfg!(windows) {
        "verify_1to1.exe"
    } else {
        "verify_1to1"
    });
    let rustc_status = Command::new("rustc")
        .arg("-O")
        .arg(&verify_src)
        .arg("-o")
        .arg(&verify_bin)
        .status()
        .map_err(|e| format!("failed to spawn rustc: {}", e))?;
    if !rustc_status.success() {
        return Err(format!("failed to compile {}", verify_src.display()));
    }

    let live_tsv = tmp_dir.join("live-verify-1to1.tsv");
    let live_md = tmp_dir.join("live-VERIFY-1TO1.md");
    let run_status = Command::new(&verify_bin)
        .arg("--root")
        .arg(root)
        .arg("--manifest")
        .arg(&rewritten_manifest)
        .arg("--out")
        .arg(&live_tsv)
        .arg("--md")
        .arg(&live_md)
        .status()
        .map_err(|e| format!("failed to run {}: {}", verify_bin.display(), e))?;
    if !run_status.success() {
        return Err("verify_1to1 returned non-zero exit status".to_string());
    }

    Ok(live_tsv)
}

fn check_fidelity(root: &Path) -> Result<(), String> {
    let lock_path = root.join("engine/manifest.lock.tsv");
    let unv_path = root.join("engine/UNVERIFIED.md");

    let lock_rows = parse_lock_tsv(&lock_path)?;
    let unv_baselines = parse_unverified_md(&unv_path)?;

    let tmp_dir = env::temp_dir().join(format!("krunkrust-fidelity-{}", process::id()));
    let _ = fs::remove_dir_all(&tmp_dir);
    fs::create_dir_all(&tmp_dir)
        .map_err(|e| format!("failed to create {}: {}", tmp_dir.display(), e))?;

    let live_tsv_res = run_self_contained_verify(root, &tmp_dir);
    let live_tsv_path = match live_tsv_res {
        Ok(p) => p,
        Err(e) => {
            let _ = fs::remove_dir_all(&tmp_dir);
            return Err(e);
        }
    };

    let live_text = fs::read_to_string(&live_tsv_path)
        .map_err(|e| format!("failed to read {}: {}", live_tsv_path.display(), e))?;
    let _ = fs::remove_dir_all(&tmp_dir);

    let mut live_status_by_addr: BTreeMap<String, String> = BTreeMap::new();
    let mut live_unverified_by_crate: BTreeMap<String, usize> = BTreeMap::new();
    let mut live_1to1_total = 0usize;
    let mut live_stubbed_total = 0usize;
    let mut stub_violations: Vec<String> = Vec::new();

    for (idx, line) in live_text.lines().enumerate() {
        if idx == 0 || line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 8 {
            continue;
        }
        let addr = cols[0].trim().to_ascii_lowercase();
        let crate_name = cols[1].trim().to_string();
        let status = cols[7].trim().to_string();
        let notes = if cols.len() >= 16 { cols[15].trim() } else { "" };
        if status == "PORTED_1TO1" {
            if notes.contains("stub_markers=[") {
                stub_violations.push(format!(
                    "STUB VIOLATION {} (in {}): marked PORTED_1TO1 with {}",
                    addr, crate_name, notes
                ));
            }
            live_1to1_total += 1;
        } else {
            if status == "STUBBED" {
                live_stubbed_total += 1;
            }
            *live_unverified_by_crate.entry(crate_name).or_insert(0) += 1;
        }
        live_status_by_addr.insert(addr, status);
    }

    let mut regressions: Vec<String> = Vec::new();
    let mut locked_1to1_count = 0usize;
    let mut all_locked_fns: BTreeSet<String> = BTreeSet::new();

    for row in &lock_rows {
        all_locked_fns.insert(row.fn_name.clone());
        if row.status == "PORTED_1TO1" {
            locked_1to1_count += 1;
            let live_status = live_status_by_addr
                .get(&row.addr)
                .map(|s| s.as_str())
                .unwrap_or("MISSING");
            if live_status != "PORTED_1TO1" {
                regressions.push(format!(
                    "REGRESSION {} ({} in {}): locked PORTED_1TO1 -> live {}",
                    row.addr, row.fn_name, row.crate_name, live_status
                ));
            }
        }
    }

    // Check unverified crate growth
    let sub_fn_crates = index_engine_sub_fn_crates(root);
    let mut untracked_by_crate: BTreeMap<String, usize> = BTreeMap::new();
    for (fn_name, crate_name) in &sub_fn_crates {
        if !all_locked_fns.contains(fn_name) {
            *untracked_by_crate.entry(crate_name.clone()).or_insert(0) += 1;
        }
    }

    let mut growth_errors: Vec<String> = Vec::new();
    for (crate_name, (base_unv, base_untracked)) in &unv_baselines {
        let cur_unv = *live_unverified_by_crate.get(crate_name).unwrap_or(&0);
        let cur_untracked = *untracked_by_crate.get(crate_name).unwrap_or(&0);
        if cur_unv > *base_unv || cur_untracked > *base_untracked {
            growth_errors.push(format!(
                "UNVERIFIED GROWTH {}: live_unverified={}/{} untracked_sub={}/{}",
                crate_name, cur_unv, base_unv, cur_untracked, base_untracked
            ));
        }
    }

    println!(
        "check_fidelity: locked_total={} locked_1to1={} live_1to1={} stubbed={} unverified_crates={} regressions={} growth_errors={} stub_violations={}",
        lock_rows.len(),
        locked_1to1_count,
        live_1to1_total,
        live_stubbed_total,
        unv_baselines.len(),
        regressions.len(),
        growth_errors.len(),
        stub_violations.len()
    );

    for r in &regressions {
        eprintln!("  {}", r);
    }
    for g in &growth_errors {
        eprintln!("  {}", g);
    }
    for s in &stub_violations {
        eprintln!("  {}", s);
    }

    if !regressions.is_empty() || !growth_errors.is_empty() || !stub_violations.is_empty() {
        return Err(format!(
            "fidelity gate failed ({} regressions, {} unverified crate growth violations, {} stub violations)",
            regressions.len(),
            growth_errors.len(),
            stub_violations.len()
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
