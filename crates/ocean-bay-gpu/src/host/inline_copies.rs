//! Small buffer copies recorded on the graphics queue on a card that shares the system's
//! memory (upstream's Linux branch; `OCEAN_BAY_INLINE_SMALL_COPIES=1`), and the copy runs'
//! recording and counts they share with the copy queue's sends.

use super::*;

/// Maximum total bytes of buffer copies inlined onto the `GRAPHICS` queue
/// on UMA hosts to avoid cross-queue SDMA copies and fence waits.
pub(super) const INLINE_COPY_MAX_BYTES: u64 = 512 << 10;

/// Whether small non-readback buffer copies in `GRAPHICS` submissions inline
/// directly on the graphics queue (`OCEAN_BAY_INLINE_SMALL_COPIES=1`, UMA hosts
/// only; off by default). Off until an inlined copy is ordered against later
/// copies on the copy queue and against the compute queue: a copy-queue copy
/// to the same range, or a compute submission, can otherwise run before it.
pub(super) fn inline_small_copies(host: &Host) -> bool {
    static ASKED: OnceLock<bool> = OnceLock::new();
    *ASKED.get_or_init(|| std::env::var("OCEAN_BAY_INLINE_SMALL_COPIES").ok().as_deref() == Some("1")) && host.is_uma()
}

pub(super) fn copy_runs_emit(
    list: &ID3D12GraphicsCommandList,
    copies: &[CopyRef<'_>],
    run: &mut [usize],
    opt: bool,
    local: &mut [u64; 2 * COPY_CLASSES],
) {
    // SAFETY: `list` is an open command list and all source/dest buffers remain live until submission finishes.
    unsafe {
        if opt {
            if run.len() > 2 {
                run.sort_unstable_by_key(|&i| {
                    let c = &copies[i];
                    (c.to.as_raw() as usize, c.from.as_raw() as usize, c.at)
                });
            }
            let mut i = 0;
            while i < run.len() {
                let first = &copies[run[i]];
                let mut len = first.len;
                let to_raw = first.to.as_raw();
                let from_raw = first.from.as_raw();
                while i + 1 < run.len() {
                    let next = &copies[run[i + 1]];
                    if next.class as usize == first.class as usize
                        && next.to.as_raw() == to_raw
                        && next.from.as_raw() == from_raw
                        && first.at + len == next.at
                        && first.offset + len == next.offset
                    {
                        len += next.len;
                        i += 1;
                    } else {
                        break;
                    }
                }
                list.CopyBufferRegion(first.to, first.at, first.from, first.offset, len);
                local[2 * first.class as usize] += 1;
                local[2 * first.class as usize + 1] += len;
                i += 1;
            }
        } else {
            for &idx in run.iter() {
                let copy = &copies[idx];
                list.CopyBufferRegion(copy.to, copy.at, copy.from, copy.offset, copy.len);
                local[2 * copy.class as usize] += 1;
                local[2 * copy.class as usize + 1] += copy.len;
            }
        }
    }
}

pub(super) fn record_copy_stats(local: [u64; 2 * COPY_CLASSES], list_count: u64) {
    for (idx, val) in local.into_iter().enumerate() {
        if val != 0 {
            COPY_COUNTS[idx].fetch_add(val, Ordering::Relaxed);
        }
    }
    COPY_COUNTS[COPY_LIST_COUNT].fetch_add(list_count, Ordering::Relaxed);
}

impl Host {
    /// Records small non-readback copies directly onto the `GRAPHICS` queue
    /// on UMA hosts so no SDMA copy queue submission or cross-queue fence is needed.
    pub(super) fn copy_send_inline_graphics(&self, number: u64, copies: &[CopyRef<'_>]) -> bool {
        if copies.is_empty() {
            return true;
        }
        let mut runs = copy_runs(copies);
        if runs.is_empty() {
            return true;
        }
        let Some((lease, list)) = self.small_list() else {
            return false;
        };
        let Ok(list7) = list.cast::<ID3D12GraphicsCommandList7>() else {
            keep_small(number, (lease, list), Vec::new());
            return false;
        };
        self.graphics_send(crate::queues::SEND_COPIES, |_| false);
        crate::cardzones::layer(&list, true, "layer: inline UMA small buffer copies");
        let opt = crate::perf_flags::opt_copy_batch();
        let copy_between = D3D12_GLOBAL_BARRIER {
            SyncBefore: D3D12_BARRIER_SYNC_COPY,
            SyncAfter: D3D12_BARRIER_SYNC_COPY,
            AccessBefore: D3D12_BARRIER_ACCESS_COPY_DEST,
            AccessAfter: D3D12_BARRIER_ACCESS_COPY_DEST,
        };
        let between_group = D3D12_BARRIER_GROUP {
            Type: D3D12_BARRIER_TYPE_GLOBAL,
            NumBarriers: 1,
            Anonymous: D3D12_BARRIER_GROUP_0 { pGlobalBarriers: &copy_between },
        };
        let copy_after = D3D12_GLOBAL_BARRIER {
            SyncBefore: D3D12_BARRIER_SYNC_COPY,
            SyncAfter: D3D12_BARRIER_SYNC_ALL,
            AccessBefore: D3D12_BARRIER_ACCESS_COPY_DEST,
            AccessAfter: D3D12_BARRIER_ACCESS_COMMON,
        };
        let after_group = D3D12_BARRIER_GROUP {
            Type: D3D12_BARRIER_TYPE_GLOBAL,
            NumBarriers: 1,
            Anonymous: D3D12_BARRIER_GROUP_0 { pGlobalBarriers: &copy_after },
        };
        let mut local = [0u64; 2 * COPY_CLASSES];
        // SAFETY: `list` is open on a DIRECT allocator and all source/dest buffers stay alive until `number` finishes.
        let sent = unsafe {
            crate::submitzones::host(|| -> windows::core::Result<()> {
                for (r_idx, run) in runs.iter_mut().enumerate() {
                    if r_idx > 0 {
                        list7.Barrier(&[between_group]);
                    }
                    copy_runs_emit(&list, copies, run, opt, &mut local);
                }
                list7.Barrier(&[after_group]);
                crate::cardzones::layer_close(&list);
                list.Close()?;
                self.queues[crate::queues::GRAPHICS].ExecuteCommandLists(&[Some(list.cast()?)]);
                Ok(())
            })
        };
        if let Err(e) = sent {
            fail(format_args!("inline UMA copies could not be sent on the graphics queue ({e})"));
        }
        self.card_sent(crate::queues::GRAPHICS);
        keep_small(number, (lease, list), Vec::new());
        record_copy_stats(local, 0);
        true
    }
}
