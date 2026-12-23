//! Non-blocking asynchronous asset streaming queue and per-frame upload budgeting.
//!
//! Native targets (`x86_64`, `aarch64`, etc.) drain prioritized fetch closures on a bounded
//! background worker thread pool so disk reads, HTTP downloads, and decompression never stall
//! the render thread.
//!
//! `wasm32` targets use the same deduplicated priority queue and ready-buffer budgeting without
//! spawning OS threads: callers either drive cooperative steps or push external JS `fetch()` /
//! Web Worker completions via [`AsyncAssetLoader::complete_external`].

use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, HashMap};
use std::sync::{Arc, Mutex};

#[cfg(not(target_arch = "wasm32"))]
use std::sync::Condvar;
#[cfg(not(target_arch = "wasm32"))]
use std::thread::{self, JoinHandle};

/// Default maximum number of ready assets uploaded in a single frame.
pub const DEFAULT_FRAME_MAX_ITEMS: usize = 4;

/// Default maximum total payload size (512 KiB) uploaded in a single frame.
pub const DEFAULT_FRAME_MAX_BYTES: usize = 512 * 1024;

/// Scheduling priority for asynchronous asset requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AssetPriority {
    Background = 0,
    Normal = 1,
    High = 2,
    Critical = 3,
}

/// Asset category used to namespace deduplicated keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AssetKind {
    MapJson,
    Texture,
    Model,
    Audio,
    Skin,
    Raw,
}

/// Deduplicated identifier for an asynchronous asset.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AssetKey {
    pub kind: AssetKind,
    pub id: String,
}

impl AssetKey {
    pub fn new(kind: AssetKind, id: impl Into<String>) -> Self {
        Self {
            kind,
            id: id.into(),
        }
    }
}

/// Lifecycle state of an asset tracked by [`AsyncAssetLoader`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssetState {
    Pending,
    Loading,
    Ready(Arc<[u8]>),
    Failed(String),
}

/// Completed asset drained from the ready queue for per-frame GPU/engine upload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadyAsset {
    pub key: AssetKey,
    pub priority: AssetPriority,
    pub result: Result<Arc<[u8]>, String>,
}

impl ReadyAsset {
    pub fn is_ok(&self) -> bool {
        self.result.is_ok()
    }

    pub fn bytes(&self) -> Option<&Arc<[u8]>> {
        self.result.as_ref().ok()
    }

    pub fn byte_len(&self) -> usize {
        self.result.as_ref().map(|b| b.len()).unwrap_or(0)
    }
}

/// Point-in-time counters for [`AsyncAssetLoader`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AsyncLoaderStats {
    pub queued: usize,
    pub in_flight: usize,
    pub ready_pending: usize,
    pub cached_entries: usize,
    pub cached_bytes: usize,
    pub total_loads: u64,
    pub cache_hits: u64,
    pub stalled_frames_avoided: u64,
}

type AssetFetcher = Box<dyn FnOnce(&AssetKey) -> Result<Vec<u8>, String> + Send + 'static>;

struct PendingJob {
    priority: AssetPriority,
    seq: u64,
    key: AssetKey,
    fetcher: AssetFetcher,
}

impl PartialEq for PendingJob {
    fn eq(&self, other: &Self) -> bool {
        self.priority == other.priority && self.seq == other.seq
    }
}

impl Eq for PendingJob {}

impl PartialOrd for PendingJob {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PendingJob {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.priority, Reverse(self.seq)).cmp(&(other.priority, Reverse(other.seq)))
    }
}

struct ReadyEntry {
    priority: AssetPriority,
    seq: u64,
    asset: ReadyAsset,
}

impl PartialEq for ReadyEntry {
    fn eq(&self, other: &Self) -> bool {
        self.priority == other.priority && self.seq == other.seq
    }
}

impl Eq for ReadyEntry {}

impl PartialOrd for ReadyEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ReadyEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.priority, Reverse(self.seq)).cmp(&(other.priority, Reverse(other.seq)))
    }
}

struct LoaderInner {
    entries: HashMap<AssetKey, AssetState>,
    pending_queue: BinaryHeap<PendingJob>,
    ready_queue: BinaryHeap<ReadyEntry>,
    next_seq: u64,
    in_flight: usize,
    cached_entries: usize,
    cached_bytes: usize,
    total_loads: u64,
    cache_hits: u64,
    stalled_frames_avoided: u64,
    #[cfg(not(target_arch = "wasm32"))]
    shutdown: bool,
}

