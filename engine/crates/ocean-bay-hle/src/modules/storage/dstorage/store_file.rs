// Copyright (C) 2026 the Kelvaroq contributors.
// SPDX-License-Identifier: GPL-3.0-or-later

use std::os::windows::fs::MetadataExt;

pub(crate) struct FileFingerprint {
    pub(super) path: Box<str>,
    pub(super) path_hash: u64,
    pub(super) size: u64,
    pub(super) time: u64,
}

impl FileFingerprint {
    pub(crate) fn of(path: &str, file: &std::fs::File) -> Option<Self> {
        let meta = file.metadata().ok()?;
        let path: Box<str> = path.to_lowercase().into();
        let path_hash = path.as_bytes().iter().fold(0xcbf2_9ce4_8422_2325, |h, &b|
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
        Some(Self { path, path_hash, size: meta.file_size(), time: meta.last_write_time() })
    }
}
