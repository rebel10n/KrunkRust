//! Upstream page port. The six Vite-built pages (editor, viewer, social, games, edu, download)
//! are loaded from a directory of fetched upstream HTML, URL-rewritten so every subresource is
//! same-origin on the Rust host, validated through the `kr-ui` DOM + CSS layout engine, and
//! emitted. Upstream bytes are read at generation time and are not committed to git.

use kr_ui::css_layout::{CssStylesheet, DomLayoutEngine};
use kr_ui::html_parse::DomDocument;
use std::fs;
use std::path::Path;

use crate::RenderedPage;

pub struct UpstreamSpec {
    pub id: &'static str,
    pub route: &'static str,
    pub extra_routes: &'static [&'static str],
    /// File name under the upstream source directory.
    pub src_file: &'static str,
}

pub const UPSTREAM_PAGES: &[UpstreamSpec] = &[
    UpstreamSpec { id: "editor", route: "/editor.html", extra_routes: &[], src_file: "editor.html" },
    UpstreamSpec { id: "viewer", route: "/viewer.html", extra_routes: &[], src_file: "viewer.html" },
    UpstreamSpec {
        id: "social",
        route: "/social.html",
        extra_routes: &[],
        src_file: "social.html",
    },
    UpstreamSpec { id: "games", route: "/games.html", extra_routes: &["/games/index.html"], src_file: "games.html" },
    UpstreamSpec { id: "edu", route: "/edu.html", extra_routes: &[], src_file: "edu.html" },
    UpstreamSpec {
        id: "download",
        route: "/download/index.html",
        extra_routes: &["/downloads/index.html"],
        src_file: "download.html",
    },
];

/// Remove the text between `start` and the next `end` (inclusive), for every occurrence.
fn cut_between(s: &str, start: &str, end: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find(start) {
        out.push_str(&rest[..i]);
        let tail = &rest[i..];
        match tail.find(end) {
            Some(j) => rest = &tail[j + end.len()..],
            None => {
                rest = "";
                break;
            }
        }
    }
    out.push_str(rest);
    out
}

const RUNTIME_URL_GUARD: &str = r#"<script>(function(){
var MAP=[
["https://assets.beta.krunker.io/download/files/","/download/files/"],
["https://assets.beta.krunker.io/","https://assets.krunk.io/"],
["https://assets.krunker.io/","https://assets.krunk.io/"],
["https://gapi.beta.krunker.io","https://gapi.krunk.io"],
["https://api.beta.krunker.io","https://api.krunk.io"],
["https://social.beta.krunker.io","https://social.krunk.io"],
["wss://social.beta.krunker.io","wss://social.krunk.io"],
["https://crucible.frvr.com","https://auth.krunk.io"],
["https://staging.crucible.frvr.com","https://staging.krunk.io"],
["https://cdnjs.cloudflare.com/","/libs/vendor/cdnjs/"]
];
var DROP=["cookie-cdn.cookiepro.com","pagead2.googlesyndication.com","googletagmanager.com","google-analytics.com","analytics.google.com","coeus.frvr.com"];
function isDrop(u){if(typeof u!=="string")return false;for(var i=0;i<DROP.length;i++){if(u.indexOf(DROP[i])!==-1)return true;}return false;}
function rw(u){if(typeof u!=="string")return u;for(var i=0;i<MAP.length;i++){if(u.indexOf(MAP[i][0])===0)return MAP[i][1]+u.slice(MAP[i][0].length);}return u;}
var _f=window.fetch;
if(_f){window.fetch=function(i,n){var u=typeof i==="string"?i:(i&&i.url);if(isDrop(u))return Promise.resolve(new Response("",{status:204}));var r=rw(u);if(r!==u)i=typeof i==="string"?r:new Request(r,i);return _f.call(this,i,n);};}
var _o=XMLHttpRequest.prototype.open;
XMLHttpRequest.prototype.open=function(m,u){var s=String(u);if(isDrop(s))s="data:text/plain,";else s=rw(s);var a=Array.prototype.slice.call(arguments);a[1]=s;return _o.apply(this,a);};
var _ws=window.WebSocket;
if(_ws){window.WebSocket=function(u,p){var s=rw(String(u));return p!==undefined?new _ws(s,p):new _ws(s);};window.WebSocket.prototype=_ws.prototype;window.WebSocket.CONNECTING=_ws.CONNECTING;window.WebSocket.OPEN=_ws.OPEN;window.WebSocket.CLOSING=_ws.CLOSING;window.WebSocket.CLOSED=_ws.CLOSED;}
var d=Object.getOwnPropertyDescriptor(HTMLImageElement.prototype,"src");
if(d&&d.set){Object.defineProperty(HTMLImageElement.prototype,"src",{configurable:true,get:d.get,set:function(v){var s=String(v);if(isDrop(s))return;return d.set.call(this,rw(s));}});}
})();</script>"#;

