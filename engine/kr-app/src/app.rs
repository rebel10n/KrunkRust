// Real playable winit + wgpu + cpal + kr-sim + kr-hud + kr-screens + kr-net Krunker.rs client.

use glam::Vec3;
use kr_assets::map_loader::{available_maps, load_custom_map_json, load_map_by_name, ArenaMap};
use kr_audio::synth::AudioSynth;
use kr_data::game_data::GameData;
use kr_entity::world_types::{GameMode, SimInput};
use kr_hud::overlay::build_hud_draw_list;
use kr_console::{DevConsole, ModAction, ModCommand};
use kr_hud::overlay::dom_hud::{paint_cmds_to_draw_list, UiDrawList};
use kr_ui::kr_document::KrUiDocument;
use kr_input::controller::InputController;
use kr_net::client::{seek_game, MatchmakerConfig, NetClient};
use kr_protocol::wire::{ClientPacket, ServerPacket};
use crate::session_login::{load_or_refresh_credential, save_credential};
use kr_render::KrRenderer;
use kr_screens::dom_screens::{build_lobby_draw_list, build_pause_draw_list};
use kr_sim::engine::SimEngine;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{DeviceEvent, DeviceId, ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{CursorGrabMode, Window, WindowId};

const FIXED_DT: f32 = 1.0 / 60.0;
const MAX_FRAME_DT: f32 = 0.033;

/// Parsed CLI configuration for `kr-app`.
#[derive(Debug, Clone)]
pub struct AppConfig {
    pub map: String,
    pub class: String,
    pub mode: GameMode,
    pub connect: Option<String>,
    /// Join the live 1:1 Krunker v10 wire (kr-live handshake `load` -> `en` -> `q`) for this gameId.
    pub live: Option<String>,
    pub matchmaker: Option<String>,
    pub assets: Option<PathBuf>,
    pub width: u32,
    pub height: u32,
    pub screenshot_dir: Option<PathBuf>,
    pub show_help: bool,
}

// ADAPTER wrapping IDA 0x2c20e0 (CLI config default for headless/interactive harness)
impl Default for AppConfig {
    // ADAPTER wrapping IDA 0x2c20e0
    fn default() -> Self {
        Self {
            map: "burg".to_string(),
            class: "Triggerman".to_string(),
            mode: GameMode::Ffa,
            connect: None,
            live: None,
            matchmaker: None,
            assets: None,
            width: 1280,
            height: 720,
            screenshot_dir: None,
            show_help: false,
        }
    }
}

impl AppConfig {
    // ADAPTER wrapping IDA 0x2c20e0, 0x7b0cc0
    pub fn parse_args<I>(args: I) -> Result<Self, String>
    where
        I: IntoIterator<Item = String>,
    {
        let mut cfg = Self::default();
        let mut iter = args.into_iter();
        // Skip binary name if present.
        let _ = iter.next();

        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "-h" | "--help" => {
                    cfg.show_help = true;
                    return Ok(cfg);
                }
                "--map" => {
                    cfg.map = iter
                        .next()
                        .ok_or_else(|| "missing value for --map".to_string())?;
                }
                "--class" => {
                    cfg.class = iter
                        .next()
                        .ok_or_else(|| "missing value for --class".to_string())?;
                }
                "--mode" => {
                    let raw = iter
                        .next()
                        .ok_or_else(|| "missing value for --mode".to_string())?;
                    cfg.mode = match raw.to_ascii_lowercase().as_str() {
                        "ffa" => GameMode::Ffa,
                        "tdm" => GameMode::Tdm,
                        _ => {
                            return Err(format!(
                                "invalid --mode value '{raw}' (expected 'ffa' or 'tdm')"
                            ))
                        }
                    };
                }
                "--connect" => {
                    cfg.connect = Some(
                        iter.next()
                            .ok_or_else(|| "missing value for --connect".to_string())?,
                    );
                }
                "--live" => {
                    cfg.live = Some(crate::live_join::DEFAULT_GAME_ID.to_string());
                }
                "--live-game-id" => {
                    cfg.live = Some(
                        iter.next()
                            .ok_or_else(|| "missing value for --live-game-id".to_string())?,
                    );
                }
                "--matchmaker" => {
                    cfg.matchmaker = Some(
                        iter.next()
                            .ok_or_else(|| "missing value for --matchmaker".to_string())?,
                    );
                }
                "--assets" => {
                    cfg.assets = Some(PathBuf::from(
                        iter.next()
                            .ok_or_else(|| "missing value for --assets".to_string())?,
                    ));
                }
                "--width" => {
                    let raw = iter
                        .next()
                        .ok_or_else(|| "missing value for --width".to_string())?;
                    cfg.width = raw
                        .parse::<u32>()
                        .map_err(|_| format!("invalid --width value: {raw}"))?
                        .max(320);
                }
                "--height" => {
                    let raw = iter
                        .next()
                        .ok_or_else(|| "missing value for --height".to_string())?;
                    cfg.height = raw
                        .parse::<u32>()
                        .map_err(|_| format!("invalid --height value: {raw}"))?
                        .max(200);
                }
                "--screenshot-dir" => {
                    cfg.screenshot_dir = Some(PathBuf::from(
                        iter.next()
                            .ok_or_else(|| "missing value for --screenshot-dir".to_string())?,
                    ));
                }
                other => {
                    return Err(format!("unknown argument: {other} (try --help)"));
                }
            }
        }

        Ok(cfg)
    }
}

// ADAPTER wrapping IDA 0x2c20e0 (CLI usage printer)
pub fn print_usage() {
    println!(
        "\
kr-app - Krunker.rs 3D client

USAGE:
  kr-app [OPTIONS]

OPTIONS:
  --map <name|path>        Built-in map (burg, sandstorm, littletown) or custom JSON [default: burg]
  --class <name|index>     Class name or index [default: Triggerman]
  --mode <ffa|tdm>         Game mode [default: ffa]
  --connect <ws_url>       Direct WebSocket multiplayer server URL
  --matchmaker <url>       Matchmaker base URL for /seek-game
  --assets <dir>           Override KRUNKER_ASSETS_DIR path
  --width <px>             Viewport width [default: 1280]
  --height <px>            Viewport height [default: 720]
  --screenshot-dir <dir>   Headless verification mode: render 4 PNG frames and exit
  -h, --help               Print this help message"
    );
}

// ADAPTER wrapping IDA 0xfd7110 (kr-data game data loader)
fn load_game_data(assets_override: Option<&Path>) -> Result<Arc<GameData>, String> {
    let data = match assets_override {
        Some(dir) => GameData::load_from_dir(dir),
        None => GameData::load_default(),
    }
    .map_err(|e| format!("failed to load Krunker game data: {e}"))?;
    Ok(Arc::new(data))
}

// ADAPTER wrapping IDA 0xfd60f0 (kr-assets map loader)
fn load_arena_map(spec: &str) -> Result<(ArenaMap, String), String> {
    let path = Path::new(spec);
    if path.is_file() || spec.ends_with(".json") {
        let json = fs::read_to_string(path)
            .map_err(|e| format!("failed to read custom map {}: {e}", path.display()))?;
        let map = load_custom_map_json(&json)
            .map_err(|e| format!("failed to parse custom map {}: {e}", path.display()))?;
        let name = map.name.clone();
        Ok((map, name))
    } else {
        let map = load_map_by_name(spec);
        let name = map.name.clone();
        Ok((map, name))
    }
}

// ADAPTER wrapping IDA 0x1036050 (class index lookup)
fn resolve_class_index(data: &GameData, spec: &str) -> usize {
    if let Ok(idx) = spec.parse::<usize>() {
        if idx < data.classes.len() {
            return idx;
        }
    }
    if let Some(cls) = data.class_by_name(spec) {
        return cls.id;
    }
    0
}

/// Pick the yaw direction with the longest unobstructed sightline from the player's eye
/// so headless verification frames show the real map courtyard rather than a nearby wall.
// ADAPTER wrapping IDA 0x100aa70 (headless verification camera aim helper)
fn open_lane_yaw(sim: &SimEngine) -> f32 {
    let local = sim.local_player();
    let eye = Vec3::new(local.pos.x, local.pos.y + local.eye_height, local.pos.z);
    let mut best_yaw = local.yaw;
    let mut best_dist = -1.0f32;
    let steps = 16;
    for i in 0..steps {
        let yaw = (i as f32) * std::f32::consts::TAU / (steps as f32);
        let dir = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
        let mut nearest = 400.0f32;
        for b in &sim.map().boxes {
            if !b.collidable {
                continue;
            }
            if let Some(t) = ray_aabb_dist(eye, dir, b.min, b.max) {
                if t > 0.5 && t < nearest {
                    nearest = t;
                }
            }
        }
        if nearest > best_dist {
            best_dist = nearest;
            best_yaw = yaw;
        }
    }
    best_yaw
}

// ADAPTER wrapping IDA 0x100aa70 (slab ray-AABB helper for headless camera)
fn ray_aabb_dist(origin: Vec3, dir: Vec3, bmin: Vec3, bmax: Vec3) -> Option<f32> {
    let mut tmin = 0.0f32;
    let mut tmax = 400.0f32;
    for axis in 0..3 {
        let o = origin[axis];
        let d = dir[axis];
        let min_v = bmin[axis];
        let max_v = bmax[axis];
        if d.abs() < 1e-6 {
            if o < min_v || o > max_v {
                return None;
            }
        } else {
            let inv = 1.0 / d;
            let mut t1 = (min_v - o) * inv;
            let mut t2 = (max_v - o) * inv;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return None;
            }
        }
    }
    Some(tmin)
}

/// Run headless offscreen verification mode, writing 4 real PNG screenshots and returning.
// ADAPTER wrapping IDA 0x2e0440, 0x2cd850 (headless PNG verification harness)
pub fn run_headless_screenshots(cfg: &AppConfig, out_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(out_dir)
        .map_err(|e| format!("failed to create screenshot dir {}: {e}", out_dir.display()))?;

    let data = load_game_data(cfg.assets.as_deref())?;
    let class_idx = resolve_class_index(&data, &cfg.class);
    let (map, map_name) = load_arena_map(&cfg.map)?;

    let mut sim = SimEngine::new(data, map, cfg.mode, 0, class_idx);
    let mut renderer = KrRenderer::new_headless(cfg.width, cfg.height)
        .map_err(|e| format!("failed to initialize headless KrRenderer: {e}"))?;

    let w = cfg.width as f32;
    let h = cfg.height as f32;

    // 1. 01_lobby.png: live 3D arena orbit camera + lobby overlay.
    for _ in 0..8 {
        sim.step(FIXED_DT, &SimInput::default());
    }
    let lobby_ui = build_lobby_draw_list(&sim, w, h, class_idx, &map_name);
    let rgba_lobby = renderer
        .render_frame_to_rgba8(&sim, &lobby_ui, true, 0.55)
        .map_err(|e| format!("render 01_lobby failed: {e}"))?;
    let p1 = out_dir.join("01_lobby.png");
    KrRenderer::save_png(&p1, cfg.width, cfg.height, &rgba_lobby)
        .map_err(|e| format!("save 01_lobby.png failed: {e}"))?;

    // 2. 02_spawn_3d.png: local player looking down the widest open lane + HUD.
    let spawn_yaw = open_lane_yaw(&sim);
    for _ in 0..30 {
        let input = SimInput {
            yaw: spawn_yaw,
            pitch: 0.0,
            ..SimInput::default()
        };
        sim.step(FIXED_DT, &input);
    }
    let spawn_ui = build_hud_draw_list(&sim, w, h, 60.0, false);
    let rgba_spawn = renderer
        .render_frame_to_rgba8(&sim, &spawn_ui, false, 0.0)
        .map_err(|e| format!("render 02_spawn_3d failed: {e}"))?;
    let p2 = out_dir.join("02_spawn_3d.png");
    KrRenderer::save_png(&p2, cfg.width, cfg.height, &rgba_spawn)
        .map_err(|e| format!("save 02_spawn_3d.png failed: {e}"))?;

    // 3. 03_ads_combat.png: slide/advance forward down the spawn lane, ADS, and fire with active tracer/muzzle flash.
    for tick in 0..36 {
        let input = SimInput {
            forward: if tick < 18 { 1.0 } else { 0.0 },
            right: if (8..18).contains(&tick) { 0.35 } else { 0.0 },
            yaw: spawn_yaw,
            pitch: 0.0,
            jump: tick == 4,
            crouch: (10..18).contains(&tick),
            aim: tick >= 14,
            shoot: tick >= 28,
            ..SimInput::default()
        };
        sim.step(FIXED_DT, &input);
    }
    let ads_ui = build_hud_draw_list(&sim, w, h, 60.0, false);
    let rgba_ads = renderer
        .render_frame_to_rgba8(&sim, &ads_ui, false, 0.0)
        .map_err(|e| format!("render 03_ads_combat failed: {e}"))?;
    let p3 = out_dir.join("03_ads_combat.png");
    KrRenderer::save_png(&p3, cfg.width, cfg.height, &rgba_ads)
        .map_err(|e| format!("save 03_ads_combat.png failed: {e}"))?;

    // 4. 04_scoreboard.png: TAB scoreboard modal over live 3D view.
    let board_ui = build_hud_draw_list(&sim, w, h, 60.0, true);
    let rgba_board = renderer
        .render_frame_to_rgba8(&sim, &board_ui, false, 0.0)
        .map_err(|e| format!("render 04_scoreboard failed: {e}"))?;
    let p4 = out_dir.join("04_scoreboard.png");
    KrRenderer::save_png(&p4, cfg.width, cfg.height, &rgba_board)
        .map_err(|e| format!("save 04_scoreboard.png failed: {e}"))?;

    for path in [&p1, &p2, &p3, &p4] {
        let bytes = fs::metadata(path).map(|m| m.len()).unwrap_or(0);
        println!("wrote {} ({} bytes)", path.display(), bytes);
    }

    Ok(())
}

/// Sync the console DOM and show the input-row state (active caret vs hint).
fn console_sync(console: &DevConsole, doc: &mut KrUiDocument, active: bool) {
    console.sync_dom(doc);
    let row = if active {
        format!("> {}_", console.input_buffer)
    } else {
        "[Enter] type, [` / F10] close".to_string()
    };
    doc.set_id_text(kr_console::console::CONSOLE_INPUT_ID, row);
}

/// One buffered remote `k` sample (arrival time in seconds since app start, radians).
#[derive(Debug, Clone, Copy)]
struct RemoteSample {
    t: f64,
    pos: Vec3,
    vel: Vec3,
    yaw: f32,
    pitch: f32,
    health: f32,
}

/// Shortest-arc angle lerp exactly as shipped `sub_1013960` does for remote yaw/pitch:
/// `if |a-b| > PI { if b <= a { b += 2PI } else { a += 2PI } }`, `r = (b-a)*t + a`, then
/// `if 0 <= r <= 2PI { r } else { fmod(r, 2PI) }` (`sub_1FA2670` is the fmod wrapper, so a
/// negative result keeps its sign: Rust `%` on f64 is fmod).
fn interp_angle(a: f64, b: f64, t: f64) -> f64 {
    use std::f64::consts::{PI, TAU};
    let (mut a, mut b) = (a, b);
    if (a - b).abs() > PI {
        if b <= a {
            b += TAU;
        } else {
            a += TAU;
        }
    }
    let r = (b - a) * t + a;
    if (0.0..=TAU).contains(&r) {
        r
    } else {
        r % TAU
    }
}

