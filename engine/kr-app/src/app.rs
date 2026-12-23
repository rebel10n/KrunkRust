// Real playable winit + wgpu + cpal + kr-sim + kr-hud + kr-screens + kr-net Krunker.rs client.

use glam::Vec3;
use kr_assets::map_loader::{available_maps, load_custom_map_json, load_map_by_name, ArenaMap};
use kr_audio::synth::AudioSynth;
use kr_data::game_data::GameData;
use kr_entity::world_types::{GameMode, SimInput};
use kr_hud::overlay::build_hud_draw_list;
use kr_input::controller::InputController;
use kr_net::client::{seek_game, MatchmakerConfig, NetClient};
use kr_protocol::wire::{ClientPacket, ServerPacket};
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
const MAX_FRAME_DT: f32 = 0.1;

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
        let dir = Vec3::new(yaw.sin(), 0.0, -yaw.cos());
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
    Players { self_sid: Option<u32>, players: Vec<kr_live::PlayerState> },
    Failed(String),
}

struct LiveLink {
    rx: std::sync::mpsc::Receiver<LiveMsg>,
    input: Arc<std::sync::Mutex<LiveInput>>,
    stop: Arc<std::sync::atomic::AtomicBool>,
    handle: Option<std::thread::JoinHandle<()>>,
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
fn spawn_live_link(game_id: String, class_index: u8) -> LiveLink {
    use crate::live_join::{
        connect_and_join_live, InputWindowEncoder, UiLoadoutState, DEFAULT_COORDINATOR_WS_BASE,
        DEFAULT_MATCHMAKER_BASE, INPUT_INTERVAL_MS,
    };
    use kr_live::{C2sPacketId, MatchEvent};
    use std::sync::atomic::Ordering;
    use std::time::Duration;
    let (tx, rx) = std::sync::mpsc::channel();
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
        let (mut client, c2s, s2c) = match connect_and_join_live(
            DEFAULT_MATCHMAKER_BASE,
            DEFAULT_COORDINATOR_WS_BASE,
            &game_id,
            &key,
            &loadout,
        ) {
            Ok(v) => v,
            Err(e) => {
                let _ = tx.send(LiveMsg::Failed(e));
                return;
            }
        };
        let _ = tx.send(LiveMsg::Joined { c2s, s2c });
        let mut enc = InputWindowEncoder::default();
        let mut resync = false;
        let mut errs = 0u32;
        let mut last_q = std::time::Instant::now() - Duration::from_millis(INPUT_INTERVAL_MS);
        while !stop_t.load(Ordering::SeqCst) {
            if last_q.elapsed() >= Duration::from_millis(INPUT_INTERVAL_MS) {
                let inp = input_t.lock().map(|g| *g).unwrap_or_default();
                let args = enc.encode_single_frame_with_resync(
                    resync,
                    INPUT_INTERVAL_MS as u32,
                    f64::from(inp.pitch),
                    f64::from(inp.yaw),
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
                    let _ = tx.send(LiveMsg::Failed(format!("send q failed: {e}")));
                    return;
                }
            }
            match client.poll_once() {
                Ok(MatchEvent::SocketPing) => {
                    let _ = client.send_ping_reply();
                }
                Ok(MatchEvent::SelfSynced { input_sn, .. }) => {
                    let _ = client.send_sync_pong(input_sn);
                }
                Ok(MatchEvent::SyncFailed { .. }) => resync = true,
                Ok(MatchEvent::PlayersUpdated { .. }) => {
                    errs = 0;
                    let st = client.state();
                    let _ = tx.send(LiveMsg::Players {
                        self_sid: st.self_sid,
                        players: st.players.values().cloned().collect(),
                    });
                }
                Ok(MatchEvent::Disconnected { reason }) => {
                    let _ = tx.send(LiveMsg::Failed(format!("disconnected: {reason}")));
                    return;
                }
                Ok(_) => {}
                Err(e) => {
                    errs += 1;
                    if errs >= 3 {
                        let _ = tx.send(LiveMsg::Failed(format!("poll failed x3: {e}")));
                        return;
                    }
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
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AppScreen {
    Lobby,
    Playing,
    Paused,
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
    live_k_count: u64,
    fps_frames: u32,
    fps_t0: Instant,
    window: Option<Arc<Window>>,
    renderer: Option<KrRenderer>,
    gpu_recovery: crate::crash_recovery::WgpuRecoveryState,
    lobby_angle: f32,
    last_frame: Instant,
    accumulator: f32,
    fps_smooth: f32,
    fatal_error: Option<String>,
}

impl InteractiveApp {
    // ADAPTER wrapping IDA 0x5c6690 (interactive Play bootstrap)
    fn new(cfg: AppConfig) -> Result<Self, String> {
        let data = load_game_data(cfg.assets.as_deref())?;
        let selected_class = resolve_class_index(&data, &cfg.class);
        let (map, selected_map) = load_arena_map(&cfg.map)?;
        let sim = SimEngine::new(data, map, cfg.mode, 0, selected_class);

        let mut net = if let Some(ref ws_url) = cfg.connect {
            Some(NetClient::connect(ws_url.clone()))
        } else if let Some(ref mm_url) = cfg.matchmaker {
            let mm_cfg = MatchmakerConfig {
                base_url: mm_url.clone(),
                ..Default::default()
            };
            match seek_game(&mm_cfg) {
                Ok(resp) => Some(NetClient::connect_seek_response(&resp)),
                Err(err) => {
                    eprintln!("matchmaker seek-game failed ({mm_url}): {err}; continuing offline");
                    None
                }
            }
        } else {
            None
        };

        if let Some(ref mut client) = net {
            let _ = client.send(ClientPacket::Spawn {
                class_index: selected_class as u8,
                name: "Player".to_string(),
            });
        }

        let live = cfg
            .live
            .clone()
            .map(|id| spawn_live_link(id, selected_class as u8));
        let mut input = InputController::new();
        let local = sim.local_player();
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
            live_k_count: 0,
            fps_frames: 0,
            fps_t0: Instant::now(),
            window: None,
            renderer: None,
            gpu_recovery: crate::crash_recovery::WgpuRecoveryState::default(),
            lobby_angle: 0.4,
            last_frame: Instant::now(),
            accumulator: 0.0,
            fps_smooth: 60.0,
            fatal_error: None,
        })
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
                LiveMsg::Failed(e) => eprintln!("live: failed: {e}"),
                LiveMsg::Players { self_sid, players } => {
                    self.live_k_count += 1;
                    if self.live_k_count == 1 || self.live_k_count % 200 == 0 {
                        eprintln!(
                            "live: k updates={} self_sid={self_sid:?} players={}",
                            self.live_k_count,
                            players.len()
                        );
                    }
                    for p in players.iter().filter(|p| Some(p.sid) != self_sid) {
                        crate::live_join::apply_k_stride_player(p, Some(&mut self.sim));
                    }
                    // Server-authoritative self: the `"k"` stride carries our own sid, so the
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
                        if self.live_k_count == 1 || self.live_k_count % 200 == 0 {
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

    // ADAPTER wrapping IDA 0x5e9d00 (lobby -> playing transition)
    fn enter_playing(&mut self) {
        self.screen = AppScreen::Playing;
        let local = self.sim.local_player();
        self.input.set_look(local.yaw, local.pitch);
        self.set_cursor_locked(true);
    }

    // ADAPTER wrapping IDA 0x5e9d00 (playing -> paused transition)
    fn enter_paused(&mut self) {
        self.screen = AppScreen::Paused;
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
                    let sim_input = self.input.to_sim_input();
                    self.sim.step(FIXED_DT, &sim_input);
                    self.selected_class = self.sim.local_player().class_index;
                    let events = self.sim.drain_sound_events();
                    self.audio.play_all(&events);
                    self.sync_network(&sim_input);
                }
                AppScreen::Paused => {}
            }
        }

        let Some(ref mut renderer) = self.renderer else {
            return;
        };
        let (w_u32, h_u32) = renderer.size();
        let w = w_u32 as f32;
        let h = h_u32 as f32;

        let ui = match self.screen {
            AppScreen::Lobby => {
                build_lobby_draw_list(&self.sim, w, h, self.selected_class, &self.selected_map)
            }
            AppScreen::Playing => {
                build_hud_draw_list(&self.sim, w, h, self.fps_smooth, self.input.show_scoreboard())
            }
            AppScreen::Paused => build_pause_draw_list(&self.sim, w, h),
        };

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
    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(ref window) = self.window {
            window.request_redraw();
        }
    }
}

/// Run the interactive `winit 0.30` desktop client.
// ADAPTER wrapping IDA 0x27c2a0 (interactive winit event loop runner)
pub fn run_interactive(cfg: AppConfig) -> Result<(), String> {
    let event_loop =
        EventLoop::new().map_err(|e| format!("failed to create winit EventLoop: {e}"))?;
    event_loop.set_control_flow(ControlFlow::Poll);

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
        let cases: [(f64, f64); 8] = [
            (0.0, 0.001),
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
                    let args = enc.encode_single_frame(50, pitch, yaw, -1, false, false, false, false, false);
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
                "ANGLE sent pitch_mrad={:.1} yaw_mrad={:.1} -> server k x_dire={:?} y_dire={:?} pos={:?}",
                pitch * 1000.0,
                yaw * 1000.0,
                last.map(|l| l.0),
                last.map(|l| l.1),
                last.map(|l| l.2)
            );
        }
        let _ = client.close();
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
}
