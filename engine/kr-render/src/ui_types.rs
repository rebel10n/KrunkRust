// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Lightweight 2D HUD and menu draw list primitives shared across kr-render, kr-hud, and kr-screens.

/// Real Krunker UI texture identifiers backed by PNG/WebP assets loaded from disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UiTextureId {
    Logo,
    Timer,
    Hp,
    Ammo,
    Skull,
    Blood,
    MuzFlash,
    ClassIcon(u8),
    WeaponIcon(u8),
}

/// Real TTF font family loaded via `fontdue`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum UiFont {
    #[default]
    OdeToIdleGaming,
    ChakraPetch,
}

/// Screen-space colored rectangle in pixel coordinates (origin at top-left).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UiQuad {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub color: [f32; 4],
}

/// Screen-space textured UI image/sprite in pixel coordinates (origin at top-left).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UiImage {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub tex: UiTextureId,
    pub tint: [f32; 4],
}

/// Screen-space TTF text draw command in pixel coordinates (origin at top-left).
#[derive(Debug, Clone, PartialEq)]
pub struct UiText {
    pub x: f32,
    pub y: f32,
    pub scale: f32,
    pub text: String,
    pub color: [f32; 4],
    pub shadow: bool,
    pub font_kind: UiFont,
}

/// Batched 2D overlay draw list consumed by `KrRenderer`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UiDrawList {
    pub quads: Vec<UiQuad>,
    pub images: Vec<UiImage>,
    pub texts: Vec<UiText>,
}

impl UiDrawList {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.quads.clear();
        self.images.clear();
        self.texts.clear();
    }

    /// Approximate pixel width of `text` for layout centering/alignment.
    pub fn measure_text_width(text: &str, scale: f32) -> f32 {
        Self::measure_text_width_font(text, scale, UiFont::OdeToIdleGaming)
    }

    /// Approximate pixel width of `text` for a given font family.
    pub fn measure_text_width_font(text: &str, scale: f32, font_kind: UiFont) -> f32 {
        let px_per_unit = match font_kind {
            UiFont::OdeToIdleGaming => 5.6,
            UiFont::ChakraPetch => 5.0,
        };
        let mut width = 0.0f32;
        for ch in text.chars() {
            let factor = match ch {
                ' ' => 0.48,
                'i' | 'I' | 'l' | '!' | '|' | '.' | ',' | ':' | ';' | '\'' => 0.45,
                'm' | 'M' | 'w' | 'W' | '&' => 1.35,
                '-' | '_' | '/' | '(' | ')' | '[' | ']' => 0.65,
                _ => 0.96,
            };
            width += px_per_unit * scale * factor;
        }
        width
    }

    /// Approximate pixel height of a single line of text at `scale`.
    pub fn measure_text_height(scale: f32) -> f32 {
        8.5 * scale
    }

    pub fn push_rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: [f32; 4]) {
        if w <= 0.0 || h <= 0.0 || color[3] <= 0.0 {
            return;
        }
        self.quads.push(UiQuad { x, y, w, h, color });
    }

    pub fn push_rect_outline(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        thickness: f32,
        color: [f32; 4],
    ) {
        let t = thickness.max(1.0);
        self.push_rect(x, y, w, t, color);
        self.push_rect(x, y + h - t, w, t, color);
        let inner_h = (h - 2.0 * t).max(0.0);
        self.push_rect(x, y + t, t, inner_h, color);
        self.push_rect(x + w - t, y + t, t, inner_h, color);
    }

    pub fn push_image(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        tex: UiTextureId,
        tint: [f32; 4],
    ) {
        if w <= 0.0 || h <= 0.0 || tint[3] <= 0.0 {
            return;
        }
        self.images.push(UiImage {
            x,
            y,
            w,
            h,
            tex,
            tint,
        });
    }

    pub fn push_text(
        &mut self,
        x: f32,
        y: f32,
        scale: f32,
        text: impl Into<String>,
        color: [f32; 4],
    ) {
        self.push_text_ex(x, y, scale, text, color, false, UiFont::OdeToIdleGaming);
    }

    pub fn push_text_shadowed(
        &mut self,
        x: f32,
        y: f32,
        scale: f32,
        text: impl Into<String>,
        color: [f32; 4],
        font_kind: UiFont,
    ) {
        self.push_text_ex(x, y, scale, text, color, true, font_kind);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn push_text_ex(
        &mut self,
        x: f32,
        y: f32,
        scale: f32,
        text: impl Into<String>,
        color: [f32; 4],
        shadow: bool,
        font_kind: UiFont,
    ) {
        let text = text.into();
        if text.is_empty() || scale <= 0.0 || color[3] <= 0.0 {
            return;
        }
        self.texts.push(UiText {
            x,
            y,
            scale,
            text,
            color,
            shadow,
            font_kind,
        });
    }

    pub fn push_text_centered(
        &mut self,
        cx: f32,
        y: f32,
        scale: f32,
        text: impl Into<String>,
        color: [f32; 4],
    ) {
        let text = text.into();
        let w = Self::measure_text_width(&text, scale);
        self.push_text(cx - w * 0.5, y, scale, text, color);
    }

    pub fn push_text_centered_shadowed(
        &mut self,
        cx: f32,
        y: f32,
        scale: f32,
        text: impl Into<String>,
        color: [f32; 4],
        font_kind: UiFont,
    ) {
        let text = text.into();
        let w = Self::measure_text_width_font(&text, scale, font_kind);
        self.push_text_shadowed(cx - w * 0.5, y, scale, text, color, font_kind);
    }

    pub fn push_text_right_shadowed(
        &mut self,
        rx: f32,
        y: f32,
        scale: f32,
        text: impl Into<String>,
        color: [f32; 4],
        font_kind: UiFont,
    ) {
        let text = text.into();
        let w = Self::measure_text_width_font(&text, scale, font_kind);
        self.push_text_shadowed(rx - w, y, scale, text, color, font_kind);
    }

    pub fn extend(&mut self, other: UiDrawList) {
        self.quads.extend(other.quads);
        self.images.extend(other.images);
        self.texts.extend(other.texts);
    }
}
