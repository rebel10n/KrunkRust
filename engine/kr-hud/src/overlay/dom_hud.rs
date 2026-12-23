// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Real DOM-driven Krunker in-game HUD built by parsing `ui/body.html`, decoding
// `css/ua.kst` + `css/frvr.kst` + `ui/io.kst` + `main.css`, mutating the real
// Krunker DOM nodes (`#uiBase`, `#inGameUI`, `#topLeftHolder`, `#timerVal`,
// `#bottomLeftHolder`, `#bottomLeftHealthBar`, `#bottomRight`, `#ammoHolder`,
// `#topRight`, `#leaderboardHolder`, `#killFeed`, `#bloodDisplay`, `#aimRecticle`,
// `#hitmarker`, `#windowHolder`), and painting through `kr-ui`'s layout + paint pass.
//
// Lifted engine attribution (from _meta/ida-playable/*.c):
// - IDA 0xac11b0 (crates/kr-hud/src/hud.rs:1664, 12,928 B): in-game HUD state & DOM update
// - IDA 0x852cd0 (crates/kr-hud/src/overlay/mod.rs:792, 21,796 B): HUD overlay pass
// - IDA 0xabbd30 (crates/kr-hud/src/ui/score_board.rs:232, 5,207 B): DOM table.mini-scoreboard builder
// - IDA 0x6f7d10 (crates/kr-app/src/play/ioleaders.rs:22, 24,793 B): leaderboard DOM updater

use super::real_overlay::{build_scoreboard_html, collect_sorted_leaderboard};
use glam::Vec3;
use kr_entity::world_types::GameMode;
use kr_sim::engine::SimEngine;
use kr_ui::css_layout::{DomPaintCmd, FontFamily};
use kr_ui::kr_document::KrUiDocument;
use std::sync::OnceLock;

pub use kr_render::ui_types::{UiDrawList, UiFont, UiImage, UiQuad, UiText, UiTextureId};

fn base_document() -> &'static KrUiDocument {
    static DOC: OnceLock<KrUiDocument> = OnceLock::new();
    DOC.get_or_init(|| {
        KrUiDocument::load_default().expect("load real Krunker body.html and KRS1 stylesheets")
    })
}

// ADAPTER wrapping IDA 0xac11b0 (hud.rs:1664), IDA 0x852cd0 (overlay/mod.rs:792), IDA 0xabbd30 (score_board.rs:232)
/// Build the real DOM-driven in-game Krunker HUD draw list for the current simulation tick.
pub fn build_hud_draw_list(
    sim: &SimEngine,
    width: f32,
    height: f32,
    fps: f32,
    show_scoreboard: bool,
) -> UiDrawList {
    build_hud_draw_list_ex(sim, width, height, fps, show_scoreboard, false)
}

