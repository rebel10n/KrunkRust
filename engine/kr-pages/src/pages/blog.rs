//! Release log browser over the shipped `/docs/versions.txt`. Upstream has no blog page
//! (`/blog` is 404 on beta.krunker.io and krunker.io), so this page only renders that file.

use crate::{top_nav_html, PageSpec};

pub fn page() -> PageSpec {
    let nav = top_nav_html("blog");
    let body_html = format!(
        r#"{nav}
<main class="kr-container blog-wrap">
  <header class="blog-head kr-card">
    <div>
      <h1>Changelog</h1>
      <p class="blog-sub">Entries parsed from <a href="/docs/versions.txt">/docs/versions.txt</a>. Upstream has no blog page, this is a viewer for that file.</p>
    </div>
    <div class="blog-controls">
      <input id="blogSearch" class="kr-input" placeholder="Filter entries">
      <select id="blogLimit" class="kr-select">
        <option value="15">Latest 15</option>
        <option value="40">Latest 40</option>
        <option value="100">Latest 100</option>
      </select>
    </div>
  </header>
  <section id="blogStats" class="blog-stats"></section>
  <div id="blogList" class="blog-list"></div>
</main>"#
    );

    let page_css = r#"
.blog-wrap { max-width: 960px; }
.blog-head { display: flex; justify-content: space-between; align-items: center; gap: 16px; flex-wrap: wrap; margin-bottom: 18px; }
.blog-head h1 { margin: 0 0 4px; font-size: 26px; }
.blog-sub { margin: 0; color: #a6aac0; font-size: 14px; }
.blog-controls { display: flex; gap: 8px; flex-wrap: wrap; }
.blog-stats { margin-bottom: 14px; color: #a6aac0; font-size: 13px; }
.blog-list { display: flex; flex-direction: column; gap: 14px; }
.blog-post { background: #1e1e26; border: 1px solid #343446; border-radius: 10px; padding: 18px 20px; }
.blog-post-title { font-size: 18px; font-weight: 700; color: #fbc02d; margin-bottom: 8px; }
.blog-items { margin: 0; padding-left: 18px; color: #d8dcef; font-size: 14px; line-height: 1.65; }
"#
    .to_string();

    let page_js = r#"
(function () {
  var entries = [];
  function parse(text) {
    var blocks = [], cur = null;
    text.split(/\r?\n/).forEach(function (raw) {
      var line = raw.trim();
      if (!line) return;
      if (/^==\s*(.+?)\s*==$/.test(line)) {
        if (cur && cur.items.length) blocks.push(cur);
        cur = { title: line.replace(/^==\s*/, "").replace(/\s*==$/, ""), items: [] };
      } else if (/^\*\s+/.test(line) && cur) {
        cur.items.push("[" + line.replace(/^\*\s+/, "") + "]");
      } else if (cur) {
        cur.items.push(line.replace(/^[-*]\s*/, ""));
      }
    });
    if (cur && cur.items.length) blocks.push(cur);
    return blocks;
  }
  function esc(t) { return t.replace(/&/g, "&amp;").replace(/</g, "&lt;"); }
  function render() {
    var q = document.getElementById("blogSearch").value.trim().toLowerCase();
    var limit = Number(document.getElementById("blogLimit").value) || 15;
    var f = entries.filter(function (p) {
      return !q || p.title.toLowerCase().indexOf(q) !== -1 || p.items.some(function (i) { return i.toLowerCase().indexOf(q) !== -1; });
    });
    var shown = f.slice(0, limit);
    document.getElementById("blogStats").textContent = "Showing " + shown.length + " of " + f.length + " entries (" + entries.length + " parsed).";
    document.getElementById("blogList").innerHTML = shown.map(function (p) {
      return "<article class='blog-post'><div class='blog-post-title'>" + esc(p.title) + "</div><ul class='blog-items'>" +
        p.items.map(function (i) { return "<li>" + esc(i) + "</li>"; }).join("") + "</ul></article>";
    }).join("");
  }
  document.getElementById("blogSearch").addEventListener("input", render);
  document.getElementById("blogLimit").addEventListener("change", render);
  fetch("/docs/versions.txt").then(function (r) {
    if (!r.ok) throw new Error("HTTP " + r.status);
    return r.text();
  }).then(function (t) { entries = parse(t); render(); }).catch(function (e) {
    document.getElementById("blogStats").textContent = "Could not load /docs/versions.txt: " + e.message;
  });
})();
"#
    .to_string();

    PageSpec {
        id: "blog",
        route: "/blog/index.html",
        extra_routes: &[],
        title: "Krunker changelog",
        description: "Release entries from /docs/versions.txt.",
        canonical_path: "/blog/",
        body_html,
        page_css,
        page_js,
        source_file: "engine/kr-pages/src/pages/blog.rs",
        shell: true,
    }
}
