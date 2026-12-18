//! Each tick: look at the game, let the brain decide, do it.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

use windows_sys::Win32::System::Diagnostics::Debug::MessageBeep;
use windows_sys::Win32::System::SystemInformation::GetTickCount64;
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

use crate::brain::{self, Act, Holder, Kind, Look, Season, SpellKind};
use crate::config::Config;
use crate::game::{self, Natives, bool_arg, f32_arg, id, u32_arg};
use crate::rain::{self, RainFix};
use crate::state::{self, State};
use crate::{dlog, log};

/// The story-mission controller script: loaded while a story mission runs (VIper's finding).
const MISSION_CONTROLLER: u32 = 0xB63F_E7D7;
const MISSION_CHECK_MS: u64 = 500;
const DATA_CHECK_MS: u64 = 1_000;
/// How often the rain fix looks at the weather type table (a load makes it again).
const RAIN_CHECK_MS: u64 = 2_000;
/// In a fair spell, how often the season is checked (a mission may have changed it).
const FAIR_SEASON_CHECK_MS: u64 = 10_000;
/// A gap in the game timer longer than this (a pause, a load) doesn't count as play time.
const MAX_TICK_GAP_MS: u64 = 2_000;
/// How often the weather is written to the state file (and at every change).
const STATE_SAVE_MS: u64 = 15_000;
/// The game's own transition runs this much longer than the mod's blend, so the hold lands while
/// it is still (just) running: the weather never falls back to the old one in between.
const TRANSITION_STRETCH: f32 = 1.03;
/// Development tour: the rain and storm types, each blended to and held for a while, with the rain
/// that reaches the camera measured.
const TOUR: &[&str] = &[
    "am_drizzle", "am_shower", "am_rain", "am_heavyrain", "am_thunder", "am_thunder_lightning", "am_thunder_storm",
    "am_tropical_storm", "am_hurricane", "am_rain_su", "am_heavyrain_su", "am_thunder_storm_su", "am_thunder_storm_au",
    "am_tropical_storm_au",
];
const TOUR_BLEND_MS: u64 = 15_000;
const TOUR_HOLD_MS: u64 = 45_000;

/// The development tour's progress.
struct Tour {
    step: usize,
    /// When this type's blend started (game timer ms).
    started: u64,
    held: bool,
    samples: Vec<f32>,
    results: Vec<(String, f32, f32)>,
}

pub struct Runtime {
    pub cfg: Config,
    pub n: Natives,
    pub eng: game::Engine,
    seed: u64,
    possible: bool,
    pub weather: Option<brain::Engine>,
    pub index: HashMap<Kind, i32>,
    /// The season fair spells put the game on: the chapter reached's.
    fair_season: Option<Season>,
    data_ready: bool,
    last_data_check: u64,
    hold_by_engine: bool,
    clear_by_engine: bool,
    last_mission_check: u64,
    in_mission: bool,
    mission_known: bool,
    last_fair_check: u64,
    last_status: u64,
    last_idle: Option<brain::Idle>,
    last_spell: Option<(SpellKind, i64)>,
    keys_down: [bool; 5],
    ticks: u64,
    first_tick_logged: bool,
    last_weather_logged: (u32, u32),
    bad_from_logged: bool,
    checked_from: Option<(u32, bool)>,
    tour: Option<Tour>,
    next_flash: u64,
    last_rain_logged: f32,
    rain: RainFix,
    rain_fx: crate::rain_fx::RainFx,
    /// Whether the rain fix last made rain fall (free roam) or gave the presets back (a mission).
    rain_fixing: bool,
    last_rain_check: u64,
    rain_problem_logged: bool,
    last_clock_min: Option<i64>,
    /// The weather clock: weather ms of play (carried over restarts in the state file).
    weather_ms: u64,
    last_timer: Option<u64>,
    state_path: Option<PathBuf>,
    /// The saved weather, until the engine starts and carries on from it.
    pending: Option<brain::Saved>,
    last_state_save: u64,
}

/// Game memory for the rain fix: guarded reads and an atomic swap.
struct GameMem;

impl rain::Mem for GameMem {
    fn u32(&self, addr: usize) -> Option<u32> {
        game::read(addr)
    }
    fn ptr(&self, addr: usize) -> Option<usize> {
        game::read(addr)
    }
    fn f32(&self, addr: usize) -> Option<f32> {
        game::read(addr)
    }
    fn swap(&mut self, addr: usize, old: usize, new: usize) -> bool {
        game::cas_ptr(addr, old, new)
    }
}

static RT: Mutex<Option<Runtime>> = Mutex::new(None);

fn hours(min: i64) -> String {
    format!("{}h{:02}", min.max(0) / 60, min.max(0) % 60)
}

