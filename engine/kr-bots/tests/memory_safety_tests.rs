//! Memory safety, concurrency, fuzzing, zero-allocation, and 30-minute soak tests for `kr-bots`.

use kr_bots::features::{build_feature_vector_into, BotFeatures, ACT_DIM, OBS_DIM};
use kr_bots::humanize::{
    apply_humanizer, ActionContext, HumanizerConfig, HumanizerState, SeededRng,
};
use kr_bots::json::{escape_json_string, parse_json, MAX_JSON_BYTES, MAX_JSON_NODES};
use kr_bots::krbot2::{
    global_loaded_policy, global_v1_policy, set_global_loaded_policy, Krbot2Policy, LoadedPolicy,
    KRBOT2_FILE_BYTES, KRBOT2_MODE_OBS_DIM,
};
use kr_bots::policy::{
    forward_canonical_v1, Activation, DecodedAction, DenseLayer, PolicyNet, KRBOT_FILE_BYTES,
    KRBOT_HIDDEN1, KRBOT_HIDDEN2, WEIGHTS_SCHEMA_V1,
};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

struct CountingAlloc;

// Thread-local counters so sibling tests running in parallel under `cargo test`
// (for example the fuzz and JSON tests) do not contaminate zero-alloc checks.
thread_local! {
    static THREAD_ALLOC_COUNT: Cell<usize> = const { Cell::new(0) };
    static THREAD_ALLOC_BYTES: Cell<usize> = const { Cell::new(0) };
}

#[inline]
fn record_alloc(bytes: usize) {
    // Use `try_with` to stay safe during thread-local teardown at thread exit.
    let _ = THREAD_ALLOC_COUNT.try_with(|c| c.set(c.get().saturating_add(1)));
    let _ = THREAD_ALLOC_BYTES.try_with(|b| b.set(b.get().saturating_add(bytes)));
}

#[inline]
fn thread_alloc_count() -> usize {
    THREAD_ALLOC_COUNT.with(Cell::get)
}

#[inline]
fn thread_alloc_bytes() -> usize {
    THREAD_ALLOC_BYTES.with(Cell::get)
}

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record_alloc(layout.size());
        System.alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout)
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        record_alloc(new_size);
        System.realloc(ptr, layout, new_size)
    }
}

#[global_allocator]
static GLOBAL: CountingAlloc = CountingAlloc;

fn make_canonical_v1(bias_tag: f32) -> PolicyNet {
    let mut rng = SeededRng::new(0x1234_5678_9ABC_DEF0);
    let mut next_w = || rng.next_signed() * 0.05;
    let w1: Vec<f32> = (0..OBS_DIM * KRBOT_HIDDEN1).map(|_| next_w()).collect();
    let b1 = vec![bias_tag; KRBOT_HIDDEN1];
    let w2: Vec<f32> = (0..KRBOT_HIDDEN1 * KRBOT_HIDDEN2).map(|_| next_w()).collect();
    let b2 = vec![0.0; KRBOT_HIDDEN2];
    let w3: Vec<f32> = (0..KRBOT_HIDDEN2 * ACT_DIM).map(|_| next_w()).collect();
    let b3 = vec![bias_tag; ACT_DIM];
    PolicyNet::from_layers(
        WEIGHTS_SCHEMA_V1.to_string(),
        vec![
            DenseLayer::new(OBS_DIM, KRBOT_HIDDEN1, w1, b1, Activation::Relu).unwrap(),
            DenseLayer::new(KRBOT_HIDDEN1, KRBOT_HIDDEN2, w2, b2, Activation::Relu).unwrap(),
            DenseLayer::new(KRBOT_HIDDEN2, ACT_DIM, w3, b3, Activation::Identity).unwrap(),
        ],
        true,
    )
    .unwrap()
}

#[test]
fn mem01_rejects_empty_bias_1d_weight_without_div_zero_panic() {
    let bad = r#"{"schema":"krunkbots-mlp-v1","layers":[{"bias":[],"weight":[1.0,2.0]}]}"#;
    let err = PolicyNet::from_json_str(bad).expect_err("must reject out_dim == 0");
    assert!(
        err.contains("non-zero") || err.contains("out_dim"),
        "unexpected error: {err}"
    );
}

