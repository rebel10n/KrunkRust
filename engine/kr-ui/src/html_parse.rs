// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Pure-Rust HTML5-subset parser and arena DOM tree ported from the lifted `kr-ui` DOM engine.
//
// Lifted engine attribution (from _meta/ida-playable/*.c and _meta/crate-attribution.tsv):
// - IDA 0x117e4f0 (crates/kr-ui/src/html.rs:129, 8,978 B): HTML entity decoder (fast-path '&' scan + named/numeric decode)
// - IDA 0x117c030 (crates/kr-ui/src/html.rs:332, 7,293 B): HTML comment ("<!--" 0x2d2d213c), tag, attribute, and text parser
// - IDA 0xab3f00  (crates/kr-ui/src/dom.rs:218, 10,524 B): DOM arena node store (Node stride = 2184 B)
// - IDA 0x749c10  (crates/kr-ui/src/dom.rs:512): DOM arena node operations
// - IDA 0xcfba97  (crates/kr-ui/src/dom.rs:324): DOM attribute/class/style mutations
// - IDA 0x1328ae0 (crates/kr-ui/src/dom.rs:87):  DOM node lookup & traversal

use std::collections::HashMap;

/// Real shipped `kr-ui` DOM `Node` struct stride observed at IDA `0xab3f00` (`crates/kr-ui/src/dom.rs:218`).
pub const KR_UI_DOM_NODE_STRIDE: usize = 2184;

pub type NodeId = usize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeKind {
    Document,
    Element {
        tag: String,
        id: Option<String>,
        classes: Vec<String>,
        attrs: Vec<(String, String)>,
        inline_style: String,
    },
    Text(String),
}

#[derive(Debug, Clone)]
pub struct DomNode {
    pub id: NodeId,
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>,
    pub kind: NodeKind,
}

impl DomNode {
    pub fn tag(&self) -> Option<&str> {
        match &self.kind {
            NodeKind::Element { tag, .. } => Some(tag.as_str()),
            _ => None,
        }
    }

    pub fn elem_id(&self) -> Option<&str> {
        match &self.kind {
            NodeKind::Element { id, .. } => id.as_deref(),
            _ => None,
        }
    }

    pub fn classes(&self) -> &[String] {
        match &self.kind {
            NodeKind::Element { classes, .. } => classes.as_slice(),
            _ => &[],
        }
    }

    pub fn has_class(&self, cls: &str) -> bool {
        self.classes().iter().any(|c| c == cls)
    }

    pub fn get_attr(&self, name: &str) -> Option<&str> {
        match &self.kind {
            NodeKind::Element { attrs, .. } => attrs
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(name))
                .map(|(_, v)| v.as_str()),
            _ => None,
        }
    }

    pub fn inline_style(&self) -> &str {
        match &self.kind {
            NodeKind::Element { inline_style, .. } => inline_style.as_str(),
            _ => "",
        }
    }

    pub fn text(&self) -> Option<&str> {
        match &self.kind {
            NodeKind::Text(t) => Some(t.as_str()),
            _ => None,
        }
    }
}

/// Arena-backed DOM document mirroring `kr_ui::dom` (`dom_by_id`, `dom_set_text_content`,
/// `dom_set_style`, `dom_set_class`, `dom_set_inner_html`, `dom_query`).
#[derive(Debug, Clone)]
pub struct DomDocument {
    pub nodes: Vec<DomNode>,
    pub root: NodeId,
    id_index: HashMap<String, NodeId>,
}

impl DomDocument {
    pub fn new() -> Self {
        let root_node = DomNode {
            id: 0,
            parent: None,
            children: Vec::new(),
            kind: NodeKind::Document,
        };
        Self {
            nodes: vec![root_node],
            root: 0,
            id_index: HashMap::new(),
        }
    }

    // PORT of IDA 0x117c030 (crates/kr-ui/src/html.rs:332) + IDA 0x117e4f0 (crates/kr-ui/src/html.rs:129)
    /// Parse an HTML document fragment (such as `ui/body.html`) into a `DomDocument`.
    pub fn parse_html(html: &str) -> Self {
        let mut doc = Self::new();
        let root = doc.root;
        doc.parse_into(root, html);
        doc
    }

