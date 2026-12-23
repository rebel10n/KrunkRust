//! Anti-cheat detector engine reconstructed 1:1 from `kr_ac_bg-1fc1502df31a.wasm`.
//!
//! Contains all 25 rules (`id=28` through `id=52`) across all 6 rule kinds, the binary XOR
//! rule-table codec, the stepped timer scheduler (`20-60s` initial delay, `40-99ms` per-rule
//! pacing, `300-600s` sweep interval), JSON report formatting, HMAC-SHA384 report encryption,
//! and the `wasm32` browser runtime bindings.

use crate::crypto::{encrypt_report, xor_blob};

/// Report channel tag passed as the first argument to `send(tag, payload)`.
pub const REPORT_TAG: &str = "_r";

/// Initial delay range in milliseconds before the first rule runs (`floor(random * 40001) + 20000`).
pub const INITIAL_DELAY_MIN_MS: u64 = 20_000;
pub const INITIAL_DELAY_SPAN_MS: u64 = 40_001;

/// Per-rule pacing delay range in milliseconds (`floor(random * 60) + 40`).
pub const STEP_DELAY_MIN_MS: u64 = 40;
pub const STEP_DELAY_SPAN_MS: u64 = 60;

/// Delay range in milliseconds between completed full sweeps (`floor(random * 300001) + 300000`).
pub const SWEEP_DELAY_MIN_MS: u64 = 300_000;
pub const SWEEP_DELAY_SPAN_MS: u64 = 300_001;

/// All 6 detector rule variants decoded by `func 98` and dispatched by `func 30` in `kr_ac_bg.wasm`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuleKind {
    /// Wire kind `0`: check `window.localStorage.getItem(key)` for each key.
    /// Reports a JSON object `{ "<key>": true, ... }` for all present keys.
    LocalStorageKeys(Vec<String>),
    /// Wire kind `1`: walk `window.<path...>` via `Reflect.get`.
    /// Reports `true` if the resolved value is neither `null` nor `undefined`.
    GlobalPathExists(Vec<String>),
    /// Wire kind `2`: walk `window.<path[0..n-1]>`, read `Reflect.get(parent, path[n-1])`,
    /// call `.toString()`, and check whether the result contains `needle`.
    PropertyToStringContains { path: Vec<String>, needle: String },
    /// Wire kind `3`: walk `window.<path...>`, call `Function.prototype.toString.apply(val, [])`,
    /// and check whether the source contains `needle`.
    FunctionSourceContains { path: Vec<String>, needle: String },
    /// Wire kind `4`: call `document.querySelector(selector)`.
    /// Reports `true` if a non-null/non-undefined element matches.
    DomQuerySelector(String),
    /// Wire kind `5`: call `document.evaluate("//text()[contains(., <quoted>)]", document, null, 9, null).singleNodeValue`.
    /// Reports `true` if a matching text node exists.
    XPathTextContains(String),
}

/// Single anti-cheat detection rule with its numeric wire `id`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub id: u32,
    pub kind: RuleKind,
}

/// Finding emitted by a triggered rule (`{"id":<id>,"v":<value_json>}`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub id: u32,
    /// Raw JSON literal for `"v"`: either `"true"` or a JSON object of matched localStorage keys.
    pub value_json: String,
}