impl Runtime {
    pub fn new(cfg: Config, n: Natives, eng: game::Engine, seed: u64) -> Runtime {
        Runtime {
            cfg,
            n,
            eng,
            seed,
            possible: false,
            weather: None,
            index: HashMap::new(),
            fair_season: None,
            data_ready: false,
            last_data_check: 0,
            hold_by_engine: false,
            clear_by_engine: false,
            last_mission_check: 0,
            in_mission: false,
            mission_known: false,
            last_fair_check: 0,
            last_status: 0,
            last_idle: None,
            last_spell: None,
            keys_down: [false; 5],
            ticks: 0,
            first_tick_logged: false,
            last_weather_logged: (0, 0),
            bad_from_logged: false,
            checked_from: None,
            tour: None,
            next_flash: 0,
            last_rain_logged: -1.0,
            rain: RainFix::default(),
            rain_fx: crate::rain_fx::RainFx::default(),
            rain_fixing: false,
            last_rain_check: 0,
            rain_problem_logged: false,
            last_clock_min: None,
            weather_ms: 0,
            last_timer: None,
            state_path: None,
            pending: None,
            last_state_save: 0,
        }
    }

    /// Reads where the weather was when the game last ran (`path`, the state file), to carry on.
    pub fn load_state(&mut self, path: PathBuf) {
        match std::fs::read_to_string(&path).ok().map(|t| state::parse(&t)) {
            Some(Some(s)) => {
                self.weather_ms = s.weather_ms;
                self.pending = Some(s.saved);
                log!("weather state found: carrying on where the weather was");
            }
            Some(None) => log!("{} is not a state the mod wrote: the weather starts afresh", path.display()),
            None => log!("no weather state yet: the weather starts partway through a spell"),
        }
        self.state_path = Some(path);
    }

    /// Writes where the weather is to the state file.
    fn save_state(&mut self, now: u64) {
        self.last_state_save = now.max(1);
        let (Some(path), Some(w)) = (self.state_path.as_ref(), self.weather.as_ref()) else { return };
        let text = state::to_text(&State { weather_ms: self.weather_ms, saved: w.saved() });
        let tmp = path.with_extension("state.tmp");
        if std::fs::write(&tmp, text).is_err() || std::fs::rename(&tmp, path).is_err() {
            dlog!("the weather state could not be written to {}", path.display());
        }
    }

    /// Weather minutes per real minute of play (twice as many with the development fast clock).
    fn speed(&self) -> u64 {
        brain::WEATHER_MINUTES_PER_REAL_MINUTE * if self.fast() { 2 } else { 1 }
    }

    /// Weather minutes as real minutes of play, for the log.
    fn real(&self, weather_min: i64) -> String {
        let m = weather_min.max(0) as u64 / self.speed();
        if m >= 60 { format!("{}h{:02}", m / 60, m % 60) } else { format!("{m} min") }
    }

    /// The weather clock: play time, counted from the game timer while the game runs and
    /// `counting` (in the world: not the menus or a loading screen; a pause adds nothing either),
    /// carried over restarts. Never goes back.
    fn weather_clock(&mut self, now_ms: u64, counting: bool) -> i64 {
        if let Some(prev) = self.last_timer {
            let d = now_ms.wrapping_sub(prev);
            if counting && d > 0 && d <= MAX_TICK_GAP_MS {
                self.weather_ms += d * self.speed();
            }
        }
        self.last_timer = Some(now_ms);
        (self.weather_ms / 60_000) as i64
    }

    /// What this build allows (before the game's data is loaded). `false`: nothing to do.
    pub fn prepare(&mut self) -> bool {
        self.hold_by_engine =
            self.eng.reset_forced_fn.is_some() && self.eng.set_now_persist_fn.is_some() && self.eng.index_fn.is_some();
        self.clear_by_engine = self.eng.clear_persist_fn.is_some();
        let can_step = self.n.has(id::SET_CURR_WEATHER_STATE) && self.n.has(id::GET_CURR_WEATHER_STATE);
        let can_hold = self.hold_by_engine || self.n.has(id::SET_WEATHER_TYPE);
        let can_clear = self.clear_by_engine || self.n.has(id::CLEAR_WEATHER_TYPE_PERSIST);
        // The game's blend stores the weather indices unchecked: every weather must be checked first.
        let can_check = self.eng.index_fn.is_some();
        let can_clock = [id::GET_CLOCK_MINUTES, id::GET_CLOCK_HOURS, id::GET_CLOCK_DAY_OF_MONTH, id::GET_CLOCK_MONTH, id::GET_CLOCK_YEAR]
            .iter()
            .all(|&i| self.n.has(i));
        log!(
            "holding the weather: {}; letting go: {}; who holds it: {}; weathers checkable: {}; game clock: {}",
            if self.n.has(id::SET_WEATHER_TYPE) { "script command" } else if can_hold { "engine" } else { "NOT POSSIBLE" },
            if self.n.has(id::CLEAR_WEATHER_TYPE_PERSIST) { "script command" } else if can_clear { "engine" } else { "NOT POSSIBLE" },
            if self.eng.persist.is_some() { "readable" } else { "not readable" },
            if can_check { "yes" } else { "no" },
            if can_clock { "readable" } else { "NOT READABLE" },
        );
        if !self.n.has(id::SET_SEASON_AND_CYCLE) || !self.n.has(id::GET_SEASON) || !self.n.has(id::GET_SEASON_CYCLE) {
            log!("season commands missing: fair spells use whatever season the game is on");
        }
        if self.eng.threads.is_none() {
            log!("story missions can't be told apart in this build: the mod changes the weather in missions too");
        }
        self.possible = can_step && can_hold && can_clear && can_check && can_clock;
        if self.possible {
            log!(
                "weather spells: {}% fair (the game's own weather for the chapter reached), the rest unsettled; spells of {} to {} minutes of play; variance {}{}",
                self.cfg.fair_share,
                self.cfg.spell_minutes_min,
                self.cfg.spell_minutes_max,
                self.cfg.variance.name(),
                if self.fast() { "; DEVELOPMENT FAST CLOCK: the weather runs twice as fast" } else { "" }
            );
        } else {
            log!("the mod can't run in this build (a command or engine function it needs is missing)");
        }
        self.possible
    }

