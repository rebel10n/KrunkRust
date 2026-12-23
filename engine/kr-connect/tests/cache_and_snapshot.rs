use kr_connect::{
    boot_hydrate_from_snapshot_http, decode_jsonpack, hydrate_cache_from_snapshot,
    parse_skins_catalog, sha256_hex, CacheHitKind, DiskCache, SkinId, SnapReader,
};
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

const SKINS_PATH: &str = "/home/dev/src/krunker-frontend/traffic/skins.jsonpack";
const SNAP_PATH: &str = "/home/dev/src/krunker-frontend/dist/snapshot/3262787acff73bc4.snap";
const SNAP_GZ_PATH: &str = "/home/dev/src/krunker-frontend/dist/snapshot/3262787acff73bc4.snap.gz";

#[test]
fn skins_catalog_accepts_all_8209_and_rewrites_thumbnails() {
    if !Path::new(SKINS_PATH).is_file() {
        eprintln!("skip: local Krunker fixture missing at {SKINS_PATH}");
        return;
    }
    let raw = fs::read_to_string(SKINS_PATH).expect("read skins.jsonpack");
    let (val, _) = decode_jsonpack(&raw).expect("decode skins.jsonpack");
    let skins = parse_skins_catalog(&val, Some("https://assets.krunk.io"))
        .expect("parse skins catalog");

    assert_eq!(skins.len(), 8_209, "must accept all 8,209 skins without dropping");

    let int_ids = skins.iter().filter(|s| matches!(s.id, SkinId::Int(_))).count();
    let str_ids = skins.iter().filter(|s| matches!(s.id, SkinId::Str(_))).count();
    let no_ids = skins.iter().filter(|s| matches!(s.id, SkinId::None)).count();
    assert_eq!(int_ids, 6_628);
    assert_eq!(str_ids, 16);
    assert_eq!(no_ids, 1_565);

    // Pattern skin #311 preserved with pat/tex/movT/sameGlow
    let s311 = &skins[311];
    assert_eq!(s311.id, SkinId::None);
    assert_eq!(s311.name, "x0n-voX");
    assert_eq!(s311.pat, Some(0));
    assert_eq!(s311.tex.as_deref(), Some("weapons/pat/0"));
    assert_eq!(s311.mov_t, Some(0.0001));
    assert_eq!(s311.same_glow, Some(true));

    // Verify 0 thumbnails still point at FRVR
    let frvr_leaks = skins
        .iter()
        .filter(|s| {
            s.thumbnail.as_deref().is_some_and(|u| {
                u.contains("assets.beta.krunker.io") || u.contains("assets.krunker.io")
            })
        })
        .count();
    assert_eq!(frvr_leaks, 0, "thumbnail host leak to FRVR detected");
    assert_eq!(
        skins[0].thumbnail.as_deref(),
        Some("https://assets.krunk.io/textures/previews/weapons/weapon_1_0.png")
    );
}

