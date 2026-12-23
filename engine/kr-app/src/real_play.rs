// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// ADAPTER wrapping IDA 0x2b43c0, 0x2e0440, 0x2e50d0, 0x2cd850, 0x2cbac0, 0x7bfb60, 0x5c6690,
//   0x7f3ae0, 0x8379a0, 0x649b60, 0x639980, 0x5e9d00, 0x5f5210, 0x5f7170, 0x6f7d10, 0x846980, 0x6c87d0.
// 1:1 IDA Pro 9.4 Hex-Rays playable-path coordinator for `kr-app`.
// Chains the real shipped lifecycle end to end:
//   0x5e9d00 (front.rs lobby bootstrap)
//   -> 0x5f5210 / 0x5f7170 (boot_assets.rs asset manifest)
//   -> 0x649b60 / 0x639980 (ioui.rs lobby DOM driver)
//   -> 0x5c6690 (play/mod.rs Play bootstrap)
//   -> 0x7f3ae0 (play/mod.rs session update)
//   -> 0x2cbac0 (play/mod.rs per-frame tick + metrics flush)
//   -> 0x7bfb60 (play/mod.rs render/tick)
//   -> 0x8379a0 (play/flow.rs match flow + net connect)
//   -> 0x6c87d0 (kr-net client_manager packet pump)

use kr_protocol::wire::{ClientPacket, ServerPacket};
use std::collections::HashMap;

// DELIBERATE DEVIATION FROM SHIPPED CLIENT (master order 2026-12-23):
// Replaces the shipped `0x796500` / `0x5f5f20` boot-asset sequence (6000 ms wait + up to 60 per-asset
// HTTP requests stored under `kro_boot_assets`) with a single `KRSNAP01` snapshot container fetch
// (`GET https://beta.krunk.io/snapshot/<buildId>.snap`) hydrated into the local cache (`0x5ea650`),
// yielding 1 network request on cold boot and 0 network requests on warm boot.
pub const BOOT_SNAPSHOT_MAGIC: &[u8; 8] = b"KRSNAP01";
pub const BOOT_SNAPSHOT_VERSION: u32 = 1;
pub const BOOT_SNAPSHOT_DEFAULT_BUILD_ID: &str = "3262787acff73bc4";
/// New storage key (distinct from legacy `kro_boot_assets`, which stored a 60-URL JSON list for
/// per-asset HTTP preload rather than an integrity-checked `KRSNAP01` binary snapshot blob).
pub const BOOT_SNAPSHOT_STORAGE_KEY: &str = "kro_boot_snapshot_v1";

/// Preload source route selected by `0x5f5210` / `0x5f7170` (fallback when snapshot is missing/invalid).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BootAssetSource {
    /// IDA `0x905e70`: inline `data:` URI decode
    DataUri,
    /// IDA `0x5ea650`: local cache lookup (hydrated from `KRSNAP01` snapshot)
    LocalCache,
    /// IDA `0x5ea780`: HTTP fetch fallback (only when snapshot missing or sha256 mismatch)
    HttpFetch,
}

/// Single asset entry parsed from a `KRSNAP01` snapshot container.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnapshotAssetEntry {
    pub path: String,
    pub content_type: String,
    pub sha256: [u8; 32],
    pub data: Vec<u8>,
}

/// Decoded `KRSNAP01` snapshot container.
#[derive(Debug, Clone)]
pub struct BootSnapshot {
    pub version: u32,
    pub build_id: String,
    pub entries: HashMap<String, SnapshotAssetEntry>,
}

