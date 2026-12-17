// Copyright (C) 2026 OceanBay contributors.
// SPDX-License-Identifier: GPL-3.0-or-later

use ocean_bay_hle::runtime;

#[path = "../src/achievements.rs"]
mod achievements;

#[test]
fn records_only_for_the_selected_title() {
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
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(root).unwrap();
}