    /// Append parsed HTML fragment children into `parent`.
    pub fn parse_into(&mut self, parent: NodeId, html: &str) {
        let bytes = html.as_bytes();
        let len = bytes.len();
        let mut pos = 0usize;
        let mut stack: Vec<NodeId> = vec![parent];

        while pos < len {
            if bytes[pos] == b'<' {
                // Comment: <!-- ... -->
                if html[pos..].starts_with("<!--") {
                    if let Some(end) = html[pos + 4..].find("-->") {
                        pos += 4 + end + 3;
                    } else {
                        break;
                    }
                    continue;
                }
                // DOCTYPE or processing instruction
                if html[pos..].starts_with("<!") || html[pos..].starts_with("<?") {
                    if let Some(end) = html[pos..].find('>') {
                        pos += end + 1;
                    } else {
                        break;
                    }
                    continue;
                }
                // Closing tag: </tag>
                if pos + 1 < len && bytes[pos + 1] == b'/' {
                    pos += 2;
                    let start = pos;
                    while pos < len && bytes[pos] != b'>' && !bytes[pos].is_ascii_whitespace() {
                        pos += 1;
                    }
                    let close_tag = html[start..pos].to_ascii_lowercase();
                    while pos < len && bytes[pos] != b'>' {
                        pos += 1;
                    }
                    if pos < len {
                        pos += 1;
                    }
                    // Pop back to matching open tag (without popping `parent`)
                    if let Some(idx) = stack.iter().rposition(|&nid| {
                        nid != parent && self.nodes[nid].tag() == Some(close_tag.as_str())
                    }) {
                        stack.truncate(idx);
                    }
                    continue;
                }
                // Opening tag: <tag attr="val" ...>
                pos += 1;
                let tag_start = pos;
                while pos < len
                    && !bytes[pos].is_ascii_whitespace()
                    && bytes[pos] != b'>'
                    && bytes[pos] != b'/'
                {
                    pos += 1;
                }
                let tag = html[tag_start..pos].to_ascii_lowercase();
                if tag.is_empty() {
                    continue;
                }

                let mut attrs: Vec<(String, String)> = Vec::new();
                let mut self_closing = false;

                while pos < len {
                    while pos < len && bytes[pos].is_ascii_whitespace() {
                        pos += 1;
                    }
                    if pos >= len {
                        break;
                    }
                    if bytes[pos] == b'>' {
                        pos += 1;
                        break;
                    }
                    if bytes[pos] == b'/' {
                        self_closing = true;
                        pos += 1;
                        if pos < len && bytes[pos] == b'>' {
                            pos += 1;
                        }
                        break;
                    }

                    // Attribute name
                    let name_start = pos;
                    while pos < len
                        && !bytes[pos].is_ascii_whitespace()
                        && bytes[pos] != b'='
                        && bytes[pos] != b'>'
                        && bytes[pos] != b'/'
                    {
                        pos += 1;
                    }
                    let attr_name = html[name_start..pos].to_ascii_lowercase();
                    while pos < len && bytes[pos].is_ascii_whitespace() {
                        pos += 1;
                    }
                    let attr_val = if pos < len && bytes[pos] == b'=' {
                        pos += 1;
                        while pos < len && bytes[pos].is_ascii_whitespace() {
                            pos += 1;
                        }
                        if pos < len && (bytes[pos] == b'"' || bytes[pos] == b'\'') {
                            let quote = bytes[pos];
                            pos += 1;
                            let val_start = pos;
                            while pos < len && bytes[pos] != quote {
                                pos += 1;
                            }
                            let raw = &html[val_start..pos];
                            if pos < len {
                                pos += 1;
                            }
                            decode_html_entities(raw)
                        } else {
                            let val_start = pos;
                            while pos < len
                                && !bytes[pos].is_ascii_whitespace()
                                && bytes[pos] != b'>'
                            {
                                pos += 1;
                            }
                            decode_html_entities(&html[val_start..pos])
                        }
                    } else {
                        String::new()
                    };

                    if !attr_name.is_empty() {
                        attrs.push((attr_name, attr_val));
                    }
                }

                let cur_parent = *stack.last().unwrap_or(&parent);
                let node_id = self.create_element(cur_parent, &tag, attrs);

                // Skip raw text inside <script> / <style>
                if tag == "script" || tag == "style" {
                    let close_pat = format!("</{}", tag);
                    if let Some(rel) = html[pos..].to_ascii_lowercase().find(&close_pat) {
                        pos += rel;
                        if let Some(gt) = html[pos..].find('>') {
                            pos += gt + 1;
                        } else {
                            pos = len;
                        }
                    } else {
                        pos = len;
                    }
                } else if !self_closing && !is_void_element(&tag) {
                    stack.push(node_id);
                }
            } else {
                let text_start = pos;
                while pos < len && bytes[pos] != b'<' {
                    pos += 1;
                }
                let raw = &html[text_start..pos];
                let decoded = decode_html_entities(raw);
                let collapsed = collapse_whitespace(&decoded);
                if !collapsed.is_empty() {
                    let cur_parent = *stack.last().unwrap_or(&parent);
                    self.create_text(cur_parent, collapsed);
                }
            }
        }
    }

