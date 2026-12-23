// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-script/src/lib.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

pub mod check;
pub mod delivery;
pub mod ks;
pub mod luau_vm;

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=wasm-export | confidence=exact | wasm_index=28239 | export="krs_acos" | symbol=kr_script::krs_acos
// detail: krs_* C-ABI math export (KrunkScript runtime in kr-script)
pub extern "C" fn krs_acos(a0: f64) -> f64 {
    a0.acos()
}

// evidence=wasm-export | confidence=exact | wasm_index=28240 | export="krs_asin" | symbol=kr_script::krs_asin
// detail: krs_* C-ABI math export (KrunkScript runtime in kr-script)
pub extern "C" fn krs_asin(a0: f64) -> f64 {
    a0.asin()
}

// evidence=wasm-export | confidence=exact | wasm_index=24802 | export="krs_atan" | symbol=kr_script::krs_atan
// detail: krs_* C-ABI math export (KrunkScript runtime in kr-script)
pub extern "C" fn krs_atan(a0: f64) -> f64 {
    a0.atan()
}

// evidence=wasm-export | confidence=exact | wasm_index=28241 | export="krs_atan2" | symbol=kr_script::krs_atan2
// detail: krs_* C-ABI math export (KrunkScript runtime in kr-script)
pub extern "C" fn krs_atan2(a0: f64, a1: f64) -> f64 {
    a0.atan2(a1)
}

// evidence=wasm-export | confidence=exact | wasm_index=28242 | export="krs_cos" | symbol=kr_script::krs_cos
// detail: krs_* C-ABI math export (KrunkScript runtime in kr-script)
pub extern "C" fn krs_cos(a0: f64) -> f64 {
    a0.cos()
}

// evidence=wasm-export | confidence=exact | wasm_index=28243 | export="krs_cosh" | symbol=kr_script::krs_cosh
// detail: krs_* C-ABI math export (KrunkScript runtime in kr-script)
pub extern "C" fn krs_cosh(a0: f64) -> f64 {
    a0.cosh()
}

// evidence=wasm-export | confidence=exact | wasm_index=24803 | export="krs_exp" | symbol=kr_script::krs_exp
// detail: krs_* C-ABI math export (KrunkScript runtime in kr-script)
pub extern "C" fn krs_exp(a0: f64) -> f64 {
    a0.exp()
}

// evidence=wasm-export | confidence=exact | wasm_index=24804 | export="krs_log" | symbol=kr_script::krs_log
// detail: krs_* C-ABI math export (KrunkScript runtime in kr-script)
pub extern "C" fn krs_log(a0: f64) -> f64 {
    a0.ln()
}

// evidence=wasm-export | confidence=exact | wasm_index=28244 | export="krs_log10" | symbol=kr_script::krs_log10
// detail: krs_* C-ABI math export (KrunkScript runtime in kr-script)
pub extern "C" fn krs_log10(a0: f64) -> f64 {
    a0.log10()
}

// evidence=wasm-export | confidence=exact | wasm_index=28245 | export="krs_log2" | symbol=kr_script::krs_log2
// detail: krs_* C-ABI math export (KrunkScript runtime in kr-script)
pub extern "C" fn krs_log2(a0: f64) -> f64 {
    a0.log2()
}

// evidence=wasm-export | confidence=exact | wasm_index=6916 | export="krs_pow" | symbol=kr_script::krs_pow
// detail: krs_* C-ABI math export (KrunkScript runtime in kr-script)
pub extern "C" fn krs_pow(a0: f64, a1: f64) -> f64 {
    a0.powf(a1)
}

// evidence=wasm-export | confidence=exact | wasm_index=28246 | export="krs_sin" | symbol=kr_script::krs_sin
// detail: krs_* C-ABI math export (KrunkScript runtime in kr-script)
pub extern "C" fn krs_sin(a0: f64) -> f64 {
    a0.sin()
}

// evidence=wasm-export | confidence=exact | wasm_index=28247 | export="krs_sinh" | symbol=kr_script::krs_sinh
// detail: krs_* C-ABI math export (KrunkScript runtime in kr-script)
pub extern "C" fn krs_sinh(a0: f64) -> f64 {
    a0.sinh()
}

// evidence=wasm-export | confidence=exact | wasm_index=28248 | export="krs_tan" | symbol=kr_script::krs_tan
// detail: krs_* C-ABI math export (KrunkScript runtime in kr-script)
pub extern "C" fn krs_tan(a0: f64) -> f64 {
    a0.tan()
}

// evidence=wasm-export | confidence=exact | wasm_index=28249 | export="krs_tanh" | symbol=kr_script::krs_tanh
// detail: krs_* C-ABI math export (KrunkScript runtime in kr-script)
pub extern "C" fn krs_tanh(a0: f64) -> f64 {
    a0.tanh()
}
