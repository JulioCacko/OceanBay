// SPDX-License-Identifier: GPL-3.0-or-later
// Select independent persistent stores without allocating on each lookup.

use super::{Request, find_fingerprint, store, zlib_store};

pub(super) fn check() -> bool {
    static CHECK: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    cfg!(feature = "diagnostics")
        && *CHECK.get_or_init(|| std::env::var_os("OCEANBAY_DSTORAGE_CACHE_CHECK").is_some_and(|v| v == "1"))
}

pub(super) enum Query<'a> { Bcpack(store::StoreQuery<'a>), Zlib(zlib_store::StoreQuery<'a>) }
pub(super) enum Stored { Bcpack(store::Stored), Zlib(zlib_store::Stored) }
pub(super) enum Kept { Bcpack(store::Kept), Zlib(zlib_store::Kept) }

pub(super) fn wanted(request: &Request) -> Option<Query<'_>> {
    let file = find_fingerprint(request);
    store::wanted(request, file).map(Query::Bcpack)
        .or_else(|| zlib_store::wanted(request, file).map(Query::Zlib))
}

impl Stored {
    pub fn bytes(&self) -> &[u8] {
        match self { Self::Bcpack(s) => s.bytes(), Self::Zlib(s) => s.bytes() }
    }
}

impl Query<'_> {
    pub fn get(&self) -> Option<Stored> {
        match self { Self::Bcpack(q) => q.get().map(Stored::Bcpack), Self::Zlib(q) => q.get().map(Stored::Zlib) }
    }

    pub fn keep(&self, bytes: &[u8]) -> Option<Kept> {
        match self { Self::Bcpack(q) => q.keep(bytes).map(Kept::Bcpack), Self::Zlib(q) => q.keep(bytes).map(Kept::Zlib) }
    }

    pub fn put(self, kept: Kept) {
        match (self, kept) {
            (Self::Bcpack(q), Kept::Bcpack(bytes)) => q.put(bytes),
            (Self::Zlib(q), Kept::Zlib(bytes)) => q.put(bytes),
            _ => unreachable!("pending cache data must return to the tier that reserved it"),
        }
    }

    pub fn checked(&self, request: &Request, stored: &[u8], decoded: Option<&[u8]>) {
        match self { Self::Bcpack(q) => q.checked(request, stored, decoded), Self::Zlib(q) => q.checked(request, stored, decoded) }
    }
}
