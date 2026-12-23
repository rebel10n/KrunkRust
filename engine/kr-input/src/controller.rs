// Clean-room winit keyboard and raw mouse input controller for Krunker.rs.

use kr_entity::world_types::SimInput;
use std::f32::consts::{PI, TAU};
use winit::event::{DeviceEvent, ElementState, MouseButton, WindowEvent};
use winit::keyboard::{KeyCode, PhysicalKey};

const DEFAULT_SENSITIVITY: f32 = 0.0022;
const MAX_PITCH: f32 = 1.52;

/// Tracks live keyboard and mouse state from `winit` events and converts them
/// into fixed-timestep `SimInput` frames for `SimEngine`.
#[derive(Debug, Clone)]
pub struct InputController {
    move_forward: bool,
    move_backward: bool,
    move_left: bool,
    move_right: bool,
    jump: bool,
    crouch: bool,
    shoot: bool,
    aim: bool,
    show_scoreboard: bool,

    // One-shot triggers cleared when consumed.
    pending_reload: bool,
    pending_weapon_slot: Option<u8>,
    pending_cycle_class: bool,
    pending_cycle_map: bool,
    pending_toggle_pause: bool,

    // Edge-detection latches so held keys do not re-trigger one-shot actions.
    key_c_down: bool,
    key_m_down: bool,
    key_r_down: bool,
    key_esc_down: bool,

    yaw: f32,
    pitch: f32,
    sensitivity: f32,
}

impl Default for InputController {
    fn default() -> Self {
        Self::new()
    }
}

impl InputController {
    pub fn new() -> Self {
        Self {
            move_forward: false,
            move_backward: false,
            move_left: false,
            move_right: false,
            jump: false,
            crouch: false,
            shoot: false,
            aim: false,
            show_scoreboard: false,
            pending_reload: false,
            pending_weapon_slot: None,
            pending_cycle_class: false,
            pending_cycle_map: false,
            pending_toggle_pause: false,
            key_c_down: false,
            key_m_down: false,
            key_r_down: false,
            key_esc_down: false,
            yaw: 0.0,
            pitch: 0.0,
            sensitivity: DEFAULT_SENSITIVITY,
        }
    }

    pub fn sensitivity(&self) -> f32 {
        self.sensitivity
    }

    pub fn set_sensitivity(&mut self, sensitivity: f32) {
        if sensitivity.is_finite() && sensitivity > 0.0 {
            self.sensitivity = sensitivity;
        }
    }

    pub fn yaw(&self) -> f32 {
        self.yaw
    }

    pub fn pitch(&self) -> f32 {
        self.pitch
    }

    pub fn set_look(&mut self, yaw: f32, pitch: f32) {
        self.yaw = wrap_angle(yaw);
        self.pitch = pitch.clamp(-MAX_PITCH, MAX_PITCH);
    }

    pub fn show_scoreboard(&self) -> bool {
        self.show_scoreboard
    }

    /// Consume a pending Escape pause-toggle trigger.
    pub fn take_toggle_pause(&mut self) -> bool {
        std::mem::take(&mut self.pending_toggle_pause)
    }

    /// Consume a pending M map-cycle trigger.
    pub fn take_cycle_map(&mut self) -> bool {
        std::mem::take(&mut self.pending_cycle_map)
    }

    /// Release all held movement, firing, and UI keys (e.g. on pause or focus loss).
    pub fn clear_keys(&mut self) {
        self.move_forward = false;
        self.move_backward = false;
        self.move_left = false;
        self.move_right = false;
        self.jump = false;
        self.crouch = false;
        self.shoot = false;
        self.aim = false;
        self.show_scoreboard = false;
        self.key_c_down = false;
        self.key_m_down = false;
        self.key_r_down = false;
        self.key_esc_down = false;
        self.pending_reload = false;
        self.pending_weapon_slot = None;
        self.pending_cycle_class = false;
    }

