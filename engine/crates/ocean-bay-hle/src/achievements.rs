// Copyright (C) 2026 OceanBay contributors.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Local progress beside the active title's saves. No service credentials are used.
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

#[path = "achievements/sound.rs"]
mod sound;

#[cfg(test)]
pub fn sound_test_count() -> usize {
    sound::TEST_COUNT.load(std::sync::atomic::Ordering::Relaxed)
}

/// Called once when the overlay first presents a notification, after any loading hold.
pub(crate) fn shown(id: &str) -> bool {
    let achievement = id.starts_with("achievement:") || id.starts_with("fixture-achievement:");
    if achievement {
        sound::unlocked(true);
    }
    achievement
}

type Progress = BTreeMap<String, (u8, u64)>;
const LIMIT: usize = 65536;
static WRITER: Mutex<()> = Mutex::new(());

pub fn endpoint(url: &str) -> bool {
    url.starts_with("https://achievements.xboxlive.com/")
        && url
            .split('?')
            .next()
            .is_some_and(|path| path.ends_with("/update"))
}

fn valid_id(id: &str) -> bool {
    (1..=64).contains(&id.len()) && id.bytes().all(|c| c.is_ascii_alphanumeric())
}

fn parse(text: &str) -> Option<Progress> {
    let mut map = Progress::new();
    for line in text.trim_start_matches('\u{feff}').lines() {
        let mut parts = line.split('\t');
        let id = parts.next()?;
        let percent = parts.next()?.parse::<u8>().ok()?;
        let stamp = parts.next()?.parse::<u64>().ok()?;
        if !valid_id(id)
            || parts.next().is_some()
            || percent > 100
            || stamp > 253402300799
            || (percent < 100 && stamp != 0)
            || map.insert(id.to_owned(), (percent, stamp)).is_some()
        {
            return None;
        }
    }
    (!map.is_empty()).then_some(map)
}

fn updates(body: &[u8], title: u32) -> Option<Progress> {
    // Some progressUpdate payloads include a terminating NUL.
    let data: serde_json::Value = serde_json::from_slice(body.strip_suffix(&[0]).unwrap_or(body)).ok()?;
    if data.get("action").is_some_and(|v| v.as_str() != Some("progressUpdate")) {
        return None;
    }
    if let Some(id) = data.get("titleId") {
        let value = id.as_u64().or_else(|| id.as_str()?.parse().ok())?;
        if value != u64::from(title) {
            return None;
        }
    }
    let mut result = Progress::new();
    for item in data.get("achievements")?.as_array()? {
        let id = match item.get("id")? {
            serde_json::Value::String(id) => id.clone(),
            value => value.as_u64()?.to_string(),
        };
        let percent = item.get("percentComplete")?.as_u64()?;
        if !valid_id(&id) || percent > 100 {
            return None;
        }
        let progress = result.entry(id).or_default();
        progress.0 = progress.0.max(percent as u8);
    }
    (!result.is_empty()).then_some(result)
}

