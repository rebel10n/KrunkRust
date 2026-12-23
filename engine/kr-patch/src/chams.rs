//! Zero-allocation player chams material and depth-override engine.
//!
//! Designed for both native desktop renderers (wgpu / OpenGL / Vulkan) and
//! `wasm32-unknown-unknown` builds. Hot-path evaluation (`apply_player_material`)
//! performs pure stack arithmetic with zero heap allocations.

use serde::{Deserialize, Serialize};

/// Stencil reference value matching Sketch's WebGL twin-mesh stencil pass.
pub const DEFAULT_CHAMS_STENCIL_REF: u8 = 0x7F;

/// Visual rendering mode for player chams.
#[repr(u8)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ChamsMode {
    /// Flat unlit solid color fill.
    Solid = 0,
    /// Wireframe mesh overlay.
    Wireframe = 1,
    /// Emissive / additive glow appearance.
    Glow = 2,
    /// Time-cycled HSV rainbow color.
    Rainbow = 3,
    /// Distinct enemy/team colors with occluded wall-darkness tinting.
    #[default]
    TeamEnemy = 4,
}

impl ChamsMode {
    /// Parse a mode string (case-insensitive) without heap allocation.
    pub fn parse_str(value: &str) -> Option<Self> {
        if value.eq_ignore_ascii_case("solid") {
            Some(Self::Solid)
        } else if value.eq_ignore_ascii_case("wireframe") {
            Some(Self::Wireframe)
        } else if value.eq_ignore_ascii_case("glow") {
            Some(Self::Glow)
        } else if value.eq_ignore_ascii_case("rainbow") {
            Some(Self::Rainbow)
        } else if value.eq_ignore_ascii_case("teamenemy")
            || value.eq_ignore_ascii_case("team_enemy")
            || value.eq_ignore_ascii_case("team-enemy")
        {
            Some(Self::TeamEnemy)
        } else {
            None
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Solid => "solid",
            Self::Wireframe => "wireframe",
            Self::Glow => "glow",
            Self::Rainbow => "rainbow",
            Self::TeamEnemy => "teamEnemy",
        }
    }
}

/// Configuration for the native chams pass.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChamsConfig {
    /// Master enable switch. When false, `apply_player_material` returns inactive immediately.
    pub enabled: bool,
    /// Disable depth testing and depth writes so players render through walls.
    pub wallhack_depth_override: bool,
    /// Force wireframe polygon mode regardless of `mode`.
    pub wireframe: bool,
    /// Shading and color selection mode.
    pub mode: ChamsMode,
    /// Enemy RGBA color in normalized `[0.0, 1.0]` space.
    pub enemy_color_rgba: [f32; 4],
    /// Teammate RGBA color in normalized `[0.0, 1.0]` space.
    pub team_color_rgba: [f32; 4],
    /// Visible player RGBA color (used in `Solid` / `Wireframe` / `Glow` modes).
    pub visible_color_rgba: [f32; 4],
    /// Occluded (behind-wall) player RGBA color.
    pub hidden_color_rgba: [f32; 4],
    /// Master opacity multiplier in `[0.0, 1.0]`.
    pub opacity: f32,
    /// Darkness multiplier applied to occluded colors in `TeamEnemy` mode (Sketch `espWallDarkness`).
    pub wall_darkness: f32,
    /// Override enemy color with animated rainbow (Sketch `espRainbowEnemy`).
    pub rainbow_enemy: bool,
    /// Override teammate color with animated rainbow (Sketch `espRainbowFriendly`).
    pub rainbow_friendly: bool,
    /// Rainbow hue rotation speed in cycles per second.
    pub rainbow_speed: f32,
}

impl Default for ChamsConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            wallhack_depth_override: true,
            wireframe: false,
            mode: ChamsMode::TeamEnemy,
            enemy_color_rgba: [1.0, 0.0, 0.0, 1.0],
            team_color_rgba: [0.0, 1.0, 0.0, 1.0],
            visible_color_rgba: [1.0, 0.25, 0.25, 1.0],
            hidden_color_rgba: [0.7, 0.1, 0.1, 1.0],
            opacity: 0.6,
            wall_darkness: 0.7,
            rainbow_enemy: false,
            rainbow_friendly: false,
            rainbow_speed: 0.25,
        }
    }
}

