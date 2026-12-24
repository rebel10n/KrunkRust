//! Server-side slash command dispatcher and native command handlers for `kr-server`.
//!
//! Dispatches leading-slash `ClientPacket::Chat` messages against the authoritative [`Room`],
//! [`PlayerSim`], [`ScoringState`], and [`SimAgent`] structures. Semantics match upstream
//! `Krunker_v10.0.3/deob/game.deob.js` (`godMode`, `noclip` / `SET_NOCLIP`, `SET_DEBUG`,
//! `SCRIPT_LOG`, bot controls, round/timer controls, skin loadout slots).

use crate::protocol::{encode_s2c_with_trailer, MpValue, S2cPacketId};
use crate::replication::{
    encode_add_players, encode_change_health, encode_chat, encode_remove_player,
    encode_sync_player_v27,
};
use crate::room::{now_ms, Room};
use crate::scoring::MatchPhase;
use crate::simbots::{is_simulated_player, spawn_single_bot};

/// Per-client server-authorized toggle flags (`/debugrender`, `/fpstrack`, `/kpdvision`, `/screenshotmode`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ClientToggleState {
    pub debug_render: bool,
    pub fps_track: bool,
    pub kpd_vision: bool,
    pub screenshot_mode: bool,
}

/// Recognized server-owned slash commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServerCommand {
    God,
    Noclip,
    AddBot,
    RemoveBots,
    Die,
    DieToEnemy,
    EndRound,
    FreezeTime,
    SkipEndTime,
    EquipSkin,
    EquipSkinAll,
    ClearPositionList,
    IncrementPositionList,
    ToggleBotFollow,
    ToggleBotLook,
    ToggleBotShoot,
    DebugRender,
    FpsTrack,
    KpdVision,
    ScreenshotMode,
    KrunkScript,
}

impl ServerCommand {
    /// Resolve a normalized (lowercase, no leading `/`) command name.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "god" => Some(Self::God),
            "noclip" => Some(Self::Noclip),
            "addbot" | "bot_add" | "bot" => Some(Self::AddBot),
            "removebots" => Some(Self::RemoveBots),
            "die" => Some(Self::Die),
            "dietoenemy" => Some(Self::DieToEnemy),
            "endround" => Some(Self::EndRound),
            "freezetime" => Some(Self::FreezeTime),
            "skipendtime" => Some(Self::SkipEndTime),
            "equipskin" => Some(Self::EquipSkin),
            "equipskinall" => Some(Self::EquipSkinAll),
            "clearpositionlist" => Some(Self::ClearPositionList),
            "incrementpositionlist" => Some(Self::IncrementPositionList),
            "togglebotfollow" => Some(Self::ToggleBotFollow),
            "togglebotlook" => Some(Self::ToggleBotLook),
            "togglebotshoot" => Some(Self::ToggleBotShoot),
            "debugrender" => Some(Self::DebugRender),
            "fpstrack" => Some(Self::FpsTrack),
            "kpdvision" => Some(Self::KpdVision),
            "screenshotmode" => Some(Self::ScreenshotMode),
            "ks" => Some(Self::KrunkScript),
            _ => None,
        }
    }

    pub const fn canonical_name(self) -> &'static str {
        match self {
            Self::God => "god",
            Self::Noclip => "noclip",
            Self::AddBot => "addbot",
            Self::RemoveBots => "removebots",
            Self::Die => "die",
            Self::DieToEnemy => "dietoenemy",
            Self::EndRound => "endround",
            Self::FreezeTime => "freezetime",
            Self::SkipEndTime => "skipendtime",
            Self::EquipSkin => "equipskin",
            Self::EquipSkinAll => "equipskinall",
            Self::ClearPositionList => "clearpositionlist",
            Self::IncrementPositionList => "incrementpositionlist",
            Self::ToggleBotFollow => "togglebotfollow",
            Self::ToggleBotLook => "togglebotlook",
            Self::ToggleBotShoot => "togglebotshoot",
            Self::DebugRender => "debugrender",
            Self::FpsTrack => "fpstrack",
            Self::KpdVision => "kpdvision",
            Self::ScreenshotMode => "screenshotmode",
            Self::KrunkScript => "ks",
        }
    }
}

/// Parsed slash command invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedSlashCommand {
    pub raw_name: String,
    pub command: Option<ServerCommand>,
    pub args: Vec<String>,
    pub rest: String,
}

/// Result of executing a slash command against a [`Room`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandResult {
    pub command: Option<ServerCommand>,
    pub ok: bool,
    pub message: String,
}

/// Parse a raw chat string. Returns `None` if the message does not start with `/`.
pub fn parse_slash_command(raw: &str) -> Option<ParsedSlashCommand> {
    let trimmed = raw.trim();
    let after_slash = trimmed.strip_prefix('/')?.trim_start();
    if after_slash.is_empty() {
        return Some(ParsedSlashCommand {
            raw_name: String::new(),
            command: None,
            args: Vec::new(),
            rest: String::new(),
        });
    }
    let split_idx = after_slash
        .find(char::is_whitespace)
        .unwrap_or(after_slash.len());
    let raw_name = after_slash[..split_idx].to_ascii_lowercase();
    let rest = after_slash[split_idx..].trim().to_string();
    let args = rest
        .split_whitespace()
        .map(|s| s.to_string())
        .collect::<Vec<_>>();
    let command = ServerCommand::from_name(&raw_name);
    Some(ParsedSlashCommand {
        raw_name,
        command,
        args,
        rest,
    })
}

/// Encode S2C `"noc"` (`SET_NOCLIP`, `0x22`) `[enabled]` (`game.deob.js:111769`, `266752`).
pub fn encode_set_noclip(enabled: bool) -> Vec<u8> {
    encode_s2c_with_trailer(
        &S2cPacketId::Unknown("noc".to_string()),
        &[MpValue::Bool(enabled)],
    )
}

/// Encode S2C `"debug"` (`SET_DEBUG`, `0x21`) `[enabled]` (`game.deob.js:266785`).
pub fn encode_set_debug(enabled: bool) -> Vec<u8> {
    encode_s2c_with_trailer(
        &S2cPacketId::Unknown("debug".to_string()),
        &[MpValue::Bool(enabled)],
    )
}

/// Encode S2C `"ksL"` (`SCRIPT_LOG`, `0x7C`) `[message]` (`protocol.rs:159`).
pub fn encode_script_log(message: &str) -> Vec<u8> {
    encode_s2c_with_trailer(
        &S2cPacketId::ScriptLog,
        &[MpValue::Str(message.to_string())],
    )
}

fn parse_bool_arg(arg: Option<&str>, current: bool) -> Result<bool, String> {
    match arg.map(|s| s.to_ascii_lowercase()).as_deref() {
        None => Ok(!current),
        Some("on" | "1" | "true" | "start" | "enable" | "enabled") => Ok(true),
        Some("off" | "0" | "false" | "stop" | "disable" | "disabled") => Ok(false),
        Some(other) => Err(format!("invalid boolean argument: {other}")),
    }
}

fn parse_team_arg(arg: Option<&str>) -> Result<Option<u8>, String> {
    match arg.map(|s| s.to_ascii_lowercase()).as_deref() {
        None => Ok(None),
        Some("red" | "1") => Ok(Some(1)),
        Some("blue" | "2") => Ok(Some(2)),
        Some(raw) => match raw.parse::<u8>() {
            Ok(t) if t <= 5 => Ok(Some(t)),
            _ => Err(format!("invalid team argument: {raw}")),
        },
    }
}

