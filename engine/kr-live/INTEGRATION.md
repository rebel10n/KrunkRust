# `kr-live` and `kr-console` Integration Specification

This document defines the exact integration hooks into `kr-app`, `kr-console`, `kr-net`, `kr-protocol`, and `kr-sim` without modifying crates owned by sibling agents.

## 1. Console-at-boot integration (`kr-app` -> `kr-console`)

### Boot entry and lifecycle hooks in `kr-app`

| Integration point | IDA address | Source file | Role |
| --- | --- | --- | --- |
| App entry / CLI + URL bootstrap | `0x2c20e0` (`sub_2c20e0`) | `crates/kr-app/src/main.rs:9` | Parses CLI URLs / deeplinks (`0x78e160`) and default base URL (`0x7b0a90`), initializes window/runtime. Mount `kr-console` state right after URL/config initialization so boot errors and asset fetches log to the console immediately. |
| Play session bootstrap | `0x5c6690` (`sub_5c6690`) | `crates/kr-app/src/play/mod.rs:301` | Primary play-state constructor and service wiring. Attach `kr-console` command dispatcher and bind `kr-live::MatchClient` `ConsoleLog` (`clog`) and `ScriptLog` (`ksL`) events to the console sink. |
| Play frame tick / input dispatch | `0x7f3ae0` (`sub_7f3ae0`) | `crates/kr-app/src/play/mod.rs:617` | Per-frame update loop. When `kr-console` is open, route keyboard/text events to `kr-console` before gameplay input (`kr_app::look_input`, `0x5ffb00`) and render the console overlay on top of HUD. |
| Play teardown / reconnect | `0x2cbac0` (`sub_2cbac0`), `0x7bfb60` (`sub_7bfb60`) | `crates/kr-app/src/play/mod.rs:2118,2199` | Session reset / match transition. Keep `kr-console` log ring buffer alive across match transitions; flush pending `kr-live` match state on reconnect. |
| Boot asset preloader | `0x5f5210`, `0x5f7170`, `0x796500` | `crates/kr-app/src/play/boot_assets.rs:43,51` | Emit boot-asset cache hit/miss diagnostics to `kr-console` when `kro_boot_assets` loads. |

### `kr-script` handlers and IDA addresses

In the shipped binary, `kr-script` implements the KrunkScript / Luau scripting pipeline (not a separate CVar table):

| Handler | IDA address | Source file | Responsibility |
| --- | --- | --- | --- |
| Script runtime reset | `0x61f0a0` (`sub_61f0a0`) | `crates/kr-app/src/play/script.rs:79` | Clears script queues, locks, and active script handles on match reset. |
| Script scene/asset bridge | `0x801070` (`sub_801070`) | `crates/kr-app/src/play/script.rs:602` | Resolves `scene`, `asset`, `color`, `aid` script bridge calls. |
| Script UI/audio actions | `0x85c5f0` (`sub_85c5f0`) | `crates/kr-app/src/play/script.rs:730` | Dispatches audio (`pause`, `unmute`, `volume`), `chase`, and UI reset (`windows[3].reset()`, `window.forceVideoAd()`). |
| Script 3D text/object helpers | `0x877680` (`sub_877680`), `0x87de50` (`sub_87de50`) | `crates/kr-app/src/play/script.rs:606,349` | Creates/updates scripted 3D text, lights, particles, and scene objects. |
| Script delivery loader | `0x1051290` (`sub_1051290`) | `crates/kr-script/src/delivery.rs:114` | Unpacks delivered `scripts` (`client`, `server`, `shared`, `luau`) payloads from match load. |
| KrunkScript lexer | `0xe2f7e0` (`sub_e2f7e0`) | `crates/kr-script/src/ks/lex.rs:240` | Tokenizes KrunkScript source. |
| KrunkScript parser | `0xe34460`, `0xe59f50` | `crates/kr-script/src/ks/parse.rs:146,603` | Parses KrunkScript AST. |
| KrunkScript -> Luau emitter | `0xe373d0` (`sub_e373d0`) | `crates/kr-script/src/ks/emit.rs:587` | Emits Luau bytecode/source from KrunkScript AST. |
| Static checker | `0xe70860` (`sub_e70860`) | `crates/kr-script/src/check.rs` | Validates control-flow/scope rules before VM execution. |
| Luau VM execution | `0xe7b9a0` (`sub_e7b9a0`) | `crates/kr-script/src/luau_vm.rs` | Executes compiled Luau chunks and emits `ksL` (`SCRIPT_LOG`) messages. |

