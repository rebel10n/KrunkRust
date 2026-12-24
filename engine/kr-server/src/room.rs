//! Lobby/room lifecycle, player join/leave, authoritative tick loop, hit registration,
//! heartbeat scheduling (`5,000 ms`), and matchmaker game-list projection.

use crate::protocol::{
    axes_from_move_dir, ClientPacket, MpValue, DEFAULT_SEND_FREQUENCY_HZ, DEFAULT_TICK_RATE_HZ,
    HEARTBEAT_INTERVAL_MS,
};
use crate::replication::{
    encode_add_players, encode_change_health, encode_chat, encode_do_damage,
    encode_end_game_for_player, encode_enter_ack, encode_get_kill_medals, encode_get_score,
    encode_init_load_round_teams, encode_init_load_round_teams_with_host, encode_init_load_signal,
    encode_io_init, encode_kill_player, encode_ready, encode_remove_player, encode_rounds,
    encode_socket_ping, encode_speech_bubble, encode_start_game, encode_sync_failed,
    encode_sync_player_v27, encode_team_score, encode_text_popup, encode_update_ammo,
    encode_update_leaders, encode_update_players, encode_update_timer, ReplicationTracker,
};
use crate::scoring::{mode_rules_for, MatchPhase, RoundEvent, ScoringState, MODE_TEAMS};
use crate::sim::{
    default_weapon_table, proc_inputs_step, resolve_hitscan_at, set_player_loadout,
    step_vertical, tick_objectives, weapon_fire_direction, PlayerInputStep, PlayerSim,
    SpatialWorld, WeaponDef, STATE_HISTORY_WINDOW_MS,
};
use kr_assets::map_loader::{
    load_custom_map_json, official_map_index, official_map_stem, MapError,
};
use kr_assets::tex_loader::native_assets_dir;
use std::collections::{HashMap, HashSet, VecDeque};
use std::time::{SystemTime, UNIX_EPOCH};

/// Per-connected-client outbound queue and metadata inside a [`Room`].
#[derive(Debug)]
pub struct ClientSlot {
    pub sid: u32,
    pub socket_id: String,
    pub load_received: bool,
    pub joined: bool,
    pub ready: bool,
    pub ping_ms: u32,
    pub last_ping_sent_ms: u64,
    pub next_ping_at_ms: u64,
    pub awaiting_pong: bool,
    /// Timestamp (ms) of the last periodic `"l"` (`SYNC_PLAYER`) sent to this client (`sf = 1 Hz`).
    pub last_sync_sent_ms: u64,
    /// Server-authorized client debug/view toggle flags.
    pub toggles: crate::commands::ClientToggleState,
    pub outbound: VecDeque<Vec<u8>>,
}

/// Authoritative game room hosting a single match instance (`gameId`, e.g. `SSS:fyz64`).
pub struct Room {
    pub game_id: String,
    pub region: String,
    pub max_players: usize,
    pub mode_index: u32,
    pub round_number: u32,
    pub tick_rate: u32,
    pub send_frequency: u32,
    pub tick_count: u32,
    pub world: SpatialWorld,
    pub weapon_table: Vec<WeaponDef>,
    pub scoring: ScoringState,
    pub replication: ReplicationTracker,
    pub players: Vec<PlayerSim>,
    pub clients: HashMap<u32, ClientSlot>,
    next_sid: u32,
    last_timer_sec: i64,
    leaders_dirty: bool,
    /// Two most recent `"k"` (`UPDATE_PLAYERS`) emission timestamps (`prev_k_ms` = `last_sync`,
    /// `last_k_ms` = `new_sync`) for computing the real `span = new_sync - last_sync` (`krunker_link.c:3473`).
    prev_k_ms: Option<u64>,
    last_k_ms: Option<u64>,
    /// Players that disconnected but are still resumable, keyed by their account identity.
    /// A reconnecting client with the same identity is re-bound to the kept slot instead
    /// of spawning a fresh player at a fresh spawn point.
    resumable: HashMap<String, ResumablePlayer>,
    /// Which account owns each connected socket, so a disconnect can keep the slot resumable.
    client_accounts: HashMap<u32, String>,
    /// Server-side ids of the sockets that were resumed into a kept player slot.
    resumed_sids: HashSet<u32>,
    /// Server-driven simulated players keeping the room alive.
    sim_agents: Vec<crate::simbots::SimAgent>,
    /// Whether the simulated players move and fight.
    sim_active: bool,
    /// Runtime bot behaviour toggles controlled by `/togglebot*` slash commands.
    pub bot_flags: crate::simbots::BotControlFlags,
    /// Next unique simulated bot player id (`>= SIM_PLAYER_ID_BASE`).
    next_bot_id: u32,
    /// Saved debug/teleport positions for `/incrementpositionlist` and `/clearpositionlist`.
    pub position_list: Vec<[f64; 3]>,
    /// Next index into `position_list`.
    pub position_list_index: usize,
    /// Persistent numeric variables set via `/ks`.
    pub ks_vars: HashMap<String, f64>,
    /// True when this room was created for or upgraded to a `?sandbox` session (`sbxh`).
    pub is_sandbox: bool,
    /// Socket id of the sandbox/custom host (encoded in S2C `"init"` arg `[5]`).
    pub host_socket_id: Option<String>,
}

/// A player slot kept alive across a disconnect so a reconnecting client resumes the
/// match it left instead of restarting from a spawn point.
#[derive(Debug, Clone)]
pub struct ResumablePlayer {
    /// FRVR account id the slot belongs to.
    pub account_id: String,
    /// Server-side player id.
    pub sid: u32,
    /// Wall-clock ms when the client disconnected.
    pub disconnected_at_ms: u64,
    /// The kept player state.
    pub player: PlayerSim,
}

/// How long a disconnected player stays resumable.
pub const RESUME_GRACE_MS: u64 = 120_000;

/// Real region code of the Ashburn, Virginia backend servers.
pub const DEFAULT_REGION: &str = "VA";

/// Game id of the room that is always present and prewarmed with simulated players.
pub const DEFAULT_LOBBY_GAME_ID: &str = "VA:fyz64";

/// Resolve a configured or requested region to the real backend region code.
///
/// The legacy `"sss"` placeholder ("EU Super Secret Servers", Frankfurt) was
/// historically hardcoded in defaults and in systemd flags; resolve it (and
/// empty values) to `DEFAULT_REGION` (`"VA"`).
pub fn resolve_backend_region(region: &str) -> String {
    let trimmed = region.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("sss") {
        DEFAULT_REGION.to_string()
    } else {
        trimmed.to_string()
    }
}

/// Map a backend region code (`"VA"`) to the client display-table key (`"us-nj"`).
/// `kr_app` WASM looks up the region string in its compiled `hf`/`Vu` tables,
/// which have `"us-nj"` ("New York") and omit `"VA"`.
pub fn client_region(region: &str) -> &str {
    if region.eq_ignore_ascii_case("va") {
        "us-nj"
    } else {
        region
    }
}

/// Build the default lobby `gameId` for `region` (e.g. `"VA:fyz64"`).
pub fn default_lobby_game_id(region: &str) -> String {
    let code = resolve_backend_region(region);
    format!("{}:fyz64", code.to_ascii_uppercase())
}

/// Rewrite a legacy `SSS:` room prefix to the real backend region prefix.
pub fn normalize_legacy_game_id(game_id: &str, region: &str) -> String {
    if let Some((prefix, rest)) = game_id.split_once(':') {
        if prefix.eq_ignore_ascii_case("sss") {
            let code = resolve_backend_region(region);
            return format!("{}:{rest}", code.to_ascii_uppercase());
        }
    }
    game_id.to_string()
}

impl Room {
    pub fn new(game_id: impl Into<String>, region: impl Into<String>, tick_rate: u32) -> Self {
        Self::with_world(game_id, region, tick_rate, SpatialWorld::load_default_burg())
    }

    /// Build a room whose map comes from `map_hint` (see `SpatialWorld::load_for_hint`).
    /// Logs the resolved map so a server and client disagreement is visible in the journal.
    pub fn try_new(
        game_id: impl Into<String>,
        region: impl Into<String>,
        tick_rate: u32,
        map_hint: Option<&str>,
    ) -> Result<Self, MapError> {
        let game_id = game_id.into();
        let world = SpatialWorld::load_for_hint(map_hint)?;
        let stem = official_map_stem(world.map_index).unwrap_or("?");
        let path = native_assets_dir()
            .join("maps")
            .join("official")
            .join(format!("{stem}.json"));
        let bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        eprintln!(
            "kr-server: room {game_id} map_index={} name={} file={} bytes={bytes} spawns={} colliders={}",
            world.map_index,
            world.map_name,
            path.display(),
            world.spawns.len(),
            world.colliders.len()
        );
        Ok(Self::with_world(game_id, region, tick_rate, world))
    }

    fn with_world(
        game_id: impl Into<String>,
        region: impl Into<String>,
        tick_rate: u32,
        world: SpatialWorld,
    ) -> Self {
        let game_id = game_id.into();
        let is_sandbox = game_id.starts_with("SBX:");
        Self {
            game_id,
            region: region.into(),
            max_players: 8,
            mode_index: 0,
            round_number: 1,
            tick_rate: tick_rate.max(1),
            send_frequency: DEFAULT_SEND_FREQUENCY_HZ.min(tick_rate.max(1)).max(1),
            tick_count: 0,
            world,
            weapon_table: default_weapon_table(),
            scoring: {
                let mut sc = ScoringState::default();
                sc.spawn_rng = now_ms() ^ 0x9e37_79b9_7f4a_7c15;
                sc
            },
            replication: ReplicationTracker::default(),
            players: Vec::new(),
            clients: HashMap::new(),
            next_sid: 1,
            last_timer_sec: -1,
            leaders_dirty: false,
            prev_k_ms: None,
            last_k_ms: None,
            resumable: HashMap::new(),
            client_accounts: HashMap::new(),
            resumed_sids: HashSet::new(),
            sim_agents: Vec::new(),
            sim_active: true,
            bot_flags: crate::simbots::BotControlFlags::default(),
            next_bot_id: crate::simbots::SIM_PLAYER_ID_BASE,
            position_list: Vec::new(),
            position_list_index: 0,
            ks_vars: HashMap::new(),
            is_sandbox,
            host_socket_id: None,
        }
    }