/// Resolved per-player render flags returned by `ChamsPass::apply_player_material`.
///
/// `#[repr(C)]` so native renderers, C/Rust plugins, and WASM callers share the same layout.
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ChamsMaterialState {
    /// Non-zero when chams should override the player's default material.
    pub active: u8,
    /// `1` = normal depth test enabled, `0` = render through walls.
    pub depth_test: u8,
    /// `1` = write to depth buffer, `0` = skip depth write.
    pub depth_write: u8,
    /// `1` = draw wireframe polygon lines.
    pub wireframe: u8,
    /// `1` = emissive / glow shading flag.
    pub emissive_glow: u8,
    /// `1` = disable backface culling (required on WebGPU twin passes).
    pub double_sided: u8,
    /// Stencil reference byte for WebGL/native stencil deduplication.
    pub stencil_ref: u8,
    pub _pad: u8,
    /// Final RGBA tint in normalized `[0.0, 1.0]` space.
    pub color_rgba: [f32; 4],
    /// Final clamped opacity in `[0.0, 1.0]`.
    pub opacity: f32,
}

impl ChamsMaterialState {
    /// Inactive passthrough state (default engine rendering).
    pub const fn inactive() -> Self {
        Self {
            active: 0,
            depth_test: 1,
            depth_write: 1,
            wireframe: 0,
            emissive_glow: 0,
            double_sided: 0,
            stencil_ref: 0,
            _pad: 0,
            color_rgba: [1.0, 1.0, 1.0, 1.0],
            opacity: 1.0,
        }
    }

    #[inline]
    pub const fn is_active(&self) -> bool {
        self.active != 0
    }
}

impl Default for ChamsMaterialState {
    fn default() -> Self {
        Self::inactive()
    }
}

/// Stateful chams evaluator with zero hot-path allocations.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct ChamsPass {
    pub config: ChamsConfig,
}

impl ChamsPass {
    pub const fn new(config: ChamsConfig) -> Self {
        Self { config }
    }

    #[inline]
    pub fn set_config(&mut self, config: ChamsConfig) {
        self.config = config;
    }

    #[inline]
    pub const fn config(&self) -> &ChamsConfig {
        &self.config
    }

    /// Evaluate exact render flags and color for a player mesh with zero heap allocations.
    #[inline]
    pub fn apply_player_material(
        &self,
        is_enemy: bool,
        is_visible: bool,
        is_local: bool,
        time_sec: f32,
    ) -> ChamsMaterialState {
        if !self.config.enabled || is_local {
            return ChamsMaterialState::inactive();
        }

        let opacity = self.config.opacity.clamp(0.0, 1.0);
        let wall_darkness = self.config.wall_darkness.clamp(0.0, 1.0);
        let hue_deg = (time_sec * self.config.rainbow_speed * 360.0).rem_euclid(360.0);

        let mut base_color = match self.config.mode {
            ChamsMode::Rainbow => hsv_to_rgba(hue_deg, 1.0, 1.0, 1.0),
            ChamsMode::TeamEnemy => {
                let use_rainbow = if is_enemy {
                    self.config.rainbow_enemy
                } else {
                    self.config.rainbow_friendly
                };
                if use_rainbow {
                    hsv_to_rgba(hue_deg, 1.0, 1.0, 1.0)
                } else if is_enemy {
                    self.config.enemy_color_rgba
                } else {
                    self.config.team_color_rgba
                }
            }
            ChamsMode::Solid | ChamsMode::Wireframe | ChamsMode::Glow => {
                if is_visible {
                    self.config.visible_color_rgba
                } else {
                    self.config.hidden_color_rgba
                }
            }
        };

        // In TeamEnemy or Rainbow mode, darken occluded silhouettes by wall_darkness
        // to match Sketch's `colors.enemyWall.multiplyScalar(wallDarkness)`.
        if !is_visible && matches!(self.config.mode, ChamsMode::TeamEnemy | ChamsMode::Rainbow) {
            base_color[0] *= wall_darkness;
            base_color[1] *= wall_darkness;
            base_color[2] *= wall_darkness;
        }

        base_color[3] = (base_color[3] * opacity).clamp(0.0, 1.0);

        let depth_test = if self.config.wallhack_depth_override {
            0
        } else {
            1
        };
        let depth_write = if self.config.wallhack_depth_override {
            0
        } else {
            1
        };
        let wireframe = if self.config.wireframe || self.config.mode == ChamsMode::Wireframe {
            1
        } else {
            0
        };
        let emissive_glow = if self.config.mode == ChamsMode::Glow {
            1
        } else {
            0
        };

        ChamsMaterialState {
            active: 1,
            depth_test,
            depth_write,
            wireframe,
            emissive_glow,
            double_sided: 1,
            stencil_ref: DEFAULT_CHAMS_STENCIL_REF,
            _pad: 0,
            color_rgba: base_color,
            opacity,
        }
    }
}