    pub fn create_element(
        &mut self,
        parent: NodeId,
        tag: &str,
        attrs: Vec<(String, String)>,
    ) -> NodeId {
        let mut elem_id: Option<String> = None;
        let mut classes: Vec<String> = Vec::new();
        let mut inline_style = String::new();

        for (k, v) in &attrs {
            match k.as_str() {
                "id" => {
                    if !v.is_empty() {
                        elem_id = Some(v.clone());
                    }
                }
                "class" => {
                    for c in v.split_whitespace() {
                        if !c.is_empty() {
                            classes.push(c.to_string());
                        }
                    }
                }
                "style" => {
                    inline_style = v.clone();
                }
                _ => {}
            }
        }

        let id = self.nodes.len();
        if let Some(ref eid) = elem_id {
            self.id_index.insert(eid.clone(), id);
        }
        self.nodes.push(DomNode {
            id,
            parent: Some(parent),
            children: Vec::new(),
            kind: NodeKind::Element {
                tag: tag.to_ascii_lowercase(),
                id: elem_id,
                classes,
                attrs,
                inline_style,
            },
        });
        self.nodes[parent].children.push(id);
        id
    }

    pub fn create_text(&mut self, parent: NodeId, text: String) -> NodeId {
        let id = self.nodes.len();
        self.nodes.push(DomNode {
            id,
            parent: Some(parent),
            children: Vec::new(),
            kind: NodeKind::Text(text),
        });
        self.nodes[parent].children.push(id);
        id
    }

    /// `dom_by_id`: look up an element by its `id="..."` attribute.
    pub fn by_id(&self, id: &str) -> Option<NodeId> {
        self.id_index.get(id).copied()
    }

    /// Return all element `id`s present in the document.
    pub fn all_ids(&self) -> Vec<&str> {
        let mut ids: Vec<&str> = self.id_index.keys().map(|s| s.as_str()).collect();
        ids.sort_unstable();
        ids
    }

    /// `dom_set_text_content`: replace all children of `node_id` with a single text node.
    pub fn set_text_content(&mut self, node_id: NodeId, text: impl Into<String>) {
        if node_id >= self.nodes.len() {
            return;
        }
        self.nodes[node_id].children.clear();
        let text = text.into();
        if !text.is_empty() {
            self.create_text(node_id, text);
        }
    }

    /// `dom_set_inner_html`: replace all children of `node_id` by parsing `html`.
    pub fn set_inner_html(&mut self, node_id: NodeId, html: &str) {
        if node_id >= self.nodes.len() {
            return;
        }
        self.nodes[node_id].children.clear();
        self.parse_into(node_id, html);
    }

    /// `dom_set_style`: set or update a single inline CSS property on `node_id`.
    pub fn set_style(&mut self, node_id: NodeId, prop: &str, value: &str) {
        let Some(node) = self.nodes.get_mut(node_id) else {
            return;
        };
        if let NodeKind::Element { inline_style, .. } = &mut node.kind {
            let mut decls: Vec<(String, String)> = inline_style
                .split(';')
                .filter_map(|part| {
                    let (k, v) = part.split_once(':')?;
                    let k = k.trim().to_ascii_lowercase();
                    let v = v.trim().to_string();
                    if k.is_empty() {
                        None
                    } else {
                        Some((k, v))
                    }
                })
                .collect();
            let prop_lc = prop.trim().to_ascii_lowercase();
            if let Some(entry) = decls.iter_mut().find(|(k, _)| *k == prop_lc) {
                entry.1 = value.trim().to_string();
            } else {
                decls.push((prop_lc, value.trim().to_string()));
            }
            *inline_style = decls
                .into_iter()
                .map(|(k, v)| format!("{}: {}", k, v))
                .collect::<Vec<_>>()
                .join("; ");
        }
    }

