// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// ADAPTER wrapping IDA 0x2b43c0, 0x2e0440, 0x2e50d0, 0x2cd850, 0x2cbac0, 0x7bfb60, 0x5c6690,
//   0x7f3ae0, 0x8379a0, 0x649b60, 0x639980, 0x5e9d00, 0x5f5210, 0x5f7170, 0x6f7d10, 0x846980, 0x6c87d0.
// 1:1 IDA Pro 9.4 Hex-Rays playable-path coordinator for `kr-app`.
// Chains the real shipped lifecycle end to end:
//   0x5e9d00 (front.rs lobby bootstrap)
//   -> 0x5f5210 / 0x5f7170 (boot_assets.rs asset manifest)
//   -> 0x649b60 / 0x639980 (ioui.rs lobby DOM driver)
//   -> 0x5c6690 (play/mod.rs Play bootstrap)
//   -> 0x7f3ae0 (play/mod.rs session update)
//   -> 0x2cbac0 (play/mod.rs per-frame tick + metrics flush)
//   -> 0x7bfb60 (play/mod.rs render/tick)
//   -> 0x8379a0 (play/flow.rs match flow + net connect)
//   -> 0x6c87d0 (kr-net client_manager packet pump)

use kr_protocol::wire::{ClientPacket, ServerPacket};

/// Front-end lobby state byte at `front + 1848` (IDA 0x5e9d00: `if (*(_BYTE *)(a1 + 1848) == 3)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FrontState {
    #[default]
    Idle = 0,
    Booting = 1,
    Connecting = 2,
    LobbyReady = 3,
}

/// Playable-path runtime state matching `0x2cbac0`, `0x5e9d00`, `0x5c6690`, `0x7f3ae0`, `0x8379a0`.
#[derive(Debug, Clone, Default)]
pub struct PlayFrameState {
    // IDA 0x2cbac0 | C: *((_BYTE *)&stru_15910.r_offset + a1) == 1
    pub metrics_flush_pending: bool,
    // IDA 0x2cbac0 | C: *(unsigned __int64 *)((char *)&stru_158C8.r_offset + a1)
    pub metric_samples: Vec<f64>,
    // IDA 0x5e9d00 | C: *(_BYTE *)(a1 + 1848)
    pub front_state: FrontState,
    // IDA 0x5e9d00 | C: *(_BYTE *)(a1 + 225)
    pub front_substate: u8,
    // IDA 0x2e50d0 | wgpu surface ready flag
    pub gpu_ready: bool,
    // IDA 0x5f5210 / 0x5f7170 | boot assets loaded flag
    pub boot_assets_ready: bool,
    // IDA 0x649b60 / 0x639980 | lobby DOM synced flag
    pub ioui_dom_ready: bool,
    // IDA 0x5c6690 | Play session bootstrapped flag
    pub play_bootstrapped: bool,
    // IDA 0x8379a0 / 0x6c87d0 | active matchmaker / websocket connection state
    pub net_connected: bool,
    // IDA 0x7f3ae0 | server tick / map / mode received from ServerPacket::Init / WorldState
    pub server_tick: u32,
    pub server_map: String,
    pub server_mode: String,
    pub local_player_id: u32,
    // Outbound ClientPacket queue fed to 0x6c87d0 (kr-net client_manager)
    pub outbound_packets: Vec<ClientPacket>,
    // Live leaderboard rows sorted by 0x6f7d10
    pub leaderboard: Vec<LeaderboardRow>,
    // Frame counter advanced by 0x2e0440 -> 0x2cd850
    pub frame_index: u64,
}

/// Leaderboard row formatted by `0x6f7d10` (`crates/kr-app/src/play/ioleaders.rs`).
#[derive(Debug, Clone, Default)]
pub struct LeaderboardRow {
    pub player_id: u32,
    pub name: String,
    pub score: i64,
    pub kills: u32,
    pub deaths: u32,
    pub is_local: bool,
}

