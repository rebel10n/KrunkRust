// Pure Rust stub enumerator and RetDec index flusher for krunker-rs.
//
// 1. Scans `/home/dev/src/krunker-rs/crates/*/src/**/*.rs` for remaining native `todo!()` stubs
//    and writes `/home/dev/src/krunker-rs/_meta/remaining-stubs.tsv`.
// 2. Scans `/home/dev/src/krunker-beta/decompile/retdec/kr-*/*.c` and writes
//    `/home/dev/src/krunker-rs/_meta/retdec-index.tsv` in the format read by `_tools/decomp_to_rust.rs`.
// 3. Removes `/home/dev/src/krunker-beta/decompile/retdec/_tmp` if it exists and is empty.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

const WORKSPACE_ROOT: &str = "/home/dev/src/krunker-rs";
const CRATES_DIR: &str = "/home/dev/src/krunker-rs/crates";
const REMAINING_STUBS_TSV: &str = "/home/dev/src/krunker-rs/_meta/remaining-stubs.tsv";
const RETDEC_ROOT: &str = "/home/dev/src/krunker-beta/decompile/retdec";
const RETDEC_INDEX_TSV: &str = "/home/dev/src/krunker-rs/_meta/retdec-index.tsv";
const RETDEC_TMP_DIR: &str = "/home/dev/src/krunker-beta/decompile/retdec/_tmp";

const HAND_DECOMPILED_ADDRS: &[&str] = &[
    "0x8379a0", // crates/kr-net/src/client_manager.rs:326
    "0xb7e0e0", // crates/kr-protocol/src/demo.rs:484
    "0x8f4ae0", // crates/kr-assets/src/geometry.rs:108
    "0x6846c0", // crates/kr-render/src/scene.rs:723
    "0x8bab80", // crates/kr-services/src/entrypoints.rs:89
];

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct StubRow {
    crate_name: String,
    source_file: String,
    fn_ident: String,
    addr_hex: String,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct RetdecRow {
    crate_name: String,
    source_file: String,
    line: String,
    addr: String,
    size: u64,
    confidence: String,
    c_path: String,
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            collect_rs_files(&p, out);
        } else if p.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(p);
        }
    }
}

fn extract_fn_ident(line: &str) -> Option<String> {
    let t = line.trim();
    if t.starts_with("//") {
        return None;
    }
    let fn_pos = t.find("fn ")?;
    // Ensure "fn " is a keyword boundary
    if fn_pos > 0 {
        let prev = t.as_bytes()[fn_pos - 1];
        if prev.is_ascii_alphanumeric() || prev == b'_' {
            return None;
        }
    }
    let after = t[fn_pos + 3..].trim_start();
    let end = after
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(after.len());
    if end == 0 {
        return None;
    }
    Some(after[..end].to_string())
}

fn extract_addr_from_comment(line: &str) -> Option<String> {
    let idx = line.find("addr=0x")?;
    let rest = &line[idx + 5..];
    let end = rest
        .find(|c: char| !(c.is_ascii_hexdigit() || c == 'x' || c == 'X'))
        .unwrap_or(rest.len());
    if end <= 2 {
        return None;
    }
    Some(rest[..end].to_lowercase())
}

fn is_hex_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn scan_stubs() -> (Vec<StubRow>, usize, usize) {
    let hand_set: BTreeSet<&str> = HAND_DECOMPILED_ADDRS.iter().copied().collect();
    let mut rows: Vec<StubRow> = Vec::new();
    let mut skipped_non_native = 0usize;
    let mut skipped_hand = 0usize;

    let Ok(rd) = fs::read_dir(CRATES_DIR) else {
        panic!("Failed to read {}", CRATES_DIR);
    };
    let mut crate_dirs: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    crate_dirs.sort();

    for cdir in crate_dirs {
        let crate_name = match cdir.file_name().and_then(|n| n.to_str()) {
            Some(n) => n.to_string(),
            None => continue,
        };
        let src_dir = cdir.join("src");
        if !src_dir.is_dir() {
            continue;
        }
        let mut rs_files = Vec::new();
        collect_rs_files(&src_dir, &mut rs_files);

        for rs_path in rs_files {
            let Ok(text) = fs::read_to_string(&rs_path) else {
                continue;
            };
            let rel_source = rs_path
                .strip_prefix(WORKSPACE_ROOT)
                .unwrap_or(&rs_path)
                .to_string_lossy()
                .to_string();

            let lines: Vec<&str> = text.lines().collect();
            for i in 0..lines.len() {
                if !lines[i].contains("todo!(") {
                    continue;
                }
                // Walk backward up to 8 lines to find enclosing `fn <ident>`
                let mut fn_idx = None;
                let mut fn_ident = None;
                let back_limit = i.saturating_sub(8);
                for j in (back_limit..=i).rev() {
                    if let Some(ident) = extract_fn_ident(lines[j]) {
                        fn_idx = Some(j);
                        fn_ident = Some(ident);
                        break;
                    }
                    if j < i && lines[j].trim() == "}" {
                        break;
                    }
                }
                let (Some(fidx), Some(ident)) = (fn_idx, fn_ident) else {
                    skipped_non_native += 1;
                    continue;
                };

                // Look backward up to 6 lines before `fn` for `addr=0x...` comment
                let mut addr_hex = None;
                let cmt_limit = fidx.saturating_sub(6);
                for j in (cmt_limit..fidx).rev() {
                    let t = lines[j].trim();
                    if t.is_empty() || t == "}" {
                        break;
                    }
                    if let Some(a) = extract_addr_from_comment(t) {
                        addr_hex = Some(a);
                        break;
                    }
                }
                if addr_hex.is_none() {
                    if let Some(hex_part) = ident.strip_prefix("sub_") {
                        if is_hex_digits(hex_part) {
                            addr_hex = Some(format!("0x{}", hex_part.to_lowercase()));
                        }
                    }
                }

                let Some(addr) = addr_hex else {
                    skipped_non_native += 1;
                    continue;
                };

                if hand_set.contains(addr.as_str()) {
                    skipped_hand += 1;
                    continue;
                }

                rows.push(StubRow {
                    crate_name: crate_name.clone(),
                    source_file: rel_source.clone(),
                    fn_ident: ident,
                    addr_hex: addr,
                });
            }
        }
    }

    rows.sort();
    rows.dedup();
    (rows, skipped_non_native, skipped_hand)
}

