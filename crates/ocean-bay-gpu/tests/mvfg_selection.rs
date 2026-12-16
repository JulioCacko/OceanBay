// Copyright (C) 2026 OceanBay contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
use ocean_bay_gpu::presentation::framegen::dlssfg::{self, Generator};

#[test]
fn mvfg_is_explicit_and_does_not_replace_default_selection() {
    dlssfg::ask_generator(None);
    let automatic = dlssfg::offered().unwrap_err();
    assert!(automatic.starts_with("DLSS:"), "{automatic}");
    dlssfg::ask_generator(Some(4));
    let selected = dlssfg::offered().unwrap_err();
    assert!(selected.starts_with("MVFG:"), "{selected}");
    assert_eq!(Generator::Mvfg.word(), "mvfg");
    dlssfg::ask_generator(Some(5));
    let ditto = dlssfg::offered().unwrap_err();
    assert!(ditto.starts_with("DittoSR:"), "{ditto}");
    dlssfg::ask_generator(None);
}
