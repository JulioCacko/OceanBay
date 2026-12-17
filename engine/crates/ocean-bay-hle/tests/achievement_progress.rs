// Copyright (C) 2026 OceanBay contributors.
// SPDX-License-Identifier: GPL-3.0-or-later

use ocean_bay_hle::runtime;
use std::sync::Mutex;

static TITLE_TEST: Mutex<()> = Mutex::new(());

#[path = "../src/achievements.rs"]
mod achievements;

#[test]
fn records_only_for_the_selected_title() {
    let _guard = TITLE_TEST.lock().unwrap();
    let previous = runtime::title();
    let root = std::env::temp_dir().join(format!("ob-title-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    runtime::set_title(runtime::Title {
        id: 42,
        storage: root.join("storage"),
        ..Default::default()
    });
    let path = root.join("achievements.txt");
    achievements::observe(br#"{"titleId":43,"achievements":[{"id":"1","percentComplete":50}]}"#);
    assert!(!path.exists());
    achievements::observe(br#"{"titleId":42,"achievements":[{"id":"1","percentComplete":50}]}"#);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "1\t50\t0\n");
    runtime::set_title(previous);
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(root).unwrap();
}

#[test]
fn fifty_five_fixture_ids_preserve_unlocks_and_profile_isolation() {
    let _guard = TITLE_TEST.lock().unwrap();
    let previous = runtime::title();
    let root = std::env::temp_dir().join(format!("ob-all-achievements-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    runtime::set_title(runtime::Title { id: 42, storage: root.join("storage"), ..Default::default() });
    // These IDs deliberately identify test fixtures, not unmapped game achievements.
    let body = |percent| serde_json::to_vec(&serde_json::json!({
        "titleId": 42,
        "achievements": (1..=55).map(|id| serde_json::json!({
            "id": format!("fixture{id}"), "percentComplete": percent
        })).collect::<Vec<_>>()
    })).unwrap();
    let path = root.join("achievements.txt");
    let sounds = achievements::sound_test_count();
    achievements::observe(&body(40));
    assert_eq!(achievements::sound_test_count(), sounds);
    let partial = std::fs::read_to_string(&path).unwrap();
    assert_eq!(partial.lines().count(), 55);
    assert!(partial.lines().all(|line| line.ends_with("\t40\t0")));
    achievements::observe(&body(100));
    // Recording does not play sound before the loading hold ends.
    assert_eq!(achievements::sound_test_count(), sounds);
    assert!(!achievements::shown("update:fixture"));
    assert_eq!(achievements::sound_test_count(), sounds);
    assert!(achievements::shown("achievement:0000002A:fixture1"));
    assert_eq!(achievements::sound_test_count(), sounds + 1);
    let unlocked = std::fs::read_to_string(&path).unwrap();
    assert_eq!(unlocked.lines().count(), 55);
    for line in unlocked.lines() {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields[1], "100");
        assert!(fields[2].parse::<u64>().unwrap() > 0);
    }
    achievements::observe(&body(100));
    achievements::observe(&body(20));
    assert_eq!(achievements::sound_test_count(), sounds + 1);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), unlocked);
    let other = root.join("other");
    std::fs::create_dir(&other).unwrap();
    runtime::set_title(runtime::Title { id: 42, storage: other.join("storage"), ..Default::default() });
    achievements::observe(br#"{"titleId":42,"achievements":[{"id":"fixture1","percentComplete":70}]}"#);
    assert_eq!(std::fs::read_to_string(other.join("achievements.txt")).unwrap(), "fixture1\t70\t0\n");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), unlocked);
    runtime::set_title(previous);
    std::fs::remove_file(other.join("achievements.txt")).unwrap();
    std::fs::remove_dir(other).unwrap();
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(root).unwrap();
}
