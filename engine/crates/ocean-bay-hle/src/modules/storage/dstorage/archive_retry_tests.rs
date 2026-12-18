// Copyright (C) 2026 the OceanBay contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

fn compressed(bytes: usize) -> Vec<u8> {
    let mut packed = vec![0; zlib_rs::compress_bound(bytes)];
    let (stream, code) =
        zlib_rs::compress_slice(&mut packed, &vec![0x33; bytes], Default::default());
    assert_eq!(code, zlib_rs::ReturnCode::Ok);
    stream.to_vec()
}
fn recover_from(bytes: &[u8], size: usize, archive: bool, out: &mut [u8]) -> bool {
    recover(
        size,
        0,
        Some(bytes.len() as u64),
        archive,
        out,
        |into, at| {
            let from = bytes
                .get(at as usize..at as usize + into.len())
                .ok_or(std::io::ErrorKind::UnexpectedEof)?;
            into.copy_from_slice(from);
            Ok(())
        },
    )
}
#[test]
fn complete_or_up_to_four_missing_checksum_bytes_recover() {
    let packed = compressed(65536);
    for missing in 0..=4 {
        let mut out = vec![0xa5; 65536];
        assert!(recover_from(
            &packed,
            packed.len() - missing,
            true,
            &mut out
        ));
        assert!(out.iter().all(|&byte| byte == 0x33));
    }
}
#[test]
fn missing_fifth_byte_or_bad_checksum_never_changes_output() {
    let mut packed = compressed(65536);
    let mut out = vec![0xa5; 65536];
    assert!(!recover_from(&packed, packed.len() - 5, true, &mut out));
    assert!(out.iter().all(|&byte| byte == 0xa5));
    *packed.last_mut().unwrap() ^= 1;
    assert!(!recover_from(&packed, packed.len() - 1, true, &mut out));
    assert!(out.iter().all(|&byte| byte == 0xa5));
}
#[test]
fn other_files_and_record_sizes_cannot_borrow_trailers() {
    for size in [4096, 65536, 131072] {
        let packed = compressed(size);
        let mut out = vec![0xa5; size];
        assert!(!recover_from(&packed, packed.len() - 1, false, &mut out));
        if size != 65536 {
            assert!(!recover_from(&packed, packed.len() - 1, true, &mut out));
        }
        assert!(out.iter().all(|&byte| byte == 0xa5));
    }
}
#[test]
fn trailing_next_record_bytes_do_not_replace_checksum_validation() {
    let mut packed = compressed(65536);
    let size = packed.len() - 1;
    packed.extend_from_slice(&[0x78, 0x9c, 0x55]);
    let mut out = vec![0xa5; 65536];
    assert!(recover_from(&packed, size, true, &mut out));
    assert!(out.iter().all(|&byte| byte == 0x33));
    assert!(!recover_from(&packed, packed.len(), true, &mut out));
}
#[test]
fn size_and_offset_failures_do_not_issue_reads() {
    let mut out = [0xa5; 8];
    for (size, offset, length) in [
        (0, 0, Some(4)),
        (MAX_BYTES + 1, 0, None),
        (8, u64::MAX, None),
        (8, 0, Some(7)),
    ] {
        assert!(!recover(
            size,
            offset,
            length,
            true,
            &mut out,
            |_, _| panic!("invalid request must not read")
        ));
    }
    let mut huge = vec![0xa5; MAX_BYTES + 1];
    assert!(!recover(4, 0, None, true, &mut huge, |_, _| panic!(
        "oversized destination must not read"
    )));
}
#[test]
fn failed_or_partial_reread_never_changes_output() {
    let packed = compressed(65536);
    for fail_on in [1, 2] {
        let mut calls = 0;
        let mut out = vec![0xa5; 65536];
        assert!(!recover(
            packed.len() - 1,
            0,
            Some(packed.len() as u64),
            true,
            &mut out,
            |into, at| {
                calls += 1;
                if calls == fail_on {
                    into[0] = 0;
                    return Err(std::io::ErrorKind::InvalidData.into());
                }
                into.copy_from_slice(&packed[at as usize..at as usize + into.len()]);
                Ok(())
            }
        ));
        assert!(out.iter().all(|&byte| byte == 0xa5));
    }
}
#[test]
fn exact_destination_size_and_known_tail_bounds_are_required() {
    let packed = compressed(65536);
    for size in [65535, 65537] {
        let mut out = vec![0xa5; size];
        assert!(!recover_from(&packed, packed.len(), true, &mut out));
        assert!(out.iter().all(|&byte| byte == 0xa5));
    }
    let mut out = vec![0xa5; 65536];
    assert!(!recover(
        packed.len() - 1,
        0,
        None,
        true,
        &mut out,
        |into, at| {
            into.copy_from_slice(&packed[at as usize..at as usize + into.len()]);
            Ok(())
        }
    ));
    assert!(out.iter().all(|&byte| byte == 0xa5));
}
