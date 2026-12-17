// Copyright (C) 2026 the Kelvaroq contributors.
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::host::vendor_profile::{self, Lever};
use ocean_bay_shader::emit::IntelProfile;

pub(crate) fn configure(vendor: u32) {
    let value = std::env::var(Lever::ArcTableAtomics.switch()).ok();
    let amd = ocean_bay_shader::emit::amd_profile().key() != 0;
    let profile = select(value.as_deref(), vendor, amd);
    ocean_bay_shader::emit::set_intel_profile(profile);
    tracing::info!(
        target: "ocean_bay_gpu::host",
        table_atomics = profile.table_atomics(),
        vendor = format_args!("{vendor:#06x}"),
        amd_dialect = amd,
        "Arc table atomics: buffer atomics through views of 32-bit integers typed, translations of their own \
         (OCEANBAY_ARC_TABLE_ATOMICS: auto on Intel cards, 0 off, 1 on)"
    );
}

fn select(value: Option<&str>, vendor: u32, amd: bool) -> IntelProfile {
    let asked = vendor_profile::state(Lever::ArcTableAtomics, value, vendor) == Some(true);
    IntelProfile::select(asked && !amd)
}

pub(crate) fn table_atomics() -> bool {
    ocean_bay_shader::emit::intel_profile().table_atomics()
}