    /// `dom_set_class`: replace the class list on `node_id`.
    pub fn set_class(&mut self, node_id: NodeId, class_str: &str) {
        let Some(node) = self.nodes.get_mut(node_id) else {
            return;
        };
        if let NodeKind::Element { classes, .. } = &mut node.kind {
            *classes = class_str.split_whitespace().map(|s| s.to_string()).collect();
        }
    }

    pub fn add_class(&mut self, node_id: NodeId, cls: &str) {
        let Some(node) = self.nodes.get_mut(node_id) else {
            return;
        };
        if let NodeKind::Element { classes, .. } = &mut node.kind {
            if !classes.iter().any(|c| c == cls) {
                classes.push(cls.to_string());
            }
        }
    }

    pub fn remove_class(&mut self, node_id: NodeId, cls: &str) {
        let Some(node) = self.nodes.get_mut(node_id) else {
            return;
        };
        if let NodeKind::Element { classes, .. } = &mut node.kind {
            classes.retain(|c| c != cls);
        }
    }

    /// `dom_set_attr`: set an attribute on `node_id`.
    pub fn set_attr(&mut self, node_id: NodeId, name: &str, value: impl Into<String>) {
        let Some(node) = self.nodes.get_mut(node_id) else {
            return;
        };
        let name_lc = name.to_ascii_lowercase();
        let val = value.into();
        if let NodeKind::Element {
            id,
            classes,
            attrs,
            inline_style,
            ..
        } = &mut node.kind
        {
            if name_lc == "id" {
                *id = if val.is_empty() { None } else { Some(val.clone()) };
            } else if name_lc == "class" {
                *classes = val.split_whitespace().map(|s| s.to_string()).collect();
            } else if name_lc == "style" {
                *inline_style = val.clone();
            }
            if let Some(entry) = attrs.iter_mut().find(|(k, _)| *k == name_lc) {
                entry.1 = val.clone();
            } else {
                attrs.push((name_lc.clone(), val.clone()));
            }
        }
        if name_lc == "id" && !val.is_empty() {
            self.id_index.insert(val, node_id);
        }
    }

    /// Collect concatenated direct + descendant text of `node_id`.
    pub fn text_content(&self, node_id: NodeId) -> String {
        let mut out = String::new();
        self.collect_text(node_id, &mut out);
        out
    }

    fn collect_text(&self, node_id: NodeId, out: &mut String) {
        let Some(node) = self.nodes.get(node_id) else {
            return;
        };
        if let NodeKind::Text(ref t) = node.kind {
            if !out.is_empty() && !out.ends_with(' ') && !t.starts_with(' ') {
                out.push(' ');
            }
            out.push_str(t);
            return;
        }
        for &ch in &node.children {
            self.collect_text(ch, out);
        }
    }
}

impl Default for DomDocument {
    fn default() -> Self {
        Self::new()
    }
}

fn is_void_element(tag: &str) -> bool {
    matches!(
        tag,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

// IDA 0x117e4f0 (crates/kr-ui/src/html.rs:129)
// C: fast-path check for '&' (0x26); when absent, returns slice copy without allocation overhead.
// When present, decodes standard named entities and numeric character references (`&#...;`, `&#x...;`).
fn decode_html_entities(s: &str) -> String {
    if !s.as_bytes().contains(&b'&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'&' {
            if let Some(semi_rel) = s[i + 1..].find(';') {
                if semi_rel <= 12 {
                    let ent = &s[i + 1..i + 1 + semi_rel];
                    let decoded = match ent {
                        "nbsp" => Some(' '),
                        "amp" => Some('&'),
                        "lt" => Some('<'),
                        "gt" => Some('>'),
                        "quot" => Some('"'),
                        "apos" => Some('\''),
                        _ if ent.starts_with("#x") || ent.starts_with("#X") => {
                            u32::from_str_radix(&ent[2..], 16)
                                .ok()
                                .and_then(char::from_u32)
                        }
                        _ if ent.starts_with('#') => {
                            ent[1..].parse::<u32>().ok().and_then(char::from_u32)
                        }
                        _ => None,
                    };
                    if let Some(ch) = decoded {
                        out.push(ch);
                        i += semi_rel + 2;
                        continue;
                    }
                }
            }
        }
        let ch = s[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn collapse_whitespace(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_ws = false;
    for ch in s.chars() {
        if ch.is_whitespace() {
            if !prev_ws {
                out.push(' ');
                prev_ws = true;
            }
        } else {
            out.push(ch);
            prev_ws = false;
        }
    }
    out.trim().to_string()
}
