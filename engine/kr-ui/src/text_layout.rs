// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Pure-Rust text layout & glyph stroke dilation pass ported from `kr-ui/src/text.rs`.
//
// Lifted engine attribution (from _meta/ida-playable/0x10e4fc0_kr_ui_text_sub_10e4fc0.c):
// - IDA 0x10e4fc0 (crates/kr-ui/src/text.rs:2120, 1,564 B): glyph alpha-mask stroke dilation
//   (expands glyph bitmap width/height by `2 * pad`, offsets bearing `(x - pad, y + pad)`,
//   and computes dilated alpha coverage for `-webkit-text-stroke` / `text-shadow` outlines).

/// Rasterized single-channel glyph bitmap matching `kr-ui/src/text.rs` layout (`+24` x, `+28` y, `+32` w, `+36` h).
#[derive(Debug, Clone)]
pub struct GlyphMask {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub alpha: Vec<u8>,
}

// IDA 0x10e4fc0 (crates/kr-ui/src/text.rs:2120)
// C: v13 = v10 + 2 * a3; v14 = v11 + 2 * a3; *(dst+24) = *(src+24) - a3; *(dst+28) = *(src+28) + a3;
/// Dilate a glyph alpha mask by `radius` pixels with padding `pad` (port of `sub_10e4fc0`).
pub fn dilate_glyph_mask(src: &GlyphMask, pad: i32, radius: f32) -> GlyphMask {
    let pad_u = pad.max(0) as u32;
    let out_w = src.width + 2 * pad_u;
    let out_h = src.height + 2 * pad_u;
    let mut out = vec![0u8; (out_w * out_h) as usize];
    let r = radius.max(0.0);
    let r_ceil = r.ceil() as i32;
    let r_sq = (r + 0.5) * (r + 0.5);

    for oy in 0..out_h as i32 {
        let sy_center = oy - pad;
        let sy_min = (sy_center - r_ceil).max(0);
        let sy_max = (sy_center + r_ceil).min(src.height as i32 - 1);
        if sy_min > sy_max {
            continue;
        }
        for ox in 0..out_w as i32 {
            let sx_center = ox - pad;
            let sx_min = (sx_center - r_ceil).max(0);
            let sx_max = (sx_center + r_ceil).min(src.width as i32 - 1);
            if sx_min > sx_max {
                continue;
            }
            let mut max_a = 0u8;
            for sy in sy_min..=sy_max {
                let dy = (sy - sy_center) as f32;
                let row_off = (sy as u32 * src.width) as usize;
                for sx in sx_min..=sx_max {
                    let dx = (sx - sx_center) as f32;
                    if dx * dx + dy * dy <= r_sq {
                        let a = src.alpha[row_off + sx as usize];
                        if a > max_a {
                            max_a = a;
                            if max_a == 255 {
                                break;
                            }
                        }
                    }
                }
                if max_a == 255 {
                    break;
                }
            }
            out[(oy as u32 * out_w + ox as u32) as usize] = max_a;
        }
    }

    GlyphMask {
        x: src.x - pad,
        y: src.y + pad,
        width: out_w,
        height: out_h,
        alpha: out,
    }
}
