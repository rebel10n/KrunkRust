//! Native Rust auto bunnyhop (bhop) module for KrunkRust.
//!
//! Hook points verified in the KrunkRust workspace (2026-12-24):
//! - Input capture: `engine/kr-input/src/controller.rs:124-169` (`InputController::handle_key`)
//!   and `engine/kr-input/src/controller.rs:221-243` (`InputController::to_sim_input`).
//! - Shared per-tick input frame: `engine/kr-entity/src/world_types.rs:116-135` (`SimInput`).
//! - Ground state and jump impulse: `engine/kr-sim/src/real_physics.rs:91` (`RealPlayerState.on_ground`),
//!   `engine/kr-sim/src/real_physics.rs:886-976` (`SimEngine::step`, jump check at line 951:
//!   `if local_input.jump && p.on_ground`), and `engine/kr-sim/src/game/procinputs.rs:34-40`
//!   (`proc_inputs_step`).
//! - Tick loop and network dispatch: `engine/kr-app/src/app.rs:1582-1603`
//!   (`InteractiveApp::step_and_render` in `AppScreen::Playing`), which feeds the same
//!   `SimInput` into `self.sim.step(FIXED_DT, &sim_input)` and `self.sync_network(&sim_input)`
//!   (`engine/kr-app/src/app.rs:1509`) / `self.sync_live(&sim_input)` (`engine/kr-app/src/app.rs:1228`).
//! - Safety gates: `EntitySnapshot.alive` (`engine/kr-entity/src/world_types.rs:55`),
//!   `RealPlayerState.alive` (`engine/kr-sim/src/real_physics.rs:101`),
//!   `AppScreen` (`engine/kr-app/src/app.rs:708-711`), `InteractiveApp.console_active`
//!   (`engine/kr-app/src/app.rs:892`), and `UserInfo.spectate` (`engine/kr-app/src/live_join.rs:44`).
//! - Settings storage: `BhopConfig` in this file mirrors `ModConfig.bhop_key` (default `"KeyB"`)
//!   in `engine/kr-console/src/mods.rs:209-236`. Persistent user settings belong under
//!   `kr-console::mods::ModConfig` or `<config_dir>/krunkrust/bhop.toml`.
//!
//! Because this module only computes the normal per-tick `SimInput.jump` and `SimInput.right`
//! fields before `SimEngine::step` and `sync_network`, the server receives the same input
//! frame a human player sends, with no extra packets and no netcode modifications.

/// Default toggle key matching `ModConfig::default().bhop_key` in `engine/kr-console/src/mods.rs:226`.
pub const DEFAULT_BHOP_TOGGLE_KEY: &str = "KeyB";

/// Documented config location for persistence outside runtime `ModConfig`.
pub const BHOP_CONFIG_LOCATION: &str = "kr-console::mods::ModConfig (runtime) / bhop.toml";

/// Trigger behavior for auto bunnyhop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BhopTriggerMode {
    /// Hold the jump key to hop automatically on each landing frame.
    #[default]
    HoldToHop,
    /// Press jump once in midair (or on the ground) to queue a single hop on the next landing frame.
    PressToHop,
}

impl BhopTriggerMode {
    /// Toggle between `HoldToHop` and `PressToHop`.
    pub fn toggle(self) -> Self {
        match self {
            Self::HoldToHop => Self::PressToHop,
            Self::PressToHop => Self::HoldToHop,
        }
    }

    /// Parse a mode token from console or config text.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "hold" | "hold_to_hop" | "always" => Some(Self::HoldToHop),
            "press" | "press_to_hop" | "tap" | "queue" => Some(Self::PressToHop),
            _ => None,
        }
    }

    /// Short canonical name for settings UI and console output.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::HoldToHop => "hold",
            Self::PressToHop => "press",
        }
    }
}

