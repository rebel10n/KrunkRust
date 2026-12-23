//! Shared Krunker stylesheet served same-origin at `/css/kr-pages.css`.

pub const SHARED_CSS: &str = r#"
@font-face {
  font-family: "ChakraPetch";
  src: url("/fonts/ChakraPetch-Regular.ttf") format("truetype");
  font-weight: 400;
  font-style: normal;
  font-display: swap;
}
@font-face {
  font-family: "ChakraPetch";
  src: url("/fonts/ChakraPetch-SemiBold.ttf") format("truetype");
  font-weight: 600;
  font-style: normal;
  font-display: swap;
}
@font-face {
  font-family: "ChakraPetch";
  src: url("/fonts/ChakraPetch-Bold.ttf") format("truetype");
  font-weight: 700;
  font-style: normal;
  font-display: swap;
}
@font-face {
  font-family: "GameFont";
  src: url("/fonts/OdeToIdleGaming.ttf") format("truetype");
  font-weight: 400;
  font-style: normal;
  font-display: swap;
}

:root {
  --kr-bg: #141418;
  --kr-bg-elev: #1e1e26;
  --kr-bg-card: #252530;
  --kr-border: #383848;
  --kr-text: #f3f4f8;
  --kr-muted: #a6aac0;
  --kr-accent: #fbc02d;
  --kr-accent-ink: #1b1505;
  --kr-blue: #2196f3;
  --kr-green: #4caf50;
  --kr-red: #f44336;
  --kr-purple-bg: #1b0f33;
  --kr-purple-panel: #2a1a4d;
  --kr-purple-line: #4b3680;
  --kr-radius: 8px;
  color-scheme: dark;
}

* {
  box-sizing: border-box;
}

html, body {
  margin: 0;
  padding: 0;
  background-color: #141418;
  color: #f3f4f8;
  font-family: "ChakraPetch", system-ui, -apple-system, sans-serif;
  font-size: 15px;
  line-height: 1.5;
  min-height: 100vh;
}

a {
  color: #fbc02d;
  text-decoration: none;
}

a:hover {
  text-decoration: underline;
}

.kr-topnav {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding: 0 20px;
  height: 54px;
  background-color: #101015;
  border-bottom: 2px solid #2c2c38;
  position: sticky;
  top: 0;
  z-index: 100;
}

.kr-brand {
  display: flex;
  align-items: center;
  gap: 10px;
  text-decoration: none;
}

.kr-brand-logo {
  height: 28px;
  width: auto;
  display: block;
}

.kr-brand-badge {
  display: inline-block;
  padding: 2px 7px;
  border-radius: 4px;
  background-color: #fbc02d;
  color: #1b1505;
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.06em;
}

.kr-nav-links {
  display: flex;
  align-items: center;
  gap: 4px;
  flex-wrap: wrap;
}

.kr-nav-link {
  color: #c8cbe0;
  padding: 6px 11px;
  border-radius: 6px;
  font-size: 13px;
  font-weight: 600;
  text-decoration: none;
}

.kr-nav-link:hover {
  background-color: #252530;
  color: #ffffff;
  text-decoration: none;
}

.kr-nav-link.active {
  background-color: #fbc02d;
  color: #1b1505;
}

.kr-container {
  max-width: 1200px;
  margin: 0 auto;
  padding: 24px 20px 64px;
}

.kr-card {
  background-color: #1e1e26;
  border: 1px solid #383848;
  border-radius: 10px;
  padding: 20px;
}

.kr-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  padding: 9px 16px;
  border-radius: 7px;
  border: 1px solid transparent;
  background-color: #fbc02d;
  color: #1b1505;
  font-family: "ChakraPetch", sans-serif;
  font-size: 14px;
  font-weight: 700;
  cursor: pointer;
  text-decoration: none;
}

.kr-btn:hover {
  filter: brightness(1.08);
  text-decoration: none;
}

.kr-btn.secondary {
  background-color: #252530;
  color: #f3f4f8;
  border-color: #383848;
}

.kr-btn.secondary:hover {
  border-color: #fbc02d;
  color: #fbc02d;
}

.kr-btn.blue {
  background-color: #2196f3;
  color: #ffffff;
}

.kr-btn.danger {
  background-color: #d32f2f;
  color: #ffffff;
}

.kr-input, .kr-select, .kr-textarea {
  background-color: #141418;
  color: #f3f4f8;
  border: 1px solid #383848;
  border-radius: 6px;
  padding: 8px 11px;
  font-family: "ChakraPetch", sans-serif;
  font-size: 14px;
}

.kr-input:focus, .kr-select:focus, .kr-textarea:focus {
  outline: none;
  border-color: #fbc02d;
}

.kr-badge {
  display: inline-block;
  padding: 2px 8px;
  border-radius: 4px;
  font-size: 12px;
  font-weight: 700;
  background-color: #2c2c38;
  color: #d6d9ec;
}

.kr-grid-2 {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 16px;
}

.kr-grid-3 {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 16px;
}

.kr-grid-4 {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 14px;
}

.kr-table {
  width: 100%;
  border-collapse: collapse;
  font-size: 14px;
}

.kr-table th, .kr-table td {
  text-align: left;
  padding: 10px 12px;
  border-bottom: 1px solid #2d2d3a;
}

.kr-table th {
  color: #a6aac0;
  font-weight: 600;
  font-size: 12px;
  text-transform: uppercase;
  letter-spacing: 0.05em;
}

.kr-footer {
  border-top: 1px solid #2c2c38;
  padding: 24px 20px;
  text-align: center;
  color: #8f93aa;
  font-size: 13px;
  margin-top: 40px;
}

@media (max-width: 860px) {
  .kr-grid-2, .kr-grid-3, .kr-grid-4 {
    grid-template-columns: 1fr;
  }
  .kr-topnav {
    height: auto;
    padding: 10px 14px;
    flex-direction: column;
    align-items: flex-start;
  }
}
"#;
