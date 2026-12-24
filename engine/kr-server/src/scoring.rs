//! Authoritative match scoring, kill/death accounting, respawn timers, and end-of-match flow.
//!
//! Note: The shipped Krunker client binary contains no local scoring/respawn engine
//! (`kr-sim/src/real_physics.rs`); all match scoring and lifecycle state is server-authoritative.
//! Kill reward formulas match `KrunkNative/shared/src/player.c:3595-3675` (`combat_kill_reward`,
//! `player_score`, `GAME_SCORE_CAP = 13000`, `GAME_FEED_TIMER = 2.0 s`), and mode/round/team/
//! overtime rules match `KrunkNative/shared/src/modes/mode_round.c:344-635,1015-1039`.

use crate::protocol::MpValue;
use crate::sim::{reset_player_ammo, PlayerSim, SpatialWorld, WeaponDef};

pub const BASE_KILL_SCORE: i32 = 50;
pub const QUICK_SCOPE_SCORE: i32 = 75;
pub const NO_SCOPE_SCORE: i32 = 100;
pub const HEADSHOT_BONUS: i32 = 50;
pub const MELEE_HEADSHOT_BONUS: i32 = 25;
pub const MELEE_EXECUTION_SCORE: i32 = 150;
pub const FIRST_BLOOD_SCORE: i32 = 25;
pub const REVENGE_SCORE: i32 = 25;
pub const LONGSHOT_SCORE: i32 = 25;
pub const CLOSE_CALL_SCORE: i32 = 20;
pub const COMEBACK_SCORE: i32 = 25;
pub const BUZZKILL_5_SCORE: i32 = 10;
pub const BUZZKILL_10_SCORE: i32 = 25;
pub const DRIFTKILL_SCORE: i32 = 50;
pub const MID_AIR_SCORE: i32 = 25;
pub const TURBO_KILL_SCORE: i32 = 25;
pub const OBJECTIVE_CAPTURE_SCORE: i32 = 25;
/// Matches shipped `GAME_FEED_TIMER` (`KrunkNative/shared/include/shared.h:2162`: `2.0f`).
pub const GAME_FEED_TIMER_S: f64 = 2.0;
/// Matches shipped `GAME_SCORE_CAP` (`KrunkNative/shared/include/shared.h:2165`: `13000`).
pub const GAME_SCORE_CAP: i32 = 13_000;
/// Matches shipped `MODE_OVERTIME` (`KrunkNative/shared/include/modes.h:95`: `60.0f`).
pub const MODE_OVERTIME_S: f64 = 60.0;
/// Team slots `0..=5` (`0` = FFA/none, `1..=5` = teams; `modes.h:73`).
pub const MODE_TEAMS: usize = 6;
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

/// Subset of shipped `GameModeConfig` (`modes.c`, `mode_columns.h`) supported by `kr-server`.
/// Modes not listed here (CTF, KC, Gun Game, Infected, Hide, Prop Hunt, Race, Bhop, Defuse, Raid,
/// Zombies, etc.) require entities/AI/state not present in `kr-server`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModeRules {
    pub mode_index: u32,
    pub teams: bool,
    pub multi_team: u8,
    pub objective: bool,
    pub no_score_c: bool,
    pub no_streaks: bool,
}

