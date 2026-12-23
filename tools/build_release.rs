// KrunkRust Cross-Platform Release Builder (pure Rust, std-only)
//
// Usage:
//   build_release [--all] [--target <linux-x64|windows-x64|linux-arm64|macos-x64|macos-arm64>] [--bin <name>]

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::{self, Command};

struct TargetSpec {
    name: &'static str,
    triple: &'static str,
    exe_suffix: &'static str,
}

const TARGETS: &[TargetSpec] = &[
    TargetSpec {
        name: "linux-x64",
        triple: "x86_64-unknown-linux-gnu",
        exe_suffix: "",
    },
    TargetSpec {
        name: "windows-x64",
        triple: "x86_64-pc-windows-msvc",
        exe_suffix: ".exe",
    },
    TargetSpec {
        name: "linux-arm64",
        triple: "aarch64-unknown-linux-gnu",
        exe_suffix: "",
    },
    TargetSpec {
        name: "macos-x64",
        triple: "x86_64-apple-darwin",
        exe_suffix: "",
    },
    TargetSpec {
        name: "macos-arm64",
        triple: "aarch64-apple-darwin",
        exe_suffix: "",
    },
];

fn find_target(name: &str) -> Option<&'static TargetSpec> {
    TARGETS.iter().find(|t| t.name == name || t.triple == name)
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut selected: Vec<&'static TargetSpec> = Vec::new();
    let mut bin_name = String::from("kr-app");

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--all" => {
                selected = TARGETS.iter().collect();
            }
            "--target" => {
                if i + 1 >= args.len() {
                    eprintln!("error: --target requires a value");
                    process::exit(2);
                }
                i += 1;
                match find_target(&args[i]) {
                    Some(spec) => selected.push(spec),
                    None => {
                        eprintln!("error: unknown target '{}'", args[i]);
                        process::exit(2);
                    }
                }
            }
            "--bin" => {
                if i + 1 >= args.len() {
                    eprintln!("error: --bin requires a value");
                    process::exit(2);
                }
                i += 1;
                bin_name = args[i].clone();
            }
            "-h" | "--help" => {
                println!("Usage: build_release [--all] [--target <name|triple>] [--bin <name>]");
                process::exit(0);
            }
            other => {
                eprintln!("error: unknown argument '{}'", other);
                process::exit(2);
            }
        }
        i += 1;
    }

    if selected.is_empty() {
        selected = TARGETS.iter().collect();
    }

    let mut failures = 0usize;
    println!("| Target | Triple | Exit | Artifact | Bytes |");
    println!("| --- | --- | ---: | --- | ---: |");

    for spec in selected {
        let status = Command::new("cargo")
            .args([
                "build",
                "--release",
                "--target",
                spec.triple,
                "--bin",
                &bin_name,
            ])
            .status();

        let code = match status {
            Ok(s) => s.code().unwrap_or(1),
            Err(e) => {
                eprintln!("failed to spawn cargo for {}: {}", spec.name, e);
                1
            }
        };

        let target_dir = env::var_os("CARGO_TARGET_DIR")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("target"));
        let artifact = target_dir
            .join(spec.triple)
            .join("release")
            .join(format!("{}{}", bin_name, spec.exe_suffix));

        let size = fs::metadata(&artifact).map(|m| m.len()).unwrap_or(0);
        println!(
            "| {} | {} | {} | {} | {} |",
            spec.name,
            spec.triple,
            code,
            artifact.display(),
            size
        );
        if code != 0 || size == 0 {
            failures += 1;
        }
    }

    if failures > 0 {
        eprintln!("build_release: {} target(s) failed", failures);
        process::exit(1);
    }
}