/// Return all 25 default rules decoded from `0x100dc2..0x10144e` in `kr_ac_bg-1fc1502df31a.wasm`.
pub fn default_rules() -> Vec<Rule> {
    fn ss(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_owned()).collect()
    }

    vec![
        Rule {
            id: 28,
            kind: RuleKind::LocalStorageKeys(ss(&[
                "xian_profiles_v82",
                "xian_autoload_profile_v82",
                "xian_profiles_v81",
                "xian_autoload_profile_v81",
                "xian_profiles_v8",
                "xian_autoload_profile_v8",
                "xian_profiles_v75",
                "xian_autoload_profile_v75",
            ])),
        },
        Rule {
            id: 29,
            kind: RuleKind::LocalStorageKeys(ss(&["krunkerAimbotSettings"])),
        },
        Rule {
            id: 30,
            kind: RuleKind::LocalStorageKeys(ss(&["kontraceptiv"])),
        },
        Rule {
            id: 31,
            kind: RuleKind::GlobalPathExists(ss(&["window", "kontraceptiv"])),
        },
        Rule {
            id: 32,
            kind: RuleKind::LocalStorageKeys(ss(&["ksconfig", "ksconfigPresets"])),
        },
        Rule {
            id: 33,
            kind: RuleKind::LocalStorageKeys(ss(&["ksc__$configs"])),
        },
        Rule {
            id: 34,
            kind: RuleKind::LocalStorageKeys(ss(&[
                "utilities_NameTags",
                "utilities_PlayerChams",
                "utilities_AutoSlide",
                "utilities_AutoReload",
                "utilities_FastAim",
                "utilities_AutoShoot",
                "utilities_PlayerWireFrame",
            ])),
        },
        Rule {
            id: 35,
            kind: RuleKind::GlobalPathExists(ss(&["window", "getMenuPlayer"])),
        },
        Rule {
            id: 36,
            kind: RuleKind::GlobalPathExists(ss(&["window", "getGameConfig"])),
        },
        Rule {
            id: 37,
            kind: RuleKind::LocalStorageKeys(ss(&["{\"exports\":[\"playerConfig\"]}"])),
        },
        Rule {
            id: 38,
            kind: RuleKind::XPathTextContains("INJECTED KRUNKER SNIPER".to_owned()),
        },
        Rule {
            id: 39,
            kind: RuleKind::XPathTextContains("OVERHAX KRUNKER PLUS".to_owned()),
        },
        Rule {
            id: 40,
            kind: RuleKind::XPathTextContains("OVERHAX/THEGUY3ds + Krunkerr".to_owned()),
        },
        Rule {
            id: 41,
            kind: RuleKind::LocalStorageKeys(ss(&["krl", "scriptinfo", "userScripts"])),
        },
        Rule {
            id: 42,
            kind: RuleKind::LocalStorageKeys(ss(&["savedIndexes", "ownedIDs"])),
        },
        Rule {
            id: 43,
            kind: RuleKind::GlobalPathExists(ss(&["window", "hack"])),
        },
        Rule {
            id: 44,
            kind: RuleKind::LocalStorageKeys(ss(&[
                "kro_set_hack_esp",
                "kro_set_hack_bhop",
                "kro_set_hack_autoAim",
                "kro_set_hack_aimbot",
                "kro_set_hack_tracers",
                "kro_set_hack_noRecoil",
                "kro_set_hack_chams",
                "kro_set_hack_spinbot",
                "kro_set_hack_crosshair",
            ])),
        },
        Rule {
            id: 45,
            kind: RuleKind::GlobalPathExists(ss(&["window", "utilities"])),
        },
        Rule {
            id: 46,
            kind: RuleKind::LocalStorageKeys(ss(&[
                "kro_utilities_renderESP",
                "kro_utilities_autoAim",
                "kro_utilities_silentAim",
                "kro_utilities_bhop",
                "kro_utilities_chams",
                "kro_utilities_wireframe",
                "kro_utilities_speedHack",
                "kro_utilities_triggerBot",
                "kro_utilities_quickscope",
            ])),
        },
        Rule {
            id: 47,
            kind: RuleKind::GlobalPathExists(ss(&["window", "mdlsettings"])),
        },
        Rule {
            id: 48,
            kind: RuleKind::GlobalPathExists(ss(&["window", "oldShowWindow"])),
        },
        Rule {
            id: 49,
            kind: RuleKind::DomQuerySelector("#krunkbotInfoBox".to_owned()),
        },
        Rule {
            id: 50,
            kind: RuleKind::DomQuerySelector(".cheatTabButton".to_owned()),
        },
        Rule {
            id: 51,
            kind: RuleKind::LocalStorageKeys(ss(&[
                "quirify_session_id",
                "quirify_license_key",
                "quirify_settings",
                "quirify_hotkeys",
            ])),
        },
        Rule {
            id: 52,
            kind: RuleKind::DomQuerySelector("#quirify-notify-wrap".to_owned()),
        },
    ]
}