/// Execute a slash command sent by `sid` against `room`.
pub fn execute_slash_command(room: &mut Room, sid: u32, raw: &str) -> CommandResult {
    let Some(parsed) = parse_slash_command(raw) else {
        return CommandResult {
            command: None,
            ok: false,
            message: "not a slash command".to_string(),
        };
    };

    let Some(cmd) = parsed.command else {
        let msg = if parsed.raw_name.is_empty() {
            "Empty command".to_string()
        } else {
            format!("Unknown command: /{}", parsed.raw_name)
        };
        room.send_to(sid, encode_chat("Server", &msg));
        return CommandResult {
            command: None,
            ok: false,
            message: msg,
        };
    };

    let result = match cmd {
        ServerCommand::God => exec_god(room, sid, &parsed.args),
        ServerCommand::Noclip => exec_noclip(room, sid, &parsed.args),
        ServerCommand::AddBot => exec_add_bot(room, sid, &parsed.args),
        ServerCommand::RemoveBots => exec_remove_bots(room),
        ServerCommand::Die => exec_die(room, sid),
        ServerCommand::DieToEnemy => exec_die_to_enemy(room, sid),
        ServerCommand::EndRound => exec_end_round(room),
        ServerCommand::FreezeTime => exec_freeze_time(room, &parsed.args),
        ServerCommand::SkipEndTime => exec_skip_end_time(room),
        ServerCommand::EquipSkin => exec_equip_skin(room, sid, &parsed.args),
        ServerCommand::EquipSkinAll => exec_equip_skin_all(room, &parsed.args),
        ServerCommand::ClearPositionList => exec_clear_position_list(room),
        ServerCommand::IncrementPositionList => exec_increment_position_list(room, sid, &parsed.args),
        ServerCommand::ToggleBotFollow => exec_toggle_bot_follow(room, sid, &parsed.args),
        ServerCommand::ToggleBotLook => exec_toggle_bot_look(room, &parsed.args),
        ServerCommand::ToggleBotShoot => exec_toggle_bot_shoot(room, &parsed.args),
        ServerCommand::DebugRender => exec_debug_render(room, sid, &parsed.args),
        ServerCommand::FpsTrack => exec_fps_track(room, sid, &parsed.args),
        ServerCommand::KpdVision => exec_kpd_vision(room, sid, &parsed.args),
        ServerCommand::ScreenshotMode => exec_screenshot_mode(room, sid, &parsed.args),
        ServerCommand::KrunkScript => exec_ks(room, sid, &parsed.rest),
    };

    room.send_to(sid, encode_chat("Server", &result.message));
    result
}

fn exec_god(room: &mut Room, sid: u32, args: &[String]) -> CommandResult {
    let Some(idx) = room.players.iter().position(|p| p.id == sid) else {
        return CommandResult {
            command: Some(ServerCommand::God),
            ok: false,
            message: "Spawn in game first to toggle god mode".to_string(),
        };
    };
    let next = match parse_bool_arg(args.first().map(String::as_str), room.players[idx].god_mode) {
        Ok(v) => v,
        Err(e) => {
            return CommandResult {
                command: Some(ServerCommand::God),
                ok: false,
                message: e,
            };
        }
    };
    room.players[idx].god_mode = next;
    if next && room.players[idx].alive {
        let max_hp = room.players[idx].max_health;
        room.players[idx].health = max_hp;
        let (x, z) = (room.players[idx].x, room.players[idx].z);
        room.send_to(sid, encode_change_health(max_hp, None, x, z, true, true));
    }
    CommandResult {
        command: Some(ServerCommand::God),
        ok: true,
        message: if next {
            "God mode - Enabled".to_string()
        } else {
            "God mode - Disabled".to_string()
        },
    }
}

fn exec_noclip(room: &mut Room, sid: u32, args: &[String]) -> CommandResult {
    let Some(idx) = room.players.iter().position(|p| p.id == sid) else {
        return CommandResult {
            command: Some(ServerCommand::Noclip),
            ok: false,
            message: "Spawn in game first to toggle noclip".to_string(),
        };
    };
    let next = match parse_bool_arg(args.first().map(String::as_str), room.players[idx].noclip) {
        Ok(v) => v,
        Err(e) => {
            return CommandResult {
                command: Some(ServerCommand::Noclip),
                ok: false,
                message: e,
            };
        }
    };
    room.players[idx].noclip = next;
    if next {
        room.players[idx].on_ground = true;
        room.players[idx].vel_y = 0.0;
    }
    let ping_ms = room.clients.get(&sid).map(|c| c.ping_ms).unwrap_or(0);
    let snapshot = room.players[idx].clone();
    room.send_to(sid, encode_set_noclip(next));
    room.send_to(sid, encode_sync_player_v27(&snapshot, ping_ms));
    CommandResult {
        command: Some(ServerCommand::Noclip),
        ok: true,
        message: if next {
            "Noclip - Enabled".to_string()
        } else {
            "Noclip - Disabled".to_string()
        },
    }
}

fn exec_add_bot(room: &mut Room, _sid: u32, args: &[String]) -> CommandResult {
    let requested_team = match parse_team_arg(args.first().map(String::as_str)) {
        Ok(t) => t,
        Err(e) => {
            return CommandResult {
                command: Some(ServerCommand::AddBot),
                ok: false,
                message: e,
            };
        }
    };
    let team = match requested_team {
        Some(t) => t,
        None => room.scoring.pick_team(&room.players, 0),
    };
    let id = room.alloc_bot_id();
    let class_index = (id % 5) as u8;
    let (player, agent) = spawn_single_bot(
        id,
        team,
        class_index,
        &room.world,
        &room.weapon_table,
        &room.players,
    );
    let bot_name = player.name.clone();
    let bot_sock = format!("s_{id:06x}");
    let add_frame = encode_add_players(&[(bot_sock.as_str(), &player)]);
    room.players.push(player);
    room.sim_agents_mut().push(agent);
    room.set_sim_active(true);
    room.mark_leaders_dirty();
    room.broadcast(add_frame);

    CommandResult {
        command: Some(ServerCommand::AddBot),
        ok: true,
        message: format!("Added bot {bot_name} (sid {id}, team {team})"),
    }
}

fn exec_remove_bots(room: &mut Room) -> CommandResult {
    let removed_ids: Vec<u32> = room
        .players
        .iter()
        .filter(|p| is_simulated_player(p))
        .map(|p| p.id)
        .collect();
    let count = removed_ids.len();
    room.players.retain(|p| !is_simulated_player(p));
    room.sim_agents_mut().clear();
    for bot_id in removed_ids {
        room.replication.remove_player(bot_id);
        room.broadcast(encode_remove_player(bot_id));
    }
    if count > 0 {
        room.mark_leaders_dirty();
    }
    CommandResult {
        command: Some(ServerCommand::RemoveBots),
        ok: true,
        message: format!("Removed {count} bot(s)"),
    }
}

fn exec_die(room: &mut Room, sid: u32) -> CommandResult {
    let Some(name) = room
        .players
        .iter()
        .find(|p| p.id == sid && p.alive)
        .map(|p| p.name.clone())
    else {
        return CommandResult {
            command: Some(ServerCommand::Die),
            ok: false,
            message: "Player is not alive".to_string(),
        };
    };
    room.kill_player_by_world_force(sid);
    CommandResult {
        command: Some(ServerCommand::Die),
        ok: true,
        message: format!("Killed {name}"),
    }
}

