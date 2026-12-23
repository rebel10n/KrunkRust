# kr-server client integration guide

This document maps every client-side URL, transport, and entrypoint hook in `krunker-rs` / `krunker-linux` to the replacement values required to point the real client at the in-house `kr-server` instance.

## Client hook -> replacement table

| IDA Address | Source File | Role | Shipped Value (`.rodata` / ELF offset) | In-House Replacement (Local Dev / Edge) |
| --- | --- | --- | --- | --- |
| `0x7b0a90` | `crates/kr-app/src/native.rs` | Default frontend base URL resolver (falls back to `http://localhost/`) | `https://beta.krunker.io/` (`0x24bc6e3`, 24 B) / `https://krunker.io/` (`0x24bc094`, 19 B) | `https://beta.krunk.io/` (22 B, fits in-place) or `http://127.0.0.1:<port>/` |
| `0xb08ed0` | `crates/kr-net/src/config.rs:371` | URL percent-decoder and net config host table (`+` -> space, `%XX` -> byte) | `https://matchmaker.beta.krunker.io` (`0x24bc1e8`, 34 B) / `https://matchmaker.krunker.io` (`0x24bc224`, 29 B) | `https://krserver.int.eli.gift` (29 B, fits in-place) or `http://127.0.0.1:<port>` |
| `0xb228e0` | `crates/kr-net/src/socket/native.rs:228` | Native RFC 6455 WebSocket connector (`TCP_NODELAY=1`, abnormal close `1006`, no custom subprotocol) | Connects to `SeekResponse.host:port` over `wss://` (or `ws://` for loopback) at `/ws?gameId=<id>&clientKey=<clientId>&at=<jwt>&luau=2` | Unchanged when `/seek-game` returns `krserver.int.eli.gift` (443) or `127.0.0.1` (`<port>`) |
| `0x61d710` / `0xf31f8e` | `crates/kr-net/src/match_service.rs:193,228` | `SeekResponse` 6-field parser (`host`, `port`, `gameId`, `region`, `clientId`, `at`) and `/ws` URL builder | Parses JSON from `matchmaker.beta.krunker.io/seek-game` | Point matchmaker base to `kr-server` (`GET /generate-token`, `/ping-list`, `/seek-game`, `/game-list`) |
| `0x737680` / `0x75f530` / `0x75f7e0` | `crates/kr-app/src/url.rs:124,312,296` | Deep-link / query-string URL parser (`?game=SSS:fyz64`, `?mm=...`, `?gapi=...`, `?api=...`) | Reads `mm`, `gapi`, `api` overrides from launch URL | Pass `?game=SSS:fyz64&mm=https://krserver.int.eli.gift` (or `http://127.0.0.1:<port>`) |
| `0x8bab80` | `crates/kr-services/src/entrypoints.rs:89` | Service entrypoint dispatcher (`EntrypointRequest`, 40 B, `payload_tag == 0xFF` niche) | Dispatches campaign/service entrypoints after `io-init` | No binary patch needed; `kr-server` responds to `/v1/auth/login` and `/ws` directly |

## Patching `krunker-linux` with `kr-patch`

Because `https://krserver.int.eli.gift` (29 bytes) is `<=` `https://matchmaker.beta.krunker.io` (34 bytes) and `<=` `https://matchmaker.krunker.io` (29 bytes), it fits in-place without relocation:

```bash
kr-patch --mode server \
  --original https://matchmaker.beta.krunker.io \
  --replacement https://krserver.int.eli.gift \
  /path/to/krunker-linux
```

## Workspace `Cargo.toml` hook

`crates/kr-server` declares its own `[workspace]` so it builds standalone without touching `/home/dev/src/krunker-rs/Cargo.toml`. To include it in root workspace commands (`cargo test -p kr-server` from `/home/dev/src/krunker-rs`), add `"crates/kr-server"` to `members` in `/home/dev/src/krunker-rs/Cargo.toml` and remove `[workspace]` from `crates/kr-server/Cargo.toml`.
