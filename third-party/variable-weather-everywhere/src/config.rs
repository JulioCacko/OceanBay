//! `VarIableWeather.ini`, beside the DLL: read at start, written with the defaults when missing.

use crate::brain::{Kind, Variance};

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    /// The whole mod.
    pub enabled: bool,
    /// Percent of the time in fair spells (the game's own weather for the chapter reached).
    pub fair_share: u64,
    /// Real minutes of play a spell lasts (min, max).
    pub spell_minutes_min: u64,
    pub spell_minutes_max: u64,
    pub variance: Variance,
    pub hurricanes: bool,
    /// Rainy weathers whose precipitation preset is dry get the game's own rainy one.
    pub rain_fix: bool,
    /// One weather all the time instead of spells.
    pub force: Option<Kind>,
    /// Development: fast clock, hotkeys, a detailed log.
    pub dev: bool,
    /// With `dev`: the mod's timing runs twice as fast.
    pub dev_fast: bool,
    /// With `dev`: first a tour of the rain and storm types, measuring the rain at the camera.
    pub dev_tour: bool,
    /// Development keys (virtual-key codes).
    pub key_next: u32,
    pub key_storm: u32,
    pub key_spell: u32,
    pub key_toggle: u32,
    pub key_status: u32,
    /// What `key_storm` starts with.
    pub storm_kind: Kind,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            enabled: true,
            fair_share: 40,
            spell_minutes_min: 10,
            spell_minutes_max: 90,
            variance: Variance::High,
            hurricanes: true,
            rain_fix: true,
            force: None,
            dev: false,
            dev_fast: true,
            dev_tour: false,
            key_next: 0x21,   // Page Up
            key_storm: 0x22,  // Page Down
            key_spell: 0x24,  // Home
            key_toggle: 0x23, // End
            key_status: 0x2E, // Delete
            storm_kind: Kind::TropicalStorm,
        }
    }
}

pub const DEFAULT_INI: &str = "\
; VarIable Weather Everywhere
; Lines starting with ; are notes. Change a value, save, and restart the game.
;
; The weather comes in spells, timed in minutes of play:
;   fair spells      the game's own weather for your chapter (in chapter 1, mostly sun), as before
;   unsettled spells the mod's weather: clouds, overcast, showers, rain, thunder and storms,
;                    moving back and forth freely; some are storm systems that stay stormy
; A spell lasts from spell_minutes_min to spell_minutes_max (about 35 minutes on average).
; The weather carries on where it was after a save loads, a mission or a restart of the game
; (VarIableWeather.state remembers it; delete that file to start afresh).

[weather]
; 1 = on, 0 = the whole mod off.
enabled = 1

; Percent of the time in fair spells. The rest is unsettled.
fair_share = 40

; How long a spell lasts, in real minutes of play.
spell_minutes_min = 10
spell_minutes_max = 90

; How restless the unsettled spells are (the game's weather drifts in over the map, so a storm
; takes a couple of real minutes to roll over you):
;   low     = each weather lasts 6 to 16 minutes, storm systems rare
;   medium  = 5 to 14 minutes, a storm system now and then
;   high    = 4 to 12 minutes, storm systems often
;   extreme = 3 to 8 minutes, storm systems half the time
; Now and then one weather lasts longer (up to about 45 minutes), storms most of all.
variance = high

; 1 = a rare hurricane in storm systems.
hurricanes = 1

; 1 = rain that falls. Under larp most of the game's rain weathers (its own and the mod's) bring
; the clouds but no rain: their precipitation presets are dry. This gives each one the game's own
; rainy preset of its kind, as VODKA's Rain Fix and the Larp Universal Rain Fix do (either can
; stay on alongside). Story missions keep the game's presets. 0 = leave the presets alone.
rain_fix = 1

; One weather all the time instead of the spells, e.g. force = Hurricane (or Tropical storm,
; Thunderstorm, Rain...). It is there as soon as you load in.
; Story missions still get their own weather. none = the spells as usual.
force = none

[dev]
; 1 = development mode: the keys below work, VarIableWeather.log says everything the mod sees
; and does, and (with fast = 1) the mod's timing runs on a fast clock. Turn it off for normal play.
dev = 0

; In development mode: the mod's timing runs twice as fast (1), or as usual (0).
fast = 1

; In development mode: first a tour of the rain and storm types (about 14 minutes; stay outside
; in free roam), each held 45 s while the log measures how much rain reaches the camera.
tour = 0

