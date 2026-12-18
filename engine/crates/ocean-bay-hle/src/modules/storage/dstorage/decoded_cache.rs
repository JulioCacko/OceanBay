// SPDX-License-Identifier: GPL-3.0-or-later
// Adapted from Mandy 2.1.0's sharded decoded-zlib cache (GPL-3.0-or-later).
// See CREDITS.md. OceanBay adds pressure epochs and accounts for entry overhead.

use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};

const SHARDS: usize = 16;
const MAX_ENTRIES: usize = 4096;
pub(super) const MAX_RECORD: usize = 4 << 20;
const ENTRY_OVERHEAD: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Source {
    File { generation: u64, offset: u64, bytes: u32 },
    Memory([u8; 32]),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Key {
    pub source: Source,
    pub size: u32,
}

pub(super) fn budget_mb(value: Option<&str>, ram_gib: Option<u64>) -> usize {
    match value.map(str::trim).filter(|s| !s.is_empty()) {
        Some(s) if !s.eq_ignore_ascii_case("auto") => s.parse::<usize>().unwrap_or(0).min(1024),
        _ => match ram_gib {
            Some(48..) => 512,
            Some(24..) => 256,
            Some(15..) => 128,
            _ => 0,
        },
    }
}

#[derive(Default)]
struct Shard {
    used: usize,
    order: VecDeque<Key>,
    data: HashMap<Key, (Arc<Vec<u8>>, bool)>,
}

pub(super) struct Cache {
    shards: [Mutex<Shard>; SHARDS],
    limit: usize,
    epoch: AtomicU64,
    paused: AtomicBool,
}

thread_local! {
    static RETIRED: std::cell::RefCell<Vec<Arc<Vec<u8>>>> = const { std::cell::RefCell::new(Vec::new()) };
}

impl Cache {
    pub fn new(bytes: usize) -> Self {
        Self { shards: std::array::from_fn(|_| Mutex::default()), limit: bytes / SHARDS,
            epoch: AtomicU64::new(0), paused: AtomicBool::new(false) }
    }

    pub fn epoch(&self) -> u64 { self.epoch.load(Relaxed) }

    pub fn enabled(&self) -> bool { self.limit > ENTRY_OVERHEAD && !self.paused.load(Relaxed) }

    fn shard(&self, key: Key) -> &Mutex<Shard> {
        let seed = match key.source {
            Source::File { generation, offset, .. } => offset ^ generation.wrapping_mul(0x9e3779b97f4a7c15),
            Source::Memory(bytes) => u64::from_le_bytes(bytes[..8].try_into().unwrap()),
        };
        &self.shards[(seed.wrapping_mul(0x9e3779b97f4a7c15) >> 60) as usize]
    }

    pub fn get(&self, key: Key) -> Option<Arc<Vec<u8>>> {
        if !self.enabled() { return None; }
        let mut shard = self.shard(key).lock().unwrap_or_else(|e| e.into_inner());
        if self.paused.load(Relaxed) { return None; }
        let (bytes, referenced) = shard.data.get_mut(&key)?;
        *referenced = true;
        Some(bytes.clone())
    }

    /// Called only with verified, unmodified decompressed data, before title hooks run.
    pub fn insert(&self, key: Key, bytes: &[u8], epoch: u64) -> bool {
        if !self.enabled() || bytes.len() > MAX_RECORD || bytes.len() > key.size as usize
            || bytes.len().saturating_add(ENTRY_OVERHEAD) > self.limit { return false; }
        let mut owned = Vec::new();
        if owned.try_reserve_exact(bytes.len()).is_err() { return false; }
        owned.extend_from_slice(bytes);
        let cost = owned.capacity().saturating_add(ENTRY_OVERHEAD);
        if cost > self.limit { return false; }
        let value = Arc::new(owned);
        RETIRED.with_borrow_mut(|retired| {
            // Avoid allocator/free work for evicted values while a shard is locked.
            retired.clear();
            if retired.try_reserve(MAX_ENTRIES).is_err() { return false; }
            let mut shard = self.shard(key).lock().unwrap_or_else(|e| e.into_inner());
            if self.paused.load(Relaxed) || self.epoch() != epoch || shard.data.contains_key(&key) {
                return false;
            }
            if shard.data.try_reserve(1).is_err() || shard.order.try_reserve(1).is_err() { return false; }
            while shard.used.saturating_add(cost) > self.limit || shard.order.len() >= MAX_ENTRIES {
                let Some(old) = shard.order.pop_front() else { return false; };
                if let Some((_, referenced)) = shard.data.get_mut(&old)
                    && std::mem::take(referenced) {
                    shard.order.push_back(old);
                    continue;
                }
                if let Some((old, _)) = shard.data.remove(&old) {
                    shard.used -= old.capacity() + ENTRY_OVERHEAD;
                    retired.push(old);
                }
            }
            shard.used += cost;
            shard.order.push_back(key);
            shard.data.insert(key, (value, false));
            drop(shard);
            retired.clear();
            true
        })
    }

    /// In-flight readers retain their Arc. A miss begun before pressure cannot refill the cache.
    pub fn pressure(&self, pressed: bool) {
        if !pressed { self.paused.store(false, Relaxed); return; }
        if self.paused.swap(true, Relaxed) { return; }
        self.epoch.fetch_add(1, Relaxed);
        for shard in &self.shards {
            let old = {
                let mut guard = shard.lock().unwrap_or_else(|e| e.into_inner());
                std::mem::take(&mut *guard)
            };
            drop(old);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(generation: u64, size: u32) -> Key {
        Key { source: Source::File { generation, offset: 0, bytes: 12 }, size }
    }

    #[test]
    fn budgets_are_bounded_and_fail_closed() {
        for (ram, expected) in [(None, 0), (Some(14), 0), (Some(15), 128), (Some(24), 256), (Some(64), 512)] {
            assert_eq!(budget_mb(Some(" Auto "), ram), expected);
        }
        assert_eq!(budget_mb(Some("0"), Some(64)), 0);
        assert_eq!(budget_mb(Some("invalid"), Some(64)), 0);
        assert_eq!(budget_mb(Some("8192"), Some(64)), 1024);
    }

    #[test]
    fn file_reopen_and_changed_memory_never_reuse_old_results() {
        let cache = Cache::new(1 << 20);
        assert!(cache.insert(key(1, 3), b"old", cache.epoch()));
        assert_eq!(&***cache.get(key(1, 3)).as_ref().unwrap(), b"old");
        assert!(cache.get(key(2, 3)).is_none());
        assert!(cache.get(key(1, 4)).is_none());
        let memory = Key { source: Source::Memory([1; 32]), size: 3 };
        assert!(cache.insert(memory, b"old", cache.epoch()));
        assert!(cache.get(Key { source: Source::Memory([2; 32]), ..memory }).is_none());
    }

    #[test]
    fn pressure_keeps_inflight_bytes_valid_and_rejects_stale_misses() {
        let cache = Cache::new(1 << 20);
        let epoch = cache.epoch();
        assert!(cache.insert(key(1, 3), b"old", epoch));
        let flight = cache.get(key(1, 3)).unwrap();
        cache.pressure(true);
        assert!(!cache.enabled());
        assert_eq!(&**flight, b"old");
        cache.pressure(false);
        assert!(cache.get(key(1, 3)).is_none());
        assert!(!cache.insert(key(2, 3), b"new", epoch));
        assert!(cache.insert(key(2, 3), b"new", cache.epoch()));
    }

    #[test]
    fn disabled_oversize_and_mismatched_output_do_not_admit_entries() {
        assert!(!Cache::new(0).insert(key(1, 3), b"old", 0));
        assert!(!Cache::new(1 << 20).insert(key(1, 2), b"old", 0));
        assert!(!Cache::new(128 << 20).insert(key(1, (MAX_RECORD + 1) as u32), &vec![0; MAX_RECORD + 1], 0));
    }

    #[test]
    fn eviction_respects_byte_budget_and_second_chance() {
        let cache = Cache::new((ENTRY_OVERHEAD + 3) * SHARDS * 2);
        let a = key(1, 3);
        // Change output size to retain the same shard, but a distinct key.
        let b = Key { size: 4, ..a };
        let c = Key { size: 5, ..a };
        assert!(cache.insert(a, b"aaa", 0));
        assert!(cache.insert(b, b"bbb", 0));
        cache.get(a).unwrap();
        assert!(cache.insert(c, b"ccc", 0));
        assert!(cache.get(a).is_some());
        assert!(cache.get(b).is_none());
        assert!(cache.get(c).is_some());
        for shard in &cache.shards {
            assert!(shard.lock().unwrap().used <= cache.limit);
        }
    }

    #[test]
    fn concurrent_pressure_and_reads_preserve_valid_results() {
        let cache = Arc::new(Cache::new(1 << 20));
        std::thread::scope(|scope| {
            for _ in 0..4 {
                let cache = cache.clone();
                scope.spawn(move || for _ in 0..500 {
                    cache.insert(key(1, 3), b"old", cache.epoch());
                    if let Some(data) = cache.get(key(1, 3)) { assert_eq!(&**data, b"old"); }
                });
            }
            for _ in 0..100 { cache.pressure(true); cache.pressure(false); }
        });
        cache.pressure(true);
        for shard in &cache.shards { assert_eq!(shard.lock().unwrap().used, 0); }
    }
}
