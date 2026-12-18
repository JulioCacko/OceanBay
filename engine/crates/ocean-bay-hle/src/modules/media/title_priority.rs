// Copyright (C) 2026 the OceanBay contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Audio-thread priority retention adapted from Mandy 2.1.0 (GPL-3.0-or-later).

use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::sync::{Mutex, OnceLock};

use windows_sys::Win32::Foundation::{
    CompareObjectHandles, DUPLICATE_SAME_ACCESS, DuplicateHandle, GetLastError, HANDLE,
    SetLastError, WAIT_TIMEOUT,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetCurrentThread, WaitForSingleObject,
};

const MOST: usize = 256;

struct LastError(u32);
impl Drop for LastError {
    fn drop(&mut self) {
        unsafe { SetLastError(self.0) };
    }
}

struct Entry {
    thread: OwnedHandle,
    audio: bool,
    held: Option<i32>,
}

impl Entry {
    fn running(&self) -> bool {
        // A handle without synchronization access is not suitable for retention.
        unsafe { WaitForSingleObject(self.thread.as_raw_handle(), 0) == WAIT_TIMEOUT }
    }

    fn matches(&self, thread: HANDLE) -> bool {
        unsafe { CompareObjectHandles(self.thread.as_raw_handle(), thread) != 0 }
    }

    fn new(thread: HANDLE) -> Option<Self> {
        let process = unsafe { GetCurrentProcess() };
        let mut copy = std::ptr::null_mut();
        if unsafe {
            DuplicateHandle(
                process,
                thread,
                process,
                &mut copy,
                0,
                0,
                DUPLICATE_SAME_ACCESS,
            )
        } == 0
        {
            return None;
        }
        let entry = Self {
            thread: unsafe { OwnedHandle::from_raw_handle(copy) },
            audio: false,
            held: None,
        };
        entry.running().then_some(entry)
    }
}

static THREADS: Mutex<Vec<Entry>> = Mutex::new(Vec::new());

fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var_os("OCEANBAY_AUDIO_TITLE_PRIORITY").is_none_or(|value| value != "0")
    })
}

pub(crate) fn apply(
    thread: HANDLE,
    requested: i32,
    capped: i32,
    set: impl FnOnce(i32) -> i32,
) -> i32 {
    let error = unsafe { GetLastError() };
    let on = enabled();
    unsafe { SetLastError(error) };
    apply_with(&THREADS, on, thread, requested, capped, set)
}

fn apply_with(
    threads: &Mutex<Vec<Entry>>,
    on: bool,
    thread: HANDLE,
    requested: i32,
    capped: i32,
    set: impl FnOnce(i32) -> i32,
) -> i32 {
    if !on {
        return set(capped);
    }
    let mut error = LastError(unsafe { GetLastError() });
    let mut active = threads.lock().unwrap_or_else(|e| e.into_inner());
    active.retain(Entry::running);
    let index = active.iter().position(|entry| entry.matches(thread));
    let given = if index.is_some_and(|i| active[i].audio) {
        requested
    } else {
        capped
    };
    unsafe { SetLastError(error.0) };
    // Keep the decision and the operation serialized with audio classification.
    // The caller retains MMCSS admission/defer semantics inside this callback.
    let done = set(given);
    error.0 = unsafe { GetLastError() };
    if done != 0 {
        if let Some(i) = index {
            active[i].held = (given != requested).then_some(requested);
            if !active[i].audio && active[i].held.is_none() {
                active.swap_remove(i);
            }
        } else if given != requested
            && active.len() < MOST
            && let Some(mut entry) = Entry::new(thread)
        {
            entry.held = Some(requested);
            active.push(entry);
        }
    }
    done
}

pub(super) fn note_current(restore: impl FnOnce(HANDLE, i32) -> i32) -> Option<i32> {
    let _error = LastError(unsafe { GetLastError() });
    if !enabled() {
        return None;
    }
    note_with(&THREADS, restore)
}

fn note_with(threads: &Mutex<Vec<Entry>>, restore: impl FnOnce(HANDLE, i32) -> i32) -> Option<i32> {
    let _error = LastError(unsafe { GetLastError() });
    let thread = unsafe { GetCurrentThread() };
    let mut active = threads.lock().unwrap_or_else(|e| e.into_inner());
    active.retain(Entry::running);
    let index = match active.iter().position(|entry| entry.matches(thread)) {
        Some(i) => i,
        None if active.len() < MOST => {
            let entry = Entry::new(thread)?;
            active.push(entry);
            active.len() - 1
        }
        None => return None,
    };
    active[index].audio = true;
    let requested = active[index].held?;
    if restore(thread, requested) == 0 {
        return None;
    }
    active[index].held = None;
    Some(requested)
}

#[cfg(test)]
#[path = "title_priority_tests.rs"]
mod tests;