    #[cfg(test)]
    pub(crate) fn with_world_for_test(
        game_id: impl Into<String>,
        region: impl Into<String>,
        tick_rate: u32,
        world: SpatialWorld,
    ) -> Self {
        Self::with_world(game_id, region, tick_rate, world)
    }

    pub(crate) fn alloc_bot_id(&mut self) -> u32 {
        let mut id = self.next_bot_id.max(crate::simbots::SIM_PLAYER_ID_BASE);
        while self.players.iter().any(|p| p.id == id) {
            id = id.wrapping_add(1);
        }
        self.next_bot_id = id.wrapping_add(1);
        id
    }

    pub(crate) fn sim_agents_mut(&mut self) -> &mut Vec<crate::simbots::SimAgent> {
        &mut self.sim_agents
    }

    pub(crate) fn set_sim_active(&mut self, active: bool) {
        self.sim_active = active;
    }

    pub(crate) fn mark_leaders_dirty(&mut self) {
        self.leaders_dirty = true;
    }

    /// Fill the room with server-driven simulated players so the map always has traffic.
    ///
    /// The simulated players are normal [`PlayerSim`] entries: they are replicated to
    /// clients with the same `"0"` / `"k"` frames as human players and they score through
    /// the same scoring path.
    pub fn enable_simulated_players(&mut self, cfg: &crate::simbots::SimConfig) {
        if cfg.count == 0 {
            self.sim_agents.clear();
            return;
        }
        let spawned = crate::simbots::spawn_simulated_players(cfg, &self.world, &self.weapon_table);
        self.sim_agents = spawned.iter().map(|(_, agent)| agent.clone()).collect();
        self.sim_active = cfg.active;
        for (player, _) in spawned {
            if player.id >= self.next_bot_id {
                self.next_bot_id = player.id.wrapping_add(1);
            }
            self.players.push(player);
        }
        eprintln!(
            "kr-server: room {} prewarmed with {} simulated players (active={})",
            self.game_id,
            self.sim_agents.len(),
            self.sim_active
        );
    }

    pub fn player_count(&self) -> usize {
        self.players.len()
    }

    /// Connect a new WebSocket client and enqueue ONLY the pre-load handshake:
    /// 1. `io-init` `[socket_id]` (`0x00`)
    /// 2. `load` `[]` (`0x0F`) — waits for client C2S `["load"]` before sending `init`
    /// (`KrunkNative/client/src/net/krunker_link.c:3094-3101`).
    ///
    /// When `account_id` names a player that disconnected inside the resume grace window,
    /// the old player slot is re-bound to the new socket: the client picks the match up
    /// where it left off instead of spawning at a fresh spawn point.
    pub fn add_client(&mut self, client_key: Option<&str>) -> u32 {
        self.add_client_with_account(client_key, None)
    }

    /// [`Room::add_client`] with an account identity, enabling resume across reconnects.
    pub fn add_client_with_account(
        &mut self,
        client_key: Option<&str>,
        account_id: Option<&str>,
    ) -> u32 {
        let sid = self.next_sid;
        self.next_sid = self.next_sid.wrapping_add(1);
        let socket_id = client_key
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("sock-{sid}"));

        // Resume: rebind the kept player slot to this socket when the same account
        // reconnects inside the grace window.
        let resumed = account_id
            .filter(|a| !a.is_empty())
            .and_then(|a| self.resumable.remove(a));

        let now = now_ms();
        let mut outbound = VecDeque::new();
        outbound.push_back(encode_io_init(&socket_id));
        outbound.push_back(encode_init_load_signal());

        self.clients.insert(
            sid,
            ClientSlot {
                sid,
                socket_id,
                load_received: false,
                joined: false,
                ready: false,
                ping_ms: 0,
                last_ping_sent_ms: now,
                next_ping_at_ms: now + HEARTBEAT_INTERVAL_MS,
                awaiting_pong: false,
                last_sync_sent_ms: 0,
                toggles: crate::commands::ClientToggleState::default(),
                outbound,
            },
        );

        if let Some(kept) = resumed {
            // Move the kept player onto the new server-side id and drop the old socket.
            let mut player = kept.player;
            player.id = sid;
            if let Some(idx) = self.players.iter().position(|p| p.id == kept.sid) {
                self.players[idx] = player.clone();
            } else {
                self.players.push(player.clone());
            }
            self.replication.remove_player(kept.sid);
            self.leaders_dirty = true;
            eprintln!(
                "kr-server: room {} resumed account {} into sid {sid} (was sid {})",
                self.game_id, kept.account_id, kept.sid
            );
            // Drop the stale client slot for the old socket.
            self.clients.remove(&kept.sid);
            self.resumed_sids.insert(sid);
        }

