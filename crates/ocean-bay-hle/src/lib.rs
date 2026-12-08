//! Our implementation of the Xbox system API surface.
//!
//! A title imports from three kinds of DLLs, and each gets its own policy:
//!
//! | kind | examples | handled by |
//! |------|----------|------------|
//! | Windows API sets the console shares with PC | `api-ms-win-core-synch-*`, `ws2_32.dll` | host pass-through, overridden here where console behaviour differs (paths, memory) |
//! | console-only system APIs | `xgameruntime.dll`, `xmem.dll`, `d3d12_xs.dll` | implemented here, in [`modules`] |
//! | anything else | | an unimplemented-import stub from the loader |
//!
//! Resolution order for every import: an implementation in [`modules`],
//! then the host if [`HostPolicy`] allows that DLL, then `Missing`.

/// Asserts a struct's size and field offsets against the Xbox console ABI.
#[cfg(test)]
macro_rules! assert_layout {
    ($t:ty, $size:expr, { $($field:ident: $offset:expr),* $(,)? }) => {{
        assert_eq!(::core::mem::size_of::<$t>(), $size, "size of {}", stringify!($t));
        $(
            assert_eq!(
                ::core::mem::offset_of!($t, $field),
                $offset,
                "{}.{}",
                stringify!($t),
                stringify!($field)
            );
        )*
    }};
}

pub mod achievements;
pub mod benchfly;
mod host;
pub mod hosttune;
pub mod modules;
pub mod mousehook;
pub mod mapmouse;
pub mod firstperson;
/// `OCEAN_BAY_GRAPH_NODES=report`: which node a long task-graph join waited for. (GIMZZY V4.)
pub mod graphnodes;
/// `OCEAN_BAY_JOIN_WAKE=report|1|all`: sleeping job workers woken at a main-thread join. (GIMZZY V4.)
mod joinwake;
pub mod vehicle;
pub mod inputnames;
mod registry;
pub mod rainrange;
pub mod runtime;
pub mod save_share;
pub mod settings;
pub mod spatial_fallback;

pub use host::HostPolicy;
pub use registry::{HleExport, HleModule, registry};
pub use ocean_bay_gpu::bvh;
pub use ocean_bay_gpu::cardmem;
pub use ocean_bay_gpu::cardzones;
pub use ocean_bay_gpu::dlss;
pub use ocean_bay_gpu::dlssfg;
pub use ocean_bay_gpu::mfg;
pub use ocean_bay_gpu::ffx;
pub use ocean_bay_gpu::fsr;
pub use ocean_bay_gpu::sharpen;
pub use ocean_bay_gpu::console;
pub use ocean_bay_gpu::cpus;
pub use ocean_bay_gpu::copyback;
pub use ocean_bay_gpu::descriptor::translate_as_host;
pub use ocean_bay_gpu::on_wine;
pub use ocean_bay_gpu::reflex;
pub use ocean_bay_gpu::nvprofile;
pub use ocean_bay_gpu::vendor;
pub use ocean_bay_gpu::antilag;
pub use modules::xmem::alias_pool_pages;
pub use ocean_bay_gpu::title_wc_heap;
pub use ocean_bay_gpu::wcdemand;
pub use ocean_bay_gpu::descriptor::view_slot_freed;
pub use ocean_bay_gpu::descriptor::view_slot_freeing;
pub use ocean_bay_gpu::heapfeed;
pub use ocean_bay_gpu::mips;
pub use ocean_bay_gpu::slotfree;
#[cfg(feature = "diagnostics")]
pub use ocean_bay_gpu::tableslots;
pub use ocean_bay_gpu::rootsize;
pub use ocean_bay_gpu::pager;
pub use ocean_bay_gpu::pieces;
pub use ocean_bay_gpu::pipeline::seed_used as pipeline_seed_used;
pub use ocean_bay_gpu::streamed;
pub use ocean_bay_gpu::tablefill;
pub use ocean_bay_gpu::texevents;
pub use ocean_bay_gpu::wcheap;

use ocean_bay_loader::{ImportResolver, Provenance, Resolution};
use ocean_bay_pe::ImportSymbol;

/// Resolves a title's imports against our runtime and the host.
#[derive(Debug, Default)]
pub struct HleResolver {
    pub host: HostPolicy,
}

impl HleResolver {
    pub fn new(host: HostPolicy) -> Self {
        HleResolver { host }
    }

    /// Where an import would come from, without binding anything.
    pub fn classify(&self, dll: &str, symbol: &ImportSymbol) -> Option<Provenance> {
        match self.resolve(dll, symbol) {
            Resolution::Found { provenance, .. } => Some(provenance),
            Resolution::Missing => None,
        }
    }
}

impl ImportResolver for HleResolver {
    fn resolve(&self, dll: &str, symbol: &ImportSymbol) -> Resolution {
        // Ordinal imports look up `#n`.
        if let Some(address) = registry::lookup(dll, &symbol.to_string()) {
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

/// A hook's after stub (`mapmouse`, `vehicle`, `mousehook`) ran on a thread
/// with no call of the hooked function pending: the return address it would
/// put back is lost, so the title cannot go on. Said in the log and the
/// crash log before the process ends (`abort` runs no handler that would
/// write either, and a report of a silent exit has nothing to go on).
pub(crate) fn hook_return_lost(hook: &str) -> ! {
    let text = hook_return_lost_text(hook, std::thread::current().name());
    tracing::error!("{text}");
    ocean_bay_loader::log_crash(&text);
    std::process::abort();
}

fn hook_return_lost_text(hook: &str, thread: Option<&str>) -> String {
    format!(
        "ocean-bay: {hook} returned on thread {} with no call of it pending (its return address is lost); ending",
        thread.unwrap_or("?")
    )
}

#[cfg(test)]
mod hook_return_lost_tests {
    #[test]
    fn the_crash_log_names_the_hook_and_the_thread() {
        let text = super::hook_return_lost_text("the map camera hook", Some("title 7"));
        assert!(
            text.starts_with("ocean-bay: the map camera hook returned on thread title 7 "),
            "{text}"
        );
        assert!(super::hook_return_lost_text("x", None).contains("thread ?"));
    }
}
