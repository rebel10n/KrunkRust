//! Comprehensive tests for `kr-bots`.
//!
//! All policy weights used in these tests are clearly labelled test fixtures
//! (`fixture_only_not_trained: true`), never trained policies.

use kr_bots::features::{build_feature_vector, BotFeatures, ACT_DIM, FEATURE_NAMES, OBS_DIM};
use kr_bots::humanize::{
    apply_humanizer, ActionContext, HumanizerConfig, HumanizerState, SeededRng,
};
use kr_bots::policy::{
    global_policy, Activation, DecodedAction, DenseLayer, PolicyNet, WEIGHTS_SCHEMA_V1,
};
use std::path::PathBuf;
use std::process::Command;
use std::time::Instant;

fn fixture_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("fixtures")
}

#[test]
fn runtime_loads_nothing_without_weights_env() {
    // Unless KR_BOT_POLICY_JSON was explicitly set in the caller env, global_policy() is None.
    if std::env::var(kr_bots::POLICY_JSON_ENV)
        .map(|s| s.trim().is_empty())
        .unwrap_or(true)
    {
        assert!(global_policy().is_none());
    }
}

#[test]
fn feature_builder_matches_hand_computed_vector() {
    let mut rays = [1.0f32; 8];
    rays[0] = 0.5;
    rays[2] = 0.25;
    rays[6] = 1.5; // should clamp to 1.0

    let f = BotFeatures {
        self_pos: [50.0, -25.0, 900.0], // z clamps to 5.0
        self_vel: [10.0, -20.0, 50.0],
        self_speed: 60.0,
        on_ground: true,
        crouching: false,
        slide_timer: 0.175,
        can_slide: true,
        ammo_ratio: 0.75,
        hp_ratio: 0.5,
        reload_active: true,
        yaw: 0.0,
        pitch: std::f32::consts::FRAC_PI_4,
        has_enemy: true,
        enemy_rel_pos: [20.0, 0.0, -40.0],
        enemy_rel_vel: [25.0, 0.0, -25.0],
        enemy_dist: 50.0,
        enemy_los: true,
        enemy_yaw_err: std::f32::consts::FRAC_PI_2,
        enemy_pitch_err: -std::f32::consts::FRAC_PI_4,
        enemy_hp_ratio: 0.8,
        rays_8: rays,
        weapon_class: 3.0,
        weapon_range: 100.0,
        bhop_chain: 5.0,
        arc_clearance: 0.9,
        threat_yaw_err: std::f32::consts::PI,
        goal_dist: 200.0,
        goal_yaw_err: 0.0,
        next_turn_angle: std::f32::consts::PI,
        stuck_ratio: 0.4,
        behavior_code: 0.5,
        air_time: 1.0,
        strafe_phase: std::f32::consts::FRAC_PI_2,
    };

    let v = build_feature_vector(&f);
    assert_eq!(FEATURE_NAMES.len(), OBS_DIM);
    assert!((v[0] - 0.5).abs() < 1e-6);
    assert!((v[1] - (-0.25)).abs() < 1e-6);
    assert!((v[2] - 5.0).abs() < 1e-6); // clamped
    assert!((v[3] - 0.1).abs() < 1e-6);
    assert!((v[4] - (-0.2)).abs() < 1e-6);
    assert!((v[5] - 0.5).abs() < 1e-6);
    assert!((v[6] - 0.5).abs() < 1e-6);
    assert_eq!(v[7], 1.0);
    assert_eq!(v[8], 0.0);
    assert!((v[9] - 0.5).abs() < 1e-6);
    assert_eq!(v[10], 1.0);
    assert!((v[11] - 0.75).abs() < 1e-6);
    assert!((v[12] - 0.5).abs() < 1e-6);
    assert_eq!(v[13], 1.0);
    assert!((v[14] - 0.0).abs() < 1e-6);
    assert!((v[15] - 1.0).abs() < 1e-6);
    assert!((v[16] - 0.5).abs() < 1e-6);
    assert_eq!(v[17], 1.0);
    assert!((v[18] - 0.2).abs() < 1e-6);
    assert!((v[19] - 0.0).abs() < 1e-6);
    assert!((v[20] - (-0.4)).abs() < 1e-6);
    assert!((v[21] - 0.5).abs() < 1e-6);
    assert!((v[22] - 0.0).abs() < 1e-6);
    assert!((v[23] - (-0.5)).abs() < 1e-6);
    assert!((v[24] - 0.5).abs() < 1e-6);
    assert_eq!(v[25], 1.0);
    assert!((v[26] - 0.5).abs() < 1e-6);
    assert!((v[27] - (-0.5)).abs() < 1e-6);
    assert!((v[28] - 0.8).abs() < 1e-6);
    assert!((v[29] - 0.5).abs() < 1e-6);
    assert!((v[31] - 0.25).abs() < 1e-6);
    assert!((v[35] - 1.0).abs() < 1e-6); // clamped
    assert!((v[37] - 0.2).abs() < 1e-6);
    assert!((v[38] - 0.5).abs() < 1e-6);
    assert!((v[39] - 0.5).abs() < 1e-6);
    assert!((v[40] - 0.9).abs() < 1e-6);
    assert!((v[41] - 1.0).abs() < 1e-6);
    assert!((v[42] - 2.0).abs() < 1e-6);
    assert!((v[43] - 0.25).abs() < 1e-6); // (0 + pi * 0.25) / pi
    assert!((v[44] - 0.4).abs() < 1e-6);
    assert!((v[45] - 0.5).abs() < 1e-6);
    assert!((v[46] - 0.5).abs() < 1e-6);
    assert!((v[47] - 1.0).abs() < 1e-6);
}