    fn fast(&self) -> bool {
        self.cfg.dev && self.cfg.dev_fast
    }

    fn season(&mut self) -> (u32, u32) {
        // SAFETY: no arguments.
        unsafe { (self.n.u32(id::GET_SEASON, &[]).unwrap_or(0), self.n.u32(id::GET_SEASON_CYCLE, &[]).unwrap_or(0)) }
    }

    /// Once the game's weather data is loaded: which weathers it has; the engine starts.
    fn resolve_data(&mut self, now: u64) {
        if self.data_ready || now.wrapping_sub(self.last_data_check) < DATA_CHECK_MS && self.last_data_check != 0 {
            return;
        }
        self.last_data_check = now.max(1);
        let types = self.eng.weather_types();
        if types.is_empty() || self.eng.weather_index(Kind::Sunny.hash()).is_none() && self.eng.weather_index(Kind::Clear.hash()).is_none() {
            return; // not loaded yet
        }
        let (season, cycle) = self.season();
        if season == 0 && self.n.has(id::GET_SEASON) {
            return; // the season isn't loaded yet either
        }
        self.data_ready = true;
        let names: Vec<String> = types.iter().map(|&h| format!("{} ({h:#010x})", brain::hash_name(h))).collect();
        log!("the game's weather is loaded: {} types: {}", types.len(), names.join(", "));
        let table = self.eng.season_table();
        if !table.is_empty() {
            let list: Vec<String> = table
                .iter()
                .map(|(s, cycles)| {
                    format!(
                        "{} [{}]",
                        brain::season_name(*s, 0).split(' ').next().unwrap_or("?"),
                        cycles.iter().map(|c| format!("{c:#010x}")).collect::<Vec<_>>().join(" ")
                    )
                })
                .collect();
            dlog!("the game's seasons and their cycles: {}", list.join("; "));
        }
        if self.cfg.dev {
            let presets = self.eng.sky_presets();
            let mut groups: Vec<(usize, Vec<String>)> = Vec::new();
            for (i, (h, p)) in presets.iter().enumerate() {
                let n = brain::hash_name(*h);
                let label = format!("#{i} {n}");
                match groups.iter_mut().find(|(gp, _)| gp == p) {
                    Some((_, v)) => v.push(label),
                    None => groups.push((*p, vec![label])),
                }
            }
            let rain_preset = presets.get(36).map(|x| x.1);
            log!("sky presets: {} weather types share {} presets", presets.len(), groups.len());
            for (gi, (p, v)) in groups.iter().enumerate() {
                log!("  preset {gi}{}: {}", if Some(*p) == rain_preset { " (am_rain's)" } else { "" }, v.join(", "));
            }
        }
        // Fair spells: the season of the chapter the save has reached (the game's own weather for
        // where you are in the story).
        self.fair_season = self.chapter_season(season, cycle);
        log!(
            "the save is on {} ({season:#010x}/{cycle:#010x}); fair spells use {}",
            brain::season_name(season, cycle),
            self.fair_season.map_or("the game's season as it is (no chapter reached yet)", |s| s.name)
        );
        self.ensure_fair_season();
        let mut available = Vec::new();
        for k in Kind::ALL {
            if let Some(i) = self.eng.weather_index(k.hash()) {
                self.index.insert(k, i);
                available.push(k);
            }
        }
        let missing: Vec<&str> = Kind::ALL.iter().filter(|k| !available.contains(k)).map(|k| k.name()).collect();
        log!(
            "weathers the mod can use: {}{}",
            available.iter().map(|k| k.name()).collect::<Vec<_>>().join(", "),
            if missing.is_empty() { String::new() } else { format!("; not in this game: {}", missing.join(", ")) }
        );
        if available.iter().filter(|k| !k.is_fair()).count() >= 3 {
            let per = brain::WEATHER_MINUTES_PER_REAL_MINUTE;
            let tuning = brain::Tuning::new(
                self.cfg.variance,
                self.cfg.hurricanes,
                self.cfg.fair_share,
                (self.cfg.spell_minutes_min * per, self.cfg.spell_minutes_max * per),
                self.fast(),
            );
            let mut engine = brain::Engine::new(tuning, self.seed, available);
            let clock_min = (self.weather_ms / 60_000) as i64;
            if let Some(saved) = self.pending.take() {
                if engine.restore(saved, clock_min) {
                    let spell = engine.spell.unwrap();
                    log!(
                        "carrying on: {} ({} left){}",
                        spell.kind.name(),
                        self.real(spell.end_min - clock_min),
                        engine.current.filter(|_| spell.kind != SpellKind::Fair).map_or(String::new(), |k| format!(
                            ", {} ({} left)",
                            k.name(),
                            self.real(engine.current_end_min - clock_min)
                        ))
                    );
                } else {
                    log!("the saved weather doesn't fit the settings now: a new spell starts");
                }
            }
            // Coming in: the weather is there at once (a new spell starts partway through).
            engine.snap_next();
            if let Some(k) = self.cfg.force {
                if engine.available.contains(&k) {
                    engine.forced = Some(k);
                    log!("force = {}: holding it all the time instead of the spells", k.name());
                } else {
                    log!("force = {}: not in this game, the spells run instead", k.name());
                }
            }
            self.weather = Some(engine);
            log!("weather spells: running");
            if self.cfg.dev && self.cfg.dev_tour && self.eng.rain.is_some() {
                self.tour = Some(Tour { step: 0, started: 0, held: false, samples: Vec::new(), results: Vec::new() });
                log!(
                    "TOUR: {} rain and storm types, each blended to and held {} s while the rain at the camera is measured (about {} minutes). Stay outside in free roam. The spells start after it.",
                    TOUR.len(),
                    TOUR_HOLD_MS / 1000,
                    (TOUR.len() as u64 * (TOUR_BLEND_MS + TOUR_HOLD_MS)).div_ceil(60_000)
                );
            }
        } else {
            log!("weather spells: OFF (fewer than three usable weathers)");
        }
    }

