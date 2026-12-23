# KrunkRust

KrunkRust holds the 1:1 verified Rust engine port and all patch, verification,
and cross-platform release tooling for the Krunker native client.

## Repository layout

- `engine/`: Cargo workspace crates (`kr-ac` through `kr-uijs`), `FIDELITY.md`,
  `UNVERIFIED.md`, and `manifest.lock.tsv`.
- `tools/`: Pure Rust CLI tools (std-only) for fidelity gating, release builds,
  release packaging, asset manifest verification, and IDA/decomp lifting.
- `meta/`: Verification reports (`verify-1to1.tsv`, `VERIFY-1TO1.md`),
  `ida-playable/MANIFEST.tsv`, ground-truth C files for `PORTED_1TO1` functions,
  `TYPES.md`, `TRANSLATION.md`, `IDA-LINEBYLINE.md`, and `DEPENDENCIES.md`.
- `docs/`: Vendored repository rules under `docs/rules/`.
- `ci/`: Release process documentation (`ci/README.md`).
- `.github/workflows/`: Per-platform build workflows and the fidelity gate.

## Fidelity gate

Only functions confirmed as `PORTED_1TO1` by the verification harness count as
verified engine code. Build, patch, and verification tooling under `tools/` and
`ci/` ships in every release.

Run the fidelity gate locally:

```bash
rustc -O tools/check_fidelity.rs -o /tmp/check_fidelity
/tmp/check_fidelity
```

The gate exits `1` if any function locked as `PORTED_1TO1` regresses or if any
crate listed in `engine/UNVERIFIED.md` grows.

## Runtime assets

Copyrighted game assets (`*.png`, `*.mp3`, models, maps, data packs) are not
stored in this repository. Point `KRUNKER_NATIVE_ASSETS_DIR` and
`KRUNKER_BETA_PACK_DIR` to the local asset roots and verify them with
`tools/fetch_assets.rs`:

```bash
rustc -O tools/fetch_assets.rs -o /tmp/fetch_assets
/tmp/fetch_assets
```

## Cross-platform builds

Supported targets (configured in `.holywisp-ci.json` and `.github/workflows/`):

- `linux-x64` (`x86_64-unknown-linux-gnu`)
- `linux-arm64` (`aarch64-unknown-linux-gnu`)
- `windows-x64` (`x86_64-pc-windows-msvc`)
- `macos-x64` (`x86_64-apple-darwin`)
- `macos-arm64` (`aarch64-apple-darwin`)

See [ci/README.md](ci/README.md) for the exact release workflow and
[AGENTS.md](AGENTS.md) for contributor and agent rules.
