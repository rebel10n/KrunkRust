//! In-viewport console overlay layout, input line editing, and draw-list emission.
//!
//! Produces renderer-agnostic 2D primitives (`OverlayQuad`, `OverlayText`) whose
//! field layout matches `kr_render::ui_types::{UiQuad, UiText}` so `kr-app` can
//! append them directly into the per-frame `UiDrawList` without browser DOM or
//! JS dependencies. Also provides a bitmap-quad path and an RGBA8 software path
//! backed by `crate::console::font` for asset-free rendering.

use crate::console::{ConsoleLogLevel, ConsoleLogLine};
use crate::font::{
    emit_text_quads, fill_rect_rgba8, rasterize_text_rgba8, GLYPH_ADVANCE, GLYPH_HEIGHT,
    LINE_HEIGHT,
};

/// Overlay layout configuration used when rendering `DevConsole` via `kr_console::overlay`.
#[derive(Debug, Clone, PartialEq)]
pub struct ConsoleConfig {
    pub toggle_key: String,
    pub show_timestamps: bool,
    pub height_fraction: f32,
    pub font_scale: u32,
    pub blink_period_secs: f32,
}

impl Default for ConsoleConfig {
    fn default() -> Self {
        Self {
            toggle_key: "Backquote".to_string(),
            show_timestamps: false,
            height_fraction: 0.45,
            font_scale: 1,
            blink_period_secs: 0.53,
        }
    }
}

/// Overlay log severity level mapped from `ConsoleLogLevel`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Command,
    Output,
    Info,
    Warn,
    Error,
}

impl From<ConsoleLogLevel> for LogLevel {
    fn from(level: ConsoleLogLevel) -> Self {
        match level {
            ConsoleLogLevel::Info => Self::Info,
            ConsoleLogLevel::Server => Self::Output,
            ConsoleLogLevel::Warn => Self::Warn,
            ConsoleLogLevel::Error => Self::Error,
        }
    }
}

/// Overlay log entry produced from `ConsoleLogLine`.
#[derive(Debug, Clone, PartialEq)]
pub struct LogEntry {
    pub level: LogLevel,
    pub timestamp_secs: Option<f64>,
    pub text: String,
}

impl From<&ConsoleLogLine> for LogEntry {
    fn from(line: &ConsoleLogLine) -> Self {
        Self {
            level: LogLevel::from(line.level),
            timestamp_secs: None,
            text: line.text.clone(),
        }
    }
}

/// Screen-space colored rectangle in pixel coordinates (origin at top-left).
/// Field layout mirrors `kr_render::ui_types::UiQuad`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OverlayQuad {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub color: [f32; 4],
}

/// Screen-space text command in pixel coordinates (origin at top-left).
/// Field layout mirrors `kr_render::ui_types::UiText`.
#[derive(Debug, Clone, PartialEq)]
pub struct OverlayText {
    pub x: f32,
    pub y: f32,
    pub scale: f32,
    pub text: String,
    pub color: [f32; 4],
    pub shadow: bool,
}

/// Batched 2D overlay draw list produced each frame when the console is open.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OverlayDrawList {
    pub quads: Vec<OverlayQuad>,
    pub texts: Vec<OverlayText>,
}

impl OverlayDrawList {
    pub fn push_rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: [f32; 4]) {
        if w <= 0.0 || h <= 0.0 || color[3] <= 0.0 {
            return;
        }
        self.quads.push(OverlayQuad { x, y, w, h, color });
    }

    pub fn push_text(
        &mut self,
        x: f32,
        y: f32,
        scale: f32,
        text: impl Into<String>,
        color: [f32; 4],
        shadow: bool,
    ) {
        let text = text.into();
        if text.is_empty() || scale <= 0.0 || color[3] <= 0.0 {
            return;
        }
        self.texts.push(OverlayText {
            x,
            y,
            scale,
            text,
            color,
            shadow,
        });
    }
}

