//! Sitemap and robots.txt for `https://rust.krunk.io/`.

pub fn sitemap_xml() -> String {
    r#"<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
  <url><loc>https://rust.krunk.io/</loc><priority>1.0</priority><changefreq>daily</changefreq></url>
  <url><loc>https://rust.krunk.io/editor.html</loc><priority>0.8</priority><changefreq>weekly</changefreq></url>
  <url><loc>https://rust.krunk.io/viewer.html</loc><priority>0.7</priority><changefreq>monthly</changefreq></url>
  <url><loc>https://rust.krunk.io/social.html</loc><priority>0.8</priority><changefreq>daily</changefreq></url>
  <url><loc>https://rust.krunk.io/download/</loc><priority>0.9</priority><changefreq>weekly</changefreq></url>
  <url><loc>https://rust.krunk.io/games.html</loc><priority>0.9</priority><changefreq>weekly</changefreq></url>
  <url><loc>https://rust.krunk.io/edu.html</loc><priority>0.7</priority><changefreq>monthly</changefreq></url>
  <url><loc>https://rust.krunk.io/docs/</loc><priority>0.7</priority><changefreq>weekly</changefreq></url>
  <url><loc>https://rust.krunk.io/blog/</loc><priority>0.7</priority><changefreq>weekly</changefreq></url>
  <url><loc>https://rust.krunk.io/settings/</loc><priority>0.6</priority><changefreq>monthly</changefreq></url>
  <url><loc>https://rust.krunk.io/recovery.html</loc><priority>0.5</priority><changefreq>monthly</changefreq></url>
</urlset>
"#
    .to_string()
}

pub fn robots_txt() -> String {
    r#"User-agent: *
Disallow: /*?game*
Disallow: /*?pwa*
Disallow: /*?utm_source*
Allow: /

Sitemap: https://rust.krunk.io/sitemap.xml
"#
    .to_string()
}
