//! Thin zero-overhead JS bridge for `wasm32-unknown-unknown`.
//!
//! Exports `window.__krRustHooks` so `~/src/sketch` (and other client mods) can
//! bind directly to the Rust engine's lifecycle, input, render, overlay, network,
//! settings, and chams taps without regex-patching an 8.6 MB JavaScript bundle.

use crate::chams::{parse_hex_rgba, ChamsConfig, ChamsMode};
use crate::hooks::with_global_registry;
use js_sys::{Array, Function, Object, Reflect};
use std::cell::RefCell;
use std::collections::HashMap;
use wasm_bindgen::prelude::*;

pub const BRIDGE_VERSION: &str = "kr-patch/0.1.0";

struct JsBridgeState {
    next_handle: u32,
    listeners: HashMap<String, Vec<(u32, Function)>>,
    captures: HashMap<String, JsValue>,
    capture_waiters: HashMap<String, Vec<Function>>,
}

impl JsBridgeState {
    fn new() -> Self {
        Self {
            next_handle: 1,
            listeners: HashMap::new(),
            captures: HashMap::new(),
            capture_waiters: HashMap::new(),
        }
    }

    fn register(&mut self, event: &str, callback: Function) -> u32 {
        let id = self.next_handle;
        self.next_handle = self.next_handle.wrapping_add(1).max(1);
        self.listeners
            .entry(event.to_owned())
            .or_default()
            .push((id, callback));
        id
    }

    fn unregister(&mut self, event: &str, handle: u32) -> bool {
        if let Some(list) = self.listeners.get_mut(event) {
            let before = list.len();
            list.retain(|(id, _)| *id != handle);
            return list.len() != before;
        }
        false
    }

    fn capture(&mut self, slot: &str, arg: JsValue) -> JsValue {
        if arg.is_function() {
            let cb = Function::from(arg);
            if let Some(existing) = self.captures.get(slot).cloned() {
                let _ = cb.call1(&JsValue::NULL, &existing);
                return existing;
            }
            self.capture_waiters
                .entry(slot.to_owned())
                .or_default()
                .push(cb);
            return JsValue::UNDEFINED;
        }

        if !arg.is_undefined() && !arg.is_null() {
            self.captures.insert(slot.to_owned(), arg.clone());
            if let Some(waiters) = self.capture_waiters.remove(slot) {
                for cb in waiters {
                    let _ = cb.call1(&JsValue::NULL, &arg);
                }
            }
            return arg;
        }

        self.captures
            .get(slot)
            .cloned()
            .unwrap_or(JsValue::UNDEFINED)
    }

    fn emit(&self, event: &str, payload: &JsValue) -> JsValue {
        let Some(list) = self.listeners.get(event) else {
            return JsValue::UNDEFINED;
        };
        let mut last = JsValue::UNDEFINED;
        for (_, cb) in list {
            if let Ok(res) = cb.call1(&JsValue::NULL, payload) {
                last = res;
            }
        }
        last
    }
}

thread_local! {
    static JS_BRIDGE: RefCell<JsBridgeState> = RefCell::new(JsBridgeState::new());
}

/// Emit an event from Rust into all JS listeners registered on `window.__krRustHooks`.
pub fn emit_js_hook(event: &str, payload: &JsValue) -> JsValue {
    JS_BRIDGE.with(|state| state.borrow().emit(event, payload))
}

/// Publish a captured runtime object (e.g. `"io"`, `"game"`, `"render"`, `"overlay"`,
/// `"settings"`, `"config"`) from the Rust/WASM host into `window.__krRustHooks`.
pub fn publish_capture(slot: &str, value: JsValue) -> JsValue {
    JS_BRIDGE.with(|state| state.borrow_mut().capture(slot, value))
}

fn read_bool(obj: &JsValue, key: &str, fallback: bool) -> bool {
    Reflect::get(obj, &JsValue::from_str(key))
        .ok()
        .and_then(|v| v.as_bool())
        .unwrap_or(fallback)
}

fn read_f32(obj: &JsValue, key: &str, fallback: f32) -> f32 {
    Reflect::get(obj, &JsValue::from_str(key))
        .ok()
        .and_then(|v| v.as_f64())
        .map(|v| v as f32)
        .unwrap_or(fallback)
}

fn read_rgba(obj: &JsValue, array_key: &str, hex_key: &str, fallback: [f32; 4]) -> [f32; 4] {
    if let Ok(val) = Reflect::get(obj, &JsValue::from_str(array_key)) {
        if Array::is_array(&val) {
            let arr = Array::from(&val);
            if arr.length() >= 3 {
                let r = arr.get(0).as_f64().unwrap_or(fallback[0] as f64) as f32;
                let g = arr.get(1).as_f64().unwrap_or(fallback[1] as f64) as f32;
                let b = arr.get(2).as_f64().unwrap_or(fallback[2] as f64) as f32;
                let a = if arr.length() >= 4 {
                    arr.get(3).as_f64().unwrap_or(fallback[3] as f64) as f32
                } else {
                    fallback[3]
                };
                return [r, g, b, a];
            }
        }
    }
    if let Ok(val) = Reflect::get(obj, &JsValue::from_str(hex_key)) {
        if let Some(hex) = val.as_string() {
            if let Some(parsed) = parse_hex_rgba(&hex, fallback[3]) {
                return parsed;
            }
        }
    }
    fallback
}