impl LoaderInner {
    fn new() -> Self {
        Self {
            entries: HashMap::new(),
            pending_queue: BinaryHeap::new(),
            ready_queue: BinaryHeap::new(),
            next_seq: 0,
            in_flight: 0,
            cached_entries: 0,
            cached_bytes: 0,
            total_loads: 0,
            cache_hits: 0,
            stalled_frames_avoided: 0,
            #[cfg(not(target_arch = "wasm32"))]
            shutdown: false,
        }
    }

    fn alloc_seq(&mut self) -> u64 {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.wrapping_add(1);
        seq
    }

    fn record_completion(
        &mut self,
        key: AssetKey,
        priority: AssetPriority,
        seq: u64,
        result: Result<Vec<u8>, String>,
    ) {
        self.total_loads += 1;
        let ready_result = match result {
            Ok(bytes) => {
                let arc: Arc<[u8]> = Arc::from(bytes.into_boxed_slice());
                let new_len = arc.len();
                match self
                    .entries
                    .insert(key.clone(), AssetState::Ready(Arc::clone(&arc)))
                {
                    Some(AssetState::Ready(old)) => {
                        self.cached_bytes = self.cached_bytes.saturating_sub(old.len());
                    }
                    _ => {
                        self.cached_entries += 1;
                    }
                }
                self.cached_bytes += new_len;
                Ok(arc)
            }
            Err(err) => {
                if let Some(AssetState::Ready(old)) = self
                    .entries
                    .insert(key.clone(), AssetState::Failed(err.clone()))
                {
                    self.cached_bytes = self.cached_bytes.saturating_sub(old.len());
                    self.cached_entries = self.cached_entries.saturating_sub(1);
                }
                Err(err)
            }
        };

        self.ready_queue.push(ReadyEntry {
            priority,
            seq,
            asset: ReadyAsset {
                key,
                priority,
                result: ready_result,
            },
        });
    }
}

struct SharedState {
    inner: Mutex<LoaderInner>,
    #[cfg(not(target_arch = "wasm32"))]
    condvar: Condvar,
}

/// Non-blocking asynchronous asset loader with priority scheduling, deduplication,
/// in-memory caching, and per-frame upload budgeting.
pub struct AsyncAssetLoader {
    shared: Arc<SharedState>,
    #[cfg(not(target_arch = "wasm32"))]
    workers: Vec<JoinHandle<()>>,
}

impl Default for AsyncAssetLoader {
    fn default() -> Self {
        Self::new()
    }
}

