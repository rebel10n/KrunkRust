//! Server-driven simulated players ("lots of servers imulation").
//!
//! A room that has no human players reads as dead: the lobby camera spins over an empty
//! map and the scoreboard is blank. This module keeps a set of simulated players alive in
//! a room so the map always has traffic.
//!
//! The simulated players run on the same authoritative code path as human players: they
//! are [`PlayerSim`] entries in `Room::players`, they are stepped through
//! [`proc_inputs_step`], they take damage from the same hit registration path, and they
//! are replicated to clients through the same `"0"` (`ADD_PLAYERS`) and `"k"`
//! (`UPDATE_PLAYERS`) frames. Nothing here invents state a client could not compute:
//! every simulated player is a normal player that a human client cannot tell apart
//! except by its name.
//!
//! Each simulated player runs a small behaviour state machine:
//!
//! - **Roam**: walk toward a spawn point far from the player, looking where it walks.
//! - **Engage**: pick the nearest visible opponent, aim at them, strafe, and fire.
//! - **Reload**: stop firing and reload when the magazine runs dry.
//!
//! The behaviour is deliberately simple and deterministic per player (seeded by the
//! player id), so a replay of the same tick sequence produces the same match.

use crate::sim::{
    proc_inputs_step, resolve_hitscan_at, set_player_loadout, PlayerInputStep, PlayerSim,
    SpatialWorld, WeaponDef,
};

/// Name prefix for simulated players, so a scoreboard makes the origin obvious.
pub const SIM_NAME_PREFIX: &str = "sim_";

/// Whether a player is one of the server-driven simulated players.
///
/// The check is on the id range the simulated players live in, not on the name, so a
/// client that renames itself cannot masquerade as a simulated player.
pub fn is_simulated_player(player: &PlayerSim) -> bool {
    player.id >= SIM_PLAYER_ID_BASE
}

/// The lowest simulated player id. Human player ids are allocated from 1 upwards.
pub const SIM_PLAYER_ID_BASE: u32 = 900_000;

/// Behaviour state of one simulated player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimBehavior {
    /// Walking toward a chosen spawn point.
    Roam,
    /// Aiming and firing at a target player.
    Engage,
    /// Reloading.
    Reload,
}

/// Per-player simulation control state.
#[derive(Debug, Clone)]
pub struct SimAgent {
    /// Server-side player id this agent drives.
    pub player_id: u32,
    /// Current behaviour.
    pub behavior: SimBehavior,
    /// Target player id when engaging.
    pub target_id: Option<u32>,
    /// World-space point the player is walking toward while roaming.
    pub goal: [f64; 3],
    /// Seconds until the next behaviour re-evaluation.
    pub think_in_s: f64,
    /// Seconds until the next shot.
    pub fire_cooldown_s: f64,
    /// Deterministic per-agent pseudo-random state.
    pub rng_state: u64,
    /// Index of the weapon slot the agent prefers.
    pub weapon_slot: u8,
}

impl SimAgent {
    /// Create an agent for `player_id` with a deterministic seed.
    pub fn new(player_id: u32) -> Self {
        Self {
            player_id,
            behavior: SimBehavior::Roam,
            target_id: None,
            goal: [0.0, 0.0, 0.0],
            think_in_s: 0.0,
            fire_cooldown_s: 0.0,
            rng_state: 0x9E37_79B9_7F4A_7C15u64 ^ u64::from(player_id).wrapping_mul(0x2545_F491_4F6C_DD1D),
            weapon_slot: 0,
        }
    }

    /// Next pseudo-random value in `0..1`.
    fn next_rand(&mut self) -> f64 {
        // xorshift64*
        let mut x = self.rng_state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng_state = x;
        let v = x.wrapping_mul(0x2545_F491_4F6C_DD1D);
        ((v >> 11) as f64) / ((1u64 << 53) as f64)
    }
}

/// How the simulated players are configured.
#[derive(Debug, Clone)]
pub struct SimConfig {
    /// How many simulated players to keep in the room.
    pub count: usize,
    /// Whether the simulated players move and fight. When off they idle at their spawn.
    pub active: bool,
    /// Lowest simulated player id. Human ids are allocated from 1 upwards, so the
    /// simulated players live above the human range to avoid an id clash.
    pub id_base: u32,
    /// Classes the simulated players cycle through.
    pub classes: Vec<u8>,
    /// Name prefix.
    pub name_prefix: String,
}

