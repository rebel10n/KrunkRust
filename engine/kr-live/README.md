# `kr-live` - Canonical Krunker Wire Codec and Live Match Client

`crates/kr-live` is the workspace's canonical Krunker wire protocol codec (`kr_live::protocol`) and live match/session/matchmaker client.

## Wire specification (`kr_live::protocol`)

### MessagePack codec (1:1 with IDA `kr-protocol`)
All binary WebSocket frames (`opcode = 0x02`) carry a MessagePack array `[packet_id, ...args]`.
`MpReader` reproduces the shipped native binary's exact cursor and tag rules:
- `0xb781b0` (`take_bytes`): bounds check; sets `err = true` and advances `pos = len` on underflow.
- `0xb78210` (`read_be16`) / `0xb78270` (`read_be32`): big-endian integer reads with underflow -> `0` + `err = true`.
- `0xb77720` (`read_tag`): fixint (`0x00..=0x7f`), fixmap (`0x80..=0x8f`), fixarray (`0x90..=0x9f`), fixstr (`0xa0..=0xbf`), nil/bool/bin/ext/f32/f64/uint/int/str/array/map (`0xc0..=0xdf`), negative fixint (`0xe0..=0xff`).
- `0xb77c00` (`read_value`): recursive materialization with `min(remaining, count)` preallocation guards.
- `0xb76c10` (`js_number_to_string`): JS `String(n)` formatting for `0`/`-0`, `Infinity`/`-Infinity`, safe integers (`|n| <= 2^53 - 1`), fixed decimals (`1e-6 <= |n| < 1e21`), and scientific notation (`e+`/`e-`).

### S2C 2-byte trailer (`sub_B7FF40`) and `ahNum` 2-byte C2S trailer
Every binary WebSocket frame carries a 2-byte trailer after the MessagePack root array:
- **C2S (`encode_c2s_frame`)**:
  ```text
  if wire_name != "cptR":
      ah_num = (ah_num + 0xe1) & 0xff   // KRUNKER_AHKEY = 0x43e1, KRUNKER_AHNUM_STEP = 0xe1
  trailer = [(ah_num >> 4) & 0x0f, ah_num & 0x0f]
  ```
- **S2C (`encode_s2c_frame` / `decode_s2c_frame`)**: `sub_B7FF40` strips the last 2 bytes of every S2C binary frame (`buf[0..len-2]`) before MessagePack decoding. `encode_s2c_frame` appends `S2C_DEFAULT_TRAILER = [0x00, 0x00]`.

### Symbolic and numeric S2C packet decoding (`sub_B807D0` `0x00..=0x9A`)
`decode_s2c_frame` decodes both symbolic string wire IDs (`["ch", ...]`) and numeric discriminants from `sub_B807D0` (`0x00..=0x9A`, where `kr_services_ingame_sub_863ca0` switches on `disc - 0x08` across `0x08..=0x84`), mapping them to the same `S2cPacketId` variants (e.g. `0x00` -> `IoInit`, `0x07` -> `AddPlayers`, `0x09` -> `UpdatePlayers`, `0x0D` -> `InitGame`, `0x1A` -> `Error`, `0x1E` -> `SyncPlayer`, `0x2A` -> `AddChat`, `0x2E` -> `ChangeHealth`, `0x39` -> `DoDamage`, `0x3A` -> `GetScore`, `0x44` -> `RemovePlayer`, `0x45` -> `KillPlayer`, `0x54` -> `SocketPing`, `0x78` -> `EndGame`, `0x7C` -> `ScriptLog`, `0x93` -> `CheatCheck`).

### Core packet table