/// Shipped client sends yaw wrapped to (-2pi, 2pi) (`xDr % Math.PI2`, krunker `controls.js`;
/// server twin `player_wrap_yaw`, KrunkNative `shared/src/player.c:2220`): `fmod` keeps the sign of
/// the dividend (Rust `%` on f64 does the same), a non-finite yaw becomes 0.0.
fn wrap_yaw_send(yaw: f64) -> f64 {
    if !yaw.is_finite() {
        return 0.0;
    }
    yaw % std::f64::consts::TAU
}

/// Local input published to the live wire thread (20 Hz `"q"` window source).
#[derive(Debug, Clone, Copy, Default)]
struct LiveInput {
    yaw: f32,
    pitch: f32,
    forward: f32,
    right: f32,
    shoot: bool,
    aim: bool,
    jump: bool,
    reload: bool,
    crouch: bool,
}

enum LiveMsg {
    Joined { c2s: Vec<String>, s2c: Vec<String> },
    Map { index: u32 },
    Players {
        self_sid: Option<u32>,
        players: Vec<kr_live::PlayerState>,
        send_frequency: Option<u32>,
    },
    Failed(String),
}

struct LiveLink {
    rx: std::sync::mpsc::Receiver<LiveMsg>,
    input: Arc<std::sync::Mutex<LiveInput>>,
    stop: Arc<std::sync::atomic::AtomicBool>,
    handle: Option<std::thread::JoinHandle<()>>,
    cmd_tx: std::sync::mpsc::Sender<String>,
}

impl Drop for LiveLink {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
        // The wire thread may be blocked in a socket read; detach instead of joining.
        let _ = self.handle.take();
    }
}

/// Krunker `input[4]` movDirs index from (forward, right) axes: our m = 0 forward clockwise,
/// wire value (m + 1) % 8, -1 idle (krunker_link.c:13, :3451).
fn live_move_dir(forward: f32, right: f32) -> i64 {
    let f = if forward > 0.1 { 1 } else if forward < -0.1 { -1 } else { 0 };
    let r = if right > 0.1 { 1 } else if right < -0.1 { -1 } else { 0 };
    let m: i64 = match (f, r) {
        (1, 0) => 0,
        (1, 1) => 1,
        (0, 1) => 2,
        (-1, 1) => 3,
        (-1, 0) => 4,
        (-1, -1) => 5,
        (0, -1) => 6,
        (1, -1) => 7,
        _ => return -1,
    };
    (m + 1) % 8
}

/// Spawns the 1:1 wire thread: matchmaker token -> coordinator WSS -> `load` -> `en` ->
/// 20 Hz `"q"` windows, decoding `"k"` player updates (kr-live `MatchClient`).
/// Automatically reconnects on transient transport drops (including abnormal 1006 closures
/// caused by proxy restarts) using `crash_recovery::ReconnectBackoff`, re-joining the same
/// `game_id` and setting `resync = true` on the first post-reconnect `"q"` frame.
/// Application-level rejections terminate immediately so the disconnect modal is shown.
fn spawn_live_link(game_id: String, class_index: u8) -> LiveLink {
    use crate::crash_recovery::{
        ReconnectBackoff, RECONNECT_BASE_DELAY_MS, RECONNECT_MAX_ATTEMPTS,
    };
    use crate::live_join::{
        connect_and_join_live, connect_and_join_live_with_retry, is_transient_ws_error,
        InputWindowEncoder, UiLoadoutState, DEFAULT_COORDINATOR_WS_BASE,
        DEFAULT_MATCHMAKER_BASE, INPUT_INTERVAL_MS,
    };
    use kr_live::{C2sPacketId, MatchEvent};
    use std::sync::atomic::Ordering;
    use std::time::Duration;
    let (tx, rx) = std::sync::mpsc::channel();
    let (cmd_tx, cmd_rx) = std::sync::mpsc::channel::<String>();
    let input = Arc::new(std::sync::Mutex::new(LiveInput::default()));
    let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let (input_t, stop_t) = (Arc::clone(&input), Arc::clone(&stop));
    let handle = std::thread::spawn(move || {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(1);
        let key = format!(
            "{:08x}-{:04x}-4{:03x}-8{:03x}-{:012x}",
            (nanos & 0xffff_ffff) as u32,
            ((nanos >> 32) & 0xffff) as u16,
            ((nanos >> 48) & 0xfff) as u16,
            ((nanos >> 60) & 0xfff) as u16,
            ((nanos >> 72) & 0xffff_ffff_ffff) as u64
        );
        let loadout = UiLoadoutState {
            class_index,
            ..UiLoadoutState::default()
        };
        let (mut client, c2s, s2c) = match connect_and_join_live_with_retry(
            DEFAULT_MATCHMAKER_BASE,
            DEFAULT_COORDINATOR_WS_BASE,
            &game_id,
            &key,
            &loadout,
            RECONNECT_MAX_ATTEMPTS,
            RECONNECT_BASE_DELAY_MS,
            "initial join",
        ) {
            Ok(v) => v,
            Err(e) => {
                let _ = tx.send(LiveMsg::Failed(e));
                return;
            }
        };
        let _ = tx.send(LiveMsg::Joined { c2s, s2c });
        if let Some(i) = client.state().map_index {
            let _ = tx.send(LiveMsg::Map { index: i });
        }
        let mut enc = InputWindowEncoder::default();
        let mut resync = false;
        let mut errs = 0u32;
        let mut backoff = ReconnectBackoff::default();
        let mut last_q = std::time::Instant::now() - Duration::from_millis(INPUT_INTERVAL_MS);
        while !stop_t.load(Ordering::SeqCst) {
            let mut drop_reason: Option<String> = None;
            while let Ok(m) = cmd_rx.try_recv() {
                if let Err(e) = client.send_chat(&m) {
                    let msg = format!("send chat failed: {e}");
                    if is_transient_ws_error(&msg) {
                        drop_reason = Some(msg);
                        break;
                    }
                    let _ = tx.send(LiveMsg::Failed(msg));
                }
            }
            if drop_reason.is_none()
                && last_q.elapsed() >= Duration::from_millis(INPUT_INTERVAL_MS)
            {
                let inp = input_t.lock().map(|g| *g).unwrap_or_default();
                let args = enc.encode_single_frame_with_resync(
                    resync,
                    INPUT_INTERVAL_MS as u32,
                    f64::from(inp.pitch),
                    wrap_yaw_send(f64::from(inp.yaw)),
                    live_move_dir(inp.forward, inp.right),
                    inp.shoot,
                    inp.aim,
                    inp.jump,
                    inp.reload,
                    inp.crouch,
                );
                resync = false;
                last_q = std::time::Instant::now();
                if let Err(e) = client.send_packet(&C2sPacketId::Input, &args) {
                    drop_reason = Some(format!("send q failed: {e}"));
                }
            }
            if drop_reason.is_none() {
                match client.poll_once() {
                    Ok(MatchEvent::SocketPing) => {
                        let _ = client.send_ping_reply();
                    }
                    Ok(MatchEvent::SelfSynced { input_sn, .. }) => {
                        let _ = client.send_sync_pong(input_sn);
                    }
                    Ok(MatchEvent::SyncFailed { .. }) => resync = true,
                    Ok(MatchEvent::InitGame { map_index: Some(i), .. }) => {
                        let _ = tx.send(LiveMsg::Map { index: i });
                    }
                    Ok(MatchEvent::PlayersUpdated { send_frequency, .. }) => {
                        errs = 0;
                        let st = client.state();
                        let _ = tx.send(LiveMsg::Players {
                            self_sid: st.self_sid,
                            players: st.players.values().cloned().collect(),
                            send_frequency,
                        });
                    }
                    Ok(MatchEvent::Disconnected { reason }) => {
                        drop_reason = Some(format!("disconnected: {reason}"));
                    }
                    Ok(_) => {}
                    Err(e) => {
                        errs += 1;
                        if errs >= 3 {
                            drop_reason = Some(format!("poll failed x3: {e}"));
                        }
                    }
                }
            }
            if let Some(reason) = drop_reason {
                let _ = client.close();
                if !is_transient_ws_error(&reason) {
                    let _ = tx.send(LiveMsg::Failed(reason));
                    return;
                }
                eprintln!(
                    "live: transient drop ({reason}); attempting reconnect to {game_id}"
                );
                let mut reconnected = false;
                while !stop_t.load(Ordering::SeqCst) {
                    if backoff.attempts >= RECONNECT_MAX_ATTEMPTS {
                        break;
                    }
                    let Some(delay_ms) = backoff.next_delay_ms() else {
                        break;
                    };
                    eprintln!(
                        "live: reconnect attempt {}/{RECONNECT_MAX_ATTEMPTS} in {delay_ms}ms",
                        backoff.attempts
                    );
                    let mut slept = 0u64;
                    while slept < delay_ms && !stop_t.load(Ordering::SeqCst) {
                        let step = (delay_ms - slept).min(100);
                        std::thread::sleep(Duration::from_millis(step));
                        slept += step;
                    }
                    if stop_t.load(Ordering::SeqCst) {
                        return;
                    }
                    match connect_and_join_live(
                        DEFAULT_MATCHMAKER_BASE,
                        DEFAULT_COORDINATOR_WS_BASE,
                        &game_id,
                        &key,
                        &loadout,
                    ) {
                        Ok((new_client, c2s, s2c)) => {
                            backoff.reset();
                            client = new_client;
                            resync = true;
                            errs = 0;
                            last_q = std::time::Instant::now()
                                - Duration::from_millis(INPUT_INTERVAL_MS);
                            eprintln!("live: reconnected to {game_id} (resync=true)");
                            let _ = tx.send(LiveMsg::Joined { c2s, s2c });
                            if let Some(i) = client.state().map_index {
                                let _ = tx.send(LiveMsg::Map { index: i });
                            }
                            reconnected = true;
                            break;
                        }
                        Err(re) => {
                            if !is_transient_ws_error(&re) {
                                let _ = tx.send(LiveMsg::Failed(re));
                                return;
                            }
                            eprintln!("live: reconnect attempt failed: {re}");
                        }
                    }
                }
                if !reconnected {
                    let _ = tx.send(LiveMsg::Failed(reason));
                    return;
                }
            }
        }
        let _ = client.close();
    });
    LiveLink {
        rx,
        input,
        stop,
        handle: Some(handle),
        cmd_tx,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AppScreen {
    Lobby,
    Playing,
    Paused,
}

/// Render and accept input for the dev console on `Lobby` and `Playing`.
/// On `Paused`, hiding it keeps the pause modal unobstructed while preserving
/// `console.open` for when play resumes.
fn console_visible_on_screen(console_open: bool, screen: AppScreen) -> bool {
    console_open && matches!(screen, AppScreen::Lobby | AppScreen::Playing)
}

/// Compute `(left, top, width, height)` for `#krDevConsole` on the active screen.
/// - `Playing`: left-docked below the top-left HUD cluster and above the bottom-left
///   class/HP card (`0.68 * h` clears measured tops 593 @720p and 473 @600p).
/// - `Lobby`: top-right region below the 34px top bar, right of the centered logo
///   and `CLICK TO PLAY` label, and above the bottom-right match button stack.
fn console_layout_rect(screen: AppScreen, w: f32, h: f32) -> (f32, f32, f32, f32) {
    match screen {
        AppScreen::Lobby => {
            let logo_h = (h * 0.145).clamp(76.0, 124.0);
            let logo_w = logo_h * (840.0 / 400.0);
            let logo_right = w * 0.5 + logo_w * 0.5;
            let left = (logo_right + 16.0).ceil();
            let top = 46.0;
            let width = (w - left - 12.0).clamp(240.0, 540.0);
            let height = (h - 320.0 - top).clamp(120.0, 280.0);
            (left, top, width, height)
        }
        AppScreen::Playing | AppScreen::Paused => {
            let height = (h * 0.68 - 210.0 - 6.0).clamp(120.0, 280.0);
            (12.0, 210.0, 540.0, height)
        }
    }
}

fn apply_console_layout_style(
    doc: &mut KrUiDocument,
    screen: AppScreen,
    w: f32,
    h: f32,
) -> (f32, f32, f32, f32) {
    let rect = console_layout_rect(screen, w, h);
    if let Some(root) = doc.doc.by_id(kr_console::console::CONSOLE_ROOT_ID) {
        doc.doc.set_style(root, "left", &format!("{:.0}px", rect.0));
        doc.doc.set_style(root, "top", &format!("{:.0}px", rect.1));
        doc.doc.set_style(root, "width", &format!("{:.0}px", rect.2));
        doc.doc.set_style(root, "height", &format!("{:.0}px", rect.3));
    }
    rect
}

fn keycode_to_dom_code(code: KeyCode) -> Option<&'static str> {
    Some(match code {
        KeyCode::Backquote => "Backquote",
        KeyCode::Escape => "Escape",
        KeyCode::Space => "Space",
        KeyCode::Enter => "Enter",
        KeyCode::Tab => "Tab",
        KeyCode::Backspace => "Backspace",
        KeyCode::Minus => "Minus",
        KeyCode::Equal => "Equal",
        KeyCode::BracketLeft => "BracketLeft",
        KeyCode::BracketRight => "BracketRight",
        KeyCode::Backslash => "Backslash",
        KeyCode::Semicolon => "Semicolon",
        KeyCode::Quote => "Quote",
        KeyCode::Comma => "Comma",
        KeyCode::Period => "Period",
        KeyCode::Slash => "Slash",
        KeyCode::ArrowUp => "ArrowUp",
        KeyCode::ArrowDown => "ArrowDown",
        KeyCode::ArrowLeft => "ArrowLeft",
        KeyCode::ArrowRight => "ArrowRight",
        KeyCode::ShiftLeft => "ShiftLeft",
        KeyCode::ShiftRight => "ShiftRight",
        KeyCode::ControlLeft => "ControlLeft",
        KeyCode::ControlRight => "ControlRight",
        KeyCode::AltLeft => "AltLeft",
        KeyCode::AltRight => "AltRight",
        KeyCode::KeyA => "KeyA",
        KeyCode::KeyB => "KeyB",
        KeyCode::KeyC => "KeyC",
        KeyCode::KeyD => "KeyD",
        KeyCode::KeyE => "KeyE",
        KeyCode::KeyF => "KeyF",
        KeyCode::KeyG => "KeyG",
        KeyCode::KeyH => "KeyH",
        KeyCode::KeyI => "KeyI",
        KeyCode::KeyJ => "KeyJ",
        KeyCode::KeyK => "KeyK",
        KeyCode::KeyL => "KeyL",
        KeyCode::KeyM => "KeyM",
        KeyCode::KeyN => "KeyN",
        KeyCode::KeyO => "KeyO",
        KeyCode::KeyP => "KeyP",
        KeyCode::KeyQ => "KeyQ",
        KeyCode::KeyR => "KeyR",
        KeyCode::KeyS => "KeyS",
        KeyCode::KeyT => "KeyT",
        KeyCode::KeyU => "KeyU",
        KeyCode::KeyV => "KeyV",
        KeyCode::KeyW => "KeyW",
        KeyCode::KeyX => "KeyX",
        KeyCode::KeyY => "KeyY",
        KeyCode::KeyZ => "KeyZ",
        KeyCode::Digit0 => "Digit0",
        KeyCode::Digit1 => "Digit1",
        KeyCode::Digit2 => "Digit2",
        KeyCode::Digit3 => "Digit3",
        KeyCode::Digit4 => "Digit4",
        KeyCode::Digit5 => "Digit5",
        KeyCode::Digit6 => "Digit6",
        KeyCode::Digit7 => "Digit7",
        KeyCode::Digit8 => "Digit8",
        KeyCode::Digit9 => "Digit9",
        KeyCode::F1 => "F1",
        KeyCode::F2 => "F2",
        KeyCode::F3 => "F3",
        KeyCode::F4 => "F4",
        KeyCode::F5 => "F5",
        KeyCode::F6 => "F6",
        KeyCode::F7 => "F7",
        KeyCode::F8 => "F8",
        KeyCode::F9 => "F9",
        KeyCode::F10 => "F10",
        KeyCode::F11 => "F11",
        KeyCode::F12 => "F12",
        _ => return None,
    })
}

fn key_event_dom_code(
    physical_key: PhysicalKey,
    logical_key: &winit::keyboard::Key,
) -> Option<&'static str> {
    if let PhysicalKey::Code(code) = physical_key {
        if let Some(dom) = keycode_to_dom_code(code) {
            return Some(dom);
        }
    }
    match logical_key {
        winit::keyboard::Key::Character(s) if s == "`" || s == "~" => Some("Backquote"),
        winit::keyboard::Key::Named(winit::keyboard::NamedKey::F8) => Some("F8"),
        winit::keyboard::Key::Named(winit::keyboard::NamedKey::F10) => Some("F10"),
        winit::keyboard::Key::Named(winit::keyboard::NamedKey::Escape) => Some("Escape"),
        _ => None,
    }
}

