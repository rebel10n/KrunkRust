//! Opt-in server-side human trajectory recorder (v2 schema).
//!
//! Writes lossless gzip-compressed JSONL shards matching
//! `/home/dev/src/krunkbots/docs/trajectory_schema.md` section 1 and 2.1.
//!
//! Design constraints:
//! - Disabled by default (`KR_HUMAN_TRACE_DIR` unset => `None`, single branch per input step).
//! - Non-blocking bounded `sync_channel` drained by a dedicated writer thread so the
//!   20/30 Hz room tick loop never blocks on filesystem or gzip I/O.
//! - Records only real `Room.clients` sessions (never `simbots.rs` agents).
//! - Tags every record with `source` and `synthetic` so real human telemetry and
//!   scripted-human-proxy sessions can never be conflated.

use crate::protocol::axes_from_move_dir;
use crate::sim::PlayerSim;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, SyncSender, TrySendError};
use std::sync::Arc;
use std::thread::{self, JoinHandle};

pub const TRACE_SCHEMA_VERSION: u8 = 2;
pub const TRACE_CHANNEL_CAP: usize = 8192;
pub const TRACE_MAX_SESSION_BYTES: u64 = 16 * 1024 * 1024;
pub const TRACE_MAX_TOTAL_BYTES: u64 = 256 * 1024 * 1024;
pub const MAX_PENDING_DAMAGE_EVENTS: usize = 64;
pub const MAX_TRACKED_PLAYERS: usize = 256;

#[cfg(target_os = "linux")]
const O_NOFOLLOW_FLAG: i32 = 0x20000;
#[cfg(not(target_os = "linux"))]
const O_NOFOLLOW_FLAG: i32 = 0x0100;

fn generate_session_nonce() -> String {
    let mut bytes = [0u8; 16];
    let ok = File::open("/dev/urandom")
        .and_then(|mut f| {
            use std::io::Read;
            f.read_exact(&mut bytes)
        })
        .is_ok();
    if !ok {
        let pid = std::process::id() as u64;
        let ns = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        bytes[..8].copy_from_slice(&pid.to_le_bytes());
        bytes[8..].copy_from_slice(&ns.to_le_bytes());
    }
    let mut out = String::with_capacity(32);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(out, "{b:02x}");
    }
    out
}

/// Bitmask layout matching `docs/trajectory_schema.md` section 1.
pub const INPUT_BIT_FORWARD: u16 = 0x0001;
pub const INPUT_BIT_BACKWARD: u16 = 0x0002;
pub const INPUT_BIT_LEFT: u16 = 0x0004;
pub const INPUT_BIT_RIGHT: u16 = 0x0008;
pub const INPUT_BIT_JUMP: u16 = 0x0010;
pub const INPUT_BIT_CROUCH: u16 = 0x0020;
pub const INPUT_BIT_SHOOT: u16 = 0x0040;
pub const INPUT_BIT_SCOPE: u16 = 0x0080;
pub const INPUT_BIT_RELOAD: u16 = 0x0100;
pub const INPUT_BIT_INTERACT: u16 = 0x0200;
pub const INPUT_BIT_WEAPON_SWAP: u16 = 0x0400;
pub const INPUT_BIT_RESET: u16 = 0x0800;

/// Compute the v2 `input_mask` (`u16`) from unpacked C2S `"q"` fields.
#[allow(clippy::too_many_arguments)]
pub fn pack_input_mask(
    move_dir: i64,
    jump: bool,
    crouch: bool,
    shoot: bool,
    scope: bool,
    reload: bool,
    interact: bool,
    weapon_swap: i64,
    scroll: i64,
    reset: i64,
) -> u16 {
    let (fwd, right) = axes_from_move_dir(move_dir);
    let mut mask = 0u16;
    if fwd > 0.0 {
        mask |= INPUT_BIT_FORWARD;
    } else if fwd < 0.0 {
        mask |= INPUT_BIT_BACKWARD;
    }
    if right < 0.0 {
        mask |= INPUT_BIT_LEFT;
    } else if right > 0.0 {
        mask |= INPUT_BIT_RIGHT;
    }
    if jump {
        mask |= INPUT_BIT_JUMP;
    }
    if crouch {
        mask |= INPUT_BIT_CROUCH;
    }
    if shoot {
        mask |= INPUT_BIT_SHOOT;
    }
    if scope {
        mask |= INPUT_BIT_SCOPE;
    }
    if reload {
        mask |= INPUT_BIT_RELOAD;
    }
    if interact {
        mask |= INPUT_BIT_INTERACT;
    }
    if weapon_swap > 0 || scroll != 0 {
        mask |= INPUT_BIT_WEAPON_SWAP;
    }
    if reset > 0 {
        mask |= INPUT_BIT_RESET;
    }
    mask
}

