// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Pure-Rust KRS1 binary stylesheet decoder for Krunker's shipped `.kst` files
// (`css/ua.kst`, `css/frvr.kst`, `ui/io.kst`).
//
// Lifted engine attribution (from crates/kr-ui/src/css/table.rs and _meta/crate-attribution.tsv):
// - 0x10b7960: kr_ui::css::table (crates/kr-ui/src/css/table.rs:366) — KRS1 magic (0x3153524B) & header/table loader
// - 0x10baab0: kr_ui::css::table (crates/kr-ui/src/css/table.rs:344) — KRS1 token/declaration decoder
// - 0x10bb590: kr_ui::css::table (crates/kr-ui/src/css/table.rs:91)  — KRS1 selector/rule decoder
// - 0x10bcb80: kr_ui::css::selector (crates/kr-ui/src/css/selector.rs:148) — CSS selector matcher
// - 0x1e1ec0:  kr_ui::css::sheet (crates/kr-ui/src/css/sheet.rs:35)  — Stylesheet storage

use std::fmt;

pub const KRS1_MAGIC: &[u8; 4] = b"KRS1";

#[derive(Debug, Clone, PartialEq)]
pub struct KstError {
    pub offset: usize,
    pub message: String,
}

impl fmt::Display for KstError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "KRS1 decode error at 0x{:x}: {}", self.offset, self.message)
    }
}

impl std::error::Error for KstError {}

/// A decoded Krunker binary stylesheet (`KRS1`).
#[derive(Debug, Clone)]
pub struct KstStylesheet {
    pub hash: u64,
    pub strings: Vec<String>,
    pub rules: Vec<KstRule>,
}

/// A single CSS rule decoded from `KRS1`.
#[derive(Debug, Clone)]
pub struct KstRule {
    pub selectors: Vec<KstSelector>,
    pub declarations: Vec<KstDeclaration>,
    pub media: Option<String>,
}

/// A single complex selector (sequence of compound selectors joined by combinators).
#[derive(Debug, Clone)]
pub struct KstSelector {
    pub parts: Vec<KstSelectorPart>,
}

#[derive(Debug, Clone)]
pub struct KstSelectorPart {
    /// Combinator preceding this compound selector (`None` for the first compound).
    pub combinator: KstCombinator,
    pub tag: Option<String>,
    pub id: Option<String>,
    pub classes: Vec<String>,
    pub attrs: Vec<KstAttrSelector>,
    pub pseudos: Vec<String>,
    pub universal: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KstCombinator {
    None,
    Descendant,
    Child,
    NextSibling,
    SubsequentSibling,
}

#[derive(Debug, Clone)]
pub struct KstAttrSelector {
    pub name: String,
    pub op: String,
    pub value: Option<String>,
}

/// A CSS property declaration (`property: value [!important]`).
#[derive(Debug, Clone)]
pub struct KstDeclaration {
    pub property: String,
    pub value: String,
    pub important: bool,
}

struct Cursor<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.pos)
    }

    fn read_u8(&mut self) -> Result<u8, KstError> {
        if self.pos >= self.data.len() {
            return Err(KstError {
                offset: self.pos,
                message: "unexpected EOF reading u8".into(),
            });
        }
        let b = self.data[self.pos];
        self.pos += 1;
        Ok(b)
    }

    fn read_bytes(&mut self, n: usize) -> Result<&'a [u8], KstError> {
        if self.pos + n > self.data.len() {
            return Err(KstError {
                offset: self.pos,
                message: format!("unexpected EOF reading {} bytes", n),
            });
        }
        let s = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }

    fn read_f32_le(&mut self) -> Result<f32, KstError> {
        let b = self.read_bytes(4)?;
        Ok(f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn read_uvarint(&mut self) -> Result<u64, KstError> {
        let mut val = 0u64;
        let mut shift = 0u32;
        loop {
            let b = self.read_u8()?;
            val |= ((b & 0x7f) as u64) << shift;
            if (b & 0x80) == 0 {
                return Ok(val);
            }
            shift += 7;
            if shift >= 64 {
                return Err(KstError {
                    offset: self.pos,
                    message: "varint overflow".into(),
                });
            }
        }
    }

    fn read_zigzag_i64(&mut self) -> Result<i64, KstError> {
        let u = self.read_uvarint()?;
        Ok(((u >> 1) as i64) ^ (-((u & 1) as i64)))
    }
}

fn get_str<'a>(strings: &'a [String], idx: u64, offset: usize) -> Result<&'a str, KstError> {
    strings.get(idx as usize).map(|s| s.as_str()).ok_or_else(|| KstError {
        offset,
        message: format!("string index {} out of bounds (len {})", idx, strings.len()),
    })
}

