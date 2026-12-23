# `kr-console` integration notes for `kr-app`

Do not edit `kr-app` from `kr-console`; wire these hook points in `kr-app` when ready:

1. **Boot mount (`IDA 0x2c20e0` `crates/kr-app/src/main.rs:9`, after `KrUiDocument::load_default()`)**:
   - Create `DevConsole::new()` and call `console.mount(&mut ui)` immediately at boot so the console DOM subtree (`#krDevConsole`) is attached to `#uiBase` using the shipped `.frvr-dev-tools-ui__commands-list`, `.frvr-dev-tools-ui__server-response`, `.frvr-dev-tools-ui__average-fps`, and `.debugInfo` classes.
   - Note: shipped `ui/body.html` has no built-in dev-console element ID; `#uiBase`, `#chatHolder`, `#chatList`, `#chatInput`, and `#debugStats` are the real shipped IDs.
2. **Keyboard input hook (`kr-input` / `kr-app` key handler)**:
   - Bind backquote (`~` / `` ` ``) or `F10` to `console.toggle(&mut ui)`.
   - While `console.open` is true, route printable characters into `console.input_buffer`, Up/Down into `console.history.prev()`/`next()`, and Enter into `console.submit(&line, &mut ui)`.
3. **Server action forwarding (`kr-connect::GameSession` / `IDA 0xabafe0` `kr-hud/src/chat.rs`)**:
   - Drain `console.pending_server_actions`:
     - Slash commands (`/ping`, `/vote`, `/report`, `/profile`, `/gift`, `/accept`, `/deny`, `/me`) -> `session.send_chat(...)`.
     - Dev-tools commands (`addbot`, `removebots`, `god`, `noclip`, etc.) -> dev-tools RPC packet.
4. **Script evaluation (`IDA 0xe2f7e0`, `0xe59f50`, `0xe7b9a0`, `0x1051290` `kr-script`)**:
   - Route `ks <expr>` output into the `kr-script` lexer/parser/Luau VM pipeline and log results back via `console.log(ConsoleLogLevel::Info, ...)`.