fn exec_die_to_enemy(room: &mut Room, sid: u32) -> CommandResult {
    let Some((caller_team, caller_alive)) = room
        .players
        .iter()
        .find(|p| p.id == sid)
        .map(|p| (p.team, p.alive))
    else {
        return CommandResult {
            command: Some(ServerCommand::DieToEnemy),
            ok: false,
            message: "Player not in room".to_string(),
        };
    };
    if !caller_alive {
        return CommandResult {
            command: Some(ServerCommand::DieToEnemy),
            ok: false,
            message: "Player is not alive".to_string(),
        };
    }

    // Prefer an alive enemy, fall back to any opposing-team or non-self player.
    let enemy = room
        .players
        .iter()
        .find(|p| p.id != sid && p.alive && (caller_team == 0 || p.team != caller_team))
        .or_else(|| {
            room.players
                .iter()
                .find(|p| p.id != sid && (caller_team == 0 || p.team != caller_team))
        })
        .map(|p| (p.id, p.name.clone()));

    let Some((enemy_id, enemy_name)) = enemy else {
        return CommandResult {
            command: Some(ServerCommand::DieToEnemy),
            ok: false,
            message: "No enemy in room".to_string(),
        };
    };

    room.kill_player_by_enemy(sid, enemy_id);
    CommandResult {
        command: Some(ServerCommand::DieToEnemy),
        ok: true,
        message: format!("Died to {enemy_name}"),
    }
}

fn exec_end_round(room: &mut Room) -> CommandResult {
    if room.scoring.phase != MatchPhase::Active {
        return CommandResult {
            command: Some(ServerCommand::EndRound),
            ok: false,
            message: "Match is not active".to_string(),
        };
    }
    let was_frozen = room.scoring.time_frozen;
    room.scoring.time_frozen = false;
    room.scoring.time_left_s = 0.0;
    let event = room
        .scoring
        .tick(&mut room.players, &room.world, &room.weapon_table, 0.0);
    room.scoring.time_frozen = was_frozen;
    if let Some(ev) = event {
        room.apply_round_event(ev, now_ms());
    }
    CommandResult {
        command: Some(ServerCommand::EndRound),
        ok: true,
        message: "Round ended".to_string(),
    }
}

fn exec_freeze_time(room: &mut Room, args: &[String]) -> CommandResult {
    let next = match parse_bool_arg(args.first().map(String::as_str), room.scoring.time_frozen) {
        Ok(v) => v,
        Err(e) => {
            return CommandResult {
                command: Some(ServerCommand::FreezeTime),
                ok: false,
                message: e,
            };
        }
    };
    room.scoring.time_frozen = next;
    CommandResult {
        command: Some(ServerCommand::FreezeTime),
        ok: true,
        message: if next {
            "Freeze time - Enabled".to_string()
        } else {
            "Freeze time - Disabled".to_string()
        },
    }
}

fn exec_skip_end_time(room: &mut Room) -> CommandResult {
    if room.scoring.phase != MatchPhase::Ended {
        return CommandResult {
            command: Some(ServerCommand::SkipEndTime),
            ok: false,
            message: "Not in end-of-match intermission".to_string(),
        };
    }
    room.scoring.intermission_left_s = 0.0;
    let event = room
        .scoring
        .tick(&mut room.players, &room.world, &room.weapon_table, 0.0);
    if let Some(ev) = event {
        room.apply_round_event(ev, now_ms());
    }
    CommandResult {
        command: Some(ServerCommand::SkipEndTime),
        ok: true,
        message: "Skipped end time".to_string(),
    }
}

fn exec_equip_skin(room: &mut Room, sid: u32, args: &[String]) -> CommandResult {
    let Some(raw_id) = args.first() else {
        return CommandResult {
            command: Some(ServerCommand::EquipSkin),
            ok: false,
            message: "usage: /equipskin <skin_id>".to_string(),
        };
    };
    let Ok(skin_id) = raw_id.parse::<i32>() else {
        return CommandResult {
            command: Some(ServerCommand::EquipSkin),
            ok: false,
            message: format!("invalid skin_id: {raw_id}"),
        };
    };
    let Some(idx) = room.players.iter().position(|p| p.id == sid) else {
        return CommandResult {
            command: Some(ServerCommand::EquipSkin),
            ok: false,
            message: "Spawn in game first to equip skin".to_string(),
        };
    };
    room.players[idx].skins[0] = skin_id;
    let sock = room
        .clients
        .get(&sid)
        .map(|c| c.socket_id.clone())
        .unwrap_or_default();
    let frame = encode_add_players(&[(&sock, &room.players[idx])]);
    room.broadcast(frame);
    CommandResult {
        command: Some(ServerCommand::EquipSkin),
        ok: true,
        message: format!("Equipped skin {skin_id}"),
    }
}

fn exec_equip_skin_all(room: &mut Room, args: &[String]) -> CommandResult {
    let Some(raw_id) = args.first() else {
        return CommandResult {
            command: Some(ServerCommand::EquipSkinAll),
            ok: false,
            message: "usage: /equipskinall <skin_id>".to_string(),
        };
    };
    let Ok(skin_id) = raw_id.parse::<i32>() else {
        return CommandResult {
            command: Some(ServerCommand::EquipSkinAll),
            ok: false,
            message: format!("invalid skin_id: {raw_id}"),
        };
    };
    for p in &mut room.players {
        p.skins[0] = skin_id;
    }
    let count = room.players.len();
    if count > 0 {
        let entries: Vec<(&str, &crate::sim::PlayerSim)> = room
            .players
            .iter()
            .map(|p| {
                let sock = room
                    .clients
                    .get(&p.id)
                    .map(|c| c.socket_id.as_str())
                    .unwrap_or("");
                (sock, p)
            })
            .collect();
        let frame = encode_add_players(&entries);
        room.broadcast(frame);
    }
    CommandResult {
        command: Some(ServerCommand::EquipSkinAll),
        ok: true,
        message: format!("Equipped skin {skin_id} on {count} player(s)"),
    }
}

fn exec_clear_position_list(room: &mut Room) -> CommandResult {
    let prev = room.position_list.len();
    room.position_list.clear();
    room.position_list_index = 0;
    CommandResult {
        command: Some(ServerCommand::ClearPositionList),
        ok: true,
        message: format!("Cleared position list ({prev} entries)"),
    }
}

fn exec_increment_position_list(room: &mut Room, sid: u32, args: &[String]) -> CommandResult {
    // Optional explicit coordinates: /incrementpositionlist x y z appends a waypoint first.
    if args.len() == 3 {
        if let (Ok(x), Ok(y), Ok(z)) = (
            args[0].parse::<f64>(),
            args[1].parse::<f64>(),
            args[2].parse::<f64>(),
        ) {
            if x.is_finite() && y.is_finite() && z.is_finite() {
                room.position_list.push([x, y, z]);
            }
        }
    }

    // Lazily seed from the map's spawn points when the list is empty.
    if room.position_list.is_empty() && !room.world.spawns.is_empty() {
        room.position_list.extend_from_slice(&room.world.spawns);
        room.position_list_index = 0;
    }

    if room.position_list.is_empty() {
        return CommandResult {
            command: Some(ServerCommand::IncrementPositionList),
            ok: false,
            message: "Position list is empty".to_string(),
        };
    }

    let idx = room.position_list_index % room.position_list.len();
    let pos = room.position_list[idx];
    room.position_list_index = (idx + 1) % room.position_list.len();

    if let Some(pidx) = room.players.iter().position(|p| p.id == sid) {
        let p = &mut room.players[pidx];
        p.x = pos[0];
        p.y = pos[1];
        p.z = pos[2];
        p.ground_y = pos[1];
        p.vel_x = 0.0;
        p.vel_y = 0.0;
        p.vel_z = 0.0;
        p.record_state(now_ms());
        let snap = p.clone();
        let ping_ms = room.clients.get(&sid).map(|c| c.ping_ms).unwrap_or(0);
        room.send_to(sid, encode_sync_player_v27(&snap, ping_ms));
    }

    CommandResult {
        command: Some(ServerCommand::IncrementPositionList),
        ok: true,
        message: format!(
            "Position [{}/{}]: ({:.1}, {:.1}, {:.1})",
            idx + 1,
            room.position_list.len(),
            pos[0],
            pos[1],
            pos[2]
        ),
    }
}