fn record(path: &Path, changes: Progress, now: u64) -> io::Result<Vec<String>> {
    let _guard = WRITER.lock().unwrap_or_else(|err| err.into_inner());
    let mut known = match fs::symlink_metadata(path) {
        Err(err) if err.kind() == io::ErrorKind::NotFound => Progress::new(),
        Ok(meta) if meta.is_file() && meta.len() <= LIMIT as u64 => {
            parse(&fs::read_to_string(path)?).ok_or(io::ErrorKind::InvalidData)?
        }
        Err(err) => return Err(err),
        _ => return Err(io::ErrorKind::InvalidData.into()),
    };
    let mut unlocked = Vec::new();
    let mut changed = false;
    for (id, (percent, _)) in changes {
        if known.get(&id).is_some_and(|old| old.0 >= percent) {
            continue;
        }
        let stamp = if percent == 100 {
            unlocked.push(id.clone());
            now
        } else {
            0
        };
        known.insert(id, (percent, stamp));
        changed = true;
    }
    if !changed {
        return Ok(unlocked);
    }
    let output: String = known
        .iter()
        .map(|(id, (p, t))| format!("{id}\t{p}\t{t}\n"))
        .collect();
    if output.len() > LIMIT {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut file = fs::File::create_new(&temp)?;
    let written = file
        .write_all(output.as_bytes())
        .and_then(|_| file.sync_all());
    drop(file);
    if let Err(err) = written.and_then(|_| fs::rename(&temp, path)) {
        let _ = fs::remove_file(temp);
        return Err(err);
    }
    Ok(unlocked)
}

fn notification(id: &str) -> Option<(usize, String)> {
    include_str!("../../../../assets/achievements/achievements.txt")
        .lines()
        .enumerate()
        .find_map(|(index, line)| {
            let mut fields = line.split('\t');
            let key = fields.next()?;
            if key == "-" || key != id {
                return None;
            }
            let (name, description, score) = (fields.next()?, fields.next()?, fields.nth(1)?);
            Some((index, format!("{name} — {description} — {score}")))
        })
}

pub fn observe(body: &[u8]) {
    let title = crate::runtime::title();
    if title.id == 0 || !title.storage.is_absolute() {
        return;
    }
    let Some(changes) = updates(body, title.id) else {
        return;
    };
    let path = title.settings_file().with_file_name("achievements.txt");
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    match record(&path, changes, now) {
        Ok(unlocked) => {
            for id in unlocked {
                let entry = notification(&id);
                let (picture, text) = entry.map_or((None,format!("Achievement unlocked · ID {id}")), |(index,text)| (Some(index as u16),text));
                ocean_bay_gpu::overlay::notice::offer(ocean_bay_gpu::overlay::notice::Notice {
                    id: format!("achievement:{:08X}:{id}",title.id), version: "1".into(), texts: vec![("en".into(),text)], picture,
                });
            }
        },
        Err(err) => tracing::warn!(kind = ?err.kind(), "could not save achievement progress"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_catalog_and_progress_update() {
        for id in 1..=54 {
            let (picture, text) = notification(&id.to_string()).unwrap();
            assert_eq!(picture, id - 1);
            assert!(text.ends_with('G'));
        }
        assert!(notification("1").unwrap().1.starts_with("Just Like Paradise"));
        assert!(notification("43").unwrap().1.starts_with("In The Beginning"));
        assert!(notification("55").is_none() && notification("-").is_none());
        let mut body = br#"{"action":"progressUpdate","achievements":[{"id":43,"percentComplete":30},{"id":"43","percentComplete":100}]}"#.to_vec();
        body.push(0);
        let progress = updates(&body, 1).unwrap();
        assert_eq!(progress.len(), 1);
        assert_eq!(progress["43"], (100, 0));
        assert!(updates(br#"{"action":"other","achievements":[{"id":1,"percentComplete":100}]}"#, 1).is_none());
    }

    #[test]
    fn filters() {
        assert!(endpoint("https://achievements.xboxlive.com/users/1/update"));
        assert!(!endpoint(
            "https://other.example/achievements.xboxlive.com/update"
        ));
        assert!(!endpoint("https://achievements.xboxlive.com/other"));
        for bad in [
            r#"{"titleId":2,"achievements":[{"id":"1","percentComplete":100}]}"#,
            r#"{"achievements":[{"id":"1","percentComplete":101}]}"#,
            r#"{"achievements":[{"id":"1\t2","percentComplete":50}]}"#,
        ] {
            assert!(updates(bad.as_bytes(), 1).is_none());
        }
    }

    #[test]
    fn preserves_progress_and_rejects_corruption() {
        let folder = std::env::temp_dir().join(format!("ob-progress-{}", std::process::id()));
        fs::create_dir(&folder).unwrap();
        let path = folder.join("achievements.txt");
        let change = || {
            updates(br#"{"titleId":1,"achievements":[{"id":"1","percentComplete":100},{"id":"2","percentComplete":40}]}"#,1).unwrap()
        };
        fs::write(&path, "1\t90\t0\r\n2\t70\t0\r\n3\t100\t7\r\n").unwrap();
        assert_eq!(record(&path, change(), 42).unwrap(), ["1"]);
        assert!(record(&path, change(), 99).unwrap().is_empty());
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "1\t100\t42\n2\t70\t0\n3\t100\t7\n"
        );
        fs::write(&path, "broken").unwrap();
        assert!(record(&path, change(), 99).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "broken");
        fs::remove_file(path).unwrap();
        fs::remove_dir(folder).unwrap();
    }
}
