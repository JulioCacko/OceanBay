//! `ocean-bay save`: the title's save as one zip in `Saves` beside the game
//! (`ocean_bay_hle::save_share`).

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::Subcommand;
use ocean_bay_hle::save_share;

#[derive(Subcommand)]
pub enum Save {
    /// Zip the save into `Saves` beside the game.
    Export {
        /// The game's executable.
        exe: PathBuf,
        /// The zip's name without `.zip` (default: `save <date and time>`).
        #[arg(long)]
        name: Option<String>,
    },
    /// Stage a zip (or save folder) of `Saves` to replace the save at the
    /// next start; the save it replaces is zipped first.
    Import {
        /// The game's executable.
        exe: PathBuf,
        /// The zip's file name in `Saves`, as `save list` prints it.
        name: String,
    },
    /// List what `Saves` holds to import, newest first.
    List {
        /// The game's executable.
        exe: PathBuf,
    },
}

/// `<data>\<title id>` and the game's `Saves`, for the game at `exe`.
fn folders(exe: &Path) -> Result<(PathBuf, PathBuf)> {
    let cfg = ocean_bay_core::Config::load()?;
    let game = exe.parent().unwrap_or(Path::new("."));
    let manifest = std::fs::read_to_string(game.join("MicrosoftGame.config"))
        .with_context(|| format!("no MicrosoftGame.config beside {}", exe.display()))?;
    let title = ocean_bay_hle::runtime::Title::from_manifest(&manifest);
    Ok((cfg.data_dir.join(format!("{:08X}", title.id)), game.join("Saves")))
}

/// `ocean-bay settings set <exe> key=value...`: each option where the menu
/// over the game keeps it (the title's settings file, the menu's own file
/// beside it, controls.ini), as the menu writes it.
pub fn set_settings(exe: &Path, pairs: &[String]) -> Result<()> {
    let pairs: Vec<(String, String)> = pairs
        .iter()
        .map(|p| p.split_once('=').map(|(k, v)| (k.trim().to_owned(), v.trim().to_owned())))
        .collect::<Option<_>>()
        .context("each setting is given as key=value")?;
    let file = folders(exe)?.0.join("settings.ini");
    ocean_bay_hle::settings::set_menu_values(&file, &pairs).map_err(anyhow::Error::msg)?;
    println!("{}", file.display());
    Ok(())
}

/// `ocean-bay settings list <exe>`: the menu's options with the values kept
/// (`ocean_bay_hle::settings::menu_rows`), names in English.
pub fn list_settings(exe: &Path) -> Result<()> {
    ocean_bay_core::i18n::set_language(Some("en"));
    print!("{}", ocean_bay_hle::settings::menu_rows(&folders(exe)?.0.join("settings.ini")));
    Ok(())
}

pub fn run(command: Save) -> Result<()> {
    match command {
        Save::Export { exe, name } => {
            let (data, share) = folders(&exe)?;
            let name = name.unwrap_or_else(|| format!("save {}", save_share::stamp()));
            let zip = save_share::export(&data, &share, &name).with_context(|| format!("exporting {}", data.display()))?;
            println!("{}", zip.display());
        }
        Save::Import { exe, name } => {
            let (data, share) = folders(&exe)?;
            save_share::stage(&data, &share, &name).with_context(|| format!("importing {name}"))?;
            println!("{name}: replaces the save at the next start");
        }
        Save::List { exe } => {
            for name in save_share::exports(&folders(&exe)?.1) {
                println!("{name}");
            }
        }
    }
    Ok(())
}
