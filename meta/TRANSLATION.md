# Krunker beta bulk C-to-Rust translation report

RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE.

## Summary

- Last run mode: `ida-playable`
- RetDec `.c` files scanned: 1287
- Hex-Rays IDA bulk `.c` files available (`status=ok`): 1528
- Hex-Rays IDA playable `.c` files available (`status=ok`): 2822
- Translated RetDec Rust bodies (`evidence=retdec-*`): 725
- Translated Hex-Rays IDA bulk Rust bodies (`evidence=ida-hexrays`): 343
- Translated Hex-Rays IDA playable Rust bodies (`evidence=ida-playable`): 1309
- Total translated Rust bodies: 2377
- Hand-decompiled Hex-Rays bodies (wired to ELF-pinned layouts): 5
- Remaining `todo!()` stubs: 446 (138 annotated with `crate-attribution.tsv` module paths)
- Compile-rejected translations reverted to stubs: 0 (total rejected rows: 0)
- Split `#[inline(never)]` chunk helpers emitted for long functions: 7233
- Type database: 192 types, 312 pinned struct fields, 5 serde enum variants (`PrefabGen` in `kr-assets::prefab`); unrecovered switch arms remain numeric with address comments.
- Scoped `--only` crates in last run: `kr-data`, `kr-script`, `kr-uijs`.
- Skipped crates in last run: `kr-app`, `kr-hud`, `kr-render`, `kr-screens`, `kr-sim`, `kr-ui`.

## Translation rules

- Nested `goto` / `lab_0x...` / `LABEL_<n>` labels, `do { ... } while`, `for (...)`, and peeled-loop `break`: lowered to a flat basic-block CFG (`'cfg: loop { match _pc { ... } }`), provably equivalent to arbitrary C label jumps at any brace depth.
- Long functions (> 60 basic blocks or > 1,200 C lines): split into `#[inline(never)]` chunk helpers (`40` blocks per helper) sharing a local `Locals<Addr>` struct passed by `&mut`, keeping original address and source line comments on every helper.
- Hex-Rays C dialect lowering: Allman-to-K&R brace normalization, braceless single-statement `if`/`else`/`while`/`for` wrapping, Hex-Rays types (`__int64`, `_QWORD`, `_DWORD`, `_WORD`, `_BYTE`, `_OWORD`, `__m128*`, `size_t`, `ssize_t`, calling-convention qualifiers), macros (`LODWORD`/`HIDWORD`/`LOWORD`/`HIWORD`/`LOBYTE`/`HIBYTE`/`BYTE1..7`/`WORD1..3`/`COERCE_*`/`PAIR*`/`__ROL*`/`__ROR*`/`__CFADD__`/`__OFADD__`/`qmemcpy`/`_mm_*`), and struct pointer dereferences.
- String-aware C comment stripping and brace counting: ignores `{`, `}`, and `//` inside C string/char literals.

## Per-crate breakdown

| Crate | RetDec `.c` | IDA Bulk `.c` | IDA Playable `.c` | RetDec Lifted | IDA Bulk Lifted | IDA Playable Lifted | Total Lifted | Hand-Decompiled | Remaining Stubs | Attributed Stubs | Compile-Rejected | Split Helpers |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `kr-ac` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `kr-airig` | 0 | 14 | 14 | 0 | 0 | 14 | 14 | 0 | 0 | 0 | 0 | 90 |
| `kr-app` | 40 | 256 | 298 | 0 | 2 | 293 | 295 | 0 | 0 | 0 | 0 | 1312 |
| `kr-assets` | 13 | 45 | 59 | 0 | 0 | 58 | 58 | 1 | 0 | 0 | 0 | 497 |
| `kr-audio` | 13 | 0 | 13 | 0 | 0 | 13 | 13 | 0 | 0 | 0 | 0 | 52 |
| `kr-clipboard` | 3 | 0 | 3 | 0 | 0 | 3 | 3 | 0 | 0 | 0 | 0 | 36 |
| `kr-data` | 65 | 17 | 81 | 1 | 0 | 81 | 82 | 0 | 0 | 0 | 0 | 293 |
| `kr-entity` | 23 | 14 | 37 | 0 | 0 | 37 | 37 | 0 | 0 | 0 | 0 | 122 |
| `kr-hud` | 0 | 34 | 34 | 0 | 0 | 0 | 0 | 0 | 35 | 19 | 0 | 0 |
| `kr-input` | 18 | 9 | 27 | 0 | 0 | 27 | 27 | 0 | 0 | 0 | 0 | 150 |
| `kr-launcher` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `kr-net` | 7 | 42 | 49 | 3 | 0 | 49 | 52 | 1 | 0 | 0 | 0 | 76 |
| `kr-platform` | 2 | 46 | 48 | 0 | 0 | 48 | 48 | 0 | 0 | 0 | 0 | 270 |
| `kr-protocol` | 9 | 2 | 11 | 0 | 0 | 10 | 10 | 1 | 0 | 0 | 0 | 46 |
| `kr-render` | 99 | 160 | 262 | 99 | 0 | 29 | 128 | 1 | 133 | 45 | 0 | 888 |
| `kr-screens` | 216 | 90 | 305 | 216 | 0 | 0 | 216 | 0 | 90 | 4 | 0 | 308 |
| `kr-script` | 42 | 20 | 62 | 0 | 0 | 62 | 62 | 0 | 0 | 0 | 0 | 241 |
| `kr-services` | 247 | 152 | 399 | 0 | 0 | 395 | 395 | 1 | 0 | 0 | 0 | 241 |
| `kr-sim` | 26 | 63 | 92 | 1 | 0 | 88 | 89 | 0 | 0 | 0 | 0 | 490 |
| `kr-ui` | 405 | 521 | 926 | 405 | 341 | 0 | 746 | 0 | 188 | 70 | 0 | 1832 |
| `kr-uijs` | 59 | 43 | 102 | 0 | 0 | 102 | 102 | 0 | 0 | 0 | 0 | 289 |
| **Total** | **1287** | **1528** | **2822** | **725** | **343** | **1309** | **2377** | **5** | **446** | **138** | **0** | **7233** |

## Rejected / skipped reasons

None (0 rejected, 0 skipped).