fn is_console_toggle_key(
    state: ElementState,
    repeat: bool,
    physical_key: PhysicalKey,
    logical_key: &winit::keyboard::Key,
) -> bool {
    if state != ElementState::Pressed || repeat {
        return false;
    }
    matches!(
        physical_key,
        PhysicalKey::Code(KeyCode::Backquote) | PhysicalKey::Code(KeyCode::F10)
    ) || matches!(
        logical_key,
        winit::keyboard::Key::Character(s) if s == "`" || s == "~"
    ) || matches!(
        logical_key,
        winit::keyboard::Key::Named(winit::keyboard::NamedKey::F10)
    )
}

struct InteractiveApp {
    cfg: AppConfig,
    sim: SimEngine,
    selected_class: usize,
    selected_map: String,
    screen: AppScreen,
    input: InputController,
    audio: AudioSynth,
    net: Option<NetClient>,
    net_seq: u32,
    live: Option<LiveLink>,
    ui_doc: Option<KrUiDocument>,
    console_active: bool,
    console: DevConsole,
    console_ui: Option<(u32, u32, AppScreen, UiDrawList)>,
    live_k_count: u64,
    remote_snf_hz: f64,
    remote_buf: std::collections::HashMap<u32, std::collections::VecDeque<RemoteSample>>,
    clock0: Instant,
    fps_frames: u32,
    fps_t0: Instant,
    window: Option<Arc<Window>>,
    renderer: Option<KrRenderer>,
    gpu_recovery: crate::crash_recovery::WgpuRecoveryState,
    lobby_angle: f32,
    last_frame: Instant,
    accumulator: f32,
    fps_smooth: f32,
    last_player_y: f32,
    fatal_error: Option<String>,
}

impl InteractiveApp {
    // ADAPTER wrapping IDA 0x5c6690 (interactive Play bootstrap)
    fn new(cfg: AppConfig) -> Result<Self, String> {
        let data = load_game_data(cfg.assets.as_deref())?;
        let selected_class = resolve_class_index(&data, &cfg.class);
        let (map, selected_map) = load_arena_map(&cfg.map)?;
        let sim = SimEngine::new(data, map, cfg.mode, 0, selected_class);

        // Fast login: reuse the cached anonymous identity when one is on disk, so the
        // server hands back the same account and the client can resume the player slot
        // it left. The credential is written back after the login round trip.
        let (access_token, credential) =
            load_or_refresh_credential(cfg.matchmaker.as_deref());
        let mut net = if let Some(ref ws_url) = cfg.connect {
            Some(NetClient::connect(ws_url.clone()))
        } else if let Some(ref mm_url) = cfg.matchmaker {
            let map_hint = kr_assets::map_loader::official_map_index(&selected_map)
                .filter(|&idx| idx != 0)
                .map(|idx| idx.to_string());
            let mm_cfg = MatchmakerConfig {
                base_url: mm_url.clone(),
                map: map_hint,
                ..Default::default()
            };
            match seek_game(&mm_cfg) {
                Ok(resp) => Some(NetClient::connect_seek_response_with_token(
                    &resp,
                    access_token.as_deref(),
                )),
                Err(err) => {
                    eprintln!("matchmaker seek-game failed ({mm_url}): {err}; continuing offline");
                    None
                }
            }
        } else {
            None
        };

        if let Some(cred) = credential {
            if let Err(err) = save_credential(&cred) {
                eprintln!("session cache write failed: {err}");
            }
        }

        if let Some(ref mut client) = net {
            let _ = client.send(ClientPacket::Spawn {
                class_index: selected_class as u8,
                name: "Player".to_string(),
            });
        }

        let mut ui_doc = KrUiDocument::load_default().ok();
        let mut console = DevConsole::new();
        match ui_doc.as_mut() {
            Some(doc) => {
                if let Err(e) = console.mount(doc) {
                    eprintln!("console: mount failed: {e}");
                } else {
                    // Same isolation as the kr-hud console PNG test: paint only #uiBase.
                    for id in [
                        "loadingBg1", "loadingBg", "errorNotification", "aHider", "consentBlock",
                        "infoHider", "purchaseHolder", "purchaseResponse", "menuHolder",
                        "menuPopHider", "menuWindowHider", "endUI", "aimRecticle", "aimDot",
                        "chatUIHolder", "blockerDiv", "jumpSIMG", "jumpSVIDHolder", "spectateUI",
                        "gameUI", "chargeModal", "mobileUI",
                    ] {
                        doc.set_id_style(id, "display", "none");
                    }
                    doc.set_id_style("uiBase", "display", "block");
                    let _ = console.mods.mount_settings(doc);
                    console.open = false;
                    console_sync(&console, doc, false);
                    eprintln!("console: mounted on #uiBase (Backquote/F10 toggles, B bhop, F8 cycle)");
                }
            }
            None => eprintln!("console: body.html KrUiDocument failed to load"),
        }
        let live = cfg
            .live
            .clone()
            .map(|id| spawn_live_link(id, selected_class as u8));
        let mut input = InputController::new();
        let local = sim.local_player();
        let last_player_y = local.pos.y;
        input.set_look(local.yaw, local.pitch);

        Ok(Self {
            cfg,
            sim,
            selected_class,
            selected_map,
            screen: AppScreen::Lobby,
            input,
            audio: AudioSynth::new(),
            net,
            net_seq: 0,
            live,
            ui_doc,
            console_active: false,
            console,
            console_ui: None,
            live_k_count: 0,
            remote_snf_hz: 10.0,
            remote_buf: Default::default(),
            clock0: Instant::now(),
            fps_frames: 0,
            fps_t0: Instant::now(),
            window: None,
            renderer: None,
            gpu_recovery: crate::crash_recovery::WgpuRecoveryState::default(),
            lobby_angle: 0.4,
            last_frame: Instant::now(),
            accumulator: 0.0,
            fps_smooth: 60.0,
            last_player_y,
            fatal_error: None,
        })
    }

    /// Execute any pending client-side mod commands queued by `DevConsole::submit`.
    fn apply_pending_mod_actions(&mut self) {
        let actions: Vec<ModCommand> = std::mem::take(&mut self.console.pending_mod_actions);
        for action in actions {
            match action {
                ModCommand::CycleMap => {
                    self.cycle_map();
                }
                ModCommand::ChangeMap(name) => match load_arena_map(&name) {
                    Ok((map, resolved_name)) => {
                        self.selected_map = resolved_name;
                        self.sim.set_map(map);
                        let local = self.sim.local_player();
                        self.last_player_y = local.pos.y;
                        self.input.set_look(local.yaw, local.pitch);
                    }
                    Err(err) => {
                        self.console.log(
                            kr_console::console::ConsoleLogLevel::Warn,
                            format!("map '{name}' failed: {err}"),
                        );
                    }
                },
                ModCommand::Reconnect => {
                    if let Some(id) = self.cfg.live.clone() {
                        self.live = Some(spawn_live_link(id, self.selected_class as u8));
                    } else if let Some(ref ws_url) = self.cfg.connect {
                        self.net = Some(NetClient::connect(ws_url.clone()));
                    } else if let Ok((map, resolved_name)) = load_arena_map(&self.selected_map) {
                        self.selected_map = resolved_name;
                        self.sim.set_map(map);
                        let local = self.sim.local_player();
                        self.last_player_y = local.pos.y;
                        self.input.set_look(local.yaw, local.pitch);
                    }
                }
                ModCommand::ResolutionScaleMillis(_)
                | ModCommand::Shadows(_)
                | ModCommand::ShowFps(_)
                | ModCommand::Bhop(_)
                | ModCommand::Bind { .. }
                | ModCommand::Unbind { .. } => {}
            }
        }
    }

    /// Keyboard input while the dev console is open: typed text, Backspace, Up/Down history,
    /// Enter runs the line through the real `kr-console` registry (`DevConsole::submit`).
    fn console_key(&mut self, key_ev: &winit::event::KeyEvent) {
        use winit::keyboard::{Key, NamedKey};
        if key_ev.state != ElementState::Pressed {
            return;
        }
        let Some(doc) = self.ui_doc.as_mut() else {
            return;
        };
        // Explicit capture: while the console is open but not ACTIVE, keys go to the game.
        // Enter activates the input row, Escape releases it.
        if !self.console_active {
            if matches!(&key_ev.logical_key, Key::Named(NamedKey::Enter)) {
                self.console_active = true;
                self.input.clear_keys();
                console_sync(&self.console, doc, true);
                self.console_ui = None;
            }
            return;
        }
        if matches!(&key_ev.logical_key, Key::Named(NamedKey::Escape)) {
            self.console_active = false;
            console_sync(&self.console, doc, false);
            self.console_ui = None;
            return;
        }
        match &key_ev.logical_key {
            Key::Named(NamedKey::Tab) => {
                if self.console.apply_tab_completion().is_some() {
                    console_sync(&self.console, doc, true);
                }
            }
            Key::Named(NamedKey::Enter) => {
                let line = std::mem::take(&mut self.console.input_buffer);
                if self.console.handle_chat_command(&line, doc) {
                    self.apply_pending_mod_actions();
                    if let Some(doc2) = self.ui_doc.as_mut() {
                        console_sync(&self.console, doc2, true);
                    }
                    self.console_ui = None;
                    return;
                }
                let outcome = self.console.submit(&line, doc);
                use kr_console::commands::CommandOutcome;
                // The registry only prints for local commands. Say plainly what this client
                // does with the rest instead of pretending.
                match outcome {
                    CommandOutcome::ServerAction { command, args } => {
                        // Slash commands are chat (`ct`) in the shipped client: forward them
                        // over the live wire. Dev-tools commands need the `_0` RPC, which the
                        // tree has no schema or server handler for, so they stay NOT EXECUTED.
                        let sent = command.starts_with('/')
                            && self.live.as_ref().is_some_and(|l| {
                                l.cmd_tx
                                    .send(format!("{command} {}", args.join(" ")).trim().to_string())
                                    .is_ok()
                            });
                        if sent {
                            self.console.log(
                                kr_console::console::ConsoleLogLevel::Server,
                                format!("{command}: sent as chat (ct) over the live kr-live wire"),
                            );
                        } else {
                            self.console.log(
                                kr_console::console::ConsoleLogLevel::Warn,
                                format!("{command}: NOT EXECUTED (no dev-tools RPC `_0` schema/handler in this tree{})",
                                    if command.starts_with('/') { "; slash commands need --live" } else { "" }),
                            );
                        }
                    }
                    CommandOutcome::ClientToggle { key, .. } => {
                        self.console.log(
                            kr_console::console::ConsoleLogLevel::Warn,
                            format!("{key}: flag recorded only, no renderer hook in kr-app yet"),
                        );
                    }
                    _ => {}
                }
                self.apply_pending_mod_actions();
                if let Some(doc2) = self.ui_doc.as_mut() {
                    console_sync(&self.console, doc2, true);
                }
                // Echo the console log to stderr so output is capturable (the DOM log pane
                // currently renders only one line, a kr-ui layout defect).
                let n = self.console.logs.len();
                for l in &self.console.logs[n.saturating_sub(4)..] {
                    eprintln!("console[{:?}]: {}", l.level, l.text);
                }
                eprintln!("console: ---");
            }
            Key::Named(NamedKey::Backspace) => {
                self.console.input_buffer.pop();
                self.console.reset_tab_completion();
                console_sync(&self.console, doc, true);
            }
            Key::Named(NamedKey::ArrowUp) => {
                if let Some(h) = self.console.history.prev() {
                    self.console.input_buffer = h.to_string();
                    self.console.reset_tab_completion();
                    console_sync(&self.console, doc, true);
                }
            }
            Key::Named(NamedKey::ArrowDown) => {
                self.console.input_buffer = self.console.history.next().unwrap_or("").to_string();
                self.console.reset_tab_completion();
                console_sync(&self.console, doc, true);
            }
            _ => {
                if let Some(text) = &key_ev.text {
                    let printable: String = text.chars().filter(|c| !c.is_control()).collect();
                    if !printable.is_empty() {
                        self.console.input_buffer.push_str(&printable);
                        self.console.reset_tab_completion();
                        console_sync(&self.console, doc, true);
                    }
                }
            }
        }
        self.console_ui = None;
    }

    /// Remote-player interpolation, mirroring shipped `sub_1013960` (lines 1060-1125 of
    /// `0x1013960_kr_sim_game_client_sub_1013960.c`): render time = now - 1000/updateRate (one
    /// `k` interval, 20 Hz => 50 ms); drop buffered samples while render_t >= buf[1].t; when
    /// buf[0].t <= render_t <= buf[1].t lerp position by t = (render_t - t0)/(t1 - t0) and
    /// yaw/pitch with the shortest-arc rule in `interp_angle`; otherwise leave the previous value.
    fn step_remote_interp(&mut self) {
        let snf = self.remote_snf_hz.max(1.0);
        let render_t = self.clock0.elapsed().as_secs_f64() - 1.0 / snf;
        for (sid, buf) in self.remote_buf.iter_mut() {
            while buf.len() > 2 && render_t >= buf[1].t {
                buf.pop_front();
            }
            if buf.len() < 2 {
                continue;
            }
            let (a, b) = (buf[0], buf[1]);
            if !(render_t >= a.t && b.t >= render_t) || b.t <= a.t {
                continue;
            }
            let t = (render_t - a.t) / (b.t - a.t);
            let pos = a.pos + (b.pos - a.pos) * t as f32;
            let yaw = interp_angle(f64::from(a.yaw), f64::from(b.yaw), t);
            let pitch = interp_angle(f64::from(a.pitch), f64::from(b.pitch), t);
            self.sim
                .apply_network_state(*sid, pos, b.vel, yaw as f32, pitch as f32, b.health);
        }
    }

