//! `kr-ac`: Cross-platform anti-cheat engine reconstructed 1:1 from shipped
//! `kr_ac_bg-1fc1502df31a.wasm`, `anticheat-a909c9a68542.js`, and desktop binaries.

pub mod crypto;
pub mod detectors;
pub mod platform;
pub mod protocol;

pub use detectors::{
    default_rules, evaluate_rule, format_report_json, DetectorEngine, DetectorRuntime, Finding,
    Rule, RuleKind, StepOutcome, REPORT_TAG,
};
pub use platform::{is_debugger_present, run_platform_checks, PlatformCheckReport, PlatformFinding};
pub use protocol::{
    cheat_check, decrypt_payload, decrypt_payload_json, derive_key, encrypt_payload,
    encrypt_payload_json, handle_cheat_check, hash_results, hash_results_json, CheatCheckResponse,
    ProtocolError, AC_SECRET,
};

/// WASM entry point matching `export function start(send)` in `kr_ac-1fc1502df31a.js` /
/// `kr_ac_bg-1fc1502df31a.wasm`.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn start(send: js_sys::Function) {
    detectors::wasm_runtime::start_browser_detectors(send);
}

/// Native desktop entry point: runs platform integrity checks and, if any findings exist,
/// emits an encrypted HMAC-SHA384 report via `send("_r", base64_payload)`.
#[cfg(not(target_arch = "wasm32"))]
pub fn start<F>(mut send: F) -> PlatformCheckReport
where
    F: FnMut(&str, &str),
{
    let report = platform::run_platform_checks();
    if !report.findings.is_empty() {
        let now_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        let findings: Vec<Finding> = report
            .findings
            .iter()
            .map(|f| Finding {
                id: f.id,
                value_json: serde_json::json!({ "code": f.code, "detail": f.detail }).to_string(),
            })
            .collect();
        let nonce = format!("{now_ms:032x}");
        let plaintext = detectors::format_report_json(&nonce, now_ms, &findings);
        let iv = format!("{:032x}", now_ms.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let encrypted = crypto::encrypt_report(&plaintext, &iv);
        send(REPORT_TAG, &encrypted);
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashMap, HashSet};

    // -----------------------------------------------------------------------
    // 1. KRUNK3R_AC protocol parity tests (verified against anticheat-a909c9a68542.js)
    // -----------------------------------------------------------------------

    #[test]
    fn node_parity_vectors_match_anticheat_js_byte_for_byte() {
        // Vectors generated directly by running shipped anticheat-a909c9a68542.js in Node.js.
        let vectors: &[(&str, &str, [u8; 16], &str, &str)] = &[
            (
                "abc123",
                r#"{"r":true}"#,
                [42, 49, 56, 130, 125, 5, 57, 68, 42, 123, 131, 108, 64, 57, 54, 17],
                "URNKoEdxSzFPBg==",
                "89ab30d6",
            ),
            (
                "ch_001",
                r#"{"r":null,"e":{"_eval":"err"}}"#,
                [40, 59, 12, 129, 127, 7, 55, 62, 38, 124, 133, 110, 66, 51, 34, 18],
                "Uxl+o0VpQlJKUKcLYAlZMC0aQl9EVUG0JQZVqPDy",
                "b65a237c",
            ),
            (
                "test-challenge-42",
                "[1,2,3]",
                [63, 56, 40, 61, 106, 85, 64, 69, 53, 56, 56, 71, 62, 56, 116, 22],
                "ZAkED0ZmHQ==",
                "ca1ccddc",
            ),
            (
                "KRUNK3R_AC_SELF_TEST",
                r#"{"nested":{"ok":true,"count":42},"msg":"hello world!"}"#,
                [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 30, 12, 28, 15, 27, 123],
                "eyNsZndxY2MqM2Uuc2Q5QWJZUU84N3V4bXduOSYpAF0cAUL8TR0CHEBMRkdDDVlAQl0iFWZK",
                "d03dc2e4",
            ),
        ];

        for &(id, json, expected_key16, expected_enc, expected_hash) in vectors {
            assert_eq!(derive_key(id, 16), expected_key16, "derive_key mismatch for {id}");
            assert_eq!(
                encrypt_payload_json(json, id),
                expected_enc,
                "encrypt_payload_json mismatch for {id}"
            );
            assert_eq!(
                decrypt_payload_json(expected_enc, id).unwrap(),
                json,
                "decrypt_payload_json mismatch for {id}"
            );
            assert_eq!(
                hash_results_json(json, id),
                expected_hash,
                "hash_results_json mismatch for {id}"
            );
        }

        // End-to-end cheatCheck("live-ch-7", encryptPayload("21 * 2", "live-ch-7"))
        let tuple = cheat_check("live-ch-7", "BQ4UDkB1cls=", |v| {
            assert_eq!(v, "21 * 2");
            Ok(serde_json::json!(42))
        })
        .unwrap();
        assert_eq!(tuple, ["live-ch-7", "Ew4=", "b34c8188"]);
    }

    #[test]
    fn derive_key_matches_js_reference() {
        let key = derive_key("abc123", 12);
        // Verified via node running anticheat-a909c9a68542.js:
        // e=0: ('a'^'K')+0 = (97^75)+0 = 42
        // e=1: ('b'^'R')+1 = (98^82)+1 = 49
        // e=2: ('c'^'U')+2 = (99^85)+2 = 56
        // e=3: ('1'^'N')+3 = (49^78)+3 = 130
        assert_eq!(key[0], 42);
        assert_eq!(key[1], 49);
        assert_eq!(key[2], 56);
        assert_eq!(key[3], 130);
        assert_eq!(key.len(), 12);
    }

    #[test]
    fn hash_results_matches_js_f64_fnv1a() {
        assert_eq!(hash_results_json(r#"{"r":true}"#, "abc123"), "89ab30d6");
        assert_eq!(
            hash_results_json(r#"{"r":null,"e":{"_eval":"err"}}"#, "ch_001"),
            "b65a237c"
        );
        assert_eq!(hash_results_json("[1,2,3]", "test-challenge-42"), "ca1ccddc");
        assert_eq!(hash_results_json("{}", ""), "5265b4ff");
    }

    #[test]
    fn encrypt_decrypt_roundtrip_and_cheat_check() {
        let id = "chal-9942";
        let challenge_payload = serde_json::json!("1+1");
        let enc = encrypt_payload(&challenge_payload, id).unwrap();
        let dec: serde_json::Value = decrypt_payload(&enc, id).unwrap();
        assert_eq!(dec, challenge_payload);

        let resp = handle_cheat_check(id, &enc, |v| {
            assert_eq!(v, "1+1");
            Ok(serde_json::json!({"r": 2}))
        })
        .unwrap();
        assert_eq!(resp.challenge_id, id);
        let dec_res: serde_json::Value = decrypt_payload(&resp.encrypted_result, id).unwrap();
        assert_eq!(dec_res, serde_json::json!({"r": 2}));
        assert_eq!(resp.hash, hash_results_json(r#"{"r":2}"#, id));
    }

    #[test]
    fn cheat_check_eval_error_format() {
        let id = "chal-err";
        let enc = encrypt_payload(&"bad()", id).unwrap();
        let tuple = cheat_check(id, &enc, |_| Err("boom".to_owned())).unwrap();
        assert_eq!(tuple[0], id);
        let dec: serde_json::Value = decrypt_payload(&tuple[1], id).unwrap();
        assert_eq!(dec, serde_json::json!({"r": null, "e": {"_eval": "boom"}}));
        assert_eq!(tuple[2], hash_results(&dec, id).unwrap());
    }

    // -----------------------------------------------------------------------
    // 2. SHA-384 / HMAC-SHA384 & report encryption tests
    // -----------------------------------------------------------------------

    #[test]
    fn sha384_fips_known_vector() {
        // FIPS 180-4 SHA-384("abc")
        let digest = crypto::sha384(b"abc");
        let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(
            hex,
            "cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7"
        );
    }

    #[test]
    fn report_encrypt_decrypt_roundtrip_and_tamper_rejection() {
        let plaintext = r#"{"n":"00112233445566778899aabbccddeeff","t":1700000000000,"d":[{"id":31,"v":true}]}"#;
        let iv = "ffeeddccbbaa99887766554433221100";
        let b64 = crypto::encrypt_report(plaintext, iv);
        let dec = crypto::decrypt_report(&b64).expect("valid MAC must decrypt");
        assert_eq!(dec, plaintext);

        // Flip a byte in the Base64-decoded frame and confirm MAC verification rejects it.
        use base64::Engine as _;
        let mut raw = base64::engine::general_purpose::STANDARD.decode(&b64).unwrap();
        raw[40] ^= 0x01;
        let tampered = base64::engine::general_purpose::STANDARD.encode(&raw);
        assert!(crypto::decrypt_report(&tampered).is_none());
    }

    // -----------------------------------------------------------------------
    // 3. Detector rule table codec & all 6 rule kinds
    // -----------------------------------------------------------------------

    struct MockRuntime {
        local_storage: HashSet<String>,
        globals: HashSet<Vec<String>>,
        prop_strings: HashMap<Vec<String>, String>,
        fn_sources: HashMap<Vec<String>, String>,
        selectors: HashSet<String>,
        xpaths: HashSet<String>,
        now: u64,
        rng_state: u64,
    }

    impl MockRuntime {
        fn new() -> Self {
            Self {
                local_storage: HashSet::new(),
                globals: HashSet::new(),
                prop_strings: HashMap::new(),
                fn_sources: HashMap::new(),
                selectors: HashSet::new(),
                xpaths: HashSet::new(),
                now: 1_735_000_000_000,
                rng_state: 0x1234_5678_9abc_def0,
            }
        }
    }

    impl DetectorRuntime for MockRuntime {
        fn local_storage_has(&self, key: &str) -> bool {
            self.local_storage.contains(key)
        }
        fn global_path_exists(&self, path: &[String]) -> bool {
            self.globals.contains(path)
        }
        fn property_to_string(&self, path: &[String]) -> Option<String> {
            self.prop_strings.get(path).cloned()
        }
        fn function_source(&self, path: &[String]) -> Option<String> {
            self.fn_sources.get(path).cloned()
        }
        fn dom_query_selector(&self, selector: &str) -> bool {
            self.selectors.contains(selector)
        }
        fn xpath_has_node(&self, xpath_expr: &str) -> bool {
            self.xpaths.contains(xpath_expr)
        }
        fn now_ms(&self) -> u64 {
            self.now
        }
        fn random_f64(&mut self) -> f64 {
            // Simple deterministic LCG in [0, 1)
            self.rng_state = self
                .rng_state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((self.rng_state >> 11) as f64) / ((1u64 << 53) as f64)
        }
    }

    #[test]
    fn default_rules_count_and_binary_blob_roundtrip() {
        let rules = default_rules();
        assert_eq!(rules.len(), 25);
        assert_eq!(rules.first().unwrap().id, 28);
        assert_eq!(rules.last().unwrap().id, 52);

        let blob = detectors::encode_rules_blob(&rules);
        // Exact 1676-byte SHA-384 parity with embedded blob at 0x100dc2..0x10144e in kr_ac_bg.wasm!
        assert_eq!(blob.len(), 1676);
        let blob_sha384: String = crypto::sha384(&blob)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(
            blob_sha384,
            "6b67400714d9f4401352fddfd96c4c95f20a26e3664b27ca5640131265044b67d07ff451866db86958ac01321db3c197"
        );

        let decoded = detectors::decode_rules_blob(&blob).unwrap();
        assert_eq!(decoded, rules);
    }

    #[test]
    fn all_six_rule_kinds_evaluate_correctly() {
        let mut rt = MockRuntime::new();
        rt.local_storage.insert("ksconfig".to_owned());
        rt.local_storage.insert("{\"exports\":[\"playerConfig\"]}".to_owned());
        rt.globals.insert(vec!["window".to_owned(), "hack".to_owned()]);
        rt.prop_strings.insert(
            vec!["window".to_owned(), "customObj".to_owned()],
            "aimbot_v3_enabled".to_owned(),
        );
        rt.fn_sources.insert(
            vec!["window".to_owned(), "requestAnimationFrame".to_owned()],
            "function() { return hacked(); }".to_owned(),
        );
        rt.selectors.insert("#krunkbotInfoBox".to_owned());
        rt.xpaths
            .insert("//text()[contains(.,'OVERHAX KRUNKER PLUS')]".to_owned());

        // Kind 0: localStorage with plain key and JSON-escaped quotes
        let f32 = evaluate_rule(&default_rules()[4], &rt).unwrap();
        assert_eq!(f32.id, 32);
        assert_eq!(f32.value_json, r#"{"ksconfig":true}"#);

        let f37 = evaluate_rule(&default_rules()[9], &rt).unwrap();
        assert_eq!(f37.id, 37);
        assert_eq!(f37.value_json, r#"{"{\"exports\":[\"playerConfig\"]}":true}"#);

        // Kind 1: GlobalPathExists
        let f43 = evaluate_rule(&default_rules()[15], &rt).unwrap();
        assert_eq!(f43.id, 43);
        assert_eq!(f43.value_json, "true");

        // Kind 2: PropertyToStringContains
        let r_prop = Rule {
            id: 90,
            kind: RuleKind::PropertyToStringContains {
                path: vec!["window".to_owned(), "customObj".to_owned()],
                needle: "aimbot".to_owned(),
            },
        };
        assert_eq!(evaluate_rule(&r_prop, &rt).unwrap().value_json, "true");

        // Kind 3: FunctionSourceContains
        let r_fn = Rule {
            id: 91,
            kind: RuleKind::FunctionSourceContains {
                path: vec!["window".to_owned(), "requestAnimationFrame".to_owned()],
                needle: "hacked".to_owned(),
            },
        };
        assert_eq!(evaluate_rule(&r_fn, &rt).unwrap().value_json, "true");

        // Kind 4: DomQuerySelector
        let f49 = evaluate_rule(&default_rules()[21], &rt).unwrap();
        assert_eq!(f49.id, 49);
        assert_eq!(f49.value_json, "true");

        // Kind 5: XPathTextContains
        let f39 = evaluate_rule(&default_rules()[11], &rt).unwrap();
        assert_eq!(f39.id, 39);
        assert_eq!(f39.value_json, "true");
    }

    #[test]
    fn detector_engine_full_sweep_emits_valid_encrypted_report() {
        let mut rt = MockRuntime::new();
        rt.globals
            .insert(vec!["window".to_owned(), "kontraceptiv".to_owned()]);
        rt.selectors.insert(".cheatTabButton".to_owned());

        let mut engine = DetectorEngine::with_default_rules();
        let initial = DetectorEngine::initial_delay_ms(&mut rt);
        assert!((20_000..=60_000).contains(&initial));

        let (tag, b64) = engine.run_full_sweep(&mut rt).expect("findings must emit");
        assert_eq!(tag, "_r");

        let decrypted = crypto::decrypt_report(&b64).expect("report MAC must verify");
        let parsed: serde_json::Value = serde_json::from_str(&decrypted).unwrap();
        assert_eq!(parsed["t"], rt.now);
        assert_eq!(parsed["n"].as_str().unwrap().len(), 32);
        let d = parsed["d"].as_array().unwrap();
        assert_eq!(d.len(), 2);
        assert_eq!(d[0], serde_json::json!({"id": 31, "v": true}));
        assert_eq!(d[1], serde_json::json!({"id": 50, "v": true}));
    }

    #[test]
    fn detector_engine_clean_sweep_emits_nothing() {
        let mut rt = MockRuntime::new();
        let mut engine = DetectorEngine::with_default_rules();
        assert!(engine.run_full_sweep(&mut rt).is_none());
    }

    // -----------------------------------------------------------------------
    // 4. Platform integrity checks
    // -----------------------------------------------------------------------

    #[test]
    fn parse_linux_proc_status_tracer_pid() {
        let clean = "Name:\tkrunker\nState:\tR (running)\nTracerPid:\t0\nUid:\t1000\n";
        assert_eq!(platform::parse_proc_status_tracer_pid(clean), Some(0));

        let traced = "Name:\tkrunker\nTracerPid:\t4242\n";
        assert_eq!(platform::parse_proc_status_tracer_pid(traced), Some(4242));
    }

    #[test]
    fn scan_linux_proc_maps_detects_memfd_and_frida() {
        let sample = "\
55b123400000-55b123500000 r-xp 00000000 08:01 12345 /usr/bin/krunker
7f1234000000-7f1234010000 r-xp 00000000 00:01 99999 /memfd:payload (deleted)
7f1235000000-7f1235010000 r-xp 00000000 08:01 55555 /tmp/frida-agent-64.so
7f1236000000-7f1236010000 rw-p 00000000 00:00 0 /memfd:nonexec
";
        let hits = platform::scan_proc_maps_suspicious(sample);
        assert_eq!(hits.len(), 2);
        assert!(hits[0].contains("/memfd:payload"));
        assert!(hits[1].contains("frida-agent-64.so"));
    }

    #[test]
    fn live_platform_checks_execute_cleanly() {
        let report = run_platform_checks();
        assert!(!report.platform.is_empty());
        // On normal devbox test run, no debugger should be attached.
        assert!(!report.debugger_detected);
    }
}
