// SPDX-License-Identifier: GPL-3.0-or-later
// Decoded-result caching informed by Mandy 2.1.0 (see CREDITS.md).

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, OnceLock};
use super::{Instance, File, Request, OPT_ZLIB, OPT_MEMORY_SOURCE};
use super::decoded_cache::{Cache, Key, Source};

static CACHE: OnceLock<Cache> = OnceLock::new();
static SAMPLED: AtomicU64 = AtomicU64::new(0);
static REQUESTS: AtomicU64 = AtomicU64::new(0);
static HITS: AtomicU64 = AtomicU64::new(0);
static BYTES: AtomicU64 = AtomicU64::new(0);

fn cache() -> &'static Cache {
    CACHE.get_or_init(|| {
        let mb = super::decoded_cache::budget_mb(
            std::env::var("OCEANBAY_INFLATE_CACHE_MB").ok().as_deref(), super::physical_gib());
        tracing::info!(mb, "dstorage: bounded decoded-zlib RAM cache (OCEANBAY_INFLATE_CACHE_MB: auto, 0 disables)");
        Cache::new(mb << 20)
    })
}

fn sample_pressure(cache: &Cache) {
    use windows_sys::Win32::System::SystemInformation::{GetTickCount64, GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let now = unsafe { GetTickCount64() };
    let previous = SAMPLED.load(Relaxed);
    if previous != 0 && now.saturating_sub(previous) < 250 { return; }
    if SAMPLED.compare_exchange(previous, now.max(1), Relaxed, Relaxed).is_err() { return; }
    let mut status: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    status.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
    let known = unsafe { GlobalMemoryStatusEx(&mut status) } != 0;
    cache.pressure(!known || status.dwMemoryLoad >= 90 || status.ullAvailPhys < 2 << 30
        || status.ullAvailPageFile < (status.ullTotalPageFile / 10).max(1 << 30));
}

pub(super) struct Lookup {
    key: Key,
    epoch: u64,
}

/// File generations prevent a reopened handle or changed title file reusing old data.
/// Mutable memory sources are keyed by compressed contents, never by pointer identity.
pub(super) fn lookup(request: &Request, source: Option<&[u8]>) -> Option<Lookup> {
    if request.options & !OPT_MEMORY_SOURCE != OPT_ZLIB
        || request.destination_size as usize > super::decoded_cache::MAX_RECORD
        || request.source_size as usize > super::decoded_cache::MAX_RECORD { return None; }
    let cache = cache();
    sample_pressure(cache);
    if !cache.enabled() { return None; }
    let source = if request.options & OPT_MEMORY_SOURCE != 0 {
        Source::Memory(*blake3::hash(source?).as_bytes())
    } else {
        let file = unsafe { &*request.source.cast::<Instance<File>>() };
        Source::File { generation: file.state.cache_generation?, offset: request.offset, bytes: request.source_size }
    };
    Some(Lookup { key: Key { source, size: request.destination_size }, epoch: cache.epoch() })
}

impl Lookup {
    pub fn get(&self) -> Option<Arc<Vec<u8>>> {
        let result = cache().get(self.key);
        if let Some(bytes) = &result {
            HITS.fetch_add(1, Relaxed);
            BYTES.fetch_add(bytes.len() as u64, Relaxed);
        }
        let requests = REQUESTS.fetch_add(1, Relaxed) + 1;
        if requests == 1 || (requests >= 1024 && requests.is_power_of_two()) {
            tracing::info!(requests, hits = HITS.load(Relaxed), served_mb = BYTES.load(Relaxed) >> 20,
                "dstorage: decoded-zlib RAM cache activity");
        }
        result
    }

    pub fn keep(&self, bytes: &[u8]) {
        cache().insert(self.key, bytes, self.epoch);
    }
}