fn exec_toggle_bot_follow(room: &mut Room, sid: u32, args: &[String]) -> CommandResult {
    let next = match parse_bool_arg(args.first().map(String::as_str), room.bot_flags.follow) {
        Ok(v) => v,
        Err(e) => {
            return CommandResult {
                command: Some(ServerCommand::ToggleBotFollow),
                ok: false,
                message: e,
            };
        }
    };
    room.bot_flags.follow = next;
    room.bot_flags.follow_target_sid = if next { Some(sid) } else { None };
    CommandResult {
        command: Some(ServerCommand::ToggleBotFollow),
        ok: true,
        message: if next {
            "Bots follow - Enabled".to_string()
        } else {
            "Bots follow - Disabled".to_string()
        },
    }
}

fn exec_toggle_bot_look(room: &mut Room, args: &[String]) -> CommandResult {
    let next = match parse_bool_arg(args.first().map(String::as_str), room.bot_flags.look) {
        Ok(v) => v,
        Err(e) => {
            return CommandResult {
                command: Some(ServerCommand::ToggleBotLook),
                ok: false,
                message: e,
            };
        }
    };
    room.bot_flags.look = next;
    CommandResult {
        command: Some(ServerCommand::ToggleBotLook),
        ok: true,
        message: if next {
            "Bots look - Enabled".to_string()
        } else {
            "Bots look - Disabled".to_string()
        },
    }
}

fn exec_toggle_bot_shoot(room: &mut Room, args: &[String]) -> CommandResult {
    let next = match parse_bool_arg(args.first().map(String::as_str), room.bot_flags.shoot) {
        Ok(v) => v,
        Err(e) => {
            return CommandResult {
                command: Some(ServerCommand::ToggleBotShoot),
                ok: false,
                message: e,
            };
        }
    };
    room.bot_flags.shoot = next;
    CommandResult {
        command: Some(ServerCommand::ToggleBotShoot),
        ok: true,
        message: if next {
            "Bots shoot - Enabled".to_string()
        } else {
            "Bots shoot - Disabled".to_string()
        },
    }
}

fn exec_debug_render(room: &mut Room, sid: u32, args: &[String]) -> CommandResult {
    let current = room
        .clients
        .get(&sid)
        .map(|c| c.toggles.debug_render)
        .unwrap_or(false);
    let next = match parse_bool_arg(args.first().map(String::as_str), current) {
        Ok(v) => v,
        Err(e) => {
            return CommandResult {
                command: Some(ServerCommand::DebugRender),
                ok: false,
                message: e,
            };
        }
    };
    if let Some(slot) = room.clients.get_mut(&sid) {
        slot.toggles.debug_render = next;
    }
    room.send_to(sid, encode_set_debug(next));
    CommandResult {
        command: Some(ServerCommand::DebugRender),
        ok: true,
        message: if next {
            "Debug Mode - Enabled".to_string()
        } else {
            "Debug Mode - Disabled".to_string()
        },
    }
}

fn exec_fps_track(room: &mut Room, sid: u32, args: &[String]) -> CommandResult {
    let current = room
        .clients
        .get(&sid)
        .map(|c| c.toggles.fps_track)
        .unwrap_or(false);
    let next = match parse_bool_arg(args.first().map(String::as_str), current) {
        Ok(v) => v,
        Err(e) => {
            return CommandResult {
                command: Some(ServerCommand::FpsTrack),
                ok: false,
                message: e,
            };
        }
    };
    if let Some(slot) = room.clients.get_mut(&sid) {
        slot.toggles.fps_track = next;
    }
    CommandResult {
        command: Some(ServerCommand::FpsTrack),
        ok: true,
        message: if next {
            "FPS Track - Started".to_string()
        } else {
            "FPS Track - Stopped".to_string()
        },
    }
}

fn exec_kpd_vision(room: &mut Room, sid: u32, args: &[String]) -> CommandResult {
    let current = room
        .clients
        .get(&sid)
        .map(|c| c.toggles.kpd_vision)
        .unwrap_or(false);
    let next = match parse_bool_arg(args.first().map(String::as_str), current) {
        Ok(v) => v,
        Err(e) => {
            return CommandResult {
                command: Some(ServerCommand::KpdVision),
                ok: false,
                message: e,
            };
        }
    };
    if let Some(slot) = room.clients.get_mut(&sid) {
        slot.toggles.kpd_vision = next;
    }
    CommandResult {
        command: Some(ServerCommand::KpdVision),
        ok: true,
        message: if next {
            "KPD Vision - Enabled".to_string()
        } else {
            "KPD Vision - Disabled".to_string()
        },
    }
}

fn exec_screenshot_mode(room: &mut Room, sid: u32, args: &[String]) -> CommandResult {
    let current = room
        .clients
        .get(&sid)
        .map(|c| c.toggles.screenshot_mode)
        .unwrap_or(false);
    let next = match parse_bool_arg(args.first().map(String::as_str), current) {
        Ok(v) => v,
        Err(e) => {
            return CommandResult {
                command: Some(ServerCommand::ScreenshotMode),
                ok: false,
                message: e,
            };
        }
    };
    if let Some(slot) = room.clients.get_mut(&sid) {
        slot.toggles.screenshot_mode = next;
    }
    CommandResult {
        command: Some(ServerCommand::ScreenshotMode),
        ok: true,
        message: if next {
            "Screenshot Mode - Enabled".to_string()
        } else {
            "Screenshot Mode - Disabled".to_string()
        },
    }
}