/// Configuration for the native auto bunnyhop module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BhopConfig {
    /// Master enable switch for auto bunnyhop.
    pub enabled: bool,
    /// Whether holding jump repeats hops or pressing jump queues the next landing hop.
    pub mode: BhopTriggerMode,
    /// Web `KeyboardEvent.code` string used to toggle `enabled` (default `"KeyB"`).
    pub toggle_key: String,
    /// Keep A/D strafe direction intact across landing frames, resolving A+D overlap cleanly.
    pub preserve_strafe: bool,
}

impl Default for BhopConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            mode: BhopTriggerMode::HoldToHop,
            toggle_key: DEFAULT_BHOP_TOGGLE_KEY.to_string(),
            preserve_strafe: true,
        }
    }
}

impl BhopConfig {
    /// Flip `enabled` and return the new state.
    pub fn toggle_enabled(&mut self) -> bool {
        self.enabled = !self.enabled;
        self.enabled
    }

    /// Switch between `HoldToHop` and `PressToHop` and return the new mode.
    pub fn cycle_mode(&mut self) -> BhopTriggerMode {
        self.mode = self.mode.toggle();
        self.mode
    }

    /// Check whether a DOM `KeyboardEvent.code` matches the configured toggle key.
    pub fn matches_toggle_key(&self, dom_code: &str) -> bool {
        let bound = self.toggle_key.trim();
        !bound.is_empty() && bound.eq_ignore_ascii_case(dom_code.trim())
    }
}

/// Safety gate snapshot collected from client and simulation state on each tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BhopGate {
    /// True while the local player is alive (`EntitySnapshot.alive` / `RealPlayerState.alive`).
    pub alive: bool,
    /// True when a menu, pause screen, lobby, or active console input owns keyboard focus.
    pub in_menu: bool,
    /// True when spectator mode is active (`live_join::UserInfo.spectate`).
    pub spectating: bool,
    /// True when a cutscene or scripted camera sequence is running.
    pub in_cutscene: bool,
}

impl Default for BhopGate {
    fn default() -> Self {
        Self {
            alive: true,
            in_menu: false,
            spectating: false,
            in_cutscene: false,
        }
    }
}

impl BhopGate {
    /// Returns true only when active gameplay allows movement and jump inputs.
    pub fn allows_bhop(self) -> bool {
        self.alive && !self.in_menu && !self.spectating && !self.in_cutscene
    }
}

/// Active horizontal strafe direction (A = Left, D = Right).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StrafeDirection {
    #[default]
    None,
    Left,
    Right,
}

impl StrafeDirection {
    /// Convert to `SimInput.right` (`-1.0` for left, `+1.0` for right, `0.0` for neutral).
    pub fn as_right_axis(self) -> f32 {
        match self {
            Self::None => 0.0,
            Self::Left => -1.0,
            Self::Right => 1.0,
        }
    }
}

/// Per-tick inputs sampled from `InputController` and `SimEngine` before stepping physics.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BhopFrameInput {
    /// Authoritative ground contact flag (`RealPlayerState.on_ground`).
    pub grounded: bool,
    /// Raw jump key state from `InputController` (`Space`).
    pub jump_held: bool,
    /// Optional explicit rising-edge jump press for this tick.
    pub jump_pressed: bool,
    /// Raw left strafe key state (`KeyA` / `ArrowLeft`).
    pub move_left: bool,
    /// Raw right strafe key state (`KeyD` / `ArrowRight`).
    pub move_right: bool,
    /// Raw forward axis from `SimInput.forward` (`-1.0..=1.0`).
    pub forward: f32,
    /// Current gameplay safety gate.
    pub gate: BhopGate,
}

/// Per-tick decision output applied directly to `SimInput` before `SimEngine::step`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BhopFrameOutput {
    /// Value to assign to `SimInput.jump` for this tick.
    pub jump: bool,
    /// Value to assign to `SimInput.right` for this tick.
    pub right: f32,
    /// True when the player transitioned from airborne to grounded on this tick.
    pub landed_this_frame: bool,
    /// True when bhop was enabled and allowed by `BhopGate` on this tick.
    pub active: bool,
}

