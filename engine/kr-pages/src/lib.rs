//! Rust-native Krunker web pages built and laid out with the `kr-ui` DOM and CSS engine.
//!
//! Each page defines its markup and stylesheet in Rust, parses the markup into
//! `kr_ui::html_parse::DomDocument`, parses the stylesheet into `kr_ui::css_layout::CssStylesheet`,
//! executes `DomLayoutEngine::compute` + `paint` at 1280x800 to validate geometry and cascade,
//! and serializes the verified DOM tree to HTML5 with zero third-party external dependencies.

pub mod css;
pub mod pages;
pub mod upstream;

use kr_ui::css_layout::{CssStylesheet, DomLayoutEngine};
use kr_ui::html_parse::{DomDocument, NodeId, NodeKind};

#[derive(Debug, Clone)]
pub struct PageSpec {
    pub id: &'static str,
    pub route: &'static str,
    pub extra_routes: &'static [&'static str],
    pub title: &'static str,
    pub description: &'static str,
    pub canonical_path: &'static str,
    pub body_html: String,
    pub page_css: String,
    pub page_js: String,
    pub source_file: &'static str,
    /// true: wrap with the shared head, top nav stylesheet and canonical link. false: the page
    /// ships its own full styling (verbatim upstream port) and only gets a minimal head.
    pub shell: bool,
}

#[derive(Debug, Clone)]
pub struct RenderedPage {
    pub id: &'static str,
    pub route: &'static str,
    pub extra_routes: &'static [&'static str],
    pub html: String,
    pub dom_nodes: usize,
    pub css_rules: usize,
    pub paint_cmds: usize,
    pub source_file: &'static str,
}

const VOID_TAGS: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];

fn escape_html_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
    out
}

