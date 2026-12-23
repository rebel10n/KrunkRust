# `kr-connect` live backend contract for `kr-live` (Subagent H)

Verified byte-for-byte against `/home/dev/src/krunker-frontend/traffic/CONTRACT.json` (captured 2026-12-23) and the shipped binary (`krunker-linux`).

## 9-flow connection sequence

1. **Auth login (`BackendEndpoints::build_anonymous_login`, `AuthSession::parse_json`)**:
   - `POST https://staging.crucible.frvr.com/v1/auth/login` (prod: `https://crucible.frvr.com/v1/auth/login`)
   - Headers: `content-type: application/json`, `origin`, `referer`, `accept: */*`
   - Body: `{"platform":"anonymous"}`
   - Response (`201`): `{"accessToken": "<RS256 JWT>", "refreshToken": "<RS256 JWT>", "frvrId": "<uuid>"}`
2. **Matchmaker validation token (`BackendEndpoints::build_generate_token`, `ValidationToken::parse`)**:
   - `GET https://matchmaker.beta.krunker.io/generate-token`
   - Response (`200`, `text/plain`): `<unix_ts>:<16-char-nonce>:<44-char-base64-sig>`
3. **Ping list (`BackendEndpoints::build_ping_list`, `PingList::parse_json`, `build_region_ping`)**:
   - `GET https://matchmaker.beta.krunker.io/ping-list?hostname=beta.krunker.io`
   - Headers: `origin`, `referer`, `accept: */*`, `accept-language: en-US,en;q=0.6;`
   - Response (`200`): `{"sss": "lobby-internal-eterno-jump-pqkj7-qnb94.staging.krunker.io:3000"}`
   - Probe: `GET https://<region_host>/ping` -> `200 "ok"`
4. **Seek game (`BackendEndpoints::build_seek_game`, `SeekResponse::parse_json`)**:
   - `GET https://matchmaker.beta.krunker.io/seek-game?hostname=beta.krunker.io&region=sss&autoChangeGame=false&validationToken=<token>&dataQuery=%7B%22v%22%3A%220QqL4WfzFekBNWPZM9Pkjy5yhF6y0ZOP%22%7D&accessToken=<jwt>`
   - Response (`200`): `{"changeReason":null,"gameId":"SSS:fyz64","host":"lobby-internal-xvx5l-tkmws.staging.krunker.io","port":3000,"clientId":"857b058b-e4c1-472d-b4d8-29601910cd6b","data":{"t":"e"}}`
5. **Game list (`BackendEndpoints::build_game_list`)**:
   - `GET https://matchmaker.beta.krunker.io/game-list?hostname=beta.krunker.io`
6. **GAPI (`build_gapi_guest_profile`, `build_gapi_maps`, `build_gapi_titles`, `build_gapi_skins`, `build_gapi_spins`)**:
   - Host: `https://gapi.beta.krunker.io` (prod: `https://gapi.svc.krunker.io`)
   - `/guest/profile` and `/titles` carry `authorization: Bearer <accessToken>`
   - `/data/skins` and `/data/spins` return `text/plain` `jsonpack` pipe-delimited dictionary data
7. **Core API (`build_api_streams_top`)**:
   - `GET https://api.beta.krunker.io/streams/top?cb=2`
8. **Game WebSocket (`BackendEndpoints::build_game_ws_url` + `GameSession::connect_with_tls`)**:
   - Exact URL: `wss://<host>/ws?gameId=<gameId>&clientKey=<clientId>&at=<accessToken>&luau=2`
   - Binary RFC 6455 frames carrying MessagePack arrays decoded by `kr_connect::protocol::decode_js_value` (`IDA 0xb77720` + `0xb77c00`) and encoded by `encode_js_value`.
   - `GameSession::recv_event()` yields `MatchEvent::{Ping, Pong, Init, StateSync, Shot, Kill, Chat, Closed, Raw}`.
9. **TLS backend note**:
   - `kr-connect` uses zero external crates; `kr-live` supplies a `TlsConnector` impl (e.g. `rustls` or `native-tls`) to `GameSession::connect_with_tls(...)` for `wss://`.