    /// Publishes local input to the live wire thread and applies decoded `"k"` states.
    fn sync_live(&mut self, sim_input: &SimInput) {
        let Some(ref live) = self.live else {
            return;
        };
        if let Ok(mut g) = live.input.lock() {
            *g = LiveInput {
                yaw: sim_input.yaw,
                pitch: sim_input.pitch,
                forward: sim_input.forward,
                right: sim_input.right,
                shoot: sim_input.shoot,
                aim: sim_input.aim,
                jump: sim_input.jump,
                reload: sim_input.reload,
                crouch: sim_input.crouch,
            };
        }
        while let Ok(msg) = live.rx.try_recv() {
            match msg {
                LiveMsg::Joined { c2s, s2c } => {
                    eprintln!("live: joined c2s={c2s:?} s2c={s2c:?}");
                }
                LiveMsg::Map { index } => {
                    let stem = kr_assets::map_loader::official_map_stem(index);
                    match kr_assets::map_loader::try_load_map_by_index(index) {
                        Ok(map) => {
                            let path = kr_assets::tex_loader::native_assets_dir()
                                .join("maps")
                                .join("official")
                                .join(format!("{}.json", stem.unwrap_or("?")));
                            eprintln!(
                                "live: server init map index {index} -> {} (spawns={}, boxes={}, first_spawn={:?}), sim.set_map",
                                path.display(),
                                map.spawns.len(),
                                map.boxes.len(),
                                map.spawns.first().map(|s| s.pos)
                            );
                            self.selected_map = map.name.clone();
                            self.sim.set_map(map);
                        }
                        Err(e) => eprintln!("live: map index {index} failed to load: {e}"),
                    }
                }
                LiveMsg::Failed(e) => eprintln!("live: failed: {e}"),
                LiveMsg::Players {
                    self_sid,
                    players,
                    send_frequency,
                } => {
                    if let Some(snf) = send_frequency.filter(|&v| v > 0) {
                        self.remote_snf_hz = f64::from(snf);
                    }
                    self.live_k_count += 1;
                    if self.live_k_count == 1 || self.live_k_count % 200 == 0 {
                        eprintln!(
                            "live: k updates={} self_sid={self_sid:?} players={}",
                            self.live_k_count,
                            players.len()
                        );
                    }
                    // Buffer remote samples; `step_remote_interp` renders them the way the
                    // shipped client does (sub_1013960: buffered samples, delay of one update
                    // interval, linear lerp, shortest-arc yaw/pitch).
                    let now_s = self.clock0.elapsed().as_secs_f64();
                    for p in players.iter().filter(|p| Some(p.sid) != self_sid) {
                        let buf = self.remote_buf.entry(p.sid).or_default();
                        buf.push_back(RemoteSample {
                            t: now_s,
                            pos: Vec3::from_array(p.pos),
                            vel: Vec3::from_array(p.vel),
                            yaw: p.x_dire.to_radians(), // ingest: degrees * 0.0174532925, NO wrap (sub_1020320)
                            pitch: p.y_dire.to_radians(),
                            health: p.health as f32,
                        });
                        while buf.len() > 32 {
                            buf.pop_front();
                        }
                    }
                    // Server-authoritative self: the `"k"` stride carries our own sid, so the
                    // KNOWN DEFECT (coordinate spaces differ, see _meta/KR_APP_COORD_SPACE.md):
                    // server world spawns at (0,0,-40); the built-in Sandstorm floor is y=13
                    // with spawn (0,13,-3). With this reconcile ON the camera renders below
                    // the map floor. Behaviour is intentional; the map must come from the server.
                    // local entity takes position and velocity from the server. Look angles
                    // stay local (mouse), health stays local unless the server reports it.
                    if let Some(me) = players.iter().find(|p| Some(p.sid) == self_sid) {
                        let local = self.sim.local_player();
                        let hp = if me.health > 0 { me.health as f32 } else { local.health };
                        self.sim.apply_network_state(
                            local.id,
                            Vec3::from_array(me.pos),
                            Vec3::from_array(me.vel),
                            local.yaw,
                            local.pitch,
                            hp,
                        );
                        if self.live_k_count == 1 || self.live_k_count % 20 == 0 {
                            let post = self.sim.local_player().pos;
                            let srv = Vec3::from_array(me.pos);
                            eprintln!(
                                "live: self pos client_pre={:?} server={:?} client_post={:?} diff_post_vs_server={:.6}",
                                local.pos,
                                srv,
                                post,
                                (post - srv).length()
                            );
                        }
                        if self.live_k_count == 1 || self.live_k_count % 20 == 0 {
                            eprintln!(
                                "live: self k pos={:?} vel={:?} x_dire={:.4} y_dire={:.4}",
                                me.pos, me.vel, me.x_dire, me.y_dire
                            );
                        }
                    }
                }
            }
        }
    }

    // ADAPTER wrapping IDA 0x2b43c0 (winit cursor lock toggle)
    fn set_cursor_locked(&self, locked: bool) {
        let Some(ref window) = self.window else {
            return;
        };
        if locked {
            if window.set_cursor_grab(CursorGrabMode::Locked).is_err() {
                let _ = window.set_cursor_grab(CursorGrabMode::Confined);
            }
            window.set_cursor_visible(false);
        } else {
            let _ = window.set_cursor_grab(CursorGrabMode::None);
            window.set_cursor_visible(true);
        }
    }

    /// Handle Backquote/F10 console toggle presses. Returns true when consumed.
    fn handle_console_toggle_event(
        &mut self,
        state: ElementState,
        repeat: bool,
        physical_key: PhysicalKey,
        logical_key: &winit::keyboard::Key,
    ) -> bool {
        if !self.console.mods.config.dev_console_enabled || self.console.mods.is_capturing() {
            return false;
        }
        let configured_match = state == ElementState::Pressed
            && !repeat
            && !self.console.mods.config.dev_console_key.is_empty()
            && key_event_dom_code(physical_key, logical_key)
                .is_some_and(|c| c.eq_ignore_ascii_case(&self.console.mods.config.dev_console_key));
        if !configured_match && !is_console_toggle_key(state, repeat, physical_key, logical_key) {
            return false;
        }
        if let Some(doc) = self.ui_doc.as_mut() {
            self.console.toggle(doc);
            self.console_active = false;
            console_sync(&self.console, doc, false);
            self.console_ui = None;
            self.input.clear_keys();
            eprintln!(
                "console: {} (screen={:?})",
                if self.console.open { "opened" } else { "closed" },
                self.screen
            );
        }
        true
    }

    /// Handle native `krunk.io` mod keybinds (`KeyB` Auto Bhop, `F8` Cycle Map, keybind capture,
    /// and session `bind` commands). Returns true when consumed.
    fn handle_mod_key_event(&mut self, key_ev: &winit::event::KeyEvent) -> bool {
        if key_ev.state != ElementState::Pressed || key_ev.repeat {
            return false;
        }
        let Some(code) = key_event_dom_code(key_ev.physical_key, &key_ev.logical_key) else {
            return false;
        };
        let action = self
            .console
            .mods
            .on_key_press(code, self.console.open, self.console_active);
        match action {
            ModAction::None => false,
            ModAction::ToggleConsole => {
                if let Some(doc) = self.ui_doc.as_mut() {
                    self.console.toggle(doc);
                    self.console_active = false;
                    console_sync(&self.console, doc, false);
                    self.console_ui = None;
                    self.input.clear_keys();
                }
                true
            }
            ModAction::CapturedBind { .. } | ModAction::CaptureCancelled => {
                if let Some(doc) = self.ui_doc.as_mut() {
                    self.console.mods.sync_settings_dom(doc);
                }
                true
            }
            ModAction::CycleBhop(mode) => {
                self.console.log(
                    kr_console::console::ConsoleLogLevel::Info,
                    format!("Bhop - {}", mode.label()),
                );
                if let Some(doc) = self.ui_doc.as_mut() {
                    self.console.mods.sync_settings_dom(doc);
                    console_sync(&self.console, doc, self.console_active);
                }
                self.console_ui = None;
                eprintln!("mods: Bhop - {}", mode.label());
                true
            }
            ModAction::CycleMap => {
                self.cycle_map();
                self.console.log(
                    kr_console::console::ConsoleLogLevel::Info,
                    format!("cycle -> {}", self.selected_map),
                );
                if let Some(doc) = self.ui_doc.as_mut() {
                    console_sync(&self.console, doc, self.console_active);
                }
                self.console_ui = None;
                true
            }
            ModAction::RunBoundCommand(cmd) => {
                if let Some(doc) = self.ui_doc.as_mut() {
                    let _ = self.console.submit(&cmd, doc);
                }
                self.apply_pending_mod_actions();
                if let Some(doc) = self.ui_doc.as_mut() {
                    console_sync(&self.console, doc, self.console_active);
                }
                self.console_ui = None;
                true
            }
        }
    }

    // ADAPTER wrapping IDA 0x5e9d00 (lobby -> playing transition)
    fn enter_playing(&mut self) {
        self.screen = AppScreen::Playing;
        self.console_ui = None;
        let local = self.sim.local_player();
        self.input.set_look(local.yaw, local.pitch);
        self.set_cursor_locked(true);
    }

    // ADAPTER wrapping IDA 0x5e9d00 (playing -> paused transition)
    fn enter_paused(&mut self) {
        self.screen = AppScreen::Paused;
        self.console_ui = None;
        self.input.clear_keys();
        self.set_cursor_locked(false);
    }

    // ADAPTER wrapping IDA 0x1036050 (class cycle)
    fn cycle_class(&mut self) {
        self.sim.cycle_class();
        self.selected_class = self.sim.local_player().class_index;
    }

    // ADAPTER wrapping IDA 0xfd60f0 (map cycle)
    fn cycle_map(&mut self) {
        let maps = available_maps();
        if maps.is_empty() {
            return;
        }
        let cur_idx = maps
            .iter()
            .position(|&m| m.eq_ignore_ascii_case(&self.selected_map))
            .unwrap_or(0);
        let next_name = maps[(cur_idx + 1) % maps.len()];
        let next_map = load_map_by_name(next_name);
        self.selected_map = next_map.name.clone();
        self.sim.set_map(next_map);
        let local = self.sim.local_player();
        self.input.set_look(local.yaw, local.pitch);
    }

    // ADAPTER wrapping IDA 0x8379a0, 0x1020320 (network sync)
    fn sync_network(&mut self, sim_input: &SimInput) {
        self.sync_live(sim_input);
        let Some(ref client) = self.net else {
            return;
        };
        if client.is_connected() {
            self.net_seq = self.net_seq.wrapping_add(1);
            let local = self.sim.local_player();
            let _ = client.send(ClientPacket::Input {
                seq: self.net_seq,
                forward: sim_input.forward,
                right: sim_input.right,
                yaw: sim_input.yaw,
                pitch: sim_input.pitch,
                jump: sim_input.jump,
                crouch: sim_input.crouch,
                shoot: sim_input.shoot,
                aim: sim_input.aim,
                reload: sim_input.reload,
                weapon_slot: sim_input.weapon_slot.unwrap_or(local.weapon_slot),
            });
        }
        for pkt in client.poll_packets() {
            if let ServerPacket::WorldState { players, .. } = pkt {
                let local_id = self.sim.local_player().id;
                for np in players {
                    if np.id != local_id {
                        self.sim.apply_network_state(
                            np.id,
                            Vec3::from_array(np.pos),
                            Vec3::from_array(np.vel),
                            np.yaw,
                            np.pitch,
                            np.health as f32,
                        );
                    }
                }
            }
        }
    }

    // ADAPTER wrapping IDA 0x2e0440, 0x7bfb60, 0x2cd850 (frame step + render)
    fn step_and_render(&mut self) {
        let now = Instant::now();
        let frame_dt = (now - self.last_frame)
            .as_secs_f32()
            .clamp(0.0001, MAX_FRAME_DT);
        self.last_frame = now;

        let inst_fps = (1.0 / frame_dt).clamp(1.0, 999.0);
        self.fps_smooth = self.fps_smooth * 0.9 + inst_fps * 0.1;
        self.fps_frames += 1;
        if now.duration_since(self.fps_t0).as_secs_f32() >= 2.0 {
            let secs = now.duration_since(self.fps_t0).as_secs_f32();
            eprintln!(
                "fps: {:.1} ({} frames in {:.2}s) screen={:?}",
                self.fps_frames as f32 / secs,
                self.fps_frames,
                secs,
                self.screen
            );
            self.fps_frames = 0;
            self.fps_t0 = now;
        }
        self.accumulator += frame_dt;
        while self.accumulator >= FIXED_DT {
            self.accumulator -= FIXED_DT;
            match self.screen {
                AppScreen::Lobby => {
                    self.lobby_angle += FIXED_DT * 0.22;
                    self.sim.step(FIXED_DT, &SimInput::default());
                    let _ = self.sim.drain_sound_events();
                }
                AppScreen::Playing => {
                    let mut sim_input = self.input.to_sim_input();
                    let local = self.sim.local_player();
                    let on_ground = local.vel.y.abs() < 0.01
                        && (local.pos.y - self.last_player_y).abs() < 0.01;
                    let moving = sim_input.forward.abs() > 0.05 || sim_input.right.abs() > 0.05;
                    let (bhop_jump, bhop_crouch) = self.console.mods.bhop.tick(
                        moving,
                        on_ground,
                        local.vel.y,
                        sim_input.jump,
                        sim_input.crouch,
                    );
                    sim_input.jump = bhop_jump;
                    sim_input.crouch = bhop_crouch;
                    self.last_player_y = local.pos.y;
                    self.sim.step(FIXED_DT, &sim_input);
                    self.selected_class = self.sim.local_player().class_index;
                    let events = self.sim.drain_sound_events();
                    self.audio.play_all(&events);
                    self.sync_network(&sim_input);
                }
                AppScreen::Paused => {}
            }
        }

        // Interpolate remote players once per render frame using server-reported `snf`.
        if self.screen == AppScreen::Playing {
            self.step_remote_interp();
        }

        let Some(ref mut renderer) = self.renderer else {
            return;
        };
        let (w_u32, h_u32) = renderer.size();
        let w = w_u32 as f32;
        let h = h_u32 as f32;

        let mut ui = match self.screen {
            AppScreen::Lobby => {
                build_lobby_draw_list(&self.sim, w, h, self.selected_class, &self.selected_map)
            }
            AppScreen::Playing => {
                build_hud_draw_list(&self.sim, w, h, self.fps_smooth, self.input.show_scoreboard())
            }
            AppScreen::Paused => build_pause_draw_list(&self.sim, w, h),
        };

        // Dev console (mounted on real body.html #uiBase at boot, toggled with Backquote/F10).
        if console_visible_on_screen(self.console.open, self.screen) && self.ui_doc.is_some() {
            {
                let stale = !matches!(&self.console_ui, Some((cw, ch, cs, _)) if *cw == w_u32 && *ch == h_u32 && *cs == self.screen);
                if stale {
                    if let Some(doc) = self.ui_doc.as_mut() {
                        apply_console_layout_style(doc, self.screen, w, h);
                        let cmds = self.console.layout_and_paint(doc, w, h);
                        let list = paint_cmds_to_draw_list(&cmds);
                        let cb = list.quads.iter().fold(None::<(f32, f32, f32, f32)>, |a, q| {
                            let r = (q.x, q.y, q.x + q.w, q.y + q.h);
                            Some(match a {
                                None => r,
                                Some(b) => (b.0.min(r.0), b.1.min(r.1), b.2.max(r.2), b.3.max(r.3)),
                            })
                        });
                        if let Some(cb) = cb {
                            if self.screen == AppScreen::Playing {
                                let hud_top = ui
                                    .quads
                                    .iter()
                                    .filter(|q| q.x < 440.0 && q.y > h * 0.6 && q.w > 20.0)
                                    .map(|q| q.y)
                                    .fold(f32::INFINITY, f32::min);
                                eprintln!(
                                    "console: layout {w_u32}x{h_u32} console_bbox=(x{:.0},y{:.0})-(x{:.0},y{:.0}) hud_bottom_left_top_y={hud_top:.0} overlap_px={:.0}",
                                    cb.0, cb.1, cb.2, cb.3, (cb.3 - hud_top).max(0.0)
                                );
                            } else {
                                let right_btn_top = ui
                                    .quads
                                    .iter()
                                    .filter(|q| q.x > w * 0.7 && q.y > h * 0.4 && q.y < h - 34.0 && q.w > 100.0)
                                    .map(|q| q.y)
                                    .fold(f32::INFINITY, f32::min);
                                eprintln!(
                                    "console: layout {w_u32}x{h_u32} screen=Lobby console_bbox=(x{:.0},y{:.0})-(x{:.0},y{:.0}) right_btn_top_y={right_btn_top:.0} overlap_px={:.0}",
                                    cb.0, cb.1, cb.2, cb.3, (cb.3 - right_btn_top).max(0.0)
                                );
                            }
                        }
                        self.console_ui = Some((w_u32, h_u32, self.screen, list));
                    }
                }
                if let Some((_, _, _, list)) = &self.console_ui {
                    ui.extend(list.clone());
                }
            }
        }

        let lobby_mode = self.screen == AppScreen::Lobby;
        if let Err(err) = renderer.render_frame_to_surface(&self.sim, &ui, lobby_mode, self.lobby_angle) {
            let err_str = err.to_string();
            let kind = if err_str.contains("Device lost") || err_str.contains("device lost") {
                crate::crash_recovery::WgpuFailureKind::DeviceLost
            } else if err_str.contains("OutOfMemory") || err_str.contains("out of memory") {
                crate::crash_recovery::WgpuFailureKind::OutOfMemory
            } else if err_str.contains("Outdated") {
                crate::crash_recovery::WgpuFailureKind::SurfaceOutdated
            } else if err_str.contains("Lost") {
                crate::crash_recovery::WgpuFailureKind::SurfaceLost
            } else {
                crate::crash_recovery::WgpuFailureKind::SurfaceTimeout
            };
            let now_ms = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as u64)
                .unwrap_or(0);
            let log_path = std::env::temp_dir().join("krunker.log");
            match self.gpu_recovery.on_error(kind, now_ms, &log_path) {
                crate::crash_recovery::WgpuRecoveryAction::RebuildDevice { .. } => {
                    // IDA 0x2e0440:2928-3025: drop old GPU/renderer state (sub_29F8F0),
                    // preserve session/sim, rebuild new wgpu::Device + pipeline (sub_2E50D0/sub_2DE080),
                    // and log "gpu: game rebuilt on a new device" (0x2055fd8).
                    self.renderer = None;
                    if let Some(ref win) = self.window {
                        let phys = win.inner_size();
                        match KrRenderer::new_with_target(
                            Arc::clone(win),
                            phys.width.max(1),
                            phys.height.max(1),
                        ) {
                            Ok(new_renderer) => {
                                self.renderer = Some(new_renderer);
                                eprintln!("gpu: game rebuilt on a new device");
                            }
                            Err(rebuild_err) => {
                                let msg = rebuild_err.to_string();
                                self.gpu_recovery.on_rebuild_failed(&msg, &log_path);
                                self.fatal_error = Some(format!("wgpu device rebuild failed: {msg}"));
                            }
                        }
                    }
                }
                crate::crash_recovery::WgpuRecoveryAction::ReconfigureSurface { emit_log, .. } => {
                    if emit_log {
                        eprintln!("{}", crate::crash_recovery::WGPU_RECONFIGURE_LOG);
                    }
                }
                crate::crash_recovery::WgpuRecoveryAction::SkipFrame => {}
                crate::crash_recovery::WgpuRecoveryAction::FatalCrash => {
                    self.fatal_error = Some(format!("fatal render error: {err_str}"));
                }
            }
        }
    }
}

