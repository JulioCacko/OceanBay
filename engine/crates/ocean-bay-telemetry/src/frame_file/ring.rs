// Copyright (C) 2026 the Kelvaroq contributors.
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::VecDeque;
use std::fmt;
use std::io::{self, Write};
use std::sync::atomic::Ordering::{Acquire, Relaxed, Release};
use std::sync::atomic::{AtomicU64, AtomicUsize};

pub(crate) const CSV_HEADER: &str = concat!(
    "qpc_ticks,qpc_hz,swap_chain,generated,gpu_busy_ms,cpu_busy_ms,card_wait_unsent_ms,card_wait_sent_ms,",
    "render_sequence,guest_frame,host_draws_between_presents,dlss_evaluated_total,upscale_failed_total,",
    "upscale_recovered_total\n"
);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PresentRecord {
    pub(crate) ticks: i64,
    pub(crate) swap_chain: usize,
    pub(crate) generated: bool,
    pub(crate) line: u64,
    pub(crate) dispatch: Option<[u64; 3]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BusyRecord {
    pub(crate) line: u64,
    pub(crate) title: u64,
    pub(crate) draws: u64,
    pub(crate) gpu_us: Option<u32>,
    pub(crate) cpu_us: Option<u32>,
    pub(crate) unsent_us: Option<u32>,
    pub(crate) sent_us: Option<u32>,
}

const WORDS: usize = 6;

pub(crate) trait RingRecord: Copy {
    fn to_words(self) -> [u64; WORDS];
    fn from_words(words: [u64; WORDS]) -> Self;
}

impl RingRecord for PresentRecord {
    fn to_words(self) -> [u64; WORDS] {
        let [evaluated, failed, recovered] = self.dispatch.unwrap_or([NONE; 3]);
        [self.ticks as u64, self.swap_chain as u64, self.line << 1 | u64::from(self.generated), evaluated, failed, recovered]
    }

    fn from_words(words: [u64; WORDS]) -> Self {
        PresentRecord {
            ticks: words[0] as i64,
            swap_chain: words[1] as usize,
            generated: words[2] & 1 == 1,
            line: words[2] >> 1,
            dispatch: (words[3] != NONE).then_some([words[3], words[4], words[5]]),
        }
    }
}

const NONE: u64 = u64::MAX;

impl RingRecord for BusyRecord {
    fn to_words(self) -> [u64; WORDS] {
        let word = |us: Option<u32>| us.map_or(NONE, u64::from);
        let pair = |a: Option<u32>, b: Option<u32>| u64::from(a.unwrap_or(u32::MAX)) << 32 | u64::from(b.unwrap_or(u32::MAX));
        [self.line, word(self.gpu_us), word(self.cpu_us), pair(self.unsent_us, self.sent_us), self.title, self.draws]
    }

    fn from_words(words: [u64; WORDS]) -> Self {
        let us = |word: u64| u32::try_from(word).ok();
        let half = |half: u64| (half != u64::from(u32::MAX)).then_some(half as u32);
        BusyRecord {
            line: words[0],
            title: words[4],
            draws: words[5],
            gpu_us: us(words[1]),
            cpu_us: us(words[2]),
            unsent_us: half(words[3] >> 32),
            sent_us: half(words[3] & u64::from(u32::MAX)),
        }
    }
}

struct Ms(Option<u32>);

impl fmt::Display for Ms {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Some(us) => write!(f, "{}.{:03}", us / 1000, us % 1000),
            None => Ok(()),
        }
    }
}

struct Number(Option<u64>);

impl fmt::Display for Number {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Some(n) => n.fmt(f),
            None => Ok(()),
        }
    }
}

