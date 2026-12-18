// Copyright (C) 2026 the OceanBay contributors.
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use std::sync::Arc;
use windows_sys::Win32::System::Threading::{GetThreadPriority, SetThreadPriority};

fn worker(test: impl FnOnce() + Send + 'static) {
    std::thread::spawn(move || {
        assert_ne!(unsafe { SetThreadPriority(GetCurrentThread(), 0) }, 0);
        test();
    })
    .join()
    .unwrap();
}

#[test]
fn restores_a_successful_held_request_after_audio_classification() {
    worker(|| {
        let threads = Mutex::new(Vec::new());
        let thread = unsafe { GetCurrentThread() };
        assert_ne!(
            apply_with(&threads, true, thread, 2, 0, |given| unsafe {
                SetThreadPriority(thread, given)
            }),
            0
        );
        assert_eq!(unsafe { GetThreadPriority(thread) }, 0);
        assert_eq!(
            note_with(&threads, |thread, asked| unsafe {
                SetThreadPriority(thread, asked)
            }),
            Some(2)
        );
        assert_eq!(unsafe { GetThreadPriority(thread) }, 2);
        assert_ne!(
            apply_with(&threads, true, thread, 1, 0, |given| unsafe {
                SetThreadPriority(thread, given)
            }),
            0
        );
        assert_eq!(unsafe { GetThreadPriority(thread) }, 1);
    });
}

#[test]
fn unclassified_thread_keeps_the_existing_cap() {
    worker(|| {
        let threads = Mutex::new(Vec::new());
        let thread = unsafe { GetCurrentThread() };
        assert_ne!(
            apply_with(&threads, true, thread, 2, 0, |given| unsafe {
                SetThreadPriority(thread, given)
            }),
            0
        );
        assert_eq!(unsafe { GetThreadPriority(thread) }, 0);
        assert!(!threads.lock().unwrap()[0].audio);
    });
}

#[test]
fn refused_request_is_not_restored_and_last_error_survives() {
    worker(|| {
        let threads = Mutex::new(Vec::new());
        let thread = unsafe { GetCurrentThread() };
        assert_eq!(
            apply_with(&threads, true, thread, 2, 0, |_| {
                unsafe { SetLastError(4321) };
                0
            }),
            0
        );
        assert_eq!(unsafe { GetLastError() }, 4321);
        assert!(threads.lock().unwrap().is_empty());
        assert_eq!(
            note_with(&threads, |_, _| panic!(
                "failed request must not be restored"
            )),
            None
        );
        assert_eq!(unsafe { GetThreadPriority(thread) }, 0);
    });
}

#[test]
fn disabled_path_preserves_host_result_and_error() {
    worker(|| {
        let threads = Mutex::new(Vec::new());
        assert_eq!(
            apply_with(
                &threads,
                false,
                unsafe { GetCurrentThread() },
                2,
                0,
                |given| {
                    assert_eq!(given, 0);
                    unsafe { SetLastError(8765) };
                    0
                }
            ),
            0
        );
        assert_eq!(unsafe { GetLastError() }, 8765);
        assert!(threads.lock().unwrap().is_empty());
    });
}

#[test]
fn successful_set_and_classification_preserve_the_host_last_error() {
    worker(|| {
        let threads = Mutex::new(Vec::new());
        let thread = unsafe { GetCurrentThread() };
        unsafe { SetLastError(1234) };
        assert_eq!(
            apply_with(&threads, true, thread, 2, 0, |given| {
                assert_eq!(unsafe { GetLastError() }, 1234);
                let done = unsafe { SetThreadPriority(thread, given) };
                unsafe { SetLastError(5678) };
                done
            }),
            1
        );
        assert_eq!(unsafe { GetLastError() }, 5678);
        assert_eq!(
            note_with(&threads, |thread, asked| unsafe {
                SetThreadPriority(thread, asked)
            }),
            Some(2)
        );
        assert_eq!(unsafe { GetLastError() }, 5678);
    });
}

#[test]
fn exited_thread_cannot_lend_its_audio_classification_to_another_thread() {
    let threads = Arc::new(Mutex::new(Vec::new()));
    let first = Arc::clone(&threads);
    worker(move || {
        assert_eq!(note_with(&first, |_, _| panic!("no held priority")), None);
    });
    assert_eq!(threads.lock().unwrap().len(), 1);
    worker(move || {
        let thread = unsafe { GetCurrentThread() };
        assert_ne!(
            apply_with(&threads, true, thread, 2, 0, |given| unsafe {
                SetThreadPriority(thread, given)
            }),
            0
        );
        assert_eq!(unsafe { GetThreadPriority(thread) }, 0);
        let active = threads.lock().unwrap();
        assert_eq!(active.len(), 1);
        assert!(!active[0].audio);
    });
}

#[test]
fn deferring_callback_is_not_bypassed_when_audio_priority_is_restored() {
    worker(|| {
        let threads = Mutex::new(Vec::new());
        let thread = unsafe { GetCurrentThread() };
        assert_eq!(
            apply_with(&threads, true, thread, 2, 0, |given| {
                assert_eq!(given, 0);
                1
            }),
            1
        );
        assert_eq!(
            note_with(&threads, |_, asked| {
                assert_eq!(asked, 2);
                1
            }),
            Some(2)
        );
        assert_eq!(
            apply_with(&threads, true, thread, 1, 0, |given| {
                assert_eq!(given, 1);
                1
            }),
            1
        );
        assert_eq!(unsafe { GetThreadPriority(thread) }, 0);
    });
}