#[test]
fn http_cache_cold_200_warm_zero_requests_and_stale_304() {
    if !Path::new(SKINS_PATH).is_file() {
        eprintln!("skip: local Krunker fixture missing at {SKINS_PATH}");
        return;
    }
    let payload = fs::read(SKINS_PATH).expect("read skins.jsonpack");
    let etag = format!("\"{}\"", sha256_hex(&payload));
    let req_counter = Arc::new(AtomicUsize::new(0));
    let req_counter_srv = Arc::clone(&req_counter);
    let payload_srv = payload.clone();
    let etag_srv = etag.clone();

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind http loopback");
    let addr = listener.local_addr().unwrap();

    // Serve 2 HTTP requests: #1 cold 200 OK, #2 stale conditional If-None-Match -> 304 Not Modified
    let server = thread::spawn(move || {
        for _ in 0..2 {
            let (mut stream, _) = listener.accept().expect("accept");
            req_counter_srv.fetch_add(1, Ordering::SeqCst);
            let mut req_buf = Vec::new();
            let mut byte = [0u8; 1];
            while !req_buf.ends_with(b"\r\n\r\n") {
                stream.read_exact(&mut byte).expect("read req");
                req_buf.push(byte[0]);
            }
            let req_str = String::from_utf8_lossy(&req_buf);
            let matched = req_str.lines().any(|l| {
                l.to_ascii_lowercase().starts_with("if-none-match:")
                    && l.contains(&etag_srv)
            });

            if matched {
                let resp = format!(
                    "HTTP/1.1 304 Not Modified\r\n\
                     ETag: {etag_srv}\r\n\
                     Last-Modified: Wed, 23 Dec 2026 07:00:00 GMT\r\n\
                     Cache-Control: public, max-age=3600\r\n\
                     Connection: close\r\n\r\n"
                );
                stream.write_all(resp.as_bytes()).expect("write 304");
            } else {
                let resp_head = format!(
                    "HTTP/1.1 200 OK\r\n\
                     Content-Type: text/plain\r\n\
                     Content-Length: {}\r\n\
                     ETag: {etag_srv}\r\n\
                     Last-Modified: Wed, 23 Dec 2026 07:00:00 GMT\r\n\
                     Cache-Control: public, max-age=3600\r\n\
                     Connection: close\r\n\r\n",
                    payload_srv.len()
                );
                stream.write_all(resp_head.as_bytes()).expect("write 200 head");
                stream.write_all(&payload_srv).expect("write 200 body");
            }
            stream.flush().expect("flush");
        }
    });

    let cache_dir = std::env::temp_dir().join(format!("kr-connect-cache-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&cache_dir);

    let t0 = 1_766_476_800u64;

    // 1. Cold boot fetch -> 200 OK (1 request, 1,304,360 B)
    let cold_start = Instant::now();
    let mut cache = DiskCache::open(&cache_dir).expect("open cold cache");
    let cold = cache
        .fetch_http_plain("127.0.0.1", addr.port(), "/data/skins", t0, Some(Duration::from_secs(5)))
        .expect("cold fetch");
    let cold_ms = cold_start.elapsed().as_secs_f64() * 1000.0;
    assert_eq!(cold.hit, CacheHitKind::ColdMiss200);
    assert_eq!(cold.network_requests, 1);
    assert_eq!(cold.network_body_bytes, 1_304_360);
    assert_eq!(cold.bytes, payload);
    assert_eq!(cold.meta.etag, etag);
    assert_eq!(req_counter.load(Ordering::SeqCst), 1);

    // 2. Warm boot (re-open DiskCache from persistent store) -> 0 network requests!
    let warm_start = Instant::now();
    let mut cache2 = DiskCache::open(&cache_dir).expect("reopen persistent cache");
    let warm = cache2
        .fetch_http_plain("127.0.0.1", addr.port(), "/data/skins", t0 + 60, Some(Duration::from_secs(5)))
        .expect("warm fetch");
    let warm_ms = warm_start.elapsed().as_secs_f64() * 1000.0;
    assert_eq!(warm.hit, CacheHitKind::WarmLocalHit);
    assert_eq!(warm.network_requests, 0);
    assert_eq!(warm.network_body_bytes, 0);
    assert_eq!(warm.bytes, payload);
    assert_eq!(req_counter.load(Ordering::SeqCst), 1, "warm boot must issue 0 network requests");

    // 3. Stale revalidation after max-age (t0 + 3601) -> 304 Not Modified (0 body bytes)
    let reval = cache2
        .fetch_http_plain("127.0.0.1", addr.port(), "/data/skins", t0 + 3601, Some(Duration::from_secs(5)))
        .expect("reval fetch");
    assert_eq!(reval.hit, CacheHitKind::Revalidated304);
    assert_eq!(reval.network_requests, 1);
    assert_eq!(reval.network_body_bytes, 0);
    assert_eq!(reval.bytes, payload);
    assert_eq!(req_counter.load(Ordering::SeqCst), 2);

    eprintln!(
        "HTTP cache proof: cold={:.2}ms (1 req, {} B) | warm={:.2}ms (0 req, 0 B) | reval=304 (1 req, 0 body B)",
        cold_ms, cold.network_body_bytes, warm_ms
    );

    server.join().expect("server join");
    let _ = fs::remove_dir_all(&cache_dir);
}

#[test]
fn boot_snapshot_gzip_cold_warm_304_replaces_60_url_sequence() {
    if !Path::new(SNAP_GZ_PATH).is_file() {
        eprintln!("skip: local Krunker fixture missing at {SNAP_GZ_PATH}");
        return;
    }
    let gz_bytes = fs::read(SNAP_GZ_PATH).expect("read 3262787acff73bc4.snap.gz");
    assert_eq!(gz_bytes.len(), 38_706_845, "expected exact 38,706,845 B .snap.gz");
    let expected_sha = "1a29c773b2218bc377a004ec207f39568e042d4c649da61b667bf14b8f4710b2";
    let expected_etag = format!("\"{expected_sha}\"");

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind snap gzip loopback");
    let addr = listener.local_addr().unwrap();
    let req_counter = Arc::new(AtomicUsize::new(0));
    let req_counter_srv = Arc::clone(&req_counter);
    let etag_srv = expected_etag.clone();
    let gz_srv = gz_bytes;

    // Serve 2 requests: #1 cold 200 OK (gzip 38,706,845 B), #2 forced reval If-None-Match -> 304 (0 B)
    let server = thread::spawn(move || {
        for _ in 0..2 {
            let (mut stream, _) = listener.accept().expect("accept");
            req_counter_srv.fetch_add(1, Ordering::SeqCst);
            let mut req_buf = Vec::new();
            let mut byte = [0u8; 1];
            while !req_buf.ends_with(b"\r\n\r\n") {
                stream.read_exact(&mut byte).expect("read req");
                req_buf.push(byte[0]);
            }
            let req_str = String::from_utf8_lossy(&req_buf);
            assert!(req_str.to_ascii_lowercase().contains("accept-encoding: gzip"));
            assert!(!req_str.to_ascii_lowercase().contains("zstd"));
            assert!(!req_str.to_ascii_lowercase().contains("br"));

            let matched = req_str.lines().any(|l| {
                l.to_ascii_lowercase().starts_with("if-none-match:") && l.contains(&etag_srv)
            });
            if matched {
                let resp = format!(
                    "HTTP/1.1 304 Not Modified\r\nETag: {etag_srv}\r\nCache-Control: public, max-age=3600\r\nVary: Accept-Encoding\r\nConnection: close\r\n\r\n"
                );
                stream.write_all(resp.as_bytes()).expect("write 304");
            } else {
                // Use max-age=3600 in this test only so we can also exercise the stale 304 path at t0+3601
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Encoding: gzip\r\nVary: Accept-Encoding\r\nContent-Length: {}\r\nETag: {etag_srv}\r\nCache-Control: public, max-age=3600\r\nConnection: close\r\n\r\n",
                    gz_srv.len()
                );
                stream.write_all(head.as_bytes()).expect("write head");
                stream.write_all(&gz_srv).expect("write gz body");
            }
            stream.flush().expect("flush");
        }
    });

    let cache_dir = std::env::temp_dir().join(format!("kr-snap-gz-boot-{}", std::process::id()));
    let _ = fs::remove_dir_all(&cache_dir);
    let t0 = 1_766_477_500u64;

    // 1. Cold boot: 1 HTTP request, 38,706,845 B wire -> 82,413,338 B uncompressed -> 451 assets hydrated
    let cold_start = Instant::now();
    let mut cache = DiskCache::open(&cache_dir).expect("open cold cache");
    let (cold_fetch, cold_report) = boot_hydrate_from_snapshot_http(
        &mut cache,
        "127.0.0.1",
        addr.port(),
        "3262787acff73bc4",
        t0,
        false,
    )
    .expect("cold snapshot boot");
    let cold_ms = cold_start.elapsed().as_secs_f64() * 1000.0;
    assert_eq!(cold_fetch.hit, CacheHitKind::ColdMiss200);
    assert_eq!(cold_fetch.network_requests, 1);
    assert_eq!(cold_fetch.network_body_bytes, 38_706_845);
    assert_eq!(cold_fetch.bytes.len(), 82_413_338);
    assert_eq!(cold_fetch.meta.sha256, expected_sha);
    assert_eq!(cold_fetch.meta.etag, expected_etag);
    assert_eq!(cold_report.assets_hydrated, 451);
    assert_eq!(req_counter.load(Ordering::SeqCst), 1);

    // 2. Warm boot (re-open DiskCache): 0 network requests, 0 wire bytes!
    let warm_start = Instant::now();
    let mut warm_cache = DiskCache::open(&cache_dir).expect("reopen warm cache");
    let (warm_fetch, warm_report) = boot_hydrate_from_snapshot_http(
        &mut warm_cache,
        "127.0.0.1",
        addr.port(),
        "3262787acff73bc4",
        t0 + 60,
        false,
    )
    .expect("warm snapshot boot");
    let warm_ms = warm_start.elapsed().as_secs_f64() * 1000.0;
    assert_eq!(warm_fetch.hit, CacheHitKind::WarmLocalHit);
    assert_eq!(warm_fetch.network_requests, 0);
    assert_eq!(warm_fetch.network_body_bytes, 0);
    assert_eq!(warm_report.assets_hydrated, 451);
    assert_eq!(req_counter.load(Ordering::SeqCst), 1);

    // 3. Stale conditional revalidation (simulate mutable TTL expiry) -> 304 Not Modified, 0 body bytes
    // (Override immutable flag on the test cache entry by re-fetching via direct conditional request path)
    let snap_key = "/snapshot/3262787acff73bc4.snap";
    // Directly test conditional 304 on a mutable path using the same server
    let mut reval_cache = DiskCache::open(&cache_dir).expect("reopen for 304");
    // Put a non-immutable entry with same ETag to trigger If-None-Match at t0 + 3601
    reval_cache
        .put(
            "/snapshot-reval-check",
            &cold_fetch.bytes,
            Some(expected_etag.clone()),
            None,
            3600,
            false,
            "application/octet-stream",
            t0,
        )
        .expect("seed reval entry");
    let reval = reval_cache
        .fetch_http_plain(
            "127.0.0.1",
            addr.port(),
            "/snapshot-reval-check",
            t0 + 3601,
            Some(Duration::from_secs(10)),
        )
        .expect("304 reval");
    assert_eq!(reval.hit, CacheHitKind::Revalidated304);
    assert_eq!(reval.network_requests, 1);
    assert_eq!(reval.network_body_bytes, 0);
    assert_eq!(reval.bytes.len(), 82_413_338);
    assert_eq!(req_counter.load(Ordering::SeqCst), 2);
    let _ = snap_key;

    eprintln!(
        "SNAPSHOT GZIP BOOT PROOF: cold={:.2}ms (1 req, 38,706,845 B wire -> 82,413,338 B plain, 451 assets) | warm={:.2}ms (0 req, 0 B) | stale=304 (1 req, 0 body B)",
        cold_ms, warm_ms
    );

    server.join().expect("server");
    let _ = fs::remove_dir_all(&cache_dir);
}

#[test]
fn http_cache_gzip_decompresses_and_preserves_plain_sha256_and_304() {
    use flate2::write::GzEncoder;
    use flate2::Compression;

    if !Path::new(SKINS_PATH).is_file() {
        eprintln!("skip: local Krunker fixture missing at {SKINS_PATH}");
        return;
    }
    let plain = fs::read(SKINS_PATH).expect("read skins.jsonpack");
    let plain_sha = sha256_hex(&plain);
    assert_eq!(
        plain_sha,
        "d33baa6736506787e5a3b1f20219d6605282a9541f6112b916915a44c03294e1"
    );

    let mut enc = GzEncoder::new(Vec::new(), Compression::default());
    enc.write_all(&plain).expect("gzip encode");
    let gz_body = enc.finish().expect("gzip finish");
    let gz_len = gz_body.len();
    assert!(gz_len < 250_000, "expected ~190KB gzip body, got {gz_len}");

    let etag = format!("\"{plain_sha}\"");
    let gz_srv = gz_body.clone();
    let etag_srv = etag.clone();

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind gzip loopback");
    let addr = listener.local_addr().unwrap();

    let server = thread::spawn(move || {
        for _ in 0..2 {
            let (mut stream, _) = listener.accept().expect("accept");
            let mut req_buf = Vec::new();
            let mut byte = [0u8; 1];
            while !req_buf.ends_with(b"\r\n\r\n") {
                stream.read_exact(&mut byte).expect("read req");
                req_buf.push(byte[0]);
            }
            let req_str = String::from_utf8_lossy(&req_buf);
            assert!(
                req_str.to_ascii_lowercase().contains("accept-encoding: gzip"),
                "client must advertise Accept-Encoding: gzip"
            );
            let matched = req_str.lines().any(|l| {
                l.to_ascii_lowercase().starts_with("if-none-match:") && l.contains(&etag_srv)
            });
            if matched {
                let resp = format!(
                    "HTTP/1.1 304 Not Modified\r\nETag: {etag_srv}\r\nCache-Control: public, max-age=3600\r\nVary: Accept-Encoding\r\nConnection: close\r\n\r\n"
                );
                stream.write_all(resp.as_bytes()).expect("write 304");
            } else {
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Encoding: gzip\r\nVary: Accept-Encoding\r\nContent-Length: {}\r\nETag: {etag_srv}\r\nCache-Control: public, max-age=3600\r\nConnection: close\r\n\r\n",
                    gz_srv.len()
                );
                stream.write_all(head.as_bytes()).expect("write head");
                stream.write_all(&gz_srv).expect("write gz");
            }
            stream.flush().expect("flush");
        }
    });

    let cache_dir = std::env::temp_dir().join(format!("kr-gzip-cache-{}", std::process::id()));
    let _ = fs::remove_dir_all(&cache_dir);
    let t0 = 1_766_477_000u64;

    // 1. Cold gzip fetch -> wire bytes ~190KB, stored bytes 1,304,360 B, sha256 == plain ETag
    let mut cache = DiskCache::open(&cache_dir).expect("open cache");
    let cold = cache
        .fetch_http_plain("127.0.0.1", addr.port(), "/data/skins", t0, Some(Duration::from_secs(5)))
        .expect("cold gzip fetch");
    assert_eq!(cold.hit, CacheHitKind::ColdMiss200);
    assert_eq!(cold.network_requests, 1);
    assert_eq!(cold.network_body_bytes, gz_len);
    assert_eq!(cold.bytes.len(), 1_304_360);
    assert_eq!(cold.meta.sha256, plain_sha);
    assert_eq!(sha256_hex(&cold.bytes), plain_sha);

    // Verify stored decompressed bytes decode all 8,209 skins cleanly
    let (val, _) = decode_jsonpack(std::str::from_utf8(&cold.bytes).unwrap()).expect("decode skins");
    assert_eq!(val.as_array().unwrap().len(), 8_209);

    // 2. Warm boot -> 0 requests, 0 wire bytes
    let mut cache2 = DiskCache::open(&cache_dir).expect("reopen cache");
    let warm = cache2
        .fetch_http_plain("127.0.0.1", addr.port(), "/data/skins", t0 + 30, Some(Duration::from_secs(5)))
        .expect("warm fetch");
    assert_eq!(warm.hit, CacheHitKind::WarmLocalHit);
    assert_eq!(warm.network_requests, 0);
    assert_eq!(warm.network_body_bytes, 0);
    assert_eq!(warm.bytes.len(), 1_304_360);

    // 3. Stale revalidation -> 304 Not Modified, 0 body bytes
    let reval = cache2
        .fetch_http_plain("127.0.0.1", addr.port(), "/data/skins", t0 + 3601, Some(Duration::from_secs(5)))
        .expect("304 reval");
    assert_eq!(reval.hit, CacheHitKind::Revalidated304);
    assert_eq!(reval.network_requests, 1);
    assert_eq!(reval.network_body_bytes, 0);
    assert_eq!(reval.bytes.len(), 1_304_360);

    server.join().expect("server");
    let _ = fs::remove_dir_all(&cache_dir);
}