    pub fn handle_key(&mut self, code: KeyCode, pressed: bool) {
        match code {
            KeyCode::KeyW | KeyCode::ArrowUp => self.move_forward = pressed,
            KeyCode::KeyS | KeyCode::ArrowDown => self.move_backward = pressed,
            KeyCode::KeyA | KeyCode::ArrowLeft => self.move_left = pressed,
            KeyCode::KeyD | KeyCode::ArrowRight => self.move_right = pressed,
            KeyCode::Space => self.jump = pressed,
            KeyCode::ShiftLeft | KeyCode::ShiftRight | KeyCode::ControlLeft => {
                self.crouch = pressed;
            }
            KeyCode::Tab => self.show_scoreboard = pressed,
            KeyCode::KeyR => {
                if pressed && !self.key_r_down {
                    self.pending_reload = true;
                }
                self.key_r_down = pressed;
            }
            KeyCode::KeyC => {
                if pressed && !self.key_c_down {
                    self.pending_cycle_class = true;
                }
                self.key_c_down = pressed;
            }
            KeyCode::KeyM => {
                if pressed && !self.key_m_down {
                    self.pending_cycle_map = true;
                }
                self.key_m_down = pressed;
            }
            KeyCode::Escape => {
                if pressed && !self.key_esc_down {
                    self.pending_toggle_pause = true;
                }
                self.key_esc_down = pressed;
            }
            KeyCode::Digit1 if pressed => self.pending_weapon_slot = Some(0),
            KeyCode::Digit2 if pressed => self.pending_weapon_slot = Some(1),
            KeyCode::Digit3 if pressed => self.pending_weapon_slot = Some(2),
            _ => {}
        }
    }

    pub fn handle_mouse_button(&mut self, button: MouseButton, pressed: bool) {
        match button {
            MouseButton::Left => self.shoot = pressed,
            MouseButton::Right => self.aim = pressed,
            _ => {}
        }
    }

    pub fn handle_mouse_motion(&mut self, dx: f64, dy: f64) {
        if !dx.is_finite() || !dy.is_finite() {
            return;
        }
        // Shipped right-handed Y-up yaw (KrunkNative death_cam_test.c:285): moving mouse right
        // (dx > 0) decreases yaw so (-sin yaw, -cos yaw) turns clockwise from -Z toward +X.
        self.yaw = wrap_angle(self.yaw - (dx as f32) * self.sensitivity);
        self.pitch = (self.pitch - (dy as f32) * self.sensitivity).clamp(-MAX_PITCH, MAX_PITCH);
    }

    /// Process a `winit::event::WindowEvent` for keyboard, mouse buttons, or focus loss.
    pub fn handle_window_event(&mut self, event: &WindowEvent) {
        match event {
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(code) = event.physical_key {
                    let pressed = event.state == ElementState::Pressed;
                    self.handle_key(code, pressed);
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let pressed = *state == ElementState::Pressed;
                self.handle_mouse_button(*button, pressed);
            }
            WindowEvent::Focused(false) => {
                self.clear_keys();
            }
            _ => {}
        }
    }

    /// Process a `winit::event::DeviceEvent` for raw mouse motion.
    pub fn handle_device_event(&mut self, event: &DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta: (dx, dy) } = event {
            self.handle_mouse_motion(*dx, *dy);
        }
    }

    /// Build a `SimInput` snapshot for the current tick and clear one-shot triggers.
    pub fn to_sim_input(&mut self) -> SimInput {
        let forward = (self.move_forward as i32 - self.move_backward as i32) as f32;
        let right = (self.move_right as i32 - self.move_left as i32) as f32;

        let input = SimInput {
            forward,
            right,
            yaw: self.yaw,
            pitch: self.pitch,
            jump: self.jump,
            crouch: self.crouch,
            shoot: self.shoot,
            aim: self.aim,
            reload: self.pending_reload,
            weapon_slot: self.pending_weapon_slot,
            cycle_class: self.pending_cycle_class,
        };

        self.pending_reload = false;
        self.pending_weapon_slot = None;
        self.pending_cycle_class = false;

        input
    }
}

