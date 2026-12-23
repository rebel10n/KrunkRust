// Pure Rust workspace extractor and generator for krunker-rs.
// Scans shipped Krunker beta binaries directly for `crates/<crate>/src/<path>.rs`
// strings, derives the Rust module tree, generates the Cargo workspace and source
// skeleton, and emits `_meta/` reports (JSON, TSV, text, Markdown) using a
// hand-rolled JSON serializer with zero external crate dependencies.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

const WORKSPACE_ROOT: &str = "/home/dev/src/krunker-rs";
const BETA_ROOT: &str = "/home/dev/src/krunker-beta";

struct BinarySpec {
    label: &'static str,
    rel_path: &'static str,
}

const BINARIES: &[BinarySpec] = &[
    BinarySpec {
        label: "linux-x64-krunker",
        rel_path: "builds/_unpacked/krunker-10.0.11-b37160-linux-x64.tar.gz/krunker-linux-x64/krunker",
    },
    BinarySpec {
        label: "windows-x64-krunker.exe",
        rel_path: "builds/_unpacked/krunker-10.0.11-b37160-windows-x64.zip/krunker-windows-x64/krunker.exe",
    },
    BinarySpec {
        label: "macos-arm64-krunker",
        rel_path: "builds/_unpacked/krunker-10.0.11-b37160-macos-arm64.zip/Krunker Beta.app/Contents/MacOS/krunker",
    },
    BinarySpec {
        label: "macos-x86_64-krunker",
        rel_path: "builds/_unpacked/krunker-10.0.11-b37160-macos-x86_64.zip/Krunker Beta.app/Contents/MacOS/krunker",
    },
    BinarySpec {
        label: "linux-x64-launcher",
        rel_path: "builds/krunker-10.0.11-b37160-launcher-linux-x64",
    },
    BinarySpec {
        label: "windows-x64-launcher.exe",
        rel_path: "builds/krunker-10.0.11-b37160-launcher-windows-x64.exe",
    },
    BinarySpec {
        label: "macos-arm64-launcher",
        rel_path: "builds/_unpacked/krunker-10.0.11-b37160-launcher-macos-arm64.zip/Krunker Beta.app/Contents/MacOS/krunker-launcher",
    },
    BinarySpec {
        label: "macos-x64-launcher",
        rel_path: "builds/_unpacked/krunker-10.0.11-b37160-launcher-macos-x64.zip/Krunker Beta.app/Contents/MacOS/krunker-launcher",
    },
    BinarySpec {
        label: "kr_ac_bg.wasm",
        rel_path: "frontend/ac/kr_ac_bg-a6446da37b76.wasm",
    },
];

fn is_path_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'/' | b'.')
}

/// Scan raw binary bytes for `crates/<crate>/src/<subpath>.rs` occurrences.
/// Stops each candidate at the first `.rs` suffix so adjacent non-NUL strings
/// in `.rodata`/`.rdata` (e.g. `foo.rs../assets/data/foo.json`) do not bleed.
fn extract_crate_paths(bytes: &[u8]) -> BTreeMap<String, usize> {
    let needle = b"crates/";
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut i = 0usize;
    let n = bytes.len();

    while i + needle.len() < n {
        if &bytes[i..i + needle.len()] == needle {
            // Walk forward through valid path bytes, stopping at the first `.rs`.
            let mut j = i + needle.len();
            let mut found_end: Option<usize> = None;
            let limit = (i + 256).min(n);
            while j < limit && is_path_byte(bytes[j]) {
                if j >= i + needle.len() + 3
                    && bytes[j - 2] == b'.'
                    && bytes[j - 1] == b'r'
                    && bytes[j] == b's'
                {
                    // Rust .rodata/.rdata string literals are not NUL-terminated, so
                    // another ASCII string (e.g. `data/...` or `crates/...`) may follow
                    // immediately after `.rs`. Stop at the first `.rs` suffix.
                    found_end = Some(j + 1);
                    break;
                }
                j += 1;
            }
            if let Some(end) = found_end {
                if let Ok(s) = std::str::from_utf8(&bytes[i..end]) {
                    if is_valid_crate_rs_path(s) {
                        *counts.entry(s.to_string()).or_insert(0) += 1;
                        i = end;
                        continue;
                    }
                }
            }
        }
        i += 1;
    }

    counts
}

