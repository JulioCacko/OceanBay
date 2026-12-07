//! The title's achievements, kept on this machine.
//!
//! Offline there is no service to record an unlock, but the title still asks
//! for it: its Xbox services library requests a token for a `POST` to the
//! achievements service, and the request's body names the achievement and how
//! far it is (`{"achievements":[{"id":"1","percentComplete":100}]}`). The
//! token request ([`crate::modules::xuser`]) hands every such body to
//! [`observe`]; nothing is sent anywhere.
//!
//! What is known is kept in `achievements.txt` beside the saves, a line an
//! achievement: its id, its percentage and when it reached 100 (seconds since
//! 1970, 0 while it has not), tabs between. A percentage never goes down and
//! the time is set once. The launcher reads the same file.
//!
//! An unlock shows a toast for a few seconds ([`ocean_bay_gpu::overlay`]).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use ocean_bay_gpu::overlay::{self, Band, Panel, Row, Span, Tone};

/// The achievements, a line each in the order the title lists them, its
/// fields between tabs: the service's id (`-` while no unlock has shown which
/// it is), the name, the title's description of it, the tier (Bronze to
/// Platinum; empty where not known) and the gamerscore (`15G`; empty where
/// not known).
const TABLE: &str = include_str!("../../../assets/achievements/achievements.txt");

/// The achievements' pictures, in the table's order: each [`ICON`] pixels a
/// side, RGB, rows top to bottom.
const ICONS: &[u8] = include_bytes!("../../../assets/achievements/icons.rgb");
const ICON: usize = 64;

/// How long a toast stays, the time it takes to leave
/// ([`overlay::toast_leaves`]) included.
const TOAST: Duration = Duration::from_secs(5);

/// An achievement's percentage and when it was unlocked (0: not yet).
type Progress = (u8, u64);

struct State {
    path: PathBuf,
    known: BTreeMap<String, Progress>,
    toasts: Sender<String>,
}

static STATE: OnceLock<Mutex<State>> = OnceLock::new();

/// The name of the achievement the service calls `id`, if the table has it.
pub fn name(id: &str) -> Option<&'static str> {
    row(id).map(|r| r.name)
}

/// A line of the table: its place in it, and its fields.
struct Listed {
    at: usize,
    name: &'static str,
    about: &'static str,
    score: &'static str,
}

/// The table's line for the achievement the service calls `id`.
fn row(id: &str) -> Option<Listed> {
    if id == "-" {
        return None;
    }
    TABLE.lines().enumerate().find_map(|(at, line)| {
        let mut fields = line.split('\t');
        (fields.next()? == id).then_some(())?;
        Some(Listed { at, name: fields.next()?, about: fields.next().unwrap_or(""), score: fields.nth(1).unwrap_or("") })
    })
}

/// The picture of the table's line `at`.
fn icon(at: usize) -> Option<Vec<[u8; 3]>> {
    let bytes = ICONS.get(at * ICON * ICON * 3..(at + 1) * ICON * ICON * 3)?;
    Some(bytes.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect())
}

/// Reads `file`'s lines; one that does not parse is skipped.
fn parse(text: &str) -> BTreeMap<String, Progress> {
    text.lines()
        .filter_map(|line| {
            let mut parts = line.split('\t');
            let id = parts.next().filter(|id| !id.is_empty())?;
            let percent = parts.next()?.parse::<u8>().ok()?.min(100);
            let when = parts.next()?.parse().ok()?;
            Some((id.to_owned(), (percent, when)))
        })
        .collect()
}

/// Writes the file whole, through a new file renamed over it.
fn save(path: &Path, known: &BTreeMap<String, Progress>) -> std::io::Result<()> {
    let text: String = known.iter().map(|(id, (percent, when))| format!("{id}\t{percent}\t{when}\n")).collect();
    let new = path.with_extension("new");
    std::fs::write(&new, text)?;
    std::fs::rename(&new, path)
}