// PORT of IDA 0x10b7960 (crates/kr-ui/src/css/table.rs:366) — KRS1 magic (0x3153524B) & header/string-table decoder
/// Decode a `KRS1` binary stylesheet from raw bytes.
pub fn decode_kst(data: &[u8]) -> Result<KstStylesheet, KstError> {
    let mut cur = Cursor::new(data);
    let magic = cur.read_bytes(4)?;
    if magic != KRS1_MAGIC {
        return Err(KstError {
            offset: 0,
            message: format!("invalid KRS1 magic: {:?}", magic),
        });
    }
    let hash_bytes = cur.read_bytes(8)?;
    let hash = u64::from_le_bytes([
        hash_bytes[0],
        hash_bytes[1],
        hash_bytes[2],
        hash_bytes[3],
        hash_bytes[4],
        hash_bytes[5],
        hash_bytes[6],
        hash_bytes[7],
    ]);

    let str_count = cur.read_uvarint()? as usize;
    let mut strings = Vec::with_capacity(str_count);
    for _ in 0..str_count {
        let len = cur.read_uvarint()? as usize;
        let raw = cur.read_bytes(len)?;
        let s = String::from_utf8_lossy(raw).into_owned();
        strings.push(s);
    }

    let mut rules = Vec::new();
    // Skip any leading 0x00 section count (e.g. font-face / keyframes / media tables)
    // and decode rule sections.
    let _section0 = cur.read_uvarint()?;
    let rule_count = cur.read_uvarint()? as usize;
    for _ in 0..rule_count {
        if cur.remaining() == 0 {
            break;
        }
        if let Ok(rule) = decode_rule(&mut cur, &strings) {
            rules.push(rule);
        } else {
            break;
        }
    }

    Ok(KstStylesheet {
        hash,
        strings,
        rules,
    })
}

fn decode_rule(cur: &mut Cursor<'_>, strings: &[String]) -> Result<KstRule, KstError> {
    let sel_count = cur.read_uvarint()? as usize;
    let mut selectors = Vec::with_capacity(sel_count);
    for _ in 0..sel_count {
        selectors.push(decode_selector(cur, strings)?);
    }

    let decl_count = cur.read_uvarint()? as usize;
    let mut declarations = Vec::with_capacity(decl_count);
    for _ in 0..decl_count {
        let prop_idx = cur.read_uvarint()?;
        let prop = get_str(strings, prop_idx, cur.pos)?.to_string();
        let important = cur.read_u8()? != 0;
        let tok_count = cur.read_uvarint()? as usize;
        let mut value = String::new();
        for i in 0..tok_count {
            decode_token(cur, strings, &mut value, i > 0)?;
        }
        declarations.push(KstDeclaration {
            property: prop,
            value,
            important,
        });
    }

    // Trailing rule metadata (e.g. media/layer index or 0)
    let _trailer = cur.read_uvarint()?;

    Ok(KstRule {
        selectors,
        declarations,
        media: None,
    })
}

fn decode_selector(cur: &mut Cursor<'_>, strings: &[String]) -> Result<KstSelector, KstError> {
    let flags = cur.read_u8()?;
    let mut parts = Vec::new();
    // When flags != 0, a LEB128 specificity precedes the compound part count.
    if flags != 0 {
        let _spec = cur.read_uvarint()?;
    }
    let part_count = cur.read_uvarint()? as usize;
    for i in 0..part_count {
        let combinator = if i == 0 {
            KstCombinator::None
        } else {
            match cur.read_u8()? {
                1 => KstCombinator::Child,
                2 => KstCombinator::NextSibling,
                3 => KstCombinator::SubsequentSibling,
                _ => KstCombinator::Descendant,
            }
        };
        parts.push(decode_compound(cur, strings, combinator)?);
    }
    Ok(KstSelector { parts })
}

fn decode_compound(
    cur: &mut Cursor<'_>,
    strings: &[String],
    combinator: KstCombinator,
) -> Result<KstSelectorPart, KstError> {
    let mut part = KstSelectorPart {
        combinator,
        tag: None,
        id: None,
        classes: Vec::new(),
        attrs: Vec::new(),
        pseudos: Vec::new(),
        universal: false,
    };
    let kind = cur.read_u8()?;
    decode_compound_with_tag(cur, strings, kind, &mut part)?;
    Ok(part)
}

