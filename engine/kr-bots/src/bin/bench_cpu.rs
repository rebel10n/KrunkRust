//! Zero-dependency CPU benchmark for `kr-bots`.
//!
//! Measures feature build, forward pass, action decode + humanizer, full per-bot tick,
//! and multi-bot batching, then prints throughput and tick-budget tables.

use kr_bots::features::{build_feature_vector, BotFeatures, ACT_DIM, OBS_DIM};
use kr_bots::humanize::{
    apply_humanizer, ActionContext, HumanizerConfig, HumanizerState,
};
use kr_bots::policy::{Activation, DecodedAction, DenseLayer, PolicyNet, WEIGHTS_SCHEMA_V1};
use std::hint::black_box;
use std::time::Instant;

fn make_bench_policy() -> PolicyNet {
    // Deterministic 48 -> 128 -> 64 -> 14 MLP (15,438 params).
    // Benchmark-only synthetic weights, never a trained policy.
    let mut rng: u64 = 0x5EED_CAFE_BAAD_F00Du64;
    let mut next_w = || -> f32 {
        rng ^= rng >> 12;
        rng ^= rng << 25;
        rng ^= rng >> 27;
        let v = rng.wrapping_mul(0x2545_F491_4F6C_DD1D);
        let u = (v >> 40) as f32 / ((1u32 << 24) as f32);
        (u * 2.0 - 1.0) * 0.05
    };
    let w1: Vec<f32> = (0..128 * OBS_DIM).map(|_| next_w()).collect();
    let b1: Vec<f32> = (0..128).map(|_| next_w()).collect();
    let w2: Vec<f32> = (0..64 * 128).map(|_| next_w()).collect();
    let b2: Vec<f32> = (0..64).map(|_| next_w()).collect();
    let w3: Vec<f32> = (0..ACT_DIM * 64).map(|_| next_w()).collect();
    let b3: Vec<f32> = (0..ACT_DIM).map(|_| next_w()).collect();
    PolicyNet::from_layers(
        WEIGHTS_SCHEMA_V1.to_string(),
        vec![
            DenseLayer::new(OBS_DIM, 128, w1, b1, Activation::Relu).unwrap(),
            DenseLayer::new(128, 64, w2, b2, Activation::Relu).unwrap(),
            DenseLayer::new(64, ACT_DIM, w3, b3, Activation::Identity).unwrap(),
        ],
        true,
    )
    .unwrap()
}

fn make_sample_features() -> BotFeatures {
    BotFeatures {
        self_pos: [12.5, 4.0, -33.2],
        self_vel: [42.0, 12.0, -58.5],
        self_speed: 72.0,
        on_ground: true,
        crouching: false,
        slide_timer: 0.12,
        can_slide: true,
        ammo_ratio: 0.75,
        hp_ratio: 0.9,
        reload_active: false,
        yaw: 0.42,
        pitch: -0.08,
        has_enemy: true,
        enemy_rel_pos: [18.0, 1.5, -24.0],
        enemy_rel_vel: [-10.0, 0.0, 15.0],
        enemy_dist: 30.0,
        enemy_los: true,
        enemy_yaw_err: 0.19,
        enemy_pitch_err: -0.04,
        enemy_hp_ratio: 0.65,
        rays_8: [0.9, 0.8, 0.5, 1.0, 1.0, 0.7, 0.4, 0.85],
        weapon_class: 1.0,
        weapon_range: 120.0,
        bhop_chain: 4.0,
        arc_clearance: 1.0,
        threat_yaw_err: 0.0,
        goal_dist: 48.0,
        goal_yaw_err: 0.12,
        next_turn_angle: 0.3,
        stuck_ratio: 0.0,
        behavior_code: 0.5,
        air_time: 0.0,
        strafe_phase: 1.1,
    }
}

fn median_us<F: FnMut()>(rounds: usize, iters: usize, mut f: F) -> f64 {
    // Warmup.
    for _ in 0..(iters / 10).max(10) {
        f();
    }
    let mut samples = Vec::with_capacity(rounds);
    for _ in 0..rounds {
        let t0 = Instant::now();
        for _ in 0..iters {
            f();
        }
        let us = t0.elapsed().as_secs_f64() * 1_000_000.0 / (iters as f64);
        samples.push(us);
    }
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
    samples[samples.len() / 2]
}