/// Pure jump decision result returned by [`decide_bhop_jump`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JumpDecision {
    /// Whether `SimInput.jump` should be `true` on this tick.
    pub should_jump: bool,
    /// Updated `PressToHop` queue latch for the next tick.
    pub next_queued_hop: bool,
    /// Updated grounded-emission latch preventing continuous synthetic jump holds.
    pub next_emitted_while_grounded: bool,
    /// True when the player landed on this tick (`grounded && !prev_grounded`).
    pub landed_this_frame: bool,
}

/// Pure helper that decides whether to jump on a single fixed-timestep tick.
///
/// Design invariants:
/// - Never fires while `!gate.allows_bhop()` (dead, menu, spectating, cutscene).
/// - When `!enabled`, passes the raw human `jump_held` through unchanged.
/// - Never holds `jump` internally while airborne; `SimInput.jump` is emitted only on a
///   grounded frame so the server sees the same single-tick rising edge a human produces.
/// - On a landing frame (`grounded && !prev_grounded`), triggers immediately if `HoldToHop`
///   has `jump_held || jump_pressed` or if `PressToHop` has `queued_hop || jump_pressed`.
#[allow(clippy::too_many_arguments)]
pub fn decide_bhop_jump(
    enabled: bool,
    mode: BhopTriggerMode,
    gate: BhopGate,
    grounded: bool,
    prev_grounded: bool,
    jump_held: bool,
    jump_pressed: bool,
    queued_hop: bool,
    emitted_while_grounded: bool,
) -> JumpDecision {
    let landed_this_frame = grounded && !prev_grounded;

    if !gate.allows_bhop() {
        return JumpDecision {
            should_jump: false,
            next_queued_hop: false,
            next_emitted_while_grounded: false,
            landed_this_frame,
        };
    }

    if !enabled {
        return JumpDecision {
            should_jump: jump_held,
            next_queued_hop: false,
            next_emitted_while_grounded: false,
            landed_this_frame,
        };
    }

    if !grounded {
        // Keep jump false in midair so we never hold jump across air ticks.
        let next_queued = match mode {
            BhopTriggerMode::HoldToHop => false,
            BhopTriggerMode::PressToHop => queued_hop || jump_pressed,
        };
        return JumpDecision {
            should_jump: false,
            next_queued_hop: next_queued,
            next_emitted_while_grounded: false,
            landed_this_frame: false,
        };
    }

    // Grounded frame: landing resets the grounded-emission latch so the hop fires on frame 0.
    let can_emit = if landed_this_frame {
        true
    } else if !jump_held && !jump_pressed && !queued_hop {
        false
    } else {
        !emitted_while_grounded || jump_pressed
    };

    let wants_jump = match mode {
        BhopTriggerMode::HoldToHop => jump_held || jump_pressed,
        BhopTriggerMode::PressToHop => jump_pressed || queued_hop,
    };

    let should_jump = can_emit && wants_jump;
    let next_emitted = if should_jump {
        true
    } else if !jump_held {
        // Releasing jump on the ground re-arms a fresh grounded press.
        false
    } else {
        emitted_while_grounded
    };

    JumpDecision {
        should_jump,
        next_queued_hop: false,
        next_emitted_while_grounded: next_emitted,
        landed_this_frame,
    }
}

