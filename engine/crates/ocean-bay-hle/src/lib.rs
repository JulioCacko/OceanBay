// Copyright (C) 2026 the Kelvaroq contributors.
// SPDX-License-Identifier: GPL-3.0-or-later

mod achievements;
mod host;
pub mod modules;
pub mod population;
mod registry;
pub mod rainrange;
pub mod runtime;
pub mod settings;

pub use host::HostPolicy;
pub use ocean_bay_gpu::render_probe;
pub use registry::{HleExport, HleModule, registry};
pub use ocean_bay_gpu::raytracing::{absent, bvh, reflections};
pub use ocean_bay_gpu::{device, diag, memory, platform, textures};
pub use ocean_bay_gpu::presentation::upscale::dlss;
pub use ocean_bay_gpu::presentation::framegen::dlssfg;
pub use ocean_bay_gpu::presentation::framewarp;
pub use ocean_bay_gpu::pipeline::skip as skip_shaders;
pub use ocean_bay_gpu::presentation::framegen::unlocker as mfg_unlocker;
pub use ocean_bay_gpu::presentation::upscale::ffx;
pub use ocean_bay_gpu::presentation::upscale::fsr;
pub use ocean_bay_gpu::presentation::upscale::sharpen;
pub use ocean_bay_gpu::presentation::upscale::xess;
pub use ocean_bay_gpu::submission::descriptor::translate_as_host;
pub use ocean_bay_gpu::presentation::antilag;
pub use ocean_bay_gpu::submission::record_lean;
pub use ocean_bay_gpu::presentation::reflex;
pub use ocean_bay_gpu::presentation::lead as frame_lead;
pub use ocean_bay_gpu::presentation::display;
pub use modules::system::xmem::alias_pool_pages;
pub use ocean_bay_gpu::title_wc_heap;
pub use ocean_bay_gpu::submission::descriptor::view_slot_freed;
pub use ocean_bay_gpu::submission::descriptor::view_slot_freeing;
pub use ocean_bay_gpu::submission::slotfree;
pub use ocean_bay_gpu::submission::table_binds;
pub use ocean_bay_gpu::submission::tablefill;

use ocean_bay_loader::{ImportResolver, Provenance, Resolution};
use ocean_bay_image::ImportRef as ImportSymbol;

#[derive(Debug, Default)]
pub struct HleResolver {
    pub host: HostPolicy,
}

impl HleResolver {
    pub fn new(host: HostPolicy) -> Self {
        HleResolver { host }
    }

    pub fn classify(&self, dll: &str, symbol: &ImportSymbol) -> Option<Provenance> {
        match self.resolve(dll, symbol) {
            Resolution::Found { provenance, .. } => Some(provenance),
            Resolution::Missing => None,
        }
    }
}

impl ImportResolver for HleResolver {
    fn resolve(&self, dll: &str, symbol: &ImportSymbol) -> Resolution {
        if let Some(address) = registry::find_export(dll, &symbol.to_string()) {
            return Resolution::Found {
                address,
                provenance: Provenance::Hle,
            };
        }
        match self.host.resolve(dll, symbol) {
            Some(address) => Resolution::Found {
                address,
                provenance: Provenance::Host,
            },
            None => Resolution::Missing,
        }
    }
}