/// Build the real DOM-driven in-game Krunker HUD draw list with optional forced sniper scope preview.
pub fn build_hud_draw_list_ex(
    sim: &SimEngine,
    width: f32,
    height: f32,
    fps: f32,
    show_scoreboard: bool,
    force_scope: bool,
) -> UiDrawList {
    let mut ui_doc = base_document().clone();
    let w = width.max(320.0);
    let h = height.max(200.0);

    // Hide non-HUD containers from body.html
    for id in [
        "loadingBg1",
        "loadingBg",
        "errorNotification",
        "aHider",
        "consentBlock",
        "infoHider",
        "purchaseHolder",
        "purchaseResponse",
        "menuHolder",
        "menuPopHider",
        "endUI",
        "chatUIHolder",
        "blockerDiv",
        "jumpSIMG",
        "jumpSVIDHolder",
        "spectateUI",
        "instructionHolder",
        "instructionsFadeBG",
        "instructionsUpdateBG",
        "chargeModal",
        "mobileUI",
        "voteToKick",
        "voteToForfeit",
        "chargeConfirm",
        "networkLag",
        "hiddenMsg",
        "aimDot",
        "aimRecticle",
        "hitmarker",
        "bloodDisplay",
        // Shipped main.css:1096-1102 declares `display: none` then overrides it with
        // `display: inline-block` on #bhHolder (body.html:649-659); the real client hides it
        // outside Bighead modes so its 40px head / 70px body-arm-leg boxes do not overlap #weapHolder.
        "bhHolder",
        "scoreZoneCount",
        "livesCount",
        "killCount",
        "deathCount",
        "streakCount",
        "kdCount",
        "scoreCount",
        "packetInfo",
        "ingressDisplay",
        "egressDisplay",
        "tickDisplay",
    ] {
        ui_doc.set_id_style(id, "display", "none");
    }

    // Activate #uiBase.onGame + #inGameUI (full viewport containing block for all 4 HUD corners)
    ui_doc.add_id_class("uiBase", "onGame");
    for id in ["uiBase", "gameUI", "gameUIHider", "inGameUI", "midGameUIHider"] {
        ui_doc.set_id_style(id, "display", "block");
        ui_doc.set_id_style(id, "position", "fixed");
        ui_doc.set_id_style(id, "top", "0px");
        ui_doc.set_id_style(id, "left", "0px");
        ui_doc.set_id_style(id, "width", "100%");
        ui_doc.set_id_style(id, "height", "100%");
    }
    ui_doc.set_id_style("topLeftHolder", "position", "fixed");
    ui_doc.set_id_style("topLeftHolder", "top", "15px");
    ui_doc.set_id_style("topLeftHolder", "left", "15px");
    ui_doc.set_id_style("topRight", "position", "fixed");
    ui_doc.set_id_style("topRight", "top", "15px");
    ui_doc.set_id_style("topRight", "right", "15px");
    ui_doc.set_id_style("topRight", "width", "350px");
    ui_doc.set_id_style("bottomLeftHolder", "position", "fixed");
    ui_doc.set_id_style("bottomLeftHolder", "bottom", "15px");
    ui_doc.set_id_style("bottomLeftHolder", "left", "15px");
    ui_doc.set_id_style("bottomRight", "position", "fixed");
    ui_doc.set_id_style("bottomRight", "bottom", "15px");
    ui_doc.set_id_style("bottomRight", "right", "15px");
    ui_doc.set_id_style("weapHolder", "position", "fixed");

    let local = sim.local_player();
    let weapon = sim.data().weapon_by_id(local.weapon_id);
    let class_name = sim
        .data()
        .class_by_id(local.class_index)
        .map(|c| c.name.as_str())
        .unwrap_or("Triggerman");
    let weapon_name = weapon.map(|wp| wp.name.as_str()).unwrap_or("Assault Rifle");
    let has_scope = weapon.is_some_and(|wp| wp.has_scope);
    let is_melee = weapon.is_some_and(|wp| wp.is_melee);
    // The scoreboard modal owns the screen: the scope vignette and red dot are not drawn under it.
    let scoped_in =
        local.alive && has_scope && !show_scoreboard && (local.ads_progress > 0.65 || force_scope);
    let hp_ratio = if local.max_health > 0.0 {
        (local.health / local.max_health).clamp(0.0, 1.0)
    } else {
        0.0
    };

    // 1. #bloodDisplay low-HP / hit flash vignette
    let low_hp_alpha = if hp_ratio < 0.55 {
        ((0.55 - hp_ratio) / 0.55 * 0.72).clamp(0.0, 0.72)
    } else {
        0.0
    };
    let blood_alpha = low_hp_alpha.max((local.hit_flash * 0.65).clamp(0.0, 0.65));
    if blood_alpha > 0.02 {
        ui_doc.set_id_style("bloodDisplay", "display", "block");
        ui_doc.set_id_style("bloodDisplay", "position", "fixed");
        ui_doc.set_id_style("bloodDisplay", "top", "0px");
        ui_doc.set_id_style("bloodDisplay", "left", "0px");
        ui_doc.set_id_style("bloodDisplay", "width", "100%");
        ui_doc.set_id_style("bloodDisplay", "height", "100%");
        ui_doc.set_id_style("bloodDisplay", "z-index", "1");
        ui_doc.set_id_style("bloodDisplay", "opacity", &format!("{:.3}", blood_alpha));
    }

    // 2. Top-left: #topLeftHolder -> #timerHolder.topLeftOld, #timerInner.topLeftOld, #timerIcon, #timerVal, #matchInfo, #fpsDisplay
    let secs_total = sim.time_left_s().ceil().max(0.0) as u32;
    let mins = secs_total / 60;
    let secs = secs_total % 60;
    let mode_str = match sim.mode() {
        GameMode::Ffa => "FFA",
        GameMode::Tdm => "TDM",
    };
    ui_doc.add_id_class("timerHolder", "topLeftOld");
    ui_doc.add_id_class("timerInner", "topLeftOld");
    ui_doc.add_id_class("timerIcon", "topLeftOld");
    ui_doc.add_id_class("timerVal", "topLeftOld");
    ui_doc.add_id_class("matchInfo", "topLeftOld");
    ui_doc.set_id_style("timerInner", "display", "flex");
    ui_doc.set_id_style("timerInner", "align-items", "center");
    ui_doc.set_id_style("timerInner", "gap", "8px");
    ui_doc.set_id_style("timerIcon", "width", "32px");
    ui_doc.set_id_style("timerIcon", "height", "32px");
    ui_doc.set_id_text("timerVal", format!("{}:{:02}", mins, secs));
    ui_doc.set_id_text(
        "matchInfo",
        format!("{} [{}]", sim.map().name.to_ascii_uppercase(), mode_str),
    );
    ui_doc.set_id_text("ingameFPS", format!("{:.0}", fps.clamp(0.0, 999.0)));
    ui_doc.set_id_text("pingText", "0");
    // The markup separates the number span from its " FPS" / " PING" label with a space the
    // layout collapses, so give the number an explicit gap instead.
    ui_doc.set_id_style("ingameFPS", "margin-right", "5px");
    ui_doc.set_id_style("pingText", "margin-right", "5px");

    // 3. Top-right: #topRight -> #leaderboardHolder -> #leaderContainer (.leaderItem) + #killFeed (.killfeedItem)
    // IDA 0x6f7d10 (ioleaders.rs:22)
    let ranked = collect_sorted_leaderboard(sim);
    let mut lb_html = String::new();
    for r in ranked.iter().take(6) {
        let name_cls = if r.is_local {
            "leaderNameM"
        } else {
            "leaderNameF"
        };
        let short_name: String = r.name.chars().take(12).collect();
        lb_html.push_str(&format!(
            "<div class='leaderItem' style='display:flex;justify-content:space-between;gap:12px;margin-bottom:4px;'>\
             <div style='display:flex;gap:6px;'><span class='leaderCounter'>{}.</span><span class='{}'>{}</span></div>\
             <span class='leaderScore' style='color:#fbc02d;'>{}</span>\
             </div>",
            r.rank,
            name_cls,
            short_name,
            r.score
        ));
    }
    // Exact Krunker leaderboard width from KrunkNative/ui/css/main.css:8320 (`width: 350px`)
    ui_doc.set_id_style("leaderboardHolder", "width", "350px");
    ui_doc.set_id_html("leaderContainer", &lb_html);

    let mut kf_html = String::new();
    for entry in sim.killfeed().iter().rev().take(5) {
        let killer: String = entry.killer.chars().take(10).collect();
        let victim: String = entry.victim.chars().take(10).collect();
        let col = if entry.headshot { "#fbc02d" } else { "#ffffff" };
        kf_html.push_str(&format!(
            "<div class='killfeedItem' style='display:block;margin-top:4px;'>\
             <div class='killfeedMsg' style='display:flex;align-items:center;gap:6px;color:{};'>\
             <img src='./img/skull_0.png' style='width:16px;height:16px;'/>\
             <span>{} -> {}</span>\
             </div></div>",
            col, killer, victim
        ));
    }
    ui_doc.set_id_html("killFeed", &kf_html);

    // 4. Bottom-left: #bottomLeftHolder -> #bottomLeftPlayer -> #bottomLeftClassImg, #bottomLeftHealthBar, #bottomLeftChallIcon, #bottomLeftHealth
    let cls_id = local.class_index.min(255) as u8;
    ui_doc.set_id_style("bottomLeftPlayer", "display", "flex");
    ui_doc.set_id_style("bottomLeftPlayer", "align-items", "center");
    ui_doc.set_id_style("bottomLeftPlayer", "gap", "10px");
    ui_doc.set_id_style("bottomLeftPlayer", "padding", "8px 12px");
    ui_doc.set_id_style("bottomLeftPlayer", "background-color", "rgba(20, 20, 20, 0.75)");
    ui_doc.set_id_attr("bottomLeftClassImg", "src", format!("class:{}", cls_id));
    ui_doc.set_id_style("bottomLeftClassImg", "width", "52px");
    ui_doc.set_id_style("bottomLeftClassImg", "height", "52px");
    ui_doc.set_id_text("bottomLeftTeamType", mode_str);
    ui_doc.set_id_text("bottomLeftTeamName", class_name.to_ascii_uppercase());
    ui_doc.set_id_attr("bottomLeftChallIcon", "src", "./img/hp_0.png");
    ui_doc.set_id_style("bottomLeftChallIcon", "width", "26px");
    ui_doc.set_id_style("bottomLeftChallIcon", "height", "26px");
    ui_doc.set_id_text(
        "bottomLeftHealth",
        format!("{:.0}", local.health.ceil().max(0.0)),
    );
    ui_doc.set_id_style("bottomLeftHealth", "font-size", "28px");

    let hp_color = if hp_ratio > 0.35 { "#9eeb56" } else { "#eb5656" };
    let segments = 5usize;
    let filled_units = hp_ratio * (segments as f32);
    let mut hp_bar_html = String::new();
    for i in 0..segments {
        let seg_fill = ((filled_units - i as f32).clamp(0.0, 1.0) * 100.0).round() as u32;
        hp_bar_html.push_str(&format!(
            "<div class='nHealthBarSeg' style='width:34px;height:18px;background-color:rgba(0,0,0,0.45);'>\
             <div class='nHpBSeg' style='width:{}%;height:18px;background-color:{};'></div>\
             </div>",
            seg_fill, hp_color
        ));
    }
    ui_doc.set_id_style("bottomLeftHealthBar", "display", "flex");
    ui_doc.set_id_style("bottomLeftHealthBar", "gap", "4px");
    ui_doc.set_id_style("bottomLeftHealthBar", "padding", "4px");
    ui_doc.set_id_html("bottomLeftHealthBar", &hp_bar_html);

    // 5. Bottom-right: #bottomRight -> #ammoHolder -> #ammoVal, #ammoMax, #ammoIcon + #weapHolder
    ui_doc.set_id_style("ammoHolder", "display", "flex");
    ui_doc.set_id_style("ammoHolder", "align-items", "center");
    ui_doc.set_id_style("ammoHolder", "padding", "8px 14px");
    ui_doc.set_id_style("ammoHolder", "gap", "8px");
    if is_melee || local.max_ammo == 0 {
        ui_doc.set_id_text("ammoVal", "INF");
        ui_doc.set_id_text("ammoMax", "");
    } else {
        ui_doc.set_id_text("ammoVal", local.ammo.to_string());
        ui_doc.set_id_text("ammoMax", format!("/ {}", local.max_ammo));
    }
    ui_doc.set_id_style("ammoIcon", "width", "40px");
    ui_doc.set_id_style("ammoIcon", "height", "40px");

    let mut weap_html = String::new();
    for slot in 0..3usize {
        let active = (local.weapon_slot as usize) == slot;
        let border = if active {
            "2px solid #fbc02d"
        } else {
            "1px solid rgba(255,255,255,0.2)"
        };
        let label = if active {
            if local.reloading {
                format!("[{}] RELOADING...", slot + 1)
            } else {
                format!("[{}] {}", slot + 1, weapon_name)
            }
        } else {
            format!("[{}]", slot + 1)
        };
        weap_html.push_str(&format!(
            "<div class='weapItem' style='display:inline-block;padding:4px 8px;margin-left:6px;border:{};font-size:14px;'>{}</div>",
            border, label
        ));
    }
    ui_doc.set_id_style("weapHolder", "display", "flex");
    ui_doc.set_id_style("weapHolder", "bottom", "82px");
    ui_doc.set_id_style("weapHolder", "right", "15px");
    ui_doc.set_id_html("weapHolder", &weap_html);

    // 6. Sniper scope (#aimRecticle) or dynamic crosshair
    if scoped_in {
        ui_doc.set_id_style("aimRecticle", "display", "block");
        ui_doc.set_id_style("aimRecticle", "opacity", "1");
        ui_doc.set_id_style("aimRecticle", "position", "fixed");
        ui_doc.set_id_style("aimRecticle", "top", "0px");
        ui_doc.set_id_style("aimRecticle", "left", "0px");
        ui_doc.set_id_style("aimRecticle", "width", "100%");
        ui_doc.set_id_style("aimRecticle", "height", "100%");
        ui_doc.set_id_style("aimRecticle", "z-index", "4");
        let r = (h * 0.42).min(w * 0.42);
        let side_w = ((w * 0.5) - r).max(0.0);
        let top_h = ((h * 0.5) - r).max(0.0);
        ui_doc.set_id_style("leftBox", "position", "absolute");
        ui_doc.set_id_style("leftBox", "left", "0px");
        ui_doc.set_id_style("leftBox", "top", "0px");
        ui_doc.set_id_style("leftBox", "width", &format!("{:.0}px", side_w));
        ui_doc.set_id_style("leftBox", "height", "100%");
        ui_doc.set_id_style("leftBox", "background-color", "rgba(5,5,8,0.96)");

        ui_doc.set_id_style("rightBox", "position", "absolute");
        ui_doc.set_id_style("rightBox", "right", "0px");
        ui_doc.set_id_style("rightBox", "top", "0px");
        ui_doc.set_id_style("rightBox", "width", &format!("{:.0}px", side_w));
        ui_doc.set_id_style("rightBox", "height", "100%");
        ui_doc.set_id_style("rightBox", "background-color", "rgba(5,5,8,0.96)");

        ui_doc.set_id_style("topBox", "position", "absolute");
        ui_doc.set_id_style("topBox", "left", "0px");
        ui_doc.set_id_style("topBox", "top", "0px");
        ui_doc.set_id_style("topBox", "width", "100%");
        ui_doc.set_id_style("topBox", "height", &format!("{:.0}px", top_h));
        ui_doc.set_id_style("topBox", "background-color", "rgba(5,5,8,0.96)");

        ui_doc.set_id_style("bottomBox", "position", "absolute");
        ui_doc.set_id_style("bottomBox", "left", "0px");
        ui_doc.set_id_style("bottomBox", "bottom", "0px");
        ui_doc.set_id_style("bottomBox", "width", "100%");
        ui_doc.set_id_style("bottomBox", "height", &format!("{:.0}px", top_h));
        ui_doc.set_id_style("bottomBox", "background-color", "rgba(5,5,8,0.96)");
        ui_doc.set_id_style("recticleImg", "display", "none");
        let cx = (w * 0.5).round();
        let cy = (h * 0.5).round();
        ui_doc.set_id_html(
            "interactMsg",
            &format!(
                "<div style='position:fixed;left:{:.0}px;top:{:.0}px;width:{:.0}px;height:2px;background-color:rgba(5,5,5,0.92);'></div>\
                 <div style='position:fixed;left:{:.0}px;top:{:.0}px;width:2px;height:{:.0}px;background-color:rgba(5,5,5,0.92);'></div>\
                 <div style='position:fixed;left:{:.0}px;top:{:.0}px;width:4px;height:4px;background-color:rgba(255,46,46,0.95);'></div>",
                side_w,
                cy - 1.0,
                (w - 2.0 * side_w).max(0.0),
                cx - 1.0,
                top_h,
                (h - 2.0 * top_h).max(0.0),
                cx - 2.0,
                cy - 2.0
            ),
        );
    } else if local.alive {
        let horiz_speed = Vec3::new(local.vel.x, 0.0, local.vel.z).length();
        let spread_px = (horiz_speed * 0.14 + local.recoil_pitch.abs() * 120.0).clamp(0.0, 22.0);
        let gap = ((5.0 + spread_px) * (1.0 - local.ads_progress * 0.65) + 2.0).round();
        let cx = (w * 0.5).round();
        let cy = (h * 0.5).round();
        ui_doc.set_id_html(
            "interactMsg",
            &format!(
                "<div style='position:fixed;left:{:.0}px;top:{:.0}px;width:2px;height:7px;background-color:#59ff73;'></div>\
                 <div style='position:fixed;left:{:.0}px;top:{:.0}px;width:2px;height:7px;background-color:#59ff73;'></div>\
                 <div style='position:fixed;left:{:.0}px;top:{:.0}px;width:7px;height:2px;background-color:#59ff73;'></div>\
                 <div style='position:fixed;left:{:.0}px;top:{:.0}px;width:7px;height:2px;background-color:#59ff73;'></div>\
                 <div style='position:fixed;left:{:.0}px;top:{:.0}px;width:2px;height:2px;background-color:#ffffff;'></div>",
                cx - 1.0,
                cy - gap - 7.0,
                cx - 1.0,
                cy + gap,
                cx - gap - 7.0,
                cy - 1.0,
                cx + gap,
                cy - 1.0,
                cx - 1.0,
                cy - 1.0
            ),
        );
    }

    // 7. Respawn banner via #gameMessage
    if !local.alive {
        ui_doc.set_id_style("gameMessage", "display", "block");
        ui_doc.set_id_style("gameMessage", "position", "fixed");
        ui_doc.set_id_style("gameMessage", "left", "50%");
        ui_doc.set_id_style("gameMessage", "top", "50%");
        ui_doc.set_id_style("gameMessage", "transform", "translate(-50%, -50%)");
        ui_doc.set_id_style("gameMessage", "padding", "14px 28px");
        ui_doc.set_id_style("gameMessage", "background-color", "rgba(10,12,18,0.88)");
        ui_doc.set_id_style("gameMessage", "border", "2px solid #eb5656");
        ui_doc.set_id_style("gameMessage", "color", "#eb5656");
        ui_doc.set_id_style("gameMessage", "font-size", "24px");
        ui_doc.set_id_text("gameMessage", "RESPAWNING...");
    }

    // 8. TAB Scoreboard via real #windowHolder / #windowHeader / #menuWindow (IDA 0xabbd30: table.mini-scoreboard)
    if show_scoreboard {
        ui_doc.set_id_style("menuWindowHider", "display", "block");
        ui_doc.set_id_style("windowHolder", "display", "block");
        ui_doc.set_id_style("windowHolder", "position", "fixed");
        // Explicit pixel placement (620px content + 2x16px padding + 2x2px border): the modal is
        // centred horizontally and its top edge is pinned inside the viewport, so the header can
        // never be pushed off the top edge by an estimated height.
        let modal_w = 620.0 + 32.0 + 4.0;
        ui_doc.set_id_style("windowHolder", "left", &format!("{:.0}px", ((w - modal_w) * 0.5).max(0.0)));
        ui_doc.set_id_style("windowHolder", "top", &format!("{:.0}px", (h * 0.14).max(24.0)));
        ui_doc.set_id_style("windowHolder", "width", "620px");
        // Height from content (32px padding + 4px border + header + one 42px row per player
        // plus the column header row) instead of the tall default, which ran off the bottom edge.
        let sb_rows = ranked.len().max(1) as f32 + 1.0;
        ui_doc.set_id_style(
            "windowHolder",
            "height",
            &format!("{:.0}px", (36.0 + 55.0 + sb_rows * 42.0 + 24.0).min(h - 48.0)),
        );
        ui_doc.set_id_style("windowHolder", "padding", "16px");
        ui_doc.set_id_style("windowHolder", "background-color", "rgba(12,14,20,0.92)");
        ui_doc.set_id_style("windowHolder", "border", "2px solid #fbc02d");
        ui_doc.set_id_style("windowHolder", "z-index", "50");

        let mode_label = match sim.mode() {
            GameMode::Ffa => "FREE FOR ALL",
            GameMode::Tdm => "TEAM DEATHMATCH",
        };
        ui_doc.set_id_style("windowHeader", "display", "block");
        ui_doc.set_id_style("windowHeader", "position", "static");
        ui_doc.set_id_style("windowHeader", "font-size", "20px");
        ui_doc.set_id_style("windowHeader", "color", "#fbc02d");
        ui_doc.set_id_style("windowHeader", "margin-bottom", "10px");
        ui_doc.set_id_text(
            "windowHeader",
            format!(
                "SCOREBOARD - {} ({})",
                sim.map().name.to_ascii_uppercase(),
                mode_label
            ),
        );
        ui_doc.set_id_style("windowCHolder", "display", "block");
        ui_doc.set_id_style("windowCHolder", "position", "static");
        ui_doc.set_id_style("menuWindow", "display", "block");
        ui_doc.set_id_style("menuWindow", "position", "static");
        ui_doc.set_id_style("menuWindow", "background-color", "transparent");
        ui_doc.set_id_style("menuWindow", "width", "100%");
        ui_doc.set_id_style("menuWindow", "padding", "0px");

        let rows = build_scoreboard_html(sim, &ranked);
        ui_doc.set_id_html("menuWindow", &rows);
    }

    let cmds = ui_doc.layout_and_paint(w, h);
    paint_cmds_to_draw_list(&cmds)
}