// ---------------------------------------------------------------------------
// Binary rule-table codec (matches `func 91`, `func 57`, `func 97`, `func 123`)
// ---------------------------------------------------------------------------

fn write_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn write_str(out: &mut Vec<u8>, s: &str) {
    write_u32(out, s.len() as u32);
    out.extend_from_slice(s.as_bytes());
}

fn write_vec_str(out: &mut Vec<u8>, items: &[String]) {
    write_u32(out, items.len() as u32);
    for item in items {
        write_str(out, item);
    }
}

/// Serialize `rules` into the binary format embedded in `kr_ac_bg.wasm` and XOR-obfuscate with
/// `BLOB_XOR_KEY`.
pub fn encode_rules_blob(rules: &[Rule]) -> Vec<u8> {
    let mut raw = Vec::new();
    write_u32(&mut raw, rules.len() as u32);
    for rule in rules {
        write_u32(&mut raw, rule.id);
        match &rule.kind {
            RuleKind::LocalStorageKeys(keys) => {
                write_u32(&mut raw, 0);
                write_vec_str(&mut raw, keys);
            }
            RuleKind::GlobalPathExists(path) => {
                write_u32(&mut raw, 1);
                write_vec_str(&mut raw, path);
            }
            RuleKind::PropertyToStringContains { path, needle } => {
                write_u32(&mut raw, 2);
                write_vec_str(&mut raw, path);
                write_str(&mut raw, needle);
            }
            RuleKind::FunctionSourceContains { path, needle } => {
                write_u32(&mut raw, 3);
                write_vec_str(&mut raw, path);
                write_str(&mut raw, needle);
            }
            RuleKind::DomQuerySelector(sel) => {
                write_u32(&mut raw, 4);
                write_str(&mut raw, sel);
            }
            RuleKind::XPathTextContains(text) => {
                write_u32(&mut raw, 5);
                write_str(&mut raw, text);
            }
        }
    }
    xor_blob(&raw)
}

/// Decode an XOR-obfuscated binary rule blob (`func 91` + `func 98` in `kr_ac_bg.wasm`).
pub fn decode_rules_blob(blob: &[u8]) -> Option<Vec<Rule>> {
    let dec = xor_blob(blob);
    let mut cursor = dec.as_slice();

    fn take_u32(buf: &mut &[u8]) -> Option<u32> {
        if buf.len() < 4 {
            return None;
        }
        let v = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]);
        *buf = &buf[4..];
        Some(v)
    }

    fn take_str(buf: &mut &[u8]) -> Option<String> {
        let len = take_u32(buf)? as usize;
        if buf.len() < len {
            return None;
        }
        let s = std::str::from_utf8(&buf[..len]).ok()?.to_owned();
        *buf = &buf[len..];
        Some(s)
    }

    fn take_vec_str(buf: &mut &[u8]) -> Option<Vec<String>> {
        let count = take_u32(buf)? as usize;
        let mut items = Vec::with_capacity(count);
        for _ in 0..count {
            items.push(take_str(buf)?);
        }
        Some(items)
    }

    let count = take_u32(&mut cursor)? as usize;
    let mut rules = Vec::with_capacity(count);
    for _ in 0..count {
        let id = take_u32(&mut cursor)?;
        let kind_tag = take_u32(&mut cursor)?;
        let kind = match kind_tag {
            0 => RuleKind::LocalStorageKeys(take_vec_str(&mut cursor)?),
            1 => RuleKind::GlobalPathExists(take_vec_str(&mut cursor)?),
            2 => {
                let path = take_vec_str(&mut cursor)?;
                let needle = take_str(&mut cursor)?;
                RuleKind::PropertyToStringContains { path, needle }
            }
            3 => {
                let path = take_vec_str(&mut cursor)?;
                let needle = take_str(&mut cursor)?;
                RuleKind::FunctionSourceContains { path, needle }
            }
            4 => RuleKind::DomQuerySelector(take_str(&mut cursor)?),
            _ => RuleKind::XPathTextContains(take_str(&mut cursor)?),
        };
        rules.push(Rule { id, kind });
    }
    Some(rules)
}