fn exec_ks(room: &mut Room, sid: u32, expr: &str) -> CommandResult {
    let trimmed = expr.trim().trim_end_matches(';').trim();
    if trimmed.is_empty() {
        return CommandResult {
            command: Some(ServerCommand::KrunkScript),
            ok: false,
            message: "usage: /ks <expr>".to_string(),
        };
    }

    match eval_ks_statement(room, sid, trimmed) {
        Ok(out) => {
            room.send_to(sid, encode_script_log(&out));
            CommandResult {
                command: Some(ServerCommand::KrunkScript),
                ok: true,
                message: format!("[KRUNKSCRIPT] {out}"),
            }
        }
        Err(err) => {
            let msg = format!("[KRUNKSCRIPT] error: {err}");
            room.send_to(sid, encode_script_log(&msg));
            CommandResult {
                command: Some(ServerCommand::KrunkScript),
                ok: false,
                message: msg,
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum KsValue {
    Num(f64),
    Bool(bool),
    Str(String),
}

impl KsValue {
    fn as_num(&self) -> Result<f64, String> {
        match self {
            Self::Num(n) => Ok(*n),
            Self::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),
            Self::Str(s) => s
                .parse::<f64>()
                .map_err(|_| format!("expected number, got string \"{s}\"")),
        }
    }

    fn format_display(&self) -> String {
        match self {
            Self::Num(n) => {
                if n.is_finite() && (n.fract().abs() < 1e-9) {
                    format!("{}", *n as i64)
                } else {
                    format!("{n:.4}")
                        .trim_end_matches('0')
                        .trim_end_matches('.')
                        .to_string()
                }
            }
            Self::Bool(b) => b.to_string(),
            Self::Str(s) => s.clone(),
        }
    }
}

fn eval_ks_statement(room: &mut Room, sid: u32, stmt: &str) -> Result<String, String> {
    // Support `GAME.log(expr)` / `print(expr)` wrapper
    let unwrapped = if let Some(inner) = stmt
        .strip_prefix("GAME.log(")
        .and_then(|s| s.strip_suffix(')'))
    {
        inner.trim()
    } else if let Some(inner) = stmt
        .strip_prefix("print(")
        .and_then(|s| s.strip_suffix(')'))
    {
        inner.trim()
    } else {
        stmt
    };

    // Support variable assignment: `let x = expr` or `num x = expr` or `x = expr`
    let assign_body = unwrapped
        .strip_prefix("let ")
        .or_else(|| unwrapped.strip_prefix("num "))
        .map(str::trim)
        .unwrap_or(unwrapped);

    if let Some((lhs, rhs)) = split_assignment(assign_body) {
        let name = lhs.trim();
        if !is_valid_ks_ident(name) {
            return Err(format!("invalid variable name: {name}"));
        }
        let val = eval_ks_expr(room, sid, rhs.trim())?;
        let num = val.as_num()?;
        room.ks_vars.insert(name.to_string(), num);
        return Ok(format!("{name} = {}", val.format_display()));
    }

    let val = eval_ks_expr(room, sid, unwrapped)?;
    Ok(val.format_display())
}

fn split_assignment(s: &str) -> Option<(&str, &str)> {
    let bytes = s.as_bytes();
    let mut in_str = false;
    let mut depth = 0usize;
    for i in 0..bytes.len() {
        match bytes[i] {
            b'"' => in_str = !in_str,
            b'(' if !in_str => depth += 1,
            b')' if !in_str => depth = depth.saturating_sub(1),
            b'=' if !in_str && depth == 0 => {
                let prev = if i > 0 { bytes[i - 1] } else { 0 };
                let next = bytes.get(i + 1).copied().unwrap_or(0);
                if prev != b'=' && prev != b'!' && prev != b'<' && prev != b'>' && next != b'=' {
                    return Some((&s[..i], &s[i + 1..]));
                }
            }
            _ => {}
        }
    }
    None
}

fn is_valid_ks_ident(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first.is_ascii_alphabetic() || first == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

#[derive(Debug, Clone, PartialEq)]
enum KsToken {
    Num(f64),
    Str(String),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    LParen,
    RParen,
    Comma,
    EqEq,
    NotEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
}

fn tokenize_ks(input: &str) -> Result<Vec<KsToken>, String> {
    let bytes = input.as_bytes();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        match b {
            b'+' => {
                tokens.push(KsToken::Plus);
                i += 1;
            }
            b'-' => {
                tokens.push(KsToken::Minus);
                i += 1;
            }
            b'*' => {
                tokens.push(KsToken::Star);
                i += 1;
            }
            b'/' => {
                tokens.push(KsToken::Slash);
                i += 1;
            }
            b'%' => {
                tokens.push(KsToken::Percent);
                i += 1;
            }
            b'(' => {
                tokens.push(KsToken::LParen);
                i += 1;
            }
            b')' => {
                tokens.push(KsToken::RParen);
                i += 1;
            }
            b',' => {
                tokens.push(KsToken::Comma);
                i += 1;
            }
            b'=' if bytes.get(i + 1) == Some(&b'=') => {
                tokens.push(KsToken::EqEq);
                i += 2;
            }
            b'!' if bytes.get(i + 1) == Some(&b'=') => {
                tokens.push(KsToken::NotEq);
                i += 2;
            }
            b'<' if bytes.get(i + 1) == Some(&b'=') => {
                tokens.push(KsToken::LtEq);
                i += 2;
            }
            b'<' => {
                tokens.push(KsToken::Lt);
                i += 1;
            }
            b'>' if bytes.get(i + 1) == Some(&b'=') => {
                tokens.push(KsToken::GtEq);
                i += 2;
            }
            b'>' => {
                tokens.push(KsToken::Gt);
                i += 1;
            }
            b'"' | b'\'' => {
                let quote = b;
                i += 1;
                let start = i;
                while i < bytes.len() && bytes[i] != quote {
                    i += 1;
                }
                if i >= bytes.len() {
                    return Err("unterminated string literal".to_string());
                }
                tokens.push(KsToken::Str(input[start..i].to_string()));
                i += 1;
            }
            b'0'..=b'9' => {
                let start = i;
                while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                    i += 1;
                }
                let n = input[start..i]
                    .parse::<f64>()
                    .map_err(|_| format!("invalid number: {}", &input[start..i]))?;
                tokens.push(KsToken::Num(n));
            }
            b'a'..=b'z' | b'A'..=b'Z' | b'_' => {
                let start = i;
                while i < bytes.len()
                    && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'.')
                {
                    i += 1;
                }
                tokens.push(KsToken::Ident(input[start..i].to_string()));
            }
            other => {
                return Err(format!("unexpected character '{}'", other as char));
            }
        }
    }
    Ok(tokens)
}

struct KsParser<'a> {
    room: &'a Room,
    sid: u32,
    tokens: Vec<KsToken>,
    pos: usize,
}

impl<'a> KsParser<'a> {
    fn peek(&self) -> Option<&KsToken> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Option<KsToken> {
        let tok = self.tokens.get(self.pos).cloned();
        if tok.is_some() {
            self.pos += 1;
        }
        tok
    }

