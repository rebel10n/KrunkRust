// KrunkRust Release Packager (pure Rust, std-only, built-in SHA-256)
//
// Usage:
//   package_release [--target <name>] [--all] [--bin <name>] [--out <dir>]

use std::env;
use std::fmt::Write as FmtWrite;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;

struct TargetSpec {
    name: &'static str,
    triple: &'static str,
    exe_suffix: &'static str,
}

const TARGETS: &[TargetSpec] = &[
    TargetSpec { name: "linux-x64", triple: "x86_64-unknown-linux-gnu", exe_suffix: "" },
    TargetSpec { name: "windows-x64", triple: "x86_64-pc-windows-msvc", exe_suffix: ".exe" },
    TargetSpec { name: "linux-arm64", triple: "aarch64-unknown-linux-gnu", exe_suffix: "" },
    TargetSpec { name: "macos-x64", triple: "x86_64-apple-darwin", exe_suffix: "" },
    TargetSpec { name: "macos-arm64", triple: "aarch64-apple-darwin", exe_suffix: "" },
];

const SHA256_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

fn sha256_hex(data: &[u8]) -> String {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = Vec::with_capacity(data.len() + 72);
    msg.extend_from_slice(data);
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    let mut w = [0u32; 64];
    for chunk in msg.chunks_exact(64) {
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let mut a = h[0];
        let mut b = h[1];
        let mut c = h[2];
        let mut d = h[3];
        let mut e = h[4];
        let mut f = h[5];
        let mut g = h[6];
        let mut hh = h[7];

        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(SHA256_K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = String::with_capacity(64);
    for word in h {
        let _ = write!(out, "{:08x}", word);
    }
    out
}

fn sha256_file(path: &Path) -> Result<(String, u64), String> {
    let bytes = fs::read(path).map_err(|e| format!("failed to read {}: {}", path.display(), e))?;
    Ok((sha256_hex(&bytes), bytes.len() as u64))
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

fn write_assets_manifest(path: &Path) -> Result<(), String> {
    let content = "\
# KrunkRust runtime assets manifest
# Copyrighted game assets are not bundled in this archive.
# Set these environment variables before launching kr-app:
KRUNKER_NATIVE_ASSETS_DIR=<path to native textures/models/sounds/img directory>
KRUNKER_BETA_PACK_DIR=<path to unpacked beta data/maps/ui directory>
";
    fs::write(path, content).map_err(|e| format!("failed to write {}: {}", path.display(), e))
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut selected: Vec<&'static TargetSpec> = Vec::new();
    let mut bin_name = String::from("kr-app");
    let mut out_root = PathBuf::from("release");
    let mut explicit = false;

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
                explicit = true;
                match TARGETS.iter().find(|t| t.name == args[i] || t.triple == args[i]) {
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
            "--out" => {
                if i + 1 >= args.len() {
                    eprintln!("error: --out requires a value");
                    process::exit(2);
                }
                i += 1;
                out_root = PathBuf::from(&args[i]);
            }
            "-h" | "--help" => {
                println!("Usage: package_release [--all] [--target <name>] [--bin <name>] [--out <dir>]");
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

    if let Err(e) = fs::create_dir_all(&out_root) {
        eprintln!("error: failed to create {}: {}", out_root.display(), e);
        process::exit(1);
    }

    let mut manifest_entries: Vec<(String, String, u64, String)> = Vec::new();
    let mut packaged_targets = 0usize;

    for spec in selected {
        let bin_file = format!("{}{}", bin_name, spec.exe_suffix);
        let src_bin = PathBuf::from("target")
            .join(spec.triple)
            .join("release")
            .join(&bin_file);

        if !src_bin.is_file() {
            if explicit {
                eprintln!("error: missing built binary {}", src_bin.display());
                process::exit(1);
            }
            continue;
        }

        let target_dir = out_root.join(spec.name);
        if let Err(e) = fs::create_dir_all(&target_dir) {
            eprintln!("error: failed to create {}: {}", target_dir.display(), e);
            process::exit(1);
        }

        let dst_bin = target_dir.join(&bin_file);
        if let Err(e) = fs::copy(&src_bin, &dst_bin) {
            eprintln!("error: failed to copy {}: {}", src_bin.display(), e);
            process::exit(1);
        }

        let assets_manifest = target_dir.join("assets-manifest.txt");
        if let Err(e) = write_assets_manifest(&assets_manifest) {
            eprintln!("error: {}", e);
            process::exit(1);
        }

        let static_files = [
            ("LICENSE", "LICENSE"),
            ("README.md", "README.md"),
            ("engine/FIDELITY.md", "FIDELITY.md"),
        ];
        let mut files_to_hash = vec![dst_bin, assets_manifest];
        for (src, dst_name) in static_files {
            let src_p = Path::new(src);
            if src_p.is_file() {
                let dst_p = target_dir.join(dst_name);
                if let Err(e) = fs::copy(src_p, &dst_p) {
                    eprintln!("error: failed to copy {}: {}", src, e);
                    process::exit(1);
                }
                files_to_hash.push(dst_p);
            }
        }

        for p in files_to_hash {
            match sha256_file(&p) {
                Ok((digest, size)) => {
                    let rel = p
                        .strip_prefix(&out_root)
                        .unwrap_or(&p)
                        .to_string_lossy()
                        .replace('\\', "/");
                    manifest_entries.push((spec.name.to_string(), rel, size, digest));
                }
                Err(e) => {
                    eprintln!("error: {}", e);
                    process::exit(1);
                }
            }
        }
        packaged_targets += 1;
    }

    if packaged_targets == 0 {
        eprintln!("error: no built target binaries found under target/<triple>/release/");
        process::exit(1);
    }

    let mut json = String::from("{\n  \"artifacts\": [\n");
    for (idx, (target, rel, size, digest)) in manifest_entries.iter().enumerate() {
        let comma = if idx + 1 < manifest_entries.len() { "," } else { "" };
        let _ = writeln!(
            json,
            "    {{\"target\": \"{}\", \"path\": \"{}\", \"bytes\": {}, \"sha256\": \"{}\"}}{}",
            json_escape(target),
            json_escape(rel),
            size,
            digest,
            comma
        );
    }
    json.push_str("  ]\n}\n");

    let manifest_path = out_root.join("manifest.json");
    if let Err(e) = fs::write(&manifest_path, json) {
        eprintln!("error: failed to write {}: {}", manifest_path.display(), e);
        process::exit(1);
    }

    println!(
        "package_release: packaged {} target(s), {} artifact(s) -> {}",
        packaged_targets,
        manifest_entries.len(),
        manifest_path.display()
    );
}
