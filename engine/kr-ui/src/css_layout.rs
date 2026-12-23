// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Pure-Rust CSS parser, cascade, flexbox/block/absolute layout engine, and DOM paint pass
// driving the real `kr-ui` DOM tree from `body.html` + `ua.kst` / `frvr.kst` / `io.kst` / CSS.
//
// Lifted engine attribution (from crates/kr-ui/src/{css,style,layout,paint}.rs and _meta/crate-attribution.tsv):
// - 0x10bcb80: kr_ui::css::selector (crates/kr-ui/src/css/selector.rs:148) — CSS selector matching
// - 0x12ddd10: kr_ui::style         (crates/kr-ui/src/style.rs:403)        — Cascade & computed style
// - 0x11fa490: kr_ui::layout        (crates/kr-ui/src/layout.rs:324)       — Block/inline/flex layout
// - 0x1225470: kr_ui::layout        (crates/kr-ui/src/layout.rs:1263)      — Flex/positioned layout
// - 0x12065e0: kr_ui::layout        (crates/kr-ui/src/layout.rs:5244)      — Layout box solver
// - 0x10f2d20: kr_ui::paint         (crates/kr-ui/src/paint.rs:317)        — DOM paint list builder
// - 0x11457a0: kr_ui::paint         (crates/kr-ui/src/paint.rs:1774)       — Text & image paint pass

use super::html_parse::{DomDocument, NodeId, NodeKind};
use super::kst::{KstCombinator, KstStylesheet};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Combinator {
    None,
    Descendant,
    Child,
}

#[derive(Debug, Clone)]
pub struct SelectorPart {
    pub combinator: Combinator,
    pub tag: Option<String>,
    pub id: Option<String>,
    pub classes: Vec<String>,
    pub attrs: Vec<String>,
    pub universal: bool,
    pub pseudo: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Selector {
    pub parts: Vec<SelectorPart>,
    pub specificity: (u16, u16, u16),
}

#[derive(Debug, Clone)]
pub struct Declaration {
    pub property: String,
    pub value: String,
    pub important: bool,
}

#[derive(Debug, Clone)]
pub struct CssRule {
    pub selectors: Vec<Selector>,
    pub declarations: Vec<Declaration>,
    pub order: usize,
}

#[derive(Debug, Clone, Default)]
pub struct CssStylesheet {
    pub rules: Vec<CssRule>,
    pub root_vars: HashMap<String, String>,
}

impl CssStylesheet {
    pub fn new() -> Self {
        Self::default()
    }

    /// Import all decoded rules from a binary `KRS1` stylesheet (`ua.kst`, `frvr.kst`, `io.kst`).
    pub fn extend_from_kst(&mut self, kst: &KstStylesheet) {
        for r in &kst.rules {
            let mut selectors = Vec::new();
            for ks in &r.selectors {
                let mut parts = Vec::new();
                let mut spec = (0u16, 0u16, 0u16);
                let mut skip = false;
                for kp in &ks.parts {
                    if !kp.pseudos.is_empty() {
                        // Skip hover/active/before/after rules during static cascade
                        let has_non_root = kp.pseudos.iter().any(|p| p != "root");
                        if has_non_root {
                            skip = true;
                            break;
                        }
                    }
                    let comb = match kp.combinator {
                        KstCombinator::None => Combinator::None,
                        KstCombinator::Child => Combinator::Child,
                        _ => Combinator::Descendant,
                    };
                    if kp.id.is_some() {
                        spec.0 += 1;
                    }
                    spec.1 += kp.classes.len() as u16 + kp.attrs.len() as u16;
                    if kp.tag.is_some() {
                        spec.2 += 1;
                    }
                    parts.push(SelectorPart {
                        combinator: comb,
                        tag: kp.tag.clone(),
                        id: kp.id.clone(),
                        classes: kp.classes.clone(),
                        attrs: kp.attrs.iter().map(|a| a.name.clone()).collect(),
                        universal: kp.universal,
                        pseudo: kp.pseudos.first().cloned(),
                    });
                }
                if !skip && !parts.is_empty() {
                    selectors.push(Selector {
                        parts,
                        specificity: spec,
                    });
                }
            }
            if selectors.is_empty() {
                continue;
            }
            let declarations: Vec<Declaration> = r
                .declarations
                .iter()
                .map(|d| Declaration {
                    property: d.property.to_ascii_lowercase(),
                    value: d.value.clone(),
                    important: d.important,
                })
                .collect();
            self.collect_root_vars(&selectors, &declarations);
            let order = self.rules.len();
            self.rules.push(CssRule {
                selectors,
                declarations,
                order,
            });
        }
    }

    /// Parse standard CSS text (such as `main.css` or inline rule blocks) and append to this sheet.
    pub fn parse_css(&mut self, css: &str) {
        let stripped = strip_css_comments(css);
        let bytes = stripped.as_bytes();
        let len = bytes.len();
        let mut pos = 0usize;

        while pos < len {
            while pos < len && bytes[pos].is_ascii_whitespace() {
                pos += 1;
            }
            if pos >= len {
                break;
            }
            // Skip @-rules (@font-face, @keyframes, @media, @import)
            if bytes[pos] == b'@' {
                while pos < len && bytes[pos] != b'{' && bytes[pos] != b';' {
                    pos += 1;
                }
                if pos < len && bytes[pos] == b';' {
                    pos += 1;
                } else if pos < len && bytes[pos] == b'{' {
                    pos += 1;
                    let mut depth = 1usize;
                    while pos < len && depth > 0 {
                        if bytes[pos] == b'{' {
                            depth += 1;
                        } else if bytes[pos] == b'}' {
                            depth -= 1;
                        }
                        pos += 1;
                    }
                }
                continue;
            }

            let sel_start = pos;
            while pos < len && bytes[pos] != b'{' && bytes[pos] != b'}' {
                pos += 1;
            }
            if pos >= len || bytes[pos] != b'{' {
                pos += 1;
                continue;
            }
            let sel_text = stripped[sel_start..pos].trim();
            pos += 1; // skip '{'

            let body_start = pos;
            let mut depth = 1usize;
            while pos < len && depth > 0 {
                if bytes[pos] == b'{' {
                    depth += 1;
                } else if bytes[pos] == b'}' {
                    depth -= 1;
                }
                if depth > 0 {
                    pos += 1;
                }
            }
            let body_text = &stripped[body_start..pos];
            if pos < len {
                pos += 1; // skip '}'
            }

            let selectors = parse_selector_list(sel_text);
            if selectors.is_empty() {
                continue;
            }
            let declarations = parse_declarations(body_text);
            if declarations.is_empty() {
                continue;
            }
            self.collect_root_vars(&selectors, &declarations);
            let order = self.rules.len();
            self.rules.push(CssRule {
                selectors,
                declarations,
                order,
            });
        }
    }