#[test]
fn mem02_forward_batch_mismatch_does_not_panic_and_try_returns_err() {
    let v1 = make_canonical_v1(0.0);
    let obs = vec![[0.1f32; OBS_DIM]; 9];
    let mut short_out = vec![[0.0f32; ACT_DIM]; 3];
    assert!(v1.try_forward_batch(&obs, &mut short_out).is_err());
    v1.forward_batch(&obs, &mut short_out); // must not panic

    let v2 = Krbot2Policy::warm_start_from_krbot1(&v1).unwrap();
    let ctxs = vec![[0.0f32; KRBOT2_MODE_OBS_DIM]; 5];
    let ids = vec![0u32; 9];
    assert!(v2.try_forward_batch(&obs, &ctxs, &ids, &mut short_out).is_err());
    v2.forward_batch(&obs, &ctxs, &ids, &mut short_out); // must not panic
}

#[test]
fn mem03_bounded_file_reads_reject_oversized_files() {
    let tmp = std::env::temp_dir().join(format!(
        "kr_bots_oversized_{}.bin",
        std::process::id()
    ));
    std::fs::write(&tmp, vec![0u8; KRBOT2_FILE_BYTES + 1024]).unwrap();
    let e1 = PolicyNet::load_krbot_file(&tmp).expect_err("must reject oversized KRBOT1");
    assert!(e1.contains("size limit"), "unexpected error: {e1}");
    let e2 = Krbot2Policy::load_krbot_file(&tmp).expect_err("must reject oversized KRBOT2");
    assert!(e2.contains("size limit"), "unexpected error: {e2}");
    let e3 = LoadedPolicy::load_krbot_file(&tmp).expect_err("must reject oversized LoadedPolicy");
    assert!(e3.contains("size limit"), "unexpected error: {e3}");
    let _ = std::fs::remove_file(&tmp);
}

#[test]
fn mem04_concurrent_reload_stress_zero_torn_reads() {
    let v1_a = Arc::new(LoadedPolicy::V1(make_canonical_v1(0.125)));
    let v1_b = Arc::new(LoadedPolicy::V1(make_canonical_v1(0.5)));
    let v2 = Arc::new(LoadedPolicy::V2(
        Krbot2Policy::warm_start_from_krbot1(&make_canonical_v1(0.25)).unwrap(),
    ));
    set_global_loaded_policy(Some(Arc::clone(&v1_a)));

    let stop = Arc::new(AtomicBool::new(false));
    let ready = Arc::new(AtomicUsize::new(0));
    let mut handles = Vec::new();
    let obs = [0.1f32; OBS_DIM];
    let ctx = [0.05f32; KRBOT2_MODE_OBS_DIM];

    for _ in 0..4 {
        let stop_r = Arc::clone(&stop);
        let ready_r = Arc::clone(&ready);
        handles.push(thread::spawn(move || {
            ready_r.fetch_add(1, Ordering::Release);
            let mut iters = 0usize;
            while !stop_r.load(Ordering::Relaxed) || iters < 200 {
                if let Some(loaded) = global_loaded_policy() {
                    let out = match loaded.as_ref() {
                        LoadedPolicy::V1(net) => net.forward(&obs),
                        LoadedPolicy::V2(net) => net.forward(&obs, &ctx, 2),
                    };
                    for v in out {
                        assert!(v.is_finite(), "non-finite output during reload: {v}");
                    }
                }
                if let Some(v1) = global_v1_policy() {
                    let out = v1.forward(&obs);
                    for v in out {
                        assert!(v.is_finite(), "non-finite v1 output during reload: {v}");
                    }
                }
                iters += 1;
            }
            iters
        }));
    }

    while ready.load(Ordering::Acquire) < 4 {
        thread::yield_now();
    }
    for i in 0..500usize {
        match i % 4 {
            0 => set_global_loaded_policy(Some(Arc::clone(&v1_a))),
            1 => set_global_loaded_policy(Some(Arc::clone(&v2))),
            2 => set_global_loaded_policy(Some(Arc::clone(&v1_b))),
            _ => set_global_loaded_policy(None),
        }
    }
    stop.store(true, Ordering::Release);
    let total_reads: usize = handles.into_iter().map(|h| h.join().unwrap()).sum();
    set_global_loaded_policy(None);
    assert!(total_reads > 0);
}