/// Convert HSV (`hue_deg` in `[0, 360)`, `sat` and `val` in `[0, 1]`) to normalized RGBA.
#[inline]
pub fn hsv_to_rgba(hue_deg: f32, sat: f32, val: f32, alpha: f32) -> [f32; 4] {
    let h = hue_deg.rem_euclid(360.0);
    let s = sat.clamp(0.0, 1.0);
    let v = val.clamp(0.0, 1.0);

    let c = v * s;
    let sector = h / 60.0;
    let x = c * (1.0 - ((sector % 2.0) - 1.0).abs());
    let (r1, g1, b1) = if sector < 1.0 {
        (c, x, 0.0)
    } else if sector < 2.0 {
        (x, c, 0.0)
    } else if sector < 3.0 {
        (0.0, c, x)
    } else if sector < 4.0 {
        (0.0, x, c)
    } else if sector < 5.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    let m = v - c;
    [r1 + m, g1 + m, b1 + m, alpha.clamp(0.0, 1.0)]
}

/// Parse `#RGB`, `#RRGGBB`, or `#RRGGBBAA` hex color strings without heap allocation.
pub fn parse_hex_rgba(hex: &str, default_alpha: f32) -> Option<[f32; 4]> {
    let clean = hex.trim().strip_prefix('#').unwrap_or(hex.trim());
    let bytes = clean.as_bytes();
    match bytes.len() {
        3 => {
            let r = parse_hex_nibble(bytes[0])?;
            let g = parse_hex_nibble(bytes[1])?;
            let b = parse_hex_nibble(bytes[2])?;
            Some([
                ((r << 4) | r) as f32 / 255.0,
                ((g << 4) | g) as f32 / 255.0,
                ((b << 4) | b) as f32 / 255.0,
                default_alpha.clamp(0.0, 1.0),
            ])
        }
        6 => {
            let r = parse_hex_byte(bytes[0], bytes[1])?;
            let g = parse_hex_byte(bytes[2], bytes[3])?;
            let b = parse_hex_byte(bytes[4], bytes[5])?;
            Some([
                r as f32 / 255.0,
                g as f32 / 255.0,
                b as f32 / 255.0,
                default_alpha.clamp(0.0, 1.0),
            ])
        }
        8 => {
            let r = parse_hex_byte(bytes[0], bytes[1])?;
            let g = parse_hex_byte(bytes[2], bytes[3])?;
            let b = parse_hex_byte(bytes[4], bytes[5])?;
            let a = parse_hex_byte(bytes[6], bytes[7])?;
            Some([
                r as f32 / 255.0,
                g as f32 / 255.0,
                b as f32 / 255.0,
                a as f32 / 255.0,
            ])
        }
        _ => None,
    }
}

#[inline]
fn parse_hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

#[inline]
fn parse_hex_byte(hi: u8, lo: u8) -> Option<u8> {
    Some((parse_hex_nibble(hi)? << 4) | parse_hex_nibble(lo)?)
}
