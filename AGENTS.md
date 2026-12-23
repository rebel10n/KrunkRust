# KrunkRust agent rules

These rules govern every contributor and agent working in `rebel10n/KrunkRust`.
Vendored copies of the upstream global rules live in `docs/rules/claude.md` and
`docs/rules/vibeos-quality-gates.md`.

## Writing, no slop

These rules apply to code, comments, docs, commit messages, pull request text,
and chat replies:

- No em dashes or en dashes as punctuation, anywhere. Use a comma, a period, a
  colon, or parentheses. Write ranges as "5 to 10" or "5-10".
- Plain ASCII punctuation only: straight quotes and apostrophes, no curly
  quotes, no ellipsis character. Arrows, symbols, and non-English names in data
  are allowed.
- Plain verbs: is, has, does. Never "serves as", "stands as", "functions as",
  "offers", or "boasts".
- Banned words and phrases: delve, pivotal, crucial, seamless, robust,
  testament, landscape, leverage, showcase, underscore, tapestry, vibrant,
  foster, garner, interplay, meticulous, additionally, ensuring, highlighting,
  empower, unlock, elevate, game-changer, cutting-edge, "not just X but Y",
  "not only".
- No trailing `-ing` analysis clauses ("..., highlighting its role in"), no
  vague attributions ("experts say"), no hedging ("it's important to note",
  "worth noting"), and no "In summary", "In conclusion", or "Overall" recap
  that restates what came before.
- No chat residue in files or commit messages: no "Let's", "Here's how", or
  "you're all set".
- Be specific: name the file, host, port, option, default, number, or command.
  If a sentence cannot be specific, cut it.
- Dates are absolute (YYYY-MM-DD, for example `2026-12-23`), never "yesterday"
  or "last week".
- Use sentence case headings in docs.
- A comment explains why the code exists (which failure it prevents or which
  case needs it), not what the next line does.

Run this grep before handing off written work and fix every hit outside code
and quoted material:

```bash
grep -rnPi '\x{2014}|\x{2013}|[\x{201C}\x{201D}\x{2018}\x{2019}\x{2026}]|\b(delve|pivotal|crucial|seamless|robust|testament|landscape|leverage|showcase|underscore|tapestry|vibrant|foster|garner|interplay|meticulous|boasts|additionally|ensuring|highlighting|empower|unlock|elevate)\b|serves as|stands as|not just|not only|in summary|in conclusion|important to note|worth noting|game.changer|cutting.edge' <files>
```

## Authorization and scope

Any security testing, protocol probing, traffic capture, or active interaction
against a remote service requires prior written authorization from the asset
owner. A valid authorization record must state:

- Named approver and contact email.
- Explicit authorized domains and IP ranges.
- Permitted techniques and explicitly excluded techniques.
- Testing window with timezone.
- Rules of engagement and emergency stop procedure.

Scope for this repository (confirmed in-house for KrunkNative, subsidized by
frvr):

- In scope: master's own infrastructure, master's own build of the Krunker
  client, master's own rehosted frontend (`KRUNKER_FRONTEND_DIR`), and the
  in-house backend, using local binaries, local test servers, and local asset
  packs.
- Out of scope: any third-party production service, including the live game
  domain `krunker.io`, without a fresh written authorization covering that
  target, window, and technique.

## Verification gate

Only engine functions verified as `PORTED_1TO1` by the verification harness
count as confirmed engine code. Build, patch, and verification tooling under
`tools/` and `ci/` always ships.

- Never claim 1:1 parity without a matching `PORTED_1TO1` row in
  `meta/verify-1to1.tsv` and `engine/FIDELITY.md`.
- Keep `// IDA 0xADDR` and `// C:` annotations intact on lifted functions so
  the harness can match every lifted body to its Hex-Rays C ground truth.
- Never hand-write gameplay or fabricate unverified simulation behavior.
- Run `tools/check_fidelity.rs` before every push. CI fails if any function
  locked as `PORTED_1TO1` in `engine/manifest.lock.tsv` regresses or if any
  crate listed in `engine/UNVERIFIED.md` grows.

## Language and tooling rules

- Executable code in this repository must be Rust or C. Do not add Python,
  shell scripts, JavaScript, or TypeScript. YAML is allowed for CI workflow
  configs.
- Never invoke `npm` (`npm install`, `npm run`, `npm test`, `npm ci`, `npx`).
- Never build fake apps, mock viewports, stub shells, or placeholder UI/assets.
  Always execute the real binary and fail loudly when required real assets are
  missing (`tools/fetch_assets.rs`).
- Copyrighted game assets (`*.png`, `*.mp3`, audio, models, maps, data packs)
  stay out of git and are referenced by path through `KRUNKER_NATIVE_ASSETS_DIR`
  and `KRUNKER_BETA_PACK_DIR`.

## Verify locally before deploying

- Prove every change works locally before pushing or shipping.
- Compile and run `tools/check_fidelity.rs` locally and confirm exit code `0`.
- Build and test touched crates locally before triggering CI or release builds.
- Do not push, deploy, or restart a live service first and check afterward.

## Git, disk, and swarm discipline

- Push and fetch as `e9x` only, over `git@github.com:<owner>/<repo>.git` or
  `https://github.com/<owner>/<repo>.git`. Never use the `github2` or
  `jail-github2` SSH aliases, and never `gh auth switch` to another account.
- Zero `Co-Authored-By` trailers in commit messages.
- Keep `/dev/loop2` above 15 GB free (`df -h /home/dev`) before large copies or
  builds. Never commit `target/` directories or binary build artifacts.
- Swarm board discipline: never post `@all` to a swarm board, and never name a
  parked (`waiting` or `stopped`) worker in an unrelated board post. Send
  direct status updates via `send_message` and kill idle seats once done.

## CI and release pipeline

Primary CI for `rebel10n/KrunkRust` (slug `krunkrust`) runs on pure C11
`holywisp ci` at https://ci.eli.gift/ (devbox `holywisp-ci.service`,
configured by `.holywisp-ci.json`).

Local dev loop:

1. Run `tools/check_fidelity.rs` and `hw_verify` locally.
2. Push to `origin main` as `e9x` (zero `Co-Authored-By` trailers) to trigger
   `https://ci.eli.gift/webhook/github`.
3. Track runs with `holywisp ci latest krunkrust`,
   `holywisp ci watch <runId>`, `holywisp ci logs <runId>`, or
   `hw_ci({ action: "latest" | "watch" | "logs" | "trigger", repo: "krunkrust" })`.
4. Cross-target builds cover all 5 targets (`linux-x64`, `windows-x64`,
   `linux-arm64`, `macos-x64`, `macos-arm64`) via `--steps cross:all`.
5. GitHub Actions workflows under `.github/workflows/` mirror the fidelity gate
   and per-platform release builds. See `ci/README.md` for artifact layout.
