use crate::{top_nav_html, PageSpec};

pub fn page() -> PageSpec {
    let nav = top_nav_html("settings");
    let body_html = format!(
        r#"{nav}
<main class="kr-container set-wrap">
  <div class="set-head kr-card">
    <div>
      <h1>Client settings</h1>
      <p class="set-sub">Reads and writes the <code>kro_setngss_*</code> graphics keys that the client at <code>rust.krunk.io/</code> seeds in <code>localStorage</code>.</p>
    </div>
    <div class="set-actions">
      <button id="exportSetBtn" class="kr-btn secondary" type="button">Export JSON</button>
      <button id="resetSetBtn" class="kr-btn danger" type="button">Reset Defaults</button>
      <a class="kr-btn" href="/">Apply &amp; Play</a>
    </div>
  </div>

  <div class="kr-grid-2">
    <section class="kr-card set-sec">
      <h2>Graphics and performance</h2>
      <div class="set-row"><label for="s_resolution">Resolution scale</label><input id="s_resolution" type="range" min="0.2" max="2" step="0.1" value="1"><span id="v_resolution">1</span></div>
      <div class="set-row"><label for="s_shadows">Shadows</label><input id="s_shadows" type="checkbox"></div>
      <div class="set-row"><label for="s_softShad">Soft shadows</label><input id="s_softShad" type="checkbox"></div>
      <div class="set-row"><label for="s_highResShad">High-res shadows</label><input id="s_highResShad" type="checkbox"></div>
      <div class="set-row"><label for="s_shadowsDynamic">Dynamic shadows</label><input id="s_shadowsDynamic" type="checkbox"></div>
      <div class="set-row"><label for="s_ambientShading">Ambient shading</label><input id="s_ambientShading" type="checkbox"></div>
    </section>
  </div>

  <section class="kr-card set-dump">
    <h2>Active localStorage Preview (<span id="setCount">0</span> keys)</h2>
    <textarea id="setJson" class="kr-textarea set-ta" rows="7" readonly></textarea>
  </section>
</main>"#
    );

    let page_css = r#"
.set-wrap { max-width: 980px; }
.set-head { display: flex; justify-content: space-between; align-items: center; gap: 16px; flex-wrap: wrap; margin-bottom: 18px; }
.set-head h1 { margin: 0 0 4px; font-size: 26px; }
.set-sub { margin: 0; color: #a6aac0; font-size: 13px; }
.set-actions { display: flex; gap: 8px; flex-wrap: wrap; }
.set-sec h2 { margin: 0 0 12px; font-size: 18px; color: #fbc02d; }
.set-row { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 8px 0; border-bottom: 1px solid #2b2b38; font-size: 14px; }
.set-row label { flex: 1; color: #d6d9ec; }
.set-dump { margin-top: 18px; }
.set-dump h2 { margin: 0 0 10px; font-size: 16px; color: #fbc02d; }
.set-ta { width: 100%; font-family: ui-monospace, Menlo, monospace; font-size: 12px; }
"#.to_string();

    let page_js = r#"
(function () {
  var DEFAULTS = {
    resolution: "1", shadows: "false", softShad: "false", highResShad: "false",
    shadowsDynamic: "false", ambientShading: "false"
  };

  function key(k) { return "kro_setngss_" + k; }

  function loadAll() {
    var out = {};
    Object.keys(DEFAULTS).forEach(function (k) {
      var val = localStorage.getItem(key(k));
      if (val === null) val = DEFAULTS[k];
      out[key(k)] = val;
      var el = document.getElementById("s_" + k);
      if (!el) return;
      if (el.type === "checkbox") {
        el.checked = (val === "true");
      } else {
        el.value = val;
        var vEl = document.getElementById("v_" + k);
        if (vEl) vEl.textContent = val;
      }
    });
    document.getElementById("setCount").textContent = String(Object.keys(out).length);
    document.getElementById("setJson").value = JSON.stringify(out, null, 2);
  }

  Object.keys(DEFAULTS).forEach(function (k) {
    var el = document.getElementById("s_" + k);
    if (!el) return;
    el.addEventListener("input", function () {
      var v = el.type === "checkbox" ? String(el.checked) : String(el.value);
      localStorage.setItem(key(k), v);
      loadAll();
    });
  });

  document.getElementById("resetSetBtn").onclick = function () {
    Object.keys(DEFAULTS).forEach(function (k) { localStorage.setItem(key(k), DEFAULTS[k]); });
    loadAll();
  };

  document.getElementById("exportSetBtn").onclick = function () {
    var blob = new Blob([document.getElementById("setJson").value], { type: "application/json" });
    var a = document.createElement("a");
    a.href = URL.createObjectURL(blob);
    a.download = "krunker-settings.json";
    a.click();
  };

  loadAll();
})();
"#.to_string();

    PageSpec {
        id: "settings",
        route: "/settings/index.html",
        extra_routes: &[],
        title: "Krunker Settings - Graphics, Controls & HUD",
        description: "Manage Krunker client kro_setngss_* settings in browser storage on rust.krunk.io.",
        canonical_path: "/settings/",
        body_html,
        page_css,
        page_js,
        source_file: "engine/kr-pages/src/pages/settings.rs",
        shell: true,
    }
}