#[derive(Debug, Clone)]
pub struct PreStepState {
    pub was_did_jump: bool,
    pub was_on_ground: bool,
    pub horiz_speed_pre: f64,
}

impl PreStepState {
    pub fn capture(p: &PlayerSim) -> Self {
        Self {
            was_did_jump: p.did_jump,
            was_on_ground: p.on_ground,
            horiz_speed_pre: p.vel_x.hypot(p.vel_z),
        }
    }
}

#[derive(Debug, Clone)]
pub struct TraceDamageEvent {
    pub event_type: &'static str,
    pub tick: u64,
    pub t_ms: u64,
    pub amount: i32,
    pub headshot: bool,
    pub weapon_id: i64,
    pub source_id: u32,
    pub target_id: u32,
    pub frame_id: u8,
}

#[derive(Debug, Clone)]
pub struct TraceJumpEvent {
    pub tick: u64,
    pub t_ms: u64,
    pub input_seq: u32,
    pub kind: &'static str,
    pub takeoff_y: f64,
    pub vel_y_post: f64,
    pub horiz_speed_pre: f64,
    pub horiz_speed_post: f64,
    pub crouch_val: f64,
    pub ground_dwell_ms: Option<f64>,
    pub slide_boost_recent: bool,
}

#[derive(Debug, Clone)]
pub struct TrajectorySample {
    pub tick: u64,
    pub t_ms: u64,
    pub tick_rate_hz: u32,
    pub send_rate_hz: u32,
    pub client_dt_ms: f64,
    pub match_id: String,
    pub room_id: String,
    pub round_id: String,
    pub map_index: u32,
    pub map_name: String,
    pub player_id: u32,
    pub session_id: String,
    pub is_human: bool,
    pub source: String,
    pub synthetic: bool,
    pub origin_verified: bool,
    pub session_nonce: String,
    pub dropped_samples: u64,
    pub pos: [f64; 3],
    pub vel: [f64; 3],
    pub yaw: f64,
    pub pitch: f64,
    pub input_seq: u32,
    pub move_dir: i8,
    pub input_mask: u16,
    pub cmd_pitch_mrad: i64,
    pub cmd_yaw_mrad: i64,
    pub cmd_shoot: u8,
    pub cmd_ads: u8,
    pub cmd_jump: u8,
    pub cmd_reload: u8,
    pub cmd_crouch: u8,
    pub cmd_scroll: i64,
    pub cmd_wswap: i64,
    pub cmd_slowdown: f64,
    pub cmd_reset: i64,
    pub cmd_interact: u8,
    pub on_ground: bool,
    pub did_jump: bool,
    pub crouch_val: f64,
    pub slide_timer: f64,
    pub can_slide: bool,
    pub aim_val: f64,
    pub weapon: i64,
    pub class_index: i64,
    pub hp: i32,
    pub god_mode: bool,
    pub noclip: bool,
    pub air_time: f64,
    pub jump_event: Option<TraceJumpEvent>,
    pub damage_events: Vec<TraceDamageEvent>,
}

enum WriterCmd {
    Sample(Box<TrajectorySample>),
    RotateRound { round_number: u32 },
    Flush,
    Shutdown,
}

#[derive(Default)]
struct PlayerTraceState {
    last_on_ground: Option<bool>,
    last_land_ms: Option<u64>,
    last_slide_boost_ms: Option<u64>,
    last_t_ms: Option<u64>,
    last_seen_input_seq: Option<u32>,
    pending_damage: Vec<TraceDamageEvent>,
}

/// Non-blocking per-room human trajectory recorder.
pub struct HumanTraceRecorder {
    tx: SyncSender<WriterCmd>,
    dropped: Arc<AtomicU64>,
    written: Arc<AtomicU64>,
    shutdown_flag: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
    dir: PathBuf,
    match_id: String,
    session_nonce: String,
    source: String,
    synthetic: bool,
    attested_human: bool,
    origin_verified: bool,
    current_round: u32,
    players: HashMap<u32, PlayerTraceState>,
}