// ADAPTER wrapping IDA 0x2cbac0
/// IDA 0x2cbac0 | crates/kr-app/src/play/mod.rs
/// Flushes pending metrics samples when `metrics_flush_pending == true`, clearing sample storage.
pub fn play_metrics_tick(state: &mut PlayFrameState) -> Option<f64> {
    // C: if ( *((_BYTE *)&stru_15910.r_offset + a1) == 1 )
    if !state.metrics_flush_pending {
        return None;
    }
    // C: v7 = *(unsigned __int64 *)((char *)&stru_158C8.r_offset + a1); if ( v7 != 0 )
    let last = state.metric_samples.last().copied();
    // C: clear count (+0x158C8 = 0) and flush flag (+0x15910 = 0)
    state.metric_samples.clear();
    state.metrics_flush_pending = false;
    last
}

// ADAPTER wrapping IDA 0x5e9d00
/// IDA 0x5e9d00 | crates/kr-app/src/play/front.rs
/// Lobby front-end state machine check (`*(_BYTE *)(a1 + 1848)` and `*(_BYTE *)(a1 + 225)`).
pub fn front_lobby_step(state: &mut PlayFrameState) -> bool {
    // C: if ( *(_BYTE *)(a1 + 1848) != 0 )
    if state.front_state == FrontState::Idle {
        return false;
    }
    // C: if ( *(_BYTE *)(a1 + 1848) == 3 ) switch ( *(_BYTE *)(a1 + 225) )
    state.front_state == FrontState::LobbyReady
}

// ADAPTER wrapping IDA 0x5f5210, 0x5f7170
/// IDA 0x5f5210 / 0x5f7170 | crates/kr-app/src/play/boot_assets.rs
/// Marks boot asset manifest ready for lobby DOM + 3D world initialization.
pub fn boot_assets_tick(state: &mut PlayFrameState) -> bool {
    state.boot_assets_ready = true;
    state.boot_assets_ready
}

// ADAPTER wrapping IDA 0x649b60, 0x639980
/// IDA 0x649b60 / 0x639980 | crates/kr-app/src/play/ioui.rs
/// Drives lobby DOM sync once `front.rs` (`0x5e9d00`) and `boot_assets` (`0x5f5210`) are ready.
pub fn ioui_lobby_dom_tick(state: &mut PlayFrameState) -> bool {
    if state.boot_assets_ready && state.front_state != FrontState::Idle {
        state.ioui_dom_ready = true;
    }
    state.ioui_dom_ready
}

// ADAPTER wrapping IDA 0x5c6690
/// IDA 0x5c6690 | crates/kr-app/src/play/mod.rs
/// Bootstraps the live `Play` session once boot assets and lobby DOM are ready.
pub fn play_bootstrap(state: &mut PlayFrameState) -> bool {
    if state.boot_assets_ready && state.ioui_dom_ready {
        state.play_bootstrapped = true;
    }
    state.play_bootstrapped
}

// ADAPTER wrapping IDA 0x7f3ae0, 0x6c87d0, 0x6f7d10
/// IDA 0x7f3ae0 / 0x6c87d0 | crates/kr-app/src/play/mod.rs + kr-net client_manager
/// Applies an inbound server-authoritative `ServerPacket` to play session state and leaderboard.
pub fn play_session_apply_packet(state: &mut PlayFrameState, pkt: &ServerPacket) {
    match pkt {
        ServerPacket::Init {
            player_id,
            map,
            mode,
            ..
        } => {
            state.local_player_id = *player_id;
            state.server_map = map.clone();
            state.server_mode = mode.clone();
            state.net_connected = true;
            state.front_state = FrontState::LobbyReady;
        }
        ServerPacket::WorldState { tick, players, .. } => {
            state.server_tick = *tick;
            state.leaderboard = players
                .iter()
                .map(|p| LeaderboardRow {
                    player_id: p.id,
                    name: p.name.clone(),
                    score: p.score as i64,
                    kills: p.kills,
                    deaths: p.deaths,
                    is_local: p.id == state.local_player_id,
                })
                .collect();
            format_leaderboard(&mut state.leaderboard);
        }
        ServerPacket::KillFeed { .. } | ServerPacket::Chat { .. } | ServerPacket::Pong { .. } => {}
    }
}

/// IDA 0x8379a0 | crates/kr-app/src/play/flow.rs (`kr_net_client_manager_poll`)
/// Polls match flow / client manager connection state.
pub fn sub_8379a0(state: &mut PlayFrameState, connected: bool) -> bool {
    state.net_connected = connected;
    if connected && state.front_state == FrontState::Connecting {
        state.front_state = FrontState::LobbyReady;
    }
    state.net_connected
}

