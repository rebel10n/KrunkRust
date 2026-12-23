//! Authoritative match scoring, kill/death accounting, respawn timers, and end-of-match flow.
//!
//! Note: The shipped Krunker client binary contains no local scoring/respawn engine
//! (`kr-sim/src/real_physics.rs`); all match scoring and lifecycle state is server-authoritative.

use crate::protocol::MpValue;
use crate::sim::{reset_player_ammo, PlayerSim, SpatialWorld, WeaponDef};

pub const KILL_SCORE: i32 = 100;
pub const HEADSHOT_BONUS: i32 = 50;
pub const OBJECTIVE_CAPTURE_SCORE: i32 = 25;
/// Matches shipped `GAME_DEATH_DELAY` (`KrunkNative/shared/include/shared.h:2155`: `2.8f`).
pub const DEFAULT_RESPAWN_DELAY_S: f64 = 2.8;
/// Matches shipped default `config.gameTime = 4` minutes (`KrunkNative/shared/src/game.c:37,596`).
pub const DEFAULT_MATCH_DURATION_S: f64 = 240.0;
/// Matches shipped v10 FFA default `config.score_limit = 0` (time-only, no score cap;
/// `KrunkNative/shared/src/game.c:41`). Non-zero limits can still be configured per room.
pub const DEFAULT_SCORE_LIMIT: i32 = 0;
/// Matches shipped `GAME_END_TIMER` (`KrunkNative/shared/include/shared.h:2154`: `25.0f`,
/// `ruleset.h:29`, `deob-10.0.3.js:22540` `config.endTimer = 25`).
pub const DEFAULT_INTERMISSION_S: f64 = 25.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchPhase {
    Waiting,
    Active,
    Ended,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KillRecord {
    pub killer_id: u32,
    pub killer_name: String,
    pub victim_id: u32,
    pub victim_name: String,
    pub weapon_idx: i64,
    pub headshot: bool,
    pub killer_score: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchEndSummary {
    pub winner_id: u32,
    pub winner_name: String,
    pub scoreboard: Vec<ScoreboardEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScoreboardEntry {
    pub player_id: u32,
    pub name: String,
    pub score: i32,
    pub kills: u32,
    pub deaths: u32,
}

impl ScoreboardEntry {
    pub fn to_mp_value(&self) -> MpValue {
        MpValue::Array(vec![
            MpValue::Uint(u64::from(self.player_id)),
            MpValue::Str(self.name.clone()),
            MpValue::Int(i64::from(self.score)),
            MpValue::Uint(u64::from(self.kills)),
            MpValue::Uint(u64::from(self.deaths)),
        ])
    }
}

/// Authoritative match rules & clock.
#[derive(Debug, Clone)]
pub struct ScoringState {
    pub phase: MatchPhase,
    pub time_left_s: f64,
    pub intermission_left_s: f64,
    pub score_limit: i32,
    pub respawn_delay_s: f64,
    pub spawn_counter: usize,
    pub spawn_rng: u64,
}

impl Default for ScoringState {
    fn default() -> Self {
        Self {
            phase: MatchPhase::Active,
            time_left_s: DEFAULT_MATCH_DURATION_S,
            intermission_left_s: 0.0,
            score_limit: DEFAULT_SCORE_LIMIT,
            respawn_delay_s: DEFAULT_RESPAWN_DELAY_S,
            spawn_counter: 0,
            spawn_rng: 0x9e37_79b9_7f4a_7c15,
        }
    }
}

impl ScoringState {
    fn next_spawn_tie_pick(&mut self) -> usize {
        let mut x = self.spawn_rng;
        if x == 0 {
            x = 0x9e37_79b9_7f4a_7c15;
        }
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.spawn_rng = x;
        x as usize
    }
    /// Apply damage from `killer_id` to `victim_id`. Returns `Some(KillRecord)` if the hit killed the victim.
    pub fn apply_damage(
        &mut self,
        players: &mut [PlayerSim],
        killer_id: u32,
        victim_id: u32,
        weapon_idx: i64,
        damage: i32,
        headshot: bool,
    ) -> Option<KillRecord> {
        let victim_idx = players.iter().position(|p| p.id == victim_id)?;
        if !players[victim_idx].alive {
            return None;
        }
        players[victim_idx].health = (players[victim_idx].health - damage).max(0);
        if players[victim_idx].health > 0 {
            return None;
        }

        // Victim died
        players[victim_idx].alive = false;
        players[victim_idx].deaths += 1;
        players[victim_idx].streak = 0;
        players[victim_idx].respawn_timer = self.respawn_delay_s;
        let victim_name = players[victim_idx].name.clone();

        let mut killer_name = "World".to_string();
        let mut killer_score = 0;
        if let Some(kidx) = players.iter().position(|p| p.id == killer_id) {
            if killer_id != victim_id {
                let pts = KILL_SCORE + if headshot { HEADSHOT_BONUS } else { 0 };
                players[kidx].kills += 1;
                players[kidx].streak += 1;
                players[kidx].score += pts;
            }
            killer_name = players[kidx].name.clone();
            killer_score = players[kidx].score;
        }

        Some(KillRecord {
            killer_id,
            killer_name,
            victim_id,
            victim_name,
            weapon_idx,
            headshot,
            killer_score,
        })
    }

    pub fn award_objective(&mut self, players: &mut [PlayerSim], player_id: u32) {
        if let Some(p) = players.iter_mut().find(|p| p.id == player_id) {
            p.score += OBJECTIVE_CAPTURE_SCORE;
        }
    }

    /// Respawn a dead player once their timer has elapsed (or immediately if `force`),
    /// using shipped `game_get_spawn_point` (`KrunkNative/shared/src/player.c:288`,
    /// `shared/src/modes/mode_round.c:744-851`).
    pub fn try_respawn(
        &mut self,
        player: &mut PlayerSim,
        others: &[PlayerSim],
        world: &SpatialWorld,
        weapon_table: &[WeaponDef],
        force: bool,
    ) -> bool {
        if player.alive {
            return false;
        }
        if !force && player.respawn_timer > 0.0 {
            return false;
        }
        let tie_pick = self.next_spawn_tie_pick();
        let spawn = world.select_spawn_point(player.id, player.team, others, false, tie_pick);
        self.spawn_counter = self.spawn_counter.wrapping_add(1);
        player.x = spawn[0];
        player.y = spawn[1];
        player.z = spawn[2];
        player.spawn_pos = spawn;
        player.ground_y = spawn[1];
        player.vel_x = 0.0;
        player.vel_y = 0.0;
        player.vel_z = 0.0;
        player.on_ground = true;
        player.did_jump = false;
        player.health = player.max_health;
        player.alive = true;
        player.respawn_timer = 0.0;
        player.state_history.clear();
        reset_player_ammo(player, weapon_table, None);
        true
    }

    /// Advance match clock, respawn timers, and check end-of-match condition.
    pub fn tick(
        &mut self,
        players: &mut [PlayerSim],
        world: &SpatialWorld,
        weapon_table: &[WeaponDef],
        dt: f64,
    ) -> Option<MatchEndSummary> {
        match self.phase {
            MatchPhase::Waiting => {
                if !players.is_empty() {
                    self.phase = MatchPhase::Active;
                    self.time_left_s = DEFAULT_MATCH_DURATION_S;
                }
                None
            }
            MatchPhase::Active => {
                self.time_left_s = (self.time_left_s - dt).max(0.0);

                let mut due = Vec::new();
                for (i, p) in players.iter_mut().enumerate() {
                    if !p.alive {
                        p.respawn_timer = (p.respawn_timer - dt).max(0.0);
                        if p.respawn_timer <= 0.0 {
                            due.push(i);
                        }
                    }
                }
                for i in due {
                    let snapshot = players.to_vec();
                    self.try_respawn(&mut players[i], &snapshot, world, weapon_table, true);
                }

                let score_reached =
                    self.score_limit > 0 && players.iter().any(|p| p.score >= self.score_limit);
                if self.time_left_s <= 0.0 || score_reached {
                    self.phase = MatchPhase::Ended;
                    self.intermission_left_s = DEFAULT_INTERMISSION_S;
                    return Some(build_match_end_summary(players));
                }
                None
            }
            MatchPhase::Ended => {
                self.intermission_left_s = (self.intermission_left_s - dt).max(0.0);
                if self.intermission_left_s <= 0.0 {
                    // Reset match for next round
                    self.phase = MatchPhase::Active;
                    self.time_left_s = DEFAULT_MATCH_DURATION_S;
                    for p in players.iter_mut() {
                        p.score = 0;
                        p.kills = 0;
                        p.deaths = 0;
                        p.streak = 0;
                        p.alive = false;
                    }
                    for i in 0..players.len() {
                        let snapshot = players.to_vec();
                        self.try_respawn(&mut players[i], &snapshot, world, weapon_table, true);
                    }
                }
                None
            }
        }
    }
}

pub fn build_match_end_summary(players: &[PlayerSim]) -> MatchEndSummary {
    let mut scoreboard: Vec<ScoreboardEntry> = players
        .iter()
        .map(|p| ScoreboardEntry {
            player_id: p.id,
            name: p.name.clone(),
            score: p.score,
            kills: p.kills,
            deaths: p.deaths,
        })
        .collect();
    scoreboard.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| b.kills.cmp(&a.kills)));
    let (winner_id, winner_name) = scoreboard
        .first()
        .map(|e| (e.player_id, e.name.clone()))
        .unwrap_or((0, String::new()));
    MatchEndSummary {
        winner_id,
        winner_name,
        scoreboard,
    }
}
