//! Live-server probe: connects to a running `kr-server` over the real WebSocket wire,
//! reads the `ADD_PLAYERS` ("0") frame the `load` handshake returns, and checks that the
//! lobby carries the server-driven simulated players and that their positions move.
//!
//! Usage: kr-live-probe <host:port> [gameId]

use kr_live::protocol::{
    decode_s2c_frame, encode_c2s_frame, AhNumState, C2sPacketId, S2cPacketId,
};
use kr_live::ws::{WsClient, WsOpcode};
use std::time::{Duration, Instant};

const ADD_PLAYERS_STRIDE: usize = 53;
const UPDATE_PLAYERS_STRIDE: usize = 13;

fn main() {
    let addr = std::env::args().nth(1).unwrap_or_else(|| "127.0.0.1:3000".to_string());
    let game_id = std::env::args().nth(2).unwrap_or_else(|| "SSS:fyz64".to_string());
    let enc_game = game_id.replace(':', "%3A");
    let url = format!("ws://{addr}/ws?gameId={enc_game}&clientKey=live-probe&at=&luau=2");

    let mut ws = WsClient::connect(&url, &[]).expect("connect");
    let mut ah = AhNumState::new();

    let mut names: Vec<String> = Vec::new();
    let mut first: Vec<(f64, f64)> = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(6);

    while Instant::now() < deadline && first.is_empty() {
        let Ok(frame) = ws.read_frame() else { break };
        if frame.opcode != WsOpcode::Binary {
            continue;
        }
        let Ok((id, args, _)) = decode_s2c_frame(&frame.payload) else { continue };
        match id {
            S2cPacketId::InitLoad => {
                let _ = ws.send_frame(
                    WsOpcode::Binary,
                    &encode_c2s_frame(&C2sPacketId::Load, &[], &mut ah),
                );
            }
            S2cPacketId::AddPlayers => {
                let Some(list) = args.first().and_then(|v| v.as_array()) else { continue };
                let mut n = 0;
                while (n + 1) * ADD_PLAYERS_STRIDE <= list.len() {
                    let base = n * ADD_PLAYERS_STRIDE;
                    names.push(list[base + 5].as_str().unwrap_or("?").to_string());
                    first.push((
                        list[base + 3].as_f64().unwrap_or(0.0),
                        list[base + 4].as_f64().unwrap_or(0.0),
                    ));
                    n += 1;
                }
            }
            _ => {}
        }
    }

    if first.is_empty() {
        eprintln!("FAIL: the lobby room sent no players");
        std::process::exit(1);
    }
    println!("lobby room {game_id} carries {} players", first.len());
    for name in &names {
        println!("  {name}");
    }

    // Read UPDATE_PLAYERS frames until one carries a moved position.
    let mut moved = false;
    let until = Instant::now() + Duration::from_secs(5);
    while Instant::now() < until && !moved {
        let Ok(frame) = ws.read_frame() else { break };
        if frame.opcode != WsOpcode::Binary {
            continue;
        }
        let Ok((id, args, _)) = decode_s2c_frame(&frame.payload) else { continue };
        if id != S2cPacketId::UpdatePlayers {
            continue;
        }
        let Some(list) = args.first().and_then(|v| v.as_array()) else { continue };
        let mut n = 0;
        while (n + 1) * UPDATE_PLAYERS_STRIDE <= list.len() {
            let base = n * UPDATE_PLAYERS_STRIDE;
            let x = list[base + 1].as_f64().unwrap_or(0.0);
            let z = list[base + 2].as_f64().unwrap_or(0.0);
            if first.iter().any(|(fx, fz)| (fx - x).abs() > 0.01 || (fz - z).abs() > 0.01) {
                moved = true;
                break;
            }
            n += 1;
        }
    }

    let all_sim = names.iter().all(|n| n.starts_with("sim_"));
    println!("all players simulated: {}", if all_sim { "yes" } else { "no" });
    println!("players moved: {}", if moved { "yes" } else { "no" });
    if !all_sim {
        eprintln!("FAIL: the lobby carries a player that is not a simulated one");
        std::process::exit(1);
    }
    if !moved {
        eprintln!("FAIL: the simulated players never moved");
        std::process::exit(1);
    }
    println!("OK");
}