fn apply_js_chams_config(input: &JsValue) -> ChamsConfig {
    with_global_registry(|reg| {
        let mut cfg = reg.chams_config();
        if input.is_object() && !input.is_null() {
            cfg.enabled = read_bool(input, "enabled", cfg.enabled);
            cfg.wallhack_depth_override =
                read_bool(input, "wallhackDepthOverride", cfg.wallhack_depth_override);
            cfg.wireframe = read_bool(input, "wireframe", cfg.wireframe);
            if let Ok(mode_val) = Reflect::get(input, &JsValue::from_str("mode")) {
                if let Some(mode_str) = mode_val.as_string() {
                    if let Some(mode) = ChamsMode::parse_str(&mode_str) {
                        cfg.mode = mode;
                    }
                }
            }
            cfg.enemy_color_rgba =
                read_rgba(input, "enemyColorRgba", "enemyColor", cfg.enemy_color_rgba);
            cfg.team_color_rgba =
                read_rgba(input, "teamColorRgba", "teamColor", cfg.team_color_rgba);
            cfg.visible_color_rgba = read_rgba(
                input,
                "visibleColorRgba",
                "visibleColor",
                cfg.visible_color_rgba,
            );
            cfg.hidden_color_rgba =
                read_rgba(input, "hiddenColorRgba", "hiddenColor", cfg.hidden_color_rgba);
            cfg.opacity = read_f32(input, "opacity", cfg.opacity).clamp(0.0, 1.0);
            cfg.wall_darkness = read_f32(input, "wallDarkness", cfg.wall_darkness).clamp(0.0, 1.0);
            cfg.rainbow_enemy = read_bool(input, "rainbowEnemy", cfg.rainbow_enemy);
            cfg.rainbow_friendly = read_bool(input, "rainbowFriendly", cfg.rainbow_friendly);
            cfg.rainbow_speed = read_f32(input, "rainbowSpeed", cfg.rainbow_speed);
            reg.set_chams_config(cfg);
        }
        cfg
    })
}

fn chams_config_to_js(cfg: ChamsConfig) -> JsValue {
    let obj = Object::new();
    let _ = Reflect::set(&obj, &"enabled".into(), &JsValue::from_bool(cfg.enabled));
    let _ = Reflect::set(
        &obj,
        &"wallhackDepthOverride".into(),
        &JsValue::from_bool(cfg.wallhack_depth_override),
    );
    let _ = Reflect::set(&obj, &"wireframe".into(), &JsValue::from_bool(cfg.wireframe));
    let _ = Reflect::set(&obj, &"mode".into(), &JsValue::from_str(cfg.mode.as_str()));
    let _ = Reflect::set(&obj, &"enemyColorRgba".into(), &rgba_to_js(cfg.enemy_color_rgba));
    let _ = Reflect::set(&obj, &"teamColorRgba".into(), &rgba_to_js(cfg.team_color_rgba));
    let _ = Reflect::set(
        &obj,
        &"visibleColorRgba".into(),
        &rgba_to_js(cfg.visible_color_rgba),
    );
    let _ = Reflect::set(
        &obj,
        &"hiddenColorRgba".into(),
        &rgba_to_js(cfg.hidden_color_rgba),
    );
    let _ = Reflect::set(&obj, &"opacity".into(), &JsValue::from_f64(cfg.opacity as f64));
    let _ = Reflect::set(
        &obj,
        &"wallDarkness".into(),
        &JsValue::from_f64(cfg.wall_darkness as f64),
    );
    let _ = Reflect::set(
        &obj,
        &"rainbowEnemy".into(),
        &JsValue::from_bool(cfg.rainbow_enemy),
    );
    let _ = Reflect::set(
        &obj,
        &"rainbowFriendly".into(),
        &JsValue::from_bool(cfg.rainbow_friendly),
    );
    let _ = Reflect::set(
        &obj,
        &"rainbowSpeed".into(),
        &JsValue::from_f64(cfg.rainbow_speed as f64),
    );
    obj.into()
}

fn rgba_to_js(rgba: [f32; 4]) -> JsValue {
    let arr = Array::new_with_length(4);
    arr.set(0, JsValue::from_f64(rgba[0] as f64));
    arr.set(1, JsValue::from_f64(rgba[1] as f64));
    arr.set(2, JsValue::from_f64(rgba[2] as f64));
    arr.set(3, JsValue::from_f64(rgba[3] as f64));
    arr.into()
}

fn make_capture_fn(slot: &'static str) -> Closure<dyn FnMut(JsValue) -> JsValue> {
    Closure::wrap(Box::new(move |arg: JsValue| -> JsValue {
        publish_capture(slot, arg)
    }))
}