/// Every `(id, percentage)` an update's body names.
fn updates(body: &str) -> Vec<(String, u8)> {
    let Some(list) = body.split_once("\"achievements\"").map(|(_, rest)| rest) else {
        return Vec::new();
    };
    let value = |after: &str| -> String {
        after
            .trim_start_matches(|c: char| c == ':' || c == '"' || c.is_whitespace())
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect()
    };
    list.split("\"id\"")
        .skip(1)
        .filter_map(|entry| {
            let id = value(entry);
            let percent = value(entry.split_once("\"percentComplete\"")?.1).parse::<u32>().ok()?;
            (!id.is_empty()).then(|| (id, percent.min(100) as u8))
        })
        .collect()
}

/// Takes `updates` into `known` as of `now`: a percentage only rises, the
/// time is set when it first reaches 100. Returns the ids unlocked by it.
fn apply(known: &mut BTreeMap<String, Progress>, updates: &[(String, u8)], now: u64) -> (bool, Vec<String>) {
    let (mut changed, mut unlocked) = (false, Vec::new());
    for (id, percent) in updates {
        let entry = known.entry(id.clone()).or_insert((0, 0));
        if *percent > entry.0 {
            changed = true;
            entry.0 = *percent;
            if *percent == 100 && entry.1 == 0 {
                entry.1 = now;
                unlocked.push(id.clone());
            }
        }
    }
    (changed, unlocked)
}

/// The toast for an unlock: the achievement's picture with a heading (and
/// the gamerscore) and its name beside it, and the title's description of it
/// below. An id the table does not have yet: the heading and the id alone.
fn toast(id: &str) -> Panel {
    let span = |column, text: String, tone| Span { column, text, tone };
    let Some(listed) = row(id) else {
        return Panel {
            columns: 30,
            rows: vec![
                Row { band: Band::Plain, spans: vec![span(0, "Achievement unlocked".into(), Tone::Now)] },
                Row { band: Band::Plain, spans: vec![span(0, format!("Achievement {id}"), Tone::Heading)] },
            ],
        }
        .fit(30);
    };
    let heading = if listed.score.is_empty() {
        "Achievement unlocked".to_owned()
    } else {
        format!("Achievement unlocked  {}", listed.score)
    };
    // The text of the picture's row begins a gap past the picture (a column is 12 pixels).
    let beside = (ICON / 12 + 2) as u16;
    let lines = vec![span(beside, heading, Tone::Now), span(beside, listed.name.to_owned(), Tone::Heading)];
    let mut rows = match icon(listed.at) {
        Some(pixels) => vec![Row { band: Band::Image { width: ICON as u16, height: ICON as u16, pixels }, spans: lines }],
        None => lines.into_iter().map(|s| Row { band: Band::Plain, spans: vec![Span { column: 0, ..s }] }).collect(),
    };
    if !listed.about.is_empty() {
        rows.push(Row { band: Band::Plain, spans: vec![span(0, listed.about.to_owned(), Tone::Text)] });
    }
    Panel { columns: 30, rows }.fit(30)
}

/// Starts keeping the achievements in `path` (read now if it is there) and
/// the thread that shows the toasts, one after the other.
pub fn start(path: PathBuf) {
    let known = std::fs::read_to_string(&path).map(|t| parse(&t)).unwrap_or_default();
    let (toasts, queue) = channel::<String>();
    let unlocked = known.values().filter(|p| p.1 != 0).count();
    tracing::info!(path = %path.display(), unlocked, "achievements: kept on this machine");
    if STATE.set(Mutex::new(State { path, known, toasts })).is_err() {
        return;
    }
    let spawned = std::thread::Builder::new().name("ocean-bay-toast".into()).spawn(move || {
        for id in queue {
            // It slides in from the top, stays, and slides back out before it is taken away.
            overlay::show_toast(toast(&id));
            let leaves = Duration::from_secs_f32(overlay::TOAST_OUT);
            std::thread::sleep(TOAST - leaves);
            overlay::toast_leaves();
            std::thread::sleep(leaves);
            overlay::hide_toast();
        }
    });
    if let Err(e) = spawned {
        tracing::warn!("achievements: no toast thread: {e}");
    }
}