; Keys (development mode only). Names: PageUp, PageDown, Home, End, Delete, Insert,
; F1 to F12 (larp uses F5, F6, F8, F9 and F10), NumPad0 to NumPad9, or a hex code like 0x21.
; next weather: the next weather now (starts an unsettled spell if it was fair)
; storm:        a storm system now
; new spell:    end the spell now (fair <-> unsettled)
; toggle:       the mod off / on
; status:       a status line in the log
key_next_weather = PageUp
key_storm = PageDown
key_new_spell = Home
key_toggle = End
key_status = Delete

; What the storm key starts with: Clouds, Overcast, Dark overcast, Drizzle, Shower, Rain,
; Thunder, Thunderstorm, Tropical storm, Hurricane, Misty, Fog.
storm = Tropical storm
";

/// A key by name or hex code.
pub fn key_code(s: &str) -> Option<u32> {
    if s.trim().eq_ignore_ascii_case("none") { return Some(0); }
    let t = s.trim().to_ascii_lowercase().replace([' ', '_'], "");
    if let Some(h) = t.strip_prefix("0x") {
        return u32::from_str_radix(h, 16).ok().filter(|&v| (1..255).contains(&v));
    }
    let named = match t.as_str() {
        "pageup" | "pgup" | "prior" => Some(0x21),
        "pagedown" | "pgdn" | "next" => Some(0x22),
        "end" => Some(0x23),
        "home" => Some(0x24),
        "insert" | "ins" => Some(0x2D),
        "delete" | "del" => Some(0x2E),
        "pause" => Some(0x13),
        "scrolllock" => Some(0x91),
        _ => None,
    };
    if named.is_some() {
        return named;
    }
    if let Some(n) = t.strip_prefix("numpad").or_else(|| t.strip_prefix("num")) {
        return n.parse::<u32>().ok().filter(|&d| d <= 9).map(|d| 0x60 + d);
    }
    if let Some(n) = t.strip_prefix('f') {
        return n.parse::<u32>().ok().filter(|&d| (1..=24).contains(&d)).map(|d| 0x6F + d);
    }
    None
}

fn flag(v: &str) -> Option<bool> {
    match v.trim().to_ascii_lowercase().as_str() {
        "1" | "on" | "true" | "yes" => Some(true),
        "0" | "off" | "false" | "no" => Some(false),
        _ => None,
    }
}