fn is_valid_crate_rs_path(s: &str) -> bool {
    let parts: Vec<&str> = s.split('/').collect();
    if parts.len() < 4 {
        return false;
    }
    if parts[0] != "crates" || parts[2] != "src" {
        return false;
    }
    if !parts[1].starts_with("kr-") {
        return false;
    }
    if parts.iter().any(|p| p.is_empty() || *p == "." || *p == "..") {
        return false;
    }
    let last = parts[parts.len() - 1];
    if !last.ends_with(".rs") || last.len() <= 3 {
        return false;
    }
    // Check filename stem is a valid Rust identifier
    let stem = &last[..last.len() - 3];
    is_rust_ident(stem) && parts[3..parts.len() - 1].iter().all(|seg| is_rust_ident(seg))
}

fn is_rust_ident(s: &str) -> bool {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn embedded_asset_note(path: &str) -> Option<&'static str> {
    match path {
        "crates/kr-data/src/attach.rs" => Some("../assets/data/attach.json"),
        "crates/kr-data/src/badges.rs" => Some("../assets/data/badges.json"),
        "crates/kr-data/src/classes.rs" => Some("../assets/data/classes.json"),
        "crates/kr-data/src/config.rs" => Some("../assets/data/config.json"),
        "crates/kr-data/src/dictionary.rs" => Some("../assets/data/dictionary.json"),
        "crates/kr-data/src/effects.rs" => Some("../assets/data/effects.json"),
        "crates/kr-data/src/flags.rs" => Some("../assets/data/flags.json"),
        "crates/kr-data/src/frvr.rs" => Some("../assets/data/frvr_ui.json"),
        "crates/kr-data/src/i18n.rs" => Some("../assets/i18n/en.txt"),
        "crates/kr-data/src/items.rs" => Some("../assets/data/items.json"),
        "crates/kr-data/src/maps.rs" => Some("../assets/data/maps.json"),
        "crates/kr-data/src/modes.rs" => Some("../assets/data/modes.json"),
        "crates/kr-data/src/movement.rs" => Some("../assets/data/movement.json"),
        "crates/kr-data/src/packages.rs" => Some("../assets/data/packages.json"),
        "crates/kr-data/src/settings.rs" => Some("../assets/data/settings.json"),
        "crates/kr-data/src/shop.rs" => Some("../assets/data/shop.json"),
        "crates/kr-data/src/streaks.rs" => Some("../assets/data/streaks.json"),
        "crates/kr-data/src/utils.rs" => Some("../assets/data/keyboard_map.json"),
        "crates/kr-data/src/weapons.rs" => {
            Some("../assets/data/weapons.json, ../assets/data/upgrade_weapons.json")
        }
        "crates/kr-data/src/word_filter.rs" => Some("../assets/data/bad_words.json"),
        "crates/kr-render/src/graph.rs" => Some("../data/shader-graph-catalog.json"),
        "crates/kr-sim/src/world/prefabs.rs" => Some("../../../kr-assets/data/prefabs.json"),
        "crates/kr-ui/src/fonts.rs" => {
            Some("../assets/fonts/ChakraPetch-*.ttf, ../assets/fonts/fallback/index.txt")
        }
        "crates/kr-ui/src/icons.rs" => Some("../assets/icons/*.svg"),
        "crates/kr-uijs/src/bundle.rs" => Some("embedded UI JS bundle (include_str!/include_bytes!)"),
        _ => None,
    }
}