/// A request the title asked a token for: if it is an achievement update,
/// what it says is recorded and each unlock shown.
pub fn observe(url: &str, body: &[u8]) {
    if !url.contains("achievements.") || !url.ends_with("/update") {
        return;
    }
    let Some(state) = STATE.get() else { return };
    let updates = updates(&String::from_utf8_lossy(body));
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let mut state = state.lock().unwrap_or_else(|e| e.into_inner());
    let (changed, unlocked) = apply(&mut state.known, &updates, now);
    if !changed {
        return;
    }
    if let Err(e) = save(&state.path, &state.known) {
        tracing::warn!(path = %state.path.display(), "achievements: not saved: {e}");
    }
    for id in unlocked {
        tracing::info!(id, name = name(&id).unwrap_or("not in the table yet"), "achievement unlocked");
        let _ = state.toasts.send(id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_names_55_achievements_and_no_id_twice() {
        let rows: Vec<(&str, &str)> = TABLE.lines().filter_map(|l| l.split_once('\t')).collect();
        assert_eq!(rows.len(), 55);
        let mut ids: Vec<&str> = rows.iter().map(|r| r.0).filter(|id| *id != "-").collect();
        let known = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), known);
        assert_eq!(name("1"), Some("In The Beginning…"));
        assert_eq!(name("999"), None);
        assert_eq!(name("-"), None, "a line with no id yet answers no id");
        // Every line has its description, and a picture of the size the toast draws.
        assert!(TABLE.lines().all(|l| l.split('\t').nth(2).is_some_and(|about| !about.is_empty())));
        assert_eq!(ICONS.len(), 55 * ICON * ICON * 3);
        let listed = row("1").unwrap();
        assert_eq!(listed.about, "Enjoy a cocktail with a view on Ocean Beach");
        assert!(matches!(toast("1").rows[0].band, Band::Image { width: 64, height: 64, .. }));
    }

    #[test]
    fn an_update_body_gives_its_ids_and_percentages() {
        let body = r#"{"action":"progressUpdate","serviceConfigId":"00000000-0000-0000-0000-00007952987a","titleId":2035390074,"userId":"1","achievements":[{"id":"1","percentComplete":100},{"id": "27", "percentComplete": 40}]}"#;
        assert_eq!(updates(body), [("1".to_owned(), 100), ("27".to_owned(), 40)]);
        assert!(updates(r#"{"id":"1","percentComplete":100}"#).is_empty(), "no achievements list");
    }

    #[test]
    fn a_percentage_only_rises_and_the_time_is_set_once() {
        let mut known = BTreeMap::new();
        let up = |id: &str, p| [(id.to_owned(), p)];
        assert_eq!(apply(&mut known, &up("7", 40), 10), (true, vec![]));
        assert_eq!(apply(&mut known, &up("7", 20), 11), (false, vec![]));
        assert_eq!(apply(&mut known, &up("7", 100), 12), (true, vec!["7".to_owned()]));
        assert_eq!(apply(&mut known, &up("7", 100), 13), (false, vec![]));
        assert_eq!(known["7"], (100, 12));
    }

    #[test]
    fn the_file_comes_back_as_written() {
        let dir = std::env::temp_dir().join(format!("ocean-bay-achievements-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("achievements.txt");
        let known = BTreeMap::from([("1".to_owned(), (100, 1765000000)), ("27".to_owned(), (40, 0))]);
        save(&path, &known).unwrap();
        let read = parse(&std::fs::read_to_string(&path).unwrap());
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(read, known);
        assert!(parse("x\tnot a number\t0\n\n").is_empty());
    }
}