/// Convert real `kr-ui` DOM paint commands into `kr-render`'s `UiDrawList`.
pub fn paint_cmds_to_draw_list(cmds: &[DomPaintCmd]) -> UiDrawList {
    let mut ui = UiDrawList::new();
    for cmd in cmds {
        match cmd {
            DomPaintCmd::Rect {
                x, y, w, h, color, ..
            } => {
                ui.push_rect(*x, *y, *w, *h, *color);
            }
            DomPaintCmd::Border {
                x,
                y,
                w,
                h,
                thickness,
                color,
                ..
            } => {
                ui.push_rect_outline(*x, *y, *w, *h, *thickness, *color);
            }
            DomPaintCmd::Image {
                x,
                y,
                w,
                h,
                src,
                tint,
                ..
            } => {
                if let Some(tid) = resolve_ui_texture(src) {
                    ui.push_image(*x, *y, *w, *h, tid, *tint);
                }
            }
            DomPaintCmd::Text {
                x,
                y,
                font_size,
                text,
                color,
                shadow,
                font,
                ..
            } => {
                let ui_font = match font {
                    FontFamily::OdeToIdleGaming => UiFont::OdeToIdleGaming,
                    FontFamily::ChakraPetch => UiFont::ChakraPetch,
                };
                let scale = (*font_size / 8.5).max(0.8);
                ui.push_text_ex(*x, *y, scale, text.clone(), *color, *shadow, ui_font);
            }
        }
    }
    ui
}