/// Editable single-line command input buffer with caret and horizontal scroll.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InputLine {
    text: String,
    /// Caret position measured in Unicode scalar values (characters), not bytes.
    cursor: usize,
    /// Leftmost visible character index for horizontal scrolling of long lines.
    scroll_col: usize,
}

impl InputLine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub fn char_len(&self) -> usize {
        self.text.chars().count()
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn scroll_col(&self) -> usize {
        self.scroll_col
    }

    /// Replace the buffer contents and move the caret to the end.
    pub fn set_text(&mut self, value: &str) {
        self.text.clear();
        self.text.push_str(value);
        self.cursor = self.char_len();
        self.scroll_col = 0;
    }

    pub fn clear(&mut self) {
        self.text.clear();
        self.cursor = 0;
        self.scroll_col = 0;
    }

    /// Insert a printable character at the current caret position.
    pub fn insert_char(&mut self, ch: char) {
        if ch.is_control() {
            return;
        }
        let byte_idx = self.byte_index_for_char(self.cursor);
        self.text.insert(byte_idx, ch);
        self.cursor += 1;
    }

    /// Delete the character immediately before the caret.
    pub fn backspace(&mut self) -> bool {
        if self.cursor == 0 {
            return false;
        }
        let end = self.byte_index_for_char(self.cursor);
        let start = self.byte_index_for_char(self.cursor - 1);
        self.text.drain(start..end);
        self.cursor -= 1;
        if self.cursor < self.scroll_col {
            self.scroll_col = self.cursor;
        }
        true
    }

    /// Delete the character at the caret position.
    pub fn delete(&mut self) -> bool {
        let len = self.char_len();
        if self.cursor >= len {
            return false;
        }
        let start = self.byte_index_for_char(self.cursor);
        let end = self.byte_index_for_char(self.cursor + 1);
        self.text.drain(start..end);
        true
    }

    pub fn move_left(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
        }
    }

    pub fn move_right(&mut self) {
        if self.cursor < self.char_len() {
            self.cursor += 1;
        }
    }

    pub fn move_home(&mut self) {
        self.cursor = 0;
    }

    pub fn move_end(&mut self) {
        self.cursor = self.char_len();
    }

    /// Adjust `scroll_col` so the caret remains inside a window of `max_cols`
    /// characters, then return `(visible_slice, caret_col_within_window)`.
    pub fn visible_window(&mut self, max_cols: usize) -> (&str, usize) {
        let cols = max_cols.max(1);
        let len = self.char_len();
        self.cursor = self.cursor.min(len);

        if self.cursor < self.scroll_col {
            self.scroll_col = self.cursor;
        } else if self.cursor >= self.scroll_col + cols {
            // Keep one cell open for the caret at the right edge of the bar.
            self.scroll_col = self.cursor + 1 - cols;
        }
        let max_scroll = len.saturating_sub(cols.saturating_sub(1));
        if self.scroll_col > max_scroll {
            self.scroll_col = max_scroll;
        }

        let start_byte = self.byte_index_for_char(self.scroll_col);
        let end_char = (self.scroll_col + cols).min(len);
        let end_byte = self.byte_index_for_char(end_char);
        (&self.text[start_byte..end_byte], self.cursor - self.scroll_col)
    }

    /// Read-only view of the visible window for rendering paths that only have `&self`.
    pub fn visible_window_ro(&self, max_cols: usize) -> (&str, usize) {
        let cols = max_cols.max(1);
        let len = self.char_len();
        let cursor = self.cursor.min(len);
        let mut scroll = self.scroll_col;
        if cursor < scroll {
            scroll = cursor;
        } else if cursor >= scroll + cols {
            scroll = cursor + 1 - cols;
        }
        let max_scroll = len.saturating_sub(cols.saturating_sub(1));
        if scroll > max_scroll {
            scroll = max_scroll;
        }

        let start_byte = self.byte_index_for_char(scroll);
        let end_char = (scroll + cols).min(len);
        let end_byte = self.byte_index_for_char(end_char);
        (&self.text[start_byte..end_byte], cursor - scroll)
    }

    fn byte_index_for_char(&self, char_idx: usize) -> usize {
        self.text
            .char_indices()
            .nth(char_idx)
            .map(|(byte_idx, _)| byte_idx)
            .unwrap_or(self.text.len())
    }
}