/// Pure helper that computes `SimInput.right` while preserving A/D strafe direction.
///
/// When both A and D are briefly held together during a strafe switch across a landing
/// frame, naive `right - left` cancels to `0.0` and kills air/landing momentum. When
/// `preserve_strafe` is enabled, overlapping keys resolve to the newly pressed opposite
/// direction so the strafe continues cleanly across the jump.
pub fn resolve_strafe(
    move_left: bool,
    move_right: bool,
    last_strafe: StrafeDirection,
    preserve_strafe: bool,
) -> (f32, StrafeDirection) {
    match (move_left, move_right) {
        (true, false) => (-1.0, StrafeDirection::Left),
        (false, true) => (1.0, StrafeDirection::Right),
        (false, false) => (0.0, StrafeDirection::None),
        (true, true) => {
            if !preserve_strafe {
                return (0.0, StrafeDirection::None);
            }
            // Prefer the newly pressed key when switching A -> D or D -> A while overlapping.
            match last_strafe {
                StrafeDirection::Left => (1.0, StrafeDirection::Right),
                StrafeDirection::Right => (-1.0, StrafeDirection::Left),
                StrafeDirection::None => (0.0, StrafeDirection::None),
            }
        }
    }
}

/// Stateful per-tick controller wiring `BhopConfig` into `InteractiveApp::step_and_render`.
#[derive(Debug, Clone)]
pub struct BhopController {
    pub config: BhopConfig,
    prev_grounded: bool,
    prev_jump_held: bool,
    queued_hop: bool,
    emitted_while_grounded: bool,
    last_strafe: StrafeDirection,
    hop_count: u64,
}

impl Default for BhopController {
    fn default() -> Self {
        Self::new(BhopConfig::default())
    }
}

impl BhopController {
    pub fn new(config: BhopConfig) -> Self {
        Self {
            config,
            prev_grounded: false,
            prev_jump_held: false,
            queued_hop: false,
            emitted_while_grounded: false,
            last_strafe: StrafeDirection::None,
            hop_count: 0,
        }
    }

    /// Clear transient latches (call on respawn, map change, pause, or disable).
    pub fn reset(&mut self) {
        self.queued_hop = false;
        self.emitted_while_grounded = false;
        self.last_strafe = StrafeDirection::None;
    }

    /// Total auto-hops emitted since construction.
    pub fn hop_count(&self) -> u64 {
        self.hop_count
    }

    /// True when a `PressToHop` jump is queued for the next landing frame.
    pub fn has_queued_hop(&self) -> bool {
        self.queued_hop
    }

    /// Process a non-repeat key press (`KeyboardEvent.code`).
    /// Returns `Some(new_enabled_state)` when the toggle key was consumed.
    pub fn handle_key_press(&mut self, dom_code: &str, typing_or_menu: bool) -> Option<bool> {
        if typing_or_menu || !self.config.matches_toggle_key(dom_code) {
            return None;
        }
        let enabled = self.config.toggle_enabled();
        if !enabled {
            self.reset();
        }
        Some(enabled)
    }

    /// Advance one fixed-timestep tick and return the `SimInput` jump and strafe values.
    pub fn step(&mut self, frame: &BhopFrameInput) -> BhopFrameOutput {
        let jump_pressed = frame.jump_pressed || (frame.jump_held && !self.prev_jump_held);

        if !frame.gate.allows_bhop() {
            let landed_this_frame = frame.grounded && !self.prev_grounded;
            self.reset();
            self.prev_grounded = frame.grounded;
            self.prev_jump_held = frame.jump_held;
            return BhopFrameOutput {
                jump: false,
                right: 0.0,
                landed_this_frame,
                active: false,
            };
        }

        let decision = decide_bhop_jump(
            self.config.enabled,
            self.config.mode,
            frame.gate,
            frame.grounded,
            self.prev_grounded,
            frame.jump_held,
            jump_pressed,
            self.queued_hop,
            self.emitted_while_grounded,
        );

        let (right, next_strafe) = resolve_strafe(
            frame.move_left,
            frame.move_right,
            self.last_strafe,
            self.config.enabled && self.config.preserve_strafe,
        );

        if self.config.enabled && decision.should_jump {
            self.hop_count = self.hop_count.saturating_add(1);
        }

        self.prev_grounded = frame.grounded;
        self.prev_jump_held = frame.jump_held;
        self.queued_hop = decision.next_queued_hop;
        self.emitted_while_grounded = decision.next_emitted_while_grounded;
        self.last_strafe = next_strafe;

        BhopFrameOutput {
            jump: decision.should_jump,
            right,
            landed_this_frame: decision.landed_this_frame,
            active: self.config.enabled,
        }
    }