    // --- Reading the game --------------------------------------------------------------------------

    fn now_ms(&mut self) -> u64 {
        // SAFETY: on the tick (a game script thread); no arguments.
        match unsafe { self.n.u32(id::GET_GAME_TIMER, &[]) } {
            Some(t) => t as u64,
            None => unsafe { GetTickCount64() },
        }
    }

    /// The game's clock in in-game minutes (only to notice loads), and the hour (night fog).
    fn game_clock(&mut self) -> (i64, u32) {
        // SAFETY: no arguments.
        let (y, mo, d, h, mi) = unsafe {
            (
                self.n.u32(id::GET_CLOCK_YEAR, &[]).unwrap_or(0),
                self.n.u32(id::GET_CLOCK_MONTH, &[]).unwrap_or(0),
                self.n.u32(id::GET_CLOCK_DAY_OF_MONTH, &[]).unwrap_or(0),
                self.n.u32(id::GET_CLOCK_HOURS, &[]).unwrap_or(12).min(23),
                self.n.u32(id::GET_CLOCK_MINUTES, &[]).unwrap_or(0).min(59),
            )
        };
        (brain::clock_minutes(y, mo, d, h, mi), h)
    }

    fn weather_state(&mut self) -> (u32, u32, f32) {
        let mut out = [0u64; 3];
        let p = out.as_mut_ptr() as u64;
        // SAFETY: three writable slots of ours (the command writes 4 bytes through each).
        let r = unsafe { self.n.call(id::GET_CURR_WEATHER_STATE, &[p, p + 8, p + 16]) };
        if r.is_none() {
            return (0, 0, 0.0);
        }
        (out[0] as u32, out[1] as u32, f32::from_bits(out[2] as u32))
    }

    fn quiet(&mut self) -> bool {
        // SAFETY: no arguments.
        unsafe {
            self.n.bool(id::IS_SCREEN_FADED_OUT).unwrap_or(false)
                || self.n.bool(id::GET_IS_LOADING_SCREEN_ACTIVE).unwrap_or(false)
                || self.n.bool(id::IS_PLAYER_SWITCH_IN_PROGRESS).unwrap_or(false)
        }
    }

    fn check_mission(&mut self, now: u64) {
        if now.wrapping_sub(self.last_mission_check) < MISSION_CHECK_MS && self.last_mission_check != 0 {
            return;
        }
        self.last_mission_check = now.max(1);
        let Some(scripts) = self.eng.running_scripts() else {
            if self.mission_known {
                log!("the script table stopped being readable: missions can't be told apart now");
            }
            self.mission_known = false;
            self.in_mission = false;
            return;
        };
        if !self.mission_known {
            log!("script table readable: {} scripts running", scripts.len());
        }
        self.mission_known = true;
        let m = scripts.contains(&MISSION_CONTROLLER);
        if m != self.in_mission {
            log!("{}", if m { "story mission started: the mission's weather plays" } else { "story mission over" });
        }
        self.in_mission = m;
    }