impl ApplicationHandler for InteractiveApp {
    // ADAPTER wrapping IDA 0x2b43c0, 0x2e50d0 (winit resumed)
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title("Krunker (krunker-rs)")
            .with_inner_size(LogicalSize::new(self.cfg.width, self.cfg.height));

        let window = match event_loop.create_window(attrs) {
            Ok(win) => Arc::new(win),
            Err(err) => {
                self.fatal_error = Some(format!("failed to create winit window: {err}"));
                event_loop.exit();
                return;
            }
        };

        let phys = window.inner_size();
        let width = phys.width.max(1);
        let height = phys.height.max(1);

        let renderer = match KrRenderer::new_with_target(Arc::clone(&window), width, height) {
            Ok(r) => r,
            Err(err) => {
                self.fatal_error = Some(format!("failed to initialize KrRenderer: {err}"));
                event_loop.exit();
                return;
            }
        };

        self.window = Some(window);
        {
            let info = renderer.adapter_info();
            eprintln!(
                "gpu: adapter='{}' backend={:?} device_type={:?} driver='{}' size={}x{}",
                info.name, info.backend, info.device_type, info.driver, width, height
            );
        }
        self.renderer = Some(renderer);
        self.last_frame = Instant::now();
    }

    // ADAPTER wrapping IDA 0x2b43c0 (winit window_event)
    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match &event {
            WindowEvent::KeyboardInput { event: key_ev, .. }
                if self.handle_console_toggle_event(
                    key_ev.state,
                    key_ev.repeat,
                    key_ev.physical_key,
                    &key_ev.logical_key,
                ) =>
            {
                return;
            }
            WindowEvent::KeyboardInput { event: key_ev, .. }
                if self.handle_mod_key_event(key_ev) =>
            {
                return;
            }
            WindowEvent::KeyboardInput { event: key_ev, .. }
                if console_visible_on_screen(self.console.open, self.screen)
                    && self.ui_doc.is_some()
                    && (self.console_active
                        || (key_ev.state == ElementState::Pressed
                            && matches!(
                                &key_ev.logical_key,
                                winit::keyboard::Key::Named(winit::keyboard::NamedKey::Enter)
                            ))) =>
            {
                // Dev console input row is active (or being activated): it owns the keyboard.
                self.console_key(key_ev);
                return;
            }
            WindowEvent::CloseRequested => {
                event_loop.exit();
                return;
            }
            WindowEvent::Resized(size) => {
                if let Some(ref mut renderer) = self.renderer {
                    renderer.resize(size.width.max(1), size.height.max(1));
                }
                return;
            }
            WindowEvent::RedrawRequested => {
                self.step_and_render();
                return;
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } if self.screen != AppScreen::Playing => {
                self.enter_playing();
                return;
            }
            WindowEvent::KeyboardInput {
                event: key_ev, ..
            } if self.screen != AppScreen::Playing && key_ev.state == ElementState::Pressed => {
                if let PhysicalKey::Code(code) = key_ev.physical_key {
                    match code {
                        KeyCode::KeyC => {
                            self.cycle_class();
                            return;
                        }
                        KeyCode::KeyM => {
                            self.cycle_map();
                            return;
                        }
                        KeyCode::Escape if self.screen == AppScreen::Paused => {
                            self.enter_playing();
                            return;
                        }
                        KeyCode::Enter | KeyCode::Space if self.screen == AppScreen::Lobby => {
                            self.enter_playing();
                            return;
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }

        if self.screen == AppScreen::Playing {
            self.input.handle_window_event(&event);
            if self.input.take_toggle_pause() {
                self.enter_paused();
            } else if self.input.take_cycle_map() {
                self.cycle_map();
            }
        }
    }

    // ADAPTER wrapping IDA 0x2b43c0 (winit device_event)
    fn device_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _device_id: DeviceId,
        event: DeviceEvent,
    ) {
        if self.screen == AppScreen::Playing {
            self.input.handle_device_event(&event);
        }
    }

    // ADAPTER wrapping IDA 0x2b43c0 (winit about_to_wait)
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(ref window) = self.window {
            #[cfg(not(target_arch = "wasm32"))]
            {
                // Pace redraws to the active monitor refresh rate (fallback 60 Hz) instead of
                // spinning under ControlFlow::Poll or hardcoding 144 Hz on 60 Hz displays.
                let hz = window
                    .current_monitor()
                    .and_then(|m| m.refresh_rate_millihertz())
                    .map(|mhz| (mhz as f64 / 1000.0).clamp(30.0, 360.0))
                    .unwrap_or(60.0);
                let target_hz = if self.screen == AppScreen::Playing {
                    hz
                } else {
                    hz.min(60.0)
                };
                let target_dt = std::time::Duration::from_secs_f64(1.0 / target_hz);
                let next_redraw = self.last_frame + target_dt;
                let now = Instant::now();
                if now >= next_redraw {
                    window.request_redraw();
                } else {
                    event_loop.set_control_flow(ControlFlow::WaitUntil(next_redraw));
                }
            }
            #[cfg(target_arch = "wasm32")]
            {
                let _ = event_loop;
                window.request_redraw();
            }
        }
    }
}

/// Run the interactive `winit 0.30` desktop client.
// ADAPTER wrapping IDA 0x27c2a0 (interactive winit event loop runner)
pub fn run_interactive(cfg: AppConfig) -> Result<(), String> {
    let event_loop =
        EventLoop::new().map_err(|e| format!("failed to create winit EventLoop: {e}"))?;
    event_loop.set_control_flow(ControlFlow::Wait);

    let mut app = InteractiveApp::new(cfg)?;
    event_loop
        .run_app(&mut app)
        .map_err(|e| format!("winit event loop error: {e}"))?;

    if let Some(err) = app.fatal_error {
        return Err(err);
    }
    Ok(())
}

