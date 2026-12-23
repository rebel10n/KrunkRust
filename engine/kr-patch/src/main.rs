use kr_patch::{patch_binary, PatchMode, PatchOptions};
use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 5 {
        eprintln!(
            "usage: kr-patch <server|frontend|custom> <input_bin> <output_bin> <original> <replacement> [--sha256 <hex>] [--allow-grow]"
        );
        process::exit(3);
    }

    let mode = match args[1].as_str() {
        "server" => PatchMode::ServerEndpoint,
        "frontend" => PatchMode::FrontendBase,
        "custom" => PatchMode::Custom,
        other => {
            eprintln!("unknown mode: {other}");
            process::exit(3);
        }
    };

    if args.len() < 6 {
        eprintln!("missing arguments");
        process::exit(3);
    }

    let input_path = &args[2];
    let output_path = &args[3];
    let original = &args[4];
    let replacement = &args[5];

    let mut opts = PatchOptions::new(mode, original, replacement);
    let mut i = 6;
    while i < args.len() {
        match args[i].as_str() {
            "--sha256" if i + 1 < args.len() => {
                opts.expected_sha256 = Some(args[i + 1].clone());
                i += 2;
            }
            "--allow-grow" => {
                opts.allow_grow = true;
                i += 1;
            }
            other => {
                eprintln!("unknown flag: {other}");
                process::exit(3);
            }
        }
    }

    let mut bytes = match fs::read(input_path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("failed to read {input_path}: {e}");
            process::exit(3);
        }
    };

    match patch_binary(&mut bytes, &opts) {
        Ok(report) => {
            if let Err(e) = fs::write(output_path, &bytes) {
                eprintln!("failed to write {output_path}: {e}");
                process::exit(3);
            }
            println!("{}", report.to_json());
            process::exit(0);
        }
        Err(err) => {
            eprintln!("{err}");
            process::exit(err.exit_code());
        }
    }
}