fn resolve_ui_texture(src: &str) -> Option<UiTextureId> {
    if let Some(id_str) = src.strip_prefix("class:") {
        if let Ok(id) = id_str.parse::<u8>() {
            return Some(UiTextureId::ClassIcon(id));
        }
    }
    if let Some(id_str) = src.strip_prefix("weapon:") {
        if let Ok(id) = id_str.parse::<u8>() {
            return Some(UiTextureId::WeaponIcon(id));
        }
    }
    if src.contains("logo_10") {
        Some(UiTextureId::Logo)
    } else if src.contains("timer.png") {
        Some(UiTextureId::Timer)
    } else if src.contains("hp_0.png") {
        Some(UiTextureId::Hp)
    } else if src.contains("ammo_0.png") {
        Some(UiTextureId::Ammo)
    } else if src.contains("skull_") {
        Some(UiTextureId::Skull)
    } else if src.contains("blood.png") {
        Some(UiTextureId::Blood)
    } else if src.contains("muzflash") {
        Some(UiTextureId::MuzFlash)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kr_assets::map_loader::load_map_by_name;
    use kr_data::game_data::GameData;
    use kr_entity::world_types::SimInput;
    use std::sync::Arc;

    #[test]
    fn dom_hud_renders_real_body_html_icons_scoreboard_and_scope() {
        let data = Arc::new(GameData::load_default().expect("load game data"));
        let map = load_map_by_name("burg");
        let mut sim = SimEngine::new(data, map, GameMode::Ffa, 4, 1);

        let normal = build_hud_draw_list(&sim, 1280.0, 720.0, 144.0, false);
        assert!(normal.images.iter().any(|img| img.tex == UiTextureId::Timer));
        assert!(normal.images.iter().any(|img| img.tex == UiTextureId::Hp));
        assert!(normal.images.iter().any(|img| img.tex == UiTextureId::Ammo));
        assert!(normal
            .images
            .iter()
            .any(|img| matches!(img.tex, UiTextureId::ClassIcon(1))));

        let with_sb = build_hud_draw_list(&sim, 1280.0, 720.0, 144.0, true);
        assert!(with_sb.quads.len() > normal.quads.len());
        assert!(with_sb.texts.iter().any(|t| t.text.contains("SCOREBOARD")));

        for _ in 0..30 {
            sim.step(
                1.0 / 60.0,
                &SimInput {
                    aim: true,
                    ..Default::default()
                },
            );
        }
        let scoped = build_hud_draw_list_ex(&sim, 1280.0, 720.0, 144.0, false, true);
        assert!(scoped.quads.len() > normal.quads.len());
    }

    /// Renders the same combat state twice, once on the tick after the shot (flash lit) and once
    /// after the flash has decayed, so the two PNGs differ only by the muzzle flash.
    #[test]
    fn renders_muzzle_flash_pair_when_env_set() {
        let Ok(dir) = std::env::var("KR_FLASH_DIR") else {
            return;
        };
        let data = Arc::new(GameData::load_default().expect("load game data"));
        let class = data.classes.iter().position(|c| c.name == "Hunter").expect("Hunter");
        let map = load_map_by_name("sandstorm");
        let mut sim = SimEngine::new(data, map, GameMode::Ffa, 0, class);
        let mut renderer = kr_render::KrRenderer::new_headless(1280, 720).expect("headless KrRenderer");
        let yaw = sim.local_player().yaw;
        let dt = 1.0 / 60.0;
        for _ in 0..30 {
            sim.step(dt, &SimInput { aim: true, yaw, ..SimInput::default() });
        }
        let before = sim.local_player();
        sim.step(dt, &SimInput { aim: true, shoot: true, yaw, ..SimInput::default() });
        for _ in 0..3 {
            sim.step(dt, &SimInput { aim: true, shoot: true, yaw, ..SimInput::default() });
        }
        let on = sim.local_player();
        eprintln!(
            "FLASH ammo before={}/{} after={}/{} flash_on={:.3}",
            before.ammo, before.max_ammo, on.ammo, on.max_ammo, on.muzzle_flash
        );
        let ui_on = build_hud_draw_list(&sim, 1280.0, 720.0, 60.0, false);
        let rgba_on = renderer.render_frame_to_rgba8(&sim, &ui_on, false, 0.0).expect("render on");
        for _ in 0..30 {
            sim.step(dt, &SimInput { aim: true, yaw, ..SimInput::default() });
        }
        let off = sim.local_player();
        eprintln!("FLASH ammo_off={}/{} flash_off={:.3}", off.ammo, off.max_ammo, off.muzzle_flash);
        let ui_off = build_hud_draw_list(&sim, 1280.0, 720.0, 60.0, false);
        let rgba_off = renderer.render_frame_to_rgba8(&sim, &ui_off, false, 0.0).expect("render off");
        let d = std::path::Path::new(&dir);
        kr_render::KrRenderer::save_png(&d.join("flash_on.png"), 1280, 720, &rgba_on).expect("png");
        kr_render::KrRenderer::save_png(&d.join("flash_off.png"), 1280, 720, &rgba_off).expect("png");
    }

    /// Mounts a console exactly like `kr-console` does (absolute, class `debugInfo`, plain text
    /// log joined with newlines) and checks no line starts left of the box. With
    /// `KR_CONSOLE2_DIR` set it also renders the long and the short-first-word variants.
    #[test]
    fn real_console_mount_lines_are_not_clipped_left() {
        let long = "kr-console mounted on #uiBase (33 commands loaded)";
        let short = "dev mounted on #uiBase (33 commands loaded)";
        for (name, first) in [("long", long), ("short", short)] {
            let mut ui_doc = base_document().clone();
            let base_id = ui_doc.doc.by_id("uiBase").expect("uiBase");
            let root = ui_doc.doc.create_element(
                base_id,
                "div",
                vec![
                    ("id".to_string(), "krDevConsole".to_string()),
                    ("class".to_string(), "frvr-dev-tools-ui__commands-list debugInfo".to_string()),
                ],
            );
            for (k, v) in [
                ("position", "absolute"), ("left", "12px"), ("top", "210px"), ("width", "540px"),
                ("height", "280px"), ("background", "rgba(20, 20, 24, 0.88)"), ("color", "#ffffff"),
                ("padding", "8px"), ("text-align", "left"),
            ] {
                ui_doc.doc.set_style(root, k, v);
            }
            let log = ui_doc.doc.create_element(root, "div", vec![("id".to_string(), "krDevConsoleLog".to_string())]);
            ui_doc.doc.set_text_content(
                log,
                format!("{first}\n> status\nmap sandstorm | class Hunter | fps 60\nhelp: map, class, bots, fps, ping, kick, ban, clear"),
            );
            let inp = ui_doc.doc.create_element(root, "div", vec![("id".to_string(), "krDevConsoleInput".to_string())]);
            ui_doc.doc.set_text_content(inp, "> ");
            for id in [
                "loadingBg1", "loadingBg", "errorNotification", "aHider", "consentBlock", "infoHider",
                "purchaseHolder", "purchaseResponse", "menuHolder", "menuPopHider", "menuWindowHider",
                "endUI", "aimRecticle", "aimDot", "chatUIHolder", "blockerDiv", "jumpSIMG",
                "jumpSVIDHolder", "spectateUI", "gameUI", "chargeModal", "mobileUI",
            ] {
                ui_doc.set_id_style(id, "display", "none");
            }
            ui_doc.set_id_style("uiBase", "display", "block");
            let cmds = ui_doc.layout_and_paint(1280.0, 720.0);
            let ui = paint_cmds_to_draw_list(&cmds);
            let lines: Vec<_> = ui.texts.iter().filter(|t| t.y >= 210.0 && t.x < 600.0).collect();
            for t in &lines {
                eprintln!("CON {name} x={:.1} y={:.1} {:?}", t.x, t.y, t.text);
            }
            assert!(lines.iter().all(|t| t.x >= 12.0), "a console line starts left of the box");
            let joined = format!("{} {}", lines[0].text, lines[1].text);
            assert!(joined.eq_ignore_ascii_case(first), "first line intact (wrapped at a space): {joined}");
            assert!(lines.len() >= 5, "all log lines render");
            if let Ok(dir) = std::env::var("KR_CONSOLE2_DIR") {
                let data = Arc::new(GameData::load_default().expect("data"));
                let sim = SimEngine::new(data, load_map_by_name("sandstorm"), GameMode::Ffa, 0, 1);
                let mut combined = build_hud_draw_list(&sim, 1280.0, 720.0, 60.0, false);
                combined.extend(ui);
                let mut r = kr_render::KrRenderer::new_headless(1280, 720).expect("renderer");
                let rgba = r.render_frame_to_rgba8(&sim, &combined, false, 0.0).expect("render");
                kr_render::KrRenderer::save_png(&std::path::Path::new(&dir).join(format!("console_{name}.png")), 1280, 720, &rgba).expect("png");
            }
        }
    }

    #[test]
    fn renders_dev_console_dom_subtree_to_png_when_env_set() {
        let mut ui_doc = base_document().clone();
        // Mount the exact kr-console DOM subtree inside real #uiBase (from crates/kr-console/src/console.rs)
        let base_id = ui_doc.doc.by_id("uiBase").expect("real #uiBase in body.html");
        let root = ui_doc.doc.create_element(
            base_id,
            "div",
            vec![
                ("id".to_string(), "krDevConsole".to_string()),
                (
                    "class".to_string(),
                    "frvr-dev-tools-ui__commands-list debugInfo".to_string(),
                ),
            ],
        );
        ui_doc.doc.set_style(root, "position", "fixed");
        // Anchored below the top-left HUD cluster (timer, match info, FPS and ping end near y=190),
        // so the console never paints over `0:00` or `SANDSTORM [FFA]`.
        ui_doc.doc.set_style(root, "left", "12px");
        ui_doc.doc.set_style(root, "top", "210px");
        ui_doc.doc.set_style(root, "width", "560px");
        ui_doc.doc.set_style(root, "height", "260px");
        ui_doc.doc.set_style(root, "background", "rgba(20, 20, 24, 0.90)");
        ui_doc.doc.set_style(root, "border", "2px solid #00b1ff");
        ui_doc.doc.set_style(root, "color", "#ffffff");
        ui_doc.doc.set_style(root, "padding", "10px");
        ui_doc.doc.set_style(root, "z-index", "100");
        ui_doc.doc.set_style(root, "font-family", "ChakraPetch");
        ui_doc.doc.set_style(root, "font-size", "13px");

        let log_div = ui_doc.doc.create_element(
            root,
            "div",
            vec![
                ("id".to_string(), "krDevConsoleLog".to_string()),
                (
                    "class".to_string(),
                    "frvr-dev-tools-ui__server-response".to_string(),
                ),
            ],
        );
        ui_doc.doc.set_inner_html(
            log_div,
            "<div style='color:#00b1ff;margin-bottom:6px;'>[KRUNKER DEV CONSOLE] mounted on #uiBase</div>\
             <div style='color:#9eeb56;margin-bottom:4px;'>&gt; status: 404/404 body.html IDs resolved | KRS1 decoded</div>\
             <div style='color:#ffffff;margin-bottom:4px;'>&gt; map sandstorm | class Hunter | fps 60</div>\
             <div style='color:#f5c542;margin-bottom:8px;'>&gt; help: map, class, bots, fps, ping, kick, ban, clear</div>",
        );

        let input_div = ui_doc.doc.create_element(
            root,
            "div",
            vec![
                ("id".to_string(), "krDevConsoleInput".to_string()),
                (
                    "class".to_string(),
                    "frvr-dev-tools-ui__average-fps".to_string(),
                ),
            ],
        );
        ui_doc.doc.set_style(input_div, "padding", "6px 8px");
        ui_doc.doc.set_style(input_div, "background-color", "rgba(0,0,0,0.65)");
        ui_doc.doc.set_style(input_div, "border", "1px solid rgba(255,255,255,0.25)");
        ui_doc.doc.set_text_content(input_div, "> /status_");

        // Hide unrelated body.html sections and keep #uiBase visible
        for id in [
            "loadingBg1", "loadingBg", "errorNotification", "aHider", "consentBlock",
            "infoHider", "purchaseHolder", "purchaseResponse", "menuHolder", "menuPopHider",
            "menuWindowHider", "endUI", "aimRecticle", "aimDot", "chatUIHolder",
            "blockerDiv", "jumpSIMG", "jumpSVIDHolder", "spectateUI", "gameUI",
            "chargeModal", "mobileUI",
        ] {
            ui_doc.set_id_style(id, "display", "none");
        }
        ui_doc.set_id_style("uiBase", "display", "block");

        let cmds = ui_doc.layout_and_paint(1280.0, 720.0);
        let console_ui = paint_cmds_to_draw_list(&cmds);
        assert!(console_ui.quads.len() >= 2);
        assert!(console_ui.texts.iter().any(|t| t.text.contains("KRUNKER DEV CONSOLE")));

        if let Ok(out_path) = std::env::var("KR_CONSOLE_PNG_PATH") {
            let data = Arc::new(GameData::load_default().expect("load game data"));
            let map = load_map_by_name("sandstorm");
            let mut sim = SimEngine::new(data, map, GameMode::Ffa, 4, 1);
            for _ in 0..10 {
                sim.step(1.0 / 60.0, &SimInput::default());
            }
            let mut combined = build_hud_draw_list(&sim, 1280.0, 720.0, 60.0, false);
            combined.extend(console_ui);
            let mut renderer =
                kr_render::KrRenderer::new_headless(1280, 720).expect("headless KrRenderer");
            let rgba = renderer
                .render_frame_to_rgba8(&sim, &combined, false, 0.0)
                .expect("render 05_console");
            kr_render::KrRenderer::save_png(std::path::Path::new(&out_path), 1280, 720, &rgba)
                .expect("save 05_console.png");
        }
    }

    #[test]
    fn bh_holder_bars_do_not_overlap_weapon_label() {
        let data = Arc::new(GameData::load_default().expect("load game data"));
        let class = data
            .classes
            .iter()
            .position(|c| c.name == "Hunter")
            .expect("Hunter");
        let map = load_map_by_name("burg");
        let sim = SimEngine::new(data, map, GameMode::Ffa, 0, class);

        // Inspect raw DOM paint commands on #bhHolder and #weapHolder directly.
        let mut ui_doc = base_document().clone();
        let bh_nid = ui_doc.doc.by_id("bhHolder").expect("#bhHolder in body.html");
        // Verify the shipped colors from main.css:1103-1126 (#a77860, #3d3d3d, #232323).
        let is_bh_color = |c: [f32; 4]| {
            let eq = |a: f32, b: f32| (a - b).abs() < 0.02;
            (eq(c[0], 0xa7 as f32 / 255.0)
                && eq(c[1], 0x78 as f32 / 255.0)
                && eq(c[2], 0x60 as f32 / 255.0))
                || (eq(c[0], 0x3d as f32 / 255.0)
                    && eq(c[1], 0x3d as f32 / 255.0)
                    && eq(c[2], 0x3d as f32 / 255.0))
                || (eq(c[0], 0x23 as f32 / 255.0)
                    && eq(c[1], 0x23 as f32 / 255.0)
                    && eq(c[2], 0x23 as f32 / 255.0))
        };
        let rect_intersection = |a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)| {
            let x0 = a.0.max(b.0);
            let y0 = a.1.max(b.1);
            let x1 = a.2.min(b.2);
            let y1 = a.3.min(b.3);
            if x1 > x0 && y1 > y0 {
                Some((x0, y0, x1, y1))
            } else {
                None
            }
        };
        let _ = bh_nid;

        for (w, h) in [(1280.0f32, 720.0f32), (1024.0f32, 600.0f32)] {
            let draw = build_hud_draw_list(&sim, w, h, 60.0, false);
            let weap_txt = draw
                .texts
                .iter()
                .find(|t| t.text.to_ascii_uppercase().contains("SNIPER RIFLE"))
                .expect("[1] SNIPER RIFLE text present");
            let weap_w = UiDrawList::measure_text_width_font(&weap_txt.text, weap_txt.scale, weap_txt.font_kind);
            let weap_h = UiDrawList::measure_text_height(weap_txt.scale);
            let weap_bbox = (
                weap_txt.x,
                weap_txt.y,
                weap_txt.x + weap_w,
                weap_txt.y + weap_h,
            );
            // Find active yellow border quads around [1] SNIPER RIFLE (around #fbc02d)
            let is_yellow = |c: [f32; 4]| c[0] > 0.9 && c[1] > 0.7 && c[2] < 0.25 && c[3] > 0.9;
            let border_bbox = draw
                .quads
                .iter()
                .filter(|q| is_yellow(q.color) && q.x > w * 0.5 && q.y > h * 0.7)
                .fold(None::<(f32, f32, f32, f32)>, |acc, q| {
                    let r = (q.x, q.y, q.x + q.w, q.y + q.h);
                    Some(match acc {
                        None => r,
                        Some(b) => (b.0.min(r.0), b.1.min(r.1), b.2.max(r.2), b.3.max(r.3)),
                    })
                })
                .unwrap_or(weap_bbox);
            let bh_quads: Vec<_> = draw
                .quads
                .iter()
                .filter(|q| q.x > w * 0.7 && q.y > h * 0.3 && is_bh_color(q.color))
                .collect();
            let bh_bbox = bh_quads
                .iter()
                .fold(None::<(f32, f32, f32, f32)>, |acc, q| {
                    let r = (q.x, q.y, q.x + q.w, q.y + q.h);
                    Some(match acc {
                        None => r,
                        Some(b) => (b.0.min(r.0), b.1.min(r.1), b.2.max(r.2), b.3.max(r.3)),
                    })
                });
            let ammo_bbox = draw
                .images
                .iter()
                .find(|img| img.tex == UiTextureId::Ammo)
                .map(|img| (img.x, img.y, img.x + img.w, img.y + img.h));
            eprintln!(
                "BH_AUDIT {w:.0}x{h:.0}: bh_quad_count={} bh_bbox={bh_bbox:?} weap_text={:?} weap_text_bbox={weap_bbox:?} weap_border_bbox={border_bbox:?} ammo_icon_bbox={ammo_bbox:?}",
                bh_quads.len(),
                weap_txt.text,
            );
            for q in &bh_quads {
                eprintln!(
                    "  BH_QUAD x={:.1} y={:.1} w={:.1} h={:.1} rgba=({:.3},{:.3},{:.3},{:.3}) ix_border={:?} ix_text={:?}",
                    q.x,
                    q.y,
                    q.w,
                    q.h,
                    q.color[0],
                    q.color[1],
                    q.color[2],
                    q.color[3],
                    rect_intersection((q.x, q.y, q.x + q.w, q.y + q.h), border_bbox),
                    rect_intersection((q.x, q.y, q.x + q.w, q.y + q.h), weap_bbox),
                );
            }
            if let Some(bb) = bh_bbox {
                let ix = rect_intersection(bb, border_bbox);
                eprintln!("  BH_VS_WEAP_INTERSECTION={ix:?}");
            }
        }
        // Activate #bhHolder's ancestor chain so compute_style_recursive visits #bhHolder itself
        // (otherwise an unactivated ancestor leaves styles[bh_nid] at default DisplayMode::Block).
        for id in ["uiBase", "gameUI", "gameUIHider", "inGameUI", "midGameUIHider", "botRightHider", "bottomRight", "botRHider"] {
            ui_doc.set_id_style(id, "display", "block");
        }
        let engine = kr_ui::css_layout::DomLayoutEngine::compute(&ui_doc.doc, &ui_doc.sheet, 1280.0, 720.0);
        let st = &engine.styles[bh_nid];
        eprintln!("RAW_CSS #bhHolder display={:?}", st.display);
        for rule in &ui_doc.sheet.rules {
            if rule.selectors.iter().any(|s| s.parts.iter().any(|p| p.id.as_deref() == Some("bhHolder"))) {
                let decls: Vec<String> = rule
                    .declarations
                    .iter()
                    .map(|d| format!("{}={}", d.property, d.value))
                    .collect();
                eprintln!("RAW_CSS_RULE #bhHolder order={} decls=[{}]", rule.order, decls.join(", "));
            }
        }
        assert_eq!(st.display, kr_ui::css_layout::DisplayMode::InlineBlock);
        for (w, h) in [(1280.0f32, 720.0f32), (1024.0f32, 600.0f32)] {
            let draw = build_hud_draw_list(&sim, w, h, 60.0, false);
            let bh_count = draw
                .quads
                .iter()
                .filter(|q| q.x > w * 0.7 && q.y > h * 0.3 && is_bh_color(q.color))
                .count();
            assert_eq!(
                bh_count, 0,
                "#bhHolder rendered {bh_count} quads at {w:.0}x{h:.0} outside bighead mode"
            );
        }
        ui_doc.set_id_style("bhHolder", "display", "none");
        let engine_hidden = kr_ui::css_layout::DomLayoutEngine::compute(&ui_doc.doc, &ui_doc.sheet, 1280.0, 720.0);
        assert_eq!(engine_hidden.styles[bh_nid].display, kr_ui::css_layout::DisplayMode::None);
    }
}
