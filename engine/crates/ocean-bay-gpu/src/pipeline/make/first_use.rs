// SPDX-License-Identifier: GPL-3.0-or-later
// Reuse previous draws and dispatches from this backend only. Alternate the
// histories so long graphics traces cannot bury early compute work.
pub(super) type Ranks = std::collections::HashMap<String, usize>;

pub(super) fn ranks(graphics: &[String], compute: &str) -> Ranks {
    let mut ranks = Ranks::new();
    let mut draws = graphics.iter().map(String::as_str);
    let mut dispatches = compute.lines().map(str::trim).take(8000);
    loop {
        let pair = [draws.next(), dispatches.next()];
        if pair == [None, None] {
            return ranks;
        }
        for key in pair.into_iter().flatten() {
            if key.len() == 32 && key.bytes().all(|c| c.is_ascii_hexdigit()) {
                let pos = ranks.len();
                ranks.entry(key.to_owned()).or_insert(pos);
            }
        }
    }
}
