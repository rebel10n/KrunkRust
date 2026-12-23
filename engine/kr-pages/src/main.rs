use kr_pages::upstream::{render_upstream, UPSTREAM_PAGES};
use kr_pages::{css, pages, render_page};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn write_file_and_sidecars(path: &Path, bytes: &[u8], compress: bool) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("create_dir_all({}): {}", parent.display(), e))?;
    }
    fs::write(path, bytes).map_err(|e| format!("write({}): {}", path.display(), e))?;
    if compress {
        let p_str = path.to_string_lossy().to_string();
        let gz = Command::new("gzip")
            .args(["-9", "-f", "-k", &p_str])
            .status()
            .map_err(|e| format!("gzip spawn failed: {}", e))?;
        if !gz.success() {
            return Err(format!("gzip failed on {}", p_str));
        }
        let zst = Command::new("zstd")
            .args(["-19", "-q", "-f", "-k", &p_str])
            .status()
            .map_err(|e| format!("zstd spawn failed: {}", e))?;
        if !zst.success() {
            return Err(format!("zstd failed on {}", p_str));
        }
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut out_dir = PathBuf::from("/tmp/kr-pages-out");
    let mut docs_src: Option<PathBuf> = None;
    let mut upstream_src: Option<PathBuf> = None;
    let mut asset_dir: Option<PathBuf> = None;
    let mut compress = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--out" => {
                i += 1;
                if i < args.len() {
                    out_dir = PathBuf::from(&args[i]);
                }
            }
            "--docs-src" => {
                i += 1;
                if i < args.len() {
                    docs_src = Some(PathBuf::from(&args[i]));
                }
            }
            "--upstream-src" => {
                i += 1;
                if i < args.len() {
                    upstream_src = Some(PathBuf::from(&args[i]));
                }
            }
            "--asset-dir" => {
                i += 1;
                if i < args.len() {
                    asset_dir = Some(PathBuf::from(&args[i]));
                }
            }
            "--compress" => {
                compress = true;
            }
            _ => {}
        }
        i += 1;
    }

    // 1. Shared CSS
    let css_path = out_dir.join("css/kr-pages.css");
    write_file_and_sidecars(&css_path, css::SHARED_CSS.as_bytes(), compress)
        .expect("write shared css");
    println!(
        "ASSET  /css/kr-pages.css -> {} bytes",
        css::SHARED_CSS.len()
    );

    // 2. Render all Rust DOM+CSS pages
    let specs = pages::all_pages();
    let mut total_files = 1usize;
    for spec in &specs {
        let rendered = render_page(spec)
            .unwrap_or_else(|e| panic!("render_page({}) failed: {}", spec.id, e));
        let rel = rendered.route.trim_start_matches('/');
        let dest = out_dir.join(rel);
        write_file_and_sidecars(&dest, rendered.html.as_bytes(), compress)
            .unwrap_or_else(|e| panic!("write {} failed: {}", dest.display(), e));
        total_files += 1;
        println!(
            "PAGE   {:26} {:>7} B  dom_nodes={:<4} css_rules={:<4} paint_cmds={:<4} src={}",
            rendered.route,
            rendered.html.len(),
            rendered.dom_nodes,
            rendered.css_rules,
            rendered.paint_cmds,
            rendered.source_file
        );
        for &extra in rendered.extra_routes {
            let erel = extra.trim_start_matches('/');
            let edest = out_dir.join(erel);
            write_file_and_sidecars(&edest, rendered.html.as_bytes(), compress)
                .unwrap_or_else(|e| panic!("write {} failed: {}", edest.display(), e));
            total_files += 1;
            println!("ALIAS  {:26} -> {}", extra, rendered.route);
        }
    }

    // 2b. Upstream pages (rewritten to same-origin, validated through kr-ui)
    if let Some(src_dir) = &upstream_src {
        let adir = asset_dir.clone().unwrap_or_else(|| PathBuf::from("."));
        for spec in UPSTREAM_PAGES {
            let rendered = render_upstream(spec, src_dir, &adir)
                .unwrap_or_else(|e| panic!("render_upstream({}) failed: {}", spec.id, e));
            let dest = out_dir.join(rendered.route.trim_start_matches('/'));
            write_file_and_sidecars(&dest, rendered.html.as_bytes(), compress)
                .unwrap_or_else(|e| panic!("write {} failed: {}", dest.display(), e));
            total_files += 1;
            println!(
                "UPSTRM {:26} {:>7} B  dom_nodes={:<4} css_rules={:<4} paint_cmds={:<4}",
                rendered.route,
                rendered.html.len(),
                rendered.dom_nodes,
                rendered.css_rules,
                rendered.paint_cmds
            );
            for &extra in rendered.extra_routes {
                let edest = out_dir.join(extra.trim_start_matches('/'));
                write_file_and_sidecars(&edest, rendered.html.as_bytes(), compress)
                    .unwrap_or_else(|e| panic!("write {} failed: {}", edest.display(), e));
                total_files += 1;
                println!("ALIAS  {:26} -> {}", extra, rendered.route);
            }
        }
    }

    // 3. Sitemap and robots.txt
    let sitemap = pages::meta::sitemap_xml();
    write_file_and_sidecars(&out_dir.join("sitemap.xml"), sitemap.as_bytes(), compress)
        .expect("write sitemap.xml");
    total_files += 1;
    println!("META   /sitemap.xml               {:>7} B", sitemap.len());

    let robots = pages::meta::robots_txt();
    write_file_and_sidecars(&out_dir.join("robots.txt"), robots.as_bytes(), compress)
        .expect("write robots.txt");
    total_files += 1;
    println!("META   /robots.txt                {:>7} B", robots.len());

    // 4. Upstream plain-text docs (terms.txt, versions.txt) if provided
    if let Some(src_dir) = docs_src {
        for name in ["terms.txt", "privacy.txt", "versions.txt"] {
            let src = src_dir.join(name);
            if src.is_file() {
                let bytes = fs::read(&src).expect("read doc txt");
                let dest = out_dir.join("docs").join(name);
                write_file_and_sidecars(&dest, &bytes, compress).expect("write doc txt");
                total_files += 1;
                println!("DOC    /docs/{:<20} {:>7} B", name, bytes.len());
            }
        }
    }

    println!(
        "kr-pages-gen complete: {} primary files written to {} (compress={})",
        total_files,
        out_dir.display(),
        compress
    );
}
