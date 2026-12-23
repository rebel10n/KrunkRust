//! KrunkScript docs entry page. Body text and menu are the shipped `docs.krunker.io` getting
//! started page (copied to `content/docs-main.html`); links to guides that are not mirrored point
//! at `docs.krunker.io`.

use crate::{top_nav_html, PageSpec};

pub fn page() -> PageSpec {
    let nav = top_nav_html("docs");
    let body_html = format!(
        "{nav}\n<div class=\"doc-shell\">\n<aside class=\"doc-nav\"><div class=\"doc-nav-title\">KrunkScript Docs</div><ul class=\"doc-menu\">{menu}</ul>\
<ul class=\"doc-menu\"><li><a href=\"/docs/terms.txt\">Terms (terms.txt)</a></li><li><a href=\"/docs/privacy.txt\">Privacy (privacy.txt)</a></li><li><a href=\"/docs/versions.txt\">Changelog (versions.txt)</a></li></ul></aside>\n\
<main class=\"doc-main\">{main}</main>\n</div>",
        menu = include_str!("../../content/docs-nav.html"),
        main = include_str!("../../content/docs-main.html"),
    );

    let page_css = r#"
.doc-shell { display: grid; grid-template-columns: 260px 1fr; min-height: calc(100vh - 54px); }
.doc-nav { background: #16161e; border-right: 1px solid #2e2e3d; padding: 18px 14px; position: sticky; top: 54px; height: calc(100vh - 54px); overflow-y: auto; }
.doc-nav-title { font-size: 16px; font-weight: 700; color: #fbc02d; margin-bottom: 10px; }
.doc-menu { list-style: none; padding: 0; margin: 0 0 14px; display: flex; flex-direction: column; gap: 4px; }
.doc-menu a { display: block; padding: 7px 10px; border-radius: 6px; color: #c8cbe0; font-size: 13px; font-weight: 600; }
.doc-menu a:hover, .doc-menu a.active { background: #252532; color: #fbc02d; text-decoration: none; }
.doc-main { max-width: 860px; padding: 28px 34px 72px; }
.doc-main h1 { margin: 0 0 10px; font-size: 30px; }
.doc-main h2 { margin: 26px 0 10px; font-size: 22px; color: #fbc02d; }
.doc-main h3 { margin: 18px 0 8px; font-size: 17px; }
.doc-main blockquote { background: #232036; border-left: 3px solid #fbc02d; margin: 14px 0; padding: 2px 14px; border-radius: 6px; }
pre { background: #101016; border: 1px solid #2e2e3d; border-radius: 8px; padding: 14px; font-family: ui-monospace, Menlo, monospace; font-size: 13px; overflow-x: auto; color: #e6e9f8; }
code { background: #222230; padding: 1px 5px; border-radius: 4px; font-family: ui-monospace, Menlo, monospace; font-size: 0.92em; }
pre code { background: transparent; padding: 0; }
@media (max-width: 820px) { .doc-shell { grid-template-columns: 1fr; } .doc-nav { position: static; height: auto; } .doc-main { padding: 20px 16px; } }
"#
    .to_string();

    PageSpec {
        id: "docs",
        route: "/docs/index.html",
        extra_routes: &[],
        title: "Getting Started with KrunkScript - KrunkScript Docs",
        description: "KrunkScript getting started guide, with the shipped terms, privacy and changelog text files.",
        canonical_path: "/docs/",
        body_html,
        page_css,
        page_js: String::new(),
        source_file: "engine/kr-pages/src/pages/docs.rs",
        shell: true,
    }
}