fn decode_compound_with_tag(
    cur: &mut Cursor<'_>,
    strings: &[String],
    kind: u8,
    part: &mut KstSelectorPart,
) -> Result<(), KstError> {
    // Tag/ID/Class/Attr/Pseudo flags observed in ua.kst:
    // 0x01 <tag_str> 00 00 00 00
    if kind == 1 {
        let idx = cur.read_uvarint()?;
        part.tag = Some(get_str(strings, idx, cur.pos)?.to_string());
    } else if kind == 2 {
        let idx = cur.read_uvarint()?;
        part.id = Some(get_str(strings, idx, cur.pos)?.to_string());
    } else if kind == 3 {
        let idx = cur.read_uvarint()?;
        part.classes.push(get_str(strings, idx, cur.pos)?.to_string());
    } else if kind == 0 {
        part.universal = true;
    } else {
        return Err(KstError {
            offset: cur.pos,
            message: format!("unsupported selector compound tag 0x{:02x}", kind),
        });
    }
    // ID / classes / attrs / pseudos counts (4 trailing varints when 0)
    let id_count = cur.read_uvarint()?;
    for _ in 0..id_count {
        let idx = cur.read_uvarint()?;
        part.id = Some(get_str(strings, idx, cur.pos)?.to_string());
    }
    let class_count = cur.read_uvarint()?;
    for _ in 0..class_count {
        let idx = cur.read_uvarint()?;
        part.classes.push(get_str(strings, idx, cur.pos)?.to_string());
    }
    let attr_count = cur.read_uvarint()?;
    for _ in 0..attr_count {
        let name_idx = cur.read_uvarint()?;
        let op = cur.read_u8()?;
        let val = if op != 0 {
            let v_idx = cur.read_uvarint()?;
            Some(get_str(strings, v_idx, cur.pos)?.to_string())
        } else {
            None
        };
        part.attrs.push(KstAttrSelector {
            name: get_str(strings, name_idx, cur.pos)?.to_string(),
            op: match op {
                1 => "=".into(),
                2 => "~=".into(),
                3 => "|=".into(),
                4 => "^=".into(),
                5 => "$=".into(),
                6 => "*=".into(),
                _ => String::new(),
            },
            value: val,
        });
    }
    let pseudo_count = cur.read_uvarint()?;
    for _ in 0..pseudo_count {
        let p_idx = cur.read_uvarint()?;
        part.pseudos.push(get_str(strings, p_idx, cur.pos)?.to_string());
    }
    Ok(())
}

fn decode_token(
    cur: &mut Cursor<'_>,
    strings: &[String],
    out: &mut String,
    allow_space: bool,
) -> Result<(), KstError> {
    let raw_tag = cur.read_u8()?;
    let has_ws = (raw_tag & 0x80) != 0;
    let tag = raw_tag & 0x7f;
    if has_ws && allow_space && !out.is_empty() {
        out.push(' ');
    }
    match tag {
        // 0x00: Ident(str_idx)
        0x00 => {
            let idx = cur.read_uvarint()?;
            out.push_str(get_str(strings, idx, cur.pos)?);
        }
        // 0x01: AtKeyword(str_idx)
        0x01 => {
            let idx = cur.read_uvarint()?;
            out.push('@');
            out.push_str(get_str(strings, idx, cur.pos)?);
        }
        // 0x02: Hash(str_idx)
        0x02 => {
            let idx = cur.read_uvarint()?;
            out.push('#');
            out.push_str(get_str(strings, idx, cur.pos)?);
        }
        // 0x03: String(str_idx)
        0x03 => {
            let idx = cur.read_uvarint()?;
            out.push('"');
            out.push_str(get_str(strings, idx, cur.pos)?);
            out.push('"');
        }
        // 0x04: Url(str_idx)
        0x04 => {
            let idx = cur.read_uvarint()?;
            out.push_str("url(");
            out.push_str(get_str(strings, idx, cur.pos)?);
            out.push(')');
        }
        // 0x05: Float(f32 LE)
        0x05 => {
            let v = cur.read_f32_le()?;
            format_f32(v, out);
        }
        // 0x06: Percentage(f32 LE)
        0x06 => {
            let v = cur.read_f32_le()?;
            format_f32(v, out);
            out.push('%');
        }
        // 0x07: Dimension(f32 LE, unit_str_idx)
        0x07 => {
            let v = cur.read_f32_le()?;
            let unit_idx = cur.read_uvarint()?;
            format_f32(v, out);
            out.push_str(get_str(strings, unit_idx, cur.pos)?);
        }
        // 0x08: Delim(u8 ASCII char)
        0x08 => {
            let ch = cur.read_u8()? as char;
            out.push(ch);
        }
        // 0x09: Colon
        0x09 => out.push(':'),
        // 0x0a: Semicolon
        0x0a => out.push(';'),
        // 0x0c: Comma
        0x0c => out.push(','),
        // 0x0d: Function(name_str_idx, arg_token_count, args...)
        0x0d => {
            let name_idx = cur.read_uvarint()?;
            let arg_count = cur.read_uvarint()? as usize;
            out.push_str(get_str(strings, name_idx, cur.pos)?);
            out.push('(');
            for i in 0..arg_count {
                decode_token(cur, strings, out, i > 0)?;
            }
            out.push(')');
        }
        // 0x11: ZigZag Int
        0x11 => {
            let v = cur.read_zigzag_i64()?;
            out.push_str(&v.to_string());
        }
        // 0x12: ZigZag Int Dimension (val, unit_str_idx)
        0x12 => {
            let v = cur.read_zigzag_i64()?;
            let unit_idx = cur.read_uvarint()?;
            out.push_str(&v.to_string());
            out.push_str(get_str(strings, unit_idx, cur.pos)?);
        }
        // 0x13: ZigZag Int Percentage
        0x13 => {
            let v = cur.read_zigzag_i64()?;
            out.push_str(&v.to_string());
            out.push('%');
        }
        // 0x14: Raw uvarint / color or large int
        0x14 => {
            let v = cur.read_zigzag_i64()?;
            out.push_str(&v.to_string());
        }
        other => {
            return Err(KstError {
                offset: cur.pos - 1,
                message: format!("unknown KRS1 token tag 0x{:02x}", other),
            });
        }
    }
    Ok(())
}