        sid
    }

    /// Account identity currently bound to a socket, used to keep the player resumable.
    pub fn account_for_client(&self, sid: u32) -> Option<&str> {
        self.client_accounts.get(&sid).map(|s| s.as_str())
    }

    /// The player slot this socket was resumed into, if the socket resumed one.
    ///
    /// A resumed client needs this to learn its own position: the server keeps the slot
    /// state, but the new socket has never been told where that slot is.
    pub fn resumed_player(&self, sid: u32) -> Option<&PlayerSim> {
        if !self.resumed_sids.contains(&sid) {
            return None;
        }
        self.players.iter().find(|p| p.id == sid)
    }

    /// Remember which account owns a socket, so a later disconnect can keep the slot.
    pub fn set_client_account(&mut self, sid: u32, account_id: Option<&str>) {
        match account_id {
            Some(a) if !a.is_empty() => {
                self.client_accounts.insert(sid, a.to_string());
            }
            _ => {
                self.client_accounts.remove(&sid);
            }
        }
    }

    /// Remove a disconnected client and broadcast `"2"` (`REMOVE_PLAYER`).
    ///
    /// A player bound to an account is kept as resumable for [`RESUME_GRACE_MS`] instead of
    /// being deleted, so a reconnecting client resumes the match it left.
    pub fn remove_client(&mut self, sid: u32) {
        self.clients.remove(&sid);
        let account_id = self.client_accounts.remove(&sid);
        let was_player = self.players.iter().any(|p| p.id == sid);
        let keep = match account_id.as_deref() {
            Some(account) if was_player => {
                if let Some(player) = self.players.iter().find(|p| p.id == sid).cloned() {
                    self.resumable.insert(
                        account.to_string(),
                        ResumablePlayer {
                            account_id: account.to_string(),
                            sid,
                            disconnected_at_ms: now_ms(),
                            player,
                        },
                    );
                    true
                } else {
                    false
                }
            }
            _ => false,
        };
        if !keep {
            self.players.retain(|p| p.id != sid);
            self.replication.remove_player(sid);
        }
        if was_player {
            self.leaders_dirty = true;
            self.broadcast(encode_remove_player(sid));
        }
    }

    /// Drop resumable slots whose grace window has expired.
    pub fn expire_resumable(&mut self) {
        let now = now_ms();
        let expired: Vec<String> = self
            .resumable
            .iter()
            .filter(|(_, r)| now.saturating_sub(r.disconnected_at_ms) > RESUME_GRACE_MS)
            .map(|(k, _)| k.clone())
            .collect();
        for account in expired {
            if let Some(kept) = self.resumable.remove(&account) {
                eprintln!(
                    "kr-server: room {} resume window expired for account {} (sid {})",
                    self.game_id, account, kept.sid
                );
            }
        }
    }

    /// Drain all queued S2C frames for `sid`.
    pub fn drain_outbound(&mut self, sid: u32) -> Vec<Vec<u8>> {
        if let Some(slot) = self.clients.get_mut(&sid) {
            slot.outbound.drain(..).collect()
        } else {
            Vec::new()
        }
    }

    pub(crate) fn send_to(&mut self, sid: u32, frame: Vec<u8>) {
        if let Some(slot) = self.clients.get_mut(&sid) {
            slot.outbound.push_back(frame);
        }
    }

    pub(crate) fn broadcast(&mut self, frame: Vec<u8>) {
        for slot in self.clients.values_mut() {
            if slot.load_received {
                slot.outbound.push_back(frame.clone());
            }
        }
    }

    /// Parse and execute a leading-slash chat command sent by `sid`.
    pub fn handle_slash_command(
        &mut self,
        sid: u32,
        raw: &str,
    ) -> crate::commands::CommandResult {
        crate::commands::execute_slash_command(self, sid, raw)
    }

    /// Process a decoded C2S packet from `sid`.
    pub fn handle_packet(&mut self, sid: u32, pkt: ClientPacket) {
        self.scoring.mode_index = self.mode_index;
        match pkt {
            ClientPacket::EnterGame {
                class_index,
                team,
                spectate,
                name,
            } => {
                if spectate {
                    if let Some(slot) = self.clients.get_mut(&sid) {
                        slot.ready = true;
                    }
                    return;
                }
                let player_name = name.unwrap_or_else(|| format!("Guest_{sid}"));
                let assigned_team = self.scoring.pick_team(&self.players, team.unwrap_or(0));
                let tie_pick = self.scoring.spawn_counter;
                self.scoring.spawn_counter = self.scoring.spawn_counter.wrapping_add(1);
                let (spawn, spawn_yaw) = self.world.select_spawn_point_with_yaw(
                    sid,
                    assigned_team,
                    &self.players,
                    false,
                    tie_pick,
                );
                let mut player =
                    PlayerSim::new_with_yaw(sid, player_name, assigned_team, spawn, spawn_yaw);
                let primary_wid = match class_index {
                    0 => 1,   // Triggerman -> Assault Rifle
                    1 => 0,   // Hunter -> Sniper Rifle
                    2 => 3,   // Run N Gun -> Submachine Gun
                    3 => 6,   // Spray N Pray -> Machine Gun
                    4 => 5,   // Vince -> Shotgun
                    5 => 4,   // Detective -> Revolver
                    6 => 7,   // Marksman -> Semi Auto
                    7 => 8,   // Rocketeer -> Rocket Launcher
                    8 => 9,   // Agent -> Akimbo Uzi
                    9 => 12,  // Runner -> Combat Knife
                    10 => 10, // Deagler -> Desert Eagle
                    11 => 13, // Bowman -> Crossbow
                    12 => 14, // Commando -> Famas
                    _ => 1,
                };
                set_player_loadout(
                    &mut player,
                    &self.weapon_table,
                    None,
                    false,
                    class_index,
                    &[Some(primary_wid)],
                );
                player.class_index = class_index;
                player.record_state(now_ms());

                // Replace if already present, else insert
                if let Some(existing) = self.players.iter_mut().find(|p| p.id == sid) {
                    *existing = player.clone();
                } else {
                    self.players.push(player.clone());
                }
                let sock = self
                    .clients
                    .get_mut(&sid)
                    .map(|c| {
                        c.joined = true;
                        c.ready = true;
                        c.last_sync_sent_ms = 0;
                        c.socket_id.clone()
                    })
                    .unwrap_or_default();

                // Acknowledge en ("frs"), start life ("start"), broadcast ADD_PLAYERS ("0", stride 53),
                // and send initial SYNC_PLAYER ("l") + UPDATE_TIMER ("t")
                self.leaders_dirty = true;
                let (sec, timer_state) = match self.scoring.phase {
                    MatchPhase::Ended => (self.scoring.intermission_left_s.ceil() as i64, 1),
                    _ => (self.scoring.time_left_s as i64, 0),
                };
                self.send_to(sid, encode_enter_ack());
                self.send_to(sid, encode_start_game(sec, assigned_team, false, class_index));
                let add_frame = encode_add_players(&[(&sock, &player)]);
                self.broadcast(add_frame);
                self.send_to(sid, encode_sync_player_v27(&player, 0));
                self.send_to(sid, encode_update_ammo(&player));
                self.send_to(sid, encode_update_timer(sec, timer_state));
            }
            ClientPacket::InputBatch(frames) => {
                if frames.is_empty() {
                    return;
                }
                // Match shipped game.c:1118: no player sim, shots, or death while end_timer > 0.
                // Also skip dead players so their queued "q" frames do not trigger "f" [6] spam.
                let phase_active = self.scoring.phase == MatchPhase::Active;
                // When client sends resync=1, it is already resyncing in reply to "f" — do NOT re-emit "f"!
                let mut emit_sync_failed = false;
                let mut fell_to_death = false;
                let mut ammo_changed = false;
                let mut shots: Vec<(i64, [f64; 3], [f64; 3], Option<u64>, Option<f64>)> = Vec::new();
                let mut synced_player: Option<PlayerSim> = None;

                if let Some(p) = self.players.iter_mut().find(|p| p.id == sid) {
                    // Bug 4 fix: reject replayed "q" windows whose seq <= last_input_seq (never double-execute or roll back)
                    if !frames[0].resync
                        && p.last_input_seq > 0
                        && frames[0].seq <= p.last_input_seq
                    {
                        return;
                    }
                    if !phase_active || !p.alive {
                        if let Some(last) = frames.last() {
                            if last.resync || last.seq >= p.last_input_seq {
                                p.last_input_seq = last.seq;
                            }
                        }
                        return;
                    }
                    // Expected firstIsn is last_input_seq + 1 unless client is explicitly resyncing (resync=1)
                    if !frames[0].resync
                        && p.last_input_seq > 0
                        && frames[0].seq != p.last_input_seq.wrapping_add(1)
                    {
                        emit_sync_failed = true;
                    }
                    for f in &frames {
                        let dt = (f.delta_ms / 1000.0).clamp(0.001, 0.033);
                        let (forward, right) = axes_from_move_dir(f.move_dir);
                        let weapon_slot = if f.weapon_swap > 0 {
                            Some((f.weapon_swap - 1) as u8)
                        } else {
                            None
                        };
                        let step = PlayerInputStep {
                            seq: f.seq,
                            forward,
                            right,
                            yaw: f.y_dire as f32,
                            pitch: f.x_dire as f32,
                            scope: f.scope,
                            jump: f.jump,
                            crouch: f.crouch,
                            reload: f.reload,
                            scroll: f.scroll,
                            weapon_slot,
                            slowdown: f.slowdown,
                            reset: f.reset,
                            interact: f.interact,
                        };
                        proc_inputs_step(p, &step, &self.world, &self.weapon_table, dt);
                        if f.reload {
                            ammo_changed = true;
                        }
                        p.input_applied_this_tick = true;
                        p.last_input_at_ms = now_ms();
                        if p.y <= self.world.death_y && !p.god_mode && !p.noclip {
                            fell_to_death = true;
                            break;
                        }
                        if f.shoot && p.alive && p.fire_cooldown <= 0.0 {
                            let wid = p.active_weapon_id();
                            let wdef = self
                                .weapon_table
                                .get(wid.max(0) as usize)
                                .copied()
                                .unwrap_or(self.weapon_table[1]);
                            p.fire_cooldown = wdef.fire_cooldown_s;
                            let origin = p.eye_pos();
                            let dir = weapon_fire_direction(p.yaw, p.pitch);
                            shots.push((wid, origin, dir, f.sync_tim_ms, f.sync_prg));
                        }
                    }
                    synced_player = Some(p.clone());
                }

                if fell_to_death {
                    self.kill_player_by_world(sid);
                    return;
                }

                for (wid, origin, dir, sync_tim_ms, sync_prg) in shots {
                    self.resolve_shot(sid, wid, origin, dir, sync_tim_ms, sync_prg);
                }
                if let Some(p) = synced_player {
                    let now = now_ms();
                    let (ping_ms, should_sync) = self
                        .clients
                        .get_mut(&sid)
                        .map(|c| {
                            let force = emit_sync_failed || frames[0].resync;
                            let due = force
                                || c.last_sync_sent_ms == 0
                                || now.saturating_sub(c.last_sync_sent_ms) >= 1_000;
                            if due {
                                c.last_sync_sent_ms = now;
                            }
                            (c.ping_ms, due)
                        })
                        .unwrap_or((0, false));
                    if emit_sync_failed {
                        self.send_to(sid, encode_sync_failed(6));
                    }
                    if should_sync {
                        self.send_to(sid, encode_sync_player_v27(&p, ping_ms));
                    }
                    if ammo_changed {
                        self.send_to(sid, encode_update_ammo(&p));
                    }
                }
            }
            ClientPacket::Input {
                resync,
                seq,
                delta_ms,
                x_dire,
                y_dire,
                move_dir,
                shoot,
                scope,
                jump,
                reload,
                crouch,
                scroll,
                weapon_swap,
                slowdown,
                reset,
                interact,
            } => {
                let dt = (delta_ms / 1000.0).clamp(0.001, 0.033);
                let (forward, right) = axes_from_move_dir(move_dir);
                let weapon_slot = if weapon_swap > 0 {
                    Some((weapon_swap - 1) as u8)
                } else {
                    None
                };
                let step = PlayerInputStep {
                    seq,
                    forward,
                    right,
                    yaw: y_dire as f32,
                    pitch: x_dire as f32,
                    scope,
                    jump,
                    crouch,
                    reload,
                    scroll,
                    weapon_slot,
                    slowdown,
                    reset,
                    interact,
                };

                let phase_active = self.scoring.phase == MatchPhase::Active;
                let mut shot_info: Option<(i64, [f64; 3], [f64; 3])> = None;
                let mut synced_player: Option<PlayerSim> = None;
                let mut needs_resync = resync;
                let mut fell_to_death = false;

                if let Some(p) = self.players.iter_mut().find(|p| p.id == sid) {
                    if !phase_active || !p.alive {
                        if resync || seq >= p.last_input_seq {
                            p.last_input_seq = seq;
                        }
                        return;
                    }
                    if p.last_input_seq > 0 && seq != p.last_input_seq.wrapping_add(1) {
                        needs_resync = true;
                    }
                    proc_inputs_step(p, &step, &self.world, &self.weapon_table, dt);
                    p.input_applied_this_tick = true;
                    p.last_input_at_ms = now_ms();
                    if p.y <= self.world.death_y && !p.god_mode && !p.noclip {
                        fell_to_death = true;
                    } else if shoot && p.alive && p.fire_cooldown <= 0.0 {
                        let wid = p.active_weapon_id();
                        let wdef = self
                            .weapon_table
                            .get(wid.max(0) as usize)
                            .copied()
                            .unwrap_or(self.weapon_table[1]);
                        p.fire_cooldown = wdef.fire_cooldown_s;
                        let origin = p.eye_pos();
                        let dir = weapon_fire_direction(p.yaw, p.pitch);
                        shot_info = Some((wid, origin, dir));
                    }
                    synced_player = Some(p.clone());
                }

                if fell_to_death {
                    self.kill_player_by_world(sid);
                    return;
                }

                if let Some((wid, origin, dir)) = shot_info {
                    self.resolve_shot(sid, wid, origin, dir, None, None);
                }

                if let Some(p) = synced_player {
                    let now = now_ms();
                    let (ping_ms, should_sync) = self
                        .clients
                        .get_mut(&sid)
                        .map(|c| {
                            let due = needs_resync
                                || c.last_sync_sent_ms == 0
                                || now.saturating_sub(c.last_sync_sent_ms) >= 1_000;
                            if due {
                                c.last_sync_sent_ms = now;
                            }
                            (c.ping_ms, due)
                        })
                        .unwrap_or((0, false));
                    if needs_resync {
                        // Desync recovery (`krunker_link.c:3121-3144`): emit "f" SYNC_FAILED + "l" SYNC_PLAYER
                        self.send_to(sid, encode_sync_failed(6));
                        self.send_to(sid, encode_sync_player_v27(&p, ping_ms));
                        let sec = self.scoring.time_left_s.ceil() as i64;
                        self.send_to(sid, encode_update_timer(sec, 0));
                    } else if should_sync {
                        self.send_to(sid, encode_sync_player_v27(&p, ping_ms));
                    }
                }
            }
            ClientPacket::SocketPong => {
                let now = now_ms();
                if let Some(slot) = self.clients.get_mut(&sid) {
                    if slot.awaiting_pong {
                        slot.ping_ms = now.saturating_sub(slot.last_ping_sent_ms) as u32;
                        slot.awaiting_pong = false;
                        slot.next_ping_at_ms = now + HEARTBEAT_INTERVAL_MS;
                    }
                }
            }
            ClientPacket::SyncPong { .. } => {}
            ClientPacket::Chat { message } => {
                let trimmed_raw = message.trim();
                if trimmed_raw.starts_with('/') {
                    let _ = self.handle_slash_command(sid, trimmed_raw);
                    return;
                }
                let sender = self
                    .players
                    .iter()
                    .find(|p| p.id == sid)
                    .map(|p| p.name.clone())
                    .unwrap_or_else(|| format!("Guest_{sid}"));
                let trimmed: String = trimmed_raw.chars().take(70).collect();
                if !trimmed.is_empty() {
                    self.broadcast(encode_chat(&sender, &trimmed));
                }
            }
            ClientPacket::Load => {
                self.send_init_handshake(sid, false);
            }
            ClientPacket::SandboxHost { payload } => {
                self.is_sandbox = true;
                if let Some(sock) = self.clients.get(&sid).map(|c| c.socket_id.clone()) {
                    self.host_socket_id = Some(sock);
                }
                self.apply_sandbox_host_payload(&payload);
                self.send_init_handshake(sid, true);
            }
            ClientPacket::SpeechBubble { kind, arg } => {
                if kind == "welc" {
                    let msg = match arg.as_deref().filter(|s| !s.is_empty()) {
                        Some(name) => format!("Welcome back {name}"),
                        None => "Welcome to Krunk".to_string(),
                    };
                    self.send_to(sid, encode_speech_bubble(&msg, 3000, false));
                }
            }
            ClientPacket::CaptchaResponse { .. }
            | ClientPacket::CheatCheckResponse { .. }
            | ClientPacket::Other { .. } => {}
        }
    }

    /// Apply optional map/mode overrides carried in a C2S `["sbxh", payload]` frame.
    fn apply_sandbox_host_payload(&mut self, payload: &MpValue) {
        match payload {
            MpValue::Str(s) => {
                let trimmed = s.trim();
                if trimmed.starts_with('{') {
                    if let Ok(map) = load_custom_map_json(trimmed) {
                        self.world = SpatialWorld::from_arena_map(self.world.map_index, &map);
                    }
                } else if !trimmed.is_empty() {
                    if let Ok(w) = SpatialWorld::load_map(trimmed) {
                        self.world = w;
                    }
                }
            }
            MpValue::Uint(idx) => {
                if let Ok(w) = SpatialWorld::load_official(*idx as u32) {
                    self.world = w;
                }
            }
            MpValue::Int(idx) if *idx >= 0 => {
                if let Ok(w) = SpatialWorld::load_official(*idx as u32) {
                    self.world = w;
                }
            }
            MpValue::Map(entries) => {
                for (k, v) in entries {
                    let Some(ks) = k.as_str() else { continue };
                    match ks {
                        "rawMapData" | "mapData" => {
                            if let Some(s) = v.as_str() {
                                if let Ok(map) = load_custom_map_json(s) {
                                    self.world =
                                        SpatialWorld::from_arena_map(self.world.map_index, &map);
                                }
                            }
                        }
                        "map" | "mapIndex" => {
                            if let Some(idx) = v.as_u64() {
                                if let Ok(w) = SpatialWorld::load_official(idx as u32) {
                                    self.world = w;
                                }
                            } else if let Some(s) = v.as_str() {
                                if let Ok(w) = SpatialWorld::load_map(s) {
                                    self.world = w;
                                }
                            }
                        }
                        "mode" | "modeIndex" => {
                            if let Some(m) = v.as_u64() {
                                self.mode_index = m as u32;
                                self.scoring.mode_index = self.mode_index;
                            }
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    /// Emit the initial `init` + `ready` + `t` + `pi` + `0` + `7` handshake for either
    /// C2S `"load"` or C2S `"sbxh"` (sandbox host).
    fn send_init_handshake(&mut self, sid: u32, force_reinit: bool) {
        let already_loaded = self
            .clients
            .get(&sid)
            .map(|c| c.load_received)
            .unwrap_or(false);
        let existing_frame = {
            let existing: Vec<(&str, &PlayerSim)> = self
                .players
                .iter()
                .map(|p| {
                    let sock = self
                        .clients
                        .get(&p.id)
                        .map(|c| c.socket_id.as_str())
                        .unwrap_or("");
                    (sock, p)
                })
                .collect();
            encode_add_players(&existing)
        };
        if already_loaded && !force_reinit {
            // Late/duplicate `load` is idempotent: NEVER re-send `init`; only refresh `0` player list.
            self.send_to(sid, existing_frame);
            return;
        }
        let now = now_ms();
        if let Some(slot) = self.clients.get_mut(&sid) {
            slot.load_received = true;
            slot.awaiting_pong = true;
            slot.last_ping_sent_ms = now;
            slot.next_ping_at_ms = now + HEARTBEAT_INTERVAL_MS;
        }
        let (sec, timer_state) = match self.scoring.phase {
            MatchPhase::Ended => (self.scoring.intermission_left_s.ceil() as i64, 1),
            _ => (self.scoring.time_left_s as i64, 0),
        };
        let round_id = format!("round-{}", self.round_number);
        let init_frame = if self.is_sandbox {
            if self.host_socket_id.is_none() {
                if let Some(sock) = self.clients.get(&sid).map(|c| c.socket_id.clone()) {
                    self.host_socket_id = Some(sock);
                }
            }
            encode_init_load_round_teams_with_host(
                self.world.map_index,
                self.mode_index,
                &self.world.map_name,
                self.tick_rate,
                &self.game_id,
                &round_id,
                (self.scoring.match_duration_s * 1000.0) as u64,
                &self.scoring.team_scores,
                self.host_socket_id.as_deref(),
                false,
            )
        } else {
            encode_init_load_round_teams(
                self.world.map_index,
                self.mode_index,
                &self.world.map_name,
                self.tick_rate,
                &self.game_id,
                &round_id,
                (self.scoring.match_duration_s * 1000.0) as u64,
                &self.scoring.team_scores,
            )
        };
        self.send_to(sid, init_frame);
        self.send_to(sid, encode_ready());
        self.send_to(sid, encode_update_timer(sec, timer_state));
        self.send_to(sid, encode_socket_ping());
        self.send_to(sid, existing_frame);
        // A resumed client owns a kept player slot. The new socket has never
        // been told where that slot is, so send its state now. Without this the
        // client sits at the origin until the next EnterGame.
        if let Some(player) = self.resumed_player(sid) {
            self.send_to(sid, encode_sync_player_v27(player, 0));
        }
        if !self.players.is_empty() {
            let refs: Vec<&PlayerSim> = self.players.iter().collect();
            self.send_to(sid, encode_update_leaders(&refs));
        }
    }

    /// Resolve an authoritative hitscan shot (`IDA 0x1002680` + `0x100aa70`) with lag-compensated
    /// `syncTimes` rewind: `target_ms = servTim - prg * span` (`krunker_link.c:3470-3477`: `prg`
    /// runs BACKWARD from `new_sync` toward `last_sync`), where `span = last_k_ms - prev_k_ms`
    /// (falling back to `1000 / tick_rate` if < 2 `"k"` ticks have been sent), clamped to
    /// `[now - 500 ms, now]` (`GAME_STATE_HISTORY = 500 ms`, `player.c:2993`).
    fn resolve_shot(
        &mut self,
        shooter_id: u32,
        wid: i64,
        origin: [f64; 3],
        dir: [f64; 3],
        sync_tim_ms: Option<u64>,
        sync_prg: Option<f64>,
    ) {
        if self.scoring.phase != MatchPhase::Active {
            return;
        }
        let wdef = self
            .weapon_table
            .get(wid.max(0) as usize)
            .copied()
            .unwrap_or(self.weapon_table[1]);
        let rewind_ms = sync_tim_ms.map(|tim| {
            let now = now_ms() as f64;
            let span_ms = match (self.prev_k_ms, self.last_k_ms) {
                (Some(prev), Some(last)) if last > prev => (last - prev) as f64,
                _ => 1000.0 / f64::from(self.tick_rate.max(1)),
            };
            let prg = sync_prg.unwrap_or(0.0).clamp(0.0, 1.0);
            let raw = (tim as f64) - prg * span_ms;
            raw.clamp(now - (STATE_HISTORY_WINDOW_MS as f64), now)
        });
        let Some(hit) = resolve_hitscan_at(
            shooter_id,
            origin,
            dir,
            &wdef,
            &self.world,
            &self.players,
            rewind_ms,
        ) else {
            return;
        };

        let norm_dist = hit.distance / wdef.range.max(1.0);
        let killer_team = self
            .players
            .iter()
            .find(|p| p.id == shooter_id)
            .map(|p| p.team)
            .unwrap_or(0);
        let prev_team_score = (killer_team > 0 && usize::from(killer_team) < MODE_TEAMS)
            .then(|| self.scoring.team_scores[usize::from(killer_team)]);
        let kill_rec = self.scoring.apply_damage(
            &mut self.players,
            shooter_id,
            hit.target_id,
            wid,
            Some(&wdef),
            norm_dist,
            hit.damage,
            hit.headshot,
        );
        let killed = kill_rec.is_some();

        // "4" DO_DAMAGE to shooter
        self.send_to(
            shooter_id,
            encode_do_damage(hit.target_id, hit.damage, hit.headshot, killed, false, false),
        );

        // "h" CHANGE_HEALTH to victim (and observers)
        if let Some(victim) = self.players.iter().find(|p| p.id == hit.target_id) {
            let hp = victim.health;
            self.send_to(
                hit.target_id,
                encode_change_health(hp, None, origin[0], origin[2], false, false),
            );
        }

        // If lethal: send "6" GET_KILL BEFORE "3" KILL_PLAYER (`krunker_link.c:808, 1218`), then "5" GET_SCORE and "ts" TEAM_SCORE
        if let Some(rec) = kill_rec {
            let victim_deaths = self
                .players
                .iter()
                .find(|p| p.id == rec.victim_id)
                .map(|p| p.deaths)
                .unwrap_or(1);
            let (killer_class, killer_kills) = self
                .players
                .iter()
                .find(|p| p.id == rec.killer_id)
                .map(|p| (p.class_index, p.kills))
                .unwrap_or((0, 1));
            self.send_to(
                rec.killer_id,
                encode_get_kill_medals(&rec.medals, killer_kills),
            );
            self.broadcast(encode_kill_player(&rec, victim_deaths));
            self.send_to(
                rec.killer_id,
                encode_get_score(rec.score_delta, false, rec.killer_score, killer_class),
            );
            if let Some(prev_ts) = prev_team_score {
                let new_ts = self.scoring.team_scores[usize::from(killer_team)];
                if new_ts != prev_ts {
                    self.broadcast(encode_team_score(Some((killer_team, new_ts))));
                }
            }
            self.leaders_dirty = true;
        }
    }

    /// Kill a player who crossed `world.death_y`. Shipped `game.c:1126-1129` calls
    /// `player_kill(player, NULL, NULL, 0)` directly without `player_change_health`, so no `"h"`
    /// packet precedes `"3"`, `killer_sid` is `0` (`krunker_link.c:786-789`), and `wId` is `-1`
    /// (`player.c:3859`). Broadcasts `"3"` to the entire room (`NET_TARGET_ALL`, `player.c:3964`).
    fn kill_player_by_world(&mut self, sid: u32) {
        if self.scoring.phase != MatchPhase::Active {
            return;
        }
        if self
            .players
            .iter()
            .any(|p| p.id == sid && (p.god_mode || p.noclip))
        {
            return;
        }
        self.kill_player_by_world_force(sid);
    }

    /// Kill a player immediately via world attribution (`killer_id = 0`, `weapon_idx = -1`),
    /// used by `/die` and `kill_player_by_world`.
    pub(crate) fn kill_player_by_world_force(&mut self, sid: u32) {
        let rules = mode_rules_for(self.mode_index);
        let Some(p) = self.players.iter_mut().find(|p| p.id == sid) else {
            return;
        };
        if !p.alive {
            return;
        }
        p.alive = false;
        p.health = 0;
        p.deaths += 1;
        p.streak = 0;
        p.kill_streak = 0;
        p.last_killer_id = 0;
        if !self.scoring.no_streaks && !rules.no_streaks {
            p.death_streak += 1;
        }
        p.respawn_timer = self.scoring.respawn_delay_s;
        self.scoring.kill_count = self.scoring.kill_count.saturating_add(1);
        let victim_deaths = p.deaths;
        let victim_name = p.name.clone();
        let rec = crate::scoring::KillRecord {
            killer_id: 0,
            killer_name: String::new(),
            victim_id: sid,
            victim_name,
            weapon_idx: -1,
            headshot: false,
            killer_score: 0,
            score_delta: 0,
            medals: Vec::new(),
        };
        self.broadcast(encode_kill_player(&rec, victim_deaths));
    }

    /// Kill `victim_sid` credited to `killer_sid` (used by `/dietoenemy`), bypassing `god_mode`
    /// for the explicit self-kill command and emitting `"6"`, `"3"`, `"5"`, and `"ts"`.
    pub(crate) fn kill_player_by_enemy(&mut self, victim_sid: u32, killer_sid: u32) {
        let Some(vidx) = self.players.iter().position(|p| p.id == victim_sid && p.alive) else {
            return;
        };
        let prev_god = self.players[vidx].god_mode;
        self.players[vidx].god_mode = false;
        let lethal_dmg = self.players[vidx].health.max(100);
        let (killer_wid, killer_team) = self
            .players
            .iter()
            .find(|p| p.id == killer_sid)
            .map(|p| (p.active_weapon_id(), p.team))
            .unwrap_or((1, 0));
        let wdef = self
            .weapon_table
            .get(killer_wid.max(0) as usize)
            .copied();
        let prev_team_score = (killer_team > 0 && usize::from(killer_team) < MODE_TEAMS)
            .then(|| self.scoring.team_scores[usize::from(killer_team)]);
        let kill_rec = self.scoring.apply_damage(
            &mut self.players,
            killer_sid,
            victim_sid,
            killer_wid,
            wdef.as_ref(),
            0.2,
            lethal_dmg,
            false,
        );
        if let Some(p) = self.players.iter_mut().find(|p| p.id == victim_sid) {
            p.god_mode = prev_god;
        }
        if let Some(rec) = kill_rec {
            let victim_deaths = self
                .players
                .iter()
                .find(|p| p.id == rec.victim_id)
                .map(|p| p.deaths)
                .unwrap_or(1);
            let (killer_class, killer_kills) = self
                .players
                .iter()
                .find(|p| p.id == rec.killer_id)
                .map(|p| (p.class_index, p.kills))
                .unwrap_or((0, 1));
            self.send_to(
                rec.killer_id,
                encode_get_kill_medals(&rec.medals, killer_kills),
            );
            self.broadcast(encode_kill_player(&rec, victim_deaths));
            self.send_to(
                rec.killer_id,
                encode_get_score(rec.score_delta, false, rec.killer_score, killer_class),
            );
            if let Some(prev_ts) = prev_team_score {
                let new_ts = self.scoring.team_scores[usize::from(killer_team)];
                if new_ts != prev_ts {
                    self.broadcast(encode_team_score(Some((killer_team, new_ts))));
                }
            }
            self.leaders_dirty = true;
        }
    }

    /// Apply a [`RoundEvent`] produced by [`ScoringState::tick`] and emit all S2C transition frames.
    pub(crate) fn apply_round_event(&mut self, event: RoundEvent, now: u64) {
        match event {
            RoundEvent::MatchEnded(summary) => {
                if self.leaders_dirty && !self.players.is_empty() {
                    self.leaders_dirty = false;
                    let refs: Vec<&PlayerSim> = self.players.iter().collect();
                    self.broadcast(encode_update_leaders(&refs));
                }
                let recipients: Vec<(u32, u8)> = self
                    .clients
                    .values()
                    .filter(|c| c.load_received)
                    .map(|c| {
                        let team = self
                            .players
                            .iter()
                            .find(|p| p.id == c.sid)
                            .map(|p| p.team)
                            .unwrap_or(0);
                        (c.sid, team)
                    })
                    .collect();
                for (sid, team) in recipients {
                    self.send_to(sid, encode_end_game_for_player(&summary, sid, team));
                }
                let inter_sec = self.scoring.intermission_left_s.ceil() as i64;
                self.last_timer_sec = inter_sec;
                self.broadcast(encode_update_timer(inter_sec, 1));
            }
            RoundEvent::Overtime { clear_team_scores } => {
                if clear_team_scores {
                    self.broadcast(encode_team_score(None));
                    self.leaders_dirty = true;
                }
                self.broadcast(encode_text_popup("Overtime", "+60 Seconds"));
                let sec = self.scoring.time_left_s.ceil() as i64;
                self.last_timer_sec = sec;
                self.broadcast(encode_update_timer(sec, 0));
            }
            RoundEvent::NextRound {
                rounds_left,
                win_team,
                has_round_wins,
                team_round_wins,
                clear_team_scores,
            } => {
                self.round_number = self.round_number.wrapping_add(1).max(1);
                for zone in &mut self.world.objectives {
                    zone.owner_player = None;
                    zone.capture_progress = 0.0;
                }
                if clear_team_scores {
                    self.broadcast(encode_team_score(None));
                }
                self.broadcast(encode_rounds(
                    rounds_left,
                    win_team,
                    has_round_wins,
                    &team_round_wins,
                ));
                let sec = self.scoring.time_left_s.ceil() as i64;
                self.last_timer_sec = sec;
                self.broadcast(encode_update_timer(sec, 0));
                let restarted: Vec<PlayerSim> = self
                    .players
                    .iter_mut()
                    .map(|p| {
                        p.record_state(now);
                        p.clone()
                    })
                    .collect();
                for p in &restarted {
                    let sock = self
                        .clients
                        .get(&p.id)
                        .map(|c| c.socket_id.clone())
                        .unwrap_or_default();
                    let ping_ms = self.clients.get(&p.id).map(|c| c.ping_ms).unwrap_or(0);
                    self.send_to(p.id, encode_start_game(sec, p.team, false, p.class_index));
                    self.broadcast(encode_add_players(&[(&sock, p)]));
                    self.send_to(
                        p.id,
                        encode_change_health(p.health, None, p.x, p.z, true, true),
                    );
                    self.send_to(p.id, encode_sync_player_v27(p, ping_ms));
                    self.send_to(p.id, encode_update_ammo(p));
                }
                self.leaders_dirty = true;
            }
            RoundEvent::RestartMatch => {
                self.round_number = self.round_number.wrapping_add(1).max(1);
                for zone in &mut self.world.objectives {
                    zone.owner_player = None;
                    zone.capture_progress = 0.0;
                }
                let round_id = format!("round-{}", self.round_number);
                let init_frame = if self.is_sandbox {
                    encode_init_load_round_teams_with_host(
                        self.world.map_index,
                        self.mode_index,
                        &self.world.map_name,
                        self.tick_rate,
                        &self.game_id,
                        &round_id,
                        (self.scoring.match_duration_s * 1000.0) as u64,
                        &self.scoring.team_scores,
                        self.host_socket_id.as_deref(),
                        false,
                    )
                } else {
                    encode_init_load_round_teams(
                        self.world.map_index,
                        self.mode_index,
                        &self.world.map_name,
                        self.tick_rate,
                        &self.game_id,
                        &round_id,
                        (self.scoring.match_duration_s * 1000.0) as u64,
                        &self.scoring.team_scores,
                    )
                };
                let sec = self.scoring.time_left_s.ceil() as i64;
                self.last_timer_sec = sec;
                self.broadcast(init_frame);
                self.broadcast(encode_ready());
                self.broadcast(encode_update_timer(sec, 0));
                let restarted: Vec<PlayerSim> = self
                    .players
                    .iter_mut()
                    .map(|p| {
                        p.record_state(now);
                        p.clone()
                    })
                    .collect();
                for p in &restarted {
                    let sock = self
                        .clients
                        .get(&p.id)
                        .map(|c| c.socket_id.clone())
                        .unwrap_or_default();
                    let ping_ms = self.clients.get(&p.id).map(|c| c.ping_ms).unwrap_or(0);
                    self.send_to(p.id, encode_start_game(sec, p.team, false, p.class_index));
                    self.broadcast(encode_add_players(&[(&sock, p)]));
                    self.send_to(
                        p.id,
                        encode_change_health(p.health, None, p.x, p.z, true, true),
                    );
                    self.send_to(p.id, encode_sync_player_v27(p, ping_ms));
                    self.send_to(p.id, encode_update_ammo(p));
                }
                self.leaders_dirty = true;
            }
        }
    }

    /// Advance authoritative room simulation by `dt` seconds:
    /// - objectives (`0x10566d0`)
    /// - respawns & match clock (`scoring.rs`)
    /// - delta player replication (`"k"`, stride 13)
    /// - `5,000 ms` heartbeat probes (`"pi"`)
    pub fn tick(&mut self, dt: f64) {
        self.scoring.mode_index = self.mode_index;
        self.tick_count = self.tick_count.wrapping_add(1);
        let now = now_ms();

        // Advance the server-driven simulated players on the same authoritative path as
        // human players, so the room always has traffic.
        if self.sim_active && !self.sim_agents.is_empty() {
            crate::simbots::step_simulated_players_with_flags(
                &mut self.sim_agents,
                &mut self.players,
                &self.world,
                &self.weapon_table,
                dt,
                &self.bot_flags,
            );
            self.leaders_dirty = true;
        }

        // Objectives run only in objective modes (shipped modes.c:92) while the match is active (game.c:1118).
        let rules = mode_rules_for(self.mode_index);
        if self.scoring.phase == MatchPhase::Active && rules.objective {
            let capturers = tick_objectives(&mut self.world, &self.players, dt);
            for pid in capturers {
                let pteam = self
                    .players
                    .iter()
                    .find(|p| p.id == pid)
                    .map(|p| p.team)
                    .unwrap_or(0);
                let prev_ts = (pteam > 0 && usize::from(pteam) < MODE_TEAMS)
                    .then(|| self.scoring.team_scores[usize::from(pteam)]);
                let delta = self.scoring.award_objective(&mut self.players, pid);
                if let Some((score, class_index)) = self
                    .players
                    .iter()
                    .find(|p| p.id == pid)
                    .map(|p| (p.score, p.class_index))
                {
                    self.send_to(pid, encode_get_score(delta, false, score, class_index));
                }
                if let Some(prev) = prev_ts {
                    let new_ts = self.scoring.team_scores[usize::from(pteam)];
                    if new_ts != prev {
                        self.broadcast(encode_team_score(Some((pteam, new_ts))));
                    }
                }
                self.leaders_dirty = true;
            }
        }

        // Advance airborne gravity, kill plane, and cooldowns while active (game.c:1118).
        // Human clients advance solely via C2S `"q"` input batches (`proc_inputs_step`);
        // stepping gravity again between 10 Hz `"q"` batches on a 20 Hz server tick caused
        // 1.5x-2x gravity and severe vertical rubberbanding.
        if self.scoring.phase == MatchPhase::Active {
            let mut fell_sids = Vec::new();
            for p in &mut self.players {
                if !p.alive {
                    continue;
                }
                let is_human = self.clients.contains_key(&p.id);
                let has_recent_input = is_human
                    && p.last_input_at_ms > 0
                    && now.saturating_sub(p.last_input_at_ms) < 250;
                let ran_input = p.input_applied_this_tick;
                p.input_applied_this_tick = false;
                let fell = !p.noclip
                    && ((!has_recent_input
                        && !p.on_ground
                        && !ran_input
                        && step_vertical(p, &self.world, dt))
                        || p.y <= self.world.death_y);
                if fell && !p.god_mode {
                    fell_sids.push(p.id);
                    continue;
                }
                if !has_recent_input && !ran_input {
                    if p.fire_cooldown > 0.0 {
                        p.fire_cooldown = (p.fire_cooldown - dt).max(0.0);
                    }
                    if p.reload_timer > 0.0 {
                        p.reload_timer = (p.reload_timer - dt).max(0.0);
                    }
                }
                p.record_state(now);
            }
            for sid in fell_sids {
                self.kill_player_by_world(sid);
            }
        }

        // Scoring / respawns / rounds / best-of / overtime / match end
        let was_dead: Vec<u32> = self
            .players
            .iter()
            .filter(|p| !p.alive)
            .map(|p| p.id)
            .collect();
        match self
            .scoring
            .tick(&mut self.players, &self.world, &self.weapon_table, dt)
        {
            Some(ev) => self.apply_round_event(ev, now),
            None => {
                // Emit START_GAME ("start") + ADD_PLAYERS ("0") + CHANGE_HEALTH ("h") + SYNC_PLAYER ("l")
                // for respawned players so game.deob.js runs qwe() -> kt.reset() and clears kill-cam kt.target.
                let sec = self.scoring.time_left_s.ceil() as i64;
                let respawned: Vec<PlayerSim> = self
                    .players
                    .iter_mut()
                    .filter(|p| p.alive && was_dead.contains(&p.id))
                    .map(|p| {
                        p.record_state(now);
                        p.clone()
                    })
                    .collect();
                for p in &respawned {
                    let sock = self
                        .clients
                        .get(&p.id)
                        .map(|c| c.socket_id.clone())
                        .unwrap_or_default();
                    let ping_ms = self.clients.get(&p.id).map(|c| c.ping_ms).unwrap_or(0);
                    self.send_to(p.id, encode_start_game(sec, p.team, false, p.class_index));
                    self.broadcast(encode_add_players(&[(&sock, p)]));
                    self.send_to(
                        p.id,
                        encode_change_health(p.health, None, p.x, p.z, true, true),
                    );
                    self.send_to(p.id, encode_sync_player_v27(p, ping_ms));
                    self.send_to(p.id, encode_update_ammo(p));
                }
            }
        }

        // Timer update once per second (state=0 active countdown, state=1 intermission "Next Round in")
        match self.scoring.phase {
            MatchPhase::Active => {
                let sec = self.scoring.time_left_s.ceil() as i64;
                if sec != self.last_timer_sec {
                    self.last_timer_sec = sec;
                    self.broadcast(encode_update_timer(sec, 0));
                }
            }
            MatchPhase::Ended => {
                let sec = self.scoring.intermission_left_s.ceil() as i64;
                if sec != self.last_timer_sec {
                    self.last_timer_sec = sec;
                    self.broadcast(encode_update_timer(sec, 1));
                }
            }
            MatchPhase::Waiting => {}
        }

        // Flush dirty leaderboard snapshot ("7" UPDATE_LEADERS, game.c:1143)
        if self.leaders_dirty && !self.players.is_empty() {
            self.leaders_dirty = false;
            let refs: Vec<&PlayerSim> = self.players.iter().collect();
            self.broadcast(encode_update_leaders(&refs));
        }

        // Delta UPDATE_PLAYERS ("k", stride 13). Decoupled from the authoritative tick rate
        // (`tickFrequency = 30`) so `"k"` broadcasts at `send_frequency` (10 Hz default, matching
        // v10 `game.deob.js:220054, 226603`). Always emit when due while any player is alive or
        // the room is empty with loaded clients so `Game.servTim` advances at `snf` Hz; when every
        // player in the room is dead, suppress `"k"` (checked by `kill_plane`).
        let send_divider = (self.tick_rate / self.send_frequency.max(1)).max(1);
        let should_broadcast_k = self.tick_count % send_divider == 0;
        if should_broadcast_k {
            if self.players.iter().any(|p| p.alive) {
                let changed = self.replication.select_delta(&self.players);
                self.prev_k_ms = self.last_k_ms;
                self.last_k_ms = Some(now);
                let frame = encode_update_players(&changed, self.send_frequency, now);
                self.broadcast(frame);
            } else if !self.players.is_empty() {
                let _ = self.replication.select_delta(&self.players);
            } else if self.clients.values().any(|c| c.load_received) {
                self.prev_k_ms = self.last_k_ms;
                self.last_k_ms = Some(now);
                let frame = encode_update_players(&[], self.send_frequency, now);
                self.broadcast(frame);
            }
        }

        // 5,000 ms heartbeat cadence ("pi" -> client replies "po"), kept flowing even with 0 players
        for slot in self.clients.values_mut() {
            if !slot.load_received {
                continue;
            }
            let stale = slot.awaiting_pong
                && now.saturating_sub(slot.last_ping_sent_ms) >= HEARTBEAT_INTERVAL_MS * 2;
            if (!slot.awaiting_pong && now >= slot.next_ping_at_ms) || stale {
                slot.last_ping_sent_ms = now;
                slot.awaiting_pong = true;
                slot.outbound.push_back(encode_socket_ping());
            }
        }
    }

    /// Format this room as a `CONTRACT.json` `/game-list` JSON tuple:
    /// `["SSS:fyz64", "sss", players, maxPlayers, {"c":0,"m":0,"g":0,"cm":0,"i":"Burg","v":"..."}, 0]`
    ///
    /// The player count is the number of human players. The server-driven simulated
    /// players are not advertised: they keep the lobby alive for a client that is
    /// already in it, they do not represent a match slot a real player can take.
    pub fn to_game_list_json(&self, data_query_v: &str) -> String {
        format!(
            r#"["{}","{}",{},{},{{"c":0,"m":0,"g":0,"cm":0,"i":"{}","v":"{}"}},0]"#,
            self.game_id,
            client_region(&self.region),
            self.human_player_count(),
            self.max_players,
            self.world.map_name,
            data_query_v
        )
    }

    /// Format this room as the 5-tuple expected by `GET /game-info?game=<id>`:
    /// `["VA:fyz64", "us-nj", players, maxPlayers, {"c":0,"m":0,"g":0,"cm":0,"i":"Burg","v":"..."}]`
    pub fn to_game_info_json(&self, data_query_v: &str) -> String {
        format!(
            r#"["{}","{}",{},{},{{"c":0,"m":0,"g":0,"cm":0,"i":"{}","v":"{}"}}]"#,
            self.game_id,
            client_region(&self.region),
            self.human_player_count(),
            self.max_players,
            self.world.map_name,
            data_query_v
        )
    }

    /// The number of human players in the room, ignoring the simulated ones.
    pub fn human_player_count(&self) -> usize {
        self.players
            .iter()
            .filter(|p| !crate::simbots::is_simulated_player(p))
            .count()
    }
}

/// Manages active rooms by `gameId`.
pub struct RoomManager {
    pub default_region: String,
    pub tick_rate: u32,
    pub rooms: HashMap<String, Room>,
}

impl RoomManager {
    pub fn new(default_region: impl Into<String>, tick_rate: u32) -> Self {
        let region = resolve_backend_region(&default_region.into());
        let lobby_id = default_lobby_game_id(&region);
        let mut rooms = HashMap::new();
        rooms.insert(
            lobby_id.clone(),
            Room::new(lobby_id, region.clone(), tick_rate),
        );
        Self {
            default_region: region,
            tick_rate: tick_rate.max(1),
            rooms,
        }
    }

    /// Like `get_or_create`, but the map comes from `map_hint`. An unknown hint is an error
    /// and creates nothing. If `game_id` already exists on a different map, leave that room
    /// untouched for its current players and route the request to a deterministic room keyed
    /// by `{game_id}-m{want}` running the requested map.
    pub fn try_get_or_create(
        &mut self,
        game_id: &str,
        map_hint: Option<&str>,
    ) -> Result<&mut Room, MapError> {
        let normalized_id = normalize_legacy_game_id(game_id, &self.default_region);
        let game_id = normalized_id.as_str();
        let want = match map_hint {
            Some(h) => Some((
                h,
                official_map_index(h).ok_or_else(|| {
                    MapError::UnknownMap(format!("{h} (not an official map slug, alias or index)"))
                })?,
            )),
            None => None,
        };
        let existing_map = self.rooms.get(game_id).map(|r| r.world.map_index);
        match (existing_map, want) {
            (Some(have), Some((h, want_idx))) if have != want_idx => {
                let map_game_id = format!("{game_id}-m{want_idx}");
                if let Some(alt) = self.rooms.get(&map_game_id) {
                    if alt.world.map_index != want_idx {
                        return Err(MapError::UnknownMap(format!(
                            "room {map_game_id} runs map {} but the client asked for map {want_idx} ({h})",
                            alt.world.map_index
                        )));
                    }
                } else {
                    let room = Room::try_new(
                        &map_game_id,
                        self.default_region.clone(),
                        self.tick_rate,
                        Some(h),
                    )?;
                    self.rooms.insert(map_game_id.clone(), room);
                }
                Ok(self.rooms.get_mut(&map_game_id).expect("room present"))
            }
            (Some(_), _) => Ok(self.rooms.get_mut(game_id).expect("room present")),
            (None, _) => {
                let room =
                    Room::try_new(game_id, self.default_region.clone(), self.tick_rate, map_hint)?;
                self.rooms.insert(game_id.to_string(), room);
                Ok(self.rooms.get_mut(game_id).expect("room present"))
            }
        }
    }

    pub fn get_or_create(&mut self, game_id: &str) -> &mut Room {
        let normalized_id = normalize_legacy_game_id(game_id, &self.default_region);
        if !self.rooms.contains_key(&normalized_id) {
            self.rooms.insert(
                normalized_id.clone(),
                Room::new(&normalized_id, self.default_region.clone(), self.tick_rate),
            );
        }
        self.rooms.get_mut(&normalized_id).expect("room inserted")
    }

    pub fn tick_all(&mut self, dt: f64) {
        for room in self.rooms.values_mut() {
            room.tick(dt);
            room.expire_resumable();
        }
    }

    /// Prewarm the default lobby room with server-driven simulated players so the map
    /// has traffic before the first human connects.
    pub fn prewarm_lobby(&mut self, cfg: &crate::simbots::SimConfig) {
        let lobby_id = default_lobby_game_id(&self.default_region);
        let room = self.rooms.entry(lobby_id.clone()).or_insert_with(|| {
            Room::new(lobby_id, self.default_region.clone(), self.tick_rate)
        });
        room.enable_simulated_players(cfg);
    }

    /// The number of human players across all rooms. The server-driven simulated players
    /// are not counted: they are server-side filler, not players a client can take a slot
    /// from.
    pub fn total_players(&self) -> usize {
        self.rooms.values().map(|r| r.human_player_count()).sum()
    }

    pub fn game_list_json(&self, data_query_v: &str) -> String {
        let entries: Vec<String> = self
            .rooms
            .values()
            .filter(|r| !r.is_sandbox)
            .map(|r| r.to_game_list_json(data_query_v))
            .collect();
        format!(
            r#"{{"games":[{}],"totalPlayerCount":{}}}"#,
            entries.join(","),
            self.total_players()
        )
    }

    /// Look up a room by `game_id` (falling back to the normalized backend region prefix
    /// for legacy `SSS:` lookups) and format it as a 5-tuple for `GET /game-info`.
    pub fn game_info_json(&self, game_id: &str, data_query_v: &str) -> Option<String> {
        if let Some(room) = self.rooms.get(game_id) {
            return Some(room.to_game_info_json(data_query_v));
        }
        let normalized = normalize_legacy_game_id(game_id, &self.default_region);
        if normalized != game_id {
            if let Some(room) = self.rooms.get(&normalized) {
                return Some(room.to_game_info_json(data_query_v));
            }
        }
        None
    }

    /// Broadcast an `"error"` (`0x1A`) + `"dc"` (`0x1B`) notice to every connected client across
    /// all rooms (used on panic or graceful `SIGTERM`/`SIGINT` shutdown).
    pub fn broadcast_shutdown_notice(&mut self, reason: &str, code: &str) {
        let err_frame = crate::replication::encode_error(reason, code);
        let dc_frame = crate::replication::encode_disconnect(reason);
        for room in self.rooms.values_mut() {
            for slot in room.clients.values_mut() {
                slot.outbound.push_back(err_frame.clone());
                slot.outbound.push_back(dc_frame.clone());
            }
        }
    }

    /// Atomically persist active room clock/phase state to `path` so `systemd` restarts resume
    /// the live match timer rather than resetting to `04:00`.
    pub fn save_state_file(&self, path: &str) {
        let mut lines = String::new();
        for room in self.rooms.values() {
            let phase_id = match room.scoring.phase {
                MatchPhase::Waiting => 0u8,
                MatchPhase::Active => 1u8,
                MatchPhase::Ended => 2u8,
            };
            lines.push_str(&format!(
                "{}|{}|{:.3}|{:.3}|{}\n",
                room.game_id,
                phase_id,
                room.scoring.time_left_s,
                room.scoring.intermission_left_s,
                room.world.map_index
            ));
        }
        let tmp = format!("{path}.tmp");
        if std::fs::write(&tmp, &lines).is_ok() {
            let _ = std::fs::rename(&tmp, path);
        }
    }

    /// Reload persisted room clock/phase state from `path` if present.
    pub fn load_state_file(&mut self, path: &str) {
        let Ok(content) = std::fs::read_to_string(path) else {
            return;
        };
        for line in content.lines() {
            let parts: Vec<&str> = line.split('|').collect();
            if parts.len() != 4 && parts.len() != 5 {
                continue;
            }
            let game_id = normalize_legacy_game_id(parts[0], &self.default_region);
            let phase = match parts[1] {
                "0" => MatchPhase::Waiting,
                "2" => MatchPhase::Ended,
                _ => MatchPhase::Active,
            };
            let time_left_s = parts[2].parse::<f64>().unwrap_or(240.0).clamp(1.0, 240.0);
            let inter_s = parts[3].parse::<f64>().unwrap_or(0.0).clamp(0.0, 30.0);
            let explicit_map = parts
                .get(4)
                .copied()
                .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()));
            let suffix_map = game_id
                .rsplit_once("-m")
                .map(|(_, suffix)| suffix)
                .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()));
            let map_hint = explicit_map.or(suffix_map);
            let room = if let Some(hint) = map_hint {
                match self.try_get_or_create(&game_id, Some(hint)) {
                    Ok(r) => r,
                    Err(_) => self.get_or_create(&game_id),
                }
            } else {
                self.get_or_create(&game_id)
            };
            room.scoring.phase = phase;
            room.scoring.time_left_s = time_left_s;
            room.scoring.intermission_left_s = inter_s;
        }
    }
}

impl Default for RoomManager {
    fn default() -> Self {
        Self::new(DEFAULT_REGION, DEFAULT_TICK_RATE_HZ)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{SpawnMeta, WorldCollider, DEFAULT_DEATH_Y, SPATIAL_CELL_SIZE};
    use crate::simbots::SimConfig;

    #[test]
    fn state_file_round_trip_normalizes_legacy_sss_and_preserves_map_index() {
        let path = format!("/tmp/kr-server-state-test-{}.txt", std::process::id());
        // Legacy 4-column file with SSS: prefix and -m3 suffix
        std::fs::write(&path, "SSS:fyz64-m3|1|123.500|0.000\n").unwrap();
        let mut mgr = RoomManager::new("sss", 20);
        mgr.load_state_file(&path);
        assert!(
            !mgr.rooms.contains_key("SSS:fyz64-m3"),
            "legacy SSS room id must be normalized on load"
        );
        let room = mgr.rooms.get("VA:fyz64-m3").expect("VA:fyz64-m3 must exist");
        assert_eq!(room.region, "VA");
        assert_eq!(room.world.map_index, 3);

        // Save in 5-column format and reload into a fresh manager
        mgr.save_state_file(&path);
        let mut mgr2 = RoomManager::new("VA", 20);
        mgr2.load_state_file(&path);
        let _ = std::fs::remove_file(&path);
        let room2 = mgr2.rooms.get("VA:fyz64-m3").expect("VA:fyz64-m3 reloaded");
        assert_eq!(room2.region, "VA");
        assert_eq!(room2.world.map_index, 3);
    }

    #[test]
    fn enter_game_with_prewarmed_bots_avoids_comp_and_team_only_spawns() {
        let mut world = SpatialWorld {
            map_index: 0,
            map_name: "SpawnFilter".to_string(),
            colliders: vec![WorldCollider {
                x: 0.0,
                y: -1.0,
                z: 0.0,
                half_x: 500.0,
                half_y: 1.0,
                half_z: 500.0,
                ..Default::default()
            }],
            ramps: Vec::new(),
            grid: HashMap::new(),
            spawns: vec![
                [-60.0, 0.0, 0.0],
                [-40.0, 0.0, 0.0],
                [-20.0, 0.0, 0.0],
                [0.0, 0.0, 0.0],
                [20.0, 0.0, 0.0],
                [40.0, 0.0, 0.0],
                [60.0, 0.0, 0.0],   // index 6: eligible non-comp spawn with non-zero yaw
                [200.0, 0.0, 0.0],  // index 7: comp-only
                [300.0, 0.0, 0.0],  // index 8: team-only
            ],
            spawn_meta: vec![
                SpawnMeta { team: 0, comp: false, team_only: false, yaw: 0.0 },
                SpawnMeta { team: 0, comp: false, team_only: false, yaw: 0.0 },
                SpawnMeta { team: 0, comp: false, team_only: false, yaw: 0.0 },
                SpawnMeta { team: 0, comp: false, team_only: false, yaw: 0.0 },
                SpawnMeta { team: 0, comp: false, team_only: false, yaw: 0.0 },
                SpawnMeta { team: 0, comp: false, team_only: false, yaw: 0.0 },
                SpawnMeta { team: 0, comp: false, team_only: false, yaw: std::f64::consts::FRAC_PI_2 },
                SpawnMeta { team: 0, comp: true, team_only: false, yaw: 0.0 },
                SpawnMeta { team: 1, comp: false, team_only: true, yaw: 0.0 },
            ],
            objectives: Vec::new(),
            death_y: DEFAULT_DEATH_Y,
        };
        world.insert_collider_into_grid(0, SPATIAL_CELL_SIZE);

        let mut room = Room::with_world("SSS:test", "sss", 20, world);
        room.enable_simulated_players(&SimConfig::default()); // 6 prewarmed bots on spawns[0..6]
        assert_eq!(room.players.len(), 6);

        let sid = room.add_client(Some("human"));
        room.handle_packet(sid, ClientPacket::Load);
        room.handle_packet(
            sid,
            ClientPacket::EnterGame {
                class_index: 0,
                team: Some(0),
                spectate: false,
                name: Some("vida".into()),
            },
        );

        let human = room.players.iter().find(|p| p.id == sid).expect("human spawned");
        let spawn_idx = room
            .world
            .spawns
            .iter()
            .position(|&s| (s[0] - human.x).abs() < 1e-6 && (s[2] - human.z).abs() < 1e-6)
            .expect("human at a known spawn");
        let meta = room.world.spawn_meta[spawn_idx];
        assert!(!meta.comp, "human must NOT spawn on a comp=true spawn (idx={spawn_idx})");
        assert!(!meta.team_only, "human must NOT spawn on a team_only=true spawn (idx={spawn_idx})");
        assert_eq!(spawn_idx, 6, "human should get the unoccupied non-comp spawn[6]");
        assert!(
            (human.yaw - std::f64::consts::FRAC_PI_2).abs() < 1e-9,
            "human yaw must initialize from spawn.yaw, got {}",
            human.yaw
        );
    }

    #[test]
    fn sandbox_host_sbxh_parses_and_emits_init_and_ready() {
        use crate::protocol::{
            decode_s2c_frame, encode_c2s_frame, parse_client_packet, AhNumState, C2sPacketId,
            S2cPacketId,
        };

        // 1. Wire decode of C2S ["sbxh", {}] must produce ClientPacket::SandboxHost (not Other).
        let mut ah = AhNumState::new();
        let raw = encode_c2s_frame(
            &C2sPacketId::Custom("sbxh".to_string()),
            &[MpValue::Map(Vec::new())],
            &mut ah,
        );
        let mut recv_ah = AhNumState::new();
        let pkt = parse_client_packet(&raw, &mut recv_ah, false).expect("decode sbxh");
        assert!(
            matches!(pkt, ClientPacket::SandboxHost { .. }),
            "expected SandboxHost, got {pkt:?}"
        );

        // 2. Handling SandboxHost in a Room must immediately send S2C init (with host_id) + ready.
        let mut world = SpatialWorld {
            map_index: 0,
            map_name: "SandboxTest".to_string(),
            colliders: vec![WorldCollider {
                x: 0.0,
                y: -1.0,
                z: 0.0,
                half_x: 500.0,
                half_y: 1.0,
                half_z: 500.0,
                ..Default::default()
            }],
            ramps: Vec::new(),
            grid: HashMap::new(),
            spawns: vec![[10.0, 0.0, -20.0]],
            spawn_meta: vec![SpawnMeta {
                team: 0,
                comp: false,
                team_only: false,
                yaw: 0.0,
            }],
            objectives: Vec::new(),
            death_y: DEFAULT_DEATH_Y,
        };
        world.insert_collider_into_grid(0, SPATIAL_CELL_SIZE);
        let mut room = Room::with_world("SBX:test1", "sss", 20, world);
        let sid = room.add_client(Some("sbx-user"));
        let expected_sock = room.clients.get(&sid).unwrap().socket_id.clone();
        let _ = room.drain_outbound(sid); // drain initial io-init + load

        room.handle_packet(sid, pkt);
        assert!(room.is_sandbox);
        assert_eq!(room.host_socket_id.as_deref(), Some(expected_sock.as_str()));

        let frames = room.drain_outbound(sid);
        let mut saw_init = false;
        let mut saw_ready = false;
        for f in &frames {
            let (id, args, _) = decode_s2c_frame(f).expect("decode S2C frame");
            if id == S2cPacketId::InitGame {
                saw_init = true;
                assert_eq!(args[5].as_str(), Some(expected_sock.as_str()), "init[5] host_id");
                assert_eq!(args[14].as_bool(), Some(false), "init[14] is_official=false in sandbox");
            } else if id == S2cPacketId::Ready {
                saw_ready = true;
                assert_eq!(args[0].as_u64(), Some(1));
            }
        }
        assert!(saw_init, "sbxh must emit S2C init so client does not time out after 5s");
        assert!(saw_ready, "sbxh must emit S2C ready");

        // 3. Subsequent EnterGame spawns the player cleanly in the sandbox room.
        room.handle_packet(
            sid,
            ClientPacket::EnterGame {
                class_index: 0,
                team: Some(0),
                spectate: false,
                name: Some("vida".into()),
            },
        );
        assert!(room.players.iter().any(|p| p.id == sid && p.alive));
    }

    #[test]
    fn sandbox_load_assigns_first_client_as_host() {
        use crate::protocol::{decode_s2c_frame, S2cPacketId};
        let mut world = SpatialWorld {
            map_index: 0,
            map_name: "SandboxLoadTest".to_string(),
            colliders: vec![WorldCollider {
                x: 0.0,
                y: -1.0,
                z: 0.0,
                half_x: 500.0,
                half_y: 1.0,
                half_z: 500.0,
                ..Default::default()
            }],
            ramps: Vec::new(),
            grid: HashMap::new(),
            spawns: vec![[0.0, 0.0, 0.0]],
            spawn_meta: vec![SpawnMeta {
                team: 0,
                comp: false,
                team_only: false,
                yaw: 0.0,
            }],
            objectives: Vec::new(),
            death_y: DEFAULT_DEATH_Y,
        };
        world.insert_collider_into_grid(0, SPATIAL_CELL_SIZE);
        let mut room = Room::with_world("SBX:load1", "sss", 20, world);
        room.is_sandbox = true;
        let sid = room.add_client(Some("sbx-load"));
        let expected_sock = room.clients.get(&sid).unwrap().socket_id.clone();
        let _ = room.drain_outbound(sid);

        room.handle_packet(sid, ClientPacket::Load);
        assert_eq!(room.host_socket_id.as_deref(), Some(expected_sock.as_str()));

        let frames = room.drain_outbound(sid);
        let mut saw_init = false;
        for f in &frames {
            let (id, args, _) = decode_s2c_frame(f).expect("decode S2C frame");
            if id == S2cPacketId::InitGame {
                saw_init = true;
                assert_eq!(args[5].as_str(), Some(expected_sock.as_str()));
                assert_eq!(args[14].as_bool(), Some(false));
            }
        }
        assert!(saw_init, "Load in sandbox room must emit S2C init with host_id");
    }

    #[test]
    fn sandbox_sbx_prefix_sets_is_sandbox_and_hides_from_game_list() {
        let mut mgr = RoomManager::new("VA", 20);
        let pub_room = mgr.get_or_create("VA:pub01");
        assert!(!pub_room.is_sandbox);
        let sbx_room = mgr.get_or_create("SBX:priv1");
        assert!(sbx_room.is_sandbox, "SBX: prefix must mark room as sandbox");

        let list = mgr.game_list_json("10.0.3");
        assert!(list.contains("VA:pub01"), "public room must appear in /game-list");
        assert!(
            !list.contains("SBX:priv1"),
            "private sandbox room must not appear in /game-list: {list}"
        );
    }

    #[test]
    fn legacy_sss_game_id_normalizes_in_room_manager_lookups() {
        let mut mgr = RoomManager::new("sss", 20);
        assert_eq!(normalize_legacy_game_id("SSS:fyz64", "sss"), "VA:fyz64");
        assert_eq!(normalize_legacy_game_id("sss:fyz64-m3", "sss"), "VA:fyz64-m3");
        {
            let room = mgr.get_or_create("SSS:fyz64");
            assert_eq!(room.game_id, "VA:fyz64");
        }
        assert!(mgr.rooms.contains_key("VA:fyz64"));
        assert!(!mgr.rooms.contains_key("SSS:fyz64"));
        let room2 = mgr
            .try_get_or_create("SSS:fyz64", None)
            .expect("try_get_or_create normalizes legacy SSS prefix");
        assert_eq!(room2.game_id, "VA:fyz64");
        assert!(!mgr.rooms.contains_key("SSS:fyz64"));
    }

    #[test]
    fn respawn_emits_start_before_add_health_sync_and_uamo() {
        use kr_live::protocol::{decode_s2c_frame, S2cPacketId};
        let mut room = Room::new("VA:respawn", "VA", 20);
        let sid = room.add_client(None);
        room.handle_packet(sid, ClientPacket::Load);
        room.handle_packet(
            sid,
            ClientPacket::EnterGame {
                name: Some("Tester".to_string()),
                class_index: 0, // Sniper Rifle: 3 clip, 12 reserve
                team: Some(0),
                spectate: false,
            },
        );
        let _ = room.drain_outbound(sid);

        // Force player dead with expired respawn timer so the next tick respawns them.
        if let Some(p) = room.players.iter_mut().find(|p| p.id == sid) {
            p.alive = false;
            p.health = 0;
            p.respawn_timer = 0.05;
            p.ammos = vec![0.0];
        }
        room.scoring.phase = MatchPhase::Active;
        room.tick(0.1);

        let frames = room.drain_outbound(sid);
        let ids: Vec<S2cPacketId> = frames
            .iter()
            .filter_map(|f| decode_s2c_frame(f).ok().map(|(id, _, _)| id))
            .collect();
        let pos_start = ids
            .iter()
            .position(|id| *id == S2cPacketId::StartGame)
            .expect("respawn must emit StartGame");
        let pos_add = ids
            .iter()
            .position(|id| *id == S2cPacketId::AddPlayers)
            .expect("respawn must emit AddPlayers");
        let pos_health = ids
            .iter()
            .position(|id| *id == S2cPacketId::ChangeHealth)
            .expect("respawn must emit ChangeHealth");
        let pos_sync = ids
            .iter()
            .position(|id| *id == S2cPacketId::SyncPlayer)
            .expect("respawn must emit SyncPlayer");
        let pos_uamo = ids
            .iter()
            .position(|id| *id == S2cPacketId::UpdateAmmo)
            .expect("respawn must emit UpdateAmmo");
        assert!(pos_start < pos_add, "start must precede 0");
        assert!(pos_add < pos_health, "0 must precede h");
        assert!(pos_health < pos_sync, "h must precede l");
        assert!(pos_sync < pos_uamo, "l must precede uamo");

        let (_, uamo_args, _) = decode_s2c_frame(&frames[pos_uamo]).expect("decode uamo");
        let clip = uamo_args[0].as_array().expect("ammos array")[0]
            .as_i64()
            .expect("nonzero primary clip");
        assert!(clip > 0, "respawn uamo must carry nonzero primary clip, got {clip}");
    }
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