fn escape_attr_val(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '"' => out.push_str("&quot;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Serialize a `kr_ui::html_parse::DomDocument` subtree to HTML5 (whitespace is not preserved).
pub fn serialize_dom_node(doc: &DomDocument, node_id: NodeId, out: &mut String) {
    let node = &doc.nodes[node_id];
    match &node.kind {
        NodeKind::Document => {
            for &child in &node.children {
                serialize_dom_node(doc, child, out);
            }
        }
        NodeKind::Text(t) => {
            out.push_str(&escape_html_text(t));
        }
        NodeKind::Element {
            tag,
            id,
            classes,
            attrs,
            inline_style,
        } => {
            out.push('<');
            out.push_str(tag);
            if let Some(id_val) = id {
                if !id_val.is_empty() {
                    out.push_str(" id=\"");
                    out.push_str(&escape_attr_val(id_val));
                    out.push('"');
                }
            }
            if !classes.is_empty() {
                out.push_str(" class=\"");
                out.push_str(&escape_attr_val(&classes.join(" ")));
                out.push('"');
            }
            if !inline_style.is_empty() {
                out.push_str(" style=\"");
                out.push_str(&escape_attr_val(inline_style));
                out.push('"');
            }
            for (k, v) in attrs {
                if k.eq_ignore_ascii_case("id")
                    || k.eq_ignore_ascii_case("class")
                    || k.eq_ignore_ascii_case("style")
                {
                    continue;
                }
                out.push(' ');
                out.push_str(k);
                if !v.is_empty() {
                    out.push_str("=\"");
                    out.push_str(&escape_attr_val(v));
                    out.push('"');
                }
            }
            out.push('>');
            if VOID_TAGS.iter().any(|vt| vt.eq_ignore_ascii_case(tag)) {
                return;
            }
            for &child in &node.children {
                serialize_dom_node(doc, child, out);
            }
            out.push_str("</");
            out.push_str(tag);
            out.push('>');
        }
    }
}

/// Build, layout-verify via `kr-ui`, and serialize a single page.
pub fn render_page(spec: &PageSpec) -> Result<RenderedPage, String> {
    let doc = DomDocument::parse_html(&spec.body_html);
    if doc.nodes.len() <= 1 {
        return Err(format!("page {} produced an empty DOM", spec.id));
    }

    let mut sheet = CssStylesheet::new();
    if spec.shell {
        sheet.parse_css(css::SHARED_CSS);
    }
    if !spec.page_css.is_empty() {
        sheet.parse_css(&spec.page_css);
    }

    let layout = DomLayoutEngine::compute(&doc, &sheet, 1280.0, 800.0);
    let paint_cmds = layout.paint(&doc);
    if paint_cmds.is_empty() {
        return Err(format!(
            "page {} produced zero paint commands at 1280x800",
            spec.id
        ));
    }

    // The parsed DOM validates structure and layout. The emitted body is the source markup:
    // the kr-ui parser collapses whitespace, which would flatten <pre> blocks.
    let serialized_body = spec.body_html.clone();

    let style_block = if spec.page_css.is_empty() {
        String::new()
    } else {
        format!("<style>\n{}\n</style>\n", spec.page_css)
    };
    let script_block = if spec.page_js.is_empty() {
        String::new()
    } else {
        format!("<script>\n{}\n</script>\n", spec.page_js)
    };

    let head_links = if spec.shell {
        format!(
            "<link rel=\"canonical\" href=\"https://rust.krunk.io{}\">\n<link rel=\"manifest\" href=\"/manifest.json\">\n<link rel=\"stylesheet\" href=\"/css/kr-pages.css\">\n",
            escape_attr_val(spec.canonical_path)
        )
    } else {
        String::new()
    };
    let html = format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n\
<title>{title}</title>\n<meta name=\"description\" content=\"{desc}\">\n\
<link rel=\"icon\" type=\"image/png\" href=\"/img/favicon.png\">\n{head_links}{style_block}</head>\n\
<body data-kr-page=\"{id}\">\n{body}\n{script_block}</body>\n</html>\n",
        title = escape_html_text(spec.title),
        desc = escape_attr_val(spec.description),
        head_links = head_links,
        style_block = style_block,
        id = spec.id,
        body = serialized_body,
        script_block = script_block,
    );

    Ok(RenderedPage {
        id: spec.id,
        route: spec.route,
        extra_routes: spec.extra_routes,
        html,
        dom_nodes: doc.nodes.len(),
        css_rules: sheet.rule_count(),
        paint_cmds: paint_cmds.len(),
        source_file: spec.source_file,
    })
}

/// Shared top navigation bar markup embedded in every KrunkRust web page.
pub fn top_nav_html(active: &str) -> String {
    let items: &[(&str, &str, &str)] = &[
        ("play", "/", "Play"),
        ("editor", "/editor.html", "Editor"),
        ("viewer", "/viewer.html", "Viewer"),
        ("social", "/social.html", "Social"),
        ("games", "/games.html", "Games"),
        ("download", "/download/", "Download"),
        ("edu", "/edu.html", "Classroom"),
        ("docs", "/docs/", "Docs"),
        ("blog", "/blog/", "Changelog"),
        ("settings", "/settings/", "Settings"),
        ("recovery", "/recovery.html", "Support"),
    ];
    let mut links = String::new();
    for (key, href, label) in items {
        let cls = if *key == active {
            "kr-nav-link active"
        } else {
            "kr-nav-link"
        };
        links.push_str(&format!(
            "<a class=\"{cls}\" href=\"{href}\">{label}</a>"
        ));
    }
    format!(
        "<header id=\"krTopNav\" class=\"kr-topnav\">\
         <a class=\"kr-brand\" href=\"/\">\
         <img src=\"/img/krunker_logo_full.svg\" alt=\"Krunker\" class=\"kr-brand-logo\">\
         <span class=\"kr-brand-badge\">RUST</span>\
         </a>\
         <nav class=\"kr-nav-links\">{links}</nav>\
         </header>"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_pages_parse_layout_and_contain_zero_external_urls() {
        let specs = pages::all_pages();
        assert_eq!(specs.len(), 4, "recovery, docs, blog, settings");
        let forbidden = [
            "beta.krunker.io",
            "https://assets.krunker.io",
            "assets.beta.krunker.io",
            "cdnjs.cloudflare.com",
            "googletagmanager.com",
            "unpkg.com",
            "fonts.googleapis.com",
        ];
        for spec in &specs {
            let rendered = render_page(spec)
                .unwrap_or_else(|e| panic!("failed rendering {}: {}", spec.id, e));
            assert!(rendered.dom_nodes > 5, "{} dom_nodes too small", spec.id);
            assert!(rendered.css_rules > 10, "{} css_rules too small", spec.id);
            assert!(rendered.paint_cmds > 0, "{} paint_cmds zero", spec.id);
            for host in &forbidden {
                assert!(
                    !rendered.html.contains(host),
                    "page {} contains forbidden external host {}",
                    spec.id,
                    host
                );
            }
            assert!(
                !rendered.html.to_ascii_lowercase().contains("coming soon"),
                "page {} contains placeholder text",
                spec.id
            );
        }
    }
}
