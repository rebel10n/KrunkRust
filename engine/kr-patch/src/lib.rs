//! Safe cross-platform binary string patcher and zero-overhead engine hook/chams loader
//! for KrunkRust (desktop Linux/Windows/macOS and `wasm32-unknown-unknown`).
//!
//! Binary patcher exit code contract:
//! - `0`: patched and post-patch container verification succeeded
//! - `2`: target string not found (no match)
//! - `3`: refused (replacement longer than original without relocation, checksum mismatch, or invalid binary)

pub mod chams;
pub mod elf;
pub mod hooks;
pub mod macho;
pub mod pe;
pub mod string_patch;
#[cfg(target_arch = "wasm32")]
pub mod wasm_bridge;

pub use chams::{
    hsv_to_rgba, parse_hex_rgba, ChamsConfig, ChamsMaterialState, ChamsMode, ChamsPass,
    DEFAULT_CHAMS_STENCIL_REF,
};
pub use hooks::{
    global_has_hooks, global_registry, with_global_registry, GameStateHookFn, GameStateTap,
    HookId, HookRegistry, InputHookFn, InputTapState, OverlayRenderHookFn, OverlayTapContext,
    PacketHookFn, PacketTapView, PlayerTapView, RenderPlayerHookFn, RenderPlayerTap,
    SettingsHookFn, SettingsTapView, VoidHookFn, PACKET_DIR_RECV, PACKET_DIR_SEND,
};
pub use string_patch::{
    detect_format, patch_binary, sha256_hex, BinaryFormat, PatchError, PatchMode, PatchOptions,
    PatchReport, PatchSite, KNOWN_FRONTEND_URLS, KNOWN_SERVER_URLS,
};

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    #[test]
    fn chams_disabled_and_local_player_passthrough() {
        let pass = ChamsPass::default();
        assert!(!pass.apply_player_material(true, true, false, 0.0).is_active());

        let enabled = ChamsPass::new(ChamsConfig {
            enabled: true,
            ..ChamsConfig::default()
        });
        assert!(!enabled.apply_player_material(false, true, true, 0.0).is_active());
    }

    #[test]
    fn chams_team_enemy_wall_darkness_and_depth_override() {
        let pass = ChamsPass::new(ChamsConfig {
            enabled: true,
            wallhack_depth_override: true,
            wireframe: false,
            mode: ChamsMode::TeamEnemy,
            enemy_color_rgba: [1.0, 0.0, 0.0, 1.0],
            team_color_rgba: [0.0, 1.0, 0.0, 1.0],
            opacity: 0.6,
            wall_darkness: 0.5,
            ..ChamsConfig::default()
        });

        let vis_enemy = pass.apply_player_material(true, true, false, 0.0);
        assert!(vis_enemy.is_active());
        assert_eq!(vis_enemy.depth_test, 0);
        assert_eq!(vis_enemy.depth_write, 0);
        assert_eq!(vis_enemy.wireframe, 0);
        assert_eq!(vis_enemy.stencil_ref, DEFAULT_CHAMS_STENCIL_REF);
        assert!((vis_enemy.color_rgba[0] - 1.0).abs() < 1e-6);
        assert!((vis_enemy.color_rgba[3] - 0.6).abs() < 1e-6);

        let hidden_enemy = pass.apply_player_material(true, false, false, 0.0);
        assert!((hidden_enemy.color_rgba[0] - 0.5).abs() < 1e-6);
        assert!((hidden_enemy.color_rgba[1] - 0.0).abs() < 1e-6);

        let vis_team = pass.apply_player_material(false, true, false, 0.0);
        assert!((vis_team.color_rgba[1] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn chams_modes_wireframe_glow_rainbow_and_hex() {
        let wire = ChamsPass::new(ChamsConfig {
            enabled: true,
            wallhack_depth_override: false,
            mode: ChamsMode::Wireframe,
            visible_color_rgba: [0.2, 0.4, 0.8, 1.0],
            hidden_color_rgba: [0.1, 0.2, 0.3, 1.0],
            opacity: 0.8,
            ..ChamsConfig::default()
        });
        let st = wire.apply_player_material(true, false, false, 0.0);
        assert_eq!(st.depth_test, 1);
        assert_eq!(st.depth_write, 1);
        assert_eq!(st.wireframe, 1);
        assert!((st.color_rgba[0] - 0.1).abs() < 1e-6);

        let glow = ChamsPass::new(ChamsConfig {
            enabled: true,
            mode: ChamsMode::Glow,
            ..ChamsConfig::default()
        });
        assert_eq!(glow.apply_player_material(true, true, false, 0.0).emissive_glow, 1);

        let rainbow = ChamsPass::new(ChamsConfig {
            enabled: true,
            mode: ChamsMode::Rainbow,
            rainbow_speed: 1.0,
            opacity: 1.0,
            ..ChamsConfig::default()
        });
        let t0 = rainbow.apply_player_material(true, true, false, 0.0);
        let t1 = rainbow.apply_player_material(true, true, false, 1.0 / 3.0);
        assert!((t0.color_rgba[0] - 1.0).abs() < 1e-5);
        assert!((t1.color_rgba[1] - 1.0).abs() < 1e-5);

        let parsed = parse_hex_rgba("#ff8000", 0.75).expect("valid hex");
        assert!((parsed[0] - 1.0).abs() < 1e-6);
        assert!((parsed[1] - (128.0 / 255.0)).abs() < 1e-6);
        assert!((parsed[3] - 0.75).abs() < 1e-6);
        assert_eq!(ChamsMode::parse_str("teamEnemy"), Some(ChamsMode::TeamEnemy));
    }

    #[test]
    fn hook_registry_zero_overhead_fast_path_and_all_dispatches() {
        let mut reg = HookRegistry::new();
        assert!(!reg.has_hooks());
        assert_eq!(reg.hook_count(), 0);

        let calls = Arc::new(AtomicUsize::new(0));
        let c1 = Arc::clone(&calls);
        let id_before = reg.register_before_game(move || {
            c1.fetch_add(1, Ordering::Relaxed);
        });
        let c2 = Arc::clone(&calls);
        let id_after = reg.register_after_game(move || {
            c2.fetch_add(1, Ordering::Relaxed);
        });
        let id_state = reg.register_game_state(|gs| {
            gs.nametags_override = 1;
            gs.wallbang_override = 1;
        });
        let id_input = reg.register_input(|inp| {
            inp.jump = 1;
            inp.shoot = 1;
        });
        let id_render = reg.register_render_player(|rp| {
            rp.force_visible = 1;
        });
        let id_overlay = reg.register_overlay_render(|ov| {
            ov.player_count += 1;
        });
        let id_send = reg.register_packet_send(|pkt| {
            pkt.modified = 1;
        });
        let id_recv = reg.register_packet_recv(|pkt| {
            pkt.drop = 1;
        });
        let id_settings = reg.register_settings(|st| {
            st.force_show_fps = 1;
        });

        assert!(reg.has_hooks());
        assert_eq!(reg.hook_count(), 9);

        reg.set_chams_config(ChamsConfig {
            enabled: true,
            ..ChamsConfig::default()
        });

        reg.dispatch_before_game();
        reg.dispatch_after_game();
        assert_eq!(calls.load(Ordering::Relaxed), 2);

        let mut gs = GameStateTap::default();
        reg.dispatch_game_state(&mut gs);
        assert_eq!(gs.nametags_override, 1);
        assert_eq!(gs.wallbang_override, 1);

        let mut inp = InputTapState::default();
        reg.dispatch_input(&mut inp);
        assert_eq!(inp.jump, 1);
        assert_eq!(inp.shoot, 1);

        let mut rp = RenderPlayerTap {
            player: PlayerTapView {
                id: 7,
                is_enemy: 1,
                is_alive: 1,
                can_see: 0,
                ..PlayerTapView::default()
            },
            ..RenderPlayerTap::default()
        };
        reg.dispatch_render_player(&mut rp, 0.5);
        assert!(rp.chams.is_active());
        assert_eq!(rp.force_visible, 1);

        let mut ov = OverlayTapContext::default();
        reg.dispatch_overlay_render(&mut ov);
        assert_eq!(ov.player_count, 1);

        let mut send_pkt = PacketTapView::default();
        reg.dispatch_packet_send(&mut send_pkt);
        assert_eq!(send_pkt.direction, PACKET_DIR_SEND);
        assert_eq!(send_pkt.modified, 1);

        let mut recv_pkt = PacketTapView::default();
        reg.dispatch_packet_recv(&mut recv_pkt);
        assert_eq!(recv_pkt.direction, PACKET_DIR_RECV);
        assert_eq!(recv_pkt.drop, 1);

        let mut st = SettingsTapView::default();
        reg.dispatch_settings(&mut st);
        assert_eq!(st.force_show_fps, 1);

        for id in [
            id_before,
            id_after,
            id_state,
            id_input,
            id_render,
            id_overlay,
            id_send,
            id_recv,
            id_settings,
        ] {
            assert!(reg.unregister(id));
        }
        assert!(!reg.has_hooks());
        assert_eq!(reg.hook_count(), 0);
    }

    extern "C" fn c_input_bhop(inp: *mut InputTapState) {
        if let Some(state) = unsafe { inp.as_mut() } {
            state.jump = 1;
            state.crouch = 1;
        }
    }

    #[test]
    fn hook_registry_c_abi_fn_pointer() {
        let mut reg = HookRegistry::new();
        let id = reg.register_input_fn(c_input_bhop);
        let mut inp = InputTapState::default();
        reg.dispatch_input(&mut inp);
        assert_eq!(inp.jump, 1);
        assert_eq!(inp.crouch, 1);
        reg.clear();
        assert!(!reg.has_hooks());
        assert!(!reg.unregister(id));
    }
}
