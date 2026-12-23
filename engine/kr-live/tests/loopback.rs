//! Real local TCP loopback tests for `kr-live`.
//!
//! Spawns real `std::net::TcpListener` servers implementing the actual HTTP/1.1,
//! RFC 6455 WebSocket, MessagePack, and `ahNum` trailer framing, asserting
//! byte-exact request/response shapes.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

use kr_live::accounts::{AccountRecord, AccountStore};
use kr_live::matchmaker::{
    MatchmakerClient, MatchmakerConfig, MatchmakerError, SeekGameRequest,
};
use kr_live::protocol::{
    decode_c2s_frame, decode_s2c_frame, encode_c2s_frame, encode_s2c_frame, encode_value,
    js_number_to_string, AhNumState, C2sPacketId, MpReader, MpValue, S2cPacketId,
    KRUNKER_AHNUM_STEP,
};
use kr_live::r#match::{
    InputFrame, JoinParams, MatchClient, MatchEvent, ADD_PLAYERS_STRIDE,
};
use kr_live::session::{LoginOutcome, SessionClient, SessionConfig};
use kr_live::ws::{compute_accept_key, NoTlsConnector, RustlsConnector, WsClient, WsError};

fn read_http_request(stream: &mut TcpStream) -> (String, String, String) {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 1024];
    let mut header_end = None;
    let mut content_len = 0usize;

    loop {
        let n = stream.read(&mut chunk).expect("read http request");
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
        if header_end.is_none() {
            if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                header_end = Some(pos + 4);
                let head = String::from_utf8_lossy(&buf[..pos]);
                for line in head.split("\r\n") {
                    if let Some((k, v)) = line.split_once(':') {
                        if k.trim().eq_ignore_ascii_case("content-length") {
                            content_len = v.trim().parse::<usize>().unwrap_or(0);
                        }
                    }
                }
            }
        }
        if let Some(end) = header_end {
            if buf.len() >= end + content_len {
                break;
            }
        }
    }

    let end = header_end.expect("header terminator");
    let head = String::from_utf8_lossy(&buf[..end - 4]).into_owned();
    let first_line = head.split("\r\n").next().unwrap_or("").to_string();
    let body = String::from_utf8_lossy(&buf[end..end + content_len]).into_owned();
    (first_line, head, body)
}

fn read_ws_client_frame(stream: &mut TcpStream) -> (u8, Vec<u8>) {
    let mut hdr = [0u8; 2];
    stream.read_exact(&mut hdr).expect("read ws hdr");
    let opcode = hdr[0] & 0x0f;
    assert_ne!(hdr[1] & 0x80, 0, "client ws frame must be masked");
    let len_byte = hdr[1] & 0x7f;
    let len = if len_byte < 126 {
        usize::from(len_byte)
    } else if len_byte == 126 {
        let mut ext = [0u8; 2];
        stream.read_exact(&mut ext).expect("read len16");
        usize::from(u16::from_be_bytes(ext))
    } else {
        let mut ext = [0u8; 8];
        stream.read_exact(&mut ext).expect("read len64");
        u64::from_be_bytes(ext) as usize
    };
    let mut mask = [0u8; 4];
    stream.read_exact(&mut mask).expect("read mask");
    let mut payload = vec![0u8; len];
    stream.read_exact(&mut payload).expect("read payload");
    for (i, b) in payload.iter_mut().enumerate() {
        *b ^= mask[i & 3];
    }
    (opcode, payload)
}

fn write_ws_server_binary(stream: &mut TcpStream, payload: &[u8]) {
    let mut out = Vec::with_capacity(10 + payload.len());
    out.push(0x82); // FIN + binary opcode
    if payload.len() < 126 {
        out.push(payload.len() as u8);
    } else if payload.len() <= u16::MAX as usize {
        out.push(126);
        out.extend_from_slice(&(payload.len() as u16).to_be_bytes());
    } else {
        out.push(127);
        out.extend_from_slice(&(payload.len() as u64).to_be_bytes());
    }
    out.extend_from_slice(payload);
    stream.write_all(&out).expect("write server ws frame");
    stream.flush().expect("flush server ws frame");
}

