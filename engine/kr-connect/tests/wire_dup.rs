use kr_connect::cache::hex_lower;
use kr_connect::{
    decode_s2c_frame, encode_c2s_enter, encode_c2s_input, encode_c2s_load, encode_c2s_pong,
    encode_c2s_sync_pong, encode_c2s_welcome, encode_wire_frame, EnterPayload, InputFrame15,
    JsValue, PlayerStride13, S2cPacket, WireError,
};

#[test]
fn c2s_encoders_match_shipped_hex_byte_for_byte() {
    // 1. ["load"] -> 91 a4 6c 6f 61 64 00 00 (ahNum 0x00 -> nibble trailer 00 00)
    let load_bytes = encode_c2s_load(0x00);
    assert_eq!(hex_lower(&load_bytes), "91a46c6f61640000");

    // 2. ["po"] -> 91 a2 70 6f 00 02 (ahNum 0x02 -> nibble trailer 00 02)
    let po_bytes = encode_c2s_pong(0x02);
    assert_eq!(hex_lower(&po_bytes), "91a2706f0002");

    // 3. ["v"] sync pong -> 91 a1 76 00 03 (KRUNKER_C2S_PONG, krunker_build.h:350)
    let v_bytes = encode_c2s_sync_pong(0x03);
    assert_eq!(hex_lower(&v_bytes), "91a1760003");

    // 3b. Nibble trailer check: ahNum 0x53 -> 05 03 (krunker_proto_test.c:116), 0xff -> 0f 0f
    let nib_53 = encode_c2s_pong(0x53);
    assert_eq!(&nib_53[nib_53.len() - 2..], &[0x05, 0x03]);
    let nib_ff = encode_c2s_pong(0xff);
    assert_eq!(&nib_ff[nib_ff.len() - 2..], &[0x0f, 0x0f]);

    // 3c. ["sb", "welc", null] / ["sb", "welc", "Sidney"] (krunker_link_test.c:2704-2716)
    let welc_guest = encode_c2s_welcome(None, 0x01);
    assert_eq!(hex_lower(&welc_guest), "93a27362a477656c63c00001");
    let welc_user = encode_c2s_welcome(Some("Sidney"), 0x01);
    assert_eq!(hex_lower(&welc_user), "93a27362a477656c63a65369646e65790001");

    // 4. ["en", enter[35], 16, 18, false*6, null, false*2]
    let enter = EnterPayload::hunter_guest();
    let arr35 = enter.to_js_array();
    assert_eq!(arr35.len(), 35);
    assert_eq!(arr35[0], JsValue::Int(1)); // Hunter
    assert_eq!(arr35[1], JsValue::Int(2482)); // sprayIndex
    assert_eq!(arr35[5], JsValue::Int(2)); // secondaryInd
    assert_eq!(arr35[29], JsValue::Array(vec![JsValue::Null, JsValue::Int(-1)])); // charms
    let en_bytes = encode_c2s_enter(&enter, 0x0004);
    assert_eq!(en_bytes[0], 0x9d); // fixarray(13): "en" + enter[35] + 11 flags
    assert_eq!(&en_bytes[1..4], &[0xa2, b'e', b'n']);
    assert_eq!(&en_bytes[en_bytes.len() - 2..], &[0x00, 0x04]);

    // 5. ["q", resync, firstIsn, dts, dtLen, angles, changes]
    let frame = InputFrame15::idle(1);
    assert_eq!(frame.to_js_fields().len(), 15);
    let q_bytes = encode_c2s_input(0, &frame, 0x0005);
    assert_eq!(q_bytes[0], 0x97); // fixarray(7)
    assert_eq!(&q_bytes[1..3], &[0xa1, b'q']);
    assert_eq!(&q_bytes[q_bytes.len() - 2..], &[0x00, 0x05]);

    eprintln!("C2S HEX load={}", hex_lower(&load_bytes));
    eprintln!("C2S HEX po={}", hex_lower(&po_bytes));
    eprintln!("C2S HEX v={}", hex_lower(&v_bytes));
    eprintln!("C2S HEX en ({}B)={}", en_bytes.len(), hex_lower(&en_bytes));
    eprintln!("C2S HEX q ({}B)={}", q_bytes.len(), hex_lower(&q_bytes));
}