    /// The rain fix: rain weathers with dry presets get the game's own rainy ones in free roam,
    /// and story missions get the game's presets back (at once when one starts).
    fn rain_fix(&mut self, now: u64) {
        if !self.cfg.rain_fix || !self.data_ready {
            return;
        }
        let fix = !self.in_mission;
        if fix == self.rain_fixing && now.wrapping_sub(self.last_rain_check) < RAIN_CHECK_MS && self.last_rain_check != 0 {
            return;
        }
        self.last_rain_check = now.max(1);
        self.rain_fixing = fix;
        let Some((table, count)) = self.eng.type_table() else { return };
        let r = self.rain.update(&mut GameMem, table, count, fix);
        if let Some(p) = r.problem {
            if !self.rain_problem_logged {
                self.rain_problem_logged = true;
                log!("rain fix: {p}");
            }
        }
        if !r.fixed.is_empty() {
            log!("rain fix: {} rain weathers given the game's own rainy presets (theirs were dry)", r.fixed.len());
            if self.cfg.dev {
                let types = self.eng.weather_types();
                let list: Vec<String> = r
                    .fixed
                    .iter()
                    .map(|&(i, k)| format!("#{i} {} ({})", types.get(i).map_or("?".into(), |&h| brain::hash_name(h)), brain::hash_name(k)))
                    .collect();
                dlog!("rain fix: {}", list.join(", "));
            }
        }
        if r.restored > 0 {
            log!("rain fix: the game's own presets back for the story mission ({} types)", r.restored);
        }
        if r.dropped > 0 {
            dlog!("rain fix: the game wrote {} of the presets again (a load?)", r.dropped);
        }
    }

    fn holder(&self) -> Holder {
        let Some(p) = self.eng.persisting() else { return Holder::Unknown };
        if p < 0 {
            return Holder::Nobody;
        }
        let held = self.weather.as_ref().and_then(|w| w.held);
        match held.and_then(|k| self.index.get(&k)) {
            Some(&i) if i == p => Holder::Us,
            _ => Holder::Other,
        }
    }

    // --- Doing ----------------------------------------------------------------------------------------

    fn release(&mut self) {
        // The game's own command first: it finds where the natural cycle should be, blends there
        // and then clears the hold. The engine call (an abrupt clear) is the fallback.
        // SAFETY: no arguments.
        let by_command =
            self.n.has(id::CLEAR_WEATHER_TYPE_PERSIST) && unsafe { self.n.call(id::CLEAR_WEATHER_TYPE_PERSIST, &[]) }.is_some();
        if !by_command && self.clear_by_engine {
            self.eng.clear();
        }
    }

    /// Starts the game's own transition to weather `hash` over `secs` (a hash the game has).
    fn transition(&mut self, hash: u32, secs: f32) {
        // SAFETY: (u32 weather, bool now, bool hold, bool blend, f32 seconds, bool flags, bool):
        // with blend and seconds, the game's forced transition to the type.
        unsafe {
            self.n.call(
                id::SET_WEATHER_TYPE,
                &[u32_arg(hash), bool_arg(false), bool_arg(false), bool_arg(true), f32_arg(secs.max(0.5)), bool_arg(false), bool_arg(false)],
            )
        };
    }

    /// Holds weather `hash` now (a hash the game has).
    fn hold_hash(&mut self, hash: u32) {
        // SAFETY: (u32 weather, bool now, bool hold, bool blend, f32 seconds, bool flags, bool).
        unsafe {
            self.n.call(
                id::SET_WEATHER_TYPE,
                &[u32_arg(hash), bool_arg(true), bool_arg(true), bool_arg(false), f32_arg(0.0), bool_arg(false), bool_arg(false)],
            )
        };
    }

