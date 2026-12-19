// SPDX-License-Identifier: GPL-3.0-or-later
//! Exercise the production eviction policy without requiring a GPU or game.

#[allow(dead_code)]
mod card_budget {
    pub mod rules {
        include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../crates/ocean-bay-gpu/src/memory/card_budget/rules.rs"));
    }
    pub mod trim {
        pub mod rules {
            include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../crates/ocean-bay-gpu/src/memory/card_budget/trim/rules.rs"));
        }
    }
}

use card_budget::trim::rules::{Candidate, Kind, Tier, choose};

fn moment(frame: u64, milliseconds: u64) -> u64 {
    (frame << 32) | (milliseconds / 100)
}

fn copy(kind: Kind, held: bool, back: bool) -> Candidate {
    Candidate {kind, key:[1,2],used:moment(100,1000),bytes:16<<20,held,back}
}

#[test]
fn over_budget_reclaims_unused_copies_after_two_seconds_at_three_fps() {
    for kind in Kind::ALL {
        let candidate=copy(kind,false,false);
        let selected=choose(&[candidate],moment(106,3100),Tier::Over,1,16<<20);
        assert_eq!(selected,vec![candidate],"{kind:?}: low FPS must not postpone pressure relief to 20 seconds");
    }
}

#[test]
fn critical_pressure_reclaims_unused_copies_after_five_seconds_at_three_fps() {
    for kind in [Kind::Texture,Kind::Buffer] {
        let candidate=copy(kind,false,false);
        assert_eq!(choose(&[candidate],moment(115,6100),Tier::Critical,1,16<<20),vec![candidate]);
    }
}

#[test]
fn pressure_keeps_recent_or_still_referenced_copies() {
    for tier in [Tier::Critical,Tier::Over] {
        for kind in Kind::ALL {
            assert!(choose(&[copy(kind,true,false)],moment(1000,101000),tier,1,16<<20).is_empty());
            assert!(choose(&[copy(kind,false,false)],moment(220,2500),tier,1,16<<20).is_empty());
            assert!(choose(&[copy(kind,false,false)],moment(100,101000),tier,1,16<<20).is_empty());
        }
    }
}

#[test]
fn noncritical_retention_and_recreated_copy_protection_stay_in_force() {
    let candidate=copy(Kind::Texture,false,false);
    assert!(choose(&[candidate],moment(160,4000),Tier::Calm,1,16<<20).is_empty());
    let recreated=copy(Kind::Texture,false,true);
    assert!(choose(&[recreated],moment(700,21000),Tier::Critical,1,16<<20).is_empty());
}

#[path = "../../../crates/ocean-bay-gpu/src/pipeline/make/first_use.rs"]
mod first_use;

#[test]
fn reserve_tracks_physical_size_without_exhausting_tiny_adapters() {
    use card_budget::rules::pool_headroom;
    for (mib, reserve) in [(0, 0), (1024, 512), (8192, 1280), (12288, 1536), (15360, 2048), (24576, 3072)] {
        assert_eq!(pool_headroom(mib << 20), reserve << 20);
    }
}

#[test]
fn budget_growth_rejects_overflow_and_respects_boundary() {
    use card_budget::rules::may_grow;
    assert!(may_grow(40, 30, 30, 100));
    assert!(!may_grow(40, 30, 31, 100));
    assert!(!may_grow(u64::MAX, 1, 0, u64::MAX));
    assert!(!may_grow(u64::MAX - 1, 1, 1, u64::MAX));
}

#[test]
fn first_use_interleaves_local_histories_and_ignores_malformed_keys() {
    let a = "a".repeat(32);
    let b = "b".repeat(32);
    let c = "c".repeat(32);
    let ranks = first_use::ranks(&[a.clone(), c.clone()], &format!("{b}\n{a}\ninvalid\n{}", "z".repeat(32)));
    assert_eq!(ranks.len(), 3);
    assert_eq!([ranks[&a], ranks[&b], ranks[&c]], [0, 1, 2]);
    assert!(first_use::ranks(&[], "").is_empty());
}

#[allow(dead_code)]
#[path = "../../../crates/ocean-bay-gpu/src/textures/mips/evacuation/aside.rs"]
mod aside;

#[test]
fn live_compaction_requires_both_free_bytes_and_fragmentation() {
    let mib = 1 << 20;
    assert!(!aside::worth_moving(717 * mib, 146 * mib, true));
    assert!(aside::worth_moving(1024 * mib, 256 * mib, true));
    assert!(!aside::worth_moving(4096 * mib, 256 * mib, true));
    assert!(aside::worth_moving(4096 * mib, 512 * mib, true));
    assert!(!aside::worth_moving(4096 * mib, 768 * mib, false));
    assert!(aside::worth_moving(4096 * mib, 1024 * mib, false));
    assert!(!aside::worth_moving(0, u64::MAX, true));
}