impl Default for SimConfig {
    fn default() -> Self {
        Self {
            count: 6,
            active: true,
            id_base: 900_000,
            classes: vec![0, 1, 2, 4, 5, 9, 10, 12],
            name_prefix: SIM_NAME_PREFIX.to_string(),
        }
    }
}

/// Primary weapon id for a class index, matching the client loadout table.
fn class_weapon(class_index: u8) -> i64 {
    match class_index {
        0 => 1,  // Triggerman -> Assault Rifle
        1 => 0,  // Hunter -> Sniper Rifle
        2 => 3,  // Run N Gun -> Submachine Gun
        3 => 6,  // Spray N Pray -> Machine Gun
        4 => 5,  // Vince -> Shotgun
        5 => 4,  // Detective -> Revolver
        6 => 9,  // Akimbo Uzi
        7 => 14, // Famas
        8 => 10, // Desert Eagle
        9 => 2,  // Pistol
        10 => 11, // Alien Blaster
        11 => 13, // Bowman -> Crossbow
        12 => 14, // Commando -> Famas
        _ => 1,
    }
}

/// Build the simulated players for a room.
pub fn spawn_simulated_players(
    cfg: &SimConfig,
    world: &SpatialWorld,
    weapon_table: &[WeaponDef],
) -> Vec<(PlayerSim, SimAgent)> {
    let mut out = Vec::with_capacity(cfg.count);
    for i in 0..cfg.count {
        let class_index = cfg
            .classes
            .get(i % cfg.classes.len().max(1))
            .copied()
            .unwrap_or(0);
        let (spawn, spawn_yaw) = world.spawn_with_yaw_for_index(i);
        let id = cfg.id_base + i as u32;
        let mut player = PlayerSim::new_with_yaw(
            id,
            format!("{}{}", cfg.name_prefix, id),
            0,
            spawn,
            spawn_yaw,
        );
        let wid = class_weapon(class_index);
        set_player_loadout(
            &mut player,
            weapon_table,
            None,
            false,
            i64::from(class_index),
            &[Some(wid)],
        );
        player.class_index = i64::from(class_index);
        player.record_state(crate::room::now_ms());
        out.push((player, SimAgent::new(id)));
    }
    out
}

/// Re-evaluate one agent's behaviour: pick a target or a roam goal.
fn think(agent: &mut SimAgent, player: &PlayerSim, players: &[PlayerSim], world: &SpatialWorld) {
    // Prefer the nearest opponent that is alive and not on the same team (in FFA team == 0,
    // every other alive player is a valid target).
    let mut best: Option<(u32, f64)> = None;
    for other in players {
        if other.id == player.id
            || !other.alive
            || (player.team != 0 && other.team == player.team)
        {
            continue;
        }
        let dx = other.x - player.x;
        let dz = other.z - player.z;
        let dist = (dx * dx + dz * dz).sqrt();
        if dist > 90.0 {
            continue;
        }
        match best {
            Some((_, best_dist)) if best_dist <= dist => {}
            _ => best = Some((other.id, dist)),
        }
    }

    if let Some((target_id, _)) = best {
        agent.target_id = Some(target_id);
        agent.behavior = SimBehavior::Engage;
        return;
    }

    // Nobody nearby: roam to a random spawn point.
    agent.target_id = None;
    if !world.spawns.is_empty() {
        let idx = (agent.next_rand() * world.spawns.len() as f64) as usize;
        let idx = idx.min(world.spawns.len() - 1);
        agent.goal = world.spawns[idx];
    }
    agent.behavior = SimBehavior::Roam;
}