// ---------------------------------------------------------------------------
// Runtime abstraction & rule evaluation
// ---------------------------------------------------------------------------

/// Runtime environment queried by `evaluate_rule` and `DetectorEngine`.
///
/// Implemented by `BrowserRuntime` on `wasm32-unknown-unknown` and by mock/native runtimes in
/// desktop tests.
pub trait DetectorRuntime {
    /// Returns `true` if `window.localStorage.getItem(key)` is non-null/non-undefined.
    fn local_storage_has(&self, key: &str) -> bool;

    /// Returns `true` if `window.<path...>` resolves to a non-null/non-undefined value.
    fn global_path_exists(&self, path: &[String]) -> bool;

    /// Walks `window.<path[0..n-1]>`, reads `path[n-1]`, and returns `val.toString()`.
    fn property_to_string(&self, path: &[String]) -> Option<String>;

    /// Walks `window.<path...>` and returns `Function.prototype.toString.apply(val, [])`.
    fn function_source(&self, path: &[String]) -> Option<String>;

    /// Returns `true` if `document.querySelector(selector)` returns a non-null element.
    fn dom_query_selector(&self, selector: &str) -> bool;

    /// Evaluates an XPath expression (`FIRST_ORDERED_NODE_TYPE`) and returns `true` if
    /// `singleNodeValue` is non-null.
    fn xpath_has_node(&self, xpath_expr: &str) -> bool;

    /// Current Unix timestamp in milliseconds (`Date.now()`).
    fn now_ms(&self) -> u64;

    /// Uniform random float in `[0.0, 1.0)` (`Math.random()`).
    fn random_f64(&mut self) -> f64;
}

