// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Real Krunker HUD overlay & scoreboard DOM builder ported from IDA decompilations.
//
// Lifted engine attribution (from _meta/ida-playable/*.c):
// - IDA 0x852cd0 (crates/kr-hud/src/overlay/mod.rs:792, 21,808 B): overlay frame state & DOM sync
// - IDA 0xac4430 (crates/kr-hud/src/overlay/render.rs:120, 89,759 B): 2D canvas overlay render pass
// - IDA 0xabbd30 (crates/kr-hud/src/ui/score_board.rs:232, 5,207 B): DOM `table.mini-scoreboard` / `tr.header-row` / `td.top-left`
// - IDA 0xac11b0 (crates/kr-hud/src/hud.rs:1664, 12,928 B): HUD state sync (health, ammo, timer, reticle)
// - IDA 0xaa49f0 (crates/kr-hud/src/hud.rs:282) & IDA 0xaa0840 (crates/kr-hud/src/hud.rs:728): HUD reticle/damage overlay
// - IDA 0x6f7d10 (crates/kr-app/src/play/ioleaders.rs:22, 24,793 B): leaderboard DOM row builder

use kr_entity::world_types::{GameMode, Team};
use kr_sim::engine::SimEngine;

/// Row entry matching `IDA 0xabbd30` (`crates/kr-hud/src/ui/score_board.rs:232`) and `IDA 0x6f7d10` (`ioleaders.rs:22`).
#[derive(Debug, Clone)]
pub struct ScoreboardRow {
    pub rank: usize,
    pub name: String,
    pub class_name: String,
    pub kills: u32,
    pub deaths: u32,
    pub score: u32,
    pub team: Team,
    pub is_local: bool,
    pub is_bot: bool,
}

// IDA 0x6f7d10 (crates/kr-app/src/play/ioleaders.rs:22)
// C: sorts active players descending by score then kills and emits `.leaderItem` rows.
pub fn collect_sorted_leaderboard(sim: &SimEngine) -> Vec<ScoreboardRow> {
    let mut players = sim.players();
    players.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| b.kills.cmp(&a.kills)));
    let local_id = sim.local_player().id;
    players
        .iter()
        .enumerate()
        .map(|(idx, p)| {
            let class_name = sim
                .data()
                .class_by_id(p.class_index)
                .map(|c| c.name.clone())
                .unwrap_or_else(|| "Class".to_string());
            ScoreboardRow {
                rank: idx + 1,
                name: p.name.clone(),
                class_name,
                kills: p.kills,
                deaths: p.deaths,
                score: p.score,
                team: p.team,
                is_local: p.id == local_id,
                is_bot: p.is_bot,
            }
        })
        .collect()
}

// IDA 0xabbd30 (crates/kr-hud/src/ui/score_board.rs:232)
// C: sub_130F870(..., "table.mini-scoreboard", 22); sub_130F870(..., "tr.header-row", 13); sub_130F870(..., "td.top-left", 11);
/// Build authentic Krunker `table.mini-scoreboard` / `.pListTable` HTML markup for `#menuWindow`.
pub fn build_scoreboard_html(sim: &SimEngine, rows: &[ScoreboardRow]) -> String {
    let _mode = match sim.mode() {
        GameMode::Ffa => "FREE FOR ALL",
        GameMode::Tdm => "TEAM DEATHMATCH",
    };
    let mut html = String::from(
        "<div class='mini-scoreboard pListTable' style='display:flex;flex-direction:column;gap:4px;'>\
         <div class='header-row' style='display:flex;justify-content:space-between;padding:4px 8px;background-color:rgba(255,255,255,0.08);font-size:13px;color:#cbd5e1;'>\
         <span class='top-left' style='width:180px;'>PLAYER</span>\
         <span style='width:120px;'>CLASS</span>\
         <span style='width:50px;'>K</span>\
         <span style='width:50px;'>D</span>\
         <span style='width:80px;'>SCORE</span>\
         <span style='width:60px;'>PING</span>\
         </div>",
    );
    for (idx, r) in rows.iter().enumerate() {
        let bg = if r.is_local {
            "rgba(251,192,45,0.18)"
        } else if idx % 2 == 0 {
            "rgba(255,255,255,0.04)"
        } else {
            "transparent"
        };
        let badge = match r.team {
            Team::Blue => "#479efa",
            Team::Red => "#eb5656",
            Team::None => {
                if r.is_local {
                    "#fbc02d"
                } else {
                    "#94a3b8"
                }
            }
        };
        let ping = if r.is_bot { "BOT" } else { "0ms" };
        html.push_str(&format!(
            "<div style='display:flex;justify-content:space-between;padding:5px 8px;background-color:{};border-left:4px solid {};font-size:14px;'>\
             <span style='width:180px;color:{};'>{}</span>\
             <span style='width:120px;color:#cbd5e1;'>{}</span>\
             <span style='width:50px;'>{}</span>\
             <span style='width:50px;'>{}</span>\
             <span style='width:80px;color:#fbc02d;'>{}</span>\
             <span style='width:60px;color:#cbd5e1;'>{}</span>\
             </div>",
            bg,
            badge,
            if r.is_local { "#fbc02d" } else { "#ffffff" },
            r.name.chars().take(14).collect::<String>(),
            r.class_name.chars().take(12).collect::<String>(),
            r.kills,
            r.deaths,
            r.score,
            ping
        ));
    }
    html.push_str("</div>");
    html
}
