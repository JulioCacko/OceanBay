//! Every option of the F10 menu that keeps a value, for the launcher
//! (`ocean-bay settings list` and `settings set`): the settings file's
//! options, the start options of the menu's own file and of `controls.ini`,
//! and the menu's style. The launcher builds its page of them from this list,
//! so it offers what the menu offers.

use std::path::Path;

use ocean_bay_game::settings::{Page, SETTINGS};

use super::extra::{self, STARTS, Store};

/// Start options the list leaves out: what shows now and is not kept
/// (`panel_shown`), an action (`graphics_preset`).
const NOT_KEPT: &[&str] = &["panel_shown", "graphics_preset"];

/// The menu's own file's look (`menu::classic`): not a start option, kept there all the same.
const STYLE: &[(&str, &str)] = &[("classic", "look.menu_style.classic"), ("new", "look.menu_style.new")];

/// One line an option, tab-separated:
/// `store  key  page  label  value  value=name|value=name...`, store being
/// `settings`, `menu` or `controls`, page `picture`, `untested` or `start`,
/// and value the one kept (the default's when none is: `default` for the
/// settings file). Names are English.
pub(super) fn rows(settings: &Path) -> String {
    let t = |key: &str| ocean_bay_core::i18n::lookup(key).unwrap_or(key).to_owned();
    let file = super::file::File::parse(&super::read_text(settings).unwrap_or_default());
    let kept = |key: &str| file.entries().filter(|e| e.key == key).last().map(|e| e.value.to_owned());
    let mut out = String::new();
    let mut line = |store: &str, key: &str, page: &str, label: String, value: String, values: Vec<(String, String)>| {
        let values: Vec<String> = values.into_iter().map(|(v, n)| format!("{}={}", clean(&v), clean(&n))).collect();
        out += &format!("{store}\t{key}\t{page}\t{}\t{}\t{}\n", clean(&label), clean(&value), values.join("|"));
    };
    for s in SETTINGS {
        let page = match s.page {
            Page::Picture => "picture",
            Page::Untested => "untested",
        };
        let values = std::iter::once(("default".to_owned(), t("menu.value.default")))
            .chain(s.choices.iter().map(|c| (c.text.to_owned(), c.text.to_owned())))
            .collect();
        line("settings", s.key, page, s.label.to_owned(), kept(s.key).unwrap_or_else(|| "default".to_owned()), values);
    }
    let menu = super::menu_values(settings);
    for o in STARTS.iter().filter(|o| !NOT_KEPT.contains(&o.key)) {
        let value = match o.store {
            Store::Menu => menu.get(o.key).cloned(),
            Store::Controls => extra::controls_value(o.key),
        }
        .filter(|v| o.values.iter().any(|(x, _)| x == v))
        .unwrap_or_else(|| o.values[extra::default_of(o)].0.to_owned());
        let store = match o.store {
            Store::Menu => "menu",
            Store::Controls => "controls",
        };
        let values = o.values.iter().map(|(v, n)| (v.to_string(), extra::name(n).to_owned())).collect();
        line(store, o.key, "start", t(&format!("look.start.{}.label", o.key)), value, values);
    }
    let style = menu.get("style").cloned().unwrap_or_else(|| "classic".to_owned());
    let values = STYLE.iter().map(|(v, n)| (v.to_string(), t(n))).collect();
    line("menu", "style", "start", t("look.menu_style.label"), style, values);
    out
}

/// Tabs, line ends and the list's separators out of a field.
fn clean(s: &str) -> String {
    s.replace(['\t', '\r', '\n', '|'], " ").replace('=', "-")
}

/// Each `key = value` written where the menu keeps it (the settings file,
/// the menu's own file or `controls.ini`); nothing is written if one is
/// refused. A start option set to its default is taken out of the menu's
/// file, as the menu does.
pub(super) fn set(settings: &Path, pairs: &[(String, String)]) -> Result<(), String> {
    let mut file = Vec::new();
    let mut menu = Vec::new();
    let mut controls = Vec::new();
    for (key, value) in pairs {
        if SETTINGS.iter().any(|s| s.key == key) {
            file.push((key.clone(), value.clone()));
            continue;
        }
        let (store, values, default) = match STARTS.iter().find(|o| o.key == key && !NOT_KEPT.contains(&o.key)) {
            Some(o) => (o.store, o.values, o.values[extra::default_of(o)].0),
            None if key == "style" => (Store::Menu, STYLE, "classic"),
            None => return Err(format!("{key}: no such option")),
        };
        if !values.iter().any(|(v, _)| v == value) {
            let takes: Vec<&str> = values.iter().map(|(v, _)| *v).collect();
            return Err(format!("{key}: {value} is not one of {}", takes.join(", ")));
        }
        match store {
            Store::Menu => menu.push((key.clone(), (value != default && !value.is_empty()).then(|| value.clone()))),
            Store::Controls => controls.push((key.clone(), value.clone())),
        }
    }
    if !file.is_empty() {
        super::set_in_file(settings, &file)?;
    }
    if !menu.is_empty() {
        let mut v = super::menu_values(settings);
        for (key, to) in menu {
            match to {
                Some(to) => v.insert(key, to),
                None => v.remove(&key),
            };
        }
        let text: String = v.iter().map(|(k, x)| format!("{k} = {x}\n")).collect();
        let path = super::menu_path(settings);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        super::save(&path, &text).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    for (key, value) in controls {
        extra::set_controls_value(&key, &value).map_err(|e| format!("controls.ini: {e}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_of_the_settings_file_and_the_kept_start_options_is_listed() {
        let dir = tempfile::tempdir().unwrap();
        let settings = dir.path().join("settings.ini");
        std::fs::write(&settings, "[picture]\nray_tracing = reduced\n").unwrap();
        let rows = rows(&settings);
        let lines: Vec<Vec<&str>> = rows.lines().map(|l| l.split('\t').collect()).collect();
        assert!(lines.iter().all(|l| l.len() == 6), "{rows}");
        assert_eq!(lines.len(), SETTINGS.len() + STARTS.len() - NOT_KEPT.len() + 1);
        let rt = lines.iter().find(|l| l[1] == "ray_tracing").unwrap();
        assert_eq!((rt[0], rt[2], rt[4]), ("settings", "picture", "reduced"));
        assert!(rt[5].starts_with("default="), "{}", rt[5]);
        let flare = lines.iter().find(|l| l[1] == "lens_flare").unwrap();
        assert_eq!((flare[0], flare[4]), ("menu", "1"));
    }

    #[test]
    fn a_set_goes_where_the_menu_keeps_it_and_a_refused_one_writes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let settings = dir.path().join("settings.ini");
        let pair = |k: &str, v: &str| (k.to_owned(), v.to_owned());
        set(&settings, &[pair("ray_tracing", "full"), pair("lens_flare", "0"), pair("style", "new")]).unwrap();
        assert!(std::fs::read_to_string(&settings).unwrap().contains("ray_tracing = full"));
        let menu = std::fs::read_to_string(dir.path().join("menu_style.ini")).unwrap();
        assert_eq!(menu, "lens_flare = 0\nstyle = new\n");
        set(&settings, &[pair("lens_flare", "1")]).unwrap();
        assert_eq!(std::fs::read_to_string(dir.path().join("menu_style.ini")).unwrap(), "style = new\n");
        assert!(set(&settings, &[pair("taa", "1"), pair("lens_flare", "sideways")]).is_err());
        assert!(!std::fs::read_to_string(&settings).unwrap().contains("taa = 1"));
        assert!(set(&settings, &[pair("no_such_option", "1")]).is_err());
    }
}