impl HumanTraceRecorder {
    /// Construct a recorder when `KR_HUMAN_TRACE_DIR` is set in the environment.
    /// Returns `None` when unset or empty so tracing is strictly opt-in.
    /// Fail-closed (RT-01): defaults to `source = "unverified"`, `synthetic = true`,
    /// and `is_human = false` unless operator explicitly sets:
    ///   `KR_HUMAN_TRACE_ALLOW_HUMAN=1`
    ///   `KR_HUMAN_TRACE_SYNTHETIC=false` (or `0`)
    ///   `KR_HUMAN_TRACE_SOURCE=server_auth`
    pub fn from_env(room_id: &str, start_ms: u64, round_number: u32) -> Option<Self> {
        let dir = std::env::var("KR_HUMAN_TRACE_DIR").ok()?;
        let trimmed = dir.trim();
        if trimmed.is_empty() {
            return None;
        }
        let source = std::env::var("KR_HUMAN_TRACE_SOURCE")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "unverified".to_string());
        let synthetic = match std::env::var("KR_HUMAN_TRACE_SYNTHETIC") {
            Ok(v) if v == "0" || v.eq_ignore_ascii_case("false") => false,
            _ => true,
        };
        let allow_human = std::env::var("KR_HUMAN_TRACE_ALLOW_HUMAN")
            .map(|v| v == "1")
            .unwrap_or(false);
        let attested_human = allow_human && !synthetic && source == "server_auth";
        match Self::new_with_attestation(
            PathBuf::from(trimmed),
            room_id,
            start_ms,
            round_number,
            source,
            synthetic,
            attested_human,
        ) {
            Ok(rec) => Some(rec),
            Err(e) => {
                eprintln!("kr-server: human_trace disabled ({e})");
                None
            }
        }
    }

    pub fn new(
        dir: PathBuf,
        room_id: &str,
        start_ms: u64,
        round_number: u32,
        source: impl Into<String>,
        synthetic: bool,
    ) -> Result<Self, String> {
        Self::new_with_attestation(dir, room_id, start_ms, round_number, source, synthetic, false)
    }

    pub fn new_with_attestation(
        dir: PathBuf,
        room_id: &str,
        start_ms: u64,
        round_number: u32,
        source: impl Into<String>,
        synthetic: bool,
        attested_human: bool,
    ) -> Result<Self, String> {
        let shards_dir = dir.join("shards");
        if let Ok(meta) = fs::symlink_metadata(&shards_dir) {
            if meta.file_type().is_symlink() || !meta.is_dir() {
                return Err(format!(
                    "refusing symlink or non-directory shards_dir: {}",
                    shards_dir.display()
                ));
            }
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            fs::DirBuilder::new()
                .recursive(true)
                .mode(0o750)
                .create(&shards_dir)
                .map_err(|e| format!("failed to create {}: {e}", shards_dir.display()))?;
        }
        #[cfg(not(unix))]
        fs::create_dir_all(&shards_dir)
            .map_err(|e| format!("failed to create {}: {e}", shards_dir.display()))?;
        let post_meta = fs::symlink_metadata(&shards_dir)
            .map_err(|e| format!("failed to stat {}: {e}", shards_dir.display()))?;
        if post_meta.file_type().is_symlink() || !post_meta.is_dir() {
            return Err(format!(
                "refusing symlink or non-directory shards_dir after create: {}",
                shards_dir.display()
            ));
        }
        let safe_room: String = room_id
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
            .collect();
        let match_id = format!("{safe_room}_{start_ms}_r{round_number}");
        let session_nonce = generate_session_nonce();
        let (tx, rx) = mpsc::sync_channel::<WriterCmd>(TRACE_CHANNEL_CAP);
        let dropped = Arc::new(AtomicU64::new(0));
        let written = Arc::new(AtomicU64::new(0));
        let shutdown_flag = Arc::new(AtomicBool::new(false));
        let dropped_bg = Arc::clone(&dropped);
        let written_bg = Arc::clone(&written);
        let shutdown_bg = Arc::clone(&shutdown_flag);
        let match_id_bg = match_id.clone();
        let shards_bg = shards_dir;

        let worker = thread::Builder::new()
            .name("kr-human-trace".to_string())
            .spawn(move || {
                writer_loop(
                    rx,
                    shards_bg,
                    match_id_bg,
                    round_number,
                    written_bg,
                    dropped_bg,
                    shutdown_bg,
                )
            })
            .map_err(|e| format!("failed to spawn trace writer thread: {e}"))?;

        Ok(Self {
            tx,
            dropped,
            written,
            shutdown_flag,
            worker: Some(worker),
            dir,
            match_id,
            session_nonce,
            source: source.into(),
            synthetic,
            attested_human,
            // Honest default: human_trace.rs does not verify HTTP Origin headers.
            origin_verified: false,
            current_round: round_number,
            players: HashMap::new(),
        })
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn match_id(&self) -> &str {
        &self.match_id
    }

    pub fn dropped_samples(&self) -> u64 {
        self.dropped.load(Ordering::Relaxed)
    }

    pub fn written_samples(&self) -> u64 {
        self.written.load(Ordering::Relaxed)
    }

    pub fn remove_player(&mut self, player_id: u32) {
        self.players.remove(&player_id);
    }

    pub fn push_damage_event(&mut self, player_id: u32, ev: TraceDamageEvent) {
        if !self.players.contains_key(&player_id) && self.players.len() >= MAX_TRACKED_PLAYERS {
            return;
        }
        let pending = &mut self.players.entry(player_id).or_default().pending_damage;
        if pending.len() >= MAX_PENDING_DAMAGE_EVENTS {
            pending.remove(0);
            self.dropped.fetch_add(1, Ordering::Relaxed);
        }
        pending.push(ev);
    }

    pub fn rotate_round(&mut self, new_round_number: u32) {
        if new_round_number == self.current_round {
            return;
        }
        self.current_round = new_round_number;
        for st in self.players.values_mut() {
            st.last_on_ground = None;
            st.last_land_ms = None;
            st.last_slide_boost_ms = None;
            st.last_t_ms = None;
            st.last_seen_input_seq = None;
            st.pending_damage.clear();
        }
        let _ = self.tx.try_send(WriterCmd::RotateRound {
            round_number: new_round_number,
        });
    }

    pub fn flush(&self) {
        let _ = self.tx.try_send(WriterCmd::Flush);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn record_input_step(
        &mut self,
        tick: u64,
        t_ms: u64,
        tick_rate_hz: u32,
        send_rate_hz: u32,
        client_dt_ms: f64,
        room_id: &str,
        round_number: u32,
        map_index: u32,
        map_name: &str,
        session_id: &str,
        player: &PlayerSim,
        pre: &PreStepState,
        move_dir: i64,
        shoot: bool,
        scope: bool,
        jump: bool,
        reload: bool,
        crouch: bool,
        scroll: i64,
        weapon_swap: i64,
        slowdown: f64,
        reset: i64,
        interact: bool,
    ) {
        if !player.alive || player.god_mode || player.noclip {
            if let Some(st) = self.players.get_mut(&player.id) {
                st.pending_damage.clear();
            }
            return;
        }
        // RT-08 + CAP-10: drop non-finite samples rather than emitting invalid RFC 8259 JSON.
        if !client_dt_ms.is_finite()
            || !player.x.is_finite()
            || !player.y.is_finite()
            || !player.z.is_finite()
            || !player.vel_x.is_finite()
            || !player.vel_y.is_finite()
            || !player.vel_z.is_finite()
            || !player.yaw.is_finite()
            || !player.pitch.is_finite()
            || !player.crouch_val.is_finite()
            || !player.slide_timer.is_finite()
            || !player.aim_val.is_finite()
            || !slowdown.is_finite()
            || !player.air_time.is_finite()
        {
            let total = self.dropped.fetch_add(1, Ordering::Relaxed) + 1;
            if total == 1 || total % 100 == 0 {
                eprintln!("kr-server: human_trace dropped={total} (non-finite state)");
            }
            return;
        }
        let st = self.players.entry(player.id).or_default();

        // CAP-11: clamp t_ms to monotonic non-decreasing and deduplicate repeated input_seq.
        let t_ms = match st.last_t_ms {
            Some(prev) if t_ms < prev => prev,
            _ => t_ms,
        };
        st.last_t_ms = Some(t_ms);
        // MEM-10: input_seq == 0 is the uninitialized/unsequenced sentinel and must
        // never satisfy the freshness check on its own (otherwise replayed or forged
        // seq=0 packets bypass replay protection and enter the human dataset).
        if player.last_input_seq == 0 {
            let total = self.dropped.fetch_add(1, Ordering::Relaxed) + 1;
            if total == 1 || total % 100 == 0 {
                eprintln!(
                    "kr-server: human_trace dropped={total} (invalid/unsequenced input_seq=0)"
                );
            }
            return;
        }
        if st.last_seen_input_seq == Some(player.last_input_seq) {
            let total = self.dropped.fetch_add(1, Ordering::Relaxed) + 1;
            if total == 1 || total % 100 == 0 {
                eprintln!(
                    "kr-server: human_trace dropped={total} (duplicate input_seq={})",
                    player.last_input_seq
                );
            }
            return;
        }
        st.last_seen_input_seq = Some(player.last_input_seq);

        // Track landing transitions for ground_dwell_ms on subsequent jump takeoff.
        if let Some(prev_ground) = st.last_on_ground {
            if !prev_ground && player.on_ground {
                st.last_land_ms = Some(t_ms);
            }
        }
        if player.slide_timer > 0.0 {
            st.last_slide_boost_ms = Some(t_ms);
        }

        // Exact jump takeoff condition matching `sim.rs:2072-2084`.
        let jumped_ground = !pre.was_did_jump && jump && pre.was_on_ground && player.did_jump;
        let jump_event = if jumped_ground {
            let dwell = st.last_land_ms.map(|lm| t_ms.saturating_sub(lm) as f64);
            let slide_recent = st
                .last_slide_boost_ms
                .map(|sm| t_ms.saturating_sub(sm) <= 500)
                .unwrap_or(false);
            Some(TraceJumpEvent {
                tick,
                t_ms,
                input_seq: player.last_input_seq,
                kind: "ground",
                takeoff_y: player.y,
                vel_y_post: player.vel_y,
                horiz_speed_pre: pre.horiz_speed_pre,
                horiz_speed_post: player.vel_x.hypot(player.vel_z),
                crouch_val: player.crouch_val,
                ground_dwell_ms: dwell,
                slide_boost_recent: slide_recent,
            })
        } else {
            None
        };

        st.last_on_ground = Some(player.on_ground);
        let damage_events = std::mem::take(&mut st.pending_damage);

        let input_mask = pack_input_mask(
            move_dir,
            jump,
            crouch,
            shoot,
            scope,
            reload,
            interact,
            weapon_swap,
            scroll,
            reset,
        );

        let sample = Box::new(TrajectorySample {
            tick,
            t_ms,
            tick_rate_hz,
            send_rate_hz,
            client_dt_ms,
            match_id: self.match_id.clone(),
            room_id: room_id.to_string(),
            round_id: format!("round-{round_number}"),
            map_index,
            map_name: map_name.to_string(),
            player_id: player.id,
            session_id: session_id.to_string(),
            is_human: self.attested_human && !self.synthetic && self.source == "server_auth" && self.origin_verified,
            source: self.source.clone(),
            synthetic: self.synthetic,
            origin_verified: self.origin_verified,
            session_nonce: self.session_nonce.clone(),
            dropped_samples: self.dropped.load(Ordering::Relaxed),
            pos: [player.x, player.y, player.z],
            vel: [player.vel_x, player.vel_y, player.vel_z],
            yaw: player.yaw,
            pitch: player.pitch,
            input_seq: player.last_input_seq,
            move_dir: move_dir.clamp(-1, 7) as i8,
            input_mask,
            cmd_pitch_mrad: (player.pitch * 1000.0).round() as i64,
            cmd_yaw_mrad: (player.yaw * 1000.0).round() as i64,
            cmd_shoot: u8::from(shoot),
            cmd_ads: u8::from(scope),
            cmd_jump: u8::from(jump),
            cmd_reload: u8::from(reload),
            cmd_crouch: u8::from(crouch),
            cmd_scroll: scroll,
            cmd_wswap: weapon_swap,
            cmd_slowdown: slowdown,
            cmd_reset: reset,
            cmd_interact: u8::from(interact),
            on_ground: player.on_ground,
            did_jump: player.did_jump,
            crouch_val: player.crouch_val,
            slide_timer: player.slide_timer,
            can_slide: player.can_slide,
            aim_val: player.aim_val,
            weapon: player.active_weapon_id(),
            class_index: player.class_index,
            hp: player.health,
            god_mode: player.god_mode,
            noclip: player.noclip,
            air_time: player.air_time,
            jump_event,
            damage_events,
        });

        match self.tx.try_send(WriterCmd::Sample(sample)) {
            Ok(()) => {}
            Err(TrySendError::Full(_)) | Err(TrySendError::Disconnected(_)) => {
                let total = self.dropped.fetch_add(1, Ordering::Relaxed) + 1;
                if total == 1 || total % 100 == 0 {
                    eprintln!("kr-server: human_trace dropped={total} (channel backpressure)");
                }
            }
        }
    }
}

impl Drop for HumanTraceRecorder {
    fn drop(&mut self) {
        self.shutdown_flag.store(true, Ordering::Release);
        let _ = self.tx.try_send(WriterCmd::Shutdown);
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
        let d = self.dropped.load(Ordering::Relaxed);
        if d > 0 {
            eprintln!("kr-server: human_trace final dropped={d} match_id={}", self.match_id);
        }
    }
}

fn shard_path(shards_dir: &Path, match_id: &str, round_number: u32) -> PathBuf {
    shards_dir.join(format!("{match_id}_r{round_number}.jsonl"))
}

fn open_shard(path: &Path) -> Option<BufWriter<File>> {
    // CAP-08: refuse symlinks via O_NOFOLLOW, refuse pre-existing files via create_new (O_EXCL),
    // restrict permissions to 0640, and verify single-link regular file.
    let mut opts = fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(O_NOFOLLOW_FLAG).mode(0o640);
    }
    match opts.open(path) {
        Ok(f) => {
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                match f.metadata() {
                    Ok(meta) if meta.is_file() && meta.nlink() == 1 => {}
                    _ => {
                        eprintln!("kr-server: human_trace refuse non-regular or hardlinked {}", path.display());
                        return None;
                    }
                }
            }
            Some(BufWriter::with_capacity(64 * 1024, f))
        }
        Err(e) => {
            eprintln!("kr-server: human_trace failed to open {}: {e}", path.display());
            None
        }
    }
}

