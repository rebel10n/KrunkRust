// KrunkRust Runtime Asset and Frontend Manifest Verifier (pure Rust, std-only)
//
// Resolves KRUNKER_NATIVE_ASSETS_DIR, KRUNKER_BETA_PACK_DIR, and
// KRUNKER_FRONTEND_DIR and verifies required real runtime assets and the
// rehosted frontend tree exist on disk. Fails loudly (exit 1) if any required
// root or asset is missing; never substitutes placeholders.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;

struct RequiredEntry {
    root_kind: &'static str,
    rel_path: &'static str,
    expect_dir: bool,
}

const REQUIRED_ASSETS: &[RequiredEntry] = &[
    RequiredEntry { root_kind: "native", rel_path: "textures", expect_dir: true },
    RequiredEntry { root_kind: "native", rel_path: "models", expect_dir: true },
    RequiredEntry { root_kind: "native", rel_path: "sound", expect_dir: true },
    RequiredEntry { root_kind: "native", rel_path: "img", expect_dir: true },
    RequiredEntry { root_kind: "beta", rel_path: "assets", expect_dir: true },
    RequiredEntry { root_kind: "beta", rel_path: "assets/data", expect_dir: true },
    RequiredEntry { root_kind: "frontend", rel_path: "index.html", expect_dir: false },
    RequiredEntry { root_kind: "frontend", rel_path: "css", expect_dir: true },
];

fn count_files(dir: &Path) -> (usize, u64) {
    let mut count = 0usize;
    let mut bytes = 0u64;
    let Ok(entries) = fs::read_dir(dir) else {
        return (0, 0);
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            let (c, b) = count_files(&p);
            count += c;
            bytes += b;
        } else if let Ok(meta) = entry.metadata() {
            count += 1;
            bytes += meta.len();
        }
    }
    (count, bytes)
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut native_dir = env::var("KRUNKER_NATIVE_ASSETS_DIR").ok().map(PathBuf::from);
    let mut beta_dir = env::var("KRUNKER_BETA_PACK_DIR").ok().map(PathBuf::from);
    let mut frontend_dir = env::var("KRUNKER_FRONTEND_DIR").ok().map(PathBuf::from);

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--native-dir" => {
                if i + 1 >= args.len() {
                    eprintln!("error: --native-dir requires a value");
                    process::exit(2);
                }
                i += 1;
                native_dir = Some(PathBuf::from(&args[i]));
            }
            "--beta-dir" => {
                if i + 1 >= args.len() {
                    eprintln!("error: --beta-dir requires a value");
                    process::exit(2);
                }
                i += 1;
                beta_dir = Some(PathBuf::from(&args[i]));
            }
            "--frontend-dir" => {
                if i + 1 >= args.len() {
                    eprintln!("error: --frontend-dir requires a value");
                    process::exit(2);
                }
                i += 1;
                frontend_dir = Some(PathBuf::from(&args[i]));
            }
            "-h" | "--help" => {
                println!(
                    "Usage: fetch_assets [--native-dir <path>] [--beta-dir <path>] [--frontend-dir <path>]"
                );
                println!("Env:   KRUNKER_NATIVE_ASSETS_DIR, KRUNKER_BETA_PACK_DIR, KRUNKER_FRONTEND_DIR");
                process::exit(0);
            }
            other => {
                eprintln!("error: unknown argument '{}'", other);
                process::exit(2);
            }
        }
        i += 1;
    }

    let mut missing = 0usize;

    println!("# KrunkRust runtime asset and frontend manifest");
    println!(
        "KRUNKER_NATIVE_ASSETS_DIR={}",
        native_dir
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "<UNSET>".to_string())
    );
    println!(
        "KRUNKER_BETA_PACK_DIR={}",
        beta_dir
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "<UNSET>".to_string())
    );
    println!(
        "KRUNKER_FRONTEND_DIR={}",
        frontend_dir
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "<UNSET>".to_string())
    );
    println!();
    println!("| Status | Root | Relative path | Files | Bytes |");
    println!("| --- | --- | --- | ---: | ---: |");

    for req in REQUIRED_ASSETS {
        let base = match req.root_kind {
            "native" => native_dir.as_ref(),
            "beta" => beta_dir.as_ref(),
            "frontend" => frontend_dir.as_ref(),
            _ => None,
        };
        let Some(base_path) = base else {
            println!("| MISSING_ENV | {} | {} | 0 | 0 |", req.root_kind, req.rel_path);
            missing += 1;
            continue;
        };
        let full = base_path.join(req.rel_path);
        let exists = if req.expect_dir {
            full.is_dir()
        } else {
            full.is_file()
        };
        if !exists {
            println!("| MISSING | {} | {} | 0 | 0 |", req.root_kind, req.rel_path);
            missing += 1;
            continue;
        }
        let (files, bytes) = if req.expect_dir {
            count_files(&full)
        } else {
            (1, fs::metadata(&full).map(|m| m.len()).unwrap_or(0))
        };
        if files == 0 {
            println!("| EMPTY | {} | {} | 0 | 0 |", req.root_kind, req.rel_path);
            missing += 1;
        } else {
            println!(
                "| OK | {} | {} | {} | {} |",
                req.root_kind, req.rel_path, files, bytes
            );
        }
    }

    if missing > 0 {
        eprintln!(
            "fetch_assets: {} required real asset/frontend root(s) or path(s) missing; refusing to substitute placeholders",
            missing
        );
        process::exit(1);
    }
}
