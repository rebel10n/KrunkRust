# KrunkRust CI and release process

## Build systems

1. Primary CI: pure C11 `holywisp ci` at https://ci.eli.gift/ (slug `krunkrust`,
   configured in `.holywisp-ci.json`). Runs `lint`, `build`, `test`, and
   `cross:all` across all 5 targets.
2. GitHub Actions: `.github/workflows/` runs the fidelity gate and per-platform
   release builds on push to `main`, pull requests, `release-v*` tags, and
   manual workflow dispatch.

## Supported targets

| Target name | Rust target triple | Output binary |
| --- | --- | --- |
| `linux-x64` | `x86_64-unknown-linux-gnu` | `kr-app` |
| `linux-arm64` | `aarch64-unknown-linux-gnu` | `kr-app` |
| `windows-x64` | `x86_64-pc-windows-msvc` | `kr-app.exe` |
| `macos-x64` | `x86_64-apple-darwin` | `kr-app` |
| `macos-arm64` | `aarch64-apple-darwin` | `kr-app` |

## Workflows

- `.github/workflows/fidelity.yml`: compiles and runs `tools/check_fidelity.rs`.
  Fails if any `PORTED_1TO1` function regresses or any crate listed in
  `engine/UNVERIFIED.md` grows.
- `.github/workflows/build-linux.yml`: builds `linux-x64` and `linux-arm64`,
  packages each target with `tools/package_release.rs`, and uploads artifacts.
- `.github/workflows/build-windows.yml`: builds `windows-x64`, packages with
  `tools/package_release.rs`, and uploads artifacts.
- `.github/workflows/build-macos.yml`: builds `macos-x64` and `macos-arm64`,
  packages each target with `tools/package_release.rs`, and uploads artifacts.

## Producing a release locally

1. Run the fidelity gate:
   ```bash
   rustc -O tools/check_fidelity.rs -o /tmp/check_fidelity && /tmp/check_fidelity
   ```
2. Verify local runtime assets (required before running the client):
   ```bash
   rustc -O tools/fetch_assets.rs -o /tmp/fetch_assets && /tmp/fetch_assets
   ```
3. Build one or all targets:
   ```bash
   rustc -O tools/build_release.rs -o /tmp/build_release
   /tmp/build_release --target linux-x64
   /tmp/build_release --all
   ```
4. Assemble release directories and SHA-256 manifest:
   ```bash
   rustc -O tools/package_release.rs -o /tmp/package_release
   /tmp/package_release --target linux-x64
   ```

## Artifact layout

Packaged releases land under `release/`:

- `release/<target>/kr-app` (or `kr-app.exe` on `windows-x64`)
- `release/<target>/assets-manifest.txt`
- `release/<target>/FIDELITY.md`
- `release/<target>/LICENSE`
- `release/<target>/README.md`
- `release/manifest.json`: JSON index with byte size and SHA-256 digest of
  every packaged artifact.
