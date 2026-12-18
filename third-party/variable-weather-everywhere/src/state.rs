//! `VarIableWeather.state`, beside the DLL: where the weather is (the weather clock, the spell and
//! the weather in it), so it carries on after the game is restarted. Deleting it starts afresh.

use crate::brain::{Kind, Saved, Spell, SpellKind};

/// The weather clock (in weather ms) and the engine's saved state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct State {
    pub weather_ms: u64,
    pub saved: Saved,
}

fn spell_word(k: SpellKind) -> &'static str {
    match k {
        SpellKind::Fair => "fair",
        SpellKind::Mixed => "unsettled",
        SpellKind::StormSystem => "storm_system",
    }
}

fn spell_kind(w: &str) -> Option<SpellKind> {
    match w {
        "fair" => Some(SpellKind::Fair),
        "unsettled" => Some(SpellKind::Mixed),
        "storm_system" => Some(SpellKind::StormSystem),
        _ => None,
    }
}

pub fn to_text(s: &State) -> String {
    let v = &s.saved;
    let spell = v.spell.map_or("none".to_string(), |p| format!("{} {} {}", spell_word(p.kind), p.start_min, p.end_min));
    let weather = v.current.map_or("none".to_string(), |k| format!("{} {}", k.name().replace(' ', "_"), v.current_end_min));
    let stormy = v.stormy_since.map_or("none".to_string(), |t| t.to_string());
    format!(
        "; VarIable Weather Everywhere: where the weather is, so it carries on after a restart.\n\
         ; Written by the mod; delete this file to start the weather afresh.\n\
         clock = {}\nspell = {spell}\nweather = {weather}\nstormy_since = {stormy}\nrng = {}\n",
        s.weather_ms, v.rng
    )
}

/// Reads a state file; `None` if it isn't one (then the weather starts afresh).
pub fn parse(text: &str) -> Option<State> {
    let mut clock = None;
    let mut spell = None;
    let mut weather = None;
    let mut stormy = None;
    let mut rng = None;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        let (k, v) = line.split_once('=')?;
        let words: Vec<&str> = v.split_whitespace().collect();
        match k.trim() {
            "clock" => clock = Some(v.trim().parse::<u64>().ok()?),
            "spell" => {
                spell = Some(match words.as_slice() {
                    ["none"] => None,
                    [kind, start, end] => {
                        Some(Spell { kind: spell_kind(kind)?, start_min: start.parse().ok()?, end_min: end.parse().ok()? })
                    }
                    _ => return None,
                })
            }
            "weather" => {
                weather = Some(match words.as_slice() {
                    ["none"] => (None, 0),
                    [name, end] => (Some(Kind::parse(name)?), end.parse::<i64>().ok()?),
                    _ => return None,
                })
            }
            "stormy_since" => stormy = Some(if v.trim() == "none" { None } else { Some(v.trim().parse::<i64>().ok()?) }),
            "rng" => rng = Some(v.trim().parse::<u64>().ok()?),
            _ => {}
        }
    }
    let (current, current_end_min) = weather?;
    Some(State {
        weather_ms: clock?,
        saved: Saved { spell: spell?, current, current_end_min, stormy_since: stormy?, rng: rng? },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        for (spell, current, stormy) in [
            (Some(Spell { kind: SpellKind::StormSystem, start_min: 100, end_min: 2_900 }), Some(Kind::TropicalStorm), Some(150)),
            (Some(Spell { kind: SpellKind::Mixed, start_min: 0, end_min: 600 }), Some(Kind::DarkOvercast), None),
            (Some(Spell { kind: SpellKind::Fair, start_min: 5, end_min: 900 }), None, None),
            (None, None, None),
        ] {
            let s = State {
                weather_ms: 123_456_789,
                saved: Saved { spell, current, current_end_min: 777, stormy_since: stormy, rng: u64::MAX - 3 },
            };
            let mut back = parse(&to_text(&s)).unwrap();
            if current.is_none() {
                back.saved.current_end_min = 777;
            }
            assert_eq!(back, s);
        }
    }

    #[test]
    fn anything_else_is_not_a_state() {
        assert_eq!(parse(""), None);
        assert_eq!(parse("clock = 5\nspell = none\nweather = none\nstormy_since = none\n"), None);
        assert_eq!(parse("clock = x\nspell = none\nweather = none\nstormy_since = none\nrng = 1\n"), None);
        assert_eq!(parse("clock = 5\nspell = sunny 1 2\nweather = none\nstormy_since = none\nrng = 1\n"), None);
        assert_eq!(parse("clock = 5\nspell = none\nweather = Banana 3\nstormy_since = none\nrng = 1\n"), None);
        assert!(parse("clock = 5\nspell = none\nweather = none\nstormy_since = none\nrng = 1\n").is_some());
    }
}
