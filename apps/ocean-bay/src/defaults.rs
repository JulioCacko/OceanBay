//! The switch set on by default for `ocean-bay run` and `ocean-bay precompile`.
//!
//! [`apply`] is the first thing `main` does: before the logger, the profiler
//! hook and the command line are touched, and before any thread of ours
//! exists. Every switch below is read lazily (a `OnceLock` or a function
//! called once the title is being prepared), never before `main`. So setting
//! a variable here is exactly the same as the user having set it before
//! starting the program.
//!
//! For each name of [`DEFAULTS`] that is NOT set, it is set to the value.
//! A name the user set, to anything (`0`, `off`, empty included), is left as
//! the user set it, with one exception that changes no behaviour: for the
//! names in [`QUIET_OFF`], whose parsers take `0` or `off` as off but say a
//! warning for it, a value of `0` or `off` removes the variable instead
//! (unset is off for each of them, silently).
//!
//! `OCEAN_BAY_DEFAULTS=off` (or `0`): nothing is set or removed. Unset or
//! anything else: the defaults apply. Either way one line says which names
//! were defaulted and which were left as the user set them.
//!
//! `precompile` takes the same set as `run`: some switches change what the
//! translator writes, so the caches made before play must be made under the
//! switches the game then runs with.

/// Names without the `OCEAN_BAY_` prefix, and the value each gets when unset.
/// A row is added with the code that reads it.
const DEFAULTS: &[(&str, &str)] = &[
    ("PRESENT_SIZE", "output"),
    ("SEND_AS_PREPARED", "1"),
    // GIMZZY V4's own default for its switch (joinwake.rs).
    ("JOIN_WAKE", "1"),
];

/// Names whose parser takes `0` or `off` as off with a warning: a user's
/// `0`/`off` is removed so the switch is unset, which each parser takes as
/// off without one.
const QUIET_OFF: &[&str] = &["PRESENT_SIZE", "SEND_AS_PREPARED"];

/// What [`apply`] did, said by [`say`] once the logger is up.
pub struct Applied {
    line: Option<String>,
}

/// What to do with the environment, and the three lists the line names.
#[derive(Default, Debug, PartialEq)]
struct Plan {
    set: Vec<(String, &'static str)>,
    remove: Vec<String>,
    defaulted: Vec<String>,
    kept: Vec<String>,
    cleared: Vec<String>,
}

fn plan(table: &[(&'static str, &'static str)], quiet_off: &[&str], off: bool, user: impl Fn(&str) -> Option<String>) -> Plan {
    let mut plan = Plan::default();
    for &(name, value) in table {
        let var = format!("OCEAN_BAY_{name}");
        match user(&var) {
            None if off => {}
            None => {
                plan.set.push((var, value));
                plan.defaulted.push(format!("{name}={value}"));
            }
            Some(text) => {
                let low = text.trim().to_ascii_lowercase();
                if !off && quiet_off.contains(&name) && (low == "0" || low == "off") {
                    plan.remove.push(var);
                    plan.cleared.push(format!("{name}={text}"));
                } else {
                    plan.kept.push(format!("{name}={text}"));
                }
            }
        }
    }
    plan
}

/// Whether the command line asks for `run` or `precompile` (the first
/// argument that is not an option, or the value of `--lang`).
fn takes_defaults() -> bool {
    let mut args = std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned());
    while let Some(a) = args.next() {
        if a == "--lang" {
            args.next();
        } else if !a.starts_with('-') {
            return a == "run" || a == "precompile";
        }
    }
    false
}

/// Sets the defaults. Call first in `main`, while the process has no thread
/// of ours (see the module's text).
pub fn apply() -> Applied {
    if !takes_defaults() {
        return Applied { line: None };
    }
    let asked = std::env::var("OCEAN_BAY_DEFAULTS").map(|v| v.trim().to_owned()).ok();
    let off = asked.as_deref().is_some_and(|v| matches!(v.to_ascii_lowercase().as_str(), "off" | "0"));
    let plan = plan(DEFAULTS, QUIET_OFF, off, |var| std::env::var_os(var).map(|v| v.to_string_lossy().into_owned()));
    for (var, value) in &plan.set {
        // SAFETY: no other thread of this program exists yet (first call of
        // `main`, before the logger, the profiler hook and any spawn).
        unsafe { std::env::set_var(var, value) };
    }
    for var in &plan.remove {
        // SAFETY: as above.
        unsafe { std::env::remove_var(var) };
    }
    let line = if off {
        format!(
            "defaults (OCEAN_BAY_DEFAULTS=off): none applied, nothing changed; of the {} default names, set by the user: {}",
            DEFAULTS.len(),
            list(&plan.kept)
        )
    } else {
        format!(
            "defaults (OCEAN_BAY_DEFAULTS={}): defaulted {} of {}: {}; left as the user set them: {}{}",
            asked.as_deref().unwrap_or("unset"),
            plan.defaulted.len(),
            DEFAULTS.len(),
            list(&plan.defaulted),
            list(&plan.kept),
            if plan.cleared.is_empty() {
                String::new()
            } else {
                format!("; set to 0/off by the user (unset, off): {}", list(&plan.cleared))
            }
        )
    };
    Applied { line: Some(line) }
}

fn list(names: &[String]) -> String {
    if names.is_empty() { "none".into() } else { names.join(" ") }
}

/// Says the one line (after `ocean_bay_core::logging::init`).
pub fn say(applied: &Applied) {
    if let Some(line) = &applied.line {
        tracing::info!("{line}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLE: &[(&str, &str)] = &[("A", "1"), ("B", "report"), ("C", "1")];

    fn user(var: &str) -> Option<String> {
        match var {
            "OCEAN_BAY_B" => Some("verify".into()),
            "OCEAN_BAY_C" => Some(" OFF ".into()),
            _ => None,
        }
    }

    #[test]
    fn unset_names_are_defaulted_and_set_ones_kept() {
        let p = plan(TABLE, &["C"], false, user);
        assert_eq!(p.set, [("OCEAN_BAY_A".to_owned(), "1")]);
        assert_eq!(p.remove, ["OCEAN_BAY_C"]);
        assert_eq!(p.kept, ["B=verify"]);
        // Without the quiet-off rule the user's value stays as written.
        assert_eq!(plan(TABLE, &[], false, user).kept, ["B=verify", "C= OFF "]);
    }

    #[test]
    fn off_changes_nothing() {
        let p = plan(TABLE, &["C"], true, user);
        assert!(p.set.is_empty() && p.remove.is_empty());
        assert_eq!(p.kept, ["B=verify", "C= OFF "]);
    }
}
