//! CLI tool to build and verify `KRSNAP01` frontend boot-asset snapshots.

use kr_snapshot::{sha256_hex, SnapshotBuilder, SnapshotReader};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args[0] == "--help" || args[0] == "-h" {
        print_usage();
        return;
    }

    if args[0] == "verify" {
        let Some(path) = args.get(1) else {
            eprintln!("usage: kr-snapshot-build verify <snapshot.snap>");
            std::process::exit(2);
        };
        let bytes = fs::read(path).unwrap_or_else(|e| {
            eprintln!("failed to read {path}: {e}");
            std::process::exit(1);
        });
        let reader = SnapshotReader::parse(&bytes).unwrap_or_else(|e| {
            eprintln!("invalid snapshot {path}: {e}");
            std::process::exit(1);
        });
        reader.verify_all().unwrap_or_else(|e| {
            eprintln!("checksum verification failed for {path}: {e}");
            std::process::exit(1);
        });
        let file_sha = sha256_hex(&bytes);
        println!(
            "OK path={path} build_id={} version={} assets={} bytes={} sha256={file_sha}",
            reader.header().build_id,
            reader.header().version,
            reader.header().asset_count,
            bytes.len()
        );
        return;
    }

    let mut src: Option<PathBuf> = None;
    let mut out: Option<PathBuf> = None;
    let mut build_id: Option<String> = None;
    let mut deterministic = false;
    let mut sidecars = false;
    let mut sidecars_only: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--src" => {
                i += 1;
                src = args.get(i).map(PathBuf::from);
            }
            "--out" => {
                i += 1;
                out = args.get(i).map(PathBuf::from);
            }
            "--build-id" => {
                i += 1;
                build_id = args.get(i).cloned();
            }
            "--deterministic" => {
                deterministic = true;
            }
            "--sidecars" => {
                sidecars = true;
            }
            "--sidecars-only" => {
                i += 1;
                sidecars_only = args.get(i).map(PathBuf::from);
            }
            other => {
                eprintln!("unknown argument: {other}");
                print_usage();
                std::process::exit(2);
            }
        }
        i += 1;
    }

    if let Some(snap_path) = sidecars_only {
        generate_sidecars(&snap_path);
        return;
    }

    let src = src.unwrap_or_else(|| {
        eprintln!("missing --src <dir>");
        std::process::exit(2);
    });
    let out = out.unwrap_or_else(|| {
        eprintln!("missing --out <file>");
        std::process::exit(2);
    });
    let build_id = build_id.unwrap_or_else(|| {
        eprintln!("missing --build-id <id>");
        std::process::exit(2);
    });

    let ts = if deterministic {
        0
    } else {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    };

    let mut builder = SnapshotBuilder::new(build_id).with_timestamp(ts);
    // Exclude snapshot/ (output dir) and download/ (187 MB desktop installers, not web boot assets).
    let added = builder
        .add_directory(&src, &["snapshot", "download"])
        .unwrap_or_else(|e| {
            eprintln!("failed to scan {}: {e}", src.display());
            std::process::exit(1);
        });
    if added == 0 {
        eprintln!("no files found in {}", src.display());
        std::process::exit(1);
    }

    let report = builder.write_to_file(&out).unwrap_or_else(|e| {
        eprintln!("failed to write {}: {e}", out.display());
        std::process::exit(1);
    });

    println!(
        "BUILT out={} build_id={} assets={} bytes={} sha256={}",
        out.display(),
        report.build_id,
        report.asset_count,
        report.byte_size,
        report.sha256_hex
    );

    if sidecars {
        generate_sidecars(&out);
    }
}

fn generate_sidecars(snap_path: &Path) {
    let plain_bytes = fs::metadata(snap_path)
        .unwrap_or_else(|e| {
            eprintln!("failed to stat {}: {e}", snap_path.display());
            std::process::exit(1);
        })
        .len();

    let gz_path = PathBuf::from(format!("{}.gz", snap_path.display()));
    let gz_tmp = PathBuf::from(format!("{}.gz.tmp", snap_path.display()));
    let gz_file = fs::File::create(&gz_tmp).unwrap_or_else(|e| {
        eprintln!("failed to create {}: {e}", gz_tmp.display());
        std::process::exit(1);
    });
    let gz_status = Command::new("gzip")
        .args(["-9", "-n", "-c"])
        .arg(snap_path)
        .stdout(Stdio::from(gz_file))
        .status()
        .unwrap_or_else(|e| {
            eprintln!("failed to run gzip: {e}");
            std::process::exit(1);
        });
    if !gz_status.success() {
        eprintln!("gzip failed with {gz_status}");
        std::process::exit(1);
    }
    fs::rename(&gz_tmp, &gz_path).unwrap_or_else(|e| {
        eprintln!("failed to rename {}: {e}", gz_path.display());
        std::process::exit(1);
    });
    let gz_bytes = fs::metadata(&gz_path).map(|m| m.len()).unwrap_or(0);

    let zst_path = PathBuf::from(format!("{}.zst", snap_path.display()));
    let zst_tmp = PathBuf::from(format!("{}.zst.tmp", snap_path.display()));
    let zst_status = Command::new("zstd")
        .args(["-q", "-f", "-9", "-o"])
        .arg(&zst_tmp)
        .arg(snap_path)
        .status()
        .unwrap_or_else(|e| {
            eprintln!("failed to run zstd: {e}");
            std::process::exit(1);
        });
    if !zst_status.success() {
        eprintln!("zstd failed with {zst_status}");
        std::process::exit(1);
    }
    fs::rename(&zst_tmp, &zst_path).unwrap_or_else(|e| {
        eprintln!("failed to rename {}: {e}", zst_path.display());
        std::process::exit(1);
    });
    let zst_bytes = fs::metadata(&zst_path).map(|m| m.len()).unwrap_or(0);

    println!(
        "SIDECARS plain={} gz={} ({}) zst={} ({})",
        plain_bytes,
        gz_bytes,
        gz_path.display(),
        zst_bytes,
        zst_path.display()
    );
}

fn print_usage() {
    println!(
        "kr-snapshot-build --src <dist_dir> --build-id <id> --out <output.snap> [--deterministic] [--sidecars]\n\
         kr-snapshot-build --sidecars-only <existing.snap>\n\
         kr-snapshot-build verify <snapshot.snap>"
    );
}
