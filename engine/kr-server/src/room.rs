//! Lobby/room lifecycle, player join/leave, authoritative tick loop, hit registration,
//! heartbeat scheduling (`5,000 ms`), and matchmaker game-list projection.

use crate::protocol::{
    axes_from_move_dir, ClientPacket, DEFAULT_TICK_RATE_HZ, HEARTBEAT_INTERVAL_MS,
};
use crate::replication::{
    encode_add_players, encode_change_health, encode_chat, encode_do_damage, encode_end_game,
    encode_enter_ack, encode_get_kill, encode_get_score, encode_init_load, encode_init_load_signal,
    encode_io_init, encode_kill_player, encode_ready, encode_remove_player, encode_socket_ping,
    encode_start_game, encode_sync_player, encode_update_players, encode_update_timer,
    ReplicationTracker,
};
use crate::scoring::{MatchPhase, ScoringState, HEADSHOT_BONUS, KILL_SCORE};
use crate::sim::{
    default_weapon_table, proc_inputs_step, resolve_hitscan, set_player_loadout, tick_objectives,
    weapon_fire_direction, PlayerInputStep, PlayerSim, SpatialWorld, WeaponDef,
};
use std::collections::{HashMap, VecDeque};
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
    pub outbound: VecDeque<Vec<u8>>,
}

/// Authoritative game room hosting a single match instance (`gameId`, e.g. `SSS:fyz64`).
pub struct Room {
    pub game_id: String,
    pub region: String,
    pub max_players: usize,
    pub tick_rate: u32,
    pub tick_count: u32,
    pub world: SpatialWorld,
    pub weapon_table: Vec<WeaponDef>,
    pub scoring: ScoringState,
    pub replication: ReplicationTracker,
    pub players: Vec<PlayerSim>,
    pub clients: HashMap<u32, ClientSlot>,
    next_sid: u32,
    last_timer_sec: i64,
}

impl Room {
    pub fn new(game_id: impl Into<String>, region: impl Into<String>, tick_rate: u32) -> Self {
        Self {
            game_id: game_id.into(),
            region: region.into(),
            max_players: 8,
            tick_rate: tick_rate.max(1),
            tick_count: 0,
            world: SpatialWorld::default_burg(),
            weapon_table: default_weapon_table(),
            scoring: ScoringState::default(),
            replication: ReplicationTracker::default(),
            players: Vec::new(),
            clients: HashMap::new(),
            next_sid: 1,
            last_timer_sec: -1,
        }
    }

    pub fn player_count(&self) -> usize {
        self.players.len()
    }