fn mp_array_bytes(items: Vec<MpValue>) -> Vec<u8> {
    let mut buf = Vec::new();
    encode_value(&MpValue::Array(items), &mut buf);
    buf
}

#[test]
fn loopback_session_login_and_me_contract() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind session server");
    let addr = listener.local_addr().unwrap();

    let server = thread::spawn(move || {
        // 1) POST /auth/login/email
        let (mut s1, _) = listener.accept().unwrap();
        let (req_line, headers, body) = read_http_request(&mut s1);
        assert_eq!(req_line, "POST /auth/login/email HTTP/1.1");
        assert!(headers.contains("Content-Type: application/json"));
        assert!(headers.contains("x-channel: web"));
        assert_eq!(body, r#"{"email":"vida@krunker.io","password":"secret"}"#);
        let resp_body = r#"{"token":"tok_abc123","refreshToken":"ref_xyz","username":"vida","accountId":42}"#;
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            resp_body.len(),
            resp_body
        );
        s1.write_all(resp.as_bytes()).unwrap();
        drop(s1);

        // 2) GET /v1/players/me
        let (mut s2, _) = listener.accept().unwrap();
        let (req_line2, headers2, _body2) = read_http_request(&mut s2);
        assert_eq!(req_line2, "GET /v1/players/me HTTP/1.1");
        assert!(headers2.contains("Authorization: Bearer tok_abc123"));
        assert!(headers2.contains("x-channel: web"));
        let me_body = r#"{"id":42,"username":"vida","kr":1337}"#;
        let resp2 = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            me_body.len(),
            me_body
        );
        s2.write_all(resp2.as_bytes()).unwrap();
    });

    let base = format!("http://{addr}");
    let client = SessionClient::new(SessionConfig {
        api_base: base.clone(),
        gapi_base: base.clone(),
        crucible_base: base,
        channel: "web".to_string(),
        timeout: Duration::from_secs(5),
    });

    let outcome = client
        .login_email("vida@krunker.io", "secret")
        .expect("login_email");
    let session = match outcome {
        LoginOutcome::Authenticated(s) => s,
        other => panic!("expected Authenticated, got {other:?}"),
    };
    assert_eq!(session.access_token, "tok_abc123");
    assert_eq!(session.refresh_token.as_deref(), Some("ref_xyz"));
    assert_eq!(session.username.as_deref(), Some("vida"));
    assert_eq!(session.account_id.as_deref(), Some("42"));

    let me = client.fetch_me(&session).expect("fetch_me");
    assert_eq!(me.get("kr").and_then(|v| v.as_u64()), Some(1337));

    server.join().unwrap();
}

