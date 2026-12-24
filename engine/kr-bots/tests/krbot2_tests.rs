//! Exact-parity tests for `KRBOT2` (`krunkbots-mlp-v2`) alongside `KRBOT1`.
//!
//! All weights constructed here are synthetic test-only fixtures (`is_fixture: true`),
//! never trained policies.

use kr_bots::krbot2::{
    Krbot2Policy, LoadedPolicy, KRBOT2_EMBED_PARAMS, KRBOT2_FILE_BYTES, KRBOT2_INPUT_DIM,
    KRBOT2_MODE_OBS_DIM, KRBOT2_NUM_MODES, KRBOT2_TOTAL_PARAMS,
};
use kr_bots::policy::{
    Activation, DenseLayer, PolicyNet, KRBOT_FILE_BYTES, KRBOT_HIDDEN1, KRBOT_HIDDEN2,
    WEIGHTS_SCHEMA_V1,
};
use kr_bots::{ACT_DIM, OBS_DIM};
use std::path::PathBuf;
use std::process::Command;

fn next_val(rng: &mut u64, scale: f32) -> f32 {
    *rng ^= *rng >> 12;
    *rng ^= *rng << 25;
    *rng ^= *rng >> 27;
    let v = rng.wrapping_mul(0x2545_F491_4F6C_DD1D);
    let u = (v >> 40) as f32 / ((1u32 << 24) as f32);
    (u * 2.0 - 1.0) * scale
}

fn make_fixture_krbot1(seed: u64) -> PolicyNet {
    let mut rng = seed;
    PolicyNet::from_layers(
        WEIGHTS_SCHEMA_V1.to_string(),
        vec![
            DenseLayer::new(
                OBS_DIM,
                KRBOT_HIDDEN1,
                (0..OBS_DIM * KRBOT_HIDDEN1).map(|_| next_val(&mut rng, 0.1)).collect(),
                (0..KRBOT_HIDDEN1).map(|_| next_val(&mut rng, 0.1)).collect(),
                Activation::Relu,
            )
            .unwrap(),
            DenseLayer::new(
                KRBOT_HIDDEN1,
                KRBOT_HIDDEN2,
                (0..KRBOT_HIDDEN1 * KRBOT_HIDDEN2).map(|_| next_val(&mut rng, 0.1)).collect(),
                (0..KRBOT_HIDDEN2).map(|_| next_val(&mut rng, 0.1)).collect(),
                Activation::Relu,
            )
            .unwrap(),
            DenseLayer::new(
                KRBOT_HIDDEN2,
                ACT_DIM,
                (0..KRBOT_HIDDEN2 * ACT_DIM).map(|_| next_val(&mut rng, 0.1)).collect(),
                (0..ACT_DIM).map(|_| next_val(&mut rng, 0.1)).collect(),
                Activation::Identity,
            )
            .unwrap(),
        ],
        true,
    )
    .unwrap()
}

fn make_fixture_krbot2(seed: u64) -> Krbot2Policy {
    let mut rng = seed;
    let emb = (0..KRBOT2_EMBED_PARAMS).map(|_| next_val(&mut rng, 0.2)).collect();
    let fc1 = DenseLayer::new(
        KRBOT2_INPUT_DIM,
        KRBOT_HIDDEN1,
        (0..KRBOT2_INPUT_DIM * KRBOT_HIDDEN1).map(|_| next_val(&mut rng, 0.1)).collect(),
        (0..KRBOT_HIDDEN1).map(|_| next_val(&mut rng, 0.1)).collect(),
        Activation::Relu,
    )
    .unwrap();
    let fc2 = DenseLayer::new(
        KRBOT_HIDDEN1,
        KRBOT_HIDDEN2,
        (0..KRBOT_HIDDEN1 * KRBOT_HIDDEN2).map(|_| next_val(&mut rng, 0.1)).collect(),
        (0..KRBOT_HIDDEN2).map(|_| next_val(&mut rng, 0.1)).collect(),
        Activation::Relu,
    )
    .unwrap();
    let fc3 = DenseLayer::new(
        KRBOT_HIDDEN2,
        ACT_DIM,
        (0..KRBOT_HIDDEN2 * ACT_DIM).map(|_| next_val(&mut rng, 0.1)).collect(),
        (0..ACT_DIM).map(|_| next_val(&mut rng, 0.1)).collect(),
        Activation::Identity,
    )
    .unwrap();
    Krbot2Policy::new(emb, fc1, fc2, fc3, true).unwrap()
}