/// Computed pixel geometry of the overlay for a given viewport size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OverlayLayout {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub padding: f32,
    pub header_h: f32,
    pub input_h: f32,
    pub log_y: f32,
    pub log_h: f32,
    pub input_y: f32,
    pub char_w: f32,
    pub line_h: f32,
    pub visible_log_rows: usize,
    pub visible_input_cols: usize,
}

impl OverlayLayout {
    /// Compute layout metrics safely for any viewport size, including degenerate
    /// mid-resize frames (`0x0` or tiny windows).
    pub fn compute(viewport_w: f32, viewport_h: f32, cfg: &ConsoleConfig) -> Option<Self> {
        if !viewport_w.is_finite()
            || !viewport_h.is_finite()
            || viewport_w < 64.0
            || viewport_h < 48.0
        {
            return None;
        }
        let scale = cfg.font_scale.max(1) as f32;
        let char_w = GLYPH_ADVANCE as f32 * scale;
        let line_h = LINE_HEIGHT as f32 * scale;
        let padding = 8.0;
        let margin = 10.0;

        let w = (viewport_w - margin * 2.0).max(64.0);
        let desired_h = (viewport_h * cfg.height_fraction.clamp(0.2, 0.85)).floor();
        let min_h = (line_h * 3.0 + padding * 3.0).min(viewport_h);
        let h = desired_h.clamp(min_h, viewport_h - margin).max(36.0);

        let header_h = line_h + 6.0;
        let input_h = line_h + 8.0;
        let log_y = margin + header_h + 2.0;
        let input_y = margin + h - input_h;
        let log_h = (input_y - log_y - 4.0).max(0.0);

        let visible_log_rows = (log_h / line_h).floor().max(0.0) as usize;
        // Reserve 2 columns for the `> ` prompt prefix.
        let inner_w = (w - padding * 2.0).max(char_w * 4.0);
        let total_cols = (inner_w / char_w).floor().max(4.0) as usize;
        let visible_input_cols = total_cols.saturating_sub(2).max(1);

        Some(Self {
            x: margin,
            y: margin,
            w,
            h,
            padding,
            header_h,
            input_h,
            log_y,
            log_h,
            input_y,
            char_w,
            line_h,
            visible_log_rows,
            visible_input_cols,
        })
    }
}

const COLOR_BG: [f32; 4] = [0.06, 0.07, 0.09, 0.90];
const COLOR_HEADER_BG: [f32; 4] = [0.10, 0.12, 0.16, 0.95];
const COLOR_INPUT_BG: [f32; 4] = [0.09, 0.10, 0.13, 0.96];
const COLOR_BORDER: [f32; 4] = [0.28, 0.34, 0.44, 0.90];
const COLOR_HEADER_TEXT: [f32; 4] = [0.76, 0.84, 0.96, 1.0];
const COLOR_PROMPT: [f32; 4] = [0.45, 0.85, 0.65, 1.0];
const COLOR_INPUT_TEXT: [f32; 4] = [0.95, 0.97, 1.0, 1.0];
const COLOR_CARET: [f32; 4] = [0.45, 0.95, 0.70, 0.95];

fn level_color(level: LogLevel) -> [f32; 4] {
    match level {
        LogLevel::Command => [0.65, 0.88, 1.0, 1.0],
        LogLevel::Output => [0.92, 0.94, 0.97, 1.0],
        LogLevel::Info => [0.74, 0.80, 0.88, 1.0],
        LogLevel::Warn => [1.0, 0.82, 0.36, 1.0],
        LogLevel::Error => [1.0, 0.42, 0.42, 1.0],
    }
}