    /// Mutate `SimInput.jump` and `SimInput.right` in place right before `SimEngine::step`
    /// and `sync_network` so both local prediction and the server see the identical input.
    #[allow(clippy::too_many_arguments)]
    pub fn apply_to_sim_input(
        &mut self,
        grounded: bool,
        gate: BhopGate,
        move_left: bool,
        move_right: bool,
        forward: f32,
        sim_jump: &mut bool,
        sim_right: &mut f32,
    ) -> BhopFrameOutput {
        let frame = BhopFrameInput {
            grounded,
            jump_held: *sim_jump,
            jump_pressed: false,
            move_left,
            move_right,
            forward,
            gate,
        };
        let out = self.step(&frame);
        *sim_jump = out.jump;
        *sim_right = out.right;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn playing_gate() -> BhopGate {
        BhopGate {
            alive: true,
            in_menu: false,
            spectating: false,
            in_cutscene: false,
        }
    }

    #[test]
    fn hold_mode_jumps_on_landing_frame_and_never_holds_jump_in_air() {
        let mut bhop = BhopController::new(BhopConfig {
            enabled: true,
            mode: BhopTriggerMode::HoldToHop,
            ..BhopConfig::default()
        });

        // Grounded tick 0: player starts holding Space -> emits single jump.
        let out0 = bhop.step(&BhopFrameInput {
            grounded: true,
            jump_held: true,
            jump_pressed: true,
            move_left: false,
            move_right: false,
            forward: 1.0,
            gate: playing_gate(),
        });
        assert!(out0.jump);
        assert!(out0.active);

        // Airborne ticks while still holding Space: jump must stay false (no internal hold).
        for _ in 0..5 {
            let air = bhop.step(&BhopFrameInput {
                grounded: false,
                jump_held: true,
                jump_pressed: false,
                move_left: false,
                move_right: false,
                forward: 1.0,
                gate: playing_gate(),
            });
            assert!(!air.jump);
            assert!(!air.landed_this_frame);
        }

        // Landing frame while Space is still held: fires immediately.
        let land = bhop.step(&BhopFrameInput {
            grounded: true,
            jump_held: true,
            jump_pressed: false,
            move_left: false,
            move_right: false,
            forward: 1.0,
            gate: playing_gate(),
        });
        assert!(land.landed_this_frame);
        assert!(land.jump);
        assert_eq!(bhop.hop_count(), 2);

        // If physics keeps the player grounded for an extra tick while Space stays held,
        // do not mash or hold jump on consecutive grounded ticks.
        let stuck = bhop.step(&BhopFrameInput {
            grounded: true,
            jump_held: true,
            jump_pressed: false,
            move_left: false,
            move_right: false,
            forward: 1.0,
            gate: playing_gate(),
        });
        assert!(!stuck.jump);
    }

    #[test]
    fn press_mode_queues_air_tap_and_fires_once_on_landing() {
        let mut bhop = BhopController::new(BhopConfig {
            enabled: true,
            mode: BhopTriggerMode::PressToHop,
            ..BhopConfig::default()
        });

        // Airborne without pressing jump.
        let air0 = bhop.step(&BhopFrameInput {
            grounded: false,
            jump_held: false,
            jump_pressed: false,
            move_left: false,
            move_right: false,
            forward: 1.0,
            gate: playing_gate(),
        });
        assert!(!air0.jump);
        assert!(!bhop.has_queued_hop());

        // Tap Space once in midair, then release before landing.
        let air_tap = bhop.step(&BhopFrameInput {
            grounded: false,
            jump_held: true,
            jump_pressed: true,
            move_left: false,
            move_right: false,
            forward: 1.0,
            gate: playing_gate(),
        });
        assert!(!air_tap.jump);
        assert!(bhop.has_queued_hop());

        let air_release = bhop.step(&BhopFrameInput {
            grounded: false,
            jump_held: false,
            jump_pressed: false,
            move_left: false,
            move_right: false,
            forward: 1.0,
            gate: playing_gate(),
        });
        assert!(!air_release.jump);
        assert!(bhop.has_queued_hop());

        // Landing consumes the queued hop and jumps on frame 0 of ground contact.
        let land = bhop.step(&BhopFrameInput {
            grounded: true,
            jump_held: false,
            jump_pressed: false,
            move_left: false,
            move_right: false,
            forward: 1.0,
            gate: playing_gate(),
        });
        assert!(land.landed_this_frame);
        assert!(land.jump);
        assert!(!bhop.has_queued_hop());
        assert_eq!(bhop.hop_count(), 1);

        // Next landing without another press does not auto-jump.
        let _ = bhop.step(&BhopFrameInput {
            grounded: false,
            jump_held: false,
            jump_pressed: false,
            move_left: false,
            move_right: false,
            forward: 1.0,
            gate: playing_gate(),
        });
        let land2 = bhop.step(&BhopFrameInput {
            grounded: true,
            jump_held: false,
            jump_pressed: false,
            move_left: false,
            move_right: false,
            forward: 1.0,
            gate: playing_gate(),
        });
        assert!(land2.landed_this_frame);
        assert!(!land2.jump);
    }

    #[test]
    fn strafe_preservation_keeps_held_key_and_resolves_overlap_on_landing() {
        let mut bhop = BhopController::new(BhopConfig {
            enabled: true,
            mode: BhopTriggerMode::HoldToHop,
            preserve_strafe: true,
            ..BhopConfig::default()
        });

        // Airborne holding A (left strafe).
        let air_left = bhop.step(&BhopFrameInput {
            grounded: false,
            jump_held: true,
            jump_pressed: false,
            move_left: true,
            move_right: false,
            forward: 1.0,
            gate: playing_gate(),
        });
        assert_eq!(air_left.right, -1.0);
        assert!(!air_left.jump);

        // Landing while still holding A: both jump and -1.0 strafe survive intact.
        let land_left = bhop.step(&BhopFrameInput {
            grounded: true,
            jump_held: true,
            jump_pressed: false,
            move_left: true,
            move_right: false,
            forward: 1.0,
            gate: playing_gate(),
        });
        assert!(land_left.jump);
        assert_eq!(land_left.right, -1.0);

        // Airborne again, then switching A -> D with brief overlap on landing:
        // preserve_strafe resolves overlap to the newly pressed Right (+1.0) instead of 0.0.
        let _ = bhop.step(&BhopFrameInput {
            grounded: false,
            jump_held: true,
            jump_pressed: false,
            move_left: true,
            move_right: false,
            forward: 1.0,
            gate: playing_gate(),
        });
        let land_switch = bhop.step(&BhopFrameInput {
            grounded: true,
            jump_held: true,
            jump_pressed: false,
            move_left: true,
            move_right: true,
            forward: 1.0,
            gate: playing_gate(),
        });
        assert!(land_switch.jump);
        assert_eq!(land_switch.right, 1.0);

        // Without preserve_strafe, simultaneous A+D cancels to 0.0.
        assert_eq!(
            resolve_strafe(true, true, StrafeDirection::Left, false),
            (0.0, StrafeDirection::None)
        );
    }

    #[test]
    fn safety_gates_block_bhop_when_dead_in_menu_spectating_or_cutscene() {
        let blocked_gates = [
            BhopGate {
                alive: false,
                ..playing_gate()
            },
            BhopGate {
                in_menu: true,
                ..playing_gate()
            },
            BhopGate {
                spectating: true,
                ..playing_gate()
            },
            BhopGate {
                in_cutscene: true,
                ..playing_gate()
            },
        ];

        for gate in blocked_gates {
            assert!(!gate.allows_bhop());
            let mut bhop = BhopController::new(BhopConfig {
                enabled: true,
                mode: BhopTriggerMode::PressToHop,
                ..BhopConfig::default()
            });

            // Queue a hop in air while alive, then trigger the safety gate on landing.
            let _ = bhop.step(&BhopFrameInput {
                grounded: false,
                jump_held: true,
                jump_pressed: true,
                move_left: true,
                move_right: false,
                forward: 1.0,
                gate: playing_gate(),
            });
            assert!(bhop.has_queued_hop());

            let blocked = bhop.step(&BhopFrameInput {
                grounded: true,
                jump_held: true,
                jump_pressed: true,
                move_left: true,
                move_right: false,
                forward: 1.0,
                gate,
            });
            assert!(!blocked.jump);
            assert_eq!(blocked.right, 0.0);
            assert!(!blocked.active);
            assert!(!bhop.has_queued_hop());
            assert_eq!(bhop.hop_count(), 0);
        }
    }

    #[test]
    fn disabled_mode_passes_raw_human_jump_and_toggle_key_works() {
        let mut bhop = BhopController::default();
        assert!(!bhop.config.enabled);
        assert_eq!(bhop.config.toggle_key, "KeyB");

        // While disabled, raw jump passes through without bhop intervention.
        let mut sim_jump = true;
        let mut sim_right = 0.0;
        let out = bhop.apply_to_sim_input(
            true,
            playing_gate(),
            false,
            true,
            1.0,
            &mut sim_jump,
            &mut sim_right,
        );
        assert!(sim_jump);
        assert_eq!(sim_right, 1.0);
        assert!(!out.active);
        assert_eq!(bhop.hop_count(), 0);

        // Typing in console ignores toggle key.
        assert_eq!(bhop.handle_key_press("KeyB", true), None);
        assert!(!bhop.config.enabled);

        // Pressing KeyB in gameplay toggles enabled on, then off.
        assert_eq!(bhop.handle_key_press("keyb", false), Some(true));
        assert!(bhop.config.enabled);
        assert_eq!(bhop.handle_key_press("KeyB", false), Some(false));
        assert!(!bhop.config.enabled);
    }

    #[test]
    fn pure_decide_bhop_jump_helper_covers_grounded_and_air_edges() {
        let gate = playing_gate();

        // Landing edge with HoldToHop + held jump -> jump.
        let d1 = decide_bhop_jump(
            true,
            BhopTriggerMode::HoldToHop,
            gate,
            true,
            false,
            true,
            false,
            false,
            false,
        );
        assert!(d1.should_jump);
        assert!(d1.landed_this_frame);
        assert!(d1.next_emitted_while_grounded);

        // Airborne with HoldToHop + held jump -> never jump.
        let d2 = decide_bhop_jump(
            true,
            BhopTriggerMode::HoldToHop,
            gate,
            false,
            true,
            true,
            false,
            false,
            false,
        );
        assert!(!d2.should_jump);
        assert!(!d2.next_queued_hop);

        // Airborne with PressToHop + jump_pressed -> queues hop, does not jump in air.
        let d3 = decide_bhop_jump(
            true,
            BhopTriggerMode::PressToHop,
            gate,
            false,
            false,
            true,
            true,
            false,
            false,
        );
        assert!(!d3.should_jump);
        assert!(d3.next_queued_hop);

        // Landing with PressToHop + queued_hop -> jumps and clears queue.
        let d4 = decide_bhop_jump(
            true,
            BhopTriggerMode::PressToHop,
            gate,
            true,
            false,
            false,
            false,
            true,
            false,
        );
        assert!(d4.should_jump);
        assert!(!d4.next_queued_hop);
        assert!(d4.landed_this_frame);
    }
}