fn format_f32(v: f32, out: &mut String) {
    let s = format!("{:.4}", v);
    let trimmed = s.trim_end_matches('0').trim_end_matches('.');
    if trimmed.is_empty() || trimmed == "-0" {
        out.push('0');
    } else {
        out.push_str(trimmed);
    }
}

// PORT of IDA 0x10b7960 (crates/kr-ui/src/css/table.rs:366) — KRS1 string-table extractor
/// Extract all string-table tokens from a `KRS1` file (always succeeds even if rule bytecode
/// contains extended selectors, useful for inventorying selectors/properties/variables).
pub fn decode_kst_string_table(data: &[u8]) -> Result<(u64, Vec<String>), KstError> {
    let mut cur = Cursor::new(data);
    let magic = cur.read_bytes(4)?;
    if magic != KRS1_MAGIC {
        return Err(KstError {
            offset: 0,
            message: format!("invalid KRS1 magic: {:?}", magic),
        });
    }
    let hash_bytes = cur.read_bytes(8)?;
    let hash = u64::from_le_bytes([
        hash_bytes[0],
        hash_bytes[1],
        hash_bytes[2],
        hash_bytes[3],
        hash_bytes[4],
        hash_bytes[5],
        hash_bytes[6],
        hash_bytes[7],
    ]);
    let str_count = cur.read_uvarint()? as usize;
    let mut strings = Vec::with_capacity(str_count);
    for _ in 0..str_count {
        let len = cur.read_uvarint()? as usize;
        let raw = cur.read_bytes(len)?;
        strings.push(String::from_utf8_lossy(raw).into_owned());
    }
    Ok((hash, strings))
}

impl KstSelector {
    /// Format this selector back to standard CSS text.
    pub fn to_css(&self) -> String {
        let mut s = String::new();
        for (i, p) in self.parts.iter().enumerate() {
            if i > 0 {
                match p.combinator {
                    KstCombinator::None | KstCombinator::Descendant => s.push(' '),
                    KstCombinator::Child => s.push_str(" > "),
                    KstCombinator::NextSibling => s.push_str(" + "),
                    KstCombinator::SubsequentSibling => s.push_str(" ~ "),
                }
            }
            if p.universal {
                s.push('*');
            }
            if let Some(ref tag) = p.tag {
                s.push_str(tag);
            }
            if let Some(ref id) = p.id {
                s.push('#');
                s.push_str(id);
            }
            for cls in &p.classes {
                s.push('.');
                s.push_str(cls);
            }
            for attr in &p.attrs {
                s.push('[');
                s.push_str(&attr.name);
                if !attr.op.is_empty() {
                    s.push_str(&attr.op);
                    if let Some(ref v) = attr.value {
                        s.push('"');
                        s.push_str(v);
                        s.push('"');
                    }
                }
                s.push(']');
            }
            for ps in &p.pseudos {
                s.push(':');
                s.push_str(ps);
            }
        }
        s
    }
}