fn format_log_entry(entry: &LogEntry, show_timestamps: bool) -> String {
    if show_timestamps {
        if let Some(secs) = entry.timestamp_secs {
            let total = secs.max(0.0) as u64;
            let mins = (total / 60) % 100;
            let rem = total % 60;
            return format!("[{mins:02}:{rem:02}] {}", entry.text);
        }
    }
    entry.text.clone()
}

fn truncate_chars(s: &str, max_cols: usize) -> String {
    s.chars().take(max_cols).collect()
}

fn caret_visible(blink_secs: f32, period_secs: f32) -> bool {
    if period_secs <= 0.0 || !blink_secs.is_finite() {
        return true;
    }
    let phase = (blink_secs.rem_euclid(period_secs * 2.0)) / period_secs;
    phase < 1.0
}

/// Build an `OverlayDrawList` (quads + text commands) for integration with
/// `kr-render`'s `UiDrawList` TTF text renderer.
pub fn build_draw_list(
    viewport_w: f32,
    viewport_h: f32,
    cfg: &ConsoleConfig,
    visible_logs: &[&LogEntry],
    scroll_offset: usize,
    input: &InputLine,
    blink_secs: f32,
) -> OverlayDrawList {
    let mut out = OverlayDrawList::default();
    let Some(layout) = OverlayLayout::compute(viewport_w, viewport_h, cfg) else {
        return out;
    };
    let scale = cfg.font_scale.max(1) as f32;

    push_chrome_quads(&mut out.quads, &layout);

    let header = if scroll_offset > 0 {
        format!(
            "KrunkRust Dev Console [{}] (scroll +{scroll_offset})",
            cfg.toggle_key
        )
    } else {
        format!("KrunkRust Dev Console [{}]", cfg.toggle_key)
    };
    out.push_text(
        layout.x + layout.padding,
        layout.y + 3.0,
        scale,
        truncate_chars(&header, layout.visible_input_cols + 2),
        COLOR_HEADER_TEXT,
        true,
    );

    let max_log_cols = layout.visible_input_cols + 2;
    let start_idx = visible_logs.len().saturating_sub(layout.visible_log_rows);
    for (row, entry) in visible_logs[start_idx..].iter().enumerate() {
        let line_text = truncate_chars(&format_log_entry(entry, cfg.show_timestamps), max_log_cols);
        let y = layout.log_y + row as f32 * layout.line_h;
        out.push_text(
            layout.x + layout.padding,
            y,
            scale,
            line_text,
            level_color(entry.level),
            false,
        );
    }

    let (visible_input, caret_col) = input.visible_window_ro(layout.visible_input_cols);
    let input_text_y = layout.input_y + 4.0;
    let text_x = layout.x + layout.padding;
    out.push_text(text_x, input_text_y, scale, "> ", COLOR_PROMPT, false);
    if !visible_input.is_empty() {
        out.push_text(
            text_x + layout.char_w * 2.0,
            input_text_y,
            scale,
            visible_input,
            COLOR_INPUT_TEXT,
            false,
        );
    }

    if caret_visible(blink_secs, cfg.blink_period_secs) {
        let caret_x = text_x + (caret_col + 2) as f32 * layout.char_w;
        out.push_rect(
            caret_x,
            input_text_y,
            (2.0 * scale).max(2.0),
            GLYPH_HEIGHT as f32 * scale,
            COLOR_CARET,
        );
    }

    out
}

