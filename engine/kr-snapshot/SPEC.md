# KRSNAP01 binary container specification

`KRSNAP01` packs a Krunker frontend build tree (HTML, JS, CSS/KST, WASM, textures, legacy assets, manifests) into a single verifiable binary snapshot so clients replace the multi-request boot-asset sequence (`kro_boot_assets`, up to 60 URLs) with one fetch and hydrate the local cache directly.

All multi-byte integers are little-endian. All strings are UTF-8 without NUL terminators. Payloads are stored uncompressed for zero-copy slicing and direct SHA-256 verification; HTTP transport handles gzip/brotli compression over the wire.

## 1. Fixed header (56 bytes, offset `0..56`)

| Offset | Size | Type | Field | Description |
| --- | --- | --- | --- | --- |
| `0` | 8 | `[u8; 8]` | `magic` | Exact ASCII bytes `KRSNAP01` (`4b 52 53 4e 41 50 30 31`) |
| `8` | 4 | `u32` | `version` | Format version (`1`) |
| `12` | 4 | `u32` | `flags` | Bitflags (`0` in v1; reserved for future extensions) |
| `16` | 4 | `u32` | `build_id_len` | Byte length of UTF-8 `build_id` (`<= 128`) |
| `20` | 4 | `u32` | `asset_count` | Number of entries in the entry table |
| `24` | 8 | `u64` | `table_offset` | Absolute byte offset of entry table (`56 + build_id_len`) |
| `32` | 8 | `u64` | `payload_offset` | Absolute byte offset of contiguous payload blob |
| `40` | 8 | `u64` | `payload_len` | Total byte length of payload blob (`file_len == payload_offset + payload_len`) |
| `48` | 8 | `u64` | `created_unix_s` | Unix build timestamp in seconds (`0` for deterministic builds) |

## 2. Build ID (`56 .. 56 + build_id_len`)

UTF-8 bytes of the build identifier (for example `3262787acff73bc4`).

## 3. Entry table (`asset_count` records starting at `table_offset`)

Entries are sorted lexicographically by `path` (byte order) to allow O(log N) binary search. Each record is variable-length:

| Field | Size | Type | Description |
| --- | --- | --- | --- |
| `path_len` | 2 | `u16` | Byte length of `path` |
| `content_type_len` | 2 | `u16` | Byte length of `content_type` |
| `offset` | 8 | `u64` | Byte offset relative to `payload_offset` |
| `length` | 8 | `u64` | Raw byte length of the asset payload |
| `sha256` | 32 | `[u8; 32]` | Raw 32-byte SHA-256 digest of `&payload[offset..offset+length]` |
| `path` | `path_len` | `[u8]` | Normalized relative POSIX path with no leading `/` |
| `content_type` | `content_type_len` | `[u8]` | MIME type string |

## 4. Payload blob (`payload_offset .. payload_offset + payload_len`)

Contiguous concatenation of unique raw asset payloads. Asset `i` occupies `[payload_offset + entry.offset .. payload_offset + entry.offset + entry.length]`. Entries with identical `(sha256, length)` (such as hardlinked build copies under `builds/<buildId>/` and top-level `pkg-gl/`) share the same `(offset, length)` slice in the payload blob.

## 5. Integrity and client cache contract

- Per-entry `sha256` covers the asset's raw payload slice.
- File-level SHA-256 covers the entire `.snap` file and serves as the HTTP `ETag`.
- Client cache hydration (`0x5ea650` / `kro_boot_assets`) persists `build_id`, `version`, and per-entry `(path, content_type, sha256, length, raw_bytes)`.