    /// The development tour, one tick. `true` while it runs (the spells wait).
    fn tour_tick(&mut self, l: &Look) -> bool {
        let Some(mut tour) = self.tour.take() else { return false };
        if l.busy || l.quiet {
            self.tour = Some(tour);
            return true;
        }
        let rain = self.eng.rain_now().unwrap_or(0.0);
        loop {
            let Some(name) = TOUR.get(tour.step) else {
                let mut r = tour.results.clone();
                r.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
                log!("TOUR done. Rain at the camera while held (average / most), wettest first:");
                for (n, avg, max) in &r {
                    log!("  {n:24} {avg:.2} / {max:.2}");
                }
                self.release();
                log!("TOUR: weather handed back; the spells start now");
                return false;
            };
            let hash = brain::joaat(name);
            if self.eng.weather_index(hash).is_none() {
                log!("TOUR: {name} is not in this game, skipped");
                tour.step += 1;
                continue;
            }
            if tour.started == 0 {
                tour.started = l.now_ms.max(1);
                tour.held = false;
                tour.samples.clear();
                self.transition(hash, TOUR_BLEND_MS as f32 / 1000.0 * TRANSITION_STRETCH);
                log!("TOUR {}/{}: blending to {name}", tour.step + 1, TOUR.len());
                break;
            }
            let age = l.now_ms.saturating_sub(tour.started);
            if !tour.held && age >= TOUR_BLEND_MS {
                self.hold_hash(hash);
                tour.held = true;
            }
            if tour.held {
                tour.samples.push(rain);
            }
            if age >= TOUR_BLEND_MS + TOUR_HOLD_MS {
                let n = tour.samples.len().max(1) as f32;
                let avg = tour.samples.iter().sum::<f32>() / n;
                let max = tour.samples.iter().cloned().fold(0.0f32, f32::max);
                log!("TOUR {}/{}: {name}: rain at the camera {avg:.2} on average, {max:.2} at most", tour.step + 1, TOUR.len());
                tour.results.push((name.to_string(), avg, max));
                tour.step += 1;
                tour.started = 0;
                continue;
            }
            break;
        }
        self.tour = Some(tour);
        true
    }

    /// Lightning now and then while the mod holds a thundery weather.
    fn lightning(&mut self, l: &Look) {
        let stormy = self.weather.as_ref().and_then(|w| w.held).is_some_and(|k| k.is_stormy());
        if !stormy || l.busy || l.quiet || !self.n.has(id::FORCE_LIGHTNING_FLASH) {
            self.next_flash = 0;
            return;
        }
        if self.next_flash == 0 {
            self.next_flash = l.now_ms + 5_000 + (l.now_ms.wrapping_mul(2_654_435_761) % 20_000);
            return;
        }
        if l.now_ms >= self.next_flash {
            // SAFETY: no arguments.
            unsafe { self.n.call(id::FORCE_LIGHTNING_FLASH, &[]) };
            dlog!("lightning");
            // Every 8 to 40 s.
            self.next_flash = l.now_ms + 8_000 + (l.now_ms.wrapping_mul(2_654_435_761) % 32_000);
        }
    }

    /// The season of the chapter the save has reached (`None` before chapter 1).
    fn chapter_season(&mut self, season: u32, cycle: u32) -> Option<Season> {
        let can_read = self.n.has(id::IS_STORY_FLAG_SET);
        let n = &mut self.n;
        let found = brain::chapter_season(
            // SAFETY: (u32 flag) -> bool: the read-only lookup.
            |flag| can_read && unsafe { n.call(id::IS_STORY_FLAG_SET, &[u32_arg(flag)]) }.is_some_and(|r| r[0] & 0xFF != 0),
            season,
            cycle,
        );
        found.map(|(_, s)| s)
    }

    /// Puts the game on the season of the chapter reached, if it isn't on it.
    fn ensure_fair_season(&mut self) {
        let (s0, c0) = self.season();
        if s0 != 0 {
            if let Some(now) = self.chapter_season(s0, c0) {
                if self.fair_season != Some(now) {
                    log!("chapter season: {}", now.name);
                }
                self.fair_season = Some(now);
            }
        }
        let Some(want) = self.fair_season else { return };
        if !self.n.has(id::SET_SEASON_AND_CYCLE) {
            return;
        }
        let (s, c) = self.season();
        if s == 0 || (s, c) == (want.season, want.cycle) {
            return;
        }
        // SAFETY: (u32 season, u32 cycle): the command the game's own season script uses; a pair
        // the game lacks is looked up and ignored.
        unsafe { self.n.call(id::SET_SEASON_AND_CYCLE, &[u32_arg(want.season), u32_arg(want.cycle)]) };
        let (ns, nc) = self.season();
        log!(
            "season: {} -> {}: {}",
            brain::season_name(s, c),
            want.name,
            if (ns, nc) == (want.season, want.cycle) { "taken" } else { "NOT taken" }
        );
    }

