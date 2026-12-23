# `kr-connect` integration notes for `kr-app`

Do not edit `kr-app` from `kr-connect`; wire these hook points in `kr-app` when ready:

1. **Startup URL resolution (`IDA 0x2c20e0` lines 614-713, `IDA 0x7b0a90` `crates/kr-app/src/native.rs`)**:
   - Feed the resolved `hostname` (from CLI arg, deeplink `0x78e160`, or default `https://beta.krunker.io/` -> `https://krunker.io/` -> `http://localhost/`) into `MatchmakerRequest::hostname`.
2. **Matchmaker `/seek-game` dispatch (`IDA 0x61d710` `crates/kr-net/src/match_service.rs:193`, `IDA 0x8407b0` `crates/kr-net/src/client_manager.rs:228`)**:
   - Build the request URL with `MatchmakerRequest::build_seek_url()` and parse the JSON response with `SeekResponse::parse_json()`.
3. **Auth username lookup (`IDA 0x6c87d0` `crates/kr-net/src/client_manager.rs:426`)**:
   - Build the `POST /auth/lookup` request with `AuthLookupRequest::build_http_request()`.
4. **Native WebSocket open and tick loop (`IDA 0xb228e0` `crates/kr-net/src/socket/native.rs:228`, `crates/kr-app/src/play/conn.rs`)**:
   - Supply a `TlsConnector` implementation for `wss://` (production/beta servers) or use `GameSession::connect_plain()` for `ws://127.0.0.1:5082`.
   - Call `GameSession::send_join()`, pump `GameSession::recv_event()` on the network thread, and forward decoded `MatchEvent` values (`Init`, `StateSync`, `Shot`, `Kill`, `Chat`, `Closed`) into `kr-app::play`.
5. **Wire decoding (`IDA 0xb77720`, `0xb77c00`, `0xb781b0`, `0xb78210`, `0xb78270`, `0xb76c10`)**:
   - `kr_connect::protocol` provides 1:1 ports of `kr-protocol::read` and `kr-protocol::js::number_to_string`.