/// Reads the settings; each line it could not use is reported in `problems`.
pub fn parse(text: &str, problems: &mut Vec<String>) -> Config {
    let mut c = Config::default();
    for (n, raw) in text.lines().enumerate() {
        let line = raw.trim().trim_start_matches('\u{feff}');
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') || line.starts_with('[') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            problems.push(format!("line {}: no '=' in \"{line}\"", n + 1));
            continue;
        };
        let (k, v) = (k.trim().to_ascii_lowercase(), v.split(';').next().unwrap_or("").trim());
        let ok = match k.as_str() {
            "enabled" => flag(v).map(|b| c.enabled = b).is_some(),
            "fair_share" => v.parse::<u64>().ok().filter(|&p| p <= 100).map(|p| c.fair_share = p).is_some(),
            "spell_minutes_min" => v.parse::<u64>().ok().filter(|&m| (2..=600).contains(&m)).map(|m| c.spell_minutes_min = m).is_some(),
            "spell_minutes_max" => v.parse::<u64>().ok().filter(|&m| (2..=600).contains(&m)).map(|m| c.spell_minutes_max = m).is_some(),
            // Before 0.2: in-game hours, about two real minutes each on the mod's clock now.
            "spell_hours_min" => v.parse::<u64>().ok().filter(|&h| (1..=240).contains(&h)).map(|h| c.spell_minutes_min = (h * 2).min(600)).is_some(),
            "spell_hours_max" => v.parse::<u64>().ok().filter(|&h| (1..=240).contains(&h)).map(|h| c.spell_minutes_max = (h * 2).min(600)).is_some(),
            "variance" => Variance::parse(v).map(|x| c.variance = x).is_some(),
            "hurricanes" => flag(v).map(|b| c.hurricanes = b).is_some(),
            "rain_fix" => flag(v).map(|b| c.rain_fix = b).is_some(),
            "force" => {
                if v.eq_ignore_ascii_case("none") || v.is_empty() || v == "0" {
                    c.force = None;
                    true
                } else {
                    Kind::parse(v).map(|k| c.force = Some(k)).is_some()
                }
            }
            "dev" => flag(v).map(|b| c.dev = b).is_some(),
            "fast" => flag(v).map(|b| c.dev_fast = b).is_some(),
            "tour" => flag(v).map(|b| c.dev_tour = b).is_some(),
            "key_next_weather" => key_code(v).map(|x| c.key_next = x).is_some(),
            "key_storm" => key_code(v).map(|x| c.key_storm = x).is_some(),
            "key_new_spell" => key_code(v).map(|x| c.key_spell = x).is_some(),
            "key_toggle" => key_code(v).map(|x| c.key_toggle = x).is_some(),
            "key_status" => key_code(v).map(|x| c.key_status = x).is_some(),
            "storm" => Kind::parse(v).filter(|k| !k.is_fair()).map(|x| c.storm_kind = x).is_some(),
            _ => {
                problems.push(format!("line {}: unknown setting \"{k}\"", n + 1));
                true
            }
        };
        if !ok {
            problems.push(format!("line {}: \"{v}\" is not a value {k} takes; kept the default", n + 1));
        }
    }
    if c.spell_minutes_max < c.spell_minutes_min {
        problems.push(format!(
            "spell_minutes_max ({}) is below spell_minutes_min ({}): using {} for both",
            c.spell_minutes_max, c.spell_minutes_min, c.spell_minutes_min
        ));
        c.spell_minutes_max = c.spell_minutes_min;
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_file_is_the_defaults() {
        let mut p = Vec::new();
        assert_eq!(parse(DEFAULT_INI, &mut p), Config::default());
        assert!(p.is_empty(), "{p:?}");
    }

    #[test]
    fn the_ini_beside_the_dll_matches_the_defaults() {
        let file = include_str!("../VarIableWeather.ini").replace("\r\n", "\n");
        assert_eq!(file, DEFAULT_INI, "VarIableWeather.ini and DEFAULT_INI differ");
    }

    #[test]
    fn values_are_read() {
        let mut p = Vec::new();
        let c = parse(
            "[weather]\nvariance = Extreme ; storms\nfair_share=25\nspell_minutes_max = 72\n[dev]\ndev = 1\nkey_storm = F7\nstorm = rain\nkey_next_weather=0x6B\n",
            &mut p,
        );
        assert!(p.is_empty(), "{p:?}");
        assert_eq!(c.variance, Variance::Extreme);
        assert_eq!(c.fair_share, 25);
        assert_eq!(c.spell_minutes_max, 72);
        assert!(c.dev);
        assert_eq!(c.key_storm, 0x76);
        assert_eq!(c.storm_kind, Kind::Rain);
        assert_eq!(c.key_next, 0x6B);
    }

    #[test]
    fn bad_values_keep_defaults_and_say_so() {
        let mut p = Vec::new();
        let c = parse("variance = wild\nfair_share = 140\nfoo = 1\nnonsense\nstorm = sunny\n", &mut p);
        assert_eq!(c.variance, Variance::High);
        assert_eq!(c.fair_share, 40);
        assert_eq!(c.storm_kind, Kind::TropicalStorm);
        assert_eq!(p.len(), 5, "{p:?}");
        let mut p = Vec::new();
        let c = parse("spell_minutes_min = 10\nspell_minutes_max = 5\n", &mut p);
        assert_eq!((c.spell_minutes_min, c.spell_minutes_max), (10, 10));
        assert_eq!(p.len(), 1);
        // The old setting, in in-game hours.
        let mut p = Vec::new();
        let c = parse("spell_hours_min = 4\nspell_hours_max = 48\n", &mut p);
        assert_eq!((c.spell_minutes_min, c.spell_minutes_max, p.len()), (8, 96, 0));
    }

    #[test]
    fn key_names() {
        assert_eq!(key_code("none"), Some(0));
        assert_eq!(key_code("PageUp"), Some(0x21));
        assert_eq!(key_code("page_down"), Some(0x22));
        assert_eq!(key_code("NumPad5"), Some(0x65));
        assert_eq!(key_code("F12"), Some(0x7B));
        assert_eq!(key_code("f0"), None);
        assert_eq!(key_code("0x2E"), Some(0x2E));
        assert_eq!(key_code("banana"), None);
    }
}
