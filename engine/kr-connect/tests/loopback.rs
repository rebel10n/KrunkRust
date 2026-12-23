use kr_connect::{
    decode_js_value, encode_js_value, AuthLookupRequest, AuthSession, BackendEndpoints,
    GameSession, JsValue, MatchEvent, MatchmakerRequest, PingList, SeekResponse, SessionState,
    ValidationToken, WsCloseCode, WsFrame, WsOpcode, WsStream, DEFAULT_LUAU_VERSION,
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

        let join_frame = ws.read_frame().expect("read join frame");
        assert_eq!(join_frame.opcode, WsOpcode::Binary);
        assert_eq!(
            decode_js_value(&join_frame.payload),
            JsValue::Array(vec![
                JsValue::Str("etr".into()),
                JsValue::Str("LOCAL:test1".into()),
                JsValue::Int(0),
                JsValue::Str("vida".into()),
            ])
        );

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

        let tick_frame = ws.read_frame().expect("read tick");
        ws.write_frame(&WsFrame::binary(tick_frame.payload.clone()))
            .expect("echo tick");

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
fn all_9_captured_backend_flows_match_contract_json() {
    let ep = BackendEndpoints::beta();

    // Flow 1: Auth login
    let login = ep.build_anonymous_login();
    assert_eq!(login.method, "POST");
    assert_eq!(login.url, "https://staging.crucible.frvr.com/v1/auth/login");
    assert_eq!(login.body.as_deref(), Some(r#"{"platform":"anonymous"}"#));
    let auth = AuthSession::parse_json(
        r#"{"accessToken":"jwt.abc.def","refreshToken":"ref.123","frvrId":"94a5732a-efe9-4be6-8dd8-105eae7f7f7b"}"#,
    )
    .expect("parse auth");
    assert_eq!(auth.frvr_id, "94a5732a-efe9-4be6-8dd8-105eae7f7f7b");

    // Flow 2: Matchmaker validation token (<unix_ts>:<16-char-nonce>:<44-char-base64>)
    let tok_req = ep.build_generate_token();
    assert_eq!(tok_req.url, "https://matchmaker.beta.krunker.io/generate-token");
    let raw_tok = format!("1766474296:0123456789abcdef:{}", "A".repeat(43) + "=");
    let vtok = ValidationToken::parse(&raw_tok).expect("parse validation token");
    assert_eq!(vtok.unix_ts, 1766474296);
    assert_eq!(vtok.nonce, "0123456789abcdef");

    // Flow 3: Ping list + regional ping
    let plist_req = ep.build_ping_list();
    assert_eq!(
        plist_req.url,
        "https://matchmaker.beta.krunker.io/ping-list?hostname=beta.krunker.io"
    );
    let plist = PingList::parse_json(
        r#"{"sss":"lobby-internal-eterno-jump-pqkj7-qnb94.staging.krunker.io:3000"}"#,
    )
    .expect("parse ping-list");
    assert_eq!(plist.regions[0].0, "sss");
    let rping = ep.build_region_ping(&plist.regions[0].1);
    assert_eq!(
        rping.url,
        "https://lobby-internal-eterno-jump-pqkj7-qnb94.staging.krunker.io/ping"
    );

    // Flow 4: Seek game
    let seek_req = ep.build_seek_game("sss", false, &vtok, &auth.access_token);
    assert!(seek_req.url.starts_with(
        "https://matchmaker.beta.krunker.io/seek-game?hostname=beta.krunker.io&region=sss&autoChangeGame=false&validationToken="
    ));
    assert!(seek_req
        .url
        .contains("dataQuery=%7B%22v%22%3A%220QqL4WfzFekBNWPZM9Pkjy5yhF6y0ZOP%22%7D"));
    assert!(seek_req.url.contains("&accessToken=jwt.abc.def"));

    let seek = SeekResponse::parse_json(
        r#"{"changeReason":null,"gameId":"SSS:fyz64","host":"lobby-internal-xvx5l-tkmws.staging.krunker.io","port":3000,"clientId":"857b058b-e4c1-472d-b4d8-29601910cd6b","data":{"t":"e"}}"#,
    )
    .expect("parse seek response");
    assert_eq!(seek.game_id, "SSS:fyz64");
    assert_eq!(
        seek.client_id.as_deref(),
        Some("857b058b-e4c1-472d-b4d8-29601910cd6b")
    );

    // Flow 5: Game list
    assert_eq!(
        ep.build_game_list().url,
        "https://matchmaker.beta.krunker.io/game-list?hostname=beta.krunker.io"
    );

    // Flow 6: GAPI endpoints
    let prof = ep.build_gapi_guest_profile(&auth.access_token);
    assert_eq!(prof.url, "https://gapi.beta.krunker.io/guest/profile");
    assert!(prof
        .headers
        .iter()
        .any(|(k, v)| k == "authorization" && v == "Bearer jwt.abc.def"));
    assert_eq!(ep.build_gapi_maps().url, "https://gapi.beta.krunker.io/maps");
    assert_eq!(
        ep.build_gapi_titles(&auth.access_token).url,
        "https://gapi.beta.krunker.io/titles"
    );
    assert_eq!(
        ep.build_gapi_skins().url,
        "https://gapi.beta.krunker.io/data/skins"
    );
    assert_eq!(
        ep.build_gapi_spins().url,
        "https://gapi.beta.krunker.io/data/spins"
    );

    // Flow 7: API streams
    assert_eq!(
        ep.build_api_streams_top(2).url,
        "https://api.beta.krunker.io/streams/top?cb=2"
    );

    // Flow 8: Exact Game WebSocket URL (matching WS_CAPTURE.json: gameId=SSS%3Afyz64)
    let ws_url = BackendEndpoints::build_game_ws_url(&seek, &auth.access_token, DEFAULT_LUAU_VERSION)
        .expect("build ws url");
    assert_eq!(
        ws_url,
        "wss://lobby-internal-xvx5l-tkmws.staging.krunker.io/ws?gameId=SSS%3Afyz64&clientKey=857b058b-e4c1-472d-b4d8-29601910cd6b&at=jwt.abc.def&luau=2"
    );
}

#[test]
fn matchmaker_and_auth_lookup_match_ida() {
    let req = MatchmakerRequest {
        region: Some("de-fra".to_string()),
        auto_change_game: true,
        ..MatchmakerRequest::default()
    };
    let url = req.build_seek_url();
    assert!(url.starts_with("https://matchmaker.krunker.io/seek-game?"));
    assert!(url.contains("version=4.0.6"));

    let auth = AuthLookupRequest {
        api_base: "https://api.krunker.io/".to_string(),
        username: "vida".to_string(),
    };
    let (auth_url, headers, body) = auth.build_http_request();
    assert_eq!(auth_url, "https://api.krunker.io/auth/lookup");
    assert_eq!(headers, vec![("Content-Type", "application/json")]);
    assert_eq!(body, r#"{"username":"vida"}"#);
}

#[test]
fn detects_banned_datacenter_egress_and_supports_egress_override() {
    use kr_connect::{NoTlsConnector, TransportError};

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind egress loopback");
    let addr = listener.local_addr().unwrap();

    let srv = thread::spawn(move || {
        let (tcp, _) = listener.accept().expect("accept");
        let (mut ws, req_line) = WsStream::accept_server(tcp).expect("accept ws");
        assert!(req_line.contains("/ws?gameId=SSS:fyz64"));
        let mut ban_bytes = Vec::new();
        encode_js_value(
            &JsValue::Array(vec![
                JsValue::Str("err".into()),
                JsValue::Str("Connection Banned 0x3".into()),
                JsValue::Str("000009".into()),
            ]),
            &mut ban_bytes,
        );
        ws.write_frame(&WsFrame::binary(ban_bytes)).expect("send ban");
    });

    // Connect via explicit egress override (127.0.0.1:port) while targeting remote logical host
    let mut ws = WsStream::connect_via_egress(
        "ws://lobby-internal-xvx5l-tkmws.staging.krunker.io/ws?gameId=SSS:fyz64",
        Some(("127.0.0.1", addr.port())),
        "KrunkerNative/10.0.11",
        &NoTlsConnector,
        Some(Duration::from_secs(3)),
    )
    .expect("connect via egress override");

    let frame = ws.read_frame().expect("read ban frame");
    let decoded = decode_js_value(&frame.payload);
    assert_eq!(
        decoded,
        JsValue::Array(vec![
            JsValue::Str("err".into()),
            JsValue::Str("Connection Banned 0x3".into()),
            JsValue::Str("000009".into()),
        ])
    );

    // Also test GameSession::recv_event against the EXACT 38-byte live wire frame from WS_CAPTURE.json:
    // fixarray(3) ["error", "Connection Banned 0x3", "000009"] + 2 trailing bytes (00 00)
    const LIVE_BAN_FRAME: [u8; 38] = [
        0x93, 0xa5, 0x65, 0x72, 0x72, 0x6f, 0x72, 0xb5, 0x43, 0x6f, 0x6e, 0x6e, 0x65, 0x63, 0x74,
        0x69, 0x6f, 0x6e, 0x20, 0x42, 0x61, 0x6e, 0x6e, 0x65, 0x64, 0x20, 0x30, 0x78, 0x33, 0xa6,
        0x30, 0x30, 0x30, 0x30, 0x30, 0x39, 0x00, 0x00,
    ];
    assert_eq!(
        decode_js_value(&LIVE_BAN_FRAME),
        JsValue::Array(vec![
            JsValue::Str("error".into()),
            JsValue::Str("Connection Banned 0x3".into()),
            JsValue::Str("000009".into()),
        ])
    );

    let listener2 = TcpListener::bind("127.0.0.1:0").expect("bind ban loopback");
    let addr2 = listener2.local_addr().unwrap();
    let srv2 = thread::spawn(move || {
        let (tcp, _) = listener2.accept().expect("accept");
        let (mut ws, _) = WsStream::accept_server(tcp).expect("accept ws");
        ws.write_frame(&WsFrame::binary(LIVE_BAN_FRAME.to_vec()))
            .expect("send live ban frame");
    });
    let seek = SeekResponse::parse_json(&format!(
        r#"{{"host":"127.0.0.1","port":{},"gameId":"SSS:fyz64","region":"sss"}}"#,
        addr2.port()
    ))
    .unwrap();
    let mut sess = GameSession::connect_plain(&seek, Some(Duration::from_secs(3))).unwrap();
    let err = sess.recv_event().unwrap_err();
    assert!(matches!(err, TransportError::BannedDatacenterEgress { .. }));
    assert_eq!(sess.state(), SessionState::Disconnected);

    srv.join().unwrap();
    srv2.join().unwrap();
}