#[test]
fn forward_pass_numerics_match_hand_computed_mlp() {
    // 48 -> 2 -> 14 tiny fixture MLP.
    let mut w1 = vec![0.0f32; 2 * OBS_DIM];
    w1[0] = 2.0; // neuron 0: relu(2 * x[0] - 1.0)
    w1[OBS_DIM + 1] = -3.0; // neuron 1: relu(-3 * x[1] + 0.5)
    let b1 = vec![-1.0f32, 0.5];

    let mut w2 = vec![0.0f32; ACT_DIM * 2];
    w2[0] = 1.5; // out[0] = 1.5 * h[0] + 0.25 * h[1] + 0.1
    w2[1] = 0.25;
    w2[2] = -2.0; // out[1] = -2.0 * h[0]
    let mut b2 = vec![0.0f32; ACT_DIM];
    b2[0] = 0.1;

    let net = PolicyNet::from_layers(
        WEIGHTS_SCHEMA_V1.to_string(),
        vec![
            DenseLayer::new(OBS_DIM, 2, w1, b1, Activation::Relu).unwrap(),
            DenseLayer::new(2, ACT_DIM, w2, b2, Activation::Identity).unwrap(),
        ],
        true,
    )
    .unwrap();
    assert_eq!(net.param_count(), 2 * OBS_DIM + 2 + ACT_DIM * 2 + ACT_DIM);

    let mut obs = [0.0f32; OBS_DIM];
    obs[0] = 1.5; // h[0] = relu(2*1.5 - 1.0) = 2.0
    obs[1] = 1.0; // h[1] = relu(-3*1.0 + 0.5) = 0.0
    let out = net.forward(&obs);
    assert!((out[0] - 3.1).abs() < 1e-6);
    assert!((out[1] - (-4.0)).abs() < 1e-6);
    assert!((out[2] - 0.0).abs() < 1e-6);
}

#[test]
fn json_loader_roundtrips_and_rejects_bad_inputs() {
    let weights_path = fixture_dir().join("parity_weights.json");
    let net = PolicyNet::load_json_file(&weights_path).expect("load parity fixture");
    assert!(net.is_fixture);
    let json_rt = net.to_json_string();
    let net2 = PolicyNet::from_json_str(&json_rt).expect("roundtrip parse");
    assert_eq!(net, net2);

    // Reject wrong feature name.
    let bad_feat = json_rt.replace("\"self_pos_x\"", "\"wrong_feature\"");
    assert!(PolicyNet::from_json_str(&bad_feat).is_err());

    // Reject mismatched obs_dim.
    let bad_dim = json_rt.replace("\"obs_dim\":48", "\"obs_dim\":47");
    assert!(PolicyNet::from_json_str(&bad_dim).is_err());

    // Reject trailing garbage.
    let bad_tail = format!("{json_rt} trailing");
    assert!(PolicyNet::from_json_str(&bad_tail).is_err());
}