#[test]
fn krbot2_sizes_roundtrip_and_auto_dispatch() {
    let v1 = make_fixture_krbot1(0x1111_2222_3333_4444);
    let v2 = make_fixture_krbot2(0x5555_6666_7777_8888);

    assert_eq!(KRBOT2_TOTAL_PARAMS, 18_814);
    assert_eq!(KRBOT2_FILE_BYTES, 75_292);
    assert_eq!(v2.param_count(), 18_814);

    let v1_bytes = v1.to_krbot_bytes().unwrap();
    let v2_bytes = v2.to_krbot_bytes();
    assert_eq!(v1_bytes.len(), KRBOT_FILE_BYTES);
    assert_eq!(v1_bytes.len(), 61_776);
    assert_eq!(v2_bytes.len(), 75_292);

    // Auto-dispatch reads KRBOT1 as V1 and KRBOT2 as V2 without confusion.
    let loaded_v1 = LoadedPolicy::from_krbot_bytes(&v1_bytes).unwrap();
    let loaded_v2 = LoadedPolicy::from_krbot_bytes(&v2_bytes).unwrap();
    let LoadedPolicy::V1(ref v1_rt) = loaded_v1 else {
        panic!("expected LoadedPolicy::V1");
    };
    let LoadedPolicy::V2(ref v2_rt) = loaded_v2 else {
        panic!("expected LoadedPolicy::V2");
    };
    assert_eq!(v1_rt.to_krbot_bytes().unwrap(), v1_bytes);
    assert_eq!(v2_rt.to_krbot_bytes(), v2_bytes);

    // JSON vs binary KRBOT2 exact zero.
    let v2_json = v2.to_json_string();
    let LoadedPolicy::V2(v2_from_json) = LoadedPolicy::from_json_str(&v2_json).unwrap() else {
        panic!("expected LoadedPolicy::V2 from JSON");
    };
    let core: [f32; OBS_DIM] = std::array::from_fn(|i| (i as f32 * 0.13).sin());
    let ctx: [f32; KRBOT2_MODE_OBS_DIM] = std::array::from_fn(|i| (i as f32 * 0.29).cos());
    let out_bin = v2_rt.forward(&core, &ctx, 7);
    let out_json = v2_from_json.forward(&core, &ctx, 7);
    let max_err = out_bin
        .iter()
        .zip(out_json.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f32, f32::max);
    assert_eq!(max_err, 0.0, "KRBOT2 JSON vs binary must be bit-exact 0.0");
    eprintln!("krbot2_json_vs_krbot_max_err={max_err:.3e} size={} params={}", v2_bytes.len(), v2.param_count());
}

#[test]
fn krbot2_warm_start_matches_krbot1_exact_zero_and_mode_fallback() {
    let v1 = make_fixture_krbot1(0xABCD_EF01_2345_6789);
    let v2 = Krbot2Policy::warm_start_from_krbot1(&v1).unwrap();

    let core: [f32; OBS_DIM] = std::array::from_fn(|i| (i as f32 * 0.17).cos());
    let ctx: [f32; KRBOT2_MODE_OBS_DIM] = std::array::from_fn(|i| (i as f32) * 0.25 - 1.5);
    let ref_v1 = v1.forward(&core);

    for &mid in &[0u32, 1, 17, 37, 99] {
        let out_v2 = v2.forward(&core, &ctx, mid);
        for a in 0..ACT_DIM {
            assert_eq!(
                out_v2[a], ref_v1[a],
                "warm-start KRBOT2 must match KRBOT1 bit-exact at mode_id={mid}, act={a}"
            );
        }
    }

    // Unknown mode_id >= 38 falls back to row 0 on non-zero embeddings too.
    let v2_rand = make_fixture_krbot2(0x9876_5432_10FE_DCBA);
    assert_eq!(
        v2_rand.forward(&core, &ctx, KRBOT2_NUM_MODES as u32 + 5),
        v2_rand.forward(&core, &ctx, 0)
    );

    // Warm-start mode_embed rows must be non-zero and pairwise distinct across all 38 modes
    // (breaks zero-gradient symmetry deadlock while step-0 output stays bit-exact vs KRBOT1).
    let d = kr_bots::KRBOT2_MODE_EMBED_DIM;
    for m in 0..KRBOT2_NUM_MODES {
        let row_m = &v2.mode_embed[m * d..(m + 1) * d];
        assert!(row_m.iter().all(|v| *v != 0.0), "mode {m} embed has zero entry");
        for m2 in (m + 1)..KRBOT2_NUM_MODES {
            let row_m2 = &v2.mode_embed[m2 * d..(m2 + 1) * d];
            assert_ne!(row_m, row_m2, "modes {m} and {m2} share identical warm-start embedding");
        }
    }
    eprintln!("krbot2_warm_start_vs_krbot1_max_err=0.000e+00 (distinct non-zero mode_embed)");
}

