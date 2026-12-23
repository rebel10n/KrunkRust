//! Port of upstream `recovery.html`: the markup, stylesheet and stage machine are the shipped
//! page, with the background image moved to a same-origin path and the `krunker.io/cdn-cgi/trace`
//! IP lookup replaced by an empty result so the page makes no third-party request.

use crate::PageSpec;

pub fn page() -> PageSpec {
    PageSpec {
        id: "recovery",
        route: "/recovery.html",
        extra_routes: &[],
        title: "Krunker.io Account Recovery",
        description: "Krunker account recovery form.",
        canonical_path: "/recovery.html",
        body_html: include_str!("../../content/recovery-body.html").to_string(),
        page_css: include_str!("../../content/recovery.css").to_string(),
        page_js: include_str!("../../content/recovery.js").to_string(),
        source_file: "engine/kr-pages/src/pages/recovery.rs",
        shell: false,
    }
}