#[test]
fn s2c_decoder_handles_live_frames_and_never_coerces_nil_to_zero() {
    // Exact captured 38-byte live error frame from WS_CAPTURE.json
    let live_err: [u8; 38] = [
        0x93, 0xa5, 0x65, 0x72, 0x72, 0x6f, 0x72, 0xb5, 0x43, 0x6f, 0x6e, 0x6e, 0x65, 0x63, 0x74,
        0x69, 0x6f, 0x6e, 0x20, 0x42, 0x61, 0x6e, 0x6e, 0x65, 0x64, 0x20, 0x30, 0x78, 0x33, 0xa6,
        0x30, 0x30, 0x30, 0x30, 0x30, 0x39, 0x00, 0x00,
    ];
    let (pkt, tr) = decode_s2c_frame(&live_err).expect("decode live error");
    assert_eq!(tr, vec![0x00, 0x00]);
    assert_eq!(
        pkt,
        S2cPacket::Error {
            message: "Connection Banned 0x3".into(),
            code: Some("000009".into()),
        }
    );

    // ["pi"]
    let pi_raw = encode_wire_frame("pi", vec![], 0);
    assert_eq!(decode_s2c_frame(&pi_raw).unwrap().0, S2cPacket::Ping);

    // ["t", "01:47", 0, 107000]
    let t_raw = encode_wire_frame(
        "t",
        vec![
            JsValue::Str("01:47".into()),
            JsValue::Int(0),
            JsValue::Int(107_000),
        ],
        0,
    );
    assert_eq!(
        decode_s2c_frame(&t_raw).unwrap().0,
        S2cPacket::Timer {
            formatted: "01:47".into(),
            mode: 0,
            ms: 107_000,
        }
    );

    // ["init", ...] 22 slots (valid non-nil numeric slots) vs nil in numeric slot -> rejected!
    let mut init_ok = vec![JsValue::Int(0); 22];
    init_ok[4] = JsValue::Null; // non-numeric slot may be nil
    let init_ok_raw = encode_wire_frame("init", init_ok.clone(), 0);
    let (decoded_init, _) = decode_s2c_frame(&init_ok_raw).expect("valid init");
    assert_eq!(decoded_init, S2cPacket::Init(init_ok));

    let mut init_nil_num = vec![JsValue::Int(0); 22];
    init_nil_num[2] = JsValue::Null; // nil in numeric slot must NOT silently become 0
    let init_bad_raw = encode_wire_frame("init", init_nil_num, 0);
    assert_eq!(
        decode_s2c_frame(&init_bad_raw).unwrap_err(),
        WireError::NilInNumericSlot {
            packet: "init",
            slot: 2
        }
    );

    // ["0", []] empty player list
    let add0_raw = encode_wire_frame("0", vec![JsValue::Array(vec![])], 0);
    assert_eq!(
        decode_s2c_frame(&add0_raw).unwrap().0,
        S2cPacket::AddPlayers(vec![])
    );

    // ["l", <26 fields>] preserving nil in slot 23 (grapple)
    let mut sync26 = vec![JsValue::Int(0); 26];
    sync26[23] = JsValue::Null;
    let l_raw = encode_wire_frame("l", sync26.clone(), 0);
    let (S2cPacket::SyncPlayer(got_l), _) = decode_s2c_frame(&l_raw).unwrap() else {
        panic!("expected SyncPlayer");
    };
    assert_eq!(got_l.len(), 26);
    assert_eq!(got_l[23], JsValue::Null); // nil preserved, NEVER 0

    // ["k", <13-stride>, 20, 107000]
    let stride13 = vec![
        JsValue::Int(7),          // [0] sid
        JsValue::F64(10.5),       // [1] x
        JsValue::F64(0.0),        // [2] y
        JsValue::F64(-22.25),     // [3] z
        JsValue::F64(90.0),       // [4] yaw deg
        JsValue::F64(-5.0),       // [5] pitch deg
        JsValue::F64(1.2),        // [6] stepVal
        JsValue::Bool(true),      // [7] onGround
        JsValue::F64(0.0),        // [8] crouchVal
        JsValue::Int(0),          // [9] weapon
        JsValue::F64(1.0),        // [10] aimVal
        JsValue::Null,            // [11] grapple (null when not hooked)
        JsValue::Int(24),         // [12] ping
    ];
    let k_raw = encode_wire_frame(
        "k",
        vec![
            JsValue::Array(stride13),
            JsValue::Int(20),
            JsValue::Int(107_000),
        ],
        0,
    );
    assert_eq!(
        decode_s2c_frame(&k_raw).unwrap().0,
        S2cPacket::UpdatePlayers {
            players: vec![PlayerStride13 {
                sid: 7,
                x: 10.5,
                y: 0.0,
                z: -22.25,
                yaw_deg: 90.0,
                pitch_deg: -5.0,
                step_val: 1.2,
                on_ground: true,
                crouch_val: 0.0,
                weapon: 0,
                aim_val: 1.0,
                grapple: None,
                ping: 24,
            }],
            send_rate_a: Some(20),
            server_time: Some(107_000),
        }
    );

    // Corrected ["ready", 1] exact 10-byte frame (92 a5 72 65 61 64 79 01 00 00)
    let ready_1: [u8; 10] = [0x92, 0xa5, 0x72, 0x65, 0x61, 0x64, 0x79, 0x01, 0x00, 0x00];
    assert_eq!(decode_s2c_frame(&ready_1).unwrap().0, S2cPacket::Ready(true));
    // Falsy ["ready"] (91 a5 72 65 61 64 79 00 00) and ["ready", 0] -> Ready(false)
    let ready_empty: [u8; 9] = [0x91, 0xa5, 0x72, 0x65, 0x61, 0x64, 0x79, 0x00, 0x00];
    assert_eq!(decode_s2c_frame(&ready_empty).unwrap().0, S2cPacket::Ready(false));
    let ready_0 = encode_wire_frame("ready", vec![JsValue::Int(0)], 0);
    assert_eq!(decode_s2c_frame(&ready_0).unwrap().0, S2cPacket::Ready(false));

    // S2C ["sb", "Welcome back <b>Sidney</b>", 3000, true] (krunker_link_test.c:2720)
    let sb_raw = encode_wire_frame(
        "sb",
        vec![
            JsValue::Str("Welcome back <b>Sidney</b>".into()),
            JsValue::Int(3000),
            JsValue::Bool(true),
        ],
        0,
    );
    assert_eq!(
        decode_s2c_frame(&sb_raw).unwrap().0,
        S2cPacket::SpeechBubble {
            html: "Welcome back <b>Sidney</b>".into(),
            ms: Some(3000),
            sigh: true,
        }
    );

    // Remaining krunker_link_test.c wire shapes: end, start, frs, ch, h, 5, fe, sp, noc
    for (tag, args) in [
        (
            "end",
            vec![
                JsValue::Int(0),
                JsValue::Int(1),
                JsValue::Map(vec![]),
                JsValue::Int(0),
            ],
        ),
        (
            "start",
            vec![JsValue::Array(vec![
                JsValue::Str("04:00".into()),
                JsValue::Int(0),
                JsValue::Bool(false),
            ])],
        ),
        ("frs", vec![JsValue::Array(vec![])]),
        ("ch", vec![JsValue::Str("hi".into())]),
        ("h", vec![JsValue::Int(100)]),
        ("5", vec![JsValue::Int(50), JsValue::Null, JsValue::Bool(false), JsValue::Int(1)]),
        ("fe", vec![JsValue::Str("full".into())]),
        ("sp", vec![JsValue::Str("1_0".into()), JsValue::Int(2482)]),
        ("noc", vec![JsValue::Bool(true)]),
    ] {
        let raw = encode_wire_frame(tag, args, 0);
        assert!(decode_s2c_frame(&raw).is_ok(), "failed to decode '{tag}'");
    }
}