fn parse_retdec_c_header(path: &Path) -> Option<RetdecRow> {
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

    Some(RetdecRow {
        crate_name,
        source_file,
        line,
        addr,
        size,
        confidence,
        c_path: path.to_string_lossy().to_string(),
    })
}

fn scan_retdec() -> Vec<RetdecRow> {
    let mut rows = Vec::new();
    let mut seen_addrs: BTreeSet<String> = BTreeSet::new();
    let root = Path::new(RETDEC_ROOT);
    let Ok(rd) = fs::read_dir(root) else {
        panic!("Failed to read {}", RETDEC_ROOT);
    };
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
        let Ok(files) = fs::read_dir(&cdir) else {
            continue;
        };
        let mut cfiles: Vec<PathBuf> = files
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("c"))
            .collect();
        cfiles.sort();
        for cf in cfiles {
            if let Some(row) = parse_retdec_c_header(&cf) {
                if seen_addrs.insert(row.addr.clone()) {
                    rows.push(row);
                }
            }
        }
    }
    rows
}

fn main() {
    // 1. Enumerate remaining native todo!() stubs
    let (stubs, skipped_non_native, skipped_hand) = scan_stubs();
    let unique_addrs: BTreeSet<&str> = stubs.iter().map(|r| r.addr_hex.as_str()).collect();

    let mut stubs_out = String::from("crate\tsource_file\tfn_ident\taddr\n");
    for r in &stubs {
        stubs_out.push_str(&format!(
            "{}\t{}\t{}\t{}\n",
            r.crate_name, r.source_file, r.fn_ident, r.addr_hex
        ));
    }
    fs::write(REMAINING_STUBS_TSV, &stubs_out).expect("Failed to write remaining-stubs.tsv");
    println!(
        "remaining-stubs.tsv: {} rows, {} unique addrs (skipped {} non-native/wasm stubs, {} hand-decompiled)",
        stubs.len(),
        unique_addrs.len(),
        skipped_non_native,
        skipped_hand
    );

    // 2. Flush retdec-index.tsv
    let retdec_rows = scan_retdec();
    let mut retdec_out =
        String::from("crate\tsource_file\tline\taddr\tsize\tconfidence\tc_path\n");
    for r in &retdec_rows {
        retdec_out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            r.crate_name, r.source_file, r.line, r.addr, r.size, r.confidence, r.c_path
        ));
    }
    fs::write(RETDEC_INDEX_TSV, &retdec_out).expect("Failed to write retdec-index.tsv");
    println!("retdec-index.tsv: {} rows", retdec_rows.len());

    // 3. Remove empty retdec/_tmp if present
    let tmp_path = Path::new(RETDEC_TMP_DIR);
    if tmp_path.is_dir() {
        match fs::read_dir(tmp_path) {
            Ok(mut rd) => {
                if rd.next().is_none() {
                    if let Err(e) = fs::remove_dir(tmp_path) {
                        eprintln!("warn: failed to remove empty {}: {}", RETDEC_TMP_DIR, e);
                    } else {
                        println!("removed empty {}", RETDEC_TMP_DIR);
                    }
                } else {
                    println!("kept non-empty {}", RETDEC_TMP_DIR);
                }
            }
            Err(e) => eprintln!("warn: failed to inspect {}: {}", RETDEC_TMP_DIR, e),
        }
    }
}
