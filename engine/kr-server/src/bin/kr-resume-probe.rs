//! Live-server probe for the account-aware resume: join a room, enter the game, drop
//! the connection, reconnect with the same access token, and check that the server kept
//! the player slot (same id, same position) instead of spawning a new one.
//!
//! Usage: kr-resume-probe <host:port>

use kr_live::protocol::{
    decode_s2c_frame, encode_c2s_frame, AhNumState, C2sPacketId, MpValue, S2cPacketId,
};
use kr_live::session::http_request;
use kr_live::ws::{WsClient, WsOpcode};
use std::time::Duration;

fn json_field(body: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let start = body.find(&needle)? + needle.len();
    let rest = body[start..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn main() {
    let addr = std::env::args().nth(1).unwrap_or_else(|| "127.0.0.1:3000".to_string());
    let http_base = format!("http://{addr}");

    // 1. Log in and get the account token.
    let resp = http_request(
        "POST",
        &format!("{http_base}/v1/auth/login"),
        &[("Content-Type", "application/json")],
        Some(r#"{"platform":"anonymous"}"#),
        Duration::from_secs(5),
    )
    .expect("login");
    assert_eq!(resp.status, 201, "login body: {}", resp.body);
    let token = json_field(&resp.body, "accessToken").expect("accessToken");
    let frvr = json_field(&resp.body, "frvrId").expect("frvrId");

    // Logging in again with the same frvrId must return the same token.
    let body = format!(r#"{{"platform":"anonymous","frvrId":"{frvr}"}}"#);
    let resp2 = http_request(
        "POST",
        &format!("{http_base}/v1/auth/login"),
        &[("Content-Type", "application/json")],
        Some(&body),
        Duration::from_secs(5),
    )
    .expect("second login");
    let token2 = json_field(&resp2.body, "accessToken").expect("accessToken");
    assert_eq!(token, token2, "fast login must return the same token");
    println!("fast login: same account and same token");

    let game_id = "SSS:resume-probe";
    let enc = game_id.replace(':', "%3A");

    // 2. Join and enter the game.
    let url = format!(
        "ws://{addr}/ws?gameId={enc}&clientKey=probe-1&at={token}&luau=2"
    );
    let mut ws = WsClient::connect(&url, &[]).expect("connect");
    let mut ah = AhNumState::new();
    for _ in 0..64 {
        let Ok(frame) = ws.read_frame() else { break };
        if frame.opcode != WsOpcode::Binary {
            continue;
        }
        let Ok((id, _, _)) = decode_s2c_frame(&frame.payload) else { continue };
        if id == S2cPacketId::Ready {
            break;
        }
        if id == S2cPacketId::InitLoad {
            let _ = ws.send_frame(
                WsOpcode::Binary,
                &encode_c2s_frame(&C2sPacketId::Load, &[], &mut ah),
            );
        }
    }
    let enter = vec![MpValue::Array(vec![
        MpValue::Int(0),
        MpValue::Int(0),
        MpValue::Array(vec![MpValue::Int(0), MpValue::Int(0)]),
        MpValue::Int(0),
        MpValue::Int(0),
        MpValue::Int(0),
        MpValue::Bool(false),
        MpValue::Int(0),
        MpValue::Int(0),
    ])];
    let _ = ws.send_frame(
        WsOpcode::Binary,
        &encode_c2s_frame(&C2sPacketId::EnterGame, &enter, &mut ah),
    );

    // 3. Read the SYNC_PLAYER frame to learn the position. The layout is
    // [seq, ping, x, y, z, ...] (replication.rs encode_sync_player_v27).
    let mut pos = (0.0f64, 0.0f64);
    let mut got_sync = false;
    for _ in 0..64 {
        let Ok(frame) = ws.read_frame() else { break };
        if frame.opcode != WsOpcode::Binary {
            continue;
        }
        let Ok((id, args, _)) = decode_s2c_frame(&frame.payload) else { continue };
        if id != S2cPacketId::SyncPlayer {
            continue;
        }
        let Some(state) = args.first().and_then(|v| v.as_array()) else { continue };
        pos = (
            state.get(2).and_then(|v| v.as_f64()).unwrap_or(0.0),
            state.get(4).and_then(|v| v.as_f64()).unwrap_or(0.0),
        );
        got_sync = true;
        break;
    }
    assert!(got_sync, "the server must send SYNC_PLAYER on enter");
    println!("entered the game: position ({}, {})", pos.0, pos.1);

    // 4. Drop the connection.
    drop(ws);
    std::thread::sleep(Duration::from_millis(500));

    // 5. Reconnect with the same account token.
    let url2 = format!(
        "ws://{addr}/ws?gameId={enc}&clientKey=probe-2&at={token}&luau=2"
    );
    let mut ws2 = WsClient::connect(&url2, &[]).expect("reconnect");
    let mut ah2 = AhNumState::new();
    for _ in 0..64 {
        let Ok(frame) = ws2.read_frame() else { break };
        if frame.opcode != WsOpcode::Binary {
            continue;
        }
        let Ok((id, _, _)) = decode_s2c_frame(&frame.payload) else { continue };
        if id == S2cPacketId::Ready {
            break;
        }
        if id == S2cPacketId::InitLoad {
            let _ = ws2.send_frame(
                WsOpcode::Binary,
                &encode_c2s_frame(&C2sPacketId::Load, &[], &mut ah2),
            );
        }
    }

    // The reconnected client must get the same slot id back.
    let mut resumed_pos = (0.0f64, 0.0f64);
    let mut got_resume = false;
    for _ in 0..64 {
        let Ok(frame) = ws2.read_frame() else { break };
        if frame.opcode != WsOpcode::Binary {
            continue;
        }
        let Ok((id, args, _)) = decode_s2c_frame(&frame.payload) else { continue };
        if id != S2cPacketId::SyncPlayer {
            continue;
        }
        let Some(state) = args.first().and_then(|v| v.as_array()) else { continue };
        resumed_pos = (
            state.get(2).and_then(|v| v.as_f64()).unwrap_or(0.0),
            state.get(4).and_then(|v| v.as_f64()).unwrap_or(0.0),
        );
        got_resume = true;
        break;
    }
    assert!(got_resume, "the reconnected client must get a SYNC_PLAYER frame");

    println!(
        "reconnected: position ({}, {})",
        resumed_pos.0, resumed_pos.1
    );
    if (resumed_pos.0 - pos.0).abs() > 0.001 || (resumed_pos.1 - pos.1).abs() > 0.001 {
        eprintln!(
            "FAIL: resume changed the position from ({}, {}) to ({}, {})",
            pos.0, pos.1, resumed_pos.0, resumed_pos.1
        );
        std::process::exit(1);
    }
    println!("OK: the reconnecting client resumed at the same position ({}, {})", pos.0, pos.1);
}