/// Parse CLI arguments and execute either headless screenshot mode or interactive desktop mode.
// ADAPTER wrapping IDA 0x2c20e0 (harness entry)
pub fn run_from_env() -> Result<(), String> {
    let cfg = AppConfig::parse_args(std::env::args())?;
    if cfg.show_help {
        print_usage();
        return Ok(());
    }
    if let Some(ref dir) = cfg.screenshot_dir {
        return run_headless_screenshots(&cfg, dir);
    }
    run_interactive(cfg)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Network test (`--ignored`): two live clients on the deployed server. Reports sids/spawns,
    /// remote yaw as seen by B while A turns through the 0/360 boundary (with the shipped
    /// shortest-arc interpolation applied to the received samples), an aimed shot A -> B, and
    /// renders B's view of A with the real renderer using the live remote state.
    #[test]
    #[ignore = "network: joins wss://coordinator.krunk.io/ws with two clients"]
    fn live_two_clients() {
        use crate::live_join::*;
        use kr_live::{C2sPacketId, MatchClient, MatchEvent};
        use std::time::Duration;

        struct Cl {
            c: MatchClient,
            enc: InputWindowEncoder,
            next_q: Instant,
            yaw: f64,
            pitch: f64,
            shoot: bool,
            events: Vec<String>,
            t0: Instant,
        }
        impl Cl {
            fn pump(&mut self, name: &str) -> bool {
                if Instant::now() >= self.next_q {
                    let args = self.enc.encode_single_frame(
                        50,
                        self.pitch,
                        wrap_yaw_send(self.yaw),
                        -1,
                        self.shoot,
                        false,
                        false,
                        false,
                        false,
                    );
                    self.c.send_packet(&C2sPacketId::Input, &args).expect("send q");
                    self.next_q += Duration::from_millis(50);
                }
                let ms = self.t0.elapsed().as_millis();
                match self.c.poll_once() {
                    Ok(MatchEvent::SocketPing) => {
                        let _ = self.c.send_ping_reply();
                        false
                    }
                    Ok(MatchEvent::SelfSynced { input_sn, .. }) => {
                        let _ = self.c.send_sync_pong(input_sn);
                        false
                    }
                    Ok(MatchEvent::PlayersUpdated { .. }) => true,
                    Ok(MatchEvent::Damage(d)) => {
                        self.events.push(format!("{name} t={ms}ms DAMAGE {d:?}"));
                        false
                    }
                    Ok(MatchEvent::Health(h)) => {
                        self.events.push(format!("{name} t={ms}ms HEALTH {h:?}"));
                        false
                    }
                    Ok(MatchEvent::Kill(k)) => {
                        self.events.push(format!("{name} t={ms}ms KILL {k:?}"));
                        false
                    }
                    _ => false,
                }
            }
        }
        let join = |key: &str| {
            let (c, _, _) = connect_and_join_live(
                DEFAULT_MATCHMAKER_BASE,
                DEFAULT_COORDINATOR_WS_BASE,
                DEFAULT_GAME_ID,
                key,
                &UiLoadoutState::default(),
            )
            .expect("join");
            Cl {
                c,
                enc: InputWindowEncoder::default(),
                next_q: Instant::now(),
                yaw: 0.0,
                pitch: 0.0,
                shoot: false,
                events: Vec::new(),
                t0: Instant::now(),
            }
        };
        let mut a = join("aaaaaaaa-0000-4000-8000-00000000000a");
        let mut b = join("bbbbbbbb-0000-4000-8000-00000000000b");
        let run = |a: &mut Cl, b: &mut Cl, ms: u64| {
            let end = Instant::now() + Duration::from_millis(ms);
            while Instant::now() < end {
                a.pump("A");
                b.pump("B");
            }
        };
        run(&mut a, &mut b, 2000);
        let sid_a = a.c.state().self_sid.expect("A sid");
        let sid_b = b.c.state().self_sid.expect("B sid");
        let pos_of = |c: &MatchClient, sid: u32| c.state().players.get(&sid).map(|p| p.pos);
        eprintln!("TWO sid_a={sid_a} sid_b={sid_b}");
        eprintln!("TWO A self pos={:?}  A sees B pos={:?}", pos_of(&a.c, sid_a), pos_of(&a.c, sid_b));
        eprintln!("TWO B self pos={:?}  B sees A pos={:?}", pos_of(&b.c, sid_b), pos_of(&b.c, sid_a));

        // --- remote yaw across the 0/360 boundary, as seen by B ---
        let mut samples: Vec<(u128, f32)> = Vec::new();
        let mut rad = 6.0f64;
        while rad <= 6.6001 {
            a.yaw = rad;
            let end = Instant::now() + Duration::from_millis(350);
            while Instant::now() < end {
                a.pump("A");
                if b.pump("B") {
                    if let Some(p) = b.c.state().players.get(&sid_a) {
                        samples.push((b.t0.elapsed().as_millis(), p.x_dire));
                    }
                }
            }
            eprintln!(
                "TWO A sent yaw={rad:.2} rad (wire {:.4} rad) -> B sees A x_dire={:?}",
                wrap_yaw_send(rad),
                samples.last().map(|s| s.1)
            );
            rad += 0.1;
        }
        let mut crossings = 0;
        for w in samples.windows(2) {
            let (ya, yb) = (f64::from(w[0].1.to_radians()), f64::from(w[1].1.to_radians()));
            if (ya - yb).abs() > std::f64::consts::PI {
                crossings += 1;
                eprintln!(
                    "TWO WRAP ENGAGED a={:.4}deg b={:.4}deg  interp(t=0.25/0.5/0.75) rad = {:.4}/{:.4}/{:.4} (naive lerp 0.5 = {:.4})",
                    w[0].1, w[1].1,
                    interp_angle(ya, yb, 0.25), interp_angle(ya, yb, 0.5), interp_angle(ya, yb, 0.75),
                    (ya + yb) * 0.5
                );
            }
        }
        eprintln!("TWO yaw samples={} wrap_crossings={crossings}", samples.len());

        // --- aimed shot A -> B ---
        let (pa, pb) = (pos_of(&a.c, sid_a).unwrap(), pos_of(&a.c, sid_b).unwrap());
        let d = [pb[0] - pa[0], (pb[1] + 6.0) - (pa[1] + 9.5), pb[2] - pa[2]];
        let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        // Shipped right-handed convention (0x1002680 & camera.c:59-64):
        // dir = (-sin yaw * cos pitch, sin pitch, -cos yaw * cos pitch) => yaw = atan2(-dx, -dz).
        a.yaw = f64::from(-d[0]).atan2(f64::from(-d[2]));
        a.pitch = f64::from(d[1] / len).asin();
        eprintln!("TWO A aims at B: dist={len:.1} yaw={:.4} pitch={:.4}", a.yaw, a.pitch);
        let hp_before = b.c.state().players.get(&sid_b).map(|p| p.health);
        a.shoot = true;
        run(&mut a, &mut b, 1500);
        a.shoot = false;
        run(&mut a, &mut b, 500);
        eprintln!(
            "TWO B health before={hp_before:?} after={:?}",
            b.c.state().players.get(&sid_b).map(|p| p.health)
        );
        for e in a.events.iter().chain(b.events.iter()) {
            eprintln!("TWO EVENT {e}");
        }
        eprintln!("TWO events A={} B={}", a.events.len(), b.events.len());

        // --- B's view of A with the real renderer, driven by the live remote state ---
        let ap = b.c.state().players.get(&sid_a).cloned().expect("A in B view");
        let data = load_game_data(None).expect("data");
        let out = std::path::PathBuf::from(
            std::env::var("KR_TWO_OUT").unwrap_or_else(|_| "/home/dev/src/.kr-play/shots/two".into()),
        );
        fs::create_dir_all(&out).unwrap();
        let mk = |remote_yaw_deg: Option<f32>| {
            let map = kr_assets::map_loader::try_load_map_by_index(0).expect("burg");
            let mut sim = SimEngine::new(data.clone(), map, GameMode::Ffa, 0, 1);
            let local = sim.local_player();
            // camera 20 u in front of A (A spawn faces +z free space), looking back at A
            let cam = Vec3::new(ap.pos[0], ap.pos[1], ap.pos[2] + 20.0);
            sim.apply_network_state(local.id, cam, Vec3::ZERO, 0.0, 0.0, 100.0);
            if let Some(deg) = remote_yaw_deg {
                sim.apply_network_state(
                    sid_a,
                    Vec3::from_array(ap.pos),
                    Vec3::ZERO,
                    deg.to_radians(),
                    ap.y_dire.to_radians(),
                    100.0,
                );
            }
            for _ in 0..2 {
                sim.step(FIXED_DT, &SimInput { yaw: 0.0, ..SimInput::default() });
            }
            sim
        };
        let mut renderer = KrRenderer::new_headless(1280, 720).expect("headless");
        let mut shot = |name: &str, deg: Option<f32>| -> Vec<u8> {
            let sim = mk(deg);
            let ui = build_hud_draw_list(&sim, 1280.0, 720.0, 60.0, false);
            let rgba = renderer.render_frame_to_rgba8(&sim, &ui, false, 0.0).expect("render");
            KrRenderer::save_png(&out.join(name), 1280, 720, &rgba).expect("png");
            rgba
        };
        let none = shot("B_view_no_remote.png", None);
        let seen = shot("B_sees_A.png", Some(ap.x_dire));
        let diff = |x: &[u8], y: &[u8]| x.chunks(4).zip(y.chunks(4)).filter(|(p, q)| p != q).count();
        eprintln!("TWO RENDER remote A at {:?} yaw_deg={} : px changed vs no-remote = {}", ap.pos, ap.x_dire, diff(&none, &seen));
        let pre = shot("B_sees_A_yaw_355.png", Some(355.0));
        let post = shot("B_sees_A_yaw_007.png", Some(7.0));
        let mid_rad = interp_angle(355f64.to_radians(), 7f64.to_radians(), 0.5);
        let mid = shot("B_sees_A_yaw_mid.png", Some(mid_rad.to_degrees() as f32));
        eprintln!(
            "TWO RENDER crossing 355->7deg: px diff pre/post={} pre/mid={} mid/post={} (shortest-arc mid = {:.2} deg)",
            diff(&pre, &post), diff(&pre, &mid), diff(&mid, &post), mid_rad.to_degrees()
        );
        let _ = a.c.close();
        let _ = b.c.close();
    }

    /// Offline: the client sim's own kill plane (`real_physics.rs` `death_y` respawn).
    #[test]
    fn client_sim_kill_plane_respawns() {
        let burg_path = kr_assets::tex_loader::native_assets_dir()
            .join("maps")
            .join("official")
            .join("00_burg.json");
        if !burg_path.is_file() {
            eprintln!(
                "skip: official map 0 (00_burg.json) missing at {}",
                burg_path.display()
            );
            return;
        }
        let data = load_game_data(None).expect("data");
        let map = kr_assets::map_loader::try_load_map_by_index(0).expect("burg");
        let death_y = map.death_y;
        let spawn0 = map.spawns[0].pos;
        let mut sim = SimEngine::new(data, map, GameMode::Ffa, 0, 1);
        let local = sim.local_player();
        // far outside the map footprint so there is no support below, y just above the plane
        sim.apply_network_state(local.id, Vec3::new(5000.0, death_y + 5.0, 5000.0), Vec3::ZERO, 0.0, 0.0, 100.0);
        let mut fell_at = None;
        let mut respawn_pos = None;
        for tick in 0..240 {
            sim.step(FIXED_DT, &SimInput::default());
            let p = sim.local_player().pos;
            if fell_at.is_none() && p.y < death_y + 1.0 {
                fell_at = Some((tick, p));
            }
            if p.x < 1000.0 {
                respawn_pos = Some((tick, p));
                break;
            }
        }
        eprintln!("KILLPLANE client death_y={death_y} spawn0={spawn0:?} fell_at={fell_at:?} respawn={respawn_pos:?}");
        assert!(respawn_pos.is_some(), "client sim never respawned after crossing death_y");
    }

    /// Network test (`--ignored`): nine live clients each walk toward the nearest map edge to
    /// find the server's kill plane (`death_y = -100`) and report respawn events.
    #[test]
    #[ignore = "network: joins wss://coordinator.krunk.io/ws with nine clients"]
    fn live_kill_plane() {
        use crate::live_join::*;
        use kr_live::{C2sPacketId, MatchEvent};
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::{Arc as A, Mutex};
        use std::time::Duration;

        let map = kr_assets::map_loader::try_load_map_by_index(0).expect("burg");
        eprintln!("FALL map bounds {:?}..{:?} death_y={}", map.bounds_min, map.bounds_max, map.death_y);
        #[derive(Default)]
        struct Sh {
            sid: u32,
            first: Option<[f32; 3]>,
            last: [f32; 3],
            ymin: f32,
            trace: Vec<(u128, [f32; 3])>,
            events: Vec<String>,
        }
        let stop = A::new(AtomicBool::new(false));
        let t0 = Instant::now();
        let mut shared: Vec<A<Mutex<Sh>>> = Vec::new();
        let mut handles = Vec::new();
        for i in 0..9usize {
            let sh = A::new(Mutex::new(Sh { ymin: f32::MAX, ..Default::default() }));
            shared.push(A::clone(&sh));
            let stop_t = A::clone(&stop);
            let spawn = map.spawns[i].pos;
            // nearest bound side: 0:-x 1:+x 2:-z 3:+z
            let d = [spawn.x - map.bounds_min.x, map.bounds_max.x - spawn.x, spawn.z - map.bounds_min.z, map.bounds_max.z - spawn.z];
            let side = (0..4).min_by(|a, b| d[*a].partial_cmp(&d[*b]).unwrap()).unwrap();
            // shipped/server movement convention (negated yaw): forward = (-sin yaw, -cos yaw), so
            // yaw 0 -> -z, +PI/2 -> -x, -PI/2 -> +x, PI -> +z
            let yaw = [std::f64::consts::FRAC_PI_2, -std::f64::consts::FRAC_PI_2, 0.0, std::f64::consts::PI][side];
            eprintln!("FALL client {i}: spawn {spawn:?} nearest edge side {side} ({:.0} u) yaw={yaw:.3}", d[side]);
            let key = format!("eeeeeeee-0000-4000-8000-0000000000{i:02x}");
            let (c, _, _) = connect_and_join_live(
                DEFAULT_MATCHMAKER_BASE,
                DEFAULT_COORDINATOR_WS_BASE,
                DEFAULT_GAME_ID,
                &key,
                &UiLoadoutState::default(),
            )
            .expect("join");
            handles.push(std::thread::spawn(move || {
                let mut c = c;
                let mut enc = InputWindowEncoder::default();
                let mut next_q = Instant::now();
                let start = Instant::now();
                let mut last_trace = 0u128;
                while !stop_t.load(Ordering::SeqCst) {
                    if Instant::now() >= next_q {
                        let walking = start.elapsed() > Duration::from_millis(2000);
                        let args = enc.encode_single_frame(50, 0.0, wrap_yaw_send(yaw), if walking { 1 } else { -1 }, false, false, false, false, false);
                        if c.send_packet(&C2sPacketId::Input, &args).is_err() {
                            return;
                        }
                        next_q += Duration::from_millis(50);
                    }
                    let ms = t0.elapsed().as_millis();
                    match c.poll_once() {
                        Ok(MatchEvent::SocketPing) => {
                            let _ = c.send_ping_reply();
                        }
                        Ok(MatchEvent::SelfSynced { input_sn, .. }) => {
                            let _ = c.send_sync_pong(input_sn);
                            let st = c.state();
                            if let Some(me) = st.self_sid.and_then(|s| st.players.get(&s)) {
                                let mut g = sh.lock().unwrap();
                                g.sid = me.sid;
                                if g.first.is_none() {
                                    g.first = Some(me.pos);
                                }
                                g.last = me.pos;
                                g.ymin = g.ymin.min(me.pos[1]);
                                if ms - last_trace >= 500 {
                                    last_trace = ms;
                                    g.trace.push((ms, me.pos));
                                }
                            }
                        }
                        Ok(MatchEvent::PlayersUpdated { .. }) => {
                            let st = c.state();
                            if let Some(me) = st.self_sid.and_then(|s| st.players.get(&s)) {
                                let mut g = sh.lock().unwrap();
                                g.sid = me.sid;
                                if g.first.is_none() {
                                    g.first = Some(me.pos);
                                }
                                g.last = me.pos;
                                g.ymin = g.ymin.min(me.pos[1]);
                                if ms - last_trace >= 500 {
                                    last_trace = ms;
                                    g.trace.push((ms, me.pos));
                                }
                            }
                        }
                        Ok(MatchEvent::Health(h)) => sh.lock().unwrap().events.push(format!("t={ms}ms HEALTH {h:?}")),
                        Ok(MatchEvent::Kill(k)) => sh.lock().unwrap().events.push(format!("t={ms}ms KILL {k:?}")),
                        Ok(MatchEvent::PlayersAdded(ids)) => {
                            let st = c.state();
                            if let Some(me) = st.self_sid.and_then(|s| st.players.get(&s)) {
                                let mut g = sh.lock().unwrap();
                                g.sid = me.sid;
                                g.last = me.pos;
                            }
                            sh.lock().unwrap().events.push(format!("t={ms}ms PLAYERS_ADDED {ids:?}"));
                        }
                        _ => {}
                    }
                }
                let _ = c.close();
            }));
        }
        std::thread::sleep(Duration::from_secs(14));
        stop.store(true, Ordering::SeqCst);
        for h in handles {
            let _ = h.join();
        }
        for (i, s) in shared.iter().enumerate() {
            let g = s.lock().unwrap();
            eprintln!("FALL client {i} sid={} first={:?} last={:?} ymin={:.2} events={}", g.sid, g.first, g.last, g.ymin, g.events.len());
            if g.ymin < -90.0 || g.events.len() > 1 {
                for (ms, p) in g.trace.iter() {
                    eprintln!("FALL client {i} trace t={ms}ms pos={p:?}");
                }
                for e in g.events.iter() {
                    eprintln!("FALL client {i} EVENT {e}");
                }
            }
        }
    }

    /// Network test (`--ignored`): nine live clients (one per Burg spawn). Every shooter aims at
    /// every other spawn in turn with an aimed `q` shot; the first server-registered damage is
    /// reported from both the shooter's and the victim's side.
    #[test]
    #[ignore = "network: joins wss://coordinator.krunk.io/ws with nine clients"]
    fn live_nine_clients_hits() {
        use crate::live_join::*;
        use kr_live::{C2sPacketId, MatchEvent};
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::{Arc as A, Mutex};
        use std::time::Duration;

        #[derive(Default)]
        struct Sh {
            yaw: f64,
            pitch: f64,
            shoot: bool,
            sid: u32,
            pos: [f32; 3],
            others: Vec<(u32, [f32; 3], i32)>,
            events: Vec<String>,
        }
        let stop = A::new(AtomicBool::new(false));
        let t0 = Instant::now();
        let mut shared: Vec<A<Mutex<Sh>>> = Vec::new();
        let mut handles = Vec::new();
        for i in 0..9u32 {
            let sh = A::new(Mutex::new(Sh::default()));
            shared.push(A::clone(&sh));
            let stop_t = A::clone(&stop);
            let key = format!("cccccccc-0000-4000-8000-0000000000{i:02x}");
            let (c, _, _) = connect_and_join_live(
                DEFAULT_MATCHMAKER_BASE,
                DEFAULT_COORDINATOR_WS_BASE,
                DEFAULT_GAME_ID,
                &key,
                &UiLoadoutState::default(),
            )
            .expect("join");
            handles.push(std::thread::spawn(move || {
                let mut c = c;
                let mut enc = InputWindowEncoder::default();
                let mut next_q = Instant::now();
                while !stop_t.load(Ordering::SeqCst) {
                    if Instant::now() >= next_q {
                        let (yaw, pitch, shoot) = {
                            let g = sh.lock().unwrap();
                            (g.yaw, g.pitch, g.shoot)
                        };
                        let args = enc.encode_single_frame(50, pitch, wrap_yaw_send(yaw), -1, shoot, false, false, false, false);
                        if c.send_packet(&C2sPacketId::Input, &args).is_err() {
                            return;
                        }
                        next_q += Duration::from_millis(50);
                    }
                    let ms = t0.elapsed().as_millis();
                    match c.poll_once() {
                        Ok(MatchEvent::SocketPing) => {
                            let _ = c.send_ping_reply();
                        }
                        Ok(MatchEvent::SelfSynced { input_sn, .. }) => {
                            let _ = c.send_sync_pong(input_sn);
                            let st = c.state();
                            let mut g = sh.lock().unwrap();
                            g.sid = st.self_sid.unwrap_or(0);
                            if let Some(me) = st.players.get(&g.sid) {
                                g.pos = me.pos;
                            }
                            g.others = st.players.values().map(|p| (p.sid, p.pos, p.health)).collect();
                        }
                        Ok(MatchEvent::PlayersAdded(_)) => {
                            let st = c.state();
                            let mut g = sh.lock().unwrap();
                            g.sid = st.self_sid.unwrap_or(0);
                            if let Some(me) = st.players.get(&g.sid) {
                                g.pos = me.pos;
                            }
                            g.others = st.players.values().map(|p| (p.sid, p.pos, p.health)).collect();
                        }
                        Ok(MatchEvent::PlayersUpdated { .. }) => {
                            let st = c.state();
                            let mut g = sh.lock().unwrap();
                            g.sid = st.self_sid.unwrap_or(0);
                            if let Some(me) = st.players.get(&g.sid) {
                                g.pos = me.pos;
                            }
                            g.others = st.players.values().map(|p| (p.sid, p.pos, p.health)).collect();
                        }
                        Ok(MatchEvent::Damage(d)) => sh.lock().unwrap().events.push(format!("t={ms}ms DAMAGE {d:?}")),
                        Ok(MatchEvent::Health(h)) => sh.lock().unwrap().events.push(format!("t={ms}ms HEALTH {h:?}")),
                        Ok(MatchEvent::Kill(k)) => sh.lock().unwrap().events.push(format!("t={ms}ms KILL {k:?}")),
                        _ => {}
                    }
                }
                let _ = c.close();
            }));
        }
        std::thread::sleep(Duration::from_millis(2500));
        let snap: Vec<(u32, [f32; 3])> = shared.iter().map(|s| {
            let g = s.lock().unwrap();
            (g.sid, g.pos)
        }).collect();
        for (i, (sid, pos)) in snap.iter().enumerate() {
            eprintln!("NINE client {i}: sid={sid} spawn={pos:?}");
        }
        let map = kr_assets::map_loader::try_load_map_by_index(0).expect("burg");
        let clear_los = |pa: [f32; 3], pb: [f32; 3]| -> bool {
            let o = Vec3::new(pa[0], pa[1] + 9.5, pa[2]);
            let t = Vec3::new(pb[0], pb[1] + 6.0, pb[2]);
            let d = t - o;
            !map.boxes.iter().filter(|b| b.collidable).any(|b| {
                let (mut t0, mut t1) = (0.0f32, 1.0f32);
                for ax in 0..3 {
                    let (oo, dd, lo, hi) = (o[ax], d[ax], b.min[ax], b.max[ax]);
                    if dd.abs() < 1e-6 {
                        if oo < lo || oo > hi {
                            return false;
                        }
                    } else {
                        let (mut a, mut c) = ((lo - oo) / dd, (hi - oo) / dd);
                        if a > c {
                            std::mem::swap(&mut a, &mut c);
                        }
                        t0 = t0.max(a);
                        t1 = t1.min(c);
                        if t0 > t1 {
                            return false;
                        }
                    }
                }
                true
            })
        };
        let mut hits: Vec<(usize, usize, f32)> = Vec::new();
        for i in 0..9 {
            for j in 0..9 {
                if i == j {
                    continue;
                }
                // Refresh live positions before every shot instead of reusing initial `snap`.
                let (shooter_sid, pa) = {
                    let g = shared[i].lock().unwrap();
                    (g.sid, g.pos)
                };
                let (target_sid, pb) = {
                    let g = shared[j].lock().unwrap();
                    (g.sid, g.pos)
                };
                if !clear_los(pa, pb) {
                    continue;
                }
                let d = [pb[0] - pa[0], (pb[1] + 6.0) - (pa[1] + 9.5), pb[2] - pa[2]];
                let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                let before_s = shared[i].lock().unwrap().events.len();
                let before_v = shared[j].lock().unwrap().events.len();
                {
                    let mut g = shared[i].lock().unwrap();
                    // Client look_direction and server weapon_fire_direction agree (0x1002680):
                    // dir = (-sin yaw, sin pitch, -cos yaw) => yaw = atan2(-dx, -dz).
                    let yaw = f64::from(-d[0]).atan2(f64::from(-d[2]));
                    let pitch = f64::from(d[1] / len).asin();
                    let look = kr_sim::engine::look_direction(yaw as f32, pitch as f32);
                    assert!(
                        (look.x - d[0] / len).abs() < 1e-4
                            && (look.y - d[1] / len).abs() < 1e-4
                            && (look.z - d[2] / len).abs() < 1e-4,
                        "client look_direction mismatch: look={look:?} target={:?}",
                        [d[0] / len, d[1] / len, d[2] / len]
                    );
                    g.yaw = yaw;
                    g.pitch = pitch;
                    g.shoot = true;
                }
                std::thread::sleep(Duration::from_millis(700));
                shared[i].lock().unwrap().shoot = false;
                std::thread::sleep(Duration::from_millis(250));
                let s_ev: Vec<String> = shared[i].lock().unwrap().events[before_s..].to_vec();
                let v_ev: Vec<String> = shared[j].lock().unwrap().events[before_v..].to_vec();
                eprintln!(
                    "NINE PAIR shooter={i} (sid {shooter_sid} at {pa:?}) -> target={j} (sid {target_sid} at {pb:?}) dist={len:.1} shooter_ev={} target_ev={}",
                    s_ev.len(),
                    v_ev.len()
                );
                for e in &s_ev {
                    eprintln!("NINE SHOOTER client {i}: {e}");
                }
                for e in &v_ev {
                    eprintln!("NINE TARGET client {j}: {e}");
                }
                let target_dmg = format!("target_sid: {target_sid},");
                let target_kill = format!("victim_sid: {target_sid},");
                let hit = s_ev.iter().any(|e| e.contains("DAMAGE") && e.contains(&target_dmg))
                    || v_ev.iter().any(|e| e.contains("KILL") && e.contains(&target_kill));
                let wrong_hit = s_ev.iter().any(|e| e.contains("DAMAGE") && !e.contains(&target_dmg));
                assert!(!wrong_hit, "shooter {i} hit wrong target instead of sid {target_sid}: {s_ev:?}");
                if hit {
                    hits.push((i, j, len));
                    // Wait for respawn (GAME_DEATH_DELAY = 2.8s) so the next pair sees live positions.
                    std::thread::sleep(Duration::from_millis(3200));
                }
            }
        }
        eprintln!("NINE SUMMARY hits={hits:?}");
        if hits.is_empty() {
            eprintln!("NINE no hit registered from any clear spawn pair");
        }
        stop.store(true, Ordering::SeqCst);
        for h in handles {
            let _ = h.join();
        }
    }

    /// Offline: line of sight between every pair of official Burg spawns (eye to chest segment vs
    /// every collidable box, slab test). Explains why aimed shots between spawns cannot land.
    #[test]
    fn burg_spawn_line_of_sight() {
        let burg_path = kr_assets::tex_loader::native_assets_dir()
            .join("maps")
            .join("official")
            .join("00_burg.json");
        if !burg_path.is_file() {
            eprintln!(
                "skip: official map 0 (00_burg.json) missing at {}",
                burg_path.display()
            );
            return;
        }
        let map = kr_assets::map_loader::try_load_map_by_index(0).expect("burg");
        let sp: Vec<Vec3> = map.spawns.iter().map(|s| s.pos).collect();
        let mut clear = 0;
        let mut pairs = 0;
        for i in 0..sp.len() {
            for j in (i + 1)..sp.len() {
                pairs += 1;
                let o = sp[i] + Vec3::new(0.0, 9.5, 0.0);
                let t = sp[j] + Vec3::new(0.0, 6.0, 0.0);
                let d = t - o;
                let blocked = map.boxes.iter().filter(|b| b.collidable).any(|b| {
                    let (mut t0, mut t1) = (0.0f32, 1.0f32);
                    for ax in 0..3 {
                        let (oo, dd, lo, hi) = (o[ax], d[ax], b.min[ax], b.max[ax]);
                        if dd.abs() < 1e-6 {
                            if oo < lo || oo > hi {
                                return false;
                            }
                        } else {
                            let (mut a, mut c) = ((lo - oo) / dd, (hi - oo) / dd);
                            if a > c {
                                std::mem::swap(&mut a, &mut c);
                            }
                            t0 = t0.max(a);
                            t1 = t1.min(c);
                            if t0 > t1 {
                                return false;
                            }
                        }
                    }
                    true
                });
                if !blocked {
                    clear += 1;
                    eprintln!("LOS clear: spawn {i} {:?} <-> spawn {j} {:?} dist={:.1}", sp[i], sp[j], d.length());
                }
            }
        }
        eprintln!("LOS summary: {clear} of {pairs} spawn pairs have a clear segment (collidable boxes only, ramps ignored)");
    }

    /// Network test (`--ignored`): which world direction does the server move for yaw = +PI/2?
    #[test]
    #[ignore = "network: joins wss://coordinator.krunk.io/ws"]
    fn live_yaw_direction_probe() {
        use crate::live_join::*;
        use kr_live::{C2sPacketId, MatchEvent};
        let (mut client, _, _) = connect_and_join_live(
            DEFAULT_MATCHMAKER_BASE,
            DEFAULT_COORDINATOR_WS_BASE,
            DEFAULT_GAME_ID,
            "dddddddd-0000-4000-8000-0000000000dd",
            &UiLoadoutState::default(),
        )
        .expect("join");
        let mut enc = InputWindowEncoder::default();
        let t0 = std::time::Instant::now();
        let mut next_q = t0;
        let mut first = None;
        let mut last = None;
        while t0.elapsed() < std::time::Duration::from_millis(3500) {
            if std::time::Instant::now() >= next_q {
                let moving = t0.elapsed() > std::time::Duration::from_millis(1500);
                let args = enc.encode_single_frame(50, 0.0, std::f64::consts::FRAC_PI_2, if moving { 1 } else { -1 }, false, false, false, false, false);
                client.send_packet(&C2sPacketId::Input, &args).expect("q");
                next_q += std::time::Duration::from_millis(50);
            }
            match client.poll_once() {
                Ok(MatchEvent::SocketPing) => {
                    let _ = client.send_ping_reply();
                }
                Ok(MatchEvent::SelfSynced { input_sn, .. }) => {
                    let _ = client.send_sync_pong(input_sn);
                }
                Ok(MatchEvent::PlayersUpdated { .. }) => {
                    let st = client.state();
                    if let Some(me) = st.self_sid.and_then(|s| st.players.get(&s)) {
                        if t0.elapsed() > std::time::Duration::from_millis(1400) && first.is_none() {
                            first = Some(me.pos);
                        }
                        last = Some(me.pos);
                    }
                }
                _ => {}
            }
        }
        let (f, l) = (first.unwrap(), last.unwrap());
        eprintln!("YAWDIR yaw=+PI/2 forward: pos {:?} -> {:?}  delta=({:+.2},{:+.2})", f, l, l[0] - f[0], l[2] - f[2]);
        let _ = client.close();
    }

    /// Network test (`--ignored`): walks forward on the live server and prints our own `"k"` position.
    #[test]
    #[ignore = "network: joins wss://coordinator.krunk.io/ws"]
    fn live_move_probe() {
        use crate::live_join::*;
        use kr_live::{C2sPacketId, MatchEvent};
        let (mut client, _c2s, _s2c) = connect_and_join_live(
            DEFAULT_MATCHMAKER_BASE,
            DEFAULT_COORDINATOR_WS_BASE,
            DEFAULT_GAME_ID,
            "aaaaaaaa-bbbb-4ccc-8ddd-ffffffffffff",
            &UiLoadoutState::default(),
        )
        .expect("join");
        let mut enc = InputWindowEncoder::default();
        let t0 = std::time::Instant::now();
        let mut next_q = t0;
        let mut next_log = t0;
        while t0.elapsed() < std::time::Duration::from_millis(6000) {
            if std::time::Instant::now() >= next_q {
                let walking = t0.elapsed() > std::time::Duration::from_millis(1500);
                let args = enc.encode_single_frame(50, 0.0, 0.0, if walking { 1 } else { -1 }, false, false, false, false, false);
                client.send_packet(&C2sPacketId::Input, &args).expect("send q");
                next_q += std::time::Duration::from_millis(50);
            }
            match client.poll_once() {
                Ok(MatchEvent::SocketPing) => {
                    let _ = client.send_ping_reply();
                }
                Ok(MatchEvent::SelfSynced { input_sn, .. }) => {
                    let _ = client.send_sync_pong(input_sn);
                }
                Ok(MatchEvent::PlayersUpdated { .. }) => {
                    if std::time::Instant::now() >= next_log {
                        next_log += std::time::Duration::from_millis(500);
                        let st = client.state();
                        if let Some(me) = st.self_sid.and_then(|s| st.players.get(&s)) {
                            eprintln!("MOVE t={}ms pos={:?} vel={:?} on_ground={}", t0.elapsed().as_millis(), me.pos, me.vel, me.on_ground);
                        }
                    }
                }
                _ => {}
            }
        }
        let _ = client.close();
    }

    /// Network test (`--ignored`): sends known yaw/pitch in `"q"` windows to the live
    /// coordinator and prints what the server's `"k"` broadcast reports back for our own sid.
    #[test]
    #[ignore = "network: joins wss://coordinator.krunk.io/ws"]
    fn live_angle_roundtrip() {
        use crate::live_join::*;
        use kr_live::{C2sPacketId, MatchEvent};
        let (mut client, _c2s, _s2c) = connect_and_join_live(
            DEFAULT_MATCHMAKER_BASE,
            DEFAULT_COORDINATOR_WS_BASE,
            DEFAULT_GAME_ID,
            "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee",
            &UiLoadoutState::default(),
        )
        .expect("join");
        let mut enc = InputWindowEncoder::default();
        // (pitch_rad, yaw_rad) sent, in the order the encoder takes them.
        let cases: [(f64, f64); 20] = [
            (0.0, 7.0),
            (0.0, 12.0),
            (0.0, 1.571),
            (0.0, 3.142),
            (0.0, 4.712),
            (0.0, 6.283),
            (0.0, 0.0),
            (0.0, 1.0),
            (0.0, 2.0),
            (0.0, 3.0),
            (0.0, 4.0),
            (-2.0, 0.0),            (0.0, 0.001),
            (0.0, 0.005),
            (0.0, 0.1),
            (0.0, -0.5),
            (0.001, 0.0),
            (0.1, 0.0),
            (-0.5, 0.0),
            (2.0, 0.0),
        ];
        for (pitch, yaw) in cases {
            let mut last = None;
            let end = std::time::Instant::now() + std::time::Duration::from_millis(1500);
            let mut next_q = std::time::Instant::now();
            while std::time::Instant::now() < end {
                if std::time::Instant::now() >= next_q {
                    let wire_yaw = if std::env::var("KR_ANGLE_NOWRAP").is_ok() { yaw } else { wrap_yaw_send(yaw) };
                    let args = enc.encode_single_frame(50, pitch, wire_yaw, -1, false, false, false, false, false);
                    client.send_packet(&C2sPacketId::Input, &args).expect("send q");
                    next_q += std::time::Duration::from_millis(50);
                }
                match client.poll_once() {
                    Ok(MatchEvent::SocketPing) => {
                        let _ = client.send_ping_reply();
                    }
                    Ok(MatchEvent::SelfSynced { input_sn, .. }) => {
                        let _ = client.send_sync_pong(input_sn);
                    }
                    Ok(MatchEvent::PlayersUpdated { .. }) => {
                        let st = client.state();
                        if let Some(me) = st.self_sid.and_then(|s| st.players.get(&s)) {
                            last = Some((me.x_dire, me.y_dire, me.pos));
                        }
                    }
                    _ => {}
                }
            }
            eprintln!(
                "ANGLE sent pitch_mrad={:.1} yaw_raw_mrad={:.1} yaw_wrapped_mrad={:.4} -> server k x_dire={:?} y_dire={:?} pos={:?}",
                pitch * 1000.0,
                yaw * 1000.0,
                wrap_yaw_send(yaw) * 1000.0,
                last.map(|l| l.0),
                last.map(|l| l.1),
                last.map(|l| l.2)
            );
        }
        let _ = client.close();
    }

    #[test]
    fn shortest_arc_matches_shipped_formula() {
        // a = 6.0, b = 0.2 crosses the wrap: |a-b| > PI, b <= a => b += TAU = 6.4832; t=0.5 -> 6.2416
        let r = interp_angle(6.0, 0.2, 0.5);
        assert!((r - 6.241592653589793).abs() < 1e-12, "got {r}");
        // a = 0.2, b = 6.0: a < b => a += TAU = 6.4832; t=0.5 -> 6.2416
        let r2 = interp_angle(0.2, 6.0, 0.5);
        assert!((r2 - 6.241592653589793).abs() < 1e-12, "got {r2}");
        // no wrap: plain lerp
        assert!((interp_angle(1.0, 2.0, 0.25) - 1.25).abs() < 1e-12);
        // past 2PI: fmod, sign kept
        let r3 = interp_angle(6.0, 0.9, 0.9); // b += TAU = 7.1832; r = 7.065 -> 7.065 % TAU
        assert!((r3 - (7.0649 - std::f64::consts::TAU)).abs() < 1e-3, "got {r3}");
        assert_eq!(wrap_yaw_send(f64::NAN), 0.0);
        assert!((wrap_yaw_send(7.0) - 0.7168146928204138).abs() < 1e-12);
        assert!((wrap_yaw_send(-7.0) + 0.7168146928204138).abs() < 1e-12);
    }

    #[test]
    fn sim_forward_input_moves_local_player() {
        let data = load_game_data(None).expect("game data");
        let class = resolve_class_index(&data, "Hunter");
        let (map, _) = load_arena_map("sandstorm").expect("map");
        let mut sim = SimEngine::new(data, map, GameMode::Ffa, 0, class);
        let p0 = sim.local_player();
        let input = SimInput { forward: 1.0, yaw: p0.yaw, ..SimInput::default() };
        for _ in 0..120 {
            sim.step(FIXED_DT, &input);
        }
        let p1 = sim.local_player();
        eprintln!("MOVE_TEST start={:?} end={:?} yaw={}", p0.pos, p1.pos, p0.yaw);
        assert!((p1.pos - p0.pos).length() > 1.0, "player did not move");
    }

    #[test]
    fn parses_cli_flags() {
        let cfg = AppConfig::parse_args(vec![
            "kr-app".to_string(),
            "--map".to_string(),
            "sandstorm".to_string(),
            "--class".to_string(),
            "Hunter".to_string(),
            "--mode".to_string(),
            "tdm".to_string(),
            "--width".to_string(),
            "1024".to_string(),
            "--height".to_string(),
            "576".to_string(),
            "--screenshot-dir".to_string(),
            "/tmp/shots".to_string(),
        ])
        .expect("parse valid args");

        assert_eq!(cfg.map, "sandstorm");
        assert_eq!(cfg.class, "Hunter");
        assert_eq!(cfg.mode, GameMode::Tdm);
        assert_eq!(cfg.width, 1024);
        assert_eq!(cfg.height, 576);
        assert_eq!(cfg.screenshot_dir, Some(PathBuf::from("/tmp/shots")));
        assert!(!cfg.show_help);
    }

    #[test]
    fn renders_dom_screenshots_when_env_set() {
        let Ok(dir) = std::env::var("KR_DOM_SHOTS_DIR") else {
            return;
        };
        let cfg = AppConfig {
            map: "sandstorm".to_string(),
            class: "Hunter".to_string(),
            screenshot_dir: Some(PathBuf::from(&dir)),
            ..Default::default()
        };
        run_headless_screenshots(&cfg, Path::new(&dir)).expect("render DOM screenshots");
    }

    fn rect_intersection(
        a: (f32, f32, f32, f32),
        b: (f32, f32, f32, f32),
    ) -> Option<(f32, f32, f32, f32)> {
        let x0 = a.0.max(b.0);
        let y0 = a.1.max(b.1);
        let x1 = a.2.min(b.2);
        let y1 = a.3.min(b.3);
        if x1 > x0 && y1 > y0 {
            Some((x0, y0, x1, y1))
        } else {
            None
        }
    }

    #[test]
    fn backquote_toggles_console_on_lobby_and_playing() {
        use winit::keyboard::Key;
        let mut app = InteractiveApp::new(AppConfig {
            map: "burg".to_string(),
            class: "Hunter".to_string(),
            ..Default::default()
        })
        .expect("init InteractiveApp");
        let backquote_logical = Key::Character("`".into());
        let f10_logical = Key::Named(winit::keyboard::NamedKey::F10);

        // App boots on Lobby with console closed and hidden.
        assert_eq!(app.screen, AppScreen::Lobby);
        assert!(!app.console.open);
        assert!(!console_visible_on_screen(app.console.open, app.screen));

        // Key repeat and key release must not toggle.
        assert!(!app.handle_console_toggle_event(
            ElementState::Pressed,
            true,
            PhysicalKey::Code(KeyCode::Backquote),
            &backquote_logical,
        ));
        assert!(!app.handle_console_toggle_event(
            ElementState::Released,
            false,
            PhysicalKey::Code(KeyCode::Backquote),
            &backquote_logical,
        ));
        assert!(!app.console.open);

        // First Backquote on Lobby opens and makes the console visible.
        assert!(app.handle_console_toggle_event(
            ElementState::Pressed,
            false,
            PhysicalKey::Code(KeyCode::Backquote),
            &backquote_logical,
        ));
        assert!(app.console.open);
        assert!(console_visible_on_screen(app.console.open, AppScreen::Lobby));

        // Second Backquote on Lobby closes and hides it.
        assert!(app.handle_console_toggle_event(
            ElementState::Pressed,
            false,
            PhysicalKey::Code(KeyCode::Backquote),
            &backquote_logical,
        ));
        assert!(!app.console.open);
        assert!(!console_visible_on_screen(app.console.open, AppScreen::Lobby));

        // Switch to Playing: Backquote opens and a second Backquote closes.
        app.enter_playing();
        assert_eq!(app.screen, AppScreen::Playing);
        assert!(app.handle_console_toggle_event(
            ElementState::Pressed,
            false,
            PhysicalKey::Code(KeyCode::Backquote),
            &backquote_logical,
        ));
        assert!(app.console.open);
        assert!(console_visible_on_screen(app.console.open, AppScreen::Playing));
        // Paused deliberately hides the console while keeping open state preserved.
        assert!(!console_visible_on_screen(app.console.open, AppScreen::Paused));

        assert!(app.handle_console_toggle_event(
            ElementState::Pressed,
            false,
            PhysicalKey::Code(KeyCode::Backquote),
            &backquote_logical,
        ));
        assert!(!app.console.open);
        assert!(!console_visible_on_screen(app.console.open, AppScreen::Playing));

        // F10 also opens and closes on Lobby.
        app.screen = AppScreen::Lobby;
        assert!(app.handle_console_toggle_event(
            ElementState::Pressed,
            false,
            PhysicalKey::Code(KeyCode::F10),
            &f10_logical,
        ));
        assert!(app.console.open);
        assert!(console_visible_on_screen(app.console.open, AppScreen::Lobby));
        assert!(app.handle_console_toggle_event(
            ElementState::Pressed,
            false,
            PhysicalKey::Code(KeyCode::F10),
            &f10_logical,
        ));
        assert!(!app.console.open);
    }

    #[test]
    fn console_does_not_overlap_lobby_menu_at_720p_and_600p() {
        let data = Arc::new(GameData::load_default().expect("load game data"));
        let class = resolve_class_index(&data, "Hunter");
        let map = load_map_by_name("burg");
        let sim = SimEngine::new(data, map, GameMode::Ffa, 0, class);

        let mut app = InteractiveApp::new(AppConfig {
            map: "burg".to_string(),
            class: "Hunter".to_string(),
            ..Default::default()
        })
        .expect("init InteractiveApp");
        app.screen = AppScreen::Lobby;
        // Toggle open using the real Backquote path so Lobby visibility is exercised.
        assert!(app.handle_console_toggle_event(
            ElementState::Pressed,
            false,
            PhysicalKey::Code(KeyCode::Backquote),
            &winit::keyboard::Key::Character("`".into()),
        ));

        let mut failures = Vec::new();
        for (w, h) in [(1280.0f32, 720.0f32), (1024.0f32, 600.0f32)] {
            let lobby_ui = build_lobby_draw_list(&sim, w, h, class, "burg");
            let hud_ui = build_hud_draw_list(&sim, w, h, 60.0, false);

            let find_text_bbox = |label: &str| {
                lobby_ui
                    .texts
                    .iter()
                    .find(|t| t.text.to_ascii_uppercase().contains(label))
                    .map(|t| {
                        let tw = UiDrawList::measure_text_width_font(&t.text, t.scale, t.font_kind);
                        let th = UiDrawList::measure_text_height(t.scale);
                        (t.x, t.y, t.x + tw, t.y + th, t.text.clone())
                    })
            };
            let social = find_text_bbox("SOCIAL").expect("SOCIAL text");
            let community = find_text_bbox("COMMUNITY").expect("COMMUNITY & EVENTS text");
            let click_play = find_text_bbox("CLICK TO PLAY").expect("CLICK TO PLAY text");
            let quick_match = find_text_bbox("QUICK MATCH").expect("QUICK MATCH text");
            let chat_top = lobby_ui
                .quads
                .iter()
                .filter(|q| q.x < 440.0 && q.y > h * 0.6 && q.w > 20.0)
                .map(|q| q.y)
                .fold(f32::INFINITY, f32::min);
            let top_bar_bottom = lobby_ui
                .quads
                .iter()
                .filter(|q| q.y < 1.0 && q.w > w * 0.8)
                .map(|q| q.y + q.h)
                .fold(0.0f32, f32::max);
            let right_btn_top = lobby_ui
                .quads
                .iter()
                .filter(|q| q.x > w * 0.7 && q.y > h * 0.4 && q.y < h - 34.0 && q.w > 100.0)
                .map(|q| q.y)
                .fold(f32::INFINITY, f32::min);
            let logo_rect = lobby_ui
                .images
                .iter()
                .find(|img| img.y >= 30.0 && img.y <= 50.0)
                .map(|img| (img.x, img.y, img.x + img.w, img.y + img.h));
            let left_menu_bottom = lobby_ui
                .texts
                .iter()
                .filter(|t| t.x < 300.0 && t.y > 40.0 && t.y < h * 0.6)
                .map(|t| t.y + UiDrawList::measure_text_height(t.scale))
                .fold(0.0f32, f32::max);
            let hud_bl_top = hud_ui
                .quads
                .iter()
                .filter(|q| q.x < 440.0 && q.y > h * 0.6 && q.w > 20.0)
                .map(|q| q.y)
                .fold(f32::INFINITY, f32::min);
            let hud_tl_bottom = hud_ui
                .texts
                .iter()
                .filter(|t| t.x < 300.0 && t.y < h * 0.4)
                .map(|t| t.y + UiDrawList::measure_text_height(t.scale))
                .fold(0.0f32, f32::max);

            let doc = app.ui_doc.as_mut().expect("ui_doc");
            let measure_console = |doc: &mut KrUiDocument, screen: AppScreen| {
                apply_console_layout_style(doc, screen, w, h);
                let cmds = app.console.layout_and_paint(doc, w, h);
                let list = paint_cmds_to_draw_list(&cmds);
                let bbox = list
                    .quads
                    .iter()
                    .fold(None::<(f32, f32, f32, f32)>, |a, q| {
                        let r = (q.x, q.y, q.x + q.w, q.y + q.h);
                        Some(match a {
                            None => r,
                            Some(b) => (b.0.min(r.0), b.1.min(r.1), b.2.max(r.2), b.3.max(r.3)),
                        })
                    })
                    .expect("console quad bbox");
                (bbox, list)
            };

            let (lobby_cb, lobby_con_list) = measure_console(doc, AppScreen::Lobby);
            let (play_cb, play_con_list) = measure_console(doc, AppScreen::Playing);

            let social_r = (social.0, social.1, social.2, social.3);
            let community_r = (community.0, community.1, community.2, community.3);
            let ctp_r = (click_play.0, click_play.1, click_play.2, click_play.3);
            let qm_r = (quick_match.0, quick_match.1, quick_match.2, quick_match.3);
            let top_bar_r = (0.0, 0.0, w, top_bar_bottom);
            let right_btns_r = (w - 220.0, right_btn_top, w, h);
            let chat_r = (0.0, chat_top, 300.0, h);

            eprintln!(
                "LOBBY_AUDIT {w:.0}x{h:.0}: social=({:.1},{:.1})-({:.1},{:.1}) {:?} community=({:.1},{:.1})-({:.1},{:.1}) {:?} click_to_play=({:.1},{:.1})-({:.1},{:.1}) quick_match=({:.1},{:.1})-({:.1},{:.1}) top_bar_bottom={top_bar_bottom:.1} right_btn_top={right_btn_top:.1} logo={logo_rect:?} left_menu_bottom={left_menu_bottom:.1} lobby_chat_top={chat_top:.1} hud_tl_bottom={hud_tl_bottom:.1} hud_bl_top={hud_bl_top:.1} lobby_console={lobby_cb:?} play_console={play_cb:?}",
                social.0, social.1, social.2, social.3, social.4,
                community.0, community.1, community.2, community.3, community.4,
                click_play.0, click_play.1, click_play.2, click_play.3,
                quick_match.0, quick_match.1, quick_match.2, quick_match.3,
            );
            eprintln!(
                "  LOBBY_IX social={:?} community={:?} click_to_play={:?} quick_match={:?} top_bar={:?} right_btns={:?} chat={:?} logo={:?}",
                rect_intersection(lobby_cb, social_r),
                rect_intersection(lobby_cb, community_r),
                rect_intersection(lobby_cb, ctp_r),
                rect_intersection(lobby_cb, qm_r),
                rect_intersection(lobby_cb, top_bar_r),
                rect_intersection(lobby_cb, right_btns_r),
                rect_intersection(lobby_cb, chat_r),
                logo_rect.and_then(|lr| rect_intersection(lobby_cb, lr)),
            );

            // Console MUST be visible on Lobby when open and must not overlap Lobby controls.
            assert!(console_visible_on_screen(app.console.open, AppScreen::Lobby));
            for (name, target) in [
                ("SOCIAL", social_r),
                ("COMMUNITY & EVENTS", community_r),
                ("CLICK TO PLAY", ctp_r),
                ("QUICK MATCH", qm_r),
                ("TOP BAR", top_bar_r),
                ("RIGHT BUTTONS", right_btns_r),
                ("CHAT", chat_r),
            ] {
                if let Some(ix) = rect_intersection(lobby_cb, target) {
                    failures.push(format!(
                        "lobby console {lobby_cb:?} overlaps {name} {target:?} ix={ix:?} at {w:.0}x{h:.0}"
                    ));
                }
            }
            if let Some(lr) = logo_rect {
                if let Some(ix) = rect_intersection(lobby_cb, lr) {
                    failures.push(format!(
                        "lobby console {lobby_cb:?} overlaps LOGO {lr:?} ix={ix:?} at {w:.0}x{h:.0}"
                    ));
                }
            }
            assert!(
                lobby_cb.0 >= 0.0 && lobby_cb.1 >= 0.0 && lobby_cb.2 <= w && lobby_cb.3 <= h,
                "lobby console {lobby_cb:?} out of bounds at {w:.0}x{h:.0}"
            );
            assert!(
                lobby_con_list.texts.iter().all(|t| t.x >= lobby_cb.0),
                "lobby console text starts left of console box at {w:.0}x{h:.0}"
            );
            assert!(
                lobby_con_list.texts.len() >= 2,
                "expected multiple lobby console log lines at {w:.0}x{h:.0}, got {}",
                lobby_con_list.texts.len()
            );

            // Verify Playing still shows the console cleanly between top-left and bottom-left HUD.
            assert!(console_visible_on_screen(app.console.open, AppScreen::Playing));
            assert!(!console_visible_on_screen(app.console.open, AppScreen::Paused));
            assert!(
                play_cb.1 >= hud_tl_bottom,
                "play console top {:.1} overlaps top-left HUD bottom {hud_tl_bottom:.1} at {w:.0}x{h:.0}",
                play_cb.1
            );
            assert!(
                play_cb.3 <= hud_bl_top,
                "play console bottom {:.1} overlaps bottom-left HUD top {hud_bl_top:.1} at {w:.0}x{h:.0}",
                play_cb.3
            );
            // Verify first log line is not clipped on the left and multiple lines render.
            assert!(
                play_con_list.texts.iter().all(|t| t.x >= play_cb.0),
                "console text starts left of console box at {w:.0}x{h:.0}"
            );
            assert!(
                play_con_list.texts.len() >= 2,
                "expected multiple console log lines at {w:.0}x{h:.0}, got {}",
                play_con_list.texts.len()
            );
        }
        assert!(failures.is_empty(), "{}", failures.join("; "));
    }
}