#[test]
fn loopback_matchmaker_seek_game_and_captcha_contract() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mm server");
    let addr = listener.local_addr().unwrap();

    let server = thread::spawn(move || {
        // 1) GET /seek-game
        let (mut s1, _) = listener.accept().unwrap();
        let (req_line, headers, _) = read_http_request(&mut s1);
        assert_eq!(
            req_line,
            "GET /seek-game?hostname=beta.krunker.io&region=de-fra&autoChangeGame=false&version=4.0.6 HTTP/1.1"
        );
        assert!(headers.contains("accept-language: en-US,en;q=0.6;"));
        let body = r#"{"host":"127.0.0.1","port":5082,"gameId":"FRA:ab12c","region":"de-fra","clientId":"cid9","token":"at_tok"}"#;
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            body.len(),
            body
        );
        s1.write_all(resp.as_bytes()).unwrap();
        drop(s1);

        // 2) CaptchaRequired error (IDA 0x8407b0)
        let (mut s2, _) = listener.accept().unwrap();
        let _ = read_http_request(&mut s2);
        let err_body = r#"{"error":"CaptchaRequired"}"#;
        let resp2 = format!(
            "HTTP/1.1 403 Forbidden\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            err_body.len(),
            err_body
        );
        s2.write_all(resp2.as_bytes()).unwrap();
    });

    let mm = MatchmakerClient::new(MatchmakerConfig {
        base_url: format!("http://{addr}"),
        timeout: Duration::from_secs(5),
        channel: "web".to_string(),
    });

    let req = SeekGameRequest {
        hostname: "beta.krunker.io".to_string(),
        region: Some("de-fra".to_string()),
        auto_change_game: false,
        ..SeekGameRequest::default()
    };
    let assigned = mm.seek_game(&req, None).expect("seek_game");
    assert_eq!(assigned.host, "127.0.0.1");
    assert_eq!(assigned.port, Some(5082));
    assert_eq!(assigned.game_id, "FRA:ab12c");
    assert_eq!(assigned.region, "de-fra");
    assert_eq!(
        assigned.ws_url_full(Some("ck1"), Some("at_tok"), Some(2)),
        "ws://127.0.0.1:5082/ws?gameId=FRA%3Aab12c&clientKey=ck1&at=at_tok&luau=2"
    );

    let err = mm.seek_game(&req, None).unwrap_err();
    assert!(matches!(err, MatchmakerError::CaptchaRequired));

    server.join().unwrap();
}