fn finish_and_gzip(writer: Option<BufWriter<File>>, path: &Path, had_rows: bool, dropped: &Arc<AtomicU64>) {
    if let Some(mut w) = writer {
        if let Err(e) = w.flush() {
            eprintln!("kr-server: human_trace flush failed on {}: {e}", path.display());
            dropped.fetch_add(1, Ordering::Relaxed);
        }
    }
    if !had_rows {
        let _ = fs::remove_file(path);
        return;
    }
    match Command::new("gzip").arg("-f").arg("--").arg(path).status() {
        Ok(status) if status.success() => {}
        Ok(status) => {
            eprintln!("kr-server: human_trace gzip exited {status} for {}; keeping .jsonl", path.display());
        }
        Err(e) => {
            eprintln!("kr-server: human_trace gzip failed for {}: {e}; keeping .jsonl", path.display());
        }
    }
}

fn writer_loop(
    rx: mpsc::Receiver<WriterCmd>,
    shards_dir: PathBuf,
    match_id: String,
    initial_round: u32,
    written: Arc<AtomicU64>,
    dropped: Arc<AtomicU64>,
    shutdown_flag: Arc<AtomicBool>,
) {
    let mut current_round = initial_round;
    let mut current_path = shard_path(&shards_dir, &match_id, current_round);
    let mut writer: Option<BufWriter<File>> = None;
    let mut round_rows: u64 = 0;
    let mut round_bytes: u64 = 0;
    let mut total_bytes: u64 = 0;
    let mut round_failed = false;
    let mut line = String::with_capacity(768);

    while let Ok(cmd) = rx.recv() {
        match cmd {
            WriterCmd::Sample(s) => {
                if round_failed
                    || round_bytes >= TRACE_MAX_SESSION_BYTES
                    || total_bytes >= TRACE_MAX_TOTAL_BYTES
                {
                    dropped.fetch_add(1, Ordering::Relaxed);
                    continue;
                }
                if writer.is_none() {
                    writer = open_shard(&current_path);
                    if writer.is_none() {
                        round_failed = true;
                        dropped.fetch_add(1, Ordering::Relaxed);
                        continue;
                    }
                }
                if let Some(ref mut w) = writer {
                    line.clear();
                    format_sample_json(&s, &mut line);
                    line.push('\n');
                    let len = line.len() as u64;
                    if round_bytes.saturating_add(len) > TRACE_MAX_SESSION_BYTES
                        || total_bytes.saturating_add(len) > TRACE_MAX_TOTAL_BYTES
                    {
                        eprintln!(
                            "kr-server: human_trace cap reached (round={round_bytes} total={total_bytes} bytes) on {}; pausing writes",
                            current_path.display()
                        );
                        round_failed = true;
                        dropped.fetch_add(1, Ordering::Relaxed);
                        continue;
                    }
                    match w.write_all(line.as_bytes()) {
                        Ok(()) => {
                            round_rows += 1;
                            round_bytes = round_bytes.saturating_add(len);
                            total_bytes = total_bytes.saturating_add(len);
                            written.fetch_add(1, Ordering::Relaxed);
                        }
                        Err(e) => {
                            eprintln!("kr-server: human_trace write error on {}: {e}; disabling shard", current_path.display());
                            round_failed = true;
                            dropped.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                }
            }
            WriterCmd::RotateRound { round_number } => {
                let prev_writer = writer.take();
                finish_and_gzip(prev_writer, &current_path, round_rows > 0, &dropped);
                current_round = round_number;
                current_path = shard_path(&shards_dir, &match_id, current_round);
                round_rows = 0;
                round_bytes = 0;
                round_failed = false;
            }
            WriterCmd::Flush => {
                if let Some(ref mut w) = writer {
                    if let Err(e) = w.flush() {
                        eprintln!("kr-server: human_trace flush error on {}: {e}; disabling shard", current_path.display());
                        round_failed = true;
                        dropped.fetch_add(1, Ordering::Relaxed);
                    }
                }
            }
            WriterCmd::Shutdown => {
                break;
            }
        }
        if shutdown_flag.load(Ordering::Acquire) {
            break;
        }
    }

    let prev_writer = writer.take();
    finish_and_gzip(prev_writer, &current_path, round_rows > 0, &dropped);
}

fn push_json_str(out: &mut String, s: &str) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                use std::fmt::Write;
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn push_damage_events(out: &mut String, events: &[TraceDamageEvent]) {
    use std::fmt::Write;
    out.push('[');
    for (i, ev) in events.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let _ = write!(
            out,
            "{{\"type\":\"{}\",\"tick\":{},\"t_ms\":{},\"amount\":{},\"headshot\":{},\"weapon_id\":{},\"source_id\":{},\"target_id\":{},\"frame_id\":{}}}",
            ev.event_type,
            ev.tick,
            ev.t_ms,
            ev.amount,
            ev.headshot,
            ev.weapon_id,
            ev.source_id,
            ev.target_id,
            ev.frame_id
        );
    }
    out.push(']');
}

fn format_sample_json(s: &TrajectorySample, out: &mut String) {
    use std::fmt::Write;
    out.push_str("{\"schema_version\":");
    let _ = write!(out, "{TRACE_SCHEMA_VERSION}");
    let _ = write!(
        out,
        ",\"tick\":{},\"t_ms\":{},\"tick_rate_hz\":{},\"send_rate_hz\":{},\"client_dt_ms\":{:.4}",
        s.tick, s.t_ms, s.tick_rate_hz, s.send_rate_hz, s.client_dt_ms
    );
    out.push_str(",\"match_id\":");
    push_json_str(out, &s.match_id);
    out.push_str(",\"room_id\":");
    push_json_str(out, &s.room_id);
    out.push_str(",\"round_id\":");
    push_json_str(out, &s.round_id);
    let _ = write!(out, ",\"map_index\":{},\"map_name\":", s.map_index);
    push_json_str(out, &s.map_name);
    let _ = write!(
        out,
        ",\"player_id\":{},\"player_sid\":{},\"session_id\":",
        s.player_id, s.player_id
    );
    push_json_str(out, &s.session_id);
    let _ = write!(out, ",\"is_human\":{},\"source\":", s.is_human);
    push_json_str(out, &s.source);
    let _ = write!(
        out,
        ",\"synthetic\":{},\"dropped_samples\":{},\"human_proof\":{{\"attested_env\":{},\"origin_verified\":{},\"crypto_verified\":false,\"attestation_kind\":\"{}\",\"session_nonce\":",
        s.synthetic,
        s.dropped_samples,
        !s.synthetic && s.source == "server_auth",
        s.origin_verified,
        if s.origin_verified { "env_and_origin" } else { "env_only" }
    );
    push_json_str(out, &s.session_nonce);
    out.push_str(",\"source\":");
    push_json_str(out, &s.source);
    let _ = write!(
        out,
        ",\"synthetic\":{}}},\"pos\":[{:.5},{:.5},{:.5}],\"vel\":[{:.5},{:.5},{:.5}],\"yaw\":{:.6},\"pitch\":{:.6}",
        s.synthetic,
        if s.pos[0].is_finite() { s.pos[0] } else { 0.0 },
        if s.pos[1].is_finite() { s.pos[1] } else { 0.0 },
        if s.pos[2].is_finite() { s.pos[2] } else { 0.0 },
        if s.vel[0].is_finite() { s.vel[0] } else { 0.0 },
        if s.vel[1].is_finite() { s.vel[1] } else { 0.0 },
        if s.vel[2].is_finite() { s.vel[2] } else { 0.0 },
        if s.yaw.is_finite() { s.yaw } else { 0.0 },
        if s.pitch.is_finite() { s.pitch } else { 0.0 }
    );
    let _ = write!(
        out,
        ",\"input_seq\":{},\"move_dir\":{},\"input_mask\":{},\"cmd\":[{},{:.4},{},{},{},{},{},{},{},{},{},{},{:.4},{},{}]",
        s.input_seq,
        s.move_dir,
        s.input_mask,
        s.input_seq,
        s.client_dt_ms,
        s.cmd_pitch_mrad,
        s.cmd_yaw_mrad,
        s.move_dir,
        s.cmd_shoot,
        s.cmd_ads,
        s.cmd_jump,
        s.cmd_reload,
        s.cmd_crouch,
        s.cmd_scroll,
        s.cmd_wswap,
        s.cmd_slowdown,
        s.cmd_reset,
        s.cmd_interact
    );
    let _ = write!(
        out,
        ",\"on_ground\":{},\"did_jump\":{},\"crouch_val\":{:.5},\"slide_timer\":{:.5},\"can_slide\":{},\"aim_val\":{:.5},\"weapon\":{},\"class_index\":{},\"hp\":{},\"god_mode\":{},\"noclip\":{},\"air_time\":{:.5}",
        s.on_ground,
        s.did_jump,
        s.crouch_val,
        s.slide_timer,
        s.can_slide,
        s.aim_val,
        s.weapon,
        s.class_index,
        s.hp,
        s.god_mode,
        s.noclip,
        s.air_time
    );
    out.push_str(",\"jump_event\":");
    if let Some(ref je) = s.jump_event {
        let _ = write!(
            out,
            "{{\"tick\":{},\"t_ms\":{},\"input_seq\":{},\"kind\":\"{}\",\"takeoff_y\":{:.5},\"vel_y_post\":{:.5},\"horiz_speed_pre\":{:.5},\"horiz_speed_post\":{:.5},\"crouch_val\":{:.5},\"ground_dwell_ms\":",
            je.tick,
            je.t_ms,
            je.input_seq,
            je.kind,
            je.takeoff_y,
            je.vel_y_post,
            je.horiz_speed_pre,
            je.horiz_speed_post,
            je.crouch_val
        );
        match je.ground_dwell_ms {
            Some(ms) => {
                let _ = write!(out, "{ms:.3}");
            }
            None => out.push_str("null"),
        }
        let _ = write!(out, ",\"slide_boost_recent\":{}}}", je.slide_boost_recent);
    } else {
        out.push_str("null");
    }
    out.push_str(",\"damage_events\":");
    push_damage_events(out, &s.damage_events);
    out.push_str(",\"events\":");
    push_damage_events(out, &s.damage_events);
    out.push('}');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack_input_mask_bits_match_schema() {
        assert_eq!(pack_input_mask(1, false, false, false, false, false, false, 0, 0, 0), INPUT_BIT_FORWARD);
        assert_eq!(pack_input_mask(5, false, false, false, false, false, false, 0, 0, 0), INPUT_BIT_BACKWARD);
        assert_eq!(
            pack_input_mask(0, false, false, false, false, false, false, 0, 0, 0),
            INPUT_BIT_FORWARD | INPUT_BIT_LEFT
        );
        assert_eq!(
            pack_input_mask(3, true, true, true, true, true, true, 1, 0, 1),
            INPUT_BIT_RIGHT
                | INPUT_BIT_JUMP
                | INPUT_BIT_CROUCH
                | INPUT_BIT_SHOOT
                | INPUT_BIT_SCOPE
                | INPUT_BIT_RELOAD
                | INPUT_BIT_INTERACT
                | INPUT_BIT_WEAPON_SWAP
                | INPUT_BIT_RESET
        );
    }

    #[test]
    fn mem10_rejects_zero_and_duplicate_input_seq() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = PathBuf::from(format!(
            "/var/tmp/krunk-data/mem10_test_{}_{nanos}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        let mut rec = HumanTraceRecorder::new(
            dir.clone(),
            "room-mem10",
            100,
            1,
            "server_auth",
            false,
        )
        .expect("create trace recorder");

        let mut p = PlayerSim::new(42, "human_test".into(), 0, [0.0, 0.0, 0.0]);
        p.alive = true;
        let pre = PreStepState::capture(&p);

        let send = |rec: &mut HumanTraceRecorder, p: &mut PlayerSim, seq: u32, tick: u64, t_ms: u64| {
            p.last_input_seq = seq;
            rec.record_input_step(
                tick,
                t_ms,
                60,
                20,
                16.67,
                "room-mem10",
                1,
                0,
                "Burg",
                "sess-42",
                p,
                &pre,
                1,
                false,
                false,
                false,
                false,
                false,
                0,
                0,
                0.0,
                0,
                false,
            );
        };

        // Replay 3 packets with seq == 0: must ALL be rejected (never fresh).
        send(&mut rec, &mut p, 0, 1, 100);
        send(&mut rec, &mut p, 0, 2, 116);
        send(&mut rec, &mut p, 0, 3, 132);
        assert_eq!(rec.dropped_samples(), 3, "all three seq=0 packets must be dropped");

        // Valid seq=1 accepted, duplicate seq=1 dropped.
        send(&mut rec, &mut p, 1, 4, 148);
        assert_eq!(rec.dropped_samples(), 3, "fresh seq=1 must be accepted");
        send(&mut rec, &mut p, 1, 5, 164);
        assert_eq!(rec.dropped_samples(), 4, "duplicate seq=1 must be dropped");

        // seq=0 after valid seq=1 must still be dropped and must not clobber last_seen_input_seq.
        send(&mut rec, &mut p, 0, 6, 180);
        assert_eq!(rec.dropped_samples(), 5, "seq=0 after seq=1 must be dropped");
        send(&mut rec, &mut p, 1, 7, 196);
        assert_eq!(
            rec.dropped_samples(),
            6,
            "duplicate seq=1 after rejected seq=0 must still be dropped"
        );

        // Fresh seq=2 accepted, duplicate seq=2 dropped.
        send(&mut rec, &mut p, 2, 8, 212);
        assert_eq!(rec.dropped_samples(), 6, "fresh seq=2 must be accepted");
        send(&mut rec, &mut p, 2, 9, 228);
        assert_eq!(rec.dropped_samples(), 7, "duplicate seq=2 must be dropped");

        // Round rotation resets per-player last_seen_input_seq, but seq=0 remains rejected.
        rec.rotate_round(2);
        send(&mut rec, &mut p, 0, 10, 244);
        assert_eq!(rec.dropped_samples(), 8, "seq=0 after rotate_round must be dropped");
        send(&mut rec, &mut p, 1, 11, 260);
        assert_eq!(rec.dropped_samples(), 8, "seq=1 after rotate_round must be accepted");

        rec.flush();
        drop(rec);
        let _ = fs::remove_dir_all(&dir);
    }
}