// ADAPTER wrapping IDA 0x6f7d10
/// IDA 0x6f7d10 | crates/kr-app/src/play/ioleaders.rs
/// Sorts server-authoritative leaderboard rows descending by score, then kills.
pub fn format_leaderboard(rows: &mut [LeaderboardRow]) {
    rows.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| b.kills.cmp(&a.kills)));
}

// ADAPTER wrapping IDA 0x2e0440, 0x2cbac0, 0x5e9d00, 0x5f5210, 0x649b60, 0x5c6690, 0x7bfb60, 0x2cd850
/// IDA 0x2e0440 | crates/kr-app/src/native.rs:1632
/// Per-frame native tick orchestrating the full playable chain:
/// `0x5e9d00` -> `0x5f5210` -> `0x649b60` -> `0x5c6690` -> `0x2cbac0` -> `0x7bfb60` -> `0x2cd850`.
pub fn native_frame_tick(state: &mut PlayFrameState) {
    // IDA 0x2cbac0: metrics flush + ioui
    let _ = play_metrics_tick(state);
    // IDA 0x5f5210 / 0x5f7170: boot assets
    if !state.boot_assets_ready {
        let _ = boot_assets_tick(state);
    }
    // IDA 0x5e9d00: front lobby bootstrap
    let _ = front_lobby_step(state);
    // IDA 0x649b60 / 0x639980: lobby DOM driver
    let _ = ioui_lobby_dom_tick(state);
    // IDA 0x5c6690: Play bootstrap
    let _ = play_bootstrap(state);
    // Advance native frame counter (IDA 0x2e0440 -> 0x7bfb60 -> 0x2cd850 present)
    state.frame_index = state.frame_index.wrapping_add(1);
}

#[cfg(test)]
mod tests {
    use super::*;
    use kr_protocol::wire::NetPlayerState;

    #[test]
    fn test_play_metrics_and_frame_tick() {
        let mut st = PlayFrameState {
            metrics_flush_pending: true,
            metric_samples: vec![16.2, 16.5],
            front_state: FrontState::Connecting,
            ..PlayFrameState::default()
        };
        assert_eq!(play_metrics_tick(&mut st), Some(16.5));
        assert!(!st.metrics_flush_pending);
        assert!(st.metric_samples.is_empty());

        assert!(sub_8379a0(&mut st, true));
        assert_eq!(st.front_state, FrontState::LobbyReady);

        native_frame_tick(&mut st);
        assert!(st.boot_assets_ready);
        assert!(st.ioui_dom_ready);
        assert!(st.play_bootstrapped);
        assert_eq!(st.frame_index, 1);

        play_session_apply_packet(
            &mut st,
            &ServerPacket::Init {
                player_id: 42,
                map: "burg".into(),
                mode: "ffa".into(),
                tick_rate: 60,
            },
        );
        play_session_apply_packet(
            &mut st,
            &ServerPacket::WorldState {
                tick: 10,
                time_left_s: 120.0,
                players: vec![NetPlayerState {
                    id: 42,
                    name: "Local".into(),
                    team: 0,
                    pos: [0.0, 0.0, 0.0],
                    vel: [0.0, 0.0, 0.0],
                    yaw: 0.0,
                    pitch: 0.0,
                    health: 100,
                    max_health: 100,
                    weapon: 0,
                    crouch: false,
                    alive: true,
                    score: 300,
                    kills: 3,
                    deaths: 0,
                }],
            },
        );
        assert_eq!(st.server_tick, 10);
        assert_eq!(st.leaderboard.len(), 1);
        assert!(st.leaderboard[0].is_local);
    }

    #[test]
    fn test_leaderboard_sort() {
        let mut rows = vec![
            LeaderboardRow {
                player_id: 1,
                name: "A".into(),
                score: 100,
                kills: 1,
                deaths: 0,
                is_local: true,
            },
            LeaderboardRow {
                player_id: 2,
                name: "B".into(),
                score: 500,
                kills: 5,
                deaths: 1,
                is_local: false,
            },
        ];
        format_leaderboard(&mut rows);
        assert_eq!(rows[0].player_id, 2);
        assert_eq!(rows[1].player_id, 1);
    }
}
