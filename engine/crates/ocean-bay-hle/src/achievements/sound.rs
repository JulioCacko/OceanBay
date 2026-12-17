// Copyright (C) 2026 OceanBay contributors.
// SPDX-License-Identifier: GPL-3.0-or-later

#[cfg(test)]
pub(super) static TEST_COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn allowed(setting: Option<&str>) -> bool {
    !setting.is_some_and(|value| value.trim() == "0")
}

pub(super) fn unlocked(changed: bool) {
    if !changed || !allowed(std::env::var("OCEANBAY_ACHIEVEMENT_SOUND").ok().as_deref()) {
        return;
    }
    #[cfg(test)]
    TEST_COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    #[cfg(not(test))]
    {
        use std::sync::{OnceLock, mpsc};
        static QUEUE: OnceLock<Option<mpsc::SyncSender<()>>> = OnceLock::new();
        let queue = QUEUE.get_or_init(|| {
            let (sender, receiver) = mpsc::sync_channel(1);
            std::thread::Builder::new().name("achievement sound".into()).spawn(move || {
                while receiver.recv().is_ok() {
                    play();
                }
            }).ok().map(|_| sender)
        });
        if let Some(sender) = queue {
            // Never block a game or token-hook thread, including during unlock bursts.
            let _ = sender.try_send(());
        }
    }
}

#[cfg(not(test))]
fn play() {
    #[link(name = "winmm")]
    unsafe extern "system" {
        fn PlaySoundW(sound: *const u16, module: *mut std::ffi::c_void, flags: u32) -> i32;
    }
    const BYTES: &[u8] = include_bytes!("../../../../../assets/achievements/unlock.wav");
    #[repr(align(4))]
    struct Wave([u8; BYTES.len()]);
    static WAVE: Wave = Wave(*include_bytes!("../../../../../assets/achievements/unlock.wav"));
    // SND_MEMORY | SND_NODEFAULT. Synchronous playback stays on the bounded worker.
    // The immutable buffer lives for the entire playback; system volume is untouched.
    unsafe { PlaySoundW(WAVE.0.as_ptr().cast(), std::ptr::null_mut(), 0x0004 | 0x0002); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mute_is_explicit_and_wave_is_pcm() {
        assert!(allowed(None) && allowed(Some("1")));
        assert!(!allowed(Some(" 0 ")));
        let wave = include_bytes!("../../../../../assets/achievements/unlock.wav");
        assert_eq!(&wave[..4], b"RIFF");
        assert_eq!(&wave[8..12], b"WAVE");
        let fmt = wave.windows(4).position(|part| part == b"fmt ").unwrap();
        assert_eq!(u16::from_le_bytes(wave[fmt + 8..fmt + 10].try_into().unwrap()), 1);
        assert_eq!(u16::from_le_bytes(wave[fmt + 10..fmt + 12].try_into().unwrap()), 2);
        assert_eq!(u32::from_le_bytes(wave[fmt + 12..fmt + 16].try_into().unwrap()), 44100);
    }
}