#[test]
fn mem05_json_utf8_linear_time_caps_and_control_escaping() {
    // 1. Escape control bytes < 0x20.
    let esc = escape_json_string("a\x08b\x00c\x1f");
    assert!(!esc.as_bytes().iter().any(|&b| b < 0x20), "raw control byte leaked: {esc:?}");
    assert_eq!(parse_json(&esc).unwrap().as_str(), Some("a\x08b\x00c\x1f"));

    // 2. O(N) parsing on multi-byte UTF-8 string (20k 2-byte chars = 40 KB).
    let mut big_utf8 = String::with_capacity(42_000);
    big_utf8.push('"');
    for _ in 0..20_000 {
        big_utf8.push('é');
    }
    big_utf8.push('"');
    let t0 = Instant::now();
    let parsed = parse_json(&big_utf8).unwrap();
    let dt = t0.elapsed();
    assert_eq!(parsed.as_str().unwrap().chars().count(), 20_000);
    assert!(dt < Duration::from_secs(1), "UTF-8 string parsing too slow: {dt:?}");

    // 3. Input size limit.
    let too_big = " ".repeat(MAX_JSON_BYTES + 1);
    assert!(parse_json(&too_big).is_err());

    // 4. Node count limit.
    let mut too_many = String::from("[");
    for i in 0..(MAX_JSON_NODES + 5) {
        if i > 0 {
            too_many.push(',');
        }
        too_many.push('0');
    }
    too_many.push(']');
    assert!(parse_json(&too_many).is_err());
}

#[test]
fn mem06_malformed_declared_dims_rejected() {
    let v1 = make_canonical_v1(0.0);
    let j = v1.to_json_string();
    for bad_dim in [r#""garbage""#, "-1", "48.5", "null", "true"] {
        let mutated = j.replace("\"obs_dim\":48", &format!("\"obs_dim\":{bad_dim}"));
        assert!(
            PolicyNet::from_json_str(&mutated).is_err(),
            "v1 accepted bad obs_dim={bad_dim}"
        );
    }

    let v2 = Krbot2Policy::warm_start_from_krbot1(&v1).unwrap();
    let j2 = v2.to_json_string();
    for bad_dim in [r#""garbage""#, "-1", "16.5"] {
        let mutated = j2.replace("\"mode_obs_dim\":16", &format!("\"mode_obs_dim\":{bad_dim}"));
        assert!(
            Krbot2Policy::from_json_str(&mutated).is_err(),
            "v2 accepted bad mode_obs_dim={bad_dim}"
        );
    }
}