#[test]
fn loopback_live_match_ws_msgpack_and_ahnum_framing() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind ws server");
    let addr = listener.local_addr().unwrap();

    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let (req_line, headers, _) = read_http_request(&mut stream);
        assert_eq!(req_line, "GET /ws?gameId=FRA%3Aab12c HTTP/1.1");

        let ws_key = headers
            .split("\r\n")
            .find_map(|line| {
                let (k, v) = line.split_once(':')?;
                if k.trim().eq_ignore_ascii_case("sec-websocket-key") {
                    Some(v.trim().to_string())
                } else {
                    None
                }
            })
            .expect("Sec-WebSocket-Key");

        let accept = compute_accept_key(&ws_key);
        let upgrade = format!(
            "HTTP/1.1 101 Switching Protocols\r\n\
             Upgrade: websocket\r\n\
             Connection: Upgrade\r\n\
             Sec-WebSocket-Accept: {accept}\r\n\r\n"
        );
        stream.write_all(upgrade.as_bytes()).unwrap();
        stream.flush().unwrap();

        // 1) S2C io-init
        write_ws_server_binary(
            &mut stream,
            &mp_array_bytes(vec![
                MpValue::Str("io-init".to_string()),
                MpValue::Str("sock_self".to_string()),
            ]),
        );

        // 2) S2C init
        write_ws_server_binary(
            &mut stream,
            &mp_array_bytes(vec![
                MpValue::Str("init".to_string()),
                MpValue::Str("Burg".to_string()),
                MpValue::Str("FFA".to_string()),
            ]),
        );

        // 3) Read C2S "en" (ENTER_GAME) and verify fixarray(13) + 35-elem enter + ahNum step #1
        let (op1, frame1) = read_ws_client_frame(&mut stream);
        assert_eq!(op1, 0x02);
        let mut r1 = MpReader::new(&frame1);
        let v1 = r1.read_value();
        let a1 = v1.as_array().expect("en array");
        assert_eq!(a1.len(), 13);
        assert_eq!(a1[0].as_str(), Some("en"));
        assert_eq!(a1[1].as_array().map(|a| a.len()), Some(35));
        assert_eq!(&frame1[r1.pos()..], &[0x00, 0x02]);

        // 4) S2C "0" (ADD_PLAYERS) with 53-stride player list
        let mut plist = vec![MpValue::Nil; ADD_PLAYERS_STRIDE];
        plist[0] = MpValue::Str("sock_self".to_string());
        plist[1] = MpValue::Uint(7);
        plist[2] = MpValue::F32(10.0);
        plist[3] = MpValue::F32(2.0);
        plist[4] = MpValue::F32(-5.0);
        plist[5] = MpValue::Str("vida".to_string());
        plist[6] = MpValue::Uint(0);
        plist[7] = MpValue::Int(100);
        plist[8] = MpValue::Int(100);
        plist[44] = MpValue::Bool(false);
        write_ws_server_binary(
            &mut stream,
            &mp_array_bytes(vec![
                MpValue::Str("0".to_string()),
                MpValue::Array(plist),
            ]),
        );

        // 5) S2C "l" (SYNC_PLAYER) -> client auto-replies C2S "v" (PONG)
        let mut sync_state = vec![MpValue::Uint(0); 26];
        sync_state[0] = MpValue::Uint(12); // inputSN
        sync_state[1] = MpValue::Uint(28); // ping
        sync_state[2] = MpValue::F32(11.5);
        sync_state[3] = MpValue::F32(2.0);
        sync_state[4] = MpValue::F32(-4.5);
        write_ws_server_binary(
            &mut stream,
            &mp_array_bytes(vec![
                MpValue::Str("l".to_string()),
                MpValue::Array(sync_state),
            ]),
        );

        // Read C2S "v" (PONG) -> ahNum step #2 (0xE1 + 0xE1 = 0xC2 -> [0x0C, 0x02])
        let (op2, frame2) = read_ws_client_frame(&mut stream);
        assert_eq!(op2, 0x02);
        let mut r2 = MpReader::new(&frame2);
        let v2 = r2.read_value();
        let a2 = v2.as_array().unwrap();
        assert_eq!(a2[0].as_str(), Some("v"));
        assert_eq!(a2[1].as_u64(), Some(12));
        assert_eq!(&frame2[r2.pos()..], &[0x00, 0x04]);

        // 6) Read C2S "q" (INPUT) -> fixarray(7) delta window + ahNum step #3 (0x06 -> [0x00, 0x06])
        let (op3, frame3) = read_ws_client_frame(&mut stream);
        assert_eq!(op3, 0x02);
        let mut r3 = MpReader::new(&frame3);
        let v3 = r3.read_value();
        let a3 = v3.as_array().expect("q array");
        assert_eq!(a3.len(), 7);
        assert_eq!(a3[0].as_str(), Some("q"));
        assert_eq!(&frame3[r3.pos()..], &[0x00, 0x06]);

        // 7) Read C2S "cptR" -> EXEMPT from ahNum step! Trailer stays [0x00, 0x06]
        let (op4, frame4) = read_ws_client_frame(&mut stream);
        assert_eq!(op4, 0x02);
        let mut r4 = MpReader::new(&frame4);
        let v4 = r4.read_value();
        assert_eq!(v4.as_array().and_then(|a| a[0].as_str()), Some("cptR"));
        assert_eq!(&frame4[r4.pos()..], &[0x00, 0x06]);

        // 8) S2C "4" (DO_DAMAGE), "3" (KILL_PLAYER), "5" (GET_SCORE), "pi" (SOCKET_PING)
        write_ws_server_binary(
            &mut stream,
            &mp_array_bytes(vec![
                MpValue::Str("4".to_string()),
                MpValue::Uint(9),
                MpValue::Int(100),
                MpValue::Bool(true),
                MpValue::Bool(true),
                MpValue::Bool(false),
                MpValue::Bool(false),
            ]),
        );
        write_ws_server_binary(
            &mut stream,
            &mp_array_bytes(vec![
                MpValue::Str("3".to_string()),
                MpValue::Uint(9),
                MpValue::Uint(1),
                MpValue::Uint(7),
                MpValue::Nil,
                MpValue::Map(vec![
                    (MpValue::Str("wId".to_string()), MpValue::Uint(1)),
                    (MpValue::Str("hs".to_string()), MpValue::Bool(true)),
                ]),
                MpValue::Bool(false),
            ]),
        );
        write_ws_server_binary(
            &mut stream,
            &mp_array_bytes(vec![
                MpValue::Str("5".to_string()),
                MpValue::Int(150),
                MpValue::Bool(false),
                MpValue::Nil,
                MpValue::Uint(0),
            ]),
        );
        write_ws_server_binary(
            &mut stream,
            &mp_array_bytes(vec![MpValue::Str("pi".to_string())]),
        );

        // Read C2S "po" (PING reply to "pi") -> ahNum step #4 (0x06 + 0x02 = 0x08 -> [0x00, 0x08])
        let (op5, frame5) = read_ws_client_frame(&mut stream);
        assert_eq!(op5, 0x02);
        let mut r5 = MpReader::new(&frame5);
        let v5 = r5.read_value();
        assert_eq!(v5.as_array().and_then(|a| a[0].as_str()), Some("po"));
        assert_eq!(&frame5[r5.pos()..], &[0x00, 0x08]);
    });

    let ws_url = format!("ws://{addr}/ws?gameId=FRA%3Aab12c");
    let mut client = MatchClient::connect(&ws_url, &[]).expect("connect match client");

    assert_eq!(
        client.poll_once().unwrap(),
        MatchEvent::IoInit {
            socket_id: "sock_self".to_string()
        }
    );
    assert_eq!(
        client.poll_once().unwrap(),
        MatchEvent::InitGame {
            map: Some("Burg".to_string()),
            map_index: None,
            mode: Some("FFA".to_string()),
        }
    );

    client.send_join(&JoinParams::default()).unwrap();

    assert_eq!(client.poll_once().unwrap(), MatchEvent::PlayersAdded(vec![7]));
    assert_eq!(client.state().self_sid, Some(7));

    assert_eq!(
        client.poll_once().unwrap(),
        MatchEvent::SelfSynced {
            input_sn: 12,
            ping: 28,
        }
    );
    assert_eq!(client.state().players[&7].pos, [11.5, 2.0, -4.5]);

    client
        .send_input(&InputFrame {
            seq: 13,
            delta_ms: 16,
            x_dire: 0.25,
            y_dire: 1.5,
            move_dir: 0,
            shoot: true,
            scope: false,
            jump: false,
            crouch: false,
            reload: false,
            weapon_swap: -1,
        })
        .unwrap();
    client.send_captcha_reply("turnstile_ok").unwrap();

    match client.poll_once().unwrap() {
        MatchEvent::Damage(d) => {
            assert_eq!(d.target_sid, 9);
            assert_eq!(d.damage, 100);
            assert!(d.crit && d.kill);
        }
        other => panic!("expected Damage, got {other:?}"),
    }
    match client.poll_once().unwrap() {
        MatchEvent::Kill(k) => {
            assert_eq!(k.killer_sid, 7);
            assert_eq!(k.victim_sid, 9);
            assert_eq!(k.weapon_id, Some(1));
            assert!(k.headshot);
        }
        other => panic!("expected Kill, got {other:?}"),
    }
    match client.poll_once().unwrap() {
        MatchEvent::Score(s) => {
            assert_eq!(s.delta, 150);
            assert_eq!(client.state().score_total, 150);
        }
        other => panic!("expected Score, got {other:?}"),
    }
    assert_eq!(client.poll_once().unwrap(), MatchEvent::SocketPing);

    server.join().unwrap();
}

