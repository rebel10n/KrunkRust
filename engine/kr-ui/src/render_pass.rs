// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Pure-Rust port of the real `kr-ui` wgpu UI render pass, staging belt upload,
// draw command batcher, and frame dispatch.
//
// Lifted engine attribution (from _meta/ida-playable/*.c):
// - IDA 0x118e9f0 (crates/kr-ui/src/render.rs:1226, 37,456 B): wgpu UI render pass & batcher
// - IDA 0x11982c0 (crates/kr-ui/src/render.rs:279,     778 B): staging belt buffer upload
// - IDA 0x1197d30 (crates/kr-ui/src/render.rs,         608 B): GPU resource handle release / render pass entry
// - IDA 0x1105c40 (crates/kr-ui/src/draw.rs:702,     9,341 B): UI draw command list builder
// - IDA 0x11acdd0 (crates/kr-ui/src/lib.rs:1319,    87,339 B): kr-ui frame update/layout/paint entry

use super::css_layout::{DomPaintCmd, FontFamily};
use super::kr_document::KrUiDocument;

/// Vertex format emitted by `kr_ui::render` (`IDA 0x118e9f0`) for 2D UI quads.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UiBatchVertex {
    pub pos: [f32; 2],
    pub uv: [f32; 2],
    pub color: [f32; 4],
}

/// Draw command batch matching `kr_ui::draw` (`IDA 0x1105c40`).
#[derive(Debug, Clone, PartialEq)]
pub enum UiDrawBatchKind {
    SolidQuads,
    TexturedImage(String),
    GlyphRun(FontFamily),
}

#[derive(Debug, Clone)]
pub struct UiDrawBatch {
    pub kind: UiDrawBatchKind,
    pub vertex_start: u32,
    pub vertex_count: u32,
    pub z_index: i32,
}

/// CPU-side staging belt matching `IDA 0x11982c0` (`crates/kr-ui/src/render.rs:279`).
/// Accumulates aligned vertex bytes for upload to GPU vertex buffers.
#[derive(Debug, Clone, Default)]
pub struct UiStagingBelt {
    pub bytes: Vec<u8>,
    pub upload_count: u64,
}

impl UiStagingBelt {
    pub fn new() -> Self {
        Self::default()
    }

    // IDA 0x11982c0 (crates/kr-ui/src/render.rs:279)
    // C: if (a6 == 0) return 1; sub_1AA48B0(v42, a1, a6, 4, ...); memcpy(v43[4], a5, a6);
    /// Stage `data` into the 4-byte aligned staging belt and return `(offset, len)`.
    pub fn write_slice(&mut self, data: &[u8]) -> Option<(usize, usize)> {
        if data.is_empty() {
            return Some((self.bytes.len(), 0));
        }
        // Align to 4 bytes (matching `sub_1AA48B0(..., a6, 4, ...)` in IDA 0x11982c0)
        let rem = self.bytes.len() & 3;
        if rem != 0 {
            self.bytes.resize(self.bytes.len() + (4 - rem), 0);
        }
        let offset = self.bytes.len();
        self.bytes.extend_from_slice(data);
        self.upload_count += 1;
        Some((offset, data.len()))
    }

    pub fn clear(&mut self) {
        self.bytes.clear();
    }
}

/// Encoded UI frame produced by `kr_ui::render` (`IDA 0x118e9f0` + `IDA 0x1105c40`).
#[derive(Debug, Clone, Default)]
pub struct UiRenderFrame {
    pub width: f32,
    pub height: f32,
    pub vertices: Vec<UiBatchVertex>,
    pub batches: Vec<UiDrawBatch>,
    pub staging: UiStagingBelt,
}

impl UiRenderFrame {
    // IDA 0x11acdd0 (crates/kr-ui/src/lib.rs:1319) -> IDA 0x118e9f0 (crates/kr-ui/src/render.rs:1226)
    // C: runs DOM layout + paint, batches solid/image/text quads in z-order, and stages vertex bytes.
    pub fn build_from_document(doc: &KrUiDocument, width: f32, height: f32) -> Self {
        let cmds = doc.layout_and_paint(width, height);
        Self::build_from_paint_cmds(&cmds, width, height)
    }