| Direction | Wire ID | Variant | Payload / Stride |
| --- | --- | --- | --- |
| C2S | `en` | `C2sPacketId::EnterGame` | `[class_index, team_or_nil, spectate, password_or_nil]` |
| C2S | `q` | `C2sPacketId::Input` | `[[seq, delta_ms, xDire, yDire, moveDir, shoot, scope, jump, crouch, reload, weaponSwap]]` |
| C2S | `v` | `C2sPacketId::Pong` | `[inputSN]` (reply to S2C `"l"` `SyncPlayer`) |
| C2S | `po` | `C2sPacketId::Ping` | `[]` (reply to S2C `"pi"` `SocketPing`) |
| C2S | `ct` | `C2sPacketId::ChatMessage` | `[message_str]` (also `/command`) |
| C2S | `cptR` | `C2sPacketId::CaptchaReply` | `[turnstile_token]` (exempt from `ahNum` step) |
| S2C | `io-init` | `S2cPacketId::IoInit` | `[socket_id]` |
| S2C | `load` / `init` | `S2cPacketId::InitLoad` / `InitGame` | Match/map/mode bootstrap |
| S2C | `0` | `S2cPacketId::AddPlayers` | Flat array, `ADD_PLAYERS_STRIDE = 53` slots/player (`id=0, sid=1, x/y/z=2..4, name=5, class=6, hp=7, maxHp=8, team=9, level=10, clan=11, xDire=18, isBot=44`) |
| S2C | `k` | `S2cPacketId::UpdatePlayers` | Flat array, `UPDATE_PLAYERS_STRIDE = 13` slots/player (`sid=0, x/y/z=1..3, xDire=4, yDire=5, step=6, onGround=7, crouch=8, weapon=9, aim=10, grapple=11, ping=12`), `sendRate`, `serverTime` |
| S2C | `l` | `S2cPacketId::SyncPlayer` | Authoritative self state, `SYNC_PLAYER_MIN_FIELDS = 26` (`inputSN=0, ping=1, x/y/z=2..4, velY=5, velX=6, velZ=7, xDire=8, onGround=9, aim=15, crouch=16, weapon=17, _protected=25`); client replies `v` |
| S2C | `2` | `S2cPacketId::RemovePlayer` | `[sid]` |
| S2C | `3` | `S2cPacketId::KillPlayer` | `[victim_sid, deaths, killer_sid, stats, info_or_wId, hide_feed]` |
| S2C | `4` | `S2cPacketId::DoDamage` | `[target_sid, damage, crit, kill, is_ai, silent]` |
| S2C | `5` | `S2cPacketId::GetScore` | `[delta, relay, absolute, class_index]` |
| S2C | `h` | `S2cPacketId::ChangeHealth` | `[health, sid_or_nil, srcX, srcZ, no_hit_marker, reset_max]` |
| S2C | `pi` | `S2cPacketId::SocketPing` | `[]`; client replies `po` |
| S2C | `ch` / `clog` / `ksL` | `AddChat` / `ConsoleLog` / `ScriptLog` | `[sender, message]` or `[text]` |

### Heartbeat and watchdog timers (from IDA + `shared.h`)
- `HEARTBEAT_INTERVAL_MS = 5_000` ms (`NET_PING_INTERVAL = 5.0f`, `io_po setTimeout 5e3`; IDA `0x801070:3541`, `0x7bfb60:1046`, `0x2cbac0:415`): server sends `["pi"]` immediately on connect, client replies `["po"]` immediately, next `["pi"]` scheduled 5,000 ms after pong.
- `HEARTBEAT_RETRY_MS = 10_000` ms: stale heartbeat retry deadline.
- `HEARTBEAT_WATCHDOG_MS = 5_000` ms: client sync-failure / stall threshold (`0x7bfb60:1046`, `krunker_link.c:3140`).
- `FLOW_TIMEOUT_MS = 15_000` ms: flow/lobby connection timeout (`0x810470:619`).
- `INPUT_TICK_MS = 16` ms (~60 Hz): input pump budget (`0x7bfb60:1026`).

## TLS transport (`kr_live::ws`)
- `TlsConnector` mirrors `kr-connect::transport::TlsConnector` (`wrap_tls(&self, host, stream) -> Result<Box<dyn ByteStream>, WsError>`).
- `RustlsConnector` is the default real TLS 1.2 / TLS 1.3 backend using `rustls` (`ring` + `webpki-roots`), enabled automatically for both `https://` (`SessionClient`, `MatchmakerClient`) and `wss://` (`WsClient`, `MatchClient`).
- `NoTlsConnector` is available when plaintext-only transport is explicitly desired.