#[test]
fn fuzz_krbot1_krbot2_and_json_parsers_no_panic() {
    let v1 = make_canonical_v1(0.0);
    let base_v1 = v1.to_krbot_bytes().unwrap();
    let v2 = Krbot2Policy::warm_start_from_krbot1(&v1).unwrap();
    let base_v2 = v2.to_krbot_bytes();
    let base_json = v1.to_json_string().into_bytes();

    let mut rng = SeededRng::new(0xF022_CAFE_BEEF_1234);

    // 1. Mutate KRBOT1 binary (2,000 mutations: truncation, bit flips, NaN/Inf/huge floats).
    for i in 0..2_000usize {
        let mut buf = base_v1.clone();
        match i % 4 {
            0 => {
                let new_len = (rng.next_u64() as usize) % (KRBOT_FILE_BYTES + 16);
                buf.resize(new_len, (rng.next_u64() & 0xFF) as u8);
            }
            1 => {
                let flips = 1 + ((rng.next_u64() as usize) % 16);
                for _ in 0..flips {
                    let pos = (rng.next_u64() as usize) % buf.len();
                    buf[pos] ^= 1u8 << ((rng.next_u64() & 7) as u32);
                }
            }
            2 => {
                // Inject NaN / Inf / 1e20 into random float slot.
                let off = 24 + (((rng.next_u64() as usize) % ((buf.len() - 24) / 4)) * 4);
                let bad_f = match i % 3 {
                    0 => f32::NAN,
                    1 => f32::INFINITY,
                    _ => 1e20f32,
                };
                buf[off..off + 4].copy_from_slice(&bad_f.to_le_bytes());
            }
            _ => {
                let pos = (rng.next_u64() as usize) % 24;
                buf[pos] = (rng.next_u64() & 0xFF) as u8;
            }
        }
        let _ = PolicyNet::from_krbot_bytes(&buf);
        let _ = LoadedPolicy::from_krbot_bytes(&buf);
    }

    // 2. Mutate KRBOT2 binary (2,000 mutations).
    for i in 0..2_000usize {
        let mut buf = base_v2.clone();
        match i % 4 {
            0 => {
                let new_len = (rng.next_u64() as usize) % (KRBOT2_FILE_BYTES + 16);
                buf.resize(new_len, (rng.next_u64() & 0xFF) as u8);
            }
            1 => {
                let flips = 1 + ((rng.next_u64() as usize) % 16);
                for _ in 0..flips {
                    let pos = (rng.next_u64() as usize) % buf.len();
                    buf[pos] ^= 1u8 << ((rng.next_u64() & 7) as u32);
                }
            }
            2 => {
                let off = 36 + (((rng.next_u64() as usize) % ((buf.len() - 36) / 4)) * 4);
                buf[off..off + 4].copy_from_slice(&f32::NAN.to_le_bytes());
            }
            _ => {
                let pos = (rng.next_u64() as usize) % 36;
                buf[pos] = (rng.next_u64() & 0xFF) as u8;
            }
        }
        let _ = Krbot2Policy::from_krbot_bytes(&buf);
        let _ = LoadedPolicy::from_krbot_bytes(&buf);
    }

    // 3. Adversarial JSON mutations (5,000 mutations on short structured inputs + valid policy prefix).
    let seeds: [&[u8]; 5] = [
        br#"{"schema":"krunkbots-mlp-v1","layers":[{"bias":[],"weight":[1.0,2.0]}]}"#,
        br#"{"schema":"krunkbots-mlp-v1","obs_dim":48,"act_dim":14,"w1":[0],"b1":[0]}"#,
        br#"{"schema":"krunkbots-mlp-v2","mode_embed":[[0]],"layers":[]}"#,
        b"[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]",
        &base_json[..base_json.len().min(512)],
    ];
    for i in 0..5_000usize {
        let mut buf = seeds[i % seeds.len()].to_vec();
        let edits = 1 + ((rng.next_u64() as usize) % 6);
        for _ in 0..edits {
            if buf.is_empty() {
                break;
            }
            let pos = (rng.next_u64() as usize) % buf.len();
            match rng.next_u64() % 3 {
                0 => buf[pos] = (rng.next_u64() & 0xFF) as u8,
                1 => {
                    buf.remove(pos);
                }
                _ => buf.insert(pos, (rng.next_u64() & 0x7F) as u8),
            }
        }
        if let Ok(s) = std::str::from_utf8(&buf) {
            let _ = parse_json(s);
            let _ = PolicyNet::from_json_str(s);
            let _ = Krbot2Policy::from_json_str(s);
            let _ = LoadedPolicy::from_json_str(s);
        }
    }
}