/// Rewrite upstream absolute URLs to same-origin paths and drop third-party analytics.
pub fn rewrite(html: &str) -> String {
    // Upstream ships an HTML comment addressed to AI tools. It is page content, not an
    // instruction for this build, and is dropped.
    let mut s = cut_between(html, "<!-- *very important*", "-->");
    s = cut_between(&s, "<script async src=\"https://www.googletagmanager.com", "</script>");
    s = cut_between(&s, "<script>function gtag()", "</script>");
    s = s.replace("https://assets.beta.krunker.io/download/files/", "/download/files/");
    s = s.replace("https://assets.krunker.io/", "/");
    s = s.replace("https://cdnjs.cloudflare.com/", "/libs/vendor/cdnjs/");
    s = s.replace("https://krunker.io/", "https://rust.krunk.io/");
    if let Some(pos) = s.find("<head>") {
        let at = pos + "<head>".len();
        s.insert_str(at, RUNTIME_URL_GUARD);
    }
    s
}

/// Parse every `<link rel="stylesheet" href="./css/x.css">` and `<style>` block into one sheet
/// so the layout pass sees the same rules a browser would.
fn collect_css(html: &str, asset_dir: &Path) -> (CssStylesheet, usize) {
    let mut sheet = CssStylesheet::new();
    let mut files = 0usize;
    let mut rest = html;
    while let Some(i) = rest.find("<link rel=\"stylesheet\" href=\"") {
        let tail = &rest[i + "<link rel=\"stylesheet\" href=\"".len()..];
        let Some(j) = tail.find('"') else { break };
        let href = &tail[..j];
        rest = &tail[j..];
        let path = href.split('?').next().unwrap_or(href).trim_start_matches("./").trim_start_matches('/');
        if href.starts_with("http") {
            continue;
        }
        if let Ok(text) = fs::read_to_string(asset_dir.join(path)) {
            sheet.parse_css(&text);
            files += 1;
        }
    }
    let mut rest = html;
    while let Some(i) = rest.find("<style") {
        let tail = &rest[i..];
        let Some(a) = tail.find('>') else { break };
        let Some(b) = tail.find("</style>") else { break };
        if b > a {
            sheet.parse_css(&tail[a + 1..b]);
        }
        rest = &tail[b + "</style>".len()..];
    }
    (sheet, files)
}

pub fn render_upstream(
    spec: &UpstreamSpec,
    src_dir: &Path,
    asset_dir: &Path,
) -> Result<RenderedPage, String> {
    let path = src_dir.join(spec.src_file);
    let raw = fs::read_to_string(&path).map_err(|e| format!("read {}: {}", path.display(), e))?;
    let html = rewrite(&raw);

    let doc = DomDocument::parse_html(&html);
    if doc.nodes.len() < 4 {
        return Err(format!("{}: DOM has {} nodes", spec.id, doc.nodes.len()));
    }
    let (sheet, _css_files) = collect_css(&html, asset_dir);
    let layout = DomLayoutEngine::compute(&doc, &sheet, 1280.0, 800.0);
    let paint = layout.paint(&doc);

    Ok(RenderedPage {
        id: spec.id,
        route: spec.route,
        extra_routes: spec.extra_routes,
        html,
        dom_nodes: doc.nodes.len(),
        css_rules: sheet.rule_count(),
        paint_cmds: paint.len(),
        source_file: "engine/kr-pages/src/upstream.rs",
    })
}