#[test]
fn krbot2_unrolled_and_batch8_avx2_exact_zero_vs_scalar() {
    let v2 = make_fixture_krbot2(0x0BAD_F00D_CAFE_BABE);
    for &n in &[1usize, 3, 8, 16, 17, 64] {
        let cores: Vec<[f32; OBS_DIM]> = (0..n)
            .map(|b| std::array::from_fn(|i| ((b * 11 + i * 5) as f32 * 0.04).sin()))
            .collect();
        let ctxs: Vec<[f32; KRBOT2_MODE_OBS_DIM]> = (0..n)
            .map(|b| std::array::from_fn(|i| ((b * 7 + i * 3) as f32 * 0.09).cos()))
            .collect();
        let mids: Vec<u32> = (0..n).map(|b| (b * 3) as u32 % 42).collect(); // includes fallback >=38
        let mut out_batch = vec![[0.0f32; ACT_DIM]; n];
        v2.forward_batch(&cores, &ctxs, &mids, &mut out_batch);

        for b in 0..n {
            let ref_out = v2.forward_scalar(&cores[b], &ctxs[b], mids[b]);
            let fast_out = v2.forward(&cores[b], &ctxs[b], mids[b]);
            for a in 0..ACT_DIM {
                assert_eq!(fast_out[a], ref_out[a], "N={n} b={b} a={a}: unrolled != scalar");
                assert_eq!(out_batch[b][a], ref_out[a], "N={n} b={b} a={a}: batch8 != scalar");
            }
        }
    }
    eprintln!("krbot2_scalar_f32_max_err=0.000e+00 (unrolled and batch8 AVX2 exact across N=1,3,8,16,17,64)");
}

#[test]
fn krbot2_python_f32_parity_exact_zero() {
    let v2 = make_fixture_krbot2(0x1357_2468_9BDF_0246);
    let core: [f32; OBS_DIM] = std::array::from_fn(|i| ((i * 19) % 17) as f32 * 0.125 - 1.0);
    let ctx: [f32; KRBOT2_MODE_OBS_DIM] = std::array::from_fn(|i| ((i * 7) % 11) as f32 * 0.1 - 0.5);
    let mode_id = 12u32;
    let rust_out = v2.forward(&core, &ctx, mode_id);

    let tmp_dir = PathBuf::from(std::env::var("CARGO_TARGET_DIR").unwrap_or_else(|_| "/home/dev/.cache/krunkbuild".into()));
    let _ = std::fs::create_dir_all(&tmp_dir);
    let w_path = tmp_dir.join("tmp_krbot2_parity_weights.json");
    let v_path = tmp_dir.join("tmp_krbot2_parity_vec.json");

    std::fs::write(&w_path, v2.to_json_string()).unwrap();
    let vec_json = format!(
        "{{\"fixture_only_not_trained\":true,\"mode_id\":{mode_id},\"core\":[{}],\"mode_ctx\":[{}],\"expected_output\":[{}]}}",
        core.iter().map(|v| format!("{v}")).collect::<Vec<_>>().join(","),
        ctx.iter().map(|v| format!("{v}")).collect::<Vec<_>>().join(","),
        rust_out.iter().map(|v| format!("{v}")).collect::<Vec<_>>().join(","),
    );
    std::fs::write(&v_path, vec_json).unwrap();

    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("python_krbot2_parity.py");
    let output = Command::new("python3")
        .arg(&script)
        .arg(&w_path)
        .arg(&v_path)
        .output()
        .expect("run python3 krbot2 parity check");

    let _ = std::fs::remove_file(&w_path);
    let _ = std::fs::remove_file(&v_path);

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    eprintln!("{stdout}");
    assert!(output.status.success(), "python krbot2 parity failed: {stderr}");
}

#[test]
fn krbot2_sanitizes_nan_core_and_tracks_unknown_mode_id() {
    let v2 = make_fixture_krbot2(0x4242_4242_4242_4242);
    let mut nan_core = [0.0f32; OBS_DIM];
    nan_core[0] = f32::NAN;
    nan_core[12] = f32::INFINITY;
    nan_core[27] = f32::NEG_INFINITY;
    let ctx = [f32::NAN; KRBOT2_MODE_OBS_DIM];

    // NaN / Inf in core and mode_ctx must yield finite outputs (RT-11).
    let out = v2.forward(&nan_core, &ctx, 5);
    assert!(out.iter().all(|v| v.is_finite()), "KRBOT2 leaked NaN/Inf: {out:?}");

    // Unknown mode_id >= 38 returns Err in checked_forward and increments counter in forward (RT-15).
    kr_bots::reset_unknown_mode_id_fallbacks();
    assert!(v2.checked_forward(&nan_core, &ctx, 38).is_err());
    assert!(v2.checked_forward(&nan_core, &ctx, 999).is_err());
    assert!(v2.checked_forward(&nan_core, &ctx, 37).is_ok());

    let before = kr_bots::unknown_mode_id_fallbacks();
    let _ = v2.forward(&nan_core, &ctx, 38);
    let _ = v2.forward(&nan_core, &ctx, 45);
    let after = kr_bots::unknown_mode_id_fallbacks();
    assert_eq!(after - before, 2, "expected unknown_mode_id_fallbacks to increment by 2");

    // Weight magnitude cap rejects extreme finite floats (e.g. 1e20) at load time.
    let mut bad_bytes = v2.to_krbot_bytes();
    let off = kr_bots::KRBOT2_HEADER_BYTES;
    bad_bytes[off..off + 4].copy_from_slice(&(1.0e20f32).to_le_bytes());
    let err = Krbot2Policy::from_krbot_bytes(&bad_bytes).expect_err("1e20 must be rejected");
    assert!(err.contains("100"), "error should mention MAX_ABS_WEIGHT cap: {err}");
}
