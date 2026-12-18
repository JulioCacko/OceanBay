// Copyright (C) 2026 the OceanBay contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Bounded, checksum-verified archive recovery adapted from Mandy 2.1.0.

pub(super) const MAX_BYTES: usize = 4 << 20;

/// Failed attempts never change `out`. Only 64 KiB archive records may
/// borrow up to four checksum-trailer bytes beyond the requested block.
pub(super) fn recover(
    source_size: usize,
    offset: u64,
    file_len: Option<u64>,
    archive: bool,
    out: &mut [u8],
    mut read: impl FnMut(&mut [u8], u64) -> std::io::Result<()>,
) -> bool {
    if !(1..=MAX_BYTES).contains(&source_size) || !(1..=MAX_BYTES).contains(&out.len()) {
        return false;
    }
    let Some(end) = offset.checked_add(source_size as u64) else {
        return false;
    };
    if file_len.is_some_and(|length| end > length) {
        return false;
    }
    let mut packed = Vec::new();
    let mut decoded = Vec::new();
    if packed.try_reserve_exact(source_size).is_err()
        || decoded.try_reserve_exact(out.len() + 1).is_err()
    {
        return false;
    }
    packed.resize(source_size, 0);
    decoded.resize(out.len() + 1, 0);
    if read(&mut packed, offset).is_err() {
        return false;
    }
    if !decode(&packed, &mut decoded, source_size) {
        if !archive || out.len() != 65536 {
            return false;
        }
        let Some(length) = file_len else { return false };
        let tail = length.saturating_sub(end).min(4) as usize;
        if tail == 0 || source_size > MAX_BYTES - tail || packed.try_reserve_exact(tail).is_err() {
            return false;
        }
        packed.resize(source_size + tail, 0);
        if read(&mut packed[source_size..], end).is_err()
            || !decode(&packed, &mut decoded, source_size + 1)
        {
            return false;
        }
    }
    out.copy_from_slice(&decoded[..out.len()]);
    true
}

fn decode(packed: &[u8], decoded: &mut [u8], minimum_consumed: usize) -> bool {
    let mut stream = zlib_rs::Inflate::new(true, 15);
    matches!(
        stream.decompress(packed, decoded, zlib_rs::InflateFlush::NoFlush),
        Ok(zlib_rs::Status::StreamEnd)
    ) && stream.total_out() as usize == decoded.len() - 1
        && stream.total_in() as usize >= minimum_consumed
        && stream.total_in() as usize <= packed.len()
}

#[cfg(test)]
#[path = "archive_retry_tests.rs"]
mod tests;
