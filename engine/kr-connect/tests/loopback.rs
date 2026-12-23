use kr_connect::{
    decode_js_value, encode_js_value, AuthLookupRequest, GameSession, JsValue, MatchEvent,
    MatchmakerRequest, SeekResponse, SessionState, WsCloseCode, WsFrame, WsOpcode, WsStream,
};
use std::net::TcpListener;
use std::thread;
use std::time::Duration;

#[test]
fn loopback_websocket_framing_and_session_roundtrip() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let addr = listener.local_addr().unwrap();

    let server_handle = thread::spawn(move || {
        let (tcp, _) = listener.accept().expect("accept client");
        let (mut ws, req_line) = WsStream::accept_server(tcp).expect("accept ws handshake");
        assert!(
            req_line.starts_with("GET /ws?gameId=LOCAL%3Atest1&at=tok99 HTTP/1.1"),
            "unexpected request line: {req_line}"
        );

        // 1. Receive join packet ["etr", "LOCAL:test1", 0, "vida"]
        let join_frame = ws.read_frame().expect("read join frame");
        assert_eq!(join_frame.opcode, WsOpcode::Binary);
        let join_val = decode_js_value(&join_frame.payload);
        assert_eq!(
            join_val,
            JsValue::Array(vec![
                JsValue::Str("etr".into()),
                JsValue::Str("LOCAL:test1".into()),
                JsValue::Int(0),
                JsValue::Str("vida".into()),
            ])
        );

        // 2. Send server init packet ["init", 1, "Burg"]
        let mut init_bytes = Vec::new();
        encode_js_value(
            &JsValue::Array(vec![
                JsValue::Str("init".into()),
                JsValue::Int(1),
                JsValue::Str("Burg".into()),
            ]),
            &mut init_bytes,
        );
        ws.write_frame(&WsFrame::binary(init_bytes))
            .expect("send init");

        // 3. Send app-level ping ["pi"] and verify client auto-replies with ["po"]
        let mut pi_bytes = Vec::new();
        encode_js_value(
            &JsValue::Array(vec![JsValue::Str("pi".into())]),
            &mut pi_bytes,
        );
        ws.write_frame(&WsFrame::binary(pi_bytes)).expect("send pi");

        let po_frame = ws.read_frame().expect("read po");
        assert_eq!(
            decode_js_value(&po_frame.payload),
            JsValue::Array(vec![JsValue::Str("po".into())])
        );

        // 4. Receive input tick & echo exact bytes back
        let tick_frame = ws.read_frame().expect("read tick");
        let expected_tick = tick_frame.payload.clone();
        ws.write_frame(&WsFrame::binary(expected_tick))
            .expect("echo tick");

        // 5. Receive close frame
        let close_frame = ws.read_frame().expect("read close");
        assert_eq!(close_frame.opcode, WsOpcode::Close);
        assert_eq!(close_frame.close_code(), Some(WsCloseCode::NORMAL));
    });

    let seek = SeekResponse::parse_json(&format!(
        r#"{{"host":"127.0.0.1","port":{},"gameId":"LOCAL:test1","region":"LOCAL","at":"tok99"}}"#,
        addr.port()
    ))
    .expect("parse seek");

    let mut session =
        GameSession::connect_plain(&seek, Some(Duration::from_secs(3))).expect("connect");
    assert_eq!(session.state(), SessionState::Connected);

    session.send_join(0, "vida").expect("send join");
    assert_eq!(session.state(), SessionState::InMatch);

    let init_ev = session.recv_event().expect("recv init");
    assert_eq!(
        init_ev,
        MatchEvent::Init(vec![JsValue::Int(1), JsValue::Str("Burg".into())])
    );

    let ping_ev = session.recv_event().expect("recv ping");
    assert_eq!(ping_ev, MatchEvent::Ping);

    session.send_input_tick(3, 1.25, -0.5, 1).expect("send tick");
    let echoed = session.recv_event().expect("recv echoed tick");
    assert_eq!(
        echoed,
        MatchEvent::Raw(JsValue::Array(vec![
            JsValue::Str("i".into()),
            JsValue::Int(1),
            JsValue::Int(3),
            JsValue::F32(1.25),
            JsValue::F32(-0.5),
            JsValue::Int(1),
        ]))
    );

    session.disconnect().expect("disconnect");
    assert_eq!(session.state(), SessionState::Disconnected);
    server_handle.join().expect("server thread");
}

#[test]
fn matchmaker_and_auth_requests_match_ida() {
    let req = MatchmakerRequest {
        region: Some("de-fra".to_string()),
        auto_change_game: true,
        ..MatchmakerRequest::default()
    };
    let url = req.build_seek_url();
    assert!(url.starts_with("https://matchmaker.krunker.io/seek-game?"));
    assert!(url.contains("hostname=krunker.io"));
    assert!(url.contains("version=4.0.6"));
    assert!(url.contains("region=de-fra"));
    assert!(url.contains("autoChangeGame=true"));

    let auth = AuthLookupRequest {
        api_base: "https://api.krunker.io/".to_string(),
        username: "vida".to_string(),
    };
    let (auth_url, headers, body) = auth.build_http_request();
    assert_eq!(auth_url, "https://api.krunker.io/auth/lookup");
    assert_eq!(headers, vec![("Content-Type", "application/json")]);
    assert_eq!(body, r#"{"username":"vida"}"#);
}