    fn apply(&mut self, act: Act) {
        match act {
            Act::Nothing => {}
            Act::Step { from, to, t, len_ms } => {
                let from_ok = match self.checked_from {
                    Some((h, ok)) if h == from => ok,
                    _ => {
                        let ok = from != 0 && self.eng.weather_index(from).is_some();
                        self.checked_from = Some((from, ok));
                        ok
                    }
                };
                if !from_ok || !self.index.contains_key(&to) {
                    if !self.bad_from_logged {
                        self.bad_from_logged = true;
                        log!("blend skipped: {:#010x} -> {} is not a pair of weathers this game has", from, to.name());
                    }
                    return;
                }
                if self.n.has(id::SET_WEATHER_TYPE) {
                    // The game runs the transition itself (its forced transition, which runs even
                    // while a weather is held); the hold lands just before it ends.
                    if t == 0.0 {
                        let secs = len_ms as f32 / 1000.0 * TRANSITION_STRETCH;
                        self.transition(to.hash(), secs);
                        log!("weather: {} -> {} (the game blends over {:.0} s)", brain::hash_name(from), to.name(), secs);
                    }
                    return;
                }
                if t == 0.0 {
                    log!("weather: {} -> {} (blending)", brain::hash_name(from), to.name());
                }
                // SAFETY: (u32 from, u32 to, f32 blend, bool), both weathers checked above.
                unsafe {
                    self.n.call(id::SET_CURR_WEATHER_STATE, &[u32_arg(from), u32_arg(to.hash()), f32_arg(t), bool_arg(false)])
                };
            }
            Act::Hold(k) => {
                // The game's own command first: under the weather lock it resets the forced
                // transition and holds the type now (Weather_SetNowPersist, flags 0). The engine
                // call is the fallback.
                let by_command = self.index.contains_key(&k) && self.n.has(id::SET_WEATHER_TYPE);
                if by_command {
                    self.hold_hash(k.hash());
                }
                if !by_command && self.hold_by_engine {
                    if let Some(&i) = self.index.get(&k) {
                        self.eng.hold(i);
                    }
                }
                log!("weather: now {} (held)", k.name());
            }
            Act::Release => {
                self.release();
                log!("weather: handed back to the game");
            }
            Act::Fair { release } => {
                if release {
                    self.release();
                }
                self.ensure_fair_season();
            }
        }
    }

    fn log_spell(&mut self, l: &Look) {
        let Some(w) = self.weather.as_ref() else { return };
        let Some(s) = w.spell else { return };
        if self.last_spell == Some((s.kind, s.start_min)) {
            return;
        }
        self.last_spell = Some((s.kind, s.start_min));
        let first = match w.current {
            Some(k) if s.kind != SpellKind::Fair => format!(", starting with {} for {}", k.name(), self.real(w.current_end_min - l.clock_min)),
            _ => String::new(),
        };
        let partway = if s.start_min < l.clock_min - 1 { format!(" ({} of it already gone: coming in partway)", self.real(l.clock_min - s.start_min)) } else { String::new() };
        log!("spell: {} for {}{partway}{first}", s.kind.name(), self.real(s.end_min - s.start_min));
    }

    fn keys(&mut self, look: &Look) {
        // Only while the game is in front.
        // SAFETY: plain window queries.
        let front = unsafe {
            let w = GetForegroundWindow();
            let mut pid = 0u32;
            GetWindowThreadProcessId(w, &mut pid);
            !w.is_null() && pid == GetCurrentProcessId()
        };
        let codes = [self.cfg.key_next, self.cfg.key_storm, self.cfg.key_spell, self.cfg.key_toggle, self.cfg.key_status];
        for (i, &vk) in codes.iter().enumerate() {
            // SAFETY: a key state query.
            let down = vk != 0 && front && unsafe { GetAsyncKeyState(vk as i32) } as u16 & 0x8000 != 0;
            let pressed = down && !self.keys_down[i];
            self.keys_down[i] = down;
            if !pressed {
                continue;
            }
            // SAFETY: a system sound.
            unsafe { MessageBeep(0) };
            if i == 4 {
                self.status(look);
                continue;
            }
            if self.tour.is_some() {
                log!("key: the tour is running (set tour = 0 in the ini to skip it)");
                continue;
            }
            let storm = self.cfg.storm_kind;
            let Some(w) = self.weather.as_mut() else {
                log!("key: the weather spells are not running (yet)");
                continue;
            };
            let (what, act) = match i {
                0 => ("next weather", w.next_now(look)),
                1 => ("storm system", w.storm_now(look, storm)),
                2 => ("new spell", w.new_spell_now(look)),
                _ => {
                    let on = !w.on;
                    (if on { "mod on" } else { "mod off (the game's own weather)" }, w.set_on(on, look))
                }
            };
            if act == Act::Nothing && i != 3 {
                log!(
                    "key: {what}: not now ({})",
                    if look.busy { "a story mission runs" } else if look.quiet { "the screen is loading or faded" } else { "the mod is switched off" }
                );
            } else {
                log!("key: {what}");
            }
            self.apply(act);
            self.log_spell(look);
        }
    }

    fn status(&mut self, l: &Look) {
        let (season, cycle) = self.season();
        let persist = self.eng.persisting();
        let w = self.weather.as_ref();
        log!(
            "status: rain at the camera {} (rain fix: {} types), game weather {} -> {} ({:.0}%), hour {}, season {} ({season:#010x}/{cycle:#010x}), held index {:?} ({:?}), mission {}, quiet {}, mod {:?}, spell {} ({} left), weather {} ({} left), holding {:?}, {} changes, {} spells, {} ticks, {} faults",
            self.eng.rain_now().map_or("-".to_string(), |r| format!("{r:.2}")),
            self.rain.active(),
            brain::hash_name(l.from),
            brain::hash_name(l.to),
            l.blend * 100.0,
            l.hour,
            brain::season_name(season, cycle),
            persist,
            l.holder,
            if self.mission_known { if l.busy { "yes" } else { "no" } } else { "unknown" },
            l.quiet,
            w.map(|w| w.idle),
            w.and_then(|w| w.spell).map_or("-", |s| s.kind.name()),
            w.and_then(|w| w.spell_left(l)).map_or("-".into(), |m| self.real(m)),
            w.and_then(|w| w.current).map_or("-", |k| k.name()),
            w.and_then(|w| w.weather_left(l)).map_or("-".into(), |m| self.real(m)),
            w.and_then(|w| w.held).map(|k| k.name()),
            w.map_or(0, |w| w.changes),
            w.map_or(0, |w| w.spells),
            self.ticks,
            self.n.faults
        );
    }