impl AsyncAssetLoader {
    /// Create a loader with the default background worker pool size (2-4 threads on native,
    /// cooperative single-threaded queue on `wasm32`).
    pub fn new() -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        let workers = thread::available_parallelism()
            .map(|n| n.get().clamp(2, 4))
            .unwrap_or(2);
        #[cfg(target_arch = "wasm32")]
        let workers = 0;
        Self::with_workers(workers)
    }

    /// Create a loader with an explicit background worker count.
    ///
    /// On `wasm32`, `worker_count` is ignored and no OS threads are spawned.
    /// On native, passing `0` runs in cooperative mode (useful for deterministic unit tests).
    pub fn with_workers(worker_count: usize) -> Self {
        let shared = Arc::new(SharedState {
            inner: Mutex::new(LoaderInner::new()),
            #[cfg(not(target_arch = "wasm32"))]
            condvar: Condvar::new(),
        });

        #[cfg(not(target_arch = "wasm32"))]
        let workers = {
            let count = worker_count.min(8);
            let mut handles = Vec::with_capacity(count);
            for idx in 0..count {
                let worker_shared = Arc::clone(&shared);
                let handle = thread::Builder::new()
                    .name(format!("kr-asset-worker-{idx}"))
                    .spawn(move || worker_loop(worker_shared))
                    .expect("failed to spawn kr-assets background worker thread");
                handles.push(handle);
            }
            handles
        };

        #[cfg(target_arch = "wasm32")]
        let _ = worker_count;

        Self {
            shared,
            #[cfg(not(target_arch = "wasm32"))]
            workers,
        }
    }

    /// Request an asset without blocking the caller thread.
    ///
    /// - If the asset is already cached, returns [`AssetState::Ready`] immediately and increments
    ///   `cache_hits`.
    /// - If a load for `key` is already `Pending` or `Loading`, returns that state without
    ///   enqueueing a duplicate request.
    /// - If the key was never requested or previously [`AssetState::Failed`], enqueues a new
    ///   prioritized job and returns [`AssetState::Pending`].
    pub fn request<F>(&self, key: AssetKey, priority: AssetPriority, fetcher: F) -> AssetState
    where
        F: FnOnce(&AssetKey) -> Result<Vec<u8>, String> + Send + 'static,
    {
        let mut inner = self
            .shared
            .inner
            .lock()
            .unwrap_or_else(|e| e.into_inner());

        match inner.entries.get(&key) {
            Some(AssetState::Ready(bytes)) => {
                let out = Arc::clone(bytes);
                inner.cache_hits += 1;
                return AssetState::Ready(out);
            }
            Some(AssetState::Pending) => return AssetState::Pending,
            Some(AssetState::Loading) => return AssetState::Loading,
            Some(AssetState::Failed(_)) | None => {}
        }

        let seq = inner.alloc_seq();
        inner.entries.insert(key.clone(), AssetState::Pending);
        inner.pending_queue.push(PendingJob {
            priority,
            seq,
            key,
            fetcher: Box::new(fetcher),
        });

        #[cfg(not(target_arch = "wasm32"))]
        self.shared.condvar.notify_one();

        AssetState::Pending
    }

    /// Inspect the current tracked state for `key`.
    pub fn state(&self, key: &AssetKey) -> Option<AssetState> {
        let inner = self
            .shared
            .inner
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        inner.entries.get(key).cloned()
    }

    /// Return cached bytes if `key` is already [`AssetState::Ready`], incrementing `cache_hits`.
    pub fn get_cached(&self, key: &AssetKey) -> Option<Arc<[u8]>> {
        let mut inner = self
            .shared
            .inner
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if let Some(AssetState::Ready(bytes)) = inner.entries.get(key) {
            let out = Arc::clone(bytes);
            inner.cache_hits += 1;
            return Some(out);
        }
        None
    }

    /// Pop the next highest-priority pending request key and transition it to `Loading`.
    ///
    /// Intended for `wasm32` hosts (or custom external schedulers) that dispatch `fetch()` or
    /// Web Worker jobs and report results via [`Self::complete_external`].
    pub fn take_next_pending_key(&self) -> Option<(AssetKey, AssetPriority)> {
        let mut inner = self
            .shared
            .inner
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        while let Some(job) = inner.pending_queue.pop() {
            if matches!(inner.entries.get(&job.key), Some(AssetState::Pending)) {
                inner.entries.insert(job.key.clone(), AssetState::Loading);
                inner.in_flight += 1;
                return Some((job.key, job.priority));
            }
        }
        None
    }

    /// Feed an externally completed load (such as a `wasm32` JS `fetch()` or Web Worker callback)
    /// into the cache and ready queue without blocking.
    pub fn complete_external(
        &self,
        key: AssetKey,
        priority: AssetPriority,
        result: Result<Vec<u8>, String>,
    ) {
        let mut inner = self
            .shared
            .inner
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if matches!(inner.entries.get(&key), Some(AssetState::Loading)) {
            inner.in_flight = inner.in_flight.saturating_sub(1);
        }
        let seq = inner.alloc_seq();
        inner.record_completion(key, priority, seq, result);
    }

    /// Cooperatively execute up to `max_jobs` queued fetchers on the calling thread in priority
    /// order, pushing their results into the ready queue.
    ///
    /// Useful on `wasm32` for synchronous/in-memory decoders or in deterministic tests.
    pub fn pump_cooperative(&self, max_jobs: usize) -> usize {
        let mut completed = 0usize;
        for _ in 0..max_jobs {
            let job = {
                let mut inner = self
                    .shared
                    .inner
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                let mut next = None;
                while let Some(candidate) = inner.pending_queue.pop() {
                    if matches!(inner.entries.get(&candidate.key), Some(AssetState::Pending)) {
                        inner
                            .entries
                            .insert(candidate.key.clone(), AssetState::Loading);
                        inner.in_flight += 1;
                        next = Some(candidate);
                        break;
                    }
                }
                next
            };

            let Some(job) = job else { break };
            let result = (job.fetcher)(&job.key);
            let mut inner = self
                .shared
                .inner
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            inner.in_flight = inner.in_flight.saturating_sub(1);
            inner.record_completion(job.key, job.priority, job.seq, result);
            completed += 1;
        }
        completed
    }

    /// Drain completed assets from the ready queue in priority order while staying within
    /// `max_items` and `max_bytes` for the current frame.
    ///
    /// Guarantees forward progress for a single oversized asset when `max_items > 0` and
    /// `max_bytes > 0` and nothing has been drained yet this frame; otherwise stops before
    /// exceeding `max_bytes` and increments `stalled_frames_avoided` whenever ready items remain
    /// deferred to a future frame.
    pub fn drain_ready_within_budget(&self, max_items: usize, max_bytes: usize) -> Vec<ReadyAsset> {
        if max_items == 0 {
            return Vec::new();
        }
        let mut inner = self
            .shared
            .inner
            .lock()
            .unwrap_or_else(|e| e.into_inner());

        let mut drained = Vec::new();
        let mut bytes_used = 0usize;

        while drained.len() < max_items {
            let Some(top) = inner.ready_queue.peek() else {
                break;
            };
            let next_bytes = top.asset.byte_len();
            if next_bytes > 0 && max_bytes == 0 {
                break;
            }
            if !drained.is_empty() && bytes_used.saturating_add(next_bytes) > max_bytes {
                break;
            }
            if let Some(entry) = inner.ready_queue.pop() {
                bytes_used = bytes_used.saturating_add(entry.asset.byte_len());
                drained.push(entry.asset);
            }
        }

        if !inner.ready_queue.is_empty() {
            inner.stalled_frames_avoided += 1;
        }

        drained
    }

    /// Drain completed assets using [`DEFAULT_FRAME_MAX_ITEMS`] and [`DEFAULT_FRAME_MAX_BYTES`].
    pub fn drain_ready_default_budget(&self) -> Vec<ReadyAsset> {
        self.drain_ready_within_budget(DEFAULT_FRAME_MAX_ITEMS, DEFAULT_FRAME_MAX_BYTES)
    }

    /// Evict an entry from the cache/state table so a subsequent request reloads it.
    pub fn evict(&self, key: &AssetKey) -> bool {
        let mut inner = self
            .shared
            .inner
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        match inner.entries.remove(key) {
            Some(AssetState::Ready(bytes)) => {
                inner.cached_entries = inner.cached_entries.saturating_sub(1);
                inner.cached_bytes = inner.cached_bytes.saturating_sub(bytes.len());
                true
            }
            Some(_) => true,
            None => false,
        }
    }

    /// Snapshot current queue, cache, and frame-budget statistics.
    pub fn stats(&self) -> AsyncLoaderStats {
        let inner = self
            .shared
            .inner
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        AsyncLoaderStats {
            queued: inner.pending_queue.len(),
            in_flight: inner.in_flight,
            ready_pending: inner.ready_queue.len(),
            cached_entries: inner.cached_entries,
            cached_bytes: inner.cached_bytes,
            total_loads: inner.total_loads,
            cache_hits: inner.cache_hits,
            stalled_frames_avoided: inner.stalled_frames_avoided,
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn worker_loop(shared: Arc<SharedState>) {
    loop {
        let job = {
            let mut inner = shared.inner.lock().unwrap_or_else(|e| e.into_inner());
            while inner.pending_queue.is_empty() && !inner.shutdown {
                inner = shared.condvar.wait(inner).unwrap_or_else(|e| e.into_inner());
            }
            if inner.shutdown {
                break;
            }
            let mut next = None;
            while let Some(candidate) = inner.pending_queue.pop() {
                if matches!(inner.entries.get(&candidate.key), Some(AssetState::Pending)) {
                    inner
                        .entries
                        .insert(candidate.key.clone(), AssetState::Loading);
                    inner.in_flight += 1;
                    next = Some(candidate);
                    break;
                }
            }
            next
        };

        let Some(job) = job else {
            continue;
        };

        let result = (job.fetcher)(&job.key);

        let mut inner = shared.inner.lock().unwrap_or_else(|e| e.into_inner());
        inner.in_flight = inner.in_flight.saturating_sub(1);
        inner.record_completion(job.key, job.priority, job.seq, result);
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for AsyncAssetLoader {
    fn drop(&mut self) {
        {
            let mut inner = self
                .shared
                .inner
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            inner.shutdown = true;
            self.shared.condvar.notify_all();
        }
        for handle in self.workers.drain(..) {
            let _ = handle.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};
    use std::time::{Duration, Instant};

    #[test]
    fn test_non_blocking_request_completion_and_cache_dedup() {
        let loader = AsyncAssetLoader::with_workers(2);
        let key = AssetKey::new(AssetKind::Texture, "textures/walls/wall_0.png");
        let fetch_count = Arc::new(AtomicUsize::new(0));

        let count_a = Arc::clone(&fetch_count);
        let first_state = loader.request(key.clone(), AssetPriority::High, move |_| {
            thread::sleep(Duration::from_millis(20));
            count_a.fetch_add(1, AtomicOrdering::SeqCst);
            Ok(vec![1, 2, 3, 4])
        });
        assert_eq!(first_state, AssetState::Pending);

        // Duplicate request while in-flight must not enqueue a second fetch.
        let count_b = Arc::clone(&fetch_count);
        let dup_state = loader.request(key.clone(), AssetPriority::High, move |_| {
            count_b.fetch_add(1, AtomicOrdering::SeqCst);
            Ok(vec![9, 9, 9])
        });
        assert!(matches!(
            dup_state,
            AssetState::Pending | AssetState::Loading
        ));

        let deadline = Instant::now() + Duration::from_secs(2);
        let mut drained = Vec::new();
        while drained.is_empty() && Instant::now() < deadline {
            drained = loader.drain_ready_within_budget(4, 1024);
            if drained.is_empty() {
                thread::sleep(Duration::from_millis(5));
            }
        }

        assert_eq!(drained.len(), 1);
        assert_eq!(drained[0].key, key);
        assert_eq!(drained[0].bytes().unwrap().as_ref(), &[1, 2, 3, 4]);
        assert_eq!(fetch_count.load(AtomicOrdering::SeqCst), 1);

        // Subsequent request hits cache immediately without invoking fetcher.
        let count_c = Arc::clone(&fetch_count);
        let cached_state = loader.request(key.clone(), AssetPriority::Normal, move |_| {
            count_c.fetch_add(1, AtomicOrdering::SeqCst);
            Ok(vec![7, 7])
        });
        match cached_state {
            AssetState::Ready(bytes) => assert_eq!(bytes.as_ref(), &[1, 2, 3, 4]),
            other => panic!("expected Ready cache hit, got {other:?}"),
        }
        assert_eq!(fetch_count.load(AtomicOrdering::SeqCst), 1);

        let stats = loader.stats();
        assert_eq!(stats.cached_entries, 1);
        assert_eq!(stats.cached_bytes, 4);
        assert_eq!(stats.total_loads, 1);
        assert_eq!(stats.cache_hits, 1);
    }

    #[test]
    fn test_priority_ordering_critical_before_background() {
        // Cooperative mode (0 background threads) deterministically exercises priority order.
        let loader = AsyncAssetLoader::with_workers(0);
        let bg = AssetKey::new(AssetKind::Skin, "skins/bg.png");
        let norm = AssetKey::new(AssetKind::Audio, "audio/step.ogg");
        let high = AssetKey::new(AssetKind::Model, "models/ak47.obj");
        let crit = AssetKey::new(AssetKind::MapJson, "maps/00_burg.json");

        assert_eq!(
            loader.request(bg.clone(), AssetPriority::Background, |_| Ok(vec![0; 16])),
            AssetState::Pending
        );
        assert_eq!(
            loader.request(norm.clone(), AssetPriority::Normal, |_| Ok(vec![1; 16])),
            AssetState::Pending
        );
        assert_eq!(
            loader.request(high.clone(), AssetPriority::High, |_| Ok(vec![2; 16])),
            AssetState::Pending
        );
        assert_eq!(
            loader.request(crit.clone(), AssetPriority::Critical, |_| Ok(vec![3; 16])),
            AssetState::Pending
        );

        assert_eq!(loader.pump_cooperative(4), 4);

        let drained = loader.drain_ready_within_budget(4, 1024);
        let ids: Vec<&str> = drained.iter().map(|a| a.key.id.as_str()).collect();
        assert_eq!(
            ids,
            vec![
                "maps/00_burg.json",
                "models/ak47.obj",
                "audio/step.ogg",
                "skins/bg.png"
            ]
        );
    }

    #[test]
    fn test_per_frame_budget_draining_item_and_byte_caps() {
        let loader = AsyncAssetLoader::with_workers(0);
        for i in 0..5 {
            let key = AssetKey::new(AssetKind::Texture, format!("tex_{i}.png"));
            loader.complete_external(key, AssetPriority::Normal, Ok(vec![i as u8; 100]));
        }

        // Byte cap (250 bytes) allows 2 items (200 bytes) even though max_items is 10.
        let frame1 = loader.drain_ready_within_budget(10, 250);
        assert_eq!(frame1.len(), 2);
        assert_eq!(loader.stats().ready_pending, 3);
        assert_eq!(loader.stats().stalled_frames_avoided, 1);

        // Item cap (2 items) allows 2 items even though max_bytes is large.
        let frame2 = loader.drain_ready_within_budget(2, 10_000);
        assert_eq!(frame2.len(), 2);
        assert_eq!(loader.stats().ready_pending, 1);
        assert_eq!(loader.stats().stalled_frames_avoided, 2);

        // Final item drains cleanly without adding another deferred frame.
        let frame3 = loader.drain_ready_within_budget(2, 10_000);
        assert_eq!(frame3.len(), 1);
        assert_eq!(loader.stats().ready_pending, 0);
        assert_eq!(loader.stats().stalled_frames_avoided, 2);
    }

    #[test]
    fn test_failed_load_handling_and_retry() {
        let loader = AsyncAssetLoader::with_workers(2);
        let key = AssetKey::new(AssetKind::MapJson, "maps/47_forever_cold.json");

        assert_eq!(
            loader.request(key.clone(), AssetPriority::Critical, |_| {
                Err("transient network timeout".to_string())
            }),
            AssetState::Pending
        );

        let deadline = Instant::now() + Duration::from_secs(2);
        let mut drained = Vec::new();
        while drained.is_empty() && Instant::now() < deadline {
            drained = loader.drain_ready_within_budget(4, 1024);
            if drained.is_empty() {
                thread::sleep(Duration::from_millis(5));
            }
        }

        assert_eq!(drained.len(), 1);
        assert!(!drained[0].is_ok());
        assert_eq!(
            loader.state(&key),
            Some(AssetState::Failed("transient network timeout".to_string()))
        );
        assert_eq!(loader.stats().cached_entries, 0);

        // Retrying a failed asset enqueues a fresh load and caches on success.
        assert_eq!(
            loader.request(key.clone(), AssetPriority::Critical, |_| {
                Ok(b"{\"name\":\"Forever Cold\"}".to_vec())
            }),
            AssetState::Pending
        );

        let deadline = Instant::now() + Duration::from_secs(2);
        let mut retry_drained = Vec::new();
        while retry_drained.is_empty() && Instant::now() < deadline {
            retry_drained = loader.drain_ready_within_budget(4, 1024);
            if retry_drained.is_empty() {
                thread::sleep(Duration::from_millis(5));
            }
        }

        assert_eq!(retry_drained.len(), 1);
        assert!(retry_drained[0].is_ok());
        assert_eq!(
            retry_drained[0].bytes().unwrap().as_ref(),
            b"{\"name\":\"Forever Cold\"}"
        );
        assert_eq!(loader.stats().cached_entries, 1);
        assert_eq!(loader.stats().total_loads, 2);
    }

    #[test]
    fn test_external_wasm_style_take_and_complete() {
        let loader = AsyncAssetLoader::with_workers(0);
        let key = AssetKey::new(AssetKind::Raw, "bundle/meta.bin");
        assert_eq!(
            loader.request(key.clone(), AssetPriority::High, |_| Ok(vec![])),
            AssetState::Pending
        );

        let taken = loader.take_next_pending_key();
        assert_eq!(taken, Some((key.clone(), AssetPriority::High)));
        assert_eq!(loader.state(&key), Some(AssetState::Loading));
        assert_eq!(loader.stats().in_flight, 1);

        loader.complete_external(key.clone(), AssetPriority::High, Ok(vec![42, 43]));
        assert_eq!(loader.stats().in_flight, 0);
        let drained = loader.drain_ready_default_budget();
        assert_eq!(drained.len(), 1);
        assert_eq!(drained[0].bytes().unwrap().as_ref(), &[42, 43]);
    }
}