/// Resolve shipped rules for `mode_index`; unsupported modes fall back to FFA rules (no fake modes).
pub const fn mode_rules_for(mode_index: u32) -> ModeRules {
    match mode_index {
        1 => ModeRules {
            mode_index: 1,
            teams: true,
            multi_team: 0,
            objective: false,
            no_score_c: false,
            no_streaks: false,
        },
        2 => ModeRules {
            mode_index: 2,
            teams: true,
            multi_team: 0,
            objective: true,
            no_score_c: false,
            no_streaks: false,
        },
        3 => ModeRules {
            mode_index: 3,
            teams: true,
            multi_team: 0,
            objective: true,
            no_score_c: true,
            no_streaks: false,
        },
        19 => ModeRules {
            mode_index: 19,
            teams: true,
            multi_team: 0,
            objective: false,
            no_score_c: true,
            no_streaks: false,
        },
        25 => ModeRules {
            mode_index: 25,
            teams: true,
            multi_team: 0,
            objective: true,
            no_score_c: false,
            no_streaks: false,
        },
        26 => ModeRules {
            mode_index: 26,
            teams: true,
            multi_team: 4,
            objective: false,
            no_score_c: false,
            no_streaks: false,
        },
        _ => ModeRules {
            mode_index,
            teams: false,
            multi_team: 0,
            objective: false,
            no_score_c: false,
            no_streaks: false,
        },
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KillMedal {
    pub name: &'static str,
    pub score: i32,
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
    /// Actual score delta applied after the `13000` cap (`0` when capped).
    pub score_delta: i32,
    /// Shipped reward pairs encoded in S2C `"6"` (`GET_KILL`).
    pub medals: Vec<KillMedal>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchEndSummary {
    pub winner_id: u32,
    pub winner_name: String,
    pub mode_index: u32,
    pub win_team: u8,
    pub empty_lobby_override: bool,
    pub scoreboard: Vec<ScoreboardEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RoundEvent {
    MatchEnded(MatchEndSummary),
    NextRound {
        rounds_left: u32,
        win_team: u8,
        has_round_wins: bool,
        team_round_wins: [i32; MODE_TEAMS],
        clear_team_scores: bool,
    },
    Overtime {
        clear_team_scores: bool,
    },
    RestartMatch,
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
    pub mode_index: u32,
    pub match_duration_s: f64,
    pub time_left_s: f64,
    pub intermission_left_s: f64,
    /// When true (toggled by `/freezetime`), the match countdown clock is paused.
    pub time_frozen: bool,
    pub score_limit: i32,
    pub respawn_delay_s: f64,
    pub game_rounds: u32,
    pub rounds_left: u32,
    pub best_of: bool,
    pub no_draws: bool,
    pub in_overtime: bool,
    pub has_round_wins: bool,
    pub team_scores: [i32; MODE_TEAMS],
    pub team_round_wins: [i32; MODE_TEAMS],
    pub is_pub_type: bool,
    pub no_score_limit: bool,
    /// Shipped v10.0.3 quirk (`deob-10.0.3.js:219806,221681`): `isEmptyLobby` stays `true` for
    /// non-sandbox non-Raid public matches with `players.length > 0`, overriding winner to `-1`.
    /// Default `false` here so active rooms still resolve win/loss (`didWin=1`/`0`); empty rooms
    /// (`players.is_empty()`) always resolve `winner_id=0` (`didWin=-1`).
    pub empty_lobby_override: bool,
    pub kill_rewards: bool,
    pub no_streaks: bool,
    pub kill_count: u32,
    pub clock_s: f64,
    pub spawn_counter: usize,
    pub spawn_rng: u64,
}

impl Default for ScoringState {
    fn default() -> Self {
        Self {
            phase: MatchPhase::Active,
            mode_index: 0,
            match_duration_s: DEFAULT_MATCH_DURATION_S,
            time_left_s: DEFAULT_MATCH_DURATION_S,
            intermission_left_s: 0.0,
            time_frozen: false,
            score_limit: DEFAULT_SCORE_LIMIT,
            respawn_delay_s: DEFAULT_RESPAWN_DELAY_S,
            game_rounds: 1,
            rounds_left: 0,
            best_of: false,
            no_draws: false,
            in_overtime: false,
            has_round_wins: false,
            team_scores: [0; MODE_TEAMS],
            team_round_wins: [0; MODE_TEAMS],
            is_pub_type: true,
            no_score_limit: false,
            empty_lobby_override: false,
            kill_rewards: true,
            no_streaks: false,
            kill_count: 0,
            clock_s: 0.0,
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

    /// Assign team per `mode_pick_team_of` (`mode_round.c:604-635`).
    pub fn pick_team(&self, players: &[PlayerSim], requested: u8) -> u8 {
        let rules = mode_rules_for(self.mode_index);
        if !rules.teams {
            return 0;
        }
        if requested > 0 && (requested as usize) < MODE_TEAMS {
            return requested;
        }
        if rules.multi_team > 0 {
            let max_team = usize::from(rules.multi_team).min(MODE_TEAMS - 1);
            let mut counts = [0usize; MODE_TEAMS];
            for other in players {
                let t = usize::from(other.team);
                if t > 0 && t <= max_team {
                    counts[t] += 1;
                }
            }
            let mut team = 2usize.min(max_team);
            for (t, &c) in counts.iter().enumerate().take(max_team + 1).skip(1) {
                if c < counts[team] {
                    team = t;
                }
            }
            return team as u8;
        }
        let mut team1 = 0usize;
        let mut team2 = 0usize;
        for other in players {
            if other.team == 1 {
                team1 += 1;
            } else if other.team == 2 {
                team2 += 1;
            }
        }
        if team1 >= team2 {
            2
        } else {
            1
        }
    }

    /// Winning team per `mode_win_team` (`mode_round.c:344-357`).
    pub fn win_team(&self, use_scores: bool) -> u8 {
        if !mode_rules_for(self.mode_index).teams {
            return 0;
        }
        let scores = if !use_scores && self.has_round_wins {
            &self.team_round_wins
        } else {
            &self.team_scores
        };
        let mut best = 0i32;
        let mut team = 0u8;
        let mut unique = false;
        for (t, &s) in scores.iter().enumerate().skip(1) {
            if s >= best {
                unique = s > best;
                best = s;
                team = t as u8;
            }
        }
        if best == 0 || (!unique && self.no_draws) {
            0
        } else {
            team
        }
    }

    /// Apply damage from `killer_id` to `victim_id`. Returns `Some(KillRecord)` if lethal, with
    /// shipped `combat_kill_reward` medals (`player.c:3595-3651`) and `13000` cap (`player.c:3664`).
    /// `norm_distance` is `hit.distance / weapon.range` (`player.c:4241`).
    #[allow(clippy::too_many_arguments)]
    pub fn apply_damage(
        &mut self,
        players: &mut [PlayerSim],
        killer_id: u32,
        victim_id: u32,
        weapon_idx: i64,
        weapon: Option<&WeaponDef>,
        norm_distance: f64,
        damage: i32,
        headshot: bool,
    ) -> Option<KillRecord> {
        let rules = mode_rules_for(self.mode_index);
        let victim_idx = players.iter().position(|p| p.id == victim_id)?;
        if !players[victim_idx].alive {
            return None;
        }
        if players[victim_idx].god_mode {
            players[victim_idx].health = players[victim_idx].max_health;
            return None;
        }
        players[victim_idx].health = (players[victim_idx].health - damage).max(0);
        if players[victim_idx].health > 0 {
            return None;
        }

        // Victim died (`player.c:3839-3855`)
        let victim_prev_kill_streak = players[victim_idx].kill_streak;
        players[victim_idx].alive = false;
        players[victim_idx].deaths += 1;
        players[victim_idx].streak = 0;
        players[victim_idx].kill_streak = 0;
        players[victim_idx].last_killer_id = 0;
        if !self.no_streaks && !rules.no_streaks {
            players[victim_idx].death_streak += 1;
        }
        players[victim_idx].respawn_timer = self.respawn_delay_s;
        let victim_name = players[victim_idx].name.clone();
        self.kill_count = self.kill_count.saturating_add(1);

        let mut killer_name = "World".to_string();
        let mut killer_score = 0;
        let mut score_delta = 0;
        let mut medals = Vec::new();

        if let Some(kidx) = players.iter().position(|p| p.id == killer_id) {
            if killer_id != victim_id {
                players[victim_idx].last_killer_id = killer_id;
                players[kidx].kills += 1;

                let killer_prev_death_streak = players[kidx].death_streak;
                if !self.no_streaks && !rules.no_streaks {
                    players[kidx].streak += 1;
                    players[kidx].kill_streak += 1;
                    players[kidx].death_streak = 0;
                    if self.clock_s - players[kidx].last_kill_time_s >= GAME_FEED_TIMER_S {
                        players[kidx].streak = 0;
                    }
                }
                players[kidx].last_kill_time_s = self.clock_s;

                if self.kill_rewards {
                    let mut raw_score = 0i32;
                    if self.kill_count <= 1 {
                        medals.push(KillMedal { name: "First Blood", score: FIRST_BLOOD_SCORE });
                        raw_score += FIRST_BLOOD_SCORE;
                    }
                    if players[kidx].last_killer_id != 0 && players[kidx].last_killer_id == victim_id {
                        players[kidx].last_killer_id = 0;
                        medals.push(KillMedal { name: "Revenge", score: REVENGE_SCORE });
                        raw_score += REVENGE_SCORE;
                    }

                    let is_melee = weapon.is_some_and(|w| w.melee);
                    if is_melee {
                        medals.push(KillMedal { name: "Execution", score: MELEE_EXECUTION_SCORE });
                        raw_score += MELEE_EXECUTION_SCORE;
                        if headshot {
                            medals.push(KillMedal { name: "Headshot", score: MELEE_HEADSHOT_BONUS });
                            raw_score += MELEE_HEADSHOT_BONUS;
                        }
                    } else {
                        let custom = weapon.map(|w| w.kill_score).unwrap_or(0);
                        let scope = weapon.is_some_and(|w| w.scope);
                        // kr-server aim_val is Krunker convention: 1.0 = hip, 0.0 = fully aimed.
                        if custom > 0 {
                            medals.push(KillMedal { name: "", score: custom });
                            raw_score += custom;
                        } else if scope && players[kidx].aim_val >= 1.0 {
                            medals.push(KillMedal { name: "No Scope", score: NO_SCOPE_SCORE });
                            raw_score += NO_SCOPE_SCORE;
                        } else if !scope
                            || (players[kidx].aim_val <= 0.0 && players[kidx].aim_time > 0.18)
                            || players[kidx].aim_dir == 1
                        {
                            medals.push(KillMedal { name: "", score: BASE_KILL_SCORE });
                            raw_score += BASE_KILL_SCORE;
                        } else {
                            medals.push(KillMedal { name: "Quick Scope", score: QUICK_SCOPE_SCORE });
                            raw_score += QUICK_SCOPE_SCORE;
                        }
                        if headshot {
                            medals.push(KillMedal { name: "Headshot", score: HEADSHOT_BONUS });
                            raw_score += HEADSHOT_BONUS;
                        }
                        if let Some(w) = weapon {
                            if norm_distance * w.range > 200.0 {
                                medals.push(KillMedal { name: "Longshot", score: LONGSHOT_SCORE });
                                raw_score += LONGSHOT_SCORE;
                            }
                        }
                    }

                    if players[kidx].alive
                        && (players[kidx].health as f64) <= (players[kidx].max_health as f64) * 0.2
                    {
                        medals.push(KillMedal { name: "Close Call", score: CLOSE_CALL_SCORE });
                        raw_score += CLOSE_CALL_SCORE;
                    }
                    if killer_prev_death_streak >= 3 {
                        medals.push(KillMedal { name: "Comeback", score: COMEBACK_SCORE });
                        raw_score += COMEBACK_SCORE;
                    }
                    if victim_prev_kill_streak >= 10 {
                        medals.push(KillMedal { name: "Buzzkill", score: BUZZKILL_10_SCORE });
                        raw_score += BUZZKILL_10_SCORE;
                    } else if victim_prev_kill_streak >= 5 {
                        medals.push(KillMedal { name: "Buzzkill", score: BUZZKILL_5_SCORE });
                        raw_score += BUZZKILL_5_SCORE;
                    }
                    if players[kidx].slide_timer > 0.0 {
                        medals.push(KillMedal { name: "Driftkill", score: DRIFTKILL_SCORE });
                        raw_score += DRIFTKILL_SCORE;
                    }
                    if players[kidx].air_time >= 0.4 {
                        medals.push(KillMedal { name: "Mid Air", score: MID_AIR_SCORE });
                        raw_score += MID_AIR_SCORE;
                    }
                    let speed_u_s = (players[kidx].vel_x * players[kidx].vel_x
                        + players[kidx].vel_y * players[kidx].vel_y
                        + players[kidx].vel_z * players[kidx].vel_z)
                        .sqrt();
                    if speed_u_s >= 180.0 {
                        medals.push(KillMedal { name: "Turbo Kill", score: TURBO_KILL_SCORE });
                        raw_score += TURBO_KILL_SCORE;
                    }

                    const FEEDS: [&str; 7] = [
                        "Double Kill",
                        "Triple Kill",
                        "Quad Kill",
                        "Multi Kill",
                        "Mega Kill",
                        "Ultra Kill",
                        "Super Kill",
                    ];
                    for i in (0..FEEDS.len()).rev() {
                        if players[kidx].streak > i as u32 {
                            let pts = ((i + 1) as i32) * 50;
                            medals.push(KillMedal { name: FEEDS[i], score: pts });
                            raw_score += pts;
                            break;
                        }
                    }

                    let prev_score = players[kidx].score;
                    players[kidx].score += raw_score;
                    score_delta = if self.is_pub_type
                        && !self.no_score_limit
                        && players[kidx].score > GAME_SCORE_CAP
                    {
                        players[kidx].score = GAME_SCORE_CAP;
                        0
                    } else {
                        players[kidx].score - prev_score
                    };

                    let kteam = usize::from(players[kidx].team);
                    if rules.teams && kteam > 0 && kteam < MODE_TEAMS && !rules.no_score_c && !rules.objective {
                        self.team_scores[kteam] += score_delta;
                    }
                }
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
            score_delta,
            medals,
        })
    }

    /// Award objective capture points (subject to `13000` cap and `mode_on_score` team tally).
    /// Returns the applied score delta (`0` when capped or player not found).
    pub fn award_objective(&mut self, players: &mut [PlayerSim], player_id: u32) -> i32 {
        let rules = mode_rules_for(self.mode_index);
        let Some(p) = players.iter_mut().find(|p| p.id == player_id) else {
            return 0;
        };
        let prev = p.score;
        p.score += OBJECTIVE_CAPTURE_SCORE;
        let delta = if self.is_pub_type && !self.no_score_limit && p.score > GAME_SCORE_CAP {
            p.score = GAME_SCORE_CAP;
            0
        } else {
            p.score - prev
        };
        let pteam = usize::from(p.team);
        if rules.teams && pteam > 0 && pteam < MODE_TEAMS && !rules.no_score_c {
            self.team_scores[pteam] += delta;
        }
        delta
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
        player.aim_val = 1.0;
        player.aim_time = 0.0;
        player.aim_dir = 0;
        player.air_time = 0.0;
        player.kill_streak = 0;
        player.health = player.max_health;
        player.alive = true;
        player.respawn_timer = 0.0;
        player.state_history.clear();
        reset_player_ammo(player, weapon_table, None);
        true
    }

    /// Advance match clock, respawn timers, rounds, best-of, overtime, and end-of-match flow
    /// matching `mode_end_game` (`KrunkNative/shared/src/modes/mode_round.c:372-470`).
    pub fn tick(
        &mut self,
        players: &mut [PlayerSim],
        world: &SpatialWorld,
        weapon_table: &[WeaponDef],
        dt: f64,
    ) -> Option<RoundEvent> {
        match self.phase {
            MatchPhase::Waiting => {
                if !players.is_empty() {
                    self.phase = MatchPhase::Active;
                    self.time_left_s = self.match_duration_s;
                }
                None
            }
            MatchPhase::Active => {
                self.clock_s += dt;
                if !self.time_frozen {
                    self.time_left_s = (self.time_left_s - dt).max(0.0);
                }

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

                let rules = mode_rules_for(self.mode_index);
                let score_reached = self.score_limit > 0
                    && if rules.teams {
                        self.team_scores[1..MODE_TEAMS]
                            .iter()
                            .any(|&s| s >= self.score_limit)
                    } else {
                        players.iter().any(|p| p.score >= self.score_limit)
                    };
                if self.time_left_s <= 0.0 || score_reached {
                    let mut match_won = false;
                    let mut clear_team_scores = false;
                    if self.best_of {
                        let round_winner = self.win_team(true);
                        self.team_scores = [0; MODE_TEAMS];
                        clear_team_scores = true;
                        self.in_overtime = false;
                        if round_winner > 0 {
                            self.has_round_wins = true;
                            self.team_round_wins[usize::from(round_winner)] += 1;
                            match_won = (self.team_round_wins[usize::from(round_winner)] as u32) * 2
                                >= self.game_rounds.max(1);
                        } else if self.no_draws && rules.teams {
                            self.in_overtime = true;
                            self.time_left_s = MODE_OVERTIME_S;
                            return Some(RoundEvent::Overtime { clear_team_scores });
                        }
                    } else if rules.teams {
                        let round_winner = self.win_team(true);
                        if round_winner > 0 {
                            self.has_round_wins = true;
                            self.team_round_wins[usize::from(round_winner)] += 1;
                        }
                    }

                    if self.rounds_left > 0 && !match_won {
                        self.rounds_left -= 1;
                        let lead = self.win_team(false);
                        self.time_left_s = self.match_duration_s;
                        self.in_overtime = false;
                        for p in players.iter_mut() {
                            p.alive = false;
                        }
                        for i in 0..players.len() {
                            let snapshot = players.to_vec();
                            self.try_respawn(&mut players[i], &snapshot, world, weapon_table, true);
                        }
                        return Some(RoundEvent::NextRound {
                            rounds_left: self.rounds_left,
                            win_team: lead,
                            has_round_wins: self.has_round_wins,
                            team_round_wins: self.team_round_wins,
                            clear_team_scores,
                        });
                    }

                    let empty_override = self.empty_lobby_override
                        && self.is_pub_type
                        && self.mode_index != 23
                        && !players.is_empty();
                    if self.no_draws && !empty_override {
                        let has_winner = if rules.teams {
                            self.win_team(false) > 0
                        } else {
                            !players.is_empty()
                        };
                        if !has_winner {
                            self.in_overtime = true;
                            self.time_left_s = MODE_OVERTIME_S;
                            return Some(RoundEvent::Overtime { clear_team_scores });
                        }
                    }

                    self.phase = MatchPhase::Ended;
                    self.intermission_left_s = DEFAULT_INTERMISSION_S;
                    let win_team = if empty_override { 0 } else { self.win_team(false) };
                    let mut summary = build_match_end_summary(players);
                    summary.mode_index = self.mode_index;
                    summary.win_team = win_team;
                    summary.empty_lobby_override = empty_override;
                    if empty_override {
                        summary.winner_id = 0;
                        summary.winner_name.clear();
                    }
                    return Some(RoundEvent::MatchEnded(summary));
                }
                None
            }
            MatchPhase::Ended => {
                self.intermission_left_s = (self.intermission_left_s - dt).max(0.0);
                if self.intermission_left_s <= 0.0 {
                    // Reset match for next series
                    self.phase = MatchPhase::Active;
                    self.time_left_s = self.match_duration_s;
                    self.rounds_left = self.game_rounds.saturating_sub(1);
                    self.in_overtime = false;
                    self.has_round_wins = false;
                    self.team_scores = [0; MODE_TEAMS];
                    self.team_round_wins = [0; MODE_TEAMS];
                    self.kill_count = 0;
                    self.clock_s = 0.0;
                    for p in players.iter_mut() {
                        p.score = 0;
                        p.kills = 0;
                        p.deaths = 0;
                        p.streak = 0;
                        p.kill_streak = 0;
                        p.death_streak = 0;
                        p.last_killer_id = 0;
                        p.last_kill_time_s = -10.0;
                        p.alive = false;
                    }
                    for i in 0..players.len() {
                        let snapshot = players.to_vec();
                        self.try_respawn(&mut players[i], &snapshot, world, weapon_table, true);
                    }
                    return Some(RoundEvent::RestartMatch);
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
        mode_index: 0,
        win_team: 0,
        empty_lobby_override: false,
        scoreboard,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode_rules_for_ctf_and_kill_confirmed() {
        let ctf = mode_rules_for(3);
        assert_eq!(ctf.mode_index, 3);
        assert!(ctf.teams);
        assert_eq!(ctf.multi_team, 0);
        assert!(ctf.objective);
        assert!(ctf.no_score_c);

        let kc = mode_rules_for(19);
        assert_eq!(kc.mode_index, 19);
        assert!(kc.teams);
        assert_eq!(kc.multi_team, 0);
        assert!(!kc.objective);
        assert!(kc.no_score_c);
    }
}