### Slash-command set to expose in `kr-console`

Recovered verbatim from `/home/dev/src/krunker-beta/leak/pack/files/data/commands.json` (72 commands). Client-side commands execute locally or transmit over C2S `ct` (`CHAT_MESSAGE`) as `/<name> <args>`, and server responses arrive on S2C `clog` (`CONSOLE_LOG`), `ksL` (`SCRIPT_LOG`), or `ch` (`ADD_CHAT`):

- **General / player**: `connected`, `c`, `suspect`, `forfeit` (`silent`), `ff` (`silent`), `host` (`customOnly`)
- **Host / premium moderation**: `kill` / `k` (`hostOnly`, `premiumOnly`, `bypassDefaultSets`), `kick` / `kk` (`hostOnly`), `ban` / `bn` (`hostOnly`), `freezeothers` (`hostOnly`, `premiumOnly`, `customOnly`), `god` (`hostOnly`, `premiumOnly`), `smite` (`hostOnly`, `premiumOnly`), `noclip` / `n` (`hostOnly`, `premiumOnly`)
- **Dev / debug (`devOnly`)**: `help`, `game` / `g` (`customOnly`), `end`, `freeze`, `close`, `skip`, `next`, `clearban`, `gift`, `givekr`, `tp`, `freezep` / `fp`, `speed`, `debug`, `hide`, `imgsnd`, `wep`, `score`, `lives`, `nuke`, `airdrop`, `streak`, `perk`, `maxperk`, `unlimited`, `spraybypass`, `force`, `map` / `mp`, `mode` / `mo`, `test`, `medal`, `skin`, `regen`, `bots`, `botadmin`, `clearbots`, `maxtags`, `bighead` / `bh`, `bigheadall` / `bhall`, `powerups`, `zperks`, `upgrade`, `class`, `car`, `megapad`, `deploygun`, `revive`, `cb`, `ft`

Note: The individual server-side `execute` bodies for these 72 commands live on the Krunker game server (the client pack only ships `name`, permission flags, and `"$fns":["execute"]`). `kr-console` should autocomplete all 72 command names, display their permission flags (`devOnly`, `hostOnly`, `premiumOnly`, `customOnly`, `silent`), forward `/<cmd> ...` via `MatchClient::send_chat`, and expose local client commands (`connect <ws_url>`, `seek <region>`, `login <email>`, `accounts`, `status`, `disconnect`) wired directly to `kr-live`.

## 2. Hooks into `kr-net`, `kr-protocol`, `kr-sim`, and `kr-app`

- **`kr-protocol`**: `kr-live::protocol` implements the exact `MpReader` (`0xb77720`..`0xb78270`) and `js_number_to_string` (`0xb76c10`) rules plus `ahNum` 2-byte trailers (`0x43e1` / `0xe1`, exempt `cptR`). To unify later, re-export `kr_live::protocol::{encode_c2s_frame, decode_s2c_frame, AhNumState}` from `kr-protocol`.
- **`kr-net`**: Replace the clean-room `kr-net/src/client.rs` stub with `kr_live::matchmaker::MatchmakerClient` (`GET /seek-game`, `GET /ping-list`, `POST` username lookup) and `kr_live::session::SessionClient`. For production `https://` and `wss://` endpoints, wrap `kr_live::ws::WsClient` and `kr_live::session::http_request` with a TLS stream (e.g. `rustls` or `native-tls`) or route through a local TLS terminator.
- **`kr-sim`**: Feed `MatchEvent::PlayersAdded`, `MatchEvent::PlayersUpdated`, and `MatchEvent::SelfSynced` into `kr-sim` world state snapshots, and serialize each simulation tick into `kr_live::r#match::InputFrame` for `MatchClient::send_input`.
- **`kr-app`**: Wire `kr-live::AccountStore` to `$XDG_CONFIG_HOME/krunker-rs/accounts.json` (or platform config dir) during `sub_2c20e0` startup, and surface `MatchEvent::Kill`, `MatchEvent::Damage`, `MatchEvent::Score`, and `MatchEvent::Health` to `kr-hud`.
