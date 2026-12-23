// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Loads the real shipped Krunker UI markup (`ui/body.html`), real binary KRS1 stylesheets
// (`css/ua.kst`, `css/frvr.kst`, `ui/io.kst`), and real Krunker CSS rules (`main.css`) into
// the `kr-ui` DOM + CSS layout + paint engine.

use super::css_layout::{CssStylesheet, DomLayoutEngine, DomPaintCmd};
use super::html_parse::DomDocument;
use super::kst::{decode_kst, decode_kst_string_table};
use std::fs;
use std::path::Path;

pub const DEFAULT_BODY_HTML_PATH: &str =
    "/home/dev/src/krunker-beta/leak/pack/files/ui/body.html";
pub const DEFAULT_UA_KST_PATH: &str =
    "/home/dev/src/krunker-beta/leak/pack/files/css/ua.kst";
pub const DEFAULT_FRVR_KST_PATH: &str =
    "/home/dev/src/krunker-beta/leak/pack/files/css/frvr.kst";
pub const DEFAULT_IO_KST_PATH: &str =
    "/home/dev/src/krunker-beta/leak/pack/files/ui/io.kst";
pub const DEFAULT_MAIN_CSS_PATH: &str =
    "/home/dev/src/KrunkNative/ui/css/main.css";

#[derive(Debug, Clone)]
pub struct KstLoadStats {
    pub ua_strings: usize,
    pub ua_rules: usize,
    pub frvr_strings: usize,
    pub frvr_rules: usize,
    pub io_strings: usize,
    pub io_rules: usize,
    pub main_css_rules: usize,
}

/// Real Krunker DOM + CSS runtime backed by `ui/body.html`, `ua.kst`, `frvr.kst`, `io.kst`,
/// and `main.css`.
#[derive(Debug, Clone)]
pub struct KrUiDocument {
    pub doc: DomDocument,
    pub sheet: CssStylesheet,
    pub stats: KstLoadStats,
}

impl KrUiDocument {
    // ADAPTER wrapping IDA 0x5f5210/0x5f7170 (boot_assets.rs:43) + IDA 0x117c030 (html.rs:332) + IDA 0x10b7960 (css/table.rs:366)
    /// Load the real shipped `body.html`, decode `ua.kst` / `frvr.kst` / `io.kst`, and cascade
    /// `main.css` into a live `KrUiDocument`.
    pub fn load_default() -> Result<Self, String> {
        let body_path = crate::text_metrics::font_path("KR_BODY_HTML_PATH", DEFAULT_BODY_HTML_PATH);
        let ua_path = crate::text_metrics::font_path("KR_UA_KST_PATH", DEFAULT_UA_KST_PATH);
        let frvr_path = crate::text_metrics::font_path("KR_FRVR_KST_PATH", DEFAULT_FRVR_KST_PATH);
        let io_path = crate::text_metrics::font_path("KR_IO_KST_PATH", DEFAULT_IO_KST_PATH);
        let css_path = crate::text_metrics::font_path("KR_MAIN_CSS_PATH", DEFAULT_MAIN_CSS_PATH);
        let html = fs::read_to_string(&body_path).map_err(|e| {
            format!(
                "failed to read real Krunker body.html ({}): {}",
                body_path, e
            )
        })?;
        let doc = DomDocument::parse_html(&html);

        let mut sheet = CssStylesheet::new();
        let mut stats = KstLoadStats {
            ua_strings: 0,
            ua_rules: 0,
            frvr_strings: 0,
            frvr_rules: 0,
            io_strings: 0,
            io_rules: 0,
            main_css_rules: 0,
        };

        // 1. Decode real binary KRS1 stylesheets (`ua.kst`, `frvr.kst`, `io.kst`)
        if let Ok(bytes) = fs::read(&ua_path) {
            if let Ok(kst) = decode_kst(&bytes) {
                stats.ua_strings = kst.strings.len();
                stats.ua_rules = kst.rules.len();
                sheet.extend_from_kst(&kst);
            } else if let Ok((_, strs)) = decode_kst_string_table(&bytes) {
                stats.ua_strings = strs.len();
            }
        }
        if let Ok(bytes) = fs::read(&frvr_path) {
            if let Ok(kst) = decode_kst(&bytes) {
                stats.frvr_strings = kst.strings.len();
                stats.frvr_rules = kst.rules.len();
                sheet.extend_from_kst(&kst);
            } else if let Ok((_, strs)) = decode_kst_string_table(&bytes) {
                stats.frvr_strings = strs.len();
            }
        }
        if let Ok(bytes) = fs::read(&io_path) {
            if let Ok(kst) = decode_kst(&bytes) {
                stats.io_strings = kst.strings.len();
                stats.io_rules = kst.rules.len();
                sheet.extend_from_kst(&kst);
            } else if let Ok((_, strs)) = decode_kst_string_table(&bytes) {
                stats.io_strings = strs.len();
            }
        }

        // 2. Load real Krunker `main.css` rules (exact CSS counterpart of `io.kst`)
        if Path::new(&css_path).is_file() {
            if let Ok(css_text) = fs::read_to_string(&css_path) {
                let before = sheet.rule_count();
                sheet.parse_css(&css_text);
                stats.main_css_rules = sheet.rule_count().saturating_sub(before);
            }
        }

        Ok(Self { doc, sheet, stats })
    }