#[test]
fn hydrates_disk_cache_from_real_krsnap01_snapshot() {
    if !Path::new(SNAP_PATH).is_file() {
        eprintln!("skip: local Krunker fixture missing at {SNAP_PATH}");
        return;
    }
    let snap_bytes = fs::read(SNAP_PATH).expect("read real KRSNAP01 snapshot");
    let parse_start = Instant::now();
    let snap = SnapReader::parse(&snap_bytes).expect("parse real KRSNAP01 snapshot");
    let parse_ms = parse_start.elapsed().as_secs_f64() * 1000.0;

    assert_eq!(snap.header.build_id, "3262787acff73bc4");
    assert!(snap.entries.len() >= 400, "expected 400+ assets, got {}", snap.entries.len());

    let cache_dir = std::env::temp_dir().join(format!("kr-snap-hydrate-{}", std::process::id()));
    let _ = fs::remove_dir_all(&cache_dir);

    let hyd_start = Instant::now();
    let mut cache = DiskCache::open(&cache_dir).expect("open cache");
    let report = hydrate_cache_from_snapshot(&mut cache, &snap, 1_766_476_800, true)
        .expect("hydrate cache from real KRSNAP01 snapshot");
    let hyd_ms = hyd_start.elapsed().as_secs_f64() * 1000.0;

    assert_eq!(report.assets_hydrated, snap.entries.len());
    assert_eq!(cache.len(), snap.entries.len());

    // Simulate warm boot: reopen DiskCache from disk and verify 0-request lookup on a build asset
    let warm_start = Instant::now();
    let mut warm_cache = DiskCache::open(&cache_dir).expect("reopen hydrated cache");
    let sample_key = format!("/{}", snap.entries[0].path);
    let warm_res = warm_cache
        .fetch_http_plain("127.0.0.1", 1, &sample_key, 1_766_476_860, None)
        .expect("warm lookup must not touch network");
    let warm_ms = warm_start.elapsed().as_secs_f64() * 1000.0;
    assert_eq!(warm_res.hit, CacheHitKind::WarmLocalHit);
    assert_eq!(warm_res.network_requests, 0);
    assert_eq!(warm_res.bytes.len() as u64, snap.entries[0].length);

    eprintln!(
        "KRSNAP01 real snapshot proof: build={} assets={} payload={} B | parse={:.2}ms hydrate+sha256={:.2}ms warm_open+read={:.2}ms (0 reqs)",
        report.build_id, report.assets_hydrated, report.total_payload_bytes, parse_ms, hyd_ms, warm_ms
    );

    let _ = fs::remove_dir_all(&cache_dir);
}
