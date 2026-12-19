// SPDX-License-Identifier: GPL-3.0-or-later

//! Exercise the real recorder in a fresh process per mode. No renderer is needed.

use ocean_bay_telemetry::frame_file;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

const BATCH: u64 = 64;
const BATCHES: u64 = 40;
static OBSERVED: AtomicUsize = AtomicUsize::new(0);

fn observed(_: i64, chain: usize, _: bool, hz: i64) {
    assert_eq!(chain, 1);
    assert!(hz > 0);
    OBSERVED.fetch_add(1, Ordering::Relaxed);
}

fn no_fallback() -> Option<PathBuf> {
    None
}

fn produce(full: bool) {
    assert!(frame_file::start(observed, no_fallback));
    for batch in 0..BATCHES {
        for i in 1..=BATCH {
            let n = batch * BATCH + i;
            let line = frame_file::presenting(1, false, observed, no_fallback, || {
                full.then_some([n * 2, n / 11, n / 22])
            });
            assert_eq!(line, Some(n));
            if full {
                frame_file::frame_busy(n, n + 100, 7000 + n, Some(12000), None, Some((0, 1500)));
            }
            assert_eq!(
                frame_file::presenting(1, true, observed, no_fallback, || {
                    panic!("generated frames must not sample the upscaler")
                }),
                None
            );
        }
        frame_file::flush();
    }
    assert_eq!(
        OBSERVED.load(Ordering::Relaxed),
        (2 * BATCH * BATCHES) as usize
    );
}

#[test]
fn capture_round_trip() {
    // Frame files are process-wide singletons. Keep the caller's settings intact.
    if let Ok(mode) = std::env::var("OCEANBAY_TEST_CAPTURE_CHILD") {
        produce(mode == "full");
        return;
    }
    for mode in ["timing", "full"] {
        let file = std::env::temp_dir().join(format!(
            "oceanbay-capture-{}-{mode}.csv",
            std::process::id()
        ));
        let status = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "capture_round_trip"])
            .env("OCEANBAY_TEST_CAPTURE_CHILD", mode)
            .env("OCEANBAY_FRAME_FILE", &file)
            .status()
            .unwrap();
        assert!(status.success());
        let text = std::fs::read_to_string(&file).unwrap();
        std::fs::remove_file(file).unwrap();
        let mut rows = text.lines();
        let header = rows.next().unwrap();
        assert!(
            header.ends_with("dlss_evaluated_total,upscale_failed_total,upscale_recovered_total")
        );
        for n in 1..=BATCH * BATCHES {
            let real: Vec<_> = rows.next().unwrap().split(',').collect();
            let generated: Vec<_> = rows.next().unwrap().split(',').collect();
            assert_eq!((real.len(), generated.len()), (14, 14));
            assert_eq!((real[3], generated[3]), ("0", "1"));
            assert_eq!(real[8], n.to_string());
            assert!(generated[4..].iter().all(|v| v.is_empty()));
            if mode == "full" {
                assert_eq!(&real[4..8], &["12.000", "", "0.000", "1.500"]);
                let values: Vec<u64> = real[9..].iter().map(|v| v.parse().unwrap()).collect();
                assert_eq!(values, [n + 100, 7000 + n, n * 2, n / 11, n / 22]);
            } else {
                assert!(real[4..8].iter().chain(&real[9..]).all(|v| v.is_empty()));
            }
        }
        assert_eq!(rows.next(), None);
    }
}