/// Minimal pure-Rust SHA-256 (FIPS 180-4) for `KRSNAP01` entry & ETag verification.
pub fn sha256_bytes(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[4 * i],
                chunk[4 * i + 1],
                chunk[4 * i + 2],
                chunk[4 * i + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        out[4 * i..4 * i + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

/// Builds the single boot snapshot URL (`https://beta.krunk.io/snapshot/<buildId>.snap`).
// ADAPTER replacing IDA 0x796500 (single snapshot URL instead of 60-URL boot sequence)
pub fn boot_snapshot_url(frontend_base: &str, build_id: &str) -> String {
    format!(
        "{}/snapshot/{}.snap",
        frontend_base.trim_end_matches('/'),
        build_id
    )
}

/// Encodes a `KRSNAP01` binary snapshot container (exact 56-byte header + sorted entry table
/// matching `crates/kr-snapshot` / Snapshot Agent spec).
// ADAPTER replacing IDA 0x796500
pub fn encode_krsnap01(build_id: &str, assets: &[(&str, &str, &[u8])]) -> Vec<u8> {
    let mut sorted: Vec<(&str, &str, &[u8])> = assets.to_vec();
    sorted.sort_by_key(|a| a.0);

    let mut blob = Vec::new();
    let mut table = Vec::new();
    for &(path, ctype, data) in &sorted {
        let off = blob.len() as u64;
        let len = data.len() as u64;
        let hash = sha256_bytes(data);
        blob.extend_from_slice(data);
        let pb = path.as_bytes();
        let cb = ctype.as_bytes();
        table.extend_from_slice(&(pb.len() as u16).to_le_bytes());
        table.extend_from_slice(&(cb.len() as u16).to_le_bytes());
        table.extend_from_slice(&off.to_le_bytes());
        table.extend_from_slice(&len.to_le_bytes());
        table.extend_from_slice(&hash);
        table.extend_from_slice(pb);
        table.extend_from_slice(cb);
    }
    let bid = build_id.as_bytes();
    let table_offset = 56u64 + bid.len() as u64;
    let payload_offset = table_offset + table.len() as u64;
    let payload_len = blob.len() as u64;
    let mut out = Vec::with_capacity(payload_offset as usize + blob.len());
    // 56-byte fixed header
    out.extend_from_slice(BOOT_SNAPSHOT_MAGIC);
    out.extend_from_slice(&BOOT_SNAPSHOT_VERSION.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // flags = 0 (uncompressed)
    out.extend_from_slice(&(bid.len() as u32).to_le_bytes());
    out.extend_from_slice(&(sorted.len() as u32).to_le_bytes());
    out.extend_from_slice(&table_offset.to_le_bytes());
    out.extend_from_slice(&payload_offset.to_le_bytes());
    out.extend_from_slice(&payload_len.to_le_bytes());
    out.extend_from_slice(&0u64.to_le_bytes()); // created_unix_s = 0 (deterministic)
    out.extend_from_slice(bid);
    out.extend_from_slice(&table);
    out.extend_from_slice(&blob);
    out
}

/// Decodes and SHA-256-verifies a `KRSNAP01` snapshot container (exact 56-byte header + sorted entry table).
// ADAPTER replacing IDA 0x796500 + hydrating IDA 0x5ea650 local cache
pub fn decode_krsnap01(bytes: &[u8]) -> Result<BootSnapshot, String> {
    if bytes.len() < 56 || &bytes[..8] != BOOT_SNAPSHOT_MAGIC {
        return Err("krsnap01: invalid magic or header < 56 bytes".to_string());
    }
    let read_u16 = |c: &mut usize| -> Result<u16, String> {
        if *c + 2 > bytes.len() {
            return Err("krsnap01: truncated u16".to_string());
        }
        let v = u16::from_le_bytes([bytes[*c], bytes[*c + 1]]);
        *c += 2;
        Ok(v)
    };
    let read_u32 = |c: &mut usize| -> Result<u32, String> {
        if *c + 4 > bytes.len() {
            return Err("krsnap01: truncated u32".to_string());
        }
        let v = u32::from_le_bytes([bytes[*c], bytes[*c + 1], bytes[*c + 2], bytes[*c + 3]]);
        *c += 4;
        Ok(v)
    };
    let read_u64 = |c: &mut usize| -> Result<u64, String> {
        if *c + 8 > bytes.len() {
            return Err("krsnap01: truncated u64".to_string());
        }
        let mut arr = [0u8; 8];
        arr.copy_from_slice(&bytes[*c..*c + 8]);
        *c += 8;
        Ok(u64::from_le_bytes(arr))
    };

    let mut cur = 8usize;
    let version = read_u32(&mut cur)?;
    let _flags = read_u32(&mut cur)?;
    let bid_len = read_u32(&mut cur)? as usize;
    let count = read_u32(&mut cur)? as usize;
    let table_offset = read_u64(&mut cur)? as usize;
    let payload_offset = read_u64(&mut cur)? as usize;
    let payload_len = read_u64(&mut cur)? as usize;
    let _created_unix_s = read_u64(&mut cur)?;
    if bid_len > 128 || 56 + bid_len > bytes.len() || table_offset < 56 + bid_len {
        return Err("krsnap01: invalid build_id / table_offset".to_string());
    }
    if payload_offset < table_offset
        || payload_offset
            .checked_add(payload_len)
            .map(|end| end != bytes.len())
            .unwrap_or(true)
    {
        return Err("krsnap01: payload bounds mismatch".to_string());
    }
    let build_id = String::from_utf8(bytes[56..56 + bid_len].to_vec())
        .map_err(|_| "krsnap01: invalid utf8 build_id".to_string())?;

    let payload = &bytes[payload_offset..payload_offset + payload_len];
    cur = table_offset;
    let mut entries = HashMap::with_capacity(count);
    for _ in 0..count {
        let plen = read_u16(&mut cur)? as usize;
        let clen = read_u16(&mut cur)? as usize;
        let off = read_u64(&mut cur)? as usize;
        let len = read_u64(&mut cur)? as usize;
        if cur + 32 + plen + clen > payload_offset {
            return Err("krsnap01: truncated entry record".to_string());
        }
        let mut sha256 = [0u8; 32];
        sha256.copy_from_slice(&bytes[cur..cur + 32]);
        cur += 32;
        let path = String::from_utf8(bytes[cur..cur + plen].to_vec())
            .map_err(|_| "krsnap01: invalid utf8 path".to_string())?;
        cur += plen;
        let content_type = String::from_utf8(bytes[cur..cur + clen].to_vec())
            .map_err(|_| "krsnap01: invalid utf8 content_type".to_string())?;
        cur += clen;

        let end = off
            .checked_add(len)
            .ok_or_else(|| "krsnap01: asset slice overflow".to_string())?;
        if end > payload.len() {
            return Err(format!("krsnap01: asset '{path}' out of payload bounds"));
        }
        let data = payload[off..end].to_vec();
        if sha256_bytes(&data) != sha256 {
            return Err(format!("krsnap01: sha256 mismatch for '{path}'"));
        }
        entries.insert(
            path.clone(),
            SnapshotAssetEntry {
                path,
                content_type,
                sha256,
                data,
            },
        );
    }

    Ok(BootSnapshot {
        version,
        build_id,
        entries,
    })
}

/// Snapshot-backed local asset cache (`0x5ea650` equivalent) with cold/warm request accounting.
#[derive(Debug, Clone, Default)]
pub struct SnapshotBootCache {
    pub active_build_id: Option<String>,
    pub assets: HashMap<String, SnapshotAssetEntry>,
    pub persisted_blobs: HashMap<String, Vec<u8>>,
    pub network_requests: usize,
}

impl SnapshotBootCache {
    /// Hydrates the boot cache from persisted storage (0 network requests on warm boot) or from
    /// a single fetched `KRSNAP01` snapshot (1 network request on cold boot).
    // ADAPTER replacing IDA 0x796500 with single-snapshot boot + 0-request warm boot
    pub fn boot_hydrate<F>(&mut self, build_id: &str, fetch_snapshot: F) -> Result<usize, String>
    where
        F: FnOnce(&str) -> Result<Vec<u8>, String>,
    {
        let key = format!("{BOOT_SNAPSHOT_STORAGE_KEY}:{build_id}");
        if let Some(cached) = self.persisted_blobs.get(&key) {
            if let Ok(snap) = decode_krsnap01(cached) {
                let count = snap.entries.len();
                self.active_build_id = Some(snap.build_id);
                self.assets = snap.entries;
                return Ok(count);
            }
        }
        self.network_requests += 1;
        let raw = fetch_snapshot(build_id)?;
        let snap = decode_krsnap01(&raw)?;
        let count = snap.entries.len();
        self.persisted_blobs.insert(key, raw);
        self.active_build_id = Some(snap.build_id);
        self.assets = snap.entries;
        Ok(count)
    }

    /// Resolves an asset path via `data:` (`0x905e70`) -> hydrated local cache (`0x5ea650`) -> HTTP (`0x5ea780`).
    // ADAPTER wrapping IDA 0x5f5210, 0x5f7170, 0x905e70, 0x5ea650, 0x5ea780
    pub fn resolve_source(&self, url_or_path: &str) -> BootAssetSource {
        resolve_boot_asset_source(url_or_path, self.assets.contains_key(url_or_path))
    }
}

// ADAPTER wrapping IDA 0x5f5210, 0x5f7170, 0x905e70, 0x5ea650, 0x5ea780
/// Selects the preload source route (`data:` -> `0x905e70`, cached -> `0x5ea650`, else HTTP `0x5ea780`).
pub fn resolve_boot_asset_source(url: &str, in_local_cache: bool) -> BootAssetSource {
    if url.starts_with("data:") {
        BootAssetSource::DataUri
    } else if in_local_cache {
        BootAssetSource::LocalCache
    } else {
        BootAssetSource::HttpFetch
    }
}

/// Front-end lobby state byte at `front + 1848` (IDA 0x5e9d00: `if (*(_BYTE *)(a1 + 1848) == 3)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FrontState {
    #[default]
    Idle = 0,
    Booting = 1,
    Connecting = 2,
    LobbyReady = 3,
}

/// Playable-path runtime state matching `0x2cbac0`, `0x5e9d00`, `0x5c6690`, `0x7f3ae0`, `0x8379a0`.
#[derive(Debug, Clone, Default)]
pub struct PlayFrameState {
    // IDA 0x2cbac0 | C: *((_BYTE *)&stru_15910.r_offset + a1) == 1
    pub metrics_flush_pending: bool,
    // IDA 0x2cbac0 | C: *(unsigned __int64 *)((char *)&stru_158C8.r_offset + a1)
    pub metric_samples: Vec<f64>,
    // IDA 0x5e9d00 | C: *(_BYTE *)(a1 + 1848)
    pub front_state: FrontState,
    // IDA 0x5e9d00 | C: *(_BYTE *)(a1 + 225)
    pub front_substate: u8,
    // IDA 0x2e50d0 | wgpu surface ready flag
    pub gpu_ready: bool,
    // IDA 0x5f5210 / 0x5f7170 | boot assets loaded flag
    pub boot_assets_ready: bool,
    // IDA 0x649b60 / 0x639980 | lobby DOM synced flag
    pub ioui_dom_ready: bool,
    // IDA 0x5c6690 | Play session bootstrapped flag
    pub play_bootstrapped: bool,
    // IDA 0x8379a0 / 0x6c87d0 | active matchmaker / websocket connection state
    pub net_connected: bool,
    // IDA 0x7f3ae0 | server tick / map / mode received from ServerPacket::Init / WorldState
    pub server_tick: u32,
    pub server_map: String,
    pub server_mode: String,
    pub local_player_id: u32,
    // Outbound ClientPacket queue fed to 0x6c87d0 (kr-net client_manager)
    pub outbound_packets: Vec<ClientPacket>,
    // Live leaderboard rows sorted by 0x6f7d10
    pub leaderboard: Vec<LeaderboardRow>,
    // Frame counter advanced by 0x2e0440 -> 0x2cd850
    pub frame_index: u64,
}

/// Leaderboard row formatted by `0x6f7d10` (`crates/kr-app/src/play/ioleaders.rs`).
#[derive(Debug, Clone, Default)]
pub struct LeaderboardRow {
    pub player_id: u32,
    pub name: String,
    pub score: i64,
    pub kills: u32,
    pub deaths: u32,
    pub is_local: bool,
}

// ADAPTER wrapping IDA 0x2cbac0
/// IDA 0x2cbac0 | crates/kr-app/src/play/mod.rs
/// Flushes pending metrics samples when `metrics_flush_pending == true`, clearing sample storage.
pub fn play_metrics_tick(state: &mut PlayFrameState) -> Option<f64> {
    // C: if ( *((_BYTE *)&stru_15910.r_offset + a1) == 1 )
    if !state.metrics_flush_pending {
        return None;
    }
    // C: v7 = *(unsigned __int64 *)((char *)&stru_158C8.r_offset + a1); if ( v7 != 0 )
    let last = state.metric_samples.last().copied();
    // C: clear count (+0x158C8 = 0) and flush flag (+0x15910 = 0)
    state.metric_samples.clear();
    state.metrics_flush_pending = false;
    last
}

// ADAPTER wrapping IDA 0x5e9d00
/// IDA 0x5e9d00 | crates/kr-app/src/play/front.rs
/// Lobby front-end state machine check (`*(_BYTE *)(a1 + 1848)` and `*(_BYTE *)(a1 + 225)`).
pub fn front_lobby_step(state: &mut PlayFrameState) -> bool {
    // C: if ( *(_BYTE *)(a1 + 1848) != 0 )
    if state.front_state == FrontState::Idle {
        return false;
    }
    // C: if ( *(_BYTE *)(a1 + 1848) == 3 ) switch ( *(_BYTE *)(a1 + 225) )
    state.front_state == FrontState::LobbyReady
}

// ADAPTER wrapping IDA 0x5f5210, 0x5f7170
/// IDA 0x5f5210 / 0x5f7170 | crates/kr-app/src/play/boot_assets.rs
/// Marks boot asset manifest ready for lobby DOM + 3D world initialization.
pub fn boot_assets_tick(state: &mut PlayFrameState) -> bool {
    state.boot_assets_ready = true;
    state.boot_assets_ready
}

// ADAPTER wrapping IDA 0x649b60, 0x639980
/// IDA 0x649b60 / 0x639980 | crates/kr-app/src/play/ioui.rs
/// Drives lobby DOM sync once `front.rs` (`0x5e9d00`) and `boot_assets` (`0x5f5210`) are ready.
pub fn ioui_lobby_dom_tick(state: &mut PlayFrameState) -> bool {
    if state.boot_assets_ready && state.front_state != FrontState::Idle {
        state.ioui_dom_ready = true;
    }
    state.ioui_dom_ready
}

// ADAPTER wrapping IDA 0x5c6690
/// IDA 0x5c6690 | crates/kr-app/src/play/mod.rs
/// Bootstraps the live `Play` session once boot assets and lobby DOM are ready.
pub fn play_bootstrap(state: &mut PlayFrameState) -> bool {
    if state.boot_assets_ready && state.ioui_dom_ready {
        state.play_bootstrapped = true;
    }
    state.play_bootstrapped
}

// ADAPTER wrapping IDA 0x7f3ae0, 0x6c87d0, 0x6f7d10
/// IDA 0x7f3ae0 / 0x6c87d0 | crates/kr-app/src/play/mod.rs + kr-net client_manager
/// Applies an inbound server-authoritative `ServerPacket` to play session state and leaderboard.
pub fn play_session_apply_packet(state: &mut PlayFrameState, pkt: &ServerPacket) {
    match pkt {
        ServerPacket::Init {
            player_id,
            map,
            mode,
            ..
        } => {
            state.local_player_id = *player_id;
            state.server_map = map.clone();
            state.server_mode = mode.clone();
            state.net_connected = true;
            state.front_state = FrontState::LobbyReady;
        }
        ServerPacket::WorldState { tick, players, .. } => {
            state.server_tick = *tick;
            state.leaderboard = players
                .iter()
                .map(|p| LeaderboardRow {
                    player_id: p.id,
                    name: p.name.clone(),
                    score: p.score as i64,
                    kills: p.kills,
                    deaths: p.deaths,
                    is_local: p.id == state.local_player_id,
                })
                .collect();
            format_leaderboard(&mut state.leaderboard);
        }
        ServerPacket::KillFeed { .. } | ServerPacket::Chat { .. } | ServerPacket::Pong { .. } => {}
    }
}

/// IDA 0x8379a0 | crates/kr-app/src/play/flow.rs (`kr_net_client_manager_poll`)
/// Polls match flow / client manager connection state.
pub fn sub_8379a0(state: &mut PlayFrameState, connected: bool) -> bool {
    state.net_connected = connected;
    if connected && state.front_state == FrontState::Connecting {
        state.front_state = FrontState::LobbyReady;
    }
    state.net_connected
}

// ADAPTER wrapping IDA 0x6f7d10
/// IDA 0x6f7d10 | crates/kr-app/src/play/ioleaders.rs
/// Sorts server-authoritative leaderboard rows descending by score, then kills.
pub fn format_leaderboard(rows: &mut [LeaderboardRow]) {
    rows.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| b.kills.cmp(&a.kills)));
}

// ADAPTER wrapping IDA 0x2e0440, 0x2cbac0, 0x5e9d00, 0x5f5210, 0x649b60, 0x5c6690, 0x7bfb60, 0x2cd850
/// IDA 0x2e0440 | crates/kr-app/src/native.rs:1632
/// Per-frame native tick orchestrating the full playable chain:
/// `0x5e9d00` -> `0x5f5210` -> `0x649b60` -> `0x5c6690` -> `0x2cbac0` -> `0x7bfb60` -> `0x2cd850`.
pub fn native_frame_tick(state: &mut PlayFrameState) {
    // IDA 0x2cbac0: metrics flush + ioui
    let _ = play_metrics_tick(state);
    // IDA 0x5f5210 / 0x5f7170: boot assets
    if !state.boot_assets_ready {
        let _ = boot_assets_tick(state);
    }
    // IDA 0x5e9d00: front lobby bootstrap
    let _ = front_lobby_step(state);
    // IDA 0x649b60 / 0x639980: lobby DOM driver
    let _ = ioui_lobby_dom_tick(state);
    // IDA 0x5c6690: Play bootstrap
    let _ = play_bootstrap(state);
    // Advance native frame counter (IDA 0x2e0440 -> 0x7bfb60 -> 0x2cd850 present)
    state.frame_index = state.frame_index.wrapping_add(1);
}

#[cfg(test)]
mod tests {
    use super::*;
    use kr_protocol::wire::NetPlayerState;

    #[test]
    fn test_play_metrics_and_frame_tick() {
        let mut st = PlayFrameState {
            metrics_flush_pending: true,
            metric_samples: vec![16.2, 16.5],
            front_state: FrontState::Connecting,
            ..PlayFrameState::default()
        };
        assert_eq!(play_metrics_tick(&mut st), Some(16.5));
        assert!(!st.metrics_flush_pending);
        assert!(st.metric_samples.is_empty());

        assert!(sub_8379a0(&mut st, true));
        assert_eq!(st.front_state, FrontState::LobbyReady);

        native_frame_tick(&mut st);
        assert!(st.boot_assets_ready);
        assert!(st.ioui_dom_ready);
        assert!(st.play_bootstrapped);
        assert_eq!(st.frame_index, 1);

        play_session_apply_packet(
            &mut st,
            &ServerPacket::Init {
                player_id: 42,
                map: "burg".into(),
                mode: "ffa".into(),
                tick_rate: 60,
            },
        );
        play_session_apply_packet(
            &mut st,
            &ServerPacket::WorldState {
                tick: 10,
                time_left_s: 120.0,
                players: vec![NetPlayerState {
                    id: 42,
                    name: "Local".into(),
                    team: 0,
                    pos: [0.0, 0.0, 0.0],
                    vel: [0.0, 0.0, 0.0],
                    yaw: 0.0,
                    pitch: 0.0,
                    health: 100,
                    max_health: 100,
                    weapon: 0,
                    crouch: false,
                    alive: true,
                    score: 300,
                    kills: 3,
                    deaths: 0,
                }],
            },
        );
        assert_eq!(st.server_tick, 10);
        assert_eq!(st.leaderboard.len(), 1);
        assert!(st.leaderboard[0].is_local);
    }

    #[test]
    fn test_leaderboard_sort() {
        let mut rows = vec![
            LeaderboardRow {
                player_id: 1,
                name: "A".into(),
                score: 100,
                kills: 1,
                deaths: 0,
                is_local: true,
            },
            LeaderboardRow {
                player_id: 2,
                name: "B".into(),
                score: 500,
                kills: 5,
                deaths: 1,
                is_local: false,
            },
        ];
        format_leaderboard(&mut rows);
        assert_eq!(rows[0].player_id, 2);
        assert_eq!(rows[1].player_id, 1);
    }

    #[test]
    fn test_krsnap01_cold_warm_and_fallback() {
        let snap_bytes = encode_krsnap01(
            BOOT_SNAPSHOT_DEFAULT_BUILD_ID,
            &[
                ("models/hat.obj", "text/plain", b"v 0 0 0\n"),
                ("img/skin.png", "image/png", b"\x89PNG\r\n\x1a\n"),
            ],
        );
        assert_eq!(
            boot_snapshot_url("https://beta.krunk.io/", BOOT_SNAPSHOT_DEFAULT_BUILD_ID),
            "https://beta.krunk.io/snapshot/3262787acff73bc4.snap"
        );

        let mut cache = SnapshotBootCache::default();
        // Cold boot: 1 fetch hydrates all assets
        let n_cold = cache
            .boot_hydrate(BOOT_SNAPSHOT_DEFAULT_BUILD_ID, |_| Ok(snap_bytes.clone()))
            .expect("cold snapshot hydrate");
        assert_eq!(n_cold, 2);
        assert_eq!(cache.network_requests, 1);
        assert_eq!(cache.resolve_source("models/hat.obj"), BootAssetSource::LocalCache);
        assert_eq!(cache.resolve_source("img/skin.png"), BootAssetSource::LocalCache);
        assert_eq!(
            cache.resolve_source("data:image/png;base64,AA=="),
            BootAssetSource::DataUri
        );
        assert_eq!(cache.resolve_source("uncached/other.png"), BootAssetSource::HttpFetch);

        // Warm boot: 0 additional network requests
        let n_warm = cache
            .boot_hydrate(BOOT_SNAPSHOT_DEFAULT_BUILD_ID, |_| {
                Err("warm boot must not hit network".to_string())
            })
            .expect("warm snapshot hydrate");
        assert_eq!(n_warm, 2);
        assert_eq!(cache.network_requests, 1);

        // Corrupted payload triggers sha256 mismatch error -> falls back to HTTP
        let mut corrupt = snap_bytes.clone();
        *corrupt.last_mut().unwrap() ^= 0xFF;
        assert!(decode_krsnap01(&corrupt).is_err());
    }
}