    fn frame(&mut self) {
        self.ticks += 1;
        let now = self.now_ms();
        self.resolve_data(now);
        self.check_mission(now);
        self.rain_fix(now);
        let quiet = self.quiet();
        // The regional preset repair alone does not drive falling particles on this port.
        // Acquire only the inactive input override. Missions, loading and other writers win.
        if let Some(address) = self.eng.rain_fx {
            let active = self.cfg.rain_fix && self.mission_known && !self.in_mission && !quiet
                && self.weather.as_ref().is_some_and(|w| w.on && w.held.is_some())
                && self.holder() == Holder::Us;
            let desired = if active { self.eng.held_rain() } else { None };
            if let Some(current) = game::read::<u32>(address) {
                self.rain_fx.update(current, desired, |old, new| game::cas_u32(address, old, new));
            }
        }
        let (from, to, blend) = self.weather_state();
        let (game_min, hour) = self.game_clock();
        if let Some(last) = self.last_clock_min {
            if game_min < last - brain::CLOCK_BACK_MIN && self.weather.is_some() {
                log!("the game's clock went back {} (a save or checkpoint loaded?): the weather carries on", hours(last - game_min));
            }
        }
        self.last_clock_min = Some(game_min);
        let clock_min = self.weather_clock(now, self.data_ready && !quiet);
        let look = Look { now_ms: now, clock_min, busy: self.in_mission, quiet, from, to, blend, holder: self.holder(), hour };

        if !self.first_tick_logged {
            self.first_tick_logged = true;
            log!("first tick: weather {} -> {} ({:.0}%), hour {hour}", brain::hash_name(from), brain::hash_name(to), blend * 100.0);
        }
        if self.cfg.dev {
            self.keys(&look);
            if (from, to) != self.last_weather_logged && blend.is_finite() {
                dlog!("game weather: {} -> {} ({:.0}%)", brain::hash_name(from), brain::hash_name(to), blend * 100.0);
                self.last_weather_logged = (from, to);
            }
            // Diagnostics use wall time: low FPS or paused title time must not hide rain samples.
            let status_now = unsafe { GetTickCount64() };
            if status_now.wrapping_sub(self.last_status) >= 30_000 {
                self.last_status = status_now;
                self.status(&look);
            }
        }

        if self.cfg.dev {
            if let Some(r) = self.eng.rain_now() {
                if (r - self.last_rain_logged).abs() >= 0.1 || (r == 0.0) != (self.last_rain_logged == 0.0) {
                    dlog!("rain at the camera: {r:.2}");
                    self.last_rain_logged = r;
                }
            }
        }
        if self.tour.is_some() && self.weather.is_some() {
            if self.tour_tick(&look) {
                return;
            }
        }
        self.lightning(&look);
        let Some(w) = self.weather.as_mut() else { return };
        let act = w.tick(&look);
        let idle = w.idle;
        let fair = w.spell.is_some_and(|s| s.kind == SpellKind::Fair);
        if self.last_idle != Some(idle) {
            log!(
                "mod: {}",
                match idle {
                    brain::Idle::Running => "running",
                    brain::Idle::Busy => "paused for a story mission",
                    brain::Idle::Settling => "mission over, taking over again shortly",
                    brain::Idle::Off => "off",
                }
            );
            self.last_idle = Some(idle);
        }
        let changed = act != Act::Nothing;
        self.apply(act);
        self.log_spell(&look);
        if changed || now.wrapping_sub(self.last_state_save) >= STATE_SAVE_MS {
            self.save_state(now);
        }
        // In a fair spell, keep the game on its fair season (a mission may have changed it).
        if fair && idle == brain::Idle::Running && !quiet && now.wrapping_sub(self.last_fair_check) >= FAIR_SEASON_CHECK_MS {
            self.last_fair_check = now;
            self.ensure_fair_season();
        }
        if self.n.faults >= 20 {
            crate::hook::stop("20 faults in game commands");
        }
    }
}

pub fn install(rt: Runtime) {
    *RT.lock().unwrap_or_else(|e| e.into_inner()) = Some(rt);
}

/// One tick (from the hook, on a game script thread).
pub fn tick() {
    let mut g = match RT.try_lock() {
        Ok(g) => g,
        Err(_) => return,
    };
    if let Some(rt) = g.as_mut() {
        rt.frame();
    }
}
