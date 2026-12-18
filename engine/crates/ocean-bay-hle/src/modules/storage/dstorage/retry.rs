// Copyright (C) 2026 the Kelvaroq contributors.
// Copyright (C) 2026 the OceanBay contributors.
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{E_INVALID_DATA, File, HRESULT, Instance, OPT_ZLIB, Request, archive_retry};
use std::os::windows::fs::FileExt;

pub(super) fn file_block(request: &Request, out: &mut [u8], hr: HRESULT) -> Result<usize, HRESULT> {
    if hr != E_INVALID_DATA
        || request.options != OPT_ZLIB
        || std::env::var_os("OCEANBAY_DSTORAGE_RETRY").is_some_and(|value| value == "0")
    {
        return Err(hr);
    }
    // The exact plain-file options check above excludes memory requests.
    let file = &unsafe { &*request.source.cast::<Instance<File>>() }.state;
    let archive = file.id.as_ref().is_some_and(|id| id.path.ends_with(".rpf"));
    let length = file.file.metadata().ok().map(|metadata| metadata.len());
    let recovered = archive_retry::recover(
        request.source_size as usize,
        request.offset,
        length,
        archive,
        out,
        |out, offset| {
            // Bypass reopened worker handles. A short or failed read remains an
            // error; it must not be mistaken for a corrupt checksum trailer.
            let mut done = 0;
            while done < out.len() {
                let at = offset
                    .checked_add(done as u64)
                    .ok_or(std::io::ErrorKind::InvalidInput)?;
                match file.file.seek_read(&mut out[done..], at)? {
                    0 => return Err(std::io::ErrorKind::UnexpectedEof.into()),
                    n => done += n,
                }
            }
            Ok(())
        },
    );
    if !recovered {
        return Err(hr);
    }
    tracing::info!(
        offset = request.offset,
        bytes = out.len(),
        "dstorage: recovered checksum-verified zlib file block"
    );
    Ok(out.len())
}