#[test]
fn zero_alloc_hot_path_47_lobbies_x_16_bots() {
    let v1 = make_canonical_v1(0.0);
    let v2 = Krbot2Policy::warm_start_from_krbot1(&v1).unwrap();
    let w1: [f32; OBS_DIM * KRBOT_HIDDEN1] = v1.layers[0].weight.clone().try_into().unwrap();
    let b1: [f32; KRBOT_HIDDEN1] = v1.layers[0].bias.clone().try_into().unwrap();
    let w2: [f32; KRBOT_HIDDEN1 * KRBOT_HIDDEN2] = v1.layers[1].weight.clone().try_into().unwrap();
    let b2: [f32; KRBOT_HIDDEN2] = v1.layers[1].bias.clone().try_into().unwrap();
    let w3: [f32; KRBOT_HIDDEN2 * ACT_DIM] = v1.layers[2].weight.clone().try_into().unwrap();
    let b3: [f32; ACT_DIM] = v1.layers[2].bias.clone().try_into().unwrap();

    let feat = BotFeatures::default();
    let mut obs = [0.0f32; OBS_DIM];
    let mode_ctx = [0.1f32; KRBOT2_MODE_OBS_DIM];
    let cfg = HumanizerConfig::default();
    let ctx = ActionContext {
        alive: true,
        on_ground: true,
        did_jump: false,
        can_slide: true,
        vel_y: 0.0,
        has_los: true,
        ammo_ratio: 0.8,
        horiz_speed: 45.0,
    };
    let mut states = vec![HumanizerState::new(77); 47 * 16];

    // Warm up once, then reset counters.
    build_feature_vector_into(&feat, &mut obs);
    let _ = forward_canonical_v1(&w1, &b1, &w2, &b2, &w3, &b3, &obs);
    let _ = v1.forward(&obs);
    let _ = v2.forward(&obs, &mode_ctx, 1);

    let allocs_before = thread_alloc_count();
    let bytes_before = thread_alloc_bytes();

    for state in &mut states {
        build_feature_vector_into(&feat, &mut obs);
        let raw_c = forward_canonical_v1(&w1, &b1, &w2, &b2, &w3, &b3, &obs);
        let raw_v1 = v1.forward(&obs);
        let raw_v2 = v2.forward(&obs, &mode_ctx, 3);
        let dec = DecodedAction::from_raw(raw_v1);
        let _ = apply_humanizer(&dec, &ctx, &cfg, state, 1.0 / 60.0);
        std::hint::black_box((raw_c[0], raw_v2[0]));
    }

    let delta_allocs = thread_alloc_count().saturating_sub(allocs_before);
    let delta_bytes = thread_alloc_bytes().saturating_sub(bytes_before);
    assert_eq!(
        delta_allocs, 0,
        "hot path allocated {delta_allocs} times ({delta_bytes} B) across 47x16 bots"
    );
}

#[test]
fn soak_30_minutes_continuous_play_16_bots() {
    // 30 minutes at 60 Hz = 108,000 ticks per bot; simulate 16 bots continuously.
    // Run full 108,000 ticks in release mode, or 18,000 ticks (5 min) in unoptimized debug mode.
    let ticks = if cfg!(debug_assertions) {
        18_000usize
    } else {
        108_000usize
    };
    let v1 = make_canonical_v1(0.0);
    let cfg = HumanizerConfig::default();
    let mut feat = BotFeatures::default();
    let mut obs = [0.0f32; OBS_DIM];
    let mut states: Vec<HumanizerState> = (0..16u64).map(HumanizerState::new).collect();

    let allocs_before = thread_alloc_count();
    for tick in 0..ticks {
        let on_ground = (tick % 40) < 25;
        feat.yaw = (tick as f32) * 0.01;
        feat.strafe_phase = (tick as f32) * 0.1;
        feat.on_ground = on_ground;
        feat.ammo_ratio = ((tick % 30) as f32) / 30.0;
        let ctx = ActionContext {
            alive: true,
            on_ground,
            did_jump: false,
            can_slide: true,
            vel_y: if on_ground { 0.0 } else { -10.0 },
            has_los: (tick % 5) == 0,
            ammo_ratio: feat.ammo_ratio,
            horiz_speed: 60.0,
        };
        for st in &mut states {
            build_feature_vector_into(&feat, &mut obs);
            let raw = v1.forward(&obs);
            let dec = DecodedAction::from_raw(raw);
            let out = apply_humanizer(&dec, &ctx, &cfg, st, 1.0 / 60.0);
            assert!(out.move_z.is_finite() && out.move_z.abs() <= 1.0);
            assert!(out.move_x.is_finite() && out.move_x.abs() <= 1.0);
            assert!(out.aim_dyaw.is_finite() && out.aim_dyaw.abs() <= 1.0);
            assert!(out.aim_dpitch.is_finite() && out.aim_dpitch.abs() <= 1.0);
            assert!(out.strafe_bias.is_finite() && out.strafe_bias.abs() <= 1.0);
        }
    }
    let delta_allocs = thread_alloc_count().saturating_sub(allocs_before);
    assert_eq!(delta_allocs, 0, "soak loop leaked/allocated {delta_allocs} times");
}
