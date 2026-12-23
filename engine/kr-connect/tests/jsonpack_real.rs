use kr_connect::{decode_jsonpack, JsonPackValue};
use std::fs;
use std::path::Path;

const SKINS_PATH: &str = "/home/dev/src/krunker-frontend/traffic/skins.jsonpack";
const SPINS_PATH: &str = "/home/dev/src/krunker-frontend/traffic/spins.jsonpack";

#[test]
fn decodes_real_skins_jsonpack_verbatim() {
    if !Path::new(SKINS_PATH).is_file() {
        eprintln!("skip: local Krunker fixture missing at {SKINS_PATH}");
        return;
    }
    let raw_bytes = fs::read(SKINS_PATH).expect("read skins.jsonpack");
    assert_eq!(raw_bytes.len(), 1_304_360, "expected 1,304,360-byte capture");
    // Verify NOT gzip (1f 8b) and NOT zstd (28 b5 2f fd)
    assert_ne!(&raw_bytes[0..2], &[0x1f, 0x8b], "unexpected gzip magic");
    assert_ne!(
        &raw_bytes[0..4],
        &[0x28, 0xb5, 0x2f, 0xfd],
        "unexpected zstd magic"
    );
    assert!(
        raw_bytes.starts_with(b"id|name|Arctic+Hunt|"),
        "expected plain UTF-8 jsonpack header"
    );
    assert!(
        raw_bytes.ends_with(b"]]"),
        "skins.jsonpack appears truncated (missing closing ']]')"
    );

    let raw = String::from_utf8(raw_bytes).expect("valid utf-8 skins.jsonpack");
    let (val, stats) = decode_jsonpack(&raw).expect("decode real skins.jsonpack");
    assert_eq!(stats.strings_count, 15_457);
    assert_eq!(stats.ints_count, 802);
    assert_eq!(stats.floats_count, 661);
    assert_eq!(stats.ast_tokens_count, stats.ast_tokens_consumed);

    let skins = val.as_array().expect("root skins value must be array");
    assert_eq!(skins.len(), 8_209, "expected 8,209 skins");

    // Verify exact field list and field ORDER of skin #0
    let skin0 = skins[0].as_object().expect("skin 0 must be object");
    let keys0: Vec<&str> = skin0.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(
        keys0,
        vec![
            "id",
            "name",
            "rarity",
            "seas",
            "thumbnail",
            "tradable",
            "weapon"
        ]
    );
    assert_eq!(skins[0].get("id"), Some(&JsonPackValue::Int(0)));
    assert_eq!(
        skins[0].get("name"),
        Some(&JsonPackValue::Str("Arctic Hunt".to_string()))
    );
    assert_eq!(skins[0].get("rarity"), Some(&JsonPackValue::Int(1)));
    assert_eq!(skins[0].get("seas"), Some(&JsonPackValue::Int(1)));
    assert_eq!(
        skins[0].get("thumbnail"),
        Some(&JsonPackValue::Str(
            "https://assets.beta.krunker.io/textures/previews/weapons/weapon_1_0.png".to_string()
        ))
    );
    assert_eq!(skins[0].get("tradable"), Some(&JsonPackValue::Bool(true)));
    assert_eq!(skins[0].get("weapon"), Some(&JsonPackValue::Int(1)));

    // Verify every single skin entry is an object with a non-empty string name (and count id types)
    let mut int_id_count = 0usize;
    let mut str_id_count = 0usize;
    let mut missing_id_count = 0usize;
    for (idx, item) in skins.iter().enumerate() {
        assert!(
            item.as_object().is_some(),
            "skin {idx} is not a JSON object"
        );
        assert!(
            item.get("name").and_then(|v| v.as_str()).is_some(),
            "skin {idx} missing string name: {item:?}"
        );
        match item.get("id") {
            Some(JsonPackValue::Int(_)) => int_id_count += 1,
            Some(JsonPackValue::Str(_)) => str_id_count += 1,
            _ => {
                if missing_id_count == 0 {
                    eprintln!("first skin without id (idx={idx}): {item:?}");
                }
                missing_id_count += 1;
            }
        }
    }
    eprintln!(
        "skins stats: total={} int_id={} str_id={} no_id={}",
        skins.len(),
        int_id_count,
        str_id_count,
        missing_id_count
    );
}

#[test]
fn decodes_real_spins_jsonpack_verbatim() {
    if !Path::new(SPINS_PATH).is_file() {
        eprintln!("skip: local Krunker fixture missing at {SPINS_PATH}");
        return;
    }
    let raw_bytes = fs::read(SPINS_PATH).expect("read spins.jsonpack");
    assert_eq!(raw_bytes.len(), 15_786, "expected 15,786-byte capture");
    assert!(raw_bytes.starts_with(b"itemPools|"));
    assert!(raw_bytes.ends_with(b"]]]"));

    let raw = String::from_utf8(raw_bytes).expect("valid utf-8 spins.jsonpack");
    let (val, stats) = decode_jsonpack(&raw).expect("decode real spins.jsonpack");
    assert_eq!(stats.ast_tokens_count, stats.ast_tokens_consumed);

    let pools = val
        .get("itemPools")
        .and_then(|v| v.as_object())
        .expect("spins.jsonpack missing itemPools object");
    let wheels = val
        .get("wheels")
        .and_then(|v| v.as_array())
        .expect("spins.jsonpack missing wheels array");
    assert_eq!(pools.len(), 53, "expected 53 itemPools");
    assert_eq!(wheels.len(), 14, "expected 14 wheels");

    // Verify wheel #0 has IDA 0xa5f550 fields: name, price, poolWeights, pools
    let w0 = &wheels[0];
    assert_eq!(
        w0.get("name"),
        Some(&JsonPackValue::Str("Starter".to_string()))
    );
    assert_eq!(w0.get("price"), Some(&JsonPackValue::Int(50)));
    assert!(w0.get("poolWeights").and_then(|v| v.as_array()).is_some());
    assert!(w0.get("pools").and_then(|v| v.as_array()).is_some());
}