/// Build pure-quad geometry using the embedded 8x8 bitmap font (`font.rs`).
/// Works with any 2D rect pipeline even when zero TTF assets are loaded.
pub fn build_bitmap_quads(
    viewport_w: f32,
    viewport_h: f32,
    cfg: &ConsoleConfig,
    visible_logs: &[&LogEntry],
    scroll_offset: usize,
    input: &InputLine,
    blink_secs: f32,
) -> Vec<OverlayQuad> {
    let mut quads = Vec::new();
    let Some(layout) = OverlayLayout::compute(viewport_w, viewport_h, cfg) else {
        return quads;
    };
    let scale = cfg.font_scale.max(1) as f32;

    push_chrome_quads(&mut quads, &layout);

    let header = if scroll_offset > 0 {
        format!(
            "KrunkRust Dev Console [{}] (scroll +{scroll_offset})",
            cfg.toggle_key
        )
    } else {
        format!("KrunkRust Dev Console [{}]", cfg.toggle_key)
    };
    emit_text_quads(
        &truncate_chars(&header, layout.visible_input_cols + 2),
        layout.x + layout.padding,
        layout.y + 3.0,
        scale,
        COLOR_HEADER_TEXT,
        &mut quads,
    );

    let max_log_cols = layout.visible_input_cols + 2;
    let start_idx = visible_logs.len().saturating_sub(layout.visible_log_rows);
    for (row, entry) in visible_logs[start_idx..].iter().enumerate() {
        let line_text = truncate_chars(&format_log_entry(entry, cfg.show_timestamps), max_log_cols);
        let y = layout.log_y + row as f32 * layout.line_h;
        emit_text_quads(
            &line_text,
            layout.x + layout.padding,
            y,
            scale,
            level_color(entry.level),
            &mut quads,
        );
    }

    let (visible_input, caret_col) = input.visible_window_ro(layout.visible_input_cols);
    let input_text_y = layout.input_y + 4.0;
    let text_x = layout.x + layout.padding;
    emit_text_quads("> ", text_x, input_text_y, scale, COLOR_PROMPT, &mut quads);
    emit_text_quads(
        visible_input,
        text_x + layout.char_w * 2.0,
        input_text_y,
        scale,
        COLOR_INPUT_TEXT,
        &mut quads,
    );

    if caret_visible(blink_secs, cfg.blink_period_secs) {
        let caret_x = text_x + (caret_col + 2) as f32 * layout.char_w;
        quads.push(OverlayQuad {
            x: caret_x,
            y: input_text_y,
            w: (2.0 * scale).max(2.0),
            h: GLYPH_HEIGHT as f32 * scale,
            color: COLOR_CARET,
        });
    }

    quads
}