pub(crate) fn write_line(out: &mut impl Write, record: &PresentRecord, frequency: i64, busy: Option<&BusyRecord>) -> io::Result<()> {
    let (gpu, cpu, unsent, sent) = busy.map_or((None, None, None, None), |b| (b.gpu_us, b.cpu_us, b.unsent_us, b.sent_us));
    writeln!(
        out,
        "{},{},{:016X},{},{},{},{},{},{},{},{},{},{},{}",
        record.ticks,
        frequency,
        record.swap_chain,
        u8::from(record.generated),
        Ms(gpu),
        Ms(cpu),
        Ms(unsent),
        Ms(sent),
        Number((!record.generated).then_some(record.line)),
        Number(busy.map(|b| b.title)),
        Number(busy.map(|b| b.draws)),
        Number(record.dispatch.map(|v| v[0])),
        Number(record.dispatch.map(|v| v[1])),
        Number(record.dispatch.map(|v| v[2])),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_sequence_identifies_gaps_and_excludes_generated_frames() {
        let mut out = Vec::new();
        let mut record = PresentRecord { ticks: 10, swap_chain: 1, generated: false, line: 5, dispatch: None };
        write_line(&mut out, &record, 1000, None).unwrap();
        record.generated = true;
        write_line(&mut out, &record, 1000, None).unwrap();
        let text = String::from_utf8(out).unwrap();
        let rows: Vec<_> = text.lines().collect();
        assert_eq!(rows[0].split(',').nth(8), Some("5"));
        assert_eq!(rows[1].split(',').nth(8), Some(""));
        assert_eq!(CSV_HEADER.trim_end().split(',').count(), rows[0].split(',').count());
    }

    #[test]
    fn frame_metadata_round_trips_and_missing_data_stays_empty() {
        let busy = BusyRecord { line: 5, title: 77, draws: 9123, gpu_us: Some(12000), cpu_us: None, unsent_us: None, sent_us: None };
        assert_eq!(BusyRecord::from_words(busy.to_words()), busy);
        let record = PresentRecord { ticks: 10, swap_chain: 1, generated: false, line: 5, dispatch: None };
        let mut out = Vec::new();
        write_line(&mut out, &record, 1000, Some(&busy)).unwrap();
        write_line(&mut out, &record, 1000, None).unwrap();
        let text = String::from_utf8(out).unwrap();
        let rows: Vec<_> = text.lines().collect();
        assert_eq!(rows[0].split(',').skip(9).collect::<Vec<_>>(), vec!["77", "9123", "", "", ""]);
        assert_eq!(rows[1].split(',').skip(9).collect::<Vec<_>>(), vec!["", "", "", "", ""]);
    }

    #[test]
    fn dispatch_counters_do_not_depend_on_delayed_gpu_timings() {
        let ring = PresentRing::new(2);
        for dispatch in [None, Some([0, 0, 0]), Some([1 << 34, 5, 4])] {
            let record = PresentRecord { ticks: 10, swap_chain: 1, generated: false, line: 5, dispatch };
            assert!(ring.push(record));
            assert_eq!(ring.pop(), Some(record));
            let mut out = Vec::new();
            write_line(&mut out, &record, 1000, None).unwrap();
            let line = String::from_utf8(out).unwrap();
            let counters = line.trim_end().split(',').skip(11).collect::<Vec<_>>();
            match dispatch {
                None => assert_eq!(counters, ["", "", ""]),
                Some(values) => assert_eq!(counters, values.map(|n| n.to_string())),
            }
        }
    }
}

pub(crate) fn take_figures(figures: &mut VecDeque<BusyRecord>, record: &PresentRecord) -> Option<BusyRecord> {
    if record.generated {
        return None;
    }
    while figures.front().is_some_and(|f| f.line < record.line) {
        figures.pop_front();
    }
    if figures.front().is_some_and(|f| f.line == record.line) { figures.pop_front() } else { None }
}

pub(crate) fn release(record: &PresentRecord, figures: &mut VecDeque<BusyRecord>, may_hold: bool) -> Option<Option<BusyRecord>> {
    let busy = take_figures(figures, record);
    if busy.is_none() && !record.generated && figures.is_empty() && may_hold {
        return None;
    }
    Some(busy)
}

struct RingSlot {
    sequence: AtomicUsize,
    words: [AtomicU64; WORDS],
}

pub(crate) struct Ring<T> {
    slots: Box<[RingSlot]>,
    tail: AtomicUsize,
    head: AtomicUsize,
    lost: AtomicU64,
    kind: std::marker::PhantomData<fn() -> T>,
}

pub(crate) type PresentRing = Ring<PresentRecord>;
pub(crate) type BusyRing = Ring<BusyRecord>;

impl<T: RingRecord> Ring<T> {
    pub(crate) fn new(capacity: usize) -> Ring<T> {
        assert!(capacity.is_power_of_two(), "the ring's capacity is a power of two");
        let slots = (0..capacity).map(|i| RingSlot { sequence: AtomicUsize::new(i), words: Default::default() }).collect();
        Ring {
            slots,
            tail: AtomicUsize::new(0),
            head: AtomicUsize::new(0),
            lost: AtomicU64::new(0),
            kind: std::marker::PhantomData,
        }
    }

    fn slot_at(&self, position: usize) -> &RingSlot {
        &self.slots[position & (self.slots.len() - 1)]
    }

    pub(crate) fn push(&self, record: T) -> bool {
        let mut position = self.tail.load(Relaxed);
        loop {
            let slot = self.slot_at(position);
            let turn = slot.sequence.load(Acquire).wrapping_sub(position) as isize;
            if turn == 0 {
                match self.tail.compare_exchange_weak(position, position.wrapping_add(1), Relaxed, Relaxed) {
                    Ok(_) => {
                        for (word, value) in slot.words.iter().zip(record.to_words()) {
                            word.store(value, Relaxed);
                        }
                        slot.sequence.store(position.wrapping_add(1), Release);
                        return true;
                    }
                    Err(now) => position = now,
                }
            } else if turn < 0 {
                self.lost.fetch_add(1, Relaxed);
                return false;
            } else {
                position = self.tail.load(Relaxed);
            }
        }
    }

    pub(crate) fn pop(&self) -> Option<T> {
        let mut position = self.head.load(Relaxed);
        loop {
            let slot = self.slot_at(position);
            let turn = slot.sequence.load(Acquire).wrapping_sub(position.wrapping_add(1)) as isize;
            if turn == 0 {
                match self.head.compare_exchange_weak(position, position.wrapping_add(1), Relaxed, Relaxed) {
                    Ok(_) => {
                        let record = T::from_words(slot.words.each_ref().map(|word| word.load(Relaxed)));
                        slot.sequence.store(position.wrapping_add(self.slots.len()), Release);
                        return Some(record);
                    }
                    Err(now) => position = now,
                }
            } else if turn < 0 {
                return None;
            } else {
                position = self.head.load(Relaxed);
            }
        }
    }

    pub(crate) fn dropped_count(&self) -> u64 {
        self.lost.load(Relaxed)
    }
}