#[test]
fn protocol_ida_edge_cases_and_account_store_roundtrip() {
    // IDA 0xb76c10 JS number formatting rules
    assert_eq!(js_number_to_string(0.0), "0");
    assert_eq!(js_number_to_string(-0.0), "0");
    assert_eq!(js_number_to_string(f64::INFINITY), "Infinity");
    assert_eq!(js_number_to_string(f64::NEG_INFINITY), "-Infinity");
    assert_eq!(js_number_to_string(42.0), "42");
    assert_eq!(js_number_to_string(-9_007_199_254_740_991.0), "-9007199254740991");
    assert_eq!(js_number_to_string(1e21), "1e+21");

    // IDA 0xb77720 truncated stream sets err=true and returns Nil
    let mut r = MpReader::new(&[0xcd, 0x01]); // uint16 missing 2nd byte
    let v = r.read_value();
    assert!(r.is_err());
    assert_eq!(v, MpValue::Uint(0));

    // ahNum stepping verification
    let mut ah = AhNumState::new();
    let t1 = ah.next_trailer("en");
    assert_eq!(t1, [(KRUNKER_AHNUM_STEP >> 4) & 0x0f, KRUNKER_AHNUM_STEP & 0x0f]);
    let t_exempt = ah.next_trailer("cptR");
    assert_eq!(t_exempt, t1);

    // AccountStore disk roundtrip
    let tmp_path = std::env::temp_dir().join(format!(
        "kr-live-accounts-test-{}.json",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&tmp_path);

    let mut store = AccountStore::open(&tmp_path).expect("open new store");
    let mut rec = AccountRecord::new("vida", "tok_live_1", "beta.krunker.io");
    rec.email = Some("vida@krunker.io".to_string());
    rec.refresh_token = Some("ref_live_1".to_string());
    store.upsert(rec.clone(), true);
    store.save().expect("save store");

    let reloaded = AccountStore::open(&tmp_path).expect("reload store");
    assert_eq!(reloaded.active(), Some(&rec));
    assert_eq!(reloaded.list().len(), 1);

    let _ = std::fs::remove_file(&tmp_path);

    // Numeric S2C opcode (sub_B807D0 0x00..=0x9A) + S2C 2-byte trailer (sub_B7FF40) + C2S decode
    let num_frame = encode_s2c_frame(
        &S2cPacketId::Numeric(0x2a),
        &[MpValue::Str("vida".to_string()), MpValue::Str("ok".to_string())],
    );
    let (nid, nargs, ntrail) = decode_s2c_frame(&num_frame).expect("decode numeric s2c");
    assert_eq!(nid, S2cPacketId::AddChat);
    assert_eq!(nid.numeric_opcode(), Some(0x2a));
    assert_eq!(nargs.len(), 2);
    assert_eq!(ntrail, vec![0x00, 0x00]);

    let unknown_num = encode_s2c_frame(&S2cPacketId::from_numeric(0x50), &[]);
    let (uid, _, utrail) = decode_s2c_frame(&unknown_num).expect("decode numeric 0x50");
    assert_eq!(uid, S2cPacketId::Numeric(0x50));
    assert_eq!(utrail, vec![0x00, 0x00]);

    let mut ah2 = AhNumState::new();
    let c2s_raw = encode_c2s_frame(&C2sPacketId::Ping, &[], &mut ah2);
    let (wire, cargs, ctrail) = decode_c2s_frame(&c2s_raw).expect("decode c2s");
    assert_eq!(wire, "po");
    assert!(cargs.is_empty());
    assert_eq!(ctrail, vec![0x00, 0x02]);

    // TLS connector construction and NoTlsConnector rejection
    let _rustls = RustlsConnector::new();
    let err = WsClient::connect_with_tls("wss://127.0.0.1:1/ws", &[], &NoTlsConnector);
    assert!(matches!(err, Err(WsError::Io(_)) | Err(WsError::TlsNotAvailable(_))));
}

#[test]
#[ignore]
fn live_tls_matchmaker_generate_token() {
    let mm = MatchmakerClient::new(MatchmakerConfig {
        base_url: "https://matchmaker.beta.krunker.io".to_string(),
        timeout: Duration::from_secs(10),
        channel: "web".to_string(),
    });
    let tok = mm
        .generate_token()
        .expect("live HTTPS GET /generate-token via RustlsConnector");
    assert!(tok.contains(':'), "expected ts:nonce:sig token, got {tok}");
}