/// Composite the console overlay directly onto an RGBA8 framebuffer slice.
pub fn render_rgba8(
    fb: &mut [u8],
    width: u32,
    height: u32,
    cfg: &ConsoleConfig,
    visible_logs: &[&LogEntry],
    scroll_offset: usize,
    input: &InputLine,
    blink_secs: f32,
) {
    let Some(layout) = OverlayLayout::compute(width as f32, height as f32, cfg) else {
        return;
    };
    let scale = cfg.font_scale.max(1);

    let mut chrome = Vec::with_capacity(8);
    push_chrome_quads(&mut chrome, &layout);
    for q in &chrome {
        fill_rect_rgba8(
            q.x as i32,
            q.y as i32,
            q.w as i32,
            q.h as i32,
            f32_to_u8_rgba(q.color),
            fb,
            width,
            height,
        );
    }

    let header = if scroll_offset > 0 {
        format!(
            "KrunkRust Dev Console [{}] (scroll +{scroll_offset})",
            cfg.toggle_key
        )
    } else {
        format!("KrunkRust Dev Console [{}]", cfg.toggle_key)
    };
    rasterize_text_rgba8(
        &truncate_chars(&header, layout.visible_input_cols + 2),
        (layout.x + layout.padding) as i32,
        (layout.y + 3.0) as i32,
        scale,
        f32_to_u8_rgba(COLOR_HEADER_TEXT),
        fb,
        width,
        height,
    );

    let max_log_cols = layout.visible_input_cols + 2;
    let start_idx = visible_logs.len().saturating_sub(layout.visible_log_rows);
    for (row, entry) in visible_logs[start_idx..].iter().enumerate() {
        let line_text = truncate_chars(&format_log_entry(entry, cfg.show_timestamps), max_log_cols);
        let y = (layout.log_y + row as f32 * layout.line_h) as i32;
        rasterize_text_rgba8(
            &line_text,
            (layout.x + layout.padding) as i32,
            y,
            scale,
            f32_to_u8_rgba(level_color(entry.level)),
            fb,
            width,
            height,
        );
    }

    let (visible_input, caret_col) = input.visible_window_ro(layout.visible_input_cols);
    let input_text_y = (layout.input_y + 4.0) as i32;
    let text_x = (layout.x + layout.padding) as i32;
    rasterize_text_rgba8(
        "> ",
        text_x,
        input_text_y,
        scale,
        f32_to_u8_rgba(COLOR_PROMPT),
        fb,
        width,
        height,
    );
    rasterize_text_rgba8(
        visible_input,
        text_x + (layout.char_w * 2.0) as i32,
        input_text_y,
        scale,
        f32_to_u8_rgba(COLOR_INPUT_TEXT),
        fb,
        width,
        height,
    );

    if caret_visible(blink_secs, cfg.blink_period_secs) {
        let caret_x = text_x + ((caret_col + 2) as f32 * layout.char_w) as i32;
        fill_rect_rgba8(
            caret_x,
            input_text_y,
            (2 * scale as i32).max(2),
            (GLYPH_HEIGHT * scale) as i32,
            f32_to_u8_rgba(COLOR_CARET),
            fb,
            width,
            height,
        );
    }
}

fn push_chrome_quads(quads: &mut Vec<OverlayQuad>, l: &OverlayLayout) {
    // Backdrop panel.
    quads.push(OverlayQuad {
        x: l.x,
        y: l.y,
        w: l.w,
        h: l.h,
        color: COLOR_BG,
    });
    // Header bar.
    quads.push(OverlayQuad {
        x: l.x,
        y: l.y,
        w: l.w,
        h: l.header_h,
        color: COLOR_HEADER_BG,
    });
    // Bottom input bar.
    quads.push(OverlayQuad {
        x: l.x,
        y: l.input_y,
        w: l.w,
        h: l.input_h,
        color: COLOR_INPUT_BG,
    });
    // Top separator under header and above input bar.
    quads.push(OverlayQuad {
        x: l.x,
        y: l.y + l.header_h,
        w: l.w,
        h: 1.0,
        color: COLOR_BORDER,
    });
    quads.push(OverlayQuad {
        x: l.x,
        y: l.input_y,
        w: l.w,
        h: 1.0,
        color: COLOR_BORDER,
    });
    // Outer 1px frame.
    quads.push(OverlayQuad {
        x: l.x,
        y: l.y,
        w: l.w,
        h: 1.0,
        color: COLOR_BORDER,
    });
    quads.push(OverlayQuad {
        x: l.x,
        y: l.y + l.h - 1.0,
        w: l.w,
        h: 1.0,
        color: COLOR_BORDER,
    });
    quads.push(OverlayQuad {
        x: l.x,
        y: l.y,
        w: 1.0,
        h: l.h,
        color: COLOR_BORDER,
    });
    quads.push(OverlayQuad {
        x: l.x + l.w - 1.0,
        y: l.y,
        w: 1.0,
        h: l.h,
        color: COLOR_BORDER,
    });
}

#[inline]
fn f32_to_u8_rgba(c: [f32; 4]) -> [u8; 4] {
    [
        (c[0].clamp(0.0, 1.0) * 255.0).round() as u8,
        (c[1].clamp(0.0, 1.0) * 255.0).round() as u8,
        (c[2].clamp(0.0, 1.0) * 255.0).round() as u8,
        (c[3].clamp(0.0, 1.0) * 255.0).round() as u8,
    ]
}
