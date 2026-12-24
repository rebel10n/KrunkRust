//! Binary entrypoint for `kr-server`: in-house Krunker game + matchmaker server.

use kr_server::{KrServer, ServerConfig};
use std::env;

fn main() {
    let mut cfg = ServerConfig {
        bind_addr: env::var("KR_BIND").unwrap_or_else(|_| "127.0.0.1:3000".to_string()),
        public_host: env::var("KR_PUBLIC_HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
        public_port: env::var("KR_PUBLIC_PORT")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(3000),
        sandbox_host: env::var("KR_SANDBOX_HOST")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
        sandbox_port: env::var("KR_SANDBOX_PORT")
            .ok()
            .and_then(|s| s.parse().ok()),
        region: env::var("KR_REGION")
            .map(|v| kr_server::room::resolve_backend_region(&v))
            .unwrap_or_else(|_| kr_server::room::DEFAULT_REGION.to_string()),
        tick_rate: env::var("KR_TICK_RATE")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(20),
        strict_ah_num: env::var("KR_STRICT_AHNUM")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false),
        state_file: Some(
            env::var("KR_STATE_FILE").unwrap_or_else(|_| "/tmp/kr-server-state.txt".to_string()),
        ),
        session_file: env::var("KR_SESSION_FILE")
            .ok()
            .map(|p| p),
        lobby_bots: env::var("KR_LOBBY_BOTS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(6),
        lobby_bots_active: env::var("KR_LOBBY_BOTS_ACTIVE")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(true),
        ..ServerConfig::default()
    };

    let mut bot_weights_path: Option<String> = env::var("KR_BOT_WEIGHTS")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let mut assets_dir: Option<String> = env::var("KR_ASSETS_DIR")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--bind" => {
                if let Some(v) = args.next() {
                    cfg.bind_addr = v;
                }
            }
            "--public-host" => {
                if let Some(v) = args.next() {
                    cfg.public_host = v;
                }
            }
            "--public-port" => {
                if let Some(v) = args.next() {
                    if let Ok(p) = v.parse() {
                        cfg.public_port = p;
                    }
                }
            }
            "--sandbox-host" => {
                if let Some(v) = args.next() {
                    let trimmed = v.trim();
                    if !trimmed.is_empty() {
                        cfg.sandbox_host = Some(trimmed.to_string());
                    }
                }
            }
            "--sandbox-port" => {
                if let Some(v) = args.next() {
                    if let Ok(p) = v.parse() {
                        cfg.sandbox_port = Some(p);
                    }
                }
            }
            "--region" => {
                if let Some(v) = args.next() {
                    cfg.region = kr_server::room::resolve_backend_region(&v);
                }
            }
            "--tick-rate" => {
                if let Some(v) = args.next() {
                    if let Ok(t) = v.parse() {
                        cfg.tick_rate = t;
                    }
                }
            }
            "--strict-ahnum" => {
                cfg.strict_ah_num = true;
            }
            "--lobby-bots" => {
                if let Some(v) = args.next() {
                    if let Ok(n) = v.parse() {
                        cfg.lobby_bots = n;
                    }
                }
            }
            "--no-lobby-bots" => {
                cfg.lobby_bots = 0;
            }
            "--session-file" => {
                if let Some(v) = args.next() {
                    cfg.session_file = Some(v);
                }
            }
            "--bot-weights" => {
                if let Some(v) = args.next() {
                    bot_weights_path = Some(v);
                }
            }
            "--assets-dir" => {
                if let Some(v) = args.next() {
                    let trimmed = v.trim();
                    if !trimmed.is_empty() {
                        assets_dir = Some(trimmed.to_string());
                    }
                }
            }
            "--help" | "-h" => {
                println!(
                    "kr-server [--bind HOST:PORT] [--public-host HOST] [--public-port PORT] \
                     [--region REGION] [--tick-rate HZ] [--strict-ahnum] \
                     [--lobby-bots N] [--no-lobby-bots] [--session-file PATH] \
                     [--bot-weights PATH] [--assets-dir PATH]"
                );
                return;
            }
            _ => {}
        }
    }

    if let Some(ref dir) = assets_dir {
        env::set_var("KR_ASSETS_DIR", dir);
        env::set_var("KRUNKER_NATIVE_ASSETS_DIR", dir);
    }

    if let Some(ref weights_path) = bot_weights_path {
        if let Err(e) = kr_server::init_global_policy_from_path(weights_path) {
            eprintln!("kr-server failed to load bot weights {weights_path}: {e}");
            std::process::exit(1);
        }
        println!("kr-server loaded bot weights from {weights_path}");
    }

    let server = match KrServer::spawn(cfg.clone()) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("kr-server failed to bind {}: {e}", cfg.bind_addr);
            std::process::exit(1);
        }
    };
    kr_server::listener::install_crash_and_signal_handlers(
        std::sync::Arc::clone(&server.rooms),
        server.shutdown_flag(),
        cfg.state_file.clone(),
    );
    println!(
        "kr-server listening on http://{} (public {}:{}, region {}, tick {}Hz, assets {})",
        server.local_addr,
        cfg.public_host,
        cfg.public_port,
        cfg.region,
        cfg.tick_rate,
        kr_assets::tex_loader::native_assets_dir().display()
    );
    server.wait();
}