fn crate_deps(crate_name: &str) -> &'static [&'static str] {
    match crate_name {
        "kr-ac" => &[],
        "kr-airig" => &[],
        "kr-app" => &[
            "kr-airig",
            "kr-assets",
            "kr-audio",
            "kr-clipboard",
            "kr-data",
            "kr-entity",
            "kr-hud",
            "kr-input",
            "kr-net",
            "kr-platform",
            "kr-protocol",
            "kr-render",
            "kr-screens",
            "kr-script",
            "kr-services",
            "kr-sim",
            "kr-ui",
            "kr-uijs",
        ],
        "kr-assets" => &["kr-data", "kr-platform"],
        "kr-audio" => &["kr-assets", "kr-platform"],
        "kr-clipboard" => &[],
        "kr-data" => &[],
        "kr-entity" => &[],
        "kr-hud" => &["kr-data", "kr-render", "kr-sim", "kr-ui"],
        "kr-input" => &[],
        "kr-launcher" => &[],
        "kr-net" => &["kr-platform", "kr-protocol"],
        "kr-platform" => &[],
        "kr-protocol" => &[],
        "kr-render" => &["kr-assets", "kr-data", "kr-entity"],
        "kr-screens" => &[
            "kr-assets",
            "kr-data",
            "kr-render",
            "kr-services",
            "kr-ui",
            "kr-uijs",
        ],
        "kr-script" => &[],
        "kr-services" => &["kr-data", "kr-net", "kr-platform", "kr-protocol"],
        "kr-sim" => &["kr-data", "kr-entity", "kr-protocol", "kr-script"],
        "kr-ui" => &["kr-platform", "kr-uijs"],
        "kr-uijs" => &[],
        _ => &[],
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
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

struct CrateStat {
    module_count: usize,
    unique_files: usize,
    recovered_files: usize,
    synthesized_files: usize,
    bytes: usize,
    linux_client_files: usize,
    windows_client_files: usize,
    macos_arm64_client_files: usize,
    macos_x86_64_client_files: usize,
    launcher_files: usize,
    wasm_files: usize,
}

fn find_parent_file(rel: &str, all_rels: &BTreeSet<String>) -> Option<(String, String)> {
    if rel == "lib.rs" || rel == "main.rs" {
        return None;
    }
    let parts: Vec<&str> = rel.split('/').collect();
    let (mod_name, parent_parts) = if parts[parts.len() - 1] == "mod.rs" {
        (parts[parts.len() - 2].to_string(), &parts[..parts.len() - 2])
    } else {
        let last = parts[parts.len() - 1];
        (last[..last.len() - 3].to_string(), &parts[..parts.len() - 1])
    };

    if parent_parts.is_empty() {
        return Some(("lib.rs".to_string(), mod_name));
    }
    let parent_dir = parent_parts.join("/");
    let sib = format!("{}.rs", parent_dir);
    if all_rels.contains(&sib) {
        Some((sib, mod_name))
    } else {
        Some((format!("{}/mod.rs", parent_dir), mod_name))
    }
}

fn write_file(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create_dir_all failed");
    }
    fs::write(path, content).expect("fs::write failed");
}

fn main() {
    let root = PathBuf::from(WORKSPACE_ROOT);
    let beta = PathBuf::from(BETA_ROOT);

    let mut by_binary: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut binary_hits: BTreeMap<String, usize> = BTreeMap::new();

    for spec in BINARIES {
        let full = beta.join(spec.rel_path);
        match fs::read(&full) {
            Ok(bytes) => {
                let counts = extract_crate_paths(&bytes);
                let total_occ: usize = counts.values().sum();
                let set: BTreeSet<String> = counts.into_keys().collect();
                println!(
                    "scanned {:26} : {:3} unique paths ({:4} occurrences, {} bytes)",
                    spec.label,
                    set.len(),
                    total_occ,
                    bytes.len()
                );
                binary_hits.insert(spec.label.to_string(), total_occ);
                by_binary.insert(spec.label.to_string(), set);
            }
            Err(e) => {
                eprintln!("warning: could not read {}: {}", full.display(), e);
                by_binary.insert(spec.label.to_string(), BTreeSet::new());
            }
        }
    }

    let mut all_paths: BTreeSet<String> = BTreeSet::new();
    let mut path_binaries: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (bin_label, set) in &by_binary {
        for p in set {
            all_paths.insert(p.clone());
            path_binaries
                .entry(p.clone())
                .or_default()
                .push(bin_label.clone());
        }
    }

    // Group recovered paths by crate
    let mut by_crate: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for p in &all_paths {
        let parts: Vec<&str> = p.split('/').collect();
        let crate_name = parts[1].to_string();
        let rel = parts[3..].join("/");
        by_crate.entry(crate_name).or_default().insert(rel);
    }

    let all_crates: Vec<String> = by_crate.keys().cloned().collect();

    // Clean previously generated crates/ and _meta/ so output is 100% from this tool
    let crates_dir = root.join("crates");
    let meta_dir = root.join("_meta");
    if crates_dir.exists() {
        fs::remove_dir_all(&crates_dir).expect("remove crates dir");
    }
    if meta_dir.exists() {
        fs::remove_dir_all(&meta_dir).expect("remove _meta dir");
    }
    fs::create_dir_all(&crates_dir).expect("create crates dir");
    fs::create_dir_all(&meta_dir).expect("create _meta dir");

    // 1. rust-toolchain.toml
    write_file(
        &root.join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"1.99.1\"\nprofile = \"minimal\"\n",
    );

    // 2. Workspace Cargo.toml
    let mut ws_toml = String::new();
    ws_toml.push_str("[workspace]\nresolver = \"2\"\nexclude = [\"_meta\", \"_tools\"]\nmembers = [\n");
    for c in &all_crates {
        ws_toml.push_str(&format!("    \"crates/{}\",\n", c));
    }
    ws_toml.push_str("]\n\n[workspace.package]\nversion = \"0.1.0\"\nedition = \"2021\"\nrust-version = \"1.99.1\"\n");
    write_file(&root.join("Cargo.toml"), &ws_toml);

    // 3. Per-crate Cargo.toml and source files
    let mut crate_stats: BTreeMap<String, CrateStat> = BTreeMap::new();
    let mut tree_txt = String::new();
    tree_txt.push_str("# Reconstructed Rust module tree and `pub mod` declarations\n");
    tree_txt.push_str("# Rules applied:\n");
    tree_txt.push_str("#   1. Rust 2018+ sibling rule: if `<dir>.rs` exists beside `<dir>/`, `<dir>.rs` is the parent module and declares `pub mod <child>;` (applies to kr-app/src/play/avatars.rs and kr-script/src/luau_vm.rs).\n");
    tree_txt.push_str("#   2. Directory module root: if `<dir>/mod.rs` was recovered, it declares direct children; if neither `<dir>.rs` nor `<dir>/mod.rs` was recovered, `<dir>/mod.rs` is synthesized.\n");
    tree_txt.push_str("#   3. Crate root: every crate has `src/lib.rs` (synthesized if not directly recovered); `kr-app` additionally keeps its recovered `src/main.rs` binary entry point.\n\n");

    let mut total_generated_files = 0usize;
    let mut total_synthesized_files = 0usize;
    let mut total_bytes = 0usize;

    let empty_set: BTreeSet<String> = BTreeSet::new();
    let lin_set = by_binary.get("linux-x64-krunker").unwrap_or(&empty_set);
    let win_set = by_binary.get("windows-x64-krunker.exe").unwrap_or(&empty_set);
    let mac_arm_set = by_binary.get("macos-arm64-krunker").unwrap_or(&empty_set);
    let mac_x64_set = by_binary.get("macos-x86_64-krunker").unwrap_or(&empty_set);
    let wasm_set = by_binary.get("kr_ac_bg.wasm").unwrap_or(&empty_set);
    let mut launcher_union: BTreeSet<String> = BTreeSet::new();
    for b in &[
        "linux-x64-launcher",
        "windows-x64-launcher.exe",
        "macos-arm64-launcher",
        "macos-x64-launcher",
    ] {
        if let Some(s) = by_binary.get(*b) {
            launcher_union.extend(s.iter().cloned());
        }
    }

    for crate_name in &all_crates {
        let crate_dir = crates_dir.join(crate_name);
        let src_dir = crate_dir.join("src");
        fs::create_dir_all(&src_dir).expect("create src dir");

        // Cargo.toml
        let mut ctoml = format!(
            "[package]\nname = \"{}\"\nversion.workspace = true\nedition.workspace = true\nrust-version.workspace = true\n",
            crate_name
        );
        if crate_name == "kr-ac" {
            ctoml.push_str("\n[lib]\ncrate-type = [\"cdylib\"]\n");
        }
        let deps = crate_deps(crate_name);
        if !deps.is_empty() {
            ctoml.push_str("\n[dependencies]\n");
            for d in deps {
                ctoml.push_str(&format!("{} = {{ path = \"../{}\" }}\n", d, d));
            }
        }
        write_file(&crate_dir.join("Cargo.toml"), &ctoml);

        let recovered_rels = &by_crate[crate_name];
        let mut dirs: BTreeSet<String> = BTreeSet::new();
        for rel in recovered_rels {
            let parts: Vec<&str> = rel.split('/').collect();
            for i in 1..parts.len() {
                dirs.insert(parts[..i].join("/"));
            }
        }

        let mut synthesized_rels: BTreeSet<String> = BTreeSet::new();
        if !recovered_rels.contains("lib.rs") {
            synthesized_rels.insert("lib.rs".to_string());
        }
        for d in &dirs {
            let mod_rs = format!("{}/mod.rs", d);
            let sib_rs = format!("{}.rs", d);
            if !recovered_rels.contains(&mod_rs) && !recovered_rels.contains(&sib_rs) {
                synthesized_rels.insert(mod_rs);
            }
        }

        let all_rels: BTreeSet<String> = recovered_rels
            .union(&synthesized_rels)
            .cloned()
            .collect();

        let mut children_of: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for rel in &all_rels {
            if let Some((parent_file, mod_name)) = find_parent_file(rel, &all_rels) {
                children_of.entry(parent_file).or_default().insert(mod_name);
            }
        }

        tree_txt.push_str(&format!("## {}\n", crate_name));
        let mut crate_bytes = 0usize;

        for rel in &all_rels {
            let full_rel_path = format!("crates/{}/src/{}", crate_name, rel);
            let is_synth = synthesized_rels.contains(rel);
            let mut content = String::new();
            content.push_str("// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE\n");
            if is_synth {
                content.push_str(&format!(
                    "// Synthesized module root: {} (not emitted directly in binary .rodata/.rdata)\n",
                    full_rel_path
                ));
            } else {
                content.push_str(&format!("// Source path: {}\n", full_rel_path));
                if let Some(bins) = path_binaries.get(&full_rel_path) {
                    if bins.len() == 1 {
                        content.push_str(&format!("// Binary presence: {} only\n", bins[0]));
                    } else {
                        content.push_str(&format!("// Binary presence: {}\n", bins.join(", ")));
                    }
                }
            }

            if let Some(asset_note) = embedded_asset_note(&full_rel_path) {
                content.push_str(&format!(
                    "// Note: upstream embeds binary/data asset(s) via include_str!/include_bytes!: {}\n",
                    asset_note
                ));
            }

            if let Some(mods) = children_of.get(rel) {
                content.push('\n');
                tree_txt.push_str(&format!("  src/{}:\n", rel));
                for m in mods {
                    content.push_str(&format!("pub mod {};\n", m));
                    tree_txt.push_str(&format!("    pub mod {};\n", m));
                }
            }

            if rel == "main.rs" {
                content.push_str("\nfn main() {}\n");
            }

            write_file(&src_dir.join(rel), &content);
            crate_bytes += content.len();
        }
        tree_txt.push('\n');

        total_generated_files += all_rels.len();
        total_synthesized_files += synthesized_rels.len();
        total_bytes += crate_bytes;

        let prefix = format!("crates/{}/src/", crate_name);
        let module_count = all_rels.iter().filter(|r| r.as_str() != "main.rs").count();
        crate_stats.insert(
            crate_name.clone(),
            CrateStat {
                module_count,
                unique_files: all_rels.len(),
                recovered_files: recovered_rels.len(),
                synthesized_files: synthesized_rels.len(),
                bytes: crate_bytes,
                linux_client_files: lin_set.iter().filter(|p| p.starts_with(&prefix)).count(),
                windows_client_files: win_set.iter().filter(|p| p.starts_with(&prefix)).count(),
                macos_arm64_client_files: mac_arm_set
                    .iter()
                    .filter(|p| p.starts_with(&prefix))
                    .count(),
                macos_x86_64_client_files: mac_x64_set
                    .iter()
                    .filter(|p| p.starts_with(&prefix))
                    .count(),
                launcher_files: launcher_union
                    .iter()
                    .filter(|p| p.starts_with(&prefix))
                    .count(),
                wasm_files: wasm_set.iter().filter(|p| p.starts_with(&prefix)).count(),
            },
        );
    }

    // 4. Write _meta/crate-paths.txt
    let mut paths_txt = String::new();
    for p in &all_paths {
        paths_txt.push_str(p);
        paths_txt.push('\n');
    }
    write_file(&meta_dir.join("crate-paths.txt"), &paths_txt);

    // 5. Write _meta/crate-tree.rs.txt
    write_file(&meta_dir.join("crate-tree.rs.txt"), &tree_txt);

    // 6. Write _meta/crate-stats.tsv
    let mut tsv = String::new();
    tsv.push_str("crate\tmodule_count\tunique_files\trecovered_files\tsynthesized_files\tbytes\tlinux_client\twindows_client\tmacos_arm64_client\tmacos_x86_64_client\tlauncher\twasm\n");
    for (c, st) in &crate_stats {
        tsv.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            c,
            st.module_count,
            st.unique_files,
            st.recovered_files,
            st.synthesized_files,
            st.bytes,
            st.linux_client_files,
            st.windows_client_files,
            st.macos_arm64_client_files,
            st.macos_x86_64_client_files,
            st.launcher_files,
            st.wasm_files,
        ));
    }
    write_file(&meta_dir.join("crate-stats.tsv"), &tsv);

    // 7. Compute binary exclusives and write _meta/crate-stats.json (hand-rolled JSON)
    let lin_only: Vec<String> = lin_set.difference(win_set).cloned().collect();
    let win_only: Vec<String> = win_set.difference(lin_set).cloned().collect();
    let lin_win_union: BTreeSet<String> = lin_set.union(win_set).cloned().collect();
    let mac_union: BTreeSet<String> = mac_arm_set.union(mac_x64_set).cloned().collect();
    let mac_only: Vec<String> = mac_union.difference(&lin_win_union).cloned().collect();
    let all_client_union: BTreeSet<String> = lin_win_union.union(&mac_union).cloned().collect();
    let launcher_only: Vec<String> = launcher_union
        .difference(&all_client_union)
        .cloned()
        .collect();
    let only_one_binary: Vec<(String, String)> = path_binaries
        .iter()
        .filter(|(_, bins)| bins.len() == 1)
        .map(|(p, bins)| (p.clone(), bins[0].clone()))
        .collect();

    let mut js = String::new();
    js.push_str("{\n");
    js.push_str("  \"summary\": {\n");
    js.push_str(&format!("    \"crate_count\": {},\n", all_crates.len()));
    js.push_str(&format!(
        "    \"recovered_paths_total\": {},\n",
        all_paths.len()
    ));
    js.push_str(&format!(
        "    \"synthesized_files_total\": {},\n",
        total_synthesized_files
    ));
    js.push_str(&format!(
        "    \"generated_rs_files_total\": {},\n",
        total_generated_files
    ));
    js.push_str(&format!("    \"total_source_bytes\": {},\n", total_bytes));
    js.push_str(&format!(
        "    \"linux_x64_client_paths\": {},\n",
        lin_set.len()
    ));
    js.push_str(&format!(
        "    \"windows_x64_client_paths\": {},\n",
        win_set.len()
    ));
    js.push_str(&format!(
        "    \"linux_windows_client_union\": {}\n",
        lin_win_union.len()
    ));
    js.push_str("  },\n");

    js.push_str("  \"crates\": {\n");
    let crate_len = crate_stats.len();
    for (idx, (c, st)) in crate_stats.iter().enumerate() {
        let comma = if idx + 1 < crate_len { "," } else { "" };
        js.push_str(&format!("    {}: {{\n", json_escape(c)));
        js.push_str(&format!("      \"module_count\": {},\n", st.module_count));
        js.push_str(&format!("      \"unique_files\": {},\n", st.unique_files));
        js.push_str(&format!(
            "      \"recovered_files\": {},\n",
            st.recovered_files
        ));
        js.push_str(&format!(
            "      \"synthesized_files\": {},\n",
            st.synthesized_files
        ));
        js.push_str(&format!("      \"bytes\": {},\n", st.bytes));
        js.push_str(&format!(
            "      \"linux_client_files\": {},\n",
            st.linux_client_files
        ));
        js.push_str(&format!(
            "      \"windows_client_files\": {},\n",
            st.windows_client_files
        ));
        js.push_str(&format!(
            "      \"macos_arm64_client_files\": {},\n",
            st.macos_arm64_client_files
        ));
        js.push_str(&format!(
            "      \"macos_x86_64_client_files\": {},\n",
            st.macos_x86_64_client_files
        ));
        js.push_str(&format!(
            "      \"launcher_files\": {},\n",
            st.launcher_files
        ));
        js.push_str(&format!("      \"wasm_files\": {}\n", st.wasm_files));
        js.push_str(&format!("    }}{}\n", comma));
    }
    js.push_str("  },\n");

    let write_str_array = |buf: &mut String, key: &str, items: &[String], trailing_comma: bool| {
        buf.push_str(&format!("    {}: [", json_escape(key)));
        if !items.is_empty() {
            buf.push('\n');
            for (i, it) in items.iter().enumerate() {
                let c = if i + 1 < items.len() { "," } else { "" };
                buf.push_str(&format!("      {}{}\n", json_escape(it), c));
            }
            buf.push_str("    ]");
        } else {
            buf.push(']');
        }
        if trailing_comma {
            buf.push(',');
        }
        buf.push('\n');
    };

    js.push_str("  \"binary_exclusives\": {\n");
    js.push_str("    \"only_in_one_binary\": {\n");
    for (i, (p, b)) in only_one_binary.iter().enumerate() {
        let c = if i + 1 < only_one_binary.len() { "," } else { "" };
        js.push_str(&format!(
            "      {}: {}{}\n",
            json_escape(p),
            json_escape(b),
            c
        ));
    }
    js.push_str("    },\n");
    write_str_array(&mut js, "linux_client_only_vs_windows", &lin_only, true);
    write_str_array(&mut js, "windows_client_only_vs_linux", &win_only, true);
    write_str_array(&mut js, "macos_client_only_vs_linux_windows", &mac_only, true);
    write_str_array(&mut js, "launcher_only", &launcher_only, true);
    let wasm_only: Vec<String> = wasm_set.iter().cloned().collect();
    write_str_array(&mut js, "wasm_only", &wasm_only, false);
    js.push_str("  }\n");
    js.push_str("}\n");
    write_file(&meta_dir.join("crate-stats.json"), &js);

    // 8. Write _meta/DEPENDENCIES.md
    let mut dep_md = String::new();
    dep_md.push_str("# Krunker beta workspace dependency graph\n\n");
    dep_md.push_str("RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE.\n\n");
    dep_md.push_str("Inferred from binary crate linkage across the Linux ELF, Windows PE, macOS Mach-O, launcher, and WASM (`kr_ac_bg`) artifacts, plus module layering evidence in `/home/dev/src/krunker-beta/decompile/src/PROTOCOLS.md` and `PANICS.md`.\n\n");
    dep_md.push_str("## Layering\n\n");
    dep_md.push_str("- **Layer 0 (foundational / leaf crates)**: `kr-platform`, `kr-clipboard`, `kr-protocol`, `kr-data`, `kr-entity`, `kr-input`, `kr-uijs`, `kr-airig`, `kr-script`.\n");
    dep_md.push_str("- **Layer 1 (core subsystems)**:\n");
    dep_md.push_str("  - `kr-assets` -> `kr-data`, `kr-platform` (model/image/zip loaders, manifest, cache)\n");
    dep_md.push_str("  - `kr-net` -> `kr-protocol`, `kr-platform` (HTTP, WebSocket, ALTCHA, auth, matchmaker)\n");
    dep_md.push_str("  - `kr-ui` -> `kr-uijs`, `kr-platform` (retained DOM, CSS, layout, paint, text, fonts, icons)\n");
    dep_md.push_str("  - `kr-audio` -> `kr-assets`, `kr-platform` (audio engine, binaural, output, voice)\n");
    dep_md.push_str("  - `kr-render` -> `kr-assets`, `kr-data`, `kr-entity` (wgpu renderer, scene, models, particles, post, vshadow, shader graph)\n");
    dep_md.push_str("  - `kr-sim` -> `kr-data`, `kr-entity`, `kr-protocol`, `kr-script` (game simulation, world, map, terrain, triggers, AI)\n");
    dep_md.push_str("- **Layer 2 (high-level services and UI)**:\n");
    dep_md.push_str("  - `kr-services` -> `kr-net`, `kr-protocol`, `kr-data`, `kr-platform` (account, shop, battlepass, social, matchmaking flows)\n");
    dep_md.push_str("  - `kr-hud` -> `kr-ui`, `kr-render`, `kr-data`, `kr-sim` (in-game HUD, chat, reticles, scoreboard, overlay)\n");
    dep_md.push_str("  - `kr-screens` -> `kr-ui`, `kr-uijs`, `kr-services`, `kr-data`, `kr-assets`, `kr-render` (menu, store, progression, social, end screen)\n");
    dep_md.push_str("- **Layer 3 (application root)**:\n");
    dep_md.push_str("  - `kr-app` -> all 18 other native client crates (`kr-airig`, `kr-assets`, `kr-audio`, `kr-clipboard`, `kr-data`, `kr-entity`, `kr-hud`, `kr-input`, `kr-net`, `kr-platform`, `kr-protocol`, `kr-render`, `kr-screens`, `kr-script`, `kr-services`, `kr-sim`, `kr-ui`, `kr-uijs`).\n");
    dep_md.push_str("- **Standalone targets**:\n");
    dep_md.push_str("  - `kr-launcher`: standalone native launcher binary (`linux-x64-launcher`, `windows-x64-launcher.exe`, `macos-arm64-launcher`, `macos-x64-launcher`). Note: `linux-x64-launcher` also links `kr-clipboard` in the shipped ELF; kept standalone in the skeleton per workspace spec.\n");
    dep_md.push_str("  - `kr-ac`: standalone WASM-only anti-cheat crate (`crate-type = [\"cdylib\"]`, shipped as `kr_ac_bg-*.wasm`).\n\n");
    dep_md.push_str("## Adjacency table\n\n");
    dep_md.push_str("| Crate | Crate Type | Direct Workspace Dependencies |\n");
    dep_md.push_str("| --- | --- | --- |\n");
    for c in &all_crates {
        let ctype = match c.as_str() {
            "kr-ac" => "cdylib (wasm-only)",
            "kr-app" => "lib + bin",
            _ => "rlib",
        };
        let deps = crate_deps(c);
        let dstr = if deps.is_empty() {
            "(none)".to_string()
        } else {
            deps.iter()
                .map(|d| format!("`{}`", d))
                .collect::<Vec<_>>()
                .join(", ")
        };
        dep_md.push_str(&format!("| `{}` | {} | {} |\n", c, ctype, dstr));
    }
    dep_md.push_str("\n## Binary-exclusive modules\n\n");
    dep_md.push_str(&format!(
        "- Linux client only vs Windows client ({}): {}\n",
        lin_only.len(),
        lin_only
            .iter()
            .map(|s| format!("`{}`", s))
            .collect::<Vec<_>>()
            .join(", ")
    ));
    dep_md.push_str(&format!(
        "- Windows client only vs Linux client ({}): {}\n",
        win_only.len(),
        win_only
            .iter()
            .map(|s| format!("`{}`", s))
            .collect::<Vec<_>>()
            .join(", ")
    ));
    dep_md.push_str(&format!(
        "- macOS client only vs Linux/Windows client ({}): {}\n",
        mac_only.len(),
        mac_only
            .iter()
            .map(|s| format!("`{}`", s))
            .collect::<Vec<_>>()
            .join(", ")
    ));
    dep_md.push_str(&format!(
        "- Launcher only ({} files): `crates/kr-launcher/src/*.rs` (`install.rs` is Windows-launcher only)\n",
        launcher_only.len()
    ));
    dep_md.push_str("- WASM only (1 file): `crates/kr-ac/src/lib.rs`\n");
    write_file(&meta_dir.join("DEPENDENCIES.md"), &dep_md);

    println!(
        "\nDone: {} crates, {} recovered paths, {} synthesized files, {} total .rs files, {} bytes.",
        all_crates.len(),
        all_paths.len(),
        total_synthesized_files,
        total_generated_files,
        total_bytes
    );
}
