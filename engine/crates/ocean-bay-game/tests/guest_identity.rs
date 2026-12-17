// Copyright (C) 2026 OceanBay contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
#[test]
fn known_build_requires_full_matching_digest() {
    let hash = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";
    assert_eq!(ocean_bay_game::identify_build(hash).map(|b| b.label), Some("Xbox Series build 1.0.2.1"));
    assert!(ocean_bay_game::identify_build(&hash.to_uppercase()).is_some());
    assert!(ocean_bay_game::identify_build(&hash[..16]).is_none());
    assert!(ocean_bay_game::identify_build("unknown").is_none());
}