/// JSON-escape a string matching `func 40` in `kr_ac_bg.wasm`.
pub fn json_escape_string(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 2);
    out.push('"');
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => {
                use core::fmt::Write as _;
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Build the XPath expression `//text()[contains(.,<quoted>)]` matching `func 30` lines 645..725.
/// Returns `None` if `text` is empty or contains both `'` and `"`.
pub fn build_xpath_text_query(text: &str) -> Option<String> {
    if text.is_empty() {
        return None;
    }
    let quote = if !text.contains('\'') {
        '\''
    } else if !text.contains('"') {
        '"'
    } else {
        return None;
    };
    Some(format!("//text()[contains(.,{quote}{text}{quote})]"))
}

/// Generate a 16-byte (32 lowercase hex char) nonce/IV using `runtime.random_f64()` (`func 62`).
pub fn generate_hex_nonce<R: DetectorRuntime + ?Sized>(runtime: &mut R) -> String {
    use core::fmt::Write as _;
    let mut out = String::with_capacity(32);
    for _ in 0..16 {
        let byte = ((runtime.random_f64() * 256.0) as u32) & 0xff;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// Evaluate a single detector rule against `runtime`.
pub fn evaluate_rule<R: DetectorRuntime + ?Sized>(rule: &Rule, runtime: &R) -> Option<Finding> {
    match &rule.kind {
        RuleKind::LocalStorageKeys(keys) => {
            let mut entries = Vec::new();
            for key in keys {
                if runtime.local_storage_has(key) {
                    entries.push(format!("{}:true", json_escape_string(key)));
                }
            }
            if entries.is_empty() {
                None
            } else {
                Some(Finding {
                    id: rule.id,
                    value_json: format!("{{{}}}", entries.join(",")),
                })
            }
        }
        RuleKind::GlobalPathExists(path) => {
            if runtime.global_path_exists(path) {
                Some(Finding {
                    id: rule.id,
                    value_json: "true".to_owned(),
                })
            } else {
                None
            }
        }
        RuleKind::PropertyToStringContains { path, needle } => {
            if path.is_empty() {
                return None;
            }
            let text = runtime.property_to_string(path)?;
            if text.contains(needle.as_str()) {
                Some(Finding {
                    id: rule.id,
                    value_json: "true".to_owned(),
                })
            } else {
                None
            }
        }
        RuleKind::FunctionSourceContains { path, needle } => {
            let src = runtime.function_source(path)?;
            if src.contains(needle.as_str()) {
                Some(Finding {
                    id: rule.id,
                    value_json: "true".to_owned(),
                })
            } else {
                None
            }
        }
        RuleKind::DomQuerySelector(selector) => {
            if runtime.dom_query_selector(selector) {
                Some(Finding {
                    id: rule.id,
                    value_json: "true".to_owned(),
                })
            } else {
                None
            }
        }
        RuleKind::XPathTextContains(text) => {
            let xpath = build_xpath_text_query(text)?;
            if runtime.xpath_has_node(&xpath) {
                Some(Finding {
                    id: rule.id,
                    value_json: "true".to_owned(),
                })
            } else {
                None
            }
        }
    }
}

/// Format the plaintext JSON report envelope (`{"n":"...","t":...,"d":[...]}`).
pub fn format_report_json(nonce_hex: &str, timestamp_ms: u64, findings: &[Finding]) -> String {
    let mut items = Vec::with_capacity(findings.len());
    for f in findings {
        items.push(format!("{{\"id\":{},\"v\":{}}}", f.id, f.value_json));
    }
    format!(
        "{{\"n\":\"{}\",\"t\":{},\"d\":[{}]}}",
        nonce_hex,
        timestamp_ms,
        items.join(",")
    )
}

/// Outcome of a single `DetectorEngine::step` tick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepOutcome {
    /// Delay in milliseconds until the next `step` invocation.
    pub next_delay_ms: u64,
    /// Optional `(tag, base64_encrypted_report)` emitted when a sweep completes with findings.
    pub emitted: Option<(String, String)>,
}

/// Stateful stepped anti-cheat scanner matching `func 98` + `func 30` in `kr_ac_bg.wasm`.
pub struct DetectorEngine {
    rules: Vec<Rule>,
    index: usize,
    findings: Vec<Finding>,
}

impl DetectorEngine {
    pub fn new(rules: Vec<Rule>) -> Self {
        Self {
            rules,
            index: 0,
            findings: Vec::new(),
        }
    }

    pub fn with_default_rules() -> Self {
        Self::new(default_rules())
    }

    pub fn rules(&self) -> &[Rule] {
        &self.rules
    }

    /// Compute the initial delay before the first rule executes (`20_000..=60_000` ms).
    pub fn initial_delay_ms<R: DetectorRuntime + ?Sized>(runtime: &mut R) -> u64 {
        INITIAL_DELAY_MIN_MS + (runtime.random_f64() * INITIAL_DELAY_SPAN_MS as f64).floor() as u64
    }

    /// Execute one rule or finalize the current sweep if all rules have been evaluated.
    pub fn step<R: DetectorRuntime + ?Sized>(&mut self, runtime: &mut R) -> StepOutcome {
        if self.index < self.rules.len() {
            if let Some(finding) = evaluate_rule(&self.rules[self.index], runtime) {
                self.findings.push(finding);
            }
            self.index += 1;
            let delay =
                STEP_DELAY_MIN_MS + (runtime.random_f64() * STEP_DELAY_SPAN_MS as f64).floor() as u64;
            return StepOutcome {
                next_delay_ms: delay,
                emitted: None,
            };
        }

        // Sweep complete: build & encrypt report if any findings were collected.
        let emitted = if self.findings.is_empty() {
            None
        } else {
            let nonce = generate_hex_nonce(runtime);
            let ts = runtime.now_ms();
            let plaintext = format_report_json(&nonce, ts, &self.findings);
            let iv = generate_hex_nonce(runtime);
            let encrypted = encrypt_report(&plaintext, &iv);
            Some((REPORT_TAG.to_owned(), encrypted))
        };

        self.index = 0;
        self.findings.clear();

        let next_sweep = SWEEP_DELAY_MIN_MS
            + (runtime.random_f64() * SWEEP_DELAY_SPAN_MS as f64).floor() as u64;
        StepOutcome {
            next_delay_ms: next_sweep,
            emitted,
        }
    }

    /// Run an entire sweep synchronously and return the encrypted report if any rule triggered.
    pub fn run_full_sweep<R: DetectorRuntime + ?Sized>(
        &mut self,
        runtime: &mut R,
    ) -> Option<(String, String)> {
        self.index = 0;
        self.findings.clear();
        for _ in 0..self.rules.len() {
            self.step(runtime);
        }
        self.step(runtime).emitted
    }
}

// ---------------------------------------------------------------------------
// wasm32-unknown-unknown browser runtime (1:1 with kr_ac_bg.wasm JS imports)
// ---------------------------------------------------------------------------

#[cfg(target_arch = "wasm32")]
pub mod wasm_runtime {
    use super::*;
    use js_sys::{Array, Date, Function, Math, Reflect};
    use std::cell::RefCell;
    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::{JsCast, JsValue};

    /// Browser runtime backed by `js_sys::global()`, `Reflect::get`, `Function::apply`,
    /// `Date::now`, and `Math::random`.
    pub struct BrowserRuntime;

    fn is_present(val: &JsValue) -> bool {
        !val.is_null() && !val.is_undefined()
    }

    fn get_window() -> Option<JsValue> {
        let g = js_sys::global();
        let win = Reflect::get(&g, &JsValue::from_str("window")).ok()?;
        if is_present(&win) {
            Some(win)
        } else {
            None
        }
    }

    fn walk_path_from_window(path: &[String]) -> Option<JsValue> {
        let mut cur = get_window()?;
        for seg in path {
            cur = Reflect::get(&cur, &JsValue::from_str(seg)).ok()?;
            if !is_present(&cur) {
                return None;
            }
        }
        Some(cur)
    }

    fn call_method(obj: &JsValue, method: &str, args: &Array) -> Option<JsValue> {
        let func_val = Reflect::get(obj, &JsValue::from_str(method)).ok()?;
        let func: Function = func_val.dyn_into().ok()?;
        func.apply(obj, args).ok()
    }

    impl DetectorRuntime for BrowserRuntime {
        fn local_storage_has(&self, key: &str) -> bool {
            let Some(win) = get_window() else {
                return false;
            };
            let Ok(ls) = Reflect::get(&win, &JsValue::from_str("localStorage")) else {
                return false;
            };
            if !is_present(&ls) {
                return false;
            }
            let args = Array::new();
            args.push(&JsValue::from_str(key));
            matches!(call_method(&ls, "getItem", &args), Some(v) if is_present(&v))
        }

        fn global_path_exists(&self, path: &[String]) -> bool {
            walk_path_from_window(path).is_some()
        }

        fn property_to_string(&self, path: &[String]) -> Option<String> {
            if path.is_empty() {
                return None;
            }
            let parent = walk_path_from_window(&path[..path.len() - 1])?;
            let val = Reflect::get(&parent, &JsValue::from_str(&path[path.len() - 1])).ok()?;
            if !is_present(&val) {
                return None;
            }
            let args = Array::new();
            let s = call_method(&val, "toString", &args)?;
            s.as_string()
        }

        fn function_source(&self, path: &[String]) -> Option<String> {
            let target = walk_path_from_window(path)?;
            let g = js_sys::global();
            let func_ctor = Reflect::get(&g, &JsValue::from_str("Function")).ok()?;
            let proto = Reflect::get(&func_ctor, &JsValue::from_str("prototype")).ok()?;
            let to_str_val = Reflect::get(&proto, &JsValue::from_str("toString")).ok()?;
            let to_str_fn: Function = to_str_val.dyn_into().ok()?;
            let empty_args = Array::new();
            let res = to_str_fn.apply(&target, &empty_args).ok()?;
            res.as_string()
        }

        fn dom_query_selector(&self, selector: &str) -> bool {
            let g = js_sys::global();
            let Ok(doc) = Reflect::get(&g, &JsValue::from_str("document")) else {
                return false;
            };
            if !is_present(&doc) {
                return false;
            }
            let args = Array::new();
            args.push(&JsValue::from_str(selector));
            matches!(call_method(&doc, "querySelector", &args), Some(v) if is_present(&v))
        }

        fn xpath_has_node(&self, xpath_expr: &str) -> bool {
            let g = js_sys::global();
            let Ok(doc) = Reflect::get(&g, &JsValue::from_str("document")) else {
                return false;
            };
            if !is_present(&doc) {
                return false;
            }
            let args = Array::new();
            args.push(&JsValue::from_str(xpath_expr));
            args.push(&doc);
            args.push(&JsValue::NULL);
            args.push(&JsValue::from_f64(9.0)); // XPathResult.FIRST_ORDERED_NODE_TYPE
            args.push(&JsValue::NULL);
            let Some(result) = call_method(&doc, "evaluate", &args) else {
                return false;
            };
            if !is_present(&result) {
                return false;
            }
            matches!(
                Reflect::get(&result, &JsValue::from_str("singleNodeValue")),
                Ok(v) if is_present(&v)
            )
        }

        fn now_ms(&self) -> u64 {
            Date::now() as u64
        }

        fn random_f64(&mut self) -> f64 {
            Math::random()
        }
    }

    struct WasmAcState {
        engine: DetectorEngine,
        send: Function,
    }

    thread_local! {
        static AC_STATE: RefCell<Option<WasmAcState>> = const { RefCell::new(None) };
    }

    fn schedule_timeout(delay_ms: f64, cb: Closure<dyn FnMut()>) {
        let g = js_sys::global();
        if let Ok(st_val) = Reflect::get(&g, &JsValue::from_str("setTimeout")) {
            if let Ok(st_fn) = st_val.dyn_into::<Function>() {
                let _ = st_fn.call2(
                    &JsValue::UNDEFINED,
                    cb.as_ref().unchecked_ref(),
                    &JsValue::from_f64(delay_ms),
                );
            }
        }
        cb.forget();
    }

    fn tick() {
        let outcome = AC_STATE.with(|cell| {
            let mut guard = cell.borrow_mut();
            let state = guard.as_mut()?;
            let mut rt = BrowserRuntime;
            let out = state.engine.step(&mut rt);
            if let Some((tag, payload)) = &out.emitted {
                let _ = state.send.call2(
                    &JsValue::UNDEFINED,
                    &JsValue::from_str(tag),
                    &JsValue::from_str(payload),
                );
            }
            Some(out)
        });

        if let Some(out) = outcome {
            let cb = Closure::once(tick);
            schedule_timeout(out.next_delay_ms as f64, cb);
        }
    }

    /// Start the stepped browser detector loop (`start(send)` export in `kr_ac_bg.wasm`).
    pub fn start_browser_detectors(send: Function) {
        let already_running = AC_STATE.with(|cell| cell.borrow().is_some());
        if already_running {
            return;
        }
        let mut rt = BrowserRuntime;
        let initial_delay = DetectorEngine::initial_delay_ms(&mut rt);
        AC_STATE.with(|cell| {
            *cell.borrow_mut() = Some(WasmAcState {
                engine: DetectorEngine::with_default_rules(),
                send,
            });
        });
        let cb = Closure::once(tick);
        schedule_timeout(initial_delay as f64, cb);
    }
}