    // IDA 0x118e9f0 (crates/kr-ui/src/render.rs:1226) & IDA 0x1105c40 (crates/kr-ui/src/draw.rs:702)
    pub fn build_from_paint_cmds(cmds: &[DomPaintCmd], width: f32, height: f32) -> Self {
        let w = width.max(1.0);
        let h = height.max(1.0);
        let inv_w = 2.0 / w;
        let inv_h = 2.0 / h;
        let mut frame = Self {
            width: w,
            height: h,
            vertices: Vec::new(),
            batches: Vec::new(),
            staging: UiStagingBelt::new(),
        };

        for cmd in cmds {
            match cmd {
                DomPaintCmd::Rect {
                    x, y, w, h, color, z, ..
                } => {
                    let start = frame.vertices.len() as u32;
                    push_ndc_quad(&mut frame.vertices, *x, *y, *w, *h, *color, inv_w, inv_h);
                    frame.push_batch(UiDrawBatchKind::SolidQuads, start, 6, *z);
                }
                DomPaintCmd::Border {
                    x,
                    y,
                    w,
                    h,
                    thickness,
                    color,
                    z,
                    ..
                } => {
                    let t = thickness.max(1.0);
                    let start = frame.vertices.len() as u32;
                    push_ndc_quad(&mut frame.vertices, *x, *y, *w, t, *color, inv_w, inv_h);
                    push_ndc_quad(&mut frame.vertices, *x, *y + *h - t, *w, t, *color, inv_w, inv_h);
                    let ih = (*h - 2.0 * t).max(0.0);
                    push_ndc_quad(&mut frame.vertices, *x, *y + t, t, ih, *color, inv_w, inv_h);
                    push_ndc_quad(
                        &mut frame.vertices,
                        *x + *w - t,
                        *y + t,
                        t,
                        ih,
                        *color,
                        inv_w,
                        inv_h,
                    );
                    frame.push_batch(UiDrawBatchKind::SolidQuads, start, 24, *z);
                }
                DomPaintCmd::Image {
                    x,
                    y,
                    w,
                    h,
                    src,
                    tint,
                    z,
                    ..
                } => {
                    let start = frame.vertices.len() as u32;
                    push_ndc_quad(&mut frame.vertices, *x, *y, *w, *h, *tint, inv_w, inv_h);
                    frame.push_batch(UiDrawBatchKind::TexturedImage(src.clone()), start, 6, *z);
                }
                DomPaintCmd::Text {
                    x,
                    y,
                    font_size,
                    text,
                    color,
                    font,
                    z,
                    ..
                } => {
                    let start = frame.vertices.len() as u32;
                    let approx_w = (text.len() as f32) * (*font_size * 0.65);
                    push_ndc_quad(
                        &mut frame.vertices,
                        *x,
                        *y,
                        approx_w.max(1.0),
                        *font_size,
                        *color,
                        inv_w,
                        inv_h,
                    );
                    frame.push_batch(UiDrawBatchKind::GlyphRun(*font), start, 6, *z);
                }
            }
        }

        // IDA 0x11982c0: stage packed vertex bytes for GPU buffer copy
        let mut raw = Vec::with_capacity(frame.vertices.len() * 32);
        for v in &frame.vertices {
            for f in [v.pos[0], v.pos[1], v.uv[0], v.uv[1], v.color[0], v.color[1], v.color[2], v.color[3]] {
                raw.extend_from_slice(&f.to_le_bytes());
            }
        }
        let _ = frame.staging.write_slice(&raw);
        frame
    }

    fn push_batch(&mut self, kind: UiDrawBatchKind, start: u32, count: u32, z: i32) {
        if let Some(last) = self.batches.last_mut() {
            if last.kind == kind && last.z_index == z && last.vertex_start + last.vertex_count == start {
                last.vertex_count += count;
                return;
            }
        }
        self.batches.push(UiDrawBatch {
            kind,
            vertex_start: start,
            vertex_count: count,
            z_index: z,
        });
    }
}

#[allow(clippy::too_many_arguments)]
fn push_ndc_quad(
    out: &mut Vec<UiBatchVertex>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    color: [f32; 4],
    inv_w: f32,
    inv_h: f32,
) {
    let x0 = x * inv_w - 1.0;
    let y0 = 1.0 - y * inv_h;
    let x1 = (x + w) * inv_w - 1.0;
    let y1 = 1.0 - (y + h) * inv_h;
    let v0 = UiBatchVertex { pos: [x0, y0], uv: [0.0, 0.0], color };
    let v1 = UiBatchVertex { pos: [x1, y0], uv: [1.0, 0.0], color };
    let v2 = UiBatchVertex { pos: [x1, y1], uv: [1.0, 1.0], color };
    let v3 = UiBatchVertex { pos: [x0, y1], uv: [0.0, 1.0], color };
    out.extend_from_slice(&[v0, v1, v2, v0, v2, v3]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stages_real_body_html_ui_batches_into_4_byte_aligned_belt() {
        let mut doc = KrUiDocument::load_default().expect("load body.html");
        doc.set_id_style("loadingBg", "display", "block");
        doc.set_id_style("loadingMapCard", "display", "block");
        doc.set_id_text("loadingMapName", "SANDSTORM");
        let frame = UiRenderFrame::build_from_document(&doc, 1280.0, 720.0);
        assert!(!frame.vertices.is_empty());
        assert!(!frame.batches.is_empty());
        assert_eq!(frame.staging.bytes.len() % 4, 0);
        assert!(frame.staging.upload_count >= 1);
    }
}