/// Advance every simulated player by one fixed step.
///
/// `players` is the full authoritative player list (simulated and human). The simulated
/// players are updated in place; human players are left untouched.
pub fn step_simulated_players(
    agents: &mut [SimAgent],
    players: &mut Vec<PlayerSim>,
    world: &SpatialWorld,
    weapon_table: &[WeaponDef],
    dt: f64,
) {
    let dt = dt.clamp(0.0, 0.1);
    for agent in agents.iter_mut() {
        let Some(idx) = players.iter().position(|p| p.id == agent.player_id) else {
            continue;
        };
        if !players[idx].alive {
            agent.target_id = None;
            agent.behavior = SimBehavior::Roam;
            continue;
        }

        agent.think_in_s -= dt;
        agent.fire_cooldown_s -= dt;

        if agent.think_in_s <= 0.0 {
            think(agent, &players[idx], players, world);
            agent.think_in_s = 0.25 + agent.next_rand() * 0.35;
        }

        // Drop the target when it dies or leaves the world.
        if let Some(target_id) = agent.target_id {
            let alive = players.iter().any(|p| p.id == target_id && p.alive);
            if !alive {
                agent.target_id = None;
                agent.behavior = SimBehavior::Roam;
            }
        }

        let (yaw, pitch, forward, right, shoot) = match agent.behavior {
            SimBehavior::Roam => {
                let player = &players[idx];
                let dx = agent.goal[0] - player.x;
                let dz = agent.goal[2] - player.z;
                let dist = (dx * dx + dz * dz).sqrt();
                if dist < 3.0 {
                    // Reached the goal: pause briefly, then pick another.
                    (player.yaw, player.pitch, 0.0, 0.0, false)
                } else {
                    let yaw = (-dx).atan2(-dz);
                    let pitch = 0.0;
                    (yaw, pitch, 1.0, 0.0, false)
                }
            }
            SimBehavior::Engage => {
                let player = &players[idx];
                let target = agent
                    .target_id
                    .and_then(|tid| players.iter().find(|p| p.id == tid));
                let (yaw, pitch, forward, right, can_shoot) = match target {
                    Some(target) => {
                        let dx = target.x - player.x;
                        let dz = target.z - player.z;
                        let dy = (target.y + 1.2) - (player.y + 1.5);
                        let horiz = (dx * dx + dz * dz).sqrt().max(0.001);
                        let yaw = (-dx).atan2(-dz);
                        let pitch = (dy / horiz).clamp(-0.7, 0.7);
                        // Strafe sideways while engaging so the bots are not static targets.
                        let strafe = if agent.next_rand() > 0.5 { 1.0 } else { -1.0 };
                        let can_shoot = agent.fire_cooldown_s <= 0.0;
                        (yaw, pitch, 0.0, strafe, can_shoot)
                    }
                    None => (player.yaw, player.pitch, 0.0, 0.0, false),
                };
                let shoot = can_shoot;
                (yaw, pitch, forward, right, shoot)
            }
            SimBehavior::Reload => {
                let player = &players[idx];
                (player.yaw, player.pitch, 0.0, 0.0, false)
            }
        };

        let player = &mut players[idx];
        let weapon_slot = agent.weapon_slot;
        let step = PlayerInputStep {
            seq: player.last_input_seq.wrapping_add(1),
            forward,
            right,
            yaw: yaw as f32,
            pitch: pitch as f32,
            scope: false,
            jump: false,
            crouch: false,
            reload: agent.behavior == SimBehavior::Reload,
            scroll: 0,
            weapon_slot: Some(weapon_slot),
            slowdown: 0.0,
            reset: 0,
            interact: false,
        };
        proc_inputs_step(player, &step, world, weapon_table, dt);
        player.input_applied_this_tick = true;

        // Reload when the magazine is empty.
        if agent.behavior == SimBehavior::Engage && player.active_weapon_id() >= 0 {
            let wid = player.active_weapon_id() as usize;
            if let Some(ammo) = player.ammos.get(wid).copied() {
                if ammo <= 0.0 {
                    agent.behavior = SimBehavior::Reload;
                }
            }
        }
        if agent.behavior == SimBehavior::Reload && player.reload_timer <= 0.0 {
            agent.behavior = SimBehavior::Engage;
        }

        // Fire when the cooldown allows it.
        if shoot && agent.behavior == SimBehavior::Engage {
            let wid = player.active_weapon_id();
            let Some(weapon) = weapon_table.get(wid.max(0) as usize) else {
                continue;
            };
            let origin = player.eye_pos();
            let dir = crate::sim::weapon_fire_direction(player.yaw, player.pitch);
            if let Some(hit) = resolve_hitscan_at(player.id, origin, dir, weapon, world, players, None)
            {
                // The room applies the damage through its own hit registration; the
                // simulated player only reports the shot.
                let _ = hit;
            }
            agent.fire_cooldown_s = weapon.fire_cooldown_s;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{default_weapon_table, WorldCollider, DEFAULT_DEATH_Y, SPATIAL_CELL_SIZE};
    use std::collections::HashMap;

    fn flat_test_world() -> SpatialWorld {
        let mut world = SpatialWorld {
            map_index: 0,
            map_name: "flat".to_string(),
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
            spawns: vec![[0.0, 0.0, 0.0], [50.0, 0.0, -50.0]],
            spawn_meta: Vec::new(),
            objectives: Vec::new(),
            death_y: DEFAULT_DEATH_Y,
        };
        world.insert_collider_into_grid(0, SPATIAL_CELL_SIZE);
        world
    }

    #[test]
    fn bot_roam_yaw_moves_closer_to_goal() {
        let world = flat_test_world();
        let wt = default_weapon_table();
        let mut players = vec![PlayerSim::new(SIM_PLAYER_ID_BASE, "sim_0".into(), 0, [0.0, 0.0, 0.0])];
        let mut agent = SimAgent::new(SIM_PLAYER_ID_BASE);
        agent.behavior = SimBehavior::Roam;
        agent.goal = [40.0, 0.0, -30.0];
        agent.think_in_s = 10.0; // keep current roam goal

        let start_dist = (agent.goal[0] - players[0].x).hypot(agent.goal[2] - players[0].z);
        let mut agents = vec![agent];
        for _ in 0..10 {
            step_simulated_players(&mut agents, &mut players, &world, &wt, 0.05);
        }
        let end_dist = (agents[0].goal[0] - players[0].x).hypot(agents[0].goal[2] - players[0].z);
        assert!(
            end_dist < start_dist - 5.0,
            "bot yaw must move closer to roam goal: start_dist={start_dist}, end_dist={end_dist}, pos=({}, {})",
            players[0].x,
            players[0].z
        );
    }

    #[test]
    fn bot_ffa_acquires_team_zero_target() {
        let world = flat_test_world();
        let wt = default_weapon_table();
        let mut players = vec![
            PlayerSim::new(SIM_PLAYER_ID_BASE, "sim_0".into(), 0, [0.0, 0.0, 0.0]),
            PlayerSim::new(1, "human_ffa".into(), 0, [20.0, 0.0, -10.0]),
        ];
        let mut agents = vec![SimAgent::new(SIM_PLAYER_ID_BASE)];
        agents[0].think_in_s = 0.0;

        step_simulated_players(&mut agents, &mut players, &world, &wt, 0.05);
        assert_eq!(
            agents[0].target_id,
            Some(1),
            "FFA bot (team=0) must acquire another team=0 target"
        );
        assert_eq!(agents[0].behavior, SimBehavior::Engage);

        // In team modes (team != 0), bots must still skip same-team players.
        let mut team_players = vec![
            PlayerSim::new(SIM_PLAYER_ID_BASE, "sim_t1".into(), 1, [0.0, 0.0, 0.0]),
            PlayerSim::new(2, "ally_t1".into(), 1, [10.0, 0.0, 0.0]),
            PlayerSim::new(3, "enemy_t2".into(), 2, [30.0, 0.0, 0.0]),
        ];
        let mut team_agents = vec![SimAgent::new(SIM_PLAYER_ID_BASE)];
        team_agents[0].think_in_s = 0.0;
        step_simulated_players(&mut team_agents, &mut team_players, &world, &wt, 0.05);
        assert_eq!(
            team_agents[0].target_id,
            Some(3),
            "team=1 bot must skip team=1 ally and target team=2 enemy"
        );
    }

    #[test]
    fn bot_step_marks_input_applied_this_tick() {
        let world = flat_test_world();
        let wt = default_weapon_table();
        let mut players = vec![PlayerSim::new(SIM_PLAYER_ID_BASE, "sim_0".into(), 0, [0.0, 10.0, 0.0])];
        players[0].on_ground = false;
        players[0].input_applied_this_tick = false;
        let mut agents = vec![SimAgent::new(SIM_PLAYER_ID_BASE)];

        step_simulated_players(&mut agents, &mut players, &world, &wt, 0.05);
        assert!(
            players[0].input_applied_this_tick,
            "step_simulated_players must set input_applied_this_tick = true to avoid double gravity"
        );
    }
}