fn main() {
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    let rounds = 7usize;
    let iters = if cfg!(debug_assertions) {
        5_000usize
    } else {
        50_000usize
    };

    let net = make_bench_policy();
    let feat = make_sample_features();
    let obs = build_feature_vector(&feat);
    let raw = net.forward(&obs);
    let decoded = DecodedAction::from_raw(raw);
    let cfg = HumanizerConfig::default();
    let ctx = ActionContext {
        alive: true,
        on_ground: true,
        did_jump: false,
        can_slide: true,
        vel_y: 0.0,
        has_los: true,
        ammo_ratio: 0.75,
        horiz_speed: 72.0,
    };

    let feat_us = median_us(rounds, iters, || {
        let v = build_feature_vector(black_box(&feat));
        black_box(v[0]);
    });

    let fwd_scalar_us = median_us(rounds, iters, || {
        let o = net.forward_scalar(black_box(&obs));
        black_box(o[0]);
    });

    let fwd_us = median_us(rounds, iters, || {
        let o = net.forward(black_box(&obs));
        black_box(o[0]);
    });

    let mut obs_buf = [0.0f32; OBS_DIM];
    let feat_into_us = median_us(rounds, iters, || {
        kr_bots::build_feature_vector_into(black_box(&feat), &mut obs_buf);
        black_box(obs_buf[0]);
    });

    let mut hs = HumanizerState::new(1337);
    let hum_us = median_us(rounds, iters, || {
        let d = apply_humanizer(
            black_box(&decoded),
            black_box(&ctx),
            black_box(&cfg),
            &mut hs,
            1.0 / 60.0,
        );
        black_box(d.jump);
    });

    let mut hs_full = HumanizerState::new(1337);
    let full_us = median_us(rounds, iters, || {
        kr_bots::build_feature_vector_into(black_box(&feat), &mut obs_buf);
        let o = net.forward(&obs_buf);
        let dec = DecodedAction::from_raw(o);
        let d = apply_humanizer(&dec, &ctx, &cfg, &mut hs_full, 1.0 / 60.0);
        black_box(d.move_z + d.aim_dyaw);
    });

    // Compare JSON vs KRBOT1 load time (startup, never per-tick).
    let krbot_bytes = net.to_krbot_bytes().unwrap();
    let json_text = net.to_json_string();
    let load_iters = 10usize;
    let load_json_ms = median_us(3, load_iters, || {
        let n = PolicyNet::from_json_str(black_box(&json_text)).unwrap();
        black_box(n.obs_dim);
    }) / 1000.0;
    let load_krbot_us = median_us(5, 200, || {
        let n = PolicyNet::from_krbot_bytes(black_box(&krbot_bytes)).unwrap();
        black_box(n.obs_dim);
    });

    let ticks_per_sec = 1_000_000.0 / full_us;
    let eps_per_sec = ticks_per_sec / 1800.0;
    let ms_per_ep = full_us * 1800.0 / 1000.0;
    let pct_30hz = full_us / (1_000_000.0 / 30.0) * 100.0;
    let pct_60hz = full_us / (1_000_000.0 / 60.0) * 100.0;

    #[cfg(target_arch = "x86_64")]
    let simd = if is_x86_feature_detected!("avx2") {
        "avx2-nonfma"
    } else {
        "portable"
    };
    #[cfg(not(target_arch = "x86_64"))]
    let simd = "portable";

    println!(
        "profile={profile} params={} simd={simd} rounds={rounds} iters={iters}",
        net.param_count()
    );
    println!("  load_json     : {load_json_ms:8.3} ms ({} B)", json_text.len());
    println!("  load_krbot    : {load_krbot_us:8.3} us ({} B) [{:.1}x faster]", krbot_bytes.len(), (load_json_ms * 1000.0) / load_krbot_us);
    println!("  feature_build : {feat_us:8.3} us/call ({:8.1} ns)", feat_us * 1000.0);
    println!("  feature_into  : {feat_into_us:8.3} us/call ({:8.1} ns)", feat_into_us * 1000.0);
    println!("  fwd_scalar    : {fwd_scalar_us:8.3} us/call ({:8.1} ns)", fwd_scalar_us * 1000.0);
    println!(
        "  fwd_unroll4   : {fwd_us:8.3} us/call ({:8.1} ns) [{:.2}x vs scalar]",
        fwd_us * 1000.0,
        fwd_scalar_us / fwd_us
    );
    println!("  humanize      : {hum_us:8.3} us/call ({:8.1} ns)", hum_us * 1000.0);
    println!("  full_bot_tick : {full_us:8.3} us/bot/tick");
    println!(
        "  throughput    : {ticks_per_sec:.0} ticks/s | {eps_per_sec:.1} eps/s (1800t) | {ms_per_ep:.2} ms/ep"
    );
    println!(
        "  tick_budget   : 1 bot = {pct_30hz:.4}% of 30Hz | {pct_60hz:.4}% of 60Hz (16 bots = {:.3}% / {:.3}%)",
        pct_30hz * 16.0,
        pct_60hz * 16.0
    );

    // Multi-bot sequential vs 8-wide exact-parity vertical batch.
    for &n in &[8usize, 16, 64] {
        let obs_batch: Vec<[f32; OBS_DIM]> = vec![obs; n];
        let mut out_batch: Vec<[f32; ACT_DIM]> = vec![[0.0; ACT_DIM]; n];
        let batch_iters = (iters / n).max(200);
        let seq_us = median_us(rounds, batch_iters, || {
            for (o, dst) in obs_batch.iter().zip(out_batch.iter_mut()) {
                *dst = net.forward_scalar(black_box(o));
            }
            black_box(out_batch[0][0]);
        });
        let simd_us = median_us(rounds, batch_iters, || {
            net.forward_batch(black_box(&obs_batch), &mut out_batch);
            black_box(out_batch[0][0]);
        });
        let per_bot_simd = simd_us / (n as f64);
        let bot_ticks_s = (n as f64) * 1_000_000.0 / simd_us;
        let eps_s = bot_ticks_s / 1800.0;
        println!(
            "  batch N={n:2}    : seq={seq_us:8.3} us ({:7.3}/bot) | batch8={simd_us:8.3} us ({per_bot_simd:7.3}/bot) [{:.2}x] | {bot_ticks_s:.0} bot-t/s | {eps_s:.1} eps/s",
            seq_us / (n as f64),
            seq_us / simd_us
        );
    }

    // KRBOT2 (mode-conditioned 72->128->64->14, 18,814 params, 75,292 B).
    let v2 = kr_bots::Krbot2Policy::warm_start_from_krbot1(&net).unwrap();
    let v2_bytes = v2.to_krbot_bytes();
    let v2_load_us = median_us(5, 200, || {
        let p = kr_bots::Krbot2Policy::from_krbot_bytes(black_box(&v2_bytes)).unwrap();
        black_box(p.mode_embed[0]);
    });
    let mode_ctx = [0.25f32; kr_bots::KRBOT2_MODE_OBS_DIM];
    let v2_single_us = median_us(rounds, iters, || {
        let o = v2.forward(black_box(&obs), black_box(&mode_ctx), 3);
        black_box(o[0]);
    });
    let v2_batch16_cores = vec![obs; 16];
    let v2_batch16_ctxs = vec![mode_ctx; 16];
    let v2_batch16_mids = vec![3u32; 16];
    let mut v2_batch16_out = vec![[0.0f32; ACT_DIM]; 16];
    let v2_b16_us = median_us(rounds, (iters / 16).max(200), || {
        v2.forward_batch(
            black_box(&v2_batch16_cores),
            black_box(&v2_batch16_ctxs),
            black_box(&v2_batch16_mids),
            &mut v2_batch16_out,
        );
        black_box(v2_batch16_out[0][0]);
    });
    println!(
        "  KRBOT2        : params={} size={}B | load={v2_load_us:6.2} us | 1bot={v2_single_us:6.3} us ({:.0} t/s, {:.1} eps/s) | batch16={v2_b16_us:6.3} us ({:.3}/bot, {:.1} eps/s)",
        v2.param_count(),
        v2_bytes.len(),
        1_000_000.0 / v2_single_us,
        (1_000_000.0 / v2_single_us) / 1800.0,
        v2_b16_us / 16.0,
        (16.0 * 1_000_000.0 / v2_b16_us) / 1800.0,
    );
}