/// Install `window.__krRustHooks` on the global JS object and return it.
#[wasm_bindgen(js_name = "installKrRustHooks")]
pub fn install_wasm_bridge() -> Result<JsValue, JsValue> {
    let global = js_sys::global();
    if let Ok(existing) = Reflect::get(&global, &"__krRustHooks".into()) {
        if existing.is_object() && !existing.is_null() {
            return Ok(existing);
        }
    }

    let api = Object::new();
    Reflect::set(&api, &"version".into(), &JsValue::from_str(BRIDGE_VERSION))?;

    let register_cb = Closure::wrap(Box::new(|event: String, cb: Function| -> u32 {
        JS_BRIDGE.with(|state| state.borrow_mut().register(&event, cb))
    }) as Box<dyn FnMut(String, Function) -> u32>);
    Reflect::set(&api, &"register".into(), register_cb.as_ref())?;
    register_cb.forget();

    let unregister_cb = Closure::wrap(Box::new(|event: String, handle: u32| -> bool {
        JS_BRIDGE.with(|state| state.borrow_mut().unregister(&event, handle))
    }) as Box<dyn FnMut(String, u32) -> bool>);
    Reflect::set(&api, &"unregister".into(), unregister_cb.as_ref())?;
    unregister_cb.forget();

    let emit_cb = Closure::wrap(Box::new(|event: String, payload: JsValue| -> JsValue {
        emit_js_hook(&event, &payload)
    }) as Box<dyn FnMut(String, JsValue) -> JsValue>);
    Reflect::set(&api, &"emit".into(), emit_cb.as_ref())?;
    emit_cb.forget();

    let set_chams_cb = Closure::wrap(Box::new(|cfg: JsValue| -> JsValue {
        let updated = apply_js_chams_config(&cfg);
        chams_config_to_js(updated)
    }) as Box<dyn FnMut(JsValue) -> JsValue>);
    Reflect::set(&api, &"setChams".into(), set_chams_cb.as_ref())?;
    set_chams_cb.forget();

    let get_chams_cb = Closure::wrap(Box::new(|| -> JsValue {
        let cfg = with_global_registry(|reg| reg.chams_config());
        chams_config_to_js(cfg)
    }) as Box<dyn FnMut() -> JsValue>);
    Reflect::set(&api, &"getChams".into(), get_chams_cb.as_ref())?;
    get_chams_cb.forget();

    let apply_chams_cb = Closure::wrap(Box::new(
        |is_enemy: bool, is_visible: bool, is_local: bool, time_sec: f32| -> JsValue {
            let st = with_global_registry(|reg| {
                reg.apply_chams(is_enemy, is_visible, is_local, time_sec)
            });
            let out = Object::new();
            let _ = Reflect::set(&out, &"active".into(), &JsValue::from_bool(st.is_active()));
            let _ = Reflect::set(
                &out,
                &"depthTest".into(),
                &JsValue::from_bool(st.depth_test != 0),
            );
            let _ = Reflect::set(
                &out,
                &"depthWrite".into(),
                &JsValue::from_bool(st.depth_write != 0),
            );
            let _ = Reflect::set(
                &out,
                &"wireframe".into(),
                &JsValue::from_bool(st.wireframe != 0),
            );
            let _ = Reflect::set(
                &out,
                &"emissiveGlow".into(),
                &JsValue::from_bool(st.emissive_glow != 0),
            );
            let _ = Reflect::set(
                &out,
                &"doubleSided".into(),
                &JsValue::from_bool(st.double_sided != 0),
            );
            let _ = Reflect::set(
                &out,
                &"stencilRef".into(),
                &JsValue::from_f64(st.stencil_ref as f64),
            );
            let _ = Reflect::set(&out, &"colorRgba".into(), &rgba_to_js(st.color_rgba));
            let _ = Reflect::set(&out, &"opacity".into(), &JsValue::from_f64(st.opacity as f64));
            out.into()
        },
    ) as Box<dyn FnMut(bool, bool, bool, f32) -> JsValue>);
    Reflect::set(&api, &"applyPlayerChams".into(), apply_chams_cb.as_ref())?;
    apply_chams_cb.forget();

    for (js_name, slot) in [
        ("captureIo", "io"),
        ("captureGame", "game"),
        ("captureRender", "render"),
        ("captureOverlay", "overlay"),
        ("captureSettings", "settings"),
        ("captureConfig", "config"),
    ] {
        let cb = make_capture_fn(slot);
        Reflect::set(&api, &JsValue::from_str(js_name), cb.as_ref())?;
        cb.forget();
    }

    let get_captured_cb = Closure::wrap(Box::new(|slot: String| -> JsValue {
        JS_BRIDGE.with(|state| {
            state
                .borrow()
                .captures
                .get(&slot)
                .cloned()
                .unwrap_or(JsValue::UNDEFINED)
        })
    }) as Box<dyn FnMut(String) -> JsValue>);
    Reflect::set(&api, &"getCaptured".into(), get_captured_cb.as_ref())?;
    get_captured_cb.forget();

    Reflect::set(&global, &"__krRustHooks".into(), &api)?;
    Ok(api.into())
}