    fn collect_root_vars(&mut self, selectors: &[Selector], decls: &[Declaration]) {
        let is_root = selectors.iter().any(|s| {
            s.parts.len() == 1
                && (s.parts[0].pseudo.as_deref() == Some("root")
                    || s.parts[0].tag.as_deref() == Some("html")
                    || s.parts[0].tag.as_deref() == Some("body"))
        });
        if is_root {
            for d in decls {
                if d.property.starts_with("--") {
                    self.root_vars.insert(d.property.clone(), d.value.clone());
                }
            }
        }
    }

    /// Number of parsed CSS rules.
    pub fn rule_count(&self) -> usize {
        self.rules.len()
    }
}

fn strip_css_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let bytes = css.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(bytes.len());
        } else {
            out.push(bytes[i] as char);
            i += 1;
        }
    }
    out
}

fn parse_selector_list(text: &str) -> Vec<Selector> {
    let mut out = Vec::new();
    for raw in text.split(',') {
        let s = raw.trim();
        if s.is_empty() {
            continue;
        }
        if let Some(sel) = parse_single_selector(s) {
            out.push(sel);
        }
    }
    out
}

fn parse_single_selector(s: &str) -> Option<Selector> {
    let mut parts = Vec::new();
    let mut spec = (0u16, 0u16, 0u16);
    let mut pending_comb = Combinator::None;

    let tokens: Vec<&str> = s.split_whitespace().collect();
    for tok in tokens {
        if tok == ">" {
            pending_comb = Combinator::Child;
            continue;
        }
        if tok == "+" || tok == "~" {
            return None;
        }
        // Skip pseudo-elements/hover/focus/active/etc except :root
        let mut base = tok;
        let mut pseudo: Option<String> = None;
        if let Some(idx) = tok.find(':') {
            let p = &tok[idx + 1..];
            if p == "root" {
                pseudo = Some("root".to_string());
                base = &tok[..idx];
            } else {
                return None;
            }
        }
        // Extract attribute selectors like [hidden] or [type=number]
        let mut attrs = Vec::new();
        if let Some(idx) = base.find('[') {
            if let Some(end) = base[idx + 1..].find(']') {
                let inner = &base[idx + 1..idx + 1 + end];
                let attr_name = inner.split('=').next().unwrap_or("").trim().to_ascii_lowercase();
                if !attr_name.is_empty() {
                    attrs.push(attr_name);
                }
            }
            base = &base[..idx];
            spec.1 += 1;
        }

        let mut part = SelectorPart {
            combinator: if parts.is_empty() {
                Combinator::None
            } else if pending_comb == Combinator::None {
                Combinator::Descendant
            } else {
                pending_comb
            },
            tag: None,
            id: None,
            classes: Vec::new(),
            attrs,
            universal: false,
            pseudo,
        };
        pending_comb = Combinator::None;

        if base == "*" {
            part.universal = true;
        } else if !base.is_empty() {
            // Split compound selector: tag#id.cls1.cls2
            let mut cur_kind = b't';
            let mut buf = String::new();
            let flush = |kind: u8,
                         buf: &mut String,
                         part: &mut SelectorPart,
                         spec: &mut (u16, u16, u16)| {
                if buf.is_empty() {
                    return;
                }
                match kind {
                    b'#' => {
                        part.id = Some(buf.clone());
                        spec.0 += 1;
                    }
                    b'.' => {
                        part.classes.push(buf.clone());
                        spec.1 += 1;
                    }
                    _ => {
                        part.tag = Some(buf.to_ascii_lowercase());
                        spec.2 += 1;
                    }
                }
                buf.clear();
            };
            for ch in base.chars() {
                if ch == '#' || ch == '.' {
                    flush(cur_kind, &mut buf, &mut part, &mut spec);
                    cur_kind = ch as u8;
                } else {
                    buf.push(ch);
                }
            }
            flush(cur_kind, &mut buf, &mut part, &mut spec);
        }

        parts.push(part);
    }

    if parts.is_empty() {
        None
    } else {
        Some(Selector {
            parts,
            specificity: spec,
        })
    }
}