    /// Run CSS cascade + layout + paint for viewport `(width, height)`.
    pub fn layout_and_paint(&self, width: f32, height: f32) -> Vec<DomPaintCmd> {
        let engine = DomLayoutEngine::compute(&self.doc, &self.sheet, width, height);
        engine.paint(&self.doc)
    }

    /// Helper to set inline style on an element by its real DOM `id`.
    pub fn set_id_style(&mut self, id: &str, prop: &str, val: &str) {
        if let Some(nid) = self.doc.by_id(id) {
            self.doc.set_style(nid, prop, val);
        }
    }

    /// Helper to set text content on an element by its real DOM `id`.
    pub fn set_id_text(&mut self, id: &str, text: impl Into<String>) {
        if let Some(nid) = self.doc.by_id(id) {
            self.doc.set_text_content(nid, text);
        }
    }

    /// Helper to set innerHTML on an element by its real DOM `id`.
    pub fn set_id_html(&mut self, id: &str, html: &str) {
        if let Some(nid) = self.doc.by_id(id) {
            self.doc.set_inner_html(nid, html);
        }
    }

    /// Helper to set an attribute on an element by its real DOM `id`.
    pub fn set_id_attr(&mut self, id: &str, attr: &str, val: impl Into<String>) {
        if let Some(nid) = self.doc.by_id(id) {
            self.doc.set_attr(nid, attr, val);
        }
    }

    /// Helper to add a CSS class on an element by its real DOM `id`.
    pub fn add_id_class(&mut self, id: &str, cls: &str) {
        if let Some(nid) = self.doc.by_id(id) {
            self.doc.add_class(nid, cls);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::css_layout::DomPaintCmd;

    #[test]
    fn loads_real_body_html_and_decodes_kst_stylesheets() {
        let ui = KrUiDocument::load_default().expect("load real Krunker UI document");

        // Verify KRS1 string tables decoded from all three shipped .kst files
        assert!(ui.stats.ua_strings > 100, "ua.kst strings: {}", ui.stats.ua_strings);
        assert!(ui.stats.ua_rules >= 10, "ua.kst rules: {}", ui.stats.ua_rules);
        assert!(
            ui.stats.frvr_strings > 1000,
            "frvr.kst strings: {}",
            ui.stats.frvr_strings
        );
        assert!(
            ui.stats.io_strings > 1000,
            "io.kst strings: {}",
            ui.stats.io_strings
        );
        assert!(
            ui.stats.main_css_rules > 100,
            "main.css rules: {}",
            ui.stats.main_css_rules
        );

        // Verify real body.html DOM ids exist
        for id in [
            "uiBase",
            "game-overlay",
            "loadingBg",
            "loadingMapCard",
            "loadingMapName",
            "loadingMapBar",
            "frvrMenuMobileHolder",
            "errorNotification",
            "menuHolder",
            "menuHider",
            "menuClassContainer",
            "mainMenuUIMount",
            "inGameUI",
            "topLeftHolder",
            "timerHolder",
            "timerVal",
            "topRight",
            "leaderboardHolder",
            "killFeed",
            "bottomLeftHolder",
            "bottomLeftHealthBar",
            "bottomRight",
            "ammoHolder",
            "aimRecticle",
            "hitmarker",
            "chatUI",
            "windowHolder",
            "menuWindow",
        ] {
            assert!(ui.doc.by_id(id).is_some(), "missing real DOM id #{}", id);
        }

        // Verify layout + paint runs cleanly on the real DOM
        let mut live = ui.clone();
        live.set_id_style("loadingBg", "display", "block");
        live.set_id_style("loadingMapCard", "display", "block");
        live.set_id_text("loadingMapName", "SANDSTORM");
        let cmds = live.layout_and_paint(1280.0, 720.0);
        assert!(
            cmds.iter().any(|c| matches!(c, DomPaintCmd::Text { text, .. } if text == "SANDSTORM")),
            "expected SANDSTORM text paint command from #loadingMapName"
        );
    }

    #[test]
    fn audits_all_404_body_html_ids_in_dom_layout_engine() {
        let ui = KrUiDocument::load_default().expect("load real Krunker UI document");
        let all_ids = ui.doc.all_ids();
        assert_eq!(all_ids.len(), 404, "expected all 404 real body.html IDs");

        let engine = DomLayoutEngine::compute(&ui.doc, &ui.sheet, 1280.0, 720.0);
        let mut resolved = 0usize;
        let mut styled_by_css = 0usize;
        let mut unstyled_ids: Vec<&str> = Vec::new();

        for id in &all_ids {
            if let Some(nid) = ui.doc.by_id(id) {
                resolved += 1;
                let has_rule = ui.sheet.rules.iter().any(|r| {
                    r.selectors.iter().any(|s| {
                        s.parts
                            .iter()
                            .any(|p| p.id.as_deref() == Some(*id))
                    })
                });
                let has_inline = !ui.doc.nodes[nid].inline_style().is_empty();
                let st = &engine.styles[nid];
                let _ = st.display;
                if has_rule || has_inline {
                    styled_by_css += 1;
                } else {
                    unstyled_ids.push(id);
                }
            }
        }

        assert_eq!(resolved, 404, "every body.html ID must resolve in DomDocument");
        println!(
            "BODY_HTML_404_AUDIT: total={} resolved={} styled_by_css_or_inline={} unstyled={}",
            all_ids.len(),
            resolved,
            styled_by_css,
            unstyled_ids.len()
        );
        println!("UNSTYLED_IDS: {}", unstyled_ids.join(", "));
    }
}