    /// Connect a new WebSocket client and enqueue ONLY the pre-load handshake:
    /// 1. `io-init` `[socket_id]` (`0x00`)
    /// 2. `load` `[]` (`0x0F`) — waits for client C2S `["load"]` before sending `init`
    /// (`KrunkNative/client/src/net/krunker_link.c:3094-3101`).
    pub fn add_client(&mut self, client_key: Option<&str>) -> u32 {
        let sid = self.next_sid;
        self.next_sid = self.next_sid.wrapping_add(1);
        let socket_id = client_key
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("sock-{sid}"));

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
                outbound,
            },
        );
        sid
    }

    /// Remove a disconnected client and broadcast `"2"` (`REMOVE_PLAYER`).
    pub fn remove_client(&mut self, sid: u32) {
        self.clients.remove(&sid);
        let was_player = self.players.iter().any(|p| p.id == sid);
        self.players.retain(|p| p.id != sid);
        self.replication.remove_player(sid);
        if was_player {
            self.broadcast(encode_remove_player(sid));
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

    fn send_to(&mut self, sid: u32, frame: Vec<u8>) {
        if let Some(slot) = self.clients.get_mut(&sid) {
            slot.outbound.push_back(frame);
        }
    }

    fn broadcast(&mut self, frame: Vec<u8>) {
        for slot in self.clients.values_mut() {
            if slot.load_received {
                slot.outbound.push_back(frame.clone());
            }
        }
    }

    /// Process a decoded C2S packet from `sid`.
    pub fn handle_packet(&mut self, sid: u32, pkt: ClientPacket) {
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
                let spawn_idx = self.players.len();
                let spawn = self.world.spawn_for_index(spawn_idx);
                let player_name = name.unwrap_or_else(|| format!("Guest_{sid}"));
                let mut player = PlayerSim::new(sid, player_name, team.unwrap_or(0), spawn);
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
                        c.socket_id.clone()
                    })
                    .unwrap_or_default();

                // Acknowledge en ("frs"), start life ("start"), broadcast ADD_PLAYERS ("0", stride 53),
                // and send initial SYNC_PLAYER ("l") + UPDATE_TIMER ("t")
                let sec = self.scoring.time_left_s as i64;
                self.send_to(sid, encode_enter_ack());
                self.send_to(sid, encode_start_game(sec, false));
                let add_frame = encode_add_players(&[(&sock, &player)]);
                self.broadcast(add_frame);
                self.send_to(sid, encode_sync_player(&player, 0));
                self.send_to(sid, encode_update_timer(sec, 0));
            }
            ClientPacket::Input {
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
                weapon_swap,
                ..
            } => {
                let dt = (delta_ms / 1000.0).clamp(0.005, 0.1);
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
                    weapon_slot,
                };

                let mut shot_info: Option<(i64, [f64; 3], [f64; 3])> = None;
                let mut synced_player: Option<PlayerSim> = None;

                if let Some(p) = self.players.iter_mut().find(|p| p.id == sid) {
                    proc_inputs_step(p, &step, &self.world, &self.weapon_table, dt);
                    if shoot && p.alive && p.fire_cooldown <= 0.0 {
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

                if let Some((wid, origin, dir)) = shot_info {
                    self.resolve_shot(sid, wid, origin, dir);
                }

                if let Some(p) = synced_player {
                    let ping_ms = self.clients.get(&sid).map(|c| c.ping_ms).unwrap_or(0);
                    self.send_to(sid, encode_sync_player(&p, ping_ms));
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
                let sender = self
                    .players
                    .iter()
                    .find(|p| p.id == sid)
                    .map(|p| p.name.clone())
                    .unwrap_or_else(|| format!("Guest_{sid}"));
                let trimmed: String = message.trim().chars().take(70).collect();
                if !trimmed.is_empty() {
                    self.broadcast(encode_chat(&sender, &trimmed));
                }
            }
            ClientPacket::Load => {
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
                if already_loaded {
                    // Late/duplicate `load` is idempotent: NEVER re-send `init`; only refresh `0` player list.
                    self.send_to(sid, existing_frame);
                } else {
                    let now = now_ms();
                    if let Some(slot) = self.clients.get_mut(&sid) {
                        slot.load_received = true;
                        slot.awaiting_pong = true;
                        slot.last_ping_sent_ms = now;
                        slot.next_ping_at_ms = now + HEARTBEAT_INTERVAL_MS;
                    }
                    let sec = self.scoring.time_left_s as i64;
                    let init_frame = encode_init_load(
                        0,
                        0,
                        &self.world.map_name,
                        self.tick_rate,
                        &self.game_id,
                    );
                    self.send_to(sid, init_frame);
                    self.send_to(sid, encode_ready());
                    self.send_to(sid, encode_update_timer(sec, 0));
                    self.send_to(sid, encode_socket_ping());
                    self.send_to(sid, existing_frame);
                }
            }
            ClientPacket::CaptchaResponse { .. }
            | ClientPacket::CheatCheckResponse { .. }
            | ClientPacket::Other { .. } => {}
        }
    }

    /// Resolve an authoritative hitscan shot (`IDA 0x1002680` + `0x100aa70`) and emit real S2C
    /// damage (`"4"`), health (`"h"`), kill (`"3"`, `"6"`), and score (`"5"`) packets.
    fn resolve_shot(&mut self, shooter_id: u32, wid: i64, origin: [f64; 3], dir: [f64; 3]) {
        let wdef = self
            .weapon_table
            .get(wid.max(0) as usize)
            .copied()
            .unwrap_or(self.weapon_table[1]);
        let Some(hit) = resolve_hitscan(shooter_id, origin, dir, &wdef, &self.world, &self.players)
        else {
            return;
        };

        let kill_rec = self.scoring.apply_damage(
            &mut self.players,
            shooter_id,
            hit.target_id,
            wid,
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

        // If lethal: broadcast "3" KILL_PLAYER, send "6" GET_KILL + "5" GET_SCORE to killer
        if let Some(rec) = kill_rec {
            let victim_deaths = self
                .players
                .iter()
                .find(|p| p.id == rec.victim_id)
                .map(|p| p.deaths)
                .unwrap_or(1);
            let killer_class = self
                .players
                .iter()
                .find(|p| p.id == rec.killer_id)
                .map(|p| p.class_index)
                .unwrap_or(0);
            let delta = KILL_SCORE + if rec.headshot { HEADSHOT_BONUS } else { 0 };
            self.broadcast(encode_kill_player(&rec, victim_deaths));
            self.send_to(rec.killer_id, encode_get_kill(rec.victim_id, rec.killer_id));
            self.send_to(
                rec.killer_id,
                encode_get_score(delta, false, rec.killer_score, killer_class),
            );
        }
    }

    /// Advance authoritative room simulation by `dt` seconds:
    /// - objectives (`0x10566d0`)
    /// - respawns & match clock (`scoring.rs`)
    /// - delta player replication (`"k"`, stride 13)
    /// - `5,000 ms` heartbeat probes (`"pi"`)
    pub fn tick(&mut self, dt: f64) {
        self.tick_count = self.tick_count.wrapping_add(1);
        let now = now_ms();

        // Objectives
        let capturers = tick_objectives(&mut self.world, &self.players, dt);
        for pid in capturers {
            self.scoring.award_objective(&mut self.players, pid);
        }

        // Advance airborne gravity & cooldowns even between client "q" frames
        for p in &mut self.players {
            if !p.alive {
                continue;
            }
            if !p.on_ground {
                p.vel_y -= crate::sim::GRAVITY * dt;
                p.y += p.vel_y * dt;
                if p.y <= 0.0 {
                    p.y = 0.0;
                    p.vel_y = 0.0;
                    p.on_ground = true;
                    p.ground_y = 0.0;
                }
            }
            if p.fire_cooldown > 0.0 {
                p.fire_cooldown = (p.fire_cooldown - dt).max(0.0);
            }
            if p.reload_timer > 0.0 {
                p.reload_timer = (p.reload_timer - dt).max(0.0);
            }
        }

        // Scoring / respawns / match end
        let prev_phase = self.scoring.phase;
        let was_dead: Vec<u32> = self
            .players
            .iter()
            .filter(|p| !p.alive)
            .map(|p| p.id)
            .collect();
        if let Some(summary) =
            self.scoring
                .tick(&mut self.players, &self.world, &self.weapon_table, dt)
        {
            self.broadcast(encode_end_game(&summary));
            let inter_sec = self.scoring.intermission_left_s.ceil() as i64;
            self.last_timer_sec = inter_sec;
            self.broadcast(encode_update_timer(inter_sec, 1));
        } else if prev_phase == MatchPhase::Ended && self.scoring.phase == MatchPhase::Active {
            // New round started after intermission: re-init clients
            let init_frame = encode_init_load(
                0,
                0,
                &self.world.map_name,
                self.tick_rate,
                &self.game_id,
            );
            let sec = self.scoring.time_left_s.ceil() as i64;
            self.last_timer_sec = sec;
            self.broadcast(init_frame);
            self.broadcast(encode_ready());
            self.broadcast(encode_update_timer(sec, 0));
        } else {
            // Emit ADD_PLAYERS ("0") + CHANGE_HEALTH ("h") + SYNC_PLAYER ("l") for respawned players
            let respawned: Vec<PlayerSim> = self
                .players
                .iter()
                .filter(|p| p.alive && was_dead.contains(&p.id))
                .cloned()
                .collect();
            for p in &respawned {
                let sock = self
                    .clients
                    .get(&p.id)
                    .map(|c| c.socket_id.clone())
                    .unwrap_or_default();
                let ping_ms = self.clients.get(&p.id).map(|c| c.ping_ms).unwrap_or(0);
                self.broadcast(encode_add_players(&[(&sock, p)]));
                self.send_to(
                    p.id,
                    encode_change_health(p.health, None, p.x, p.z, true, true),
                );
                self.send_to(p.id, encode_sync_player(p, ping_ms));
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

        // Delta UPDATE_PLAYERS ("k", stride 13)
        if !self.players.is_empty() {
            let changed = self.replication.select_delta(&self.players);
            if !changed.is_empty() {
                let frame = encode_update_players(&changed, self.tick_rate, now);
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
    pub fn to_game_list_json(&self, data_query_v: &str) -> String {
        format!(
            r#"["{}","{}",{},{},{{"c":0,"m":0,"g":0,"cm":0,"i":"{}","v":"{}"}},0]"#,
            self.game_id,
            self.region,
            self.players.len(),
            self.max_players,
            self.world.map_name,
            data_query_v
        )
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
        let region = default_region.into();
        let mut rooms = HashMap::new();
        rooms.insert(
            "SSS:fyz64".to_string(),
            Room::new("SSS:fyz64", region.clone(), tick_rate),
        );
        Self {
            default_region: region,
            tick_rate: tick_rate.max(1),
            rooms,
        }
    }

    pub fn get_or_create(&mut self, game_id: &str) -> &mut Room {
        if !self.rooms.contains_key(game_id) {
            self.rooms.insert(
                game_id.to_string(),
                Room::new(game_id, self.default_region.clone(), self.tick_rate),
            );
        }
        self.rooms.get_mut(game_id).expect("room inserted")
    }

    pub fn tick_all(&mut self, dt: f64) {
        for room in self.rooms.values_mut() {
            room.tick(dt);
        }
    }

    pub fn total_players(&self) -> usize {
        self.rooms.values().map(|r| r.player_count()).sum()
    }

    pub fn game_list_json(&self, data_query_v: &str) -> String {
        let entries: Vec<String> = self
            .rooms
            .values()
            .map(|r| r.to_game_list_json(data_query_v))
            .collect();
        format!(
            r#"{{"games":[{}],"totalPlayerCount":{}}}"#,
            entries.join(","),
            self.total_players()
        )
    }
}

impl Default for RoomManager {
    fn default() -> Self {
        Self::new("sss", DEFAULT_TICK_RATE_HZ)
    }
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