    fn parse_comparison(&mut self) -> Result<KsValue, String> {
        let mut left = self.parse_additive()?;
        while let Some(op) = self.peek().cloned() {
            match op {
                KsToken::EqEq
                | KsToken::NotEq
                | KsToken::Lt
                | KsToken::LtEq
                | KsToken::Gt
                | KsToken::GtEq => {
                    self.next();
                    let right = self.parse_additive()?;
                    let b = match (&left, &right) {
                        (KsValue::Str(a), KsValue::Str(b)) => match op {
                            KsToken::EqEq => a == b,
                            KsToken::NotEq => a != b,
                            _ => return Err("cannot order strings".to_string()),
                        },
                        _ => {
                            let a = left.as_num()?;
                            let b = right.as_num()?;
                            match op {
                                KsToken::EqEq => (a - b).abs() < 1e-9,
                                KsToken::NotEq => (a - b).abs() >= 1e-9,
                                KsToken::Lt => a < b,
                                KsToken::LtEq => a <= b,
                                KsToken::Gt => a > b,
                                KsToken::GtEq => a >= b,
                                _ => unreachable!(),
                            }
                        }
                    };
                    left = KsValue::Bool(b);
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_additive(&mut self) -> Result<KsValue, String> {
        let mut left = self.parse_multiplicative()?;
        while let Some(op) = self.peek().cloned() {
            match op {
                KsToken::Plus => {
                    self.next();
                    let right = self.parse_multiplicative()?;
                    left = match (&left, &right) {
                        (KsValue::Str(a), b) => KsValue::Str(format!("{a}{}", b.format_display())),
                        (a, KsValue::Str(b)) => KsValue::Str(format!("{}{b}", a.format_display())),
                        _ => KsValue::Num(left.as_num()? + right.as_num()?),
                    };
                }
                KsToken::Minus => {
                    self.next();
                    let right = self.parse_multiplicative()?;
                    left = KsValue::Num(left.as_num()? - right.as_num()?);
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> Result<KsValue, String> {
        let mut left = self.parse_unary()?;
        while let Some(op) = self.peek().cloned() {
            match op {
                KsToken::Star => {
                    self.next();
                    let right = self.parse_unary()?;
                    left = KsValue::Num(left.as_num()? * right.as_num()?);
                }
                KsToken::Slash => {
                    self.next();
                    let right = self.parse_unary()?;
                    let denom = right.as_num()?;
                    if denom == 0.0 {
                        return Err("division by zero".to_string());
                    }
                    left = KsValue::Num(left.as_num()? / denom);
                }
                KsToken::Percent => {
                    self.next();
                    let right = self.parse_unary()?;
                    let denom = right.as_num()?;
                    if denom == 0.0 {
                        return Err("modulo by zero".to_string());
                    }
                    left = KsValue::Num(left.as_num()? % denom);
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<KsValue, String> {
        match self.peek() {
            Some(KsToken::Minus) => {
                self.next();
                let v = self.parse_unary()?;
                Ok(KsValue::Num(-v.as_num()?))
            }
            Some(KsToken::Plus) => {
                self.next();
                let v = self.parse_unary()?;
                Ok(KsValue::Num(v.as_num()?))
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Result<KsValue, String> {
        match self.next() {
            Some(KsToken::Num(n)) => Ok(KsValue::Num(n)),
            Some(KsToken::Str(s)) => Ok(KsValue::Str(s)),
            Some(KsToken::LParen) => {
                let v = self.parse_comparison()?;
                if self.next() != Some(KsToken::RParen) {
                    return Err("expected ')'".to_string());
                }
                Ok(v)
            }
            Some(KsToken::Ident(ident)) => {
                if self.peek() == Some(&KsToken::LParen) {
                    self.next();
                    let mut args = Vec::new();
                    if self.peek() != Some(&KsToken::RParen) {
                        loop {
                            args.push(self.parse_comparison()?);
                            if self.peek() == Some(&KsToken::Comma) {
                                self.next();
                            } else {
                                break;
                            }
                        }
                    }
                    if self.next() != Some(KsToken::RParen) {
                        return Err(format!("expected ')' after call to {ident}"));
                    }
                    self.eval_call(&ident, &args)
                } else {
                    self.resolve_ident(&ident)
                }
            }
            Some(tok) => Err(format!("unexpected token: {tok:?}")),
            None => Err("unexpected end of expression".to_string()),
        }
    }

    fn eval_call(&self, name: &str, args: &[KsValue]) -> Result<KsValue, String> {
        let short = name.strip_prefix("Math.").unwrap_or(name);
        match short {
            "sin" if args.len() == 1 => Ok(KsValue::Num(args[0].as_num()?.sin())),
            "cos" if args.len() == 1 => Ok(KsValue::Num(args[0].as_num()?.cos())),
            "tan" if args.len() == 1 => Ok(KsValue::Num(args[0].as_num()?.tan())),
            "sqrt" if args.len() == 1 => Ok(KsValue::Num(args[0].as_num()?.sqrt())),
            "abs" if args.len() == 1 => Ok(KsValue::Num(args[0].as_num()?.abs())),
            "floor" if args.len() == 1 => Ok(KsValue::Num(args[0].as_num()?.floor())),
            "ceil" if args.len() == 1 => Ok(KsValue::Num(args[0].as_num()?.ceil())),
            "round" if args.len() == 1 => Ok(KsValue::Num(args[0].as_num()?.round())),
            "min" if args.len() == 2 => {
                Ok(KsValue::Num(args[0].as_num()?.min(args[1].as_num()?)))
            }
            "max" if args.len() == 2 => {
                Ok(KsValue::Num(args[0].as_num()?.max(args[1].as_num()?)))
            }
            "pow" if args.len() == 2 => {
                Ok(KsValue::Num(args[0].as_num()?.powf(args[1].as_num()?)))
            }
            _ => Err(format!("unknown function or arity: {name}")),
        }
    }

    fn resolve_ident(&self, ident: &str) -> Result<KsValue, String> {
        match ident {
            "true" => return Ok(KsValue::Bool(true)),
            "false" => return Ok(KsValue::Bool(false)),
            "PI" | "Math.PI" => return Ok(KsValue::Num(std::f64::consts::PI)),
            "room.players" => return Ok(KsValue::Num(self.room.players.len() as f64)),
            "room.bots" => {
                let bots = self
                    .room
                    .players
                    .iter()
                    .filter(|p| is_simulated_player(p))
                    .count();
                return Ok(KsValue::Num(bots as f64));
            }
            "room.time" => return Ok(KsValue::Num(self.room.scoring.time_left_s)),
            "room.round" => return Ok(KsValue::Num(f64::from(self.room.round_number))),
            "room.map" => return Ok(KsValue::Str(self.room.world.map_name.clone())),
            _ => {}
        }

        if let Some(prop) = ident.strip_prefix("player.") {
            let Some(p) = self.room.players.iter().find(|p| p.id == self.sid) else {
                return Err("caller is not spawned".to_string());
            };
            return match prop {
                "x" => Ok(KsValue::Num(p.x)),
                "y" => Ok(KsValue::Num(p.y)),
                "z" => Ok(KsValue::Num(p.z)),
                "health" => Ok(KsValue::Num(f64::from(p.health))),
                "maxHealth" => Ok(KsValue::Num(f64::from(p.max_health))),
                "score" => Ok(KsValue::Num(f64::from(p.score))),
                "kills" => Ok(KsValue::Num(f64::from(p.kills))),
                "deaths" => Ok(KsValue::Num(f64::from(p.deaths))),
                "team" => Ok(KsValue::Num(f64::from(p.team))),
                "godMode" => Ok(KsValue::Bool(p.god_mode)),
                "noclip" => Ok(KsValue::Bool(p.noclip)),
                "name" => Ok(KsValue::Str(p.name.clone())),
                _ => Err(format!("unknown player property: {prop}")),
            };
        }

        if let Some(&val) = self.room.ks_vars.get(ident) {
            return Ok(KsValue::Num(val));
        }
        Err(format!("unknown identifier: {ident}"))
    }
}

fn eval_ks_expr(room: &Room, sid: u32, expr: &str) -> Result<KsValue, String> {
    let tokens = tokenize_ks(expr)?;
    let mut parser = KsParser {
        room,
        sid,
        tokens,
        pos: 0,
    };
    let val = parser.parse_comparison()?;
    if parser.pos < parser.tokens.len() {
        return Err(format!("unexpected trailing token: {:?}", parser.tokens[parser.pos]));
    }
    Ok(val)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::{decode_s2c_frame, ClientPacket, S2cPacketId};
    use crate::sim::{
        proc_inputs_step, PlayerInputStep, SpatialWorld, SpawnMeta, WorldCollider,
        DEFAULT_DEATH_Y, SPATIAL_CELL_SIZE,
    };
    use std::collections::HashMap;

    fn test_room_with_player() -> (Room, u32) {
        let mut world = SpatialWorld {
            map_index: 0,
            map_name: "CmdTest".to_string(),
            colliders: vec![
                // Floor
                WorldCollider {
                    x: 0.0,
                    y: -1.0,
                    z: 0.0,
                    half_x: 500.0,
                    half_y: 1.0,
                    half_z: 500.0,
                    ..Default::default()
                },
                // Wall directly in front of spawn[0] at z = -10
                WorldCollider {
                    x: 0.0,
                    y: 10.0,
                    z: -10.0,
                    half_x: 20.0,
                    half_y: 12.0,
                    half_z: 2.0,
                    ..Default::default()
                },
            ],
            ramps: Vec::new(),
            grid: HashMap::new(),
            spawns: vec![[0.0, 0.0, 0.0], [50.0, 0.0, 50.0], [-50.0, 0.0, 50.0]],
            spawn_meta: vec![
                SpawnMeta { team: 0, comp: false, team_only: false, yaw: 0.0 },
                SpawnMeta { team: 0, comp: false, team_only: false, yaw: 0.0 },
                SpawnMeta { team: 0, comp: false, team_only: false, yaw: 0.0 },
            ],
            objectives: Vec::new(),
            death_y: DEFAULT_DEATH_Y,
        };
        world.insert_collider_into_grid(0, SPATIAL_CELL_SIZE);
        world.insert_collider_into_grid(1, SPATIAL_CELL_SIZE);

        let mut room = Room::with_world_for_test("VA:cmdtest", "VA", 20, world);
        let sid = room.add_client(Some("tester"));
        room.handle_packet(sid, ClientPacket::Load);
        room.handle_packet(
            sid,
            ClientPacket::EnterGame {
                class_index: 0,
                team: Some(0),
                spectate: false,
                name: Some("vida".to_string()),
            },
        );
        let _ = room.drain_outbound(sid);
        (room, sid)
    }

    fn send_chat(room: &mut Room, sid: u32, msg: &str) -> Vec<(S2cPacketId, Vec<MpValue>)> {
        room.handle_packet(
            sid,
            ClientPacket::Chat {
                message: msg.to_string(),
            },
        );
        room.drain_outbound(sid)
            .into_iter()
            .filter_map(|f| decode_s2c_frame(&f).ok().map(|(id, args, _)| (id, args)))
            .collect()
    }

    #[test]
    fn parse_slash_command_handles_all_cases() {
        assert!(parse_slash_command("hello world").is_none());
        assert!(parse_slash_command("  regular chat").is_none());

        let p = parse_slash_command("/GOD on").unwrap();
        assert_eq!(p.command, Some(ServerCommand::God));
        assert_eq!(p.args, vec!["on"]);

        let p2 = parse_slash_command("  /bot_add 2  ").unwrap();
        assert_eq!(p2.command, Some(ServerCommand::AddBot));
        assert_eq!(p2.args, vec!["2"]);

        let p3 = parse_slash_command("/ks player.health + 25").unwrap();
        assert_eq!(p3.command, Some(ServerCommand::KrunkScript));
        assert_eq!(p3.rest, "player.health + 25");

        let p4 = parse_slash_command("/notarealcommand foo").unwrap();
        assert_eq!(p4.command, None);
        assert_eq!(p4.raw_name, "notarealcommand");
    }

    #[test]
    fn non_slash_chat_is_broadcast_and_not_swallowed() {
        let (mut room, sid1) = test_room_with_player();
        let sid2 = room.add_client(Some("other"));
        room.handle_packet(sid2, ClientPacket::Load);
        let _ = room.drain_outbound(sid2);

        let frames1 = send_chat(&mut room, sid1, "gg nice shot");
        let frames2: Vec<(S2cPacketId, Vec<MpValue>)> = room
            .drain_outbound(sid2)
            .into_iter()
            .filter_map(|f| decode_s2c_frame(&f).ok().map(|(id, args, _)| (id, args)))
            .collect();

        assert!(frames1.iter().any(|(id, args)| {
            *id == S2cPacketId::AddChat
                && args.get(1).and_then(|v| v.as_str()) == Some("vida")
                && args.get(2).and_then(|v| v.as_str()) == Some("gg nice shot")
        }));
        assert!(frames2.iter().any(|(id, args)| {
            *id == S2cPacketId::AddChat
                && args.get(1).and_then(|v| v.as_str()) == Some("vida")
                && args.get(2).and_then(|v| v.as_str()) == Some("gg nice shot")
        }));
    }

    #[test]
    fn god_toggles_invulnerability_and_blocks_damage_and_void_death() {
        let (mut room, sid) = test_room_with_player();
        room.players[0].health = 40;

        let frames = send_chat(&mut room, sid, "/god");
        assert!(room.players[0].god_mode);
        assert_eq!(room.players[0].health, room.players[0].max_health);
        assert!(frames.iter().any(|(id, _)| *id == S2cPacketId::ChangeHealth));

        // Direct damage is blocked while god_mode is on.
        let kill = room
            .scoring
            .apply_damage(&mut room.players, 999, sid, 0, None, 0.1, 200, true);
        assert!(kill.is_none());
        assert!(room.players[0].alive);
        assert_eq!(room.players[0].health, room.players[0].max_health);

        // Falling below death_y does not kill while god_mode is on.
        room.players[0].y = room.world.death_y - 50.0;
        room.tick(0.05);
        assert!(room.players[0].alive);

        // Disabling god_mode allows damage again.
        let _ = send_chat(&mut room, sid, "/god off");
        assert!(!room.players[0].god_mode);
        let kill2 = room
            .scoring
            .apply_damage(&mut room.players, 999, sid, 0, None, 0.1, 200, true);
        assert!(kill2.is_some());
        assert!(!room.players[0].alive);
    }

    #[test]
    fn noclip_emits_noc_packet_and_bypasses_walls_and_gravity() {
        let (mut room, sid) = test_room_with_player();
        let frames = send_chat(&mut room, sid, "/noclip");
        assert!(room.players[0].noclip);
        assert!(frames.iter().any(|(id, args)| {
            *id == S2cPacketId::Unknown("noc".to_string())
                && args.first().and_then(|v| v.as_bool()) == Some(true)
        }));

        // Place player at origin facing -Z (yaw = 0) straight into the wall at z = -10, pitch up.
        room.players[0].x = 0.0;
        room.players[0].y = 5.0;
        room.players[0].z = 0.0;
        let step = PlayerInputStep {
            seq: 1,
            forward: 1.0,
            right: 0.0,
            yaw: 0.0,
            pitch: 0.5,
            scope: false,
            jump: true,
            crouch: false,
            reload: false,
            scroll: 0,
            weapon_slot: None,
            slowdown: 0.0,
            reset: 0,
            interact: false,
        };
        for s in 1..=40 {
            let mut st = step;
            st.seq = s;
            proc_inputs_step(
                &mut room.players[0],
                &st,
                &room.world,
                &room.weapon_table,
                0.03,
            );
        }
        assert!(
            room.players[0].z < -15.0,
            "noclip must pass through wall at z=-10, got z={}",
            room.players[0].z
        );
        assert!(
            room.players[0].y > 10.0,
            "noclip must ascend with pitch/jump, got y={}",
            room.players[0].y
        );

        let frames_off = send_chat(&mut room, sid, "/noclip off");
        assert!(!room.players[0].noclip);
        assert!(frames_off.iter().any(|(id, args)| {
            *id == S2cPacketId::Unknown("noc".to_string())
                && args.first().and_then(|v| v.as_bool()) == Some(false)
        }));
    }

    #[test]
    fn addbot_bot_add_and_removebots_manage_real_bots() {
        let (mut room, sid) = test_room_with_player();
        assert_eq!(room.players.len(), 1);

        let f1 = send_chat(&mut room, sid, "/addbot");
        assert_eq!(room.players.len(), 2);
        assert!(f1.iter().any(|(id, _)| *id == S2cPacketId::AddPlayers));

        let _ = send_chat(&mut room, sid, "/bot_add 2");
        assert_eq!(room.players.len(), 3);
        assert_eq!(room.players[2].team, 2);

        let f_rem = send_chat(&mut room, sid, "/removebots");
        assert_eq!(room.players.len(), 1, "only human player remains");
        assert_eq!(room.players[0].id, sid);
        let remove_count = f_rem
            .iter()
            .filter(|(id, _)| *id == S2cPacketId::RemovePlayer)
            .count();
        assert_eq!(remove_count, 2);
    }

    #[test]
    fn die_and_dietoenemy_kill_player_with_expected_attribution() {
        let (mut room, sid) = test_room_with_player();
        let f_die = send_chat(&mut room, sid, "/die");
        assert!(!room.players[0].alive);
        assert_eq!(room.players[0].deaths, 1);
        assert!(f_die.iter().any(|(id, _)| *id == S2cPacketId::KillPlayer));

        // Respawn caller and add a bot enemy.
        room.players[0].alive = true;
        room.players[0].health = 100;
        let _ = send_chat(&mut room, sid, "/addbot");
        let bot_id = room.players[1].id;

        let f_enemy = send_chat(&mut room, sid, "/dietoenemy");
        assert!(!room.players[0].alive);
        assert_eq!(room.players[0].deaths, 2);
        assert_eq!(room.players[1].kills, 1);
        assert!(room.players[1].score > 0);
        assert!(f_enemy.iter().any(|(id, args)| {
            *id == S2cPacketId::KillPlayer
                && args.get(2).and_then(|v| v.as_u64()) == Some(u64::from(bot_id))
        }));
    }

    #[test]
    fn freezetime_endround_and_skipendtime_control_match_lifecycle() {
        let (mut room, sid) = test_room_with_player();
        let initial_time = room.scoring.time_left_s;

        // Freeze time and tick: countdown must not decrease.
        let _ = send_chat(&mut room, sid, "/freezetime");
        assert!(room.scoring.time_frozen);
        room.tick(1.0);
        assert!((room.scoring.time_left_s - initial_time).abs() < 1e-9);

        // Unfreeze time and tick: countdown resumes.
        let _ = send_chat(&mut room, sid, "/freezetime off");
        assert!(!room.scoring.time_frozen);
        room.tick(1.0);
        assert!(room.scoring.time_left_s < initial_time);

        // End round immediately transitions to MatchPhase::Ended and emits EndGame.
        let f_end = send_chat(&mut room, sid, "/endround");
        assert_eq!(room.scoring.phase, MatchPhase::Ended);
        assert!(f_end.iter().any(|(id, _)| *id == S2cPacketId::EndGame));

        // Skip end time immediately transitions back to MatchPhase::Active and emits InitGame.
        let f_skip = send_chat(&mut room, sid, "/skipendtime");
        assert_eq!(room.scoring.phase, MatchPhase::Active);
        assert!(f_skip.iter().any(|(id, _)| *id == S2cPacketId::InitGame));
    }

    #[test]
    fn equipskin_and_equipskinall_update_skins_and_broadcast_add_players() {
        let (mut room, sid) = test_room_with_player();
        let _ = send_chat(&mut room, sid, "/addbot");

        let f1 = send_chat(&mut room, sid, "/equipskin 42");
        assert_eq!(room.players[0].skins[0], 42);
        assert_eq!(room.players[1].skins[0], -1);
        assert!(f1.iter().any(|(id, args)| {
            *id == S2cPacketId::AddPlayers
                && args
                    .first()
                    .and_then(|v| v.as_array())
                    .and_then(|flat| flat.get(12))
                    .and_then(|s| s.as_array())
                    .and_then(|arr| arr.first())
                    .and_then(|v| v.as_i64())
                    == Some(42)
        }));

        let _ = send_chat(&mut room, sid, "/equipskinall 99");
        assert_eq!(room.players[0].skins[0], 99);
        assert_eq!(room.players[1].skins[0], 99);
    }

    #[test]
    fn position_list_increment_and_clear_teleport_and_reset() {
        let (mut room, sid) = test_room_with_player();
        let f1 = send_chat(&mut room, sid, "/incrementpositionlist");
        assert!(f1.iter().any(|(id, _)| *id == S2cPacketId::SyncPlayer));
        assert_eq!(room.position_list.len(), 3);
        assert_eq!(room.position_list_index, 1);

        let _ = send_chat(&mut room, sid, "/incrementpositionlist");
        assert!((room.players[0].x - 50.0).abs() < 1e-6);
        assert!((room.players[0].z - 50.0).abs() < 1e-6);

        let _ = send_chat(&mut room, sid, "/clearpositionlist");
        assert!(room.position_list.is_empty());
        assert_eq!(room.position_list_index, 0);
    }

    #[test]
    fn togglebot_flags_affect_real_bot_simulation() {
        let (mut room, sid) = test_room_with_player();
        let _ = send_chat(&mut room, sid, "/addbot");

        // Disable follow, look, shoot.
        let _ = send_chat(&mut room, sid, "/togglebotfollow off");
        let _ = send_chat(&mut room, sid, "/togglebotlook off");
        let _ = send_chat(&mut room, sid, "/togglebotshoot off");
        assert!(!room.bot_flags.follow);
        assert!(!room.bot_flags.look);
        assert!(!room.bot_flags.shoot);

        let pos_before = (room.players[1].x, room.players[1].z, room.players[1].yaw);
        for _ in 0..10 {
            room.tick(0.05);
        }
        assert!((room.players[1].x - pos_before.0).abs() < 1e-6);
        assert!((room.players[1].z - pos_before.1).abs() < 1e-6);
        assert!((room.players[1].yaw - pos_before.2).abs() < 1e-6);

        // Re-enable all three via toggle.
        let _ = send_chat(&mut room, sid, "/togglebotfollow");
        let _ = send_chat(&mut room, sid, "/togglebotlook");
        let _ = send_chat(&mut room, sid, "/togglebotshoot");
        assert!(room.bot_flags.follow);
        assert!(room.bot_flags.look);
        assert!(room.bot_flags.shoot);
        assert_eq!(room.bot_flags.follow_target_sid, Some(sid));
    }

    #[test]
    fn client_toggles_authorize_and_update_slot_state() {
        let (mut room, sid) = test_room_with_player();

        let f_dbg = send_chat(&mut room, sid, "/debugrender");
        assert!(room.clients[&sid].toggles.debug_render);
        assert!(f_dbg.iter().any(|(id, args)| {
            *id == S2cPacketId::Unknown("debug".to_string())
                && args.first().and_then(|v| v.as_bool()) == Some(true)
        }));

        let _ = send_chat(&mut room, sid, "/fpstrack start");
        assert!(room.clients[&sid].toggles.fps_track);
        let _ = send_chat(&mut room, sid, "/fpstrack stop");
        assert!(!room.clients[&sid].toggles.fps_track);

        let _ = send_chat(&mut room, sid, "/kpdvision");
        assert!(room.clients[&sid].toggles.kpd_vision);

        let _ = send_chat(&mut room, sid, "/screenshotmode");
        assert!(room.clients[&sid].toggles.screenshot_mode);
    }

    #[test]
    fn ks_evaluates_expressions_variables_and_live_room_state() {
        let (mut room, sid) = test_room_with_player();
        room.players[0].score = 250;

        let f1 = send_chat(&mut room, sid, "/ks let bonus = player.score * 2 + 50");
        assert_eq!(room.ks_vars.get("bonus").copied(), Some(550.0));
        assert!(f1.iter().any(|(id, args)| {
            *id == S2cPacketId::ScriptLog
                && args.first().and_then(|v| v.as_str()) == Some("bonus = 550")
        }));

        let f2 = send_chat(&mut room, sid, "/ks GAME.log(sqrt(16) + bonus)");
        assert!(f2.iter().any(|(id, args)| {
            *id == S2cPacketId::ScriptLog
                && args.first().and_then(|v| v.as_str()) == Some("554")
        }));
    }
}