#[test]
fn cross_language_parity_matches_python_golden_vector() {
    let weights_path = fixture_dir().join("parity_weights.json");
    let vector_path = fixture_dir().join("parity_vector.json");

    let net = PolicyNet::load_json_file(&weights_path).expect("load parity_weights.json");
    let vec_text = std::fs::read_to_string(&vector_path).expect("read parity_vector.json");
    let parsed = kr_bots::json::parse_json(&vec_text).expect("parse parity_vector.json");
    let obj = parsed.as_object().unwrap();

    let obs_arr: Vec<f32> = obj["obs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_f64().unwrap() as f32)
        .collect();
    let expected: Vec<f32> = obj["expected_output"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_f64().unwrap() as f32)
        .collect();

    let mut obs = [0.0f32; OBS_DIM];
    obs.copy_from_slice(&obs_arr);

    let got = net.forward(&obs);
    let mut max_err = 0.0f32;
    for i in 0..ACT_DIM {
        max_err = max_err.max((got[i] - expected[i]).abs());
    }
    eprintln!("cross_language_parity Rust vs Python max_err={max_err:.8e}");
    assert!(
        max_err <= 5.6e-8,
        "Rust vs golden Python output max_err={max_err:.8e} > 5.6e-8"
    );

    // Also run Python checker directly when python3 is available on this box.
    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("python_parity_check.py");
    if let Ok(output) = Command::new("python3").arg(&script).output() {
        assert!(
            output.status.success(),
            "python3 parity check failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn humanizer_enforces_physical_invariants_and_is_deterministic() {
    let mut raw = [0.0f32; ACT_DIM];
    raw[0] = 1.0; // move_z
    raw[1] = 0.1; // move_x (small while fast -> speed preserve floor)
    raw[2] = 10.0; // jump logit strongly positive
    raw[3] = 10.0; // crouch logit strongly positive
    raw[4] = 10.0; // fire logit strongly positive
    raw[5] = 0.5; // aim_dyaw
    raw[6] = -0.3; // aim_dpitch
    raw[7] = 10.0; // reload
    let proposed = DecodedAction::from_raw(raw);

    let cfg = HumanizerConfig::default();

    // 1. Airborne: jump must NEVER be true.
    let air_ctx = ActionContext {
        alive: true,
        on_ground: false,
        did_jump: false,
        can_slide: true,
        vel_y: -10.0,
        has_los: true,
        ammo_ratio: 0.5,
        horiz_speed: 60.0,
    };
    let mut s_air = HumanizerState::new(42);
    for _ in 0..50 {
        let d = apply_humanizer(&proposed, &air_ctx, &cfg, &mut s_air, 1.0 / 60.0);
        assert!(!d.jump, "humanizer emitted jump while airborne");
    }

    // 2. Dead: zero movement, no jump, no fire, no crouch.
    let dead_ctx = ActionContext {
        alive: false,
        on_ground: true,
        did_jump: false,
        can_slide: true,
        vel_y: 0.0,
        has_los: true,
        ammo_ratio: 1.0,
        horiz_speed: 0.0,
    };
    let d_dead = apply_humanizer(&proposed, &dead_ctx, &cfg, &mut s_air, 1.0 / 60.0);
    assert!(!d_dead.jump && !d_dead.fire && !d_dead.crouch && !d_dead.reload);
    assert_eq!(d_dead.move_x, 0.0);
    assert_eq!(d_dead.move_z, 0.0);

    // 3. No LOS / no ammo: fire must NEVER be true.
    let no_los = ActionContext {
        alive: true,
        on_ground: true,
        did_jump: true, // jump must also stay false when did_jump is set
        can_slide: true,
        vel_y: 0.0,
        has_los: false,
        ammo_ratio: 0.0,
        horiz_speed: 30.0,
    };
    for _ in 0..50 {
        let d = apply_humanizer(&proposed, &no_los, &cfg, &mut s_air, 1.0 / 60.0);
        assert!(!d.fire, "humanizer emitted fire without LOS/ammo");
        assert!(!d.jump, "humanizer emitted jump while did_jump is true");
    }

    // 4. Determinism for a fixed seed and divergence across different seeds.
    let ground_ctx = ActionContext {
        alive: true,
        on_ground: true,
        did_jump: false,
        can_slide: true,
        vel_y: 0.0,
        has_los: true,
        ammo_ratio: 0.5,
        horiz_speed: 45.0,
    };
    let mut a = HumanizerState::new(1337);
    let mut b = HumanizerState::new(1337);
    let mut c = HumanizerState::new(9001);
    let mut any_diff_seed = false;
    let mut jumped_count = 0usize;
    for _ in 0..40 {
        let da = apply_humanizer(&proposed, &ground_ctx, &cfg, &mut a, 1.0 / 60.0);
        let db = apply_humanizer(&proposed, &ground_ctx, &cfg, &mut b, 1.0 / 60.0);
        let dc = apply_humanizer(&proposed, &ground_ctx, &cfg, &mut c, 1.0 / 60.0);
        assert_eq!(da, db, "same seed must produce identical decisions");
        if da != dc {
            any_diff_seed = true;
        }
        if da.jump {
            jumped_count += 1;
        }
        assert!(da.move_x.abs() >= cfg.strafe_speed_preserve_min - 1e-6);
    }
    assert!(any_diff_seed, "different seeds should diverge");
    assert!(jumped_count > 0, "grounded bot proposing jump should eventually jump");

    // 5. RNG determinism sanity.
    let mut r1 = SeededRng::new(0);
    let mut r2 = SeededRng::new(0);
    for _ in 0..16 {
        assert_eq!(r1.next_u64(), r2.next_u64());
    }
}

#[test]
fn measure_forward_pass_cost_for_48_128_64_14() {
    let w1 = vec![0.001f32; 128 * OBS_DIM];
    let b1 = vec![0.0f32; 128];
    let w2 = vec![0.001f32; 64 * 128];
    let b2 = vec![0.0f32; 64];
    let w3 = vec![0.001f32; ACT_DIM * 64];
    let b3 = vec![0.0f32; ACT_DIM];
    let net = PolicyNet::from_layers(
        WEIGHTS_SCHEMA_V1.to_string(),
        vec![
            DenseLayer::new(OBS_DIM, 128, w1, b1, Activation::Relu).unwrap(),
            DenseLayer::new(128, 64, w2, b2, Activation::Relu).unwrap(),
            DenseLayer::new(64, ACT_DIM, w3, b3, Activation::Identity).unwrap(),
        ],
        true,
    )
    .unwrap();
    assert_eq!(net.param_count(), 15_438);
    let obs = [0.25f32; OBS_DIM];
    let mut sink = 0.0f32;
    for _ in 0..200 {
        sink += net.forward(&obs)[0];
    }
    let iters = 5_000usize;
    let t0 = Instant::now();
    for _ in 0..iters {
        sink += net.forward(&obs)[0];
    }
    let elapsed = t0.elapsed();
    std::hint::black_box(sink);
    let avg_us = elapsed.as_secs_f64() * 1_000_000.0 / (iters as f64);
    eprintln!("kr-bots PolicyNet(48->128->64->14) params={} avg_us={avg_us:.2}", net.param_count());
    assert!(avg_us.is_finite());
}

#[test]
fn krbot_roundtrip_and_json_vs_krbot_exact_zero() {
    let mut rng: u64 = 0x1234_5678_9ABC_DEF0u64;
    let mut next_w = || -> f32 {
        rng ^= rng >> 12;
        rng ^= rng << 25;
        rng ^= rng >> 27;
        let v = rng.wrapping_mul(0x2545_F491_4F6C_DD1D);
        let u = (v >> 40) as f32 / ((1u32 << 24) as f32);
        (u * 2.0 - 1.0) * 0.1
    };
    let net = PolicyNet::from_layers(
        WEIGHTS_SCHEMA_V1.to_string(),
        vec![
            DenseLayer::new(
                OBS_DIM,
                kr_bots::KRBOT_HIDDEN1,
                (0..OBS_DIM * kr_bots::KRBOT_HIDDEN1).map(|_| next_w()).collect(),
                (0..kr_bots::KRBOT_HIDDEN1).map(|_| next_w()).collect(),
                Activation::Relu,
            )
            .unwrap(),
            DenseLayer::new(
                kr_bots::KRBOT_HIDDEN1,
                kr_bots::KRBOT_HIDDEN2,
                (0..kr_bots::KRBOT_HIDDEN1 * kr_bots::KRBOT_HIDDEN2).map(|_| next_w()).collect(),
                (0..kr_bots::KRBOT_HIDDEN2).map(|_| next_w()).collect(),
                Activation::Relu,
            )
            .unwrap(),
            DenseLayer::new(
                kr_bots::KRBOT_HIDDEN2,
                ACT_DIM,
                (0..kr_bots::KRBOT_HIDDEN2 * ACT_DIM).map(|_| next_w()).collect(),
                (0..ACT_DIM).map(|_| next_w()).collect(),
                Activation::Identity,
            )
            .unwrap(),
        ],
        true,
    )
    .unwrap();

    let krbot_bytes = net.to_krbot_bytes().expect("serialize KRBOT1");
    assert_eq!(krbot_bytes.len(), kr_bots::KRBOT_FILE_BYTES);
    assert_eq!(krbot_bytes.len(), 61_776);

    let from_krbot = PolicyNet::from_krbot_bytes(&krbot_bytes).expect("parse KRBOT1");
    let json_text = net.to_json_string();
    let from_json = PolicyNet::from_json_str(&json_text).expect("parse JSON");

    let obs: [f32; OBS_DIM] = std::array::from_fn(|i| (i as f32) * 0.07 - 1.5);
    let out_krbot = from_krbot.forward(&obs);
    let out_json = from_json.forward(&obs);
    let mut max_err = 0.0f32;
    for i in 0..ACT_DIM {
        max_err = max_err.max((out_krbot[i] - out_json[i]).abs());
    }
    eprintln!("json_vs_krbot_max_err={max_err:.3e}");
    assert_eq!(max_err, 0.0, "expected bit-exact 0.0 between JSON and KRBOT1");
}

#[test]
fn unrolled_and_batched_forward_exact_zero_vs_scalar() {
    let mut rng: u64 = 0xCAFE_BABE_DEAD_BEEFu64;
    let mut next_w = || -> f32 {
        rng ^= rng >> 12;
        rng ^= rng << 25;
        rng ^= rng >> 27;
        let v = rng.wrapping_mul(0x2545_F491_4F6C_DD1D);
        let u = (v >> 40) as f32 / ((1u32 << 24) as f32);
        (u * 2.0 - 1.0) * 0.15
    };
    let net = PolicyNet::from_layers(
        WEIGHTS_SCHEMA_V1.to_string(),
        vec![
            DenseLayer::new(
                OBS_DIM,
                kr_bots::KRBOT_HIDDEN1,
                (0..OBS_DIM * kr_bots::KRBOT_HIDDEN1).map(|_| next_w()).collect(),
                (0..kr_bots::KRBOT_HIDDEN1).map(|_| next_w()).collect(),
                Activation::Relu,
            )
            .unwrap(),
            DenseLayer::new(
                kr_bots::KRBOT_HIDDEN1,
                kr_bots::KRBOT_HIDDEN2,
                (0..kr_bots::KRBOT_HIDDEN1 * kr_bots::KRBOT_HIDDEN2).map(|_| next_w()).collect(),
                (0..kr_bots::KRBOT_HIDDEN2).map(|_| next_w()).collect(),
                Activation::Relu,
            )
            .unwrap(),
            DenseLayer::new(
                kr_bots::KRBOT_HIDDEN2,
                ACT_DIM,
                (0..kr_bots::KRBOT_HIDDEN2 * ACT_DIM).map(|_| next_w()).collect(),
                (0..ACT_DIM).map(|_| next_w()).collect(),
                Activation::Identity,
            )
            .unwrap(),
        ],
        true,
    )
    .unwrap();

    for &n in &[1usize, 3, 8, 16, 17, 64] {
        let obs_batch: Vec<[f32; OBS_DIM]> = (0..n)
            .map(|b| std::array::from_fn(|i| ((b * 13 + i * 7) as f32 * 0.03).sin()))
            .collect();
        let mut out_batch = vec![[0.0f32; ACT_DIM]; n];
        net.forward_batch(&obs_batch, &mut out_batch);

        let mut max_unrolled_err = 0.0f32;
        let mut max_batch_err = 0.0f32;
        for b in 0..n {
            let ref_out = net.forward_scalar(&obs_batch[b]);
            let fast_out = net.forward(&obs_batch[b]);
            for a in 0..ACT_DIM {
                max_unrolled_err = max_unrolled_err.max((fast_out[a] - ref_out[a]).abs());
                max_batch_err = max_batch_err.max((out_batch[b][a] - ref_out[a]).abs());
            }
        }
        assert_eq!(max_unrolled_err, 0.0, "N={n}: unrolled != scalar");
        assert_eq!(max_batch_err, 0.0, "N={n}: batch != scalar");
    }
    eprintln!("scalar_f32_max_err=0.000e+00 (unrolled and batch8 AVX2 exact across N=1,3,8,16,17,64)");
}

#[test]
fn nan_and_inf_sanitized_at_decode_and_humanizer_boundaries() {
    let mut raw = [f32::NAN; ACT_DIM];
    raw[0] = f32::NAN;
    raw[1] = f32::INFINITY;
    raw[5] = f32::NEG_INFINITY;
    raw[6] = f32::NAN;
    raw[8] = f32::NAN;
    let decoded = DecodedAction::from_raw(raw);
    assert_eq!(decoded.move_z, 0.0);
    assert_eq!(decoded.move_x, 1.0);
    assert_eq!(decoded.aim_dyaw, -1.0);
    assert_eq!(decoded.aim_dpitch, 0.0);
    assert_eq!(decoded.strafe_bias, 0.0);
    assert!(!decoded.jump && !decoded.crouch && !decoded.fire && !decoded.reload);

    let poisoned = DecodedAction {
        move_z: f32::NAN,
        move_x: f32::NAN,
        jump: true,
        crouch: true,
        fire: true,
        aim_dyaw: f32::NAN,
        aim_dpitch: f32::INFINITY,
        reload: true,
        strafe_bias: f32::NEG_INFINITY,
        raw,
    };
    let ctx = ActionContext {
        alive: true,
        on_ground: true,
        did_jump: false,
        can_slide: true,
        vel_y: 0.0,
        has_los: true,
        ammo_ratio: f32::NAN,
        horiz_speed: f32::NAN,
    };
    let mut st = HumanizerState::new(7);
    let d = apply_humanizer(&poisoned, &ctx, &HumanizerConfig::default(), &mut st, f32::NAN);
    assert!(d.move_z.is_finite());
    assert!(d.move_x.is_finite());
    assert!(d.aim_dyaw.is_finite());
    assert!(d.aim_dpitch.is_finite());
    assert!(d.strafe_bias.is_finite());
    assert!(!d.fire, "NaN ammo_ratio must never fire");
    assert!(!d.reload, "NaN ammo_ratio must never reload");
}

#[test]
fn weight_magnitude_cap_rejects_extreme_floats_at_load_time() {
    let mut bytes = Vec::with_capacity(kr_bots::KRBOT_FILE_BYTES);
    bytes.extend_from_slice(&kr_bots::KRBOT_MAGIC);
    for dim in [
        OBS_DIM as u32,
        kr_bots::KRBOT_HIDDEN1 as u32,
        kr_bots::KRBOT_HIDDEN2 as u32,
        ACT_DIM as u32,
    ] {
        bytes.extend_from_slice(&dim.to_le_bytes());
    }
    for i in 0..kr_bots::KRBOT_TOTAL_PARAMS {
        let v: f32 = if i == 42 { 1.0e20 } else { 0.01 };
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    let err = PolicyNet::from_krbot_bytes(&bytes).expect_err("1e20 weight must be rejected");
    assert!(err.contains("100"), "error should mention MAX_ABS_WEIGHT cap: {err}");

    let bad_w = vec![kr_bots::MAX_ABS_WEIGHT + 1.0; OBS_DIM * ACT_DIM];
    let bad_b = vec![0.0f32; ACT_DIM];
    assert!(DenseLayer::new(OBS_DIM, ACT_DIM, bad_w, bad_b, Activation::Identity).is_err());
}
