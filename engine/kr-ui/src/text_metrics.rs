//! Real glyph metrics for DOM layout.
//!
//! The renderer (`kr-render`) advances the pen by the fontdue `advance_width`
//! of each glyph rasterized at a base pixel size and scales it by
//! `font_size / base_px`. Layout must use the same numbers, otherwise inline
//! boxes are narrower than the glyphs painted into them and neighbours overlap.
//! Fonts load once from `ODE_FONT_PATH` / `CHAKRA_FONT_PATH` (devbox defaults).

use crate::css_layout::FontFamily;
use fontdue::{Font, FontSettings};
use std::sync::OnceLock;

/// Base pixel size the renderer bakes Ode glyphs at.
pub const ODE_BASE_PX: f32 = 48.0;
/// Base pixel size the renderer bakes Chakra glyphs at.
pub const CHAKRA_BASE_PX: f32 = 40.0;

const DEFAULT_ODE_FONT_PATH: &str =
    "/home/dev/src/krunker-beta/leak/pack/files/fonts/OdeToIdleGaming.ttf";
const DEFAULT_CHAKRA_FONT_PATH: &str =
    "/home/dev/src/krunker-beta/leak/pack/files/fonts/ChakraPetch-Bold.ttf";

/// Resolve a font path from env var `var`, falling back to `default`.
pub fn font_path(var: &str, default: &str) -> String {
    std::env::var(var)
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| default.to_string())
}

fn load(var: &str, default: &str) -> Option<Font> {
    let bytes = std::fs::read(font_path(var, default)).ok()?;
    Font::from_bytes(bytes, FontSettings::default()).ok()
}

fn fonts() -> &'static (Option<Font>, Option<Font>) {
    static FONTS: OnceLock<(Option<Font>, Option<Font>)> = OnceLock::new();
    FONTS.get_or_init(|| {
        (
            load("ODE_FONT_PATH", DEFAULT_ODE_FONT_PATH),
            load("CHAKRA_FONT_PATH", DEFAULT_CHAKRA_FONT_PATH),
        )
    })
}

fn pick(family: FontFamily) -> (Option<&'static Font>, f32) {
    let f = fonts();
    match family {
        FontFamily::OdeToIdleGaming => (f.0.as_ref(), ODE_BASE_PX),
        FontFamily::ChakraPetch => (f.1.as_ref(), CHAKRA_BASE_PX),
    }
}

/// Painted width of `text` at `font_size`, or `None` when the font file is unavailable.
pub fn text_width(text: &str, font_size: f32, family: FontFamily) -> Option<f32> {
    let (font, base) = pick(family);
    let font = font?;
    let ratio = font_size.max(8.0) / base;
    let mut w = 0.0f32;
    for ch in text.chars() {
        let ch = if (' '..='~').contains(&ch) { ch } else { '?' };
        w += font.metrics(ch, base).advance_width * ratio;
    }
    Some(w)
}

/// Painted line height (ascent plus descent) at `font_size`, or `None` without the font.
pub fn line_height(font_size: f32, family: FontFamily) -> Option<f32> {
    let (font, base) = pick(family);
    let m = font?.horizontal_line_metrics(base)?;
    Some((m.ascent - m.descent) * font_size.max(8.0) / base)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_metrics_are_wider_and_taller_than_the_old_estimate() {
        let w = text_width("NOW PLAYING", 12.0, FontFamily::OdeToIdleGaming).expect("font");
        // Old estimate: about 0.8em per glyph = 88px; real Ode advances are 106px.
        assert!(w > 100.0, "w={w}");
        let lh = line_height(20.0, FontFamily::OdeToIdleGaming).expect("font");
        assert!(lh > 30.0, "lh={lh}");
    }
}