fn wrap_angle(mut angle: f32) -> f32 {
    while angle > PI {
        angle -= TAU;
    }
    while angle < -PI {
        angle += TAU;
    }
    angle
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn movement_and_combat_keys_map_to_sim_input() {
        let mut ctrl = InputController::new();
        ctrl.handle_key(KeyCode::KeyW, true);
        ctrl.handle_key(KeyCode::KeyD, true);
        ctrl.handle_key(KeyCode::Space, true);
        ctrl.handle_key(KeyCode::ShiftLeft, true);
        ctrl.handle_mouse_button(MouseButton::Left, true);
        ctrl.handle_mouse_button(MouseButton::Right, true);
        ctrl.handle_key(KeyCode::Tab, true);

        assert!(ctrl.show_scoreboard());

        let sim = ctrl.to_sim_input();
        assert_eq!(sim.forward, 1.0);
        assert_eq!(sim.right, 1.0);
        assert!(sim.jump);
        assert!(sim.crouch);
        assert!(sim.shoot);
        assert!(sim.aim);

        // Arrow keys and ControlLeft also map cleanly.
        ctrl.clear_keys();
        ctrl.handle_key(KeyCode::ArrowDown, true);
        ctrl.handle_key(KeyCode::ArrowLeft, true);
        ctrl.handle_key(KeyCode::ControlLeft, true);
        let sim2 = ctrl.to_sim_input();
        assert_eq!(sim2.forward, -1.0);
        assert_eq!(sim2.right, -1.0);
        assert!(sim2.crouch);
        assert!(!ctrl.show_scoreboard());
    }

    #[test]
    fn one_shot_triggers_clear_after_consumption() {
        let mut ctrl = InputController::new();
        ctrl.handle_key(KeyCode::KeyR, true);
        ctrl.handle_key(KeyCode::Digit2, true);
        ctrl.handle_key(KeyCode::KeyC, true);
        ctrl.handle_key(KeyCode::KeyM, true);
        ctrl.handle_key(KeyCode::Escape, true);

        assert!(ctrl.take_cycle_map());
        assert!(!ctrl.take_cycle_map());
        assert!(ctrl.take_toggle_pause());
        assert!(!ctrl.take_toggle_pause());

        let first = ctrl.to_sim_input();
        assert!(first.reload);
        assert_eq!(first.weapon_slot, Some(1));
        assert!(first.cycle_class);

        let second = ctrl.to_sim_input();
        assert!(!second.reload);
        assert_eq!(second.weapon_slot, None);
        assert!(!second.cycle_class);

        // Releasing and pressing Digit3 selects knife slot 2.
        ctrl.handle_key(KeyCode::Digit3, true);
        let third = ctrl.to_sim_input();
        assert_eq!(third.weapon_slot, Some(2));
    }

    #[test]
    fn mouse_motion_updates_yaw_and_clamps_pitch() {
        let mut ctrl = InputController::new();
        ctrl.set_sensitivity(0.01);
        ctrl.handle_device_event(&DeviceEvent::MouseMotion {
            delta: (50.0, -25.0),
        });
        assert!((ctrl.yaw() - (-0.5)).abs() < 1e-5);
        assert!((ctrl.pitch() - 0.25).abs() < 1e-5);

        ctrl.handle_device_event(&DeviceEvent::MouseMotion {
            delta: (0.0, -5000.0),
        });
        assert_eq!(ctrl.pitch(), MAX_PITCH);

        ctrl.handle_device_event(&DeviceEvent::MouseMotion {
            delta: (0.0, 5000.0),
        });
        assert_eq!(ctrl.pitch(), -MAX_PITCH);
    }
}
