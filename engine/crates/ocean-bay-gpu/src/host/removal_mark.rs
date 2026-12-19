// SPDX-License-Identifier: GPL-3.0-or-later
//! Recovery markers survive changes to the per-session diagnostics folder.

use std::{io, path::Path};

pub(crate) const NAME: &str = "dred-next-session.txt";

pub(crate) fn peek(recovery: Option<&Path>, log: Option<&Path>) -> Option<String> {
    let read = |dir: &Path| std::fs::read_to_string(dir.join(NAME)).ok();
    recovery.and_then(read).or_else(|| log.and_then(read))
}

pub(crate) fn take(recovery: Option<&Path>, log: Option<&Path>) -> Option<String> {
    let consume = |dir: &Path| {
        let path = dir.join(NAME);
        let text = std::fs::read_to_string(&path).ok()?;
        // Keep a marker pending if consumption fails rather than hiding it.
        std::fs::remove_file(path).ok()?;
        Some(text)
    };
    let pending = recovery.and_then(consume);
    let legacy = log.and_then(consume);
    pending.or(legacy)
}

pub(crate) fn write(dir: &Path, line: &str) -> io::Result<()> {
    use io::Write;
    std::fs::create_dir_all(dir)?;
    let mut file = std::fs::File::create(dir.join(NAME))?;
    writeln!(file, "{line}")?;
    file.sync_all()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovery_survives_new_log_folder_and_is_consumed_once() {
        let root = std::env::temp_dir().join(format!("oceanbay-dred-{}", std::process::id()));
        let recovery = root.join("cache/recovery");
        let previous = root.join("run-1");
        let next = root.join("run-2");
        write(&recovery, "device removed").unwrap();
        write(&previous, "device removed").unwrap();
        assert_eq!(take(Some(&recovery), Some(&next)).as_deref(), Some("device removed\n"));
        assert!(take(Some(&recovery), Some(&next)).is_none());
        assert!(previous.join(NAME).is_file(), "preserve the previous run's evidence");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn legacy_marker_is_consumed_without_repeating() {
        let root = std::env::temp_dir().join(format!("oceanbay-dred-legacy-{}", std::process::id()));
        write(&root, "legacy").unwrap();
        assert_eq!(take(None, Some(&root)).as_deref(), Some("legacy\n"));
        assert!(take(None, Some(&root)).is_none());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn preparation_does_not_steal_the_next_game_diagnostics() {
        let root = std::env::temp_dir().join(format!("oceanbay-dred-prepare-{}", std::process::id()));
        write(&root, "pending").unwrap();
        for _ in 0..2 {
            assert_eq!(peek(Some(&root), None).as_deref(), Some("pending\n"));
        }
        assert_eq!(take(Some(&root), None).as_deref(), Some("pending\n"));
        assert!(peek(Some(&root), None).is_none());
        std::fs::remove_dir_all(root).unwrap();
    }
}