pub fn parse_declarations(body: &str) -> Vec<Declaration> {
    let mut out = Vec::new();
    for item in body.split(';') {
        let Some((k, v)) = item.split_once(':') else {
            continue;
        };
        let prop = k.trim().to_ascii_lowercase();
        if prop.is_empty() {
            continue;
        }
        let mut val = v.trim();
        let mut important = false;
        if let Some(stripped) = val.strip_suffix("!important") {
            important = true;
            val = stripped.trim();
        }
        out.push(Declaration {
            property: prop,
            value: val.to_string(),
            important,
        });
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayMode {
    None,
    Block,
    Inline,
    InlineBlock,
    Flex,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PositionMode {
    Static,
    Relative,
    Absolute,
    Fixed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlexDir {
    Row,
    Column,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JustifyContent {
    FlexStart,
    Center,
    FlexEnd,
    SpaceBetween,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlignItems {
    Stretch,
    FlexStart,
    Center,
    FlexEnd,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Length {
    Auto,
    Px(f32),
    Pct(f32),
    Vw(f32),
    Vh(f32),
}

impl Length {
    fn resolve(self, parent: f32, vw: f32, vh: f32) -> Option<f32> {
        match self {
            Length::Auto => None,
            Length::Px(v) => Some(v),
            Length::Pct(p) => Some(parent * (p / 100.0)),
            Length::Vw(v) => Some(vw * (v / 100.0)),
            Length::Vh(v) => Some(vh * (v / 100.0)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontFamily {
    OdeToIdleGaming,
    ChakraPetch,
}

#[derive(Debug, Clone)]
pub struct ComputedStyle {
    pub display: DisplayMode,
    pub position: PositionMode,
    pub visible: bool,
    pub opacity: f32,
    pub z_index: i32,
    pub top: Length,
    pub right: Length,
    pub bottom: Length,
    pub left: Length,
    pub width: Length,
    pub height: Length,
    pub margin: [f32; 4],  // top, right, bottom, left
    pub padding: [f32; 4], // top, right, bottom, left
    pub background_color: [f32; 4],
    pub border_width: f32,
    pub border_color: [f32; 4],
    pub border_left_width: f32,
    pub border_left_color: [f32; 4],
    pub border_bottom_width: f32,
    pub border_bottom_color: [f32; 4],
    pub color: [f32; 4],
    pub font_size: f32,
    pub font_family: FontFamily,
    pub text_align: TextAlign,
    pub text_shadow: bool,
    pub uppercase: bool,
    pub flex_dir: FlexDir,
    pub justify_content: JustifyContent,
    pub align_items: AlignItems,
    pub gap: f32,
    pub translate_x_pct: f32,
    pub translate_y_pct: f32,
}

impl Default for ComputedStyle {
    fn default() -> Self {
        Self {
            display: DisplayMode::Block,
            position: PositionMode::Static,
            visible: true,
            opacity: 1.0,
            z_index: 0,
            top: Length::Auto,
            right: Length::Auto,
            bottom: Length::Auto,
            left: Length::Auto,
            width: Length::Auto,
            height: Length::Auto,
            margin: [0.0; 4],
            padding: [0.0; 4],
            background_color: [0.0, 0.0, 0.0, 0.0],
            border_width: 0.0,
            border_color: [0.0, 0.0, 0.0, 0.0],
            border_left_width: 0.0,
            border_left_color: [0.0, 0.0, 0.0, 0.0],
            border_bottom_width: 0.0,
            border_bottom_color: [0.0, 0.0, 0.0, 0.0],
            color: [1.0, 1.0, 1.0, 1.0],
            font_size: 16.0,
            font_family: FontFamily::OdeToIdleGaming,
            text_align: TextAlign::Left,
            text_shadow: false,
            uppercase: false,
            flex_dir: FlexDir::Row,
            justify_content: JustifyContent::FlexStart,
            align_items: AlignItems::Stretch,
            gap: 0.0,
            translate_x_pct: 0.0,
            translate_y_pct: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct LayoutBox {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// Paint command emitted by the real `kr-ui` DOM paint pass.
#[derive(Debug, Clone)]
pub enum DomPaintCmd {
    Rect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        color: [f32; 4],
        z: i32,
        order: usize,
    },
    Border {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        thickness: f32,
        color: [f32; 4],
        z: i32,
        order: usize,
    },
    Image {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        src: String,
        tint: [f32; 4],
        z: i32,
        order: usize,
    },
    Text {
        x: f32,
        y: f32,
        font_size: f32,
        text: String,
        color: [f32; 4],
        shadow: bool,
        font: FontFamily,
        z: i32,
        order: usize,
    },
}

/// Computed layout & paint result for a `DomDocument` + `CssStylesheet`.
pub struct DomLayoutEngine {
    pub styles: Vec<ComputedStyle>,
    pub boxes: Vec<LayoutBox>,
}

impl DomLayoutEngine {
    // PORT of IDA 0x12ddd10 (style.rs:403) + IDA 0x118e3a0/0x11fa490/0x1225470/0x12065e0 (layout.rs)
    /// Run style cascade + layout over `doc` using `sheet` for viewport `(vw, vh)`.
    pub fn compute(doc: &DomDocument, sheet: &CssStylesheet, vw: f32, vh: f32) -> Self {
        let n = doc.nodes.len();
        let mut styles = vec![ComputedStyle::default(); n];
        let mut boxes = vec![LayoutBox::default(); n];

        boxes[doc.root] = LayoutBox {
            x: 0.0,
            y: 0.0,
            w: vw,
            h: vh,
        };

        // 1. Style cascade (top-down for inheritance)
        for &ch in &doc.nodes[doc.root].children {
            compute_style_recursive(doc, sheet, ch, &ComputedStyle::default(), &mut styles, vw, vh);
        }

        // 2. Layout pass (top-down box computation)
        layout_children(
            doc,
            doc.root,
            boxes[doc.root],
            &styles,
            &mut boxes,
            vw,
            vh,
        );

        Self { styles, boxes }
    }

    // PORT of IDA 0x10f2d20 (paint.rs:317) + IDA 0x11457a0 (paint.rs:1774) + IDA 0x110c210 (paint.rs:3778)
    /// Paint the laid-out DOM into z-index sorted `DomPaintCmd`s.
    pub fn paint(&self, doc: &DomDocument) -> Vec<DomPaintCmd> {
        let mut cmds = Vec::new();
        let mut order = 0usize;
        self.paint_node(doc, doc.root, 0, 1.0, &mut cmds, &mut order);
        cmds.sort_by_key(|c| match c {
            DomPaintCmd::Rect { z, order, .. }
            | DomPaintCmd::Border { z, order, .. }
            | DomPaintCmd::Image { z, order, .. }
            | DomPaintCmd::Text { z, order, .. } => (*z, *order),
        });
        cmds
    }

    fn paint_node(
        &self,
        doc: &DomDocument,
        node_id: NodeId,
        inherited_z: i32,
        inherited_alpha: f32,
        cmds: &mut Vec<DomPaintCmd>,
        order: &mut usize,
    ) {
        let node = &doc.nodes[node_id];
        match &node.kind {
            NodeKind::Document => {
                for &ch in &node.children {
                    self.paint_node(doc, ch, inherited_z, inherited_alpha, cmds, order);
                }
            }
            NodeKind::Element { tag, .. } => {
                let st = &self.styles[node_id];
                if st.display == DisplayMode::None || !st.visible || st.opacity <= 0.001 {
                    return;
                }
                let alpha = (inherited_alpha * st.opacity).clamp(0.0, 1.0);
                let z = if st.z_index != 0 {
                    st.z_index
                } else {
                    inherited_z
                };
                let b = self.boxes[node_id];

                // Background
                if st.background_color[3] > 0.001 && b.w > 0.0 && b.h > 0.0 {
                    let mut col = st.background_color;
                    col[3] *= alpha;
                    cmds.push(DomPaintCmd::Rect {
                        x: b.x,
                        y: b.y,
                        w: b.w,
                        h: b.h,
                        color: col,
                        z,
                        order: next_order(order),
                    });
                }

                // Borders
                if st.border_width > 0.0 && st.border_color[3] > 0.001 && b.w > 0.0 && b.h > 0.0 {
                    let mut col = st.border_color;
                    col[3] *= alpha;
                    cmds.push(DomPaintCmd::Border {
                        x: b.x,
                        y: b.y,
                        w: b.w,
                        h: b.h,
                        thickness: st.border_width,
                        color: col,
                        z,
                        order: next_order(order),
                    });
                }
                if st.border_left_width > 0.0 && st.border_left_color[3] > 0.001 && b.h > 0.0 {
                    let mut col = st.border_left_color;
                    col[3] *= alpha;
                    cmds.push(DomPaintCmd::Rect {
                        x: b.x,
                        y: b.y,
                        w: st.border_left_width,
                        h: b.h,
                        color: col,
                        z,
                        order: next_order(order),
                    });
                }
                if st.border_bottom_width > 0.0 && st.border_bottom_color[3] > 0.001 && b.w > 0.0 {
                    let mut col = st.border_bottom_color;
                    col[3] *= alpha;
                    cmds.push(DomPaintCmd::Rect {
                        x: b.x,
                        y: b.y + b.h - st.border_bottom_width,
                        w: b.w,
                        h: st.border_bottom_width,
                        color: col,
                        z,
                        order: next_order(order),
                    });
                }

                // <img> element
                if tag == "img" {
                    if let Some(src) = node.get_attr("src") {
                        if !src.is_empty() && b.w > 0.0 && b.h > 0.0 {
                            cmds.push(DomPaintCmd::Image {
                                x: b.x,
                                y: b.y,
                                w: b.w,
                                h: b.h,
                                src: src.to_string(),
                                tint: [1.0, 1.0, 1.0, alpha],
                                z,
                                order: next_order(order),
                            });
                        }
                    }
                }

                // <input placeholder="..."> text
                if tag == "input" {
                    let display_txt = node
                        .get_attr("value")
                        .filter(|v| !v.is_empty())
                        .or_else(|| node.get_attr("placeholder"))
                        .unwrap_or("");
                    if !display_txt.is_empty() {
                        let mut col = st.color;
                        col[3] *= alpha * 0.7;
                        cmds.push(DomPaintCmd::Text {
                            x: b.x + st.padding[3].max(6.0),
                            y: b.y + st.padding[0].max(4.0),
                            font_size: st.font_size,
                            text: display_txt.to_string(),
                            color: col,
                            shadow: st.text_shadow,
                            font: st.font_family,
                            z,
                            order: next_order(order),
                        });
                    }
                }

                for &ch in &node.children {
                    self.paint_node(doc, ch, z, alpha, cmds, order);
                }
            }
            NodeKind::Text(ref raw_text) => {
                if raw_text.is_empty() {
                    return;
                }
                let Some(parent_id) = node.parent else {
                    return;
                };
                let st = &self.styles[parent_id];
                if st.display == DisplayMode::None || !st.visible {
                    return;
                }
                let b = self.boxes[node_id];
                let text = if st.uppercase {
                    raw_text.to_ascii_uppercase()
                } else {
                    raw_text.clone()
                };
                let mut col = st.color;
                col[3] *= inherited_alpha;
                // One paint command per line, using the same line breaking as the measure pass.
                let lh = text_line_height(st.font_size, st.font_family);
                for (i, line) in text_lines(&text, st.font_size, st.font_family, b.w + 0.5)
                    .into_iter()
                    .enumerate()
                {
                    cmds.push(DomPaintCmd::Text {
                        x: b.x,
                        y: b.y + lh * i as f32,
                        font_size: st.font_size,
                        text: line,
                        color: col,
                        shadow: st.text_shadow,
                        font: st.font_family,
                        z: inherited_z,
                        order: next_order(order),
                    });
                }
            }
        }
    }
}

fn next_order(order: &mut usize) -> usize {
    let o = *order;
    *order += 1;
    o
}

fn selector_matches(doc: &DomDocument, node_id: NodeId, sel: &Selector) -> bool {
    let Some(last) = sel.parts.last() else {
        return false;
    };
    if !part_matches(doc, node_id, last) {
        return false;
    }
    let mut cur_node = node_id;
    for i in (0..sel.parts.len() - 1).rev() {
        let next_comb = sel.parts[i + 1].combinator;
        let part = &sel.parts[i];
        match next_comb {
            Combinator::Child => {
                let Some(p) = doc.nodes[cur_node].parent else {
                    return false;
                };
                if !part_matches(doc, p, part) {
                    return false;
                }
                cur_node = p;
            }
            Combinator::Descendant | Combinator::None => {
                let mut found = None;
                let mut p = doc.nodes[cur_node].parent;
                while let Some(pid) = p {
                    if part_matches(doc, pid, part) {
                        found = Some(pid);
                        break;
                    }
                    p = doc.nodes[pid].parent;
                }
                if let Some(pid) = found {
                    cur_node = pid;
                } else {
                    return false;
                }
            }
        }
    }
    true
}

fn part_matches(doc: &DomDocument, node_id: NodeId, part: &SelectorPart) -> bool {
    let node = &doc.nodes[node_id];
    let NodeKind::Element {
        tag, id, classes, ..
    } = &node.kind
    else {
        return false;
    };
    if let Some(ref req_tag) = part.tag {
        if tag != req_tag {
            return false;
        }
    }
    if let Some(ref req_id) = part.id {
        if id.as_deref() != Some(req_id.as_str()) {
            return false;
        }
    }
    if part.pseudo.as_deref() == Some("root") {
        return false;
    }
    if part.tag.is_none()
        && part.id.is_none()
        && part.classes.is_empty()
        && part.attrs.is_empty()
        && !part.universal
    {
        return false;
    }
    for req_attr in &part.attrs {
        if node.get_attr(req_attr).is_none() {
            return false;
        }
    }
    for req_cls in &part.classes {
        if !classes.iter().any(|c| c == req_cls) {
            return false;
        }
    }
    true
}

fn compute_style_recursive(
    doc: &DomDocument,
    sheet: &CssStylesheet,
    node_id: NodeId,
    parent_style: &ComputedStyle,
    styles: &mut [ComputedStyle],
    vw: f32,
    vh: f32,
) {
    let mut st = ComputedStyle {
        color: parent_style.color,
        font_size: parent_style.font_size,
        font_family: parent_style.font_family,
        text_align: parent_style.text_align,
        text_shadow: parent_style.text_shadow,
        visible: parent_style.visible,
        uppercase: parent_style.uppercase,
        ..ComputedStyle::default()
    };

    // Default inline display for inline tags
    if let Some(tag) = doc.nodes[node_id].tag() {
        st.display = match tag {
            "span" | "a" | "i" | "b" | "strong" | "em" => DisplayMode::Inline,
            "img" | "input" | "canvas" => DisplayMode::InlineBlock,
            "script" | "style" | "meta" | "link" | "head" => DisplayMode::None,
            _ => DisplayMode::Block,
        };
    }

    if matches!(doc.nodes[node_id].kind, NodeKind::Element { .. }) {
        // Gather matching stylesheet rules sorted by (important, specificity, order)
        let mut matched: Vec<((bool, (u16, u16, u16), usize), &Declaration)> = Vec::new();
        for rule in &sheet.rules {
            let mut best_spec: Option<(u16, u16, u16)> = None;
            for sel in &rule.selectors {
                if selector_matches(doc, node_id, sel) {
                    best_spec = Some(match best_spec {
                        Some(prev) => prev.max(sel.specificity),
                        None => sel.specificity,
                    });
                }
            }
            if let Some(spec) = best_spec {
                for decl in &rule.declarations {
                    matched.push(((decl.important, spec, rule.order), decl));
                }
            }
        }
        matched.sort_by_key(|(k, _)| *k);

        for (_, decl) in matched {
            let resolved = resolve_vars(&decl.value, &sheet.root_vars);
            apply_declaration(&mut st, &decl.property, &resolved, parent_style.font_size, vw, vh);
        }

        // Inline style="..." overrides stylesheet rules (except !important)
        let inline = doc.nodes[node_id].inline_style();
        if !inline.is_empty() {
            for decl in parse_declarations(inline) {
                let resolved = resolve_vars(&decl.value, &sheet.root_vars);
                apply_declaration(&mut st, &decl.property, &resolved, parent_style.font_size, vw, vh);
            }
        }
    }

    styles[node_id] = st.clone();
    if st.display == DisplayMode::None {
        return;
    }

    for &ch in &doc.nodes[node_id].children {
        compute_style_recursive(doc, sheet, ch, &st, styles, vw, vh);
    }
}

fn resolve_vars(val: &str, vars: &HashMap<String, String>) -> String {
    if !val.contains("var(") {
        return val.to_string();
    }
    let mut out = val.to_string();
    for _ in 0..4 {
        let Some(start) = out.find("var(") else {
            break;
        };
        let rest = &out[start + 4..];
        let Some(end_rel) = rest.find(')') else {
            break;
        };
        let inner = &rest[..end_rel];
        let (var_name, fallback) = match inner.split_once(',') {
            Some((n, f)) => (n.trim(), Some(f.trim())),
            None => (inner.trim(), None),
        };
        let replacement = vars
            .get(var_name)
            .map(|s| s.as_str())
            .or(fallback)
            .unwrap_or("")
            .to_string();
        out.replace_range(start..start + 4 + end_rel + 1, &replacement);
    }
    out
}

fn apply_declaration(
    st: &mut ComputedStyle,
    prop: &str,
    val: &str,
    parent_font_px: f32,
    vw: f32,
    vh: f32,
) {
    let v = val.trim();
    match prop {
        "display" => {
            st.display = match v {
                "none" => DisplayMode::None,
                "flex" | "inline-flex" => DisplayMode::Flex,
                "inline" => DisplayMode::Inline,
                "inline-block" | "table" => DisplayMode::InlineBlock,
                _ => DisplayMode::Block,
            };
        }
        "position" => {
            st.position = match v {
                "absolute" => PositionMode::Absolute,
                "fixed" => PositionMode::Fixed,
                "relative" => PositionMode::Relative,
                _ => PositionMode::Static,
            };
        }
        "visibility" => {
            st.visible = v != "hidden" && v != "collapse";
        }
        "opacity" => {
            if let Ok(o) = v.parse::<f32>() {
                st.opacity = o.clamp(0.0, 1.0);
            }
        }
        "z-index" => {
            if let Ok(z) = v.parse::<i64>() {
                st.z_index = z.clamp(-1_000_000, 1_000_000) as i32;
            }
        }
        "top" => st.top = parse_length(v, st.font_size),
        "right" => st.right = parse_length(v, st.font_size),
        "bottom" => st.bottom = parse_length(v, st.font_size),
        "left" => st.left = parse_length(v, st.font_size),
        "width" => st.width = parse_length(v, st.font_size),
        "height" => st.height = parse_length(v, st.font_size),
        "margin" => {
            let m = parse_box_edges(v, st.font_size, vw, vh);
            st.margin = m;
        }
        "margin-top" => st.margin[0] = parse_px_len(v, st.font_size, vw, vh),
        "margin-right" => st.margin[1] = parse_px_len(v, st.font_size, vw, vh),
        "margin-bottom" => st.margin[2] = parse_px_len(v, st.font_size, vw, vh),
        "margin-left" => st.margin[3] = parse_px_len(v, st.font_size, vw, vh),
        "padding" => {
            let p = parse_box_edges(v, st.font_size, vw, vh);
            st.padding = p;
        }
        "padding-top" => st.padding[0] = parse_px_len(v, st.font_size, vw, vh),
        "padding-right" => st.padding[1] = parse_px_len(v, st.font_size, vw, vh),
        "padding-bottom" => st.padding[2] = parse_px_len(v, st.font_size, vw, vh),
        "padding-left" => st.padding[3] = parse_px_len(v, st.font_size, vw, vh),
        "background-color" | "background" => {
            if let Some(col) = parse_color(v) {
                st.background_color = col;
            }
        }
        "color" => {
            if let Some(col) = parse_color(v) {
                st.color = col;
            }
        }
        "border" => {
            let (bw, bc) = parse_border_shorthand(v, st.font_size);
            st.border_width = bw;
            if let Some(c) = bc {
                st.border_color = c;
            }
        }
        "border-left" => {
            let (bw, bc) = parse_border_shorthand(v, st.font_size);
            st.border_left_width = bw;
            if let Some(c) = bc {
                st.border_left_color = c;
            }
        }
        "border-bottom" => {
            let (bw, bc) = parse_border_shorthand(v, st.font_size);
            st.border_bottom_width = bw;
            if let Some(c) = bc {
                st.border_bottom_color = c;
            }
        }
        "border-color" => {
            if let Some(c) = parse_color(v) {
                st.border_color = c;
            }
        }
        "border-width" => {
            st.border_width = parse_px_len(v, st.font_size, vw, vh);
        }
        "font-size" => {
            let px = parse_px_len(v, parent_font_px, vw, vh);
            if px > 1.0 {
                st.font_size = px;
            }
        }
        "font-family" => {
            let lc = v.to_ascii_lowercase();
            if lc.contains("chakra") || lc.contains("sans") || lc.contains("roboto") {
                st.font_family = FontFamily::ChakraPetch;
            } else {
                st.font_family = FontFamily::OdeToIdleGaming;
            }
        }
        "text-align" => {
            st.text_align = match v {
                "center" => TextAlign::Center,
                "right" => TextAlign::Right,
                _ => TextAlign::Left,
            };
        }
        "text-shadow" => {
            st.text_shadow = v != "none" && v != "unset";
        }
        "text-transform" => {
            st.uppercase = v == "uppercase";
        }
        "flex-direction" => {
            st.flex_dir = if v.starts_with("column") {
                FlexDir::Column
            } else {
                FlexDir::Row
            };
        }
        "justify-content" => {
            st.justify_content = match v {
                "center" => JustifyContent::Center,
                "flex-end" | "end" | "right" => JustifyContent::FlexEnd,
                "space-between" => JustifyContent::SpaceBetween,
                _ => JustifyContent::FlexStart,
            };
        }
        "align-items" => {
            st.align_items = match v {
                "center" => AlignItems::Center,
                "flex-start" | "start" => AlignItems::FlexStart,
                "flex-end" | "end" => AlignItems::FlexEnd,
                _ => AlignItems::Stretch,
            };
        }
        "gap" | "column-gap" | "row-gap" => {
            st.gap = parse_px_len(v, st.font_size, vw, vh);
        }
        "transform" => {
            if let Some(idx) = v.find("translate(") {
                if let Some(end) = v[idx + 10..].find(')') {
                    let args = &v[idx + 10..idx + 10 + end];
                    let parts: Vec<&str> = args.split(',').collect();
                    if let Some(tx) = parts.first() {
                        if let Some(p) = tx.trim().strip_suffix('%') {
                            st.translate_x_pct = p.trim().parse().unwrap_or(0.0);
                        }
                    }
                    if let Some(ty) = parts.get(1) {
                        if let Some(p) = ty.trim().strip_suffix('%') {
                            st.translate_y_pct = p.trim().parse().unwrap_or(0.0);
                        }
                    }
                }
            } else if let Some(idx) = v.find("translateX(") {
                if let Some(end) = v[idx + 11..].find(')') {
                    let arg = v[idx + 11..idx + 11 + end].trim();
                    if let Some(p) = arg.strip_suffix('%') {
                        st.translate_x_pct = p.trim().parse().unwrap_or(0.0);
                    }
                }
            } else if let Some(idx) = v.find("translateY(") {
                if let Some(end) = v[idx + 11..].find(')') {
                    let arg = v[idx + 11..idx + 11 + end].trim();
                    if let Some(p) = arg.strip_suffix('%') {
                        st.translate_y_pct = p.trim().parse().unwrap_or(0.0);
                    }
                }
            }
        }
        _ => {}
    }
}

fn parse_length(v: &str, em_px: f32) -> Length {
    let s = v.trim();
    if s.is_empty() || s == "auto" || s == "unset" || s == "initial" || s == "fit-content" {
        return Length::Auto;
    }
    if let Some(n) = s.strip_suffix("px") {
        return n.trim().parse::<f32>().map(Length::Px).unwrap_or(Length::Auto);
    }
    if let Some(n) = s.strip_suffix('%') {
        return n.trim().parse::<f32>().map(Length::Pct).unwrap_or(Length::Auto);
    }
    if let Some(n) = s.strip_suffix("vw") {
        return n.trim().parse::<f32>().map(Length::Vw).unwrap_or(Length::Auto);
    }
    if let Some(n) = s.strip_suffix("vh") {
        return n.trim().parse::<f32>().map(Length::Vh).unwrap_or(Length::Auto);
    }
    if let Some(n) = s.strip_suffix("rem") {
        return n
            .trim()
            .parse::<f32>()
            .map(|x| Length::Px(x * 16.0))
            .unwrap_or(Length::Auto);
    }
    if let Some(n) = s.strip_suffix("em") {
        return n
            .trim()
            .parse::<f32>()
            .map(|x| Length::Px(x * em_px))
            .unwrap_or(Length::Auto);
    }
    if let Ok(n) = s.parse::<f32>() {
        return Length::Px(n);
    }
    Length::Auto
}

fn parse_px_len(v: &str, em_px: f32, vw: f32, vh: f32) -> f32 {
    parse_length(v, em_px).resolve(vw, vw, vh).unwrap_or(0.0)
}

fn parse_box_edges(v: &str, em_px: f32, vw: f32, vh: f32) -> [f32; 4] {
    let vals: Vec<f32> = v
        .split_whitespace()
        .map(|p| parse_px_len(p, em_px, vw, vh))
        .collect();
    match vals.len() {
        1 => [vals[0], vals[0], vals[0], vals[0]],
        2 => [vals[0], vals[1], vals[0], vals[1]],
        3 => [vals[0], vals[1], vals[2], vals[1]],
        4 => [vals[0], vals[1], vals[2], vals[3]],
        _ => [0.0; 4],
    }
}

fn parse_border_shorthand(v: &str, em_px: f32) -> (f32, Option<[f32; 4]>) {
    let mut width = 0.0f32;
    let mut color = None;
    let trimmed = v.trim();
    if trimmed == "none" || trimmed == "0" {
        return (0.0, None);
    }
    // Check for rgba(...) or rgb(...) at the end
    if let Some(idx) = trimmed.find("rgb") {
        color = parse_color(&trimmed[idx..]);
    }
    for tok in trimmed.split_whitespace() {
        if tok.ends_with("px") || tok.ends_with("em") {
            width = parse_px_len(tok, em_px, 0.0, 0.0);
        } else if color.is_none() && (tok.starts_with('#') || parse_named_color(tok).is_some()) {
            color = parse_color(tok);
        }
    }
    (width, color)
}

pub fn parse_color(raw: &str) -> Option<[f32; 4]> {
    let s = raw.trim();
    if s.is_empty() || s == "none" || s == "transparent" {
        return Some([0.0, 0.0, 0.0, 0.0]);
    }
    if let Some(hex) = s.strip_prefix('#') {
        return parse_hex_color(hex);
    }
    if let Some(inner) = s
        .strip_prefix("rgba(")
        .or_else(|| s.strip_prefix("rgb("))
        .and_then(|r| r.strip_suffix(')'))
    {
        let parts: Vec<&str> = inner.split(',').collect();
        if parts.len() >= 3 {
            let r = parts[0].trim().parse::<f32>().ok()? / 255.0;
            let g = parts[1].trim().parse::<f32>().ok()? / 255.0;
            let b = parts[2].trim().parse::<f32>().ok()? / 255.0;
            let a = parts
                .get(3)
                .and_then(|x| x.trim().parse::<f32>().ok())
                .unwrap_or(1.0);
            return Some([r, g, b, a]);
        }
    }
    // Try extracting a hex or rgba token inside a shorthand `background: ...`
    if let Some(idx) = s.find("rgba(").or_else(|| s.find("rgb(")) {
        if let Some(end) = s[idx..].find(')') {
            let sub = &s[idx..=idx + end];
            if sub.len() < s.len() {
                return parse_color(sub);
            }
        }
    }
    for tok in s.split_whitespace() {
        if let Some(hex) = tok.strip_prefix('#') {
            if let Some(c) = parse_hex_color(hex) {
                return Some(c);
            }
        }
        if let Some(c) = parse_named_color(tok) {
            return Some(c);
        }
    }
    None
}

fn parse_hex_color(hex: &str) -> Option<[f32; 4]> {
    let b = hex.as_bytes();
    match b.len() {
        3 => {
            let r = u8::from_str_radix(&hex[0..1], 16).ok()? * 17;
            let g = u8::from_str_radix(&hex[1..2], 16).ok()? * 17;
            let bl = u8::from_str_radix(&hex[2..3], 16).ok()? * 17;
            Some([r as f32 / 255.0, g as f32 / 255.0, bl as f32 / 255.0, 1.0])
        }
        6 => {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let bl = u8::from_str_radix(&hex[4..6], 16).ok()?;
            Some([r as f32 / 255.0, g as f32 / 255.0, bl as f32 / 255.0, 1.0])
        }
        8 => {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let bl = u8::from_str_radix(&hex[4..6], 16).ok()?;
            let a = u8::from_str_radix(&hex[6..8], 16).ok()?;
            Some([
                r as f32 / 255.0,
                g as f32 / 255.0,
                bl as f32 / 255.0,
                a as f32 / 255.0,
            ])
        }
        _ => None,
    }
}

fn parse_named_color(name: &str) -> Option<[f32; 4]> {
    match name.to_ascii_lowercase().as_str() {
        "white" => Some([1.0, 1.0, 1.0, 1.0]),
        "black" => Some([0.0, 0.0, 0.0, 1.0]),
        "red" => Some([1.0, 0.0, 0.0, 1.0]),
        "green" => Some([0.0, 0.5, 0.0, 1.0]),
        "blue" => Some([0.0, 0.0, 1.0, 1.0]),
        "yellow" => Some([1.0, 1.0, 0.0, 1.0]),
        "gray" | "grey" => Some([0.5, 0.5, 0.5, 1.0]),
        "transparent" => Some([0.0, 0.0, 0.0, 0.0]),
        _ => None,
    }
}

fn line_width(text: &str, fs: f32, fam: FontFamily) -> f32 {
    crate::text_metrics::text_width(text, fs, fam).unwrap_or_else(|| estimate_text_width(text, fs))
}

fn text_line_height(fs: f32, fam: FontFamily) -> f32 {
    crate::text_metrics::line_height(fs, fam).map_or(fs * 1.2, |lh| lh.max(fs * 1.2))
}

/// Break `text` into lines: always at `\n`, and greedily at spaces when `max_w` is finite.
fn text_lines(text: &str, fs: f32, fam: FontFamily, max_w: f32) -> Vec<String> {
    let wrap = max_w.is_finite() && max_w > 0.0;
    let mut out = Vec::new();
    for para in text.split('\n') {
        if !wrap || line_width(para, fs, fam) <= max_w {
            out.push(para.to_string());
            continue;
        }
        let mut cur = String::new();
        for word in para.split(' ') {
            let cand = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
            if cur.is_empty() || line_width(&cand, fs, fam) <= max_w {
                cur = cand;
            } else {
                out.push(std::mem::take(&mut cur));
                cur = word.to_string();
            }
        }
        out.push(cur);
    }
    out
}

fn estimate_text_width(text: &str, font_size: f32) -> f32 {
    let mut w = 0.0f32;
    for ch in text.chars() {
        let factor = match ch {
            ' ' => 0.48,
            'i' | 'I' | 'l' | '!' | '|' | '.' | ',' | ':' | ';' | '\'' => 0.45,
            'm' | 'M' | 'w' | 'W' | '&' => 1.05,
            _ => 0.80,
        };
        w += font_size * factor;
    }
    w
}

/// Measure intrinsic `(width, height)` of a node when `width`/`height` are `auto`.
fn measure_intrinsic(
    doc: &DomDocument,
    node_id: NodeId,
    styles: &[ComputedStyle],
    avail_w: f32,
    vw: f32,
    vh: f32,
) -> (f32, f32) {
    let node = &doc.nodes[node_id];
    match &node.kind {
        NodeKind::Text(ref t) => {
            let (fs, fam) = node
                .parent
                .map(|p| (styles[p].font_size, styles[p].font_family))
                .unwrap_or((16.0, FontFamily::OdeToIdleGaming));
            // Real glyph advances and line height (same numbers the renderer paints with);
            // the width estimate only applies when the font files are unavailable.
            // Explicit newlines always break; words wrap only when the available width is finite.
            let lines = text_lines(t, fs, fam, avail_w);
            let text_w = lines
                .iter()
                .map(|l| line_width(l, fs, fam))
                .fold(0.0f32, f32::max);
            (text_w, text_line_height(fs, fam) * lines.len().max(1) as f32)
        }
        NodeKind::Document => (vw, vh),
        NodeKind::Element { .. } => {
            let st = &styles[node_id];
            if st.display == DisplayMode::None {
                return (0.0, 0.0);
            }
            let explicit_w = st.width.resolve(avail_w, vw, vh);
            let explicit_h = st.height.resolve(vh, vw, vh);
            if let (Some(w), Some(h)) = (explicit_w, explicit_h) {
                return (w, h);
            }
            let pad_x = st.padding[1] + st.padding[3];
            let pad_y = st.padding[0] + st.padding[2];
            let inner_avail_w = explicit_w.unwrap_or(avail_w) - pad_x;

            let mut cw = 0.0f32;
            let mut ch_sum = 0.0f32;
            let mut flow_count = 0usize;
            let (mut row_w, mut row_h, mut row_count) = (0.0f32, 0.0f32, 0usize);

            let is_row = st.display == DisplayMode::Flex && st.flex_dir == FlexDir::Row;

            for &cid in &node.children {
                let cst = &styles[cid];
                if matches!(doc.nodes[cid].kind, NodeKind::Element { .. })
                    && (cst.display == DisplayMode::None
                        || matches!(cst.position, PositionMode::Absolute | PositionMode::Fixed))
                {
                    continue;
                }
                let (iw, ih) = measure_intrinsic(doc, cid, styles, inner_avail_w, vw, vh);
                let mx = cst.margin[1] + cst.margin[3];
                let my = cst.margin[0] + cst.margin[2];
                // Mirror `layout_children`: in a block parent, text and inline(-block) children
                // share a line box, and a block child ends the current line box. The old measure
                // took the max of everything inline, so a block followed by an inline-block was
                // sized as if both sat on one row and the next sibling landed on top of it.
                let is_inline_child = matches!(doc.nodes[cid].kind, NodeKind::Text(_))
                    || (st.display != DisplayMode::Flex
                        && matches!(cst.display, DisplayMode::Inline | DisplayMode::InlineBlock));
                if is_row {
                    if flow_count > 0 {
                        cw += st.gap;
                    }
                    cw += iw + mx;
                    ch_sum = ch_sum.max(ih + my);
                } else if is_inline_child {
                    if row_count > 0 {
                        row_w += st.gap;
                    }
                    row_w += iw + mx;
                    row_h = row_h.max(ih + my);
                    row_count += 1;
                } else {
                    if row_count > 0 {
                        if flow_count > row_count {
                            ch_sum += st.gap;
                        }
                        ch_sum += row_h;
                        cw = cw.max(row_w);
                        row_w = 0.0;
                        row_h = 0.0;
                        row_count = 0;
                    }
                    if flow_count > 0 {
                        ch_sum += st.gap;
                    }
                    cw = cw.max(iw + mx);
                    ch_sum += ih + my;
                }
                flow_count += 1;
            }
            if row_count > 0 {
                if flow_count > row_count {
                    ch_sum += st.gap;
                }
                ch_sum += row_h;
                cw = cw.max(row_w);
            }

            let is_positioned = matches!(st.position, PositionMode::Absolute | PositionMode::Fixed);
            let w = explicit_w.unwrap_or_else(|| {
                if !is_positioned
                    && st.display == DisplayMode::Block
                    && avail_w.is_finite()
                    && avail_w > 0.0
                    && cw == 0.0
                {
                    avail_w
                } else {
                    cw + pad_x
                }
            });
            let h = explicit_h.unwrap_or(ch_sum + pad_y);
            (w, h)
        }
    }
}

fn layout_children(
    doc: &DomDocument,
    parent_id: NodeId,
    parent_box: LayoutBox,
    styles: &[ComputedStyle],
    boxes: &mut [LayoutBox],
    vw: f32,
    vh: f32,
) {
    let pst = &styles[parent_id];
    let content_x = parent_box.x + pst.padding[3];
    let content_y = parent_box.y + pst.padding[0];
    let content_w = (parent_box.w - pst.padding[1] - pst.padding[3]).max(0.0);
    let content_h = (parent_box.h - pst.padding[0] - pst.padding[2]).max(0.0);

    let mut flow_children = Vec::new();
    let mut abs_children = Vec::new();

    for &cid in &doc.nodes[parent_id].children {
        match doc.nodes[cid].kind {
            NodeKind::Element { .. } => {
                let cst = &styles[cid];
                if cst.display == DisplayMode::None {
                    continue;
                }
                if matches!(cst.position, PositionMode::Absolute | PositionMode::Fixed) {
                    abs_children.push(cid);
                } else {
                    flow_children.push(cid);
                }
            }
            NodeKind::Text(_) => {
                flow_children.push(cid);
            }
            NodeKind::Document => {}
        }
    }

    // Layout flow children
    if pst.display == DisplayMode::Flex && pst.flex_dir == FlexDir::Row {
        let mut sizes: Vec<(f32, f32)> = Vec::with_capacity(flow_children.len());
        let mut total_w = 0.0f32;
        for (i, &cid) in flow_children.iter().enumerate() {
            let (iw, ih) = measure_intrinsic(doc, cid, styles, content_w, vw, vh);
            let cst = &styles[cid];
            if i > 0 {
                total_w += pst.gap;
            }
            total_w += iw + cst.margin[1] + cst.margin[3];
            sizes.push((iw, ih));
        }

        let mut cur_x = match pst.justify_content {
            JustifyContent::Center => content_x + (content_w - total_w) * 0.5,
            JustifyContent::FlexEnd => content_x + (content_w - total_w),
            _ => content_x,
        };
        let extra_gap = if pst.justify_content == JustifyContent::SpaceBetween && flow_children.len() > 1 {
            ((content_w - total_w) / (flow_children.len() - 1) as f32).max(0.0)
        } else {
            0.0
        };

        for (i, &cid) in flow_children.iter().enumerate() {
            let cst = &styles[cid];
            let (iw, ih) = sizes[i];
            let ch = match pst.align_items {
                AlignItems::Stretch => {
                    cst.height
                        .resolve(content_h, vw, vh)
                        .unwrap_or_else(|| content_h.max(ih))
                }
                _ => ih,
            };
            let cy = match pst.align_items {
                AlignItems::Center => content_y + (content_h - ch) * 0.5,
                AlignItems::FlexEnd => content_y + (content_h - ch),
                _ => content_y + cst.margin[0],
            };
            let cx = cur_x + cst.margin[3];
            let cbox = LayoutBox {
                x: cx,
                y: cy,
                w: iw,
                h: ch,
            };
            boxes[cid] = cbox;
            if matches!(doc.nodes[cid].kind, NodeKind::Element { .. }) {
                layout_children(doc, cid, cbox, styles, boxes, vw, vh);
            }
            cur_x += iw + cst.margin[1] + cst.margin[3] + pst.gap + extra_gap;
        }
    } else {
        // Block / Flex-Column / Inline flow
        let mut cur_y = content_y;
        let mut inline_x = content_x;
        let mut inline_row_h = 0.0f32;

        for &cid in &flow_children {
            let is_text = matches!(doc.nodes[cid].kind, NodeKind::Text(_));
            let cst = &styles[cid];
            let is_inline = is_text
                || (pst.display != DisplayMode::Flex
                    && matches!(cst.display, DisplayMode::Inline | DisplayMode::InlineBlock));

            let (iw, ih) = measure_intrinsic(doc, cid, styles, content_w, vw, vh);

            if is_inline {
                let mut x = inline_x + cst.margin[3];
                if pst.text_align == TextAlign::Center && inline_x == content_x {
                    x = (content_x + (content_w - iw) * 0.5).max(content_x);
                } else if pst.text_align == TextAlign::Right && inline_x == content_x {
                    x = (content_x + content_w - iw - cst.margin[1]).max(content_x);
                }
                let cbox = LayoutBox {
                    x,
                    y: cur_y + cst.margin[0],
                    w: iw,
                    h: ih,
                };
                boxes[cid] = cbox;
                if !is_text {
                    layout_children(doc, cid, cbox, styles, boxes, vw, vh);
                }
                inline_x = x + iw + cst.margin[1] + pst.gap;
                inline_row_h = inline_row_h.max(ih + cst.margin[0] + cst.margin[2]);
            } else {
                if inline_row_h > 0.0 {
                    cur_y += inline_row_h + pst.gap;
                    inline_x = content_x;
                    inline_row_h = 0.0;
                }
                let bw = cst
                    .width
                    .resolve(content_w, vw, vh)
                    .unwrap_or_else(|| {
                        if pst.display == DisplayMode::Flex && pst.align_items != AlignItems::Stretch {
                            iw
                        } else {
                            (content_w - cst.margin[1] - cst.margin[3]).max(0.0)
                        }
                    });
                let bh = cst.height.resolve(content_h, vw, vh).unwrap_or(ih);
                let mut bx = content_x + cst.margin[3];
                if pst.display == DisplayMode::Flex && pst.align_items == AlignItems::Center {
                    bx = content_x + (content_w - bw) * 0.5;
                } else if pst.display == DisplayMode::Flex && pst.align_items == AlignItems::FlexEnd {
                    bx = content_x + content_w - bw - cst.margin[1];
                }
                let cbox = LayoutBox {
                    x: bx,
                    y: cur_y + cst.margin[0],
                    w: bw,
                    h: bh,
                };
                boxes[cid] = cbox;
                layout_children(doc, cid, cbox, styles, boxes, vw, vh);
                cur_y += bh + cst.margin[0] + cst.margin[2] + pst.gap;
            }
        }
    }

    // Layout positioned (absolute/fixed) children
    for cid in abs_children {
        let cst = &styles[cid];
        let cb = if cst.position == PositionMode::Fixed {
            LayoutBox {
                x: 0.0,
                y: 0.0,
                w: vw,
                h: vh,
            }
        } else {
            parent_box
        };

        let left = cst.left.resolve(cb.w, vw, vh);
        let right = cst.right.resolve(cb.w, vw, vh);
        let top = cst.top.resolve(cb.h, vw, vh);
        let bottom = cst.bottom.resolve(cb.h, vw, vh);
        let mut w = cst.width.resolve(cb.w, vw, vh);
        let mut h = cst.height.resolve(cb.h, vw, vh);

        if w.is_none() {
            if let (Some(l), Some(r)) = (left, right) {
                w = Some((cb.w - l - r).max(0.0));
            }
        }
        if h.is_none() {
            if let (Some(t), Some(b)) = (top, bottom) {
                h = Some((cb.h - t - b).max(0.0));
            }
        }

        let (iw, ih) = if w.is_none() || h.is_none() {
            measure_intrinsic(doc, cid, styles, w.unwrap_or(cb.w), vw, vh)
        } else {
            (w.unwrap(), h.unwrap())
        };
        let bw = w.unwrap_or(iw);
        let bh = h.unwrap_or(ih);

        let mut x = if let Some(l) = left {
            cb.x + l + cst.margin[3]
        } else if let Some(r) = right {
            cb.x + cb.w - r - bw - cst.margin[1]
        } else {
            cb.x + cst.margin[3]
        };

        let mut y = if let Some(t) = top {
            cb.y + t + cst.margin[0]
        } else if let Some(b) = bottom {
            cb.y + cb.h - b - bh - cst.margin[2]
        } else {
            cb.y + cst.margin[0]
        };

        x += bw * (cst.translate_x_pct / 100.0);
        y += bh * (cst.translate_y_pct / 100.0);

        let cbox = LayoutBox { x, y, w: bw, h: bh };
        boxes[cid] = cbox;
        layout_children(doc, cid, cbox, styles, boxes, vw, vh);
    }
}
