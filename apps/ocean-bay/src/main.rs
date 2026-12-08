//! `ocean-bay`: the command-line front end.
//!
//! Every command reads the user's own files and writes only to stdout or to
//! the user's cache directory (outside the repository).

mod advisor;
mod agility;
mod census;
mod copyback;
mod defaults;
mod display_mode;
mod effects;
mod heap_events;
mod hooks;
mod inspect;
mod mips;
mod pieces;
mod precompile;
mod run;
mod save;
mod shader;
mod subrender;
mod translate;
mod weather;
mod ziplogs;

use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};

/// The process's allocator: mimalloc v3 (3.3.2, as the `mimalloc` crate
/// bundles it with its default features), whose per-thread heaps keep the
/// translation workers and the recording threads from queueing on the
/// system heap's locks. It replaces no `malloc`: only what goes through
/// Rust's global allocator comes from mimalloc (ours, and the blocks
/// `XMemAllocDefault` takes with `std::alloc::alloc`), while the title's
/// CRT `malloc`, `XMemVirtualAlloc`, the graphics runtime and the driver
/// keep the system's heaps and `VirtualAlloc`, and no block is freed by an
/// allocator other than its own. Its memory comes from `VirtualAlloc` with
/// no fixed address, only a hint from 2 TiB up that falls back to an
/// address the OS picks when that range is taken, so its blocks normally
/// lie above 2^40 as the system heap's do: the same exposure, not a
/// guarantee. Freed pages are scheduled for decommit once
/// `MIMALLOC_PURGE_DELAY` (1000 ms by default) has passed, and that expiry
/// is checked while the allocator runs or collects, so idle time alone
/// does not promise the memory back.
#[cfg(not(feature = "diagnostics"))]
#[global_allocator]
static HEAP: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// In diagnostics builds every block of ours is counted on its way to
/// mimalloc (`ocean_bay_gpu` `copystat`'s memory lines). Only this binary's own
/// `diagnostics` feature selects it: other binaries and the tests, and a
/// build that turns on just `ocean-bay-gpu/diagnostics` (feature unification
/// included), leave their allocator uncounted and those counters at zero.
#[cfg(feature = "diagnostics")]
#[global_allocator]
static HEAP: ocean_bay_gpu::Counting<mimalloc::MiMalloc> = ocean_bay_gpu::Counting(mimalloc::MiMalloc);

#[derive(Parser)]
#[command(
    name = "ocean-bay",
    version,
    about = "Run an Xbox Series title natively on Windows"
)]
struct Cli {
    /// Display language (e.g. en, de, fr, es, pl, pt-BR, ru, tr, zh-CN, zh-TW, auto).
    #[arg(long, global = true, value_name = "TAG")]
    lang: Option<String>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Bundle play.log, the other logs and the settings files into a .zip (Windows user name removed) for a bug report.
    #[command(name = "ziplogs", alias = "zip-logs")]
    ZipLogs,
    /// Summarise one PE image: headers, sections, imports, TLS, build id.
    Inspect {
        file: PathBuf,
        /// List every imported function.
        #[arg(long)]
        imports: bool,
        /// List every exported function.
        #[arg(long)]
        exports: bool,
    },
    /// Aggregate the imports of every PE image under the given paths and
    /// show which ones our runtime covers. Defaults to the game directory
    /// (`OCEAN_BAY_GAME_DIR`).
    Census {
        paths: Vec<PathBuf>,
        /// Do not count host pass-through as covered.
        #[arg(long)]
        strict: bool,
        /// List every missing `dll!function`, most used first.
        #[arg(long)]
        missing: bool,
    },
    /// List the `dll!export` pairs an import library describes.
    LibExports {
        lib: PathBuf,
        /// List every export, not just per-DLL counts.
        #[arg(long)]
        list: bool,
    },
    /// Find shader containers in files or directories (also inside engine
    /// archives, if uncompressed) and report their layout.
    ShaderInfo {
        paths: Vec<PathBuf>,
        /// Print one line per container found.
        #[arg(long)]
        verbose: bool,
        /// Also list the decoded native instructions (implies --verbose).
        #[arg(long)]
        disasm: bool,
    },
    /// Run every shader found (containers, SGD5 files) through the
    /// translator and report what it cannot handle yet.
    Translate {
        paths: Vec<PathBuf>,
        /// Check emitted DXIL with dxil.dll's validator (`OCEAN_BAY_DXIL`,
        /// else the newest Windows SDK's).
        #[arg(long)]
        validate: bool,
        /// Also create a host D3D12 pipeline for each emitted shader.
        #[arg(long)]
        pipelines: bool,
        /// Print one line per program and outcome.
        #[arg(long)]
        list: bool,
        /// Worker threads (default: every logical core).
        #[arg(long)]
        jobs: Option<std::num::NonZeroUsize>,
        /// Translate as the layer's retry after a host refusal does
        /// (`ocean_bay_shader::emit::translate_conservative`; with
        /// `OCEAN_BAY_HOST_MIN_WAVE` and `OCEAN_BAY_HOST_MAX_WAVE` for the host's waves).
        #[arg(long)]
        conservative: bool,
    },
    /// Prepare, map and bind a title executable; with --execute, run it.
    Run {
        exe: PathBuf,
        /// What unimplemented imports do when called.
        #[arg(long, value_enum, default_value_t = Unimplemented::Trap)]
        unimplemented: Unimplemented,
        /// Disable host pass-through (everything must be implemented by us).
        #[arg(long)]
        strict: bool,
        /// Actually start the title. Without it, stop after binding.
        #[arg(long)]
        execute: bool,
        /// The console model the title sees (device type, memory).
        #[arg(long, value_enum)]
        console: Option<Console>,
        /// The title's budget for streamed memory (texture levels and
        /// geometry) in MB, in place of the one it sets for the console it
        /// sees: for a card with less memory than that console. Lower
        /// only; the title drops levels to fit.
        #[arg(long, value_name = "MB", value_parser = parse_budget_mb)]
        stream_budget: Option<u64>,
        /// The budget of the card's memory the layer goes by, in MB, in
        /// place of the system's where it is lower: for a card other
        /// programs share, or to run as a smaller card.
        #[arg(long, value_name = "MB", value_parser = parse_budget_mb)]
        card_budget: Option<u64>,
        /// Arguments for the title, after `--` (it reads the whole command
        /// line; a title that relaunches itself passes some).
        #[arg(last = true)]
        title_args: Vec<String>,
    },
    /// Export, import or list the game's save as a zip in `Saves` beside it.
    Save {
        #[command(subcommand)]
        command: save::Save,
    },
    /// List or set the options of the menu over the game (F10): the game's
    /// settings.ini, the menu's own file and controls.ini.
    Settings {
        #[command(subcommand)]
        command: SettingsCommand,
    },
    /// Show the paths the environment gives (`OCEAN_BAY_GAME_DIR`,
    /// `OCEAN_BAY_CACHE_DIR`, `OCEAN_BAY_DATA_DIR`) and check them.
    Config,
    /// Put NVIDIA's shader heap setting into this program's driver profile
    /// (`ocean-bay-gpu` `nvprofile.rs`). Exit code 0 set, 1 failed, 2 needs
    /// administrator rights, 3 nothing to do here.
    Nvprofile,
    /// Make the game's pipelines before play, outside the game: translate
    /// the shaders in the given files (the game's shaders.rpf, its exe and
    /// DLLs) and create every pipeline earlier runs listed, on every
    /// processor, into the caches the game loads (`OCEAN_BAY_CACHE_DIR`). Run it
    /// with the game's `OCEAN_BAY_*` switches; resumable.
    Precompile {
        /// Files or folders to translate the shaders of (none: only the listed pipelines).
        paths: Vec<PathBuf>,
        /// Only the pipelines runs drew with, and the compute pipelines.
        #[arg(long)]
        used_only: bool,
        /// Return at once when nothing changed since the last precompile.
        #[arg(long)]
        if_needed: bool,
        /// Threads (default: every logical processor).
        #[arg(long)]
        jobs: Option<usize>,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Unimplemented {
    Trap,
    Zero,
}

#[derive(Clone, Copy, ValueEnum)]
enum Console {
    SeriesX,
    SeriesS,
}

const MAX_BUDGET_MB: u64 = 1_048_576;

fn parse_budget_mb(value: &str) -> Result<u64, String> {
    let mb = value
        .parse::<u64>()
        .map_err(|_| format!("budget must be a positive integer in MB (1..={MAX_BUDGET_MB})"))?;
    if (1..=MAX_BUDGET_MB).contains(&mb) {
        Ok(mb)
    } else {
        Err(format!(
            "budget must be a positive integer in MB (1..={MAX_BUDGET_MB})"
        ))
    }
}

#[derive(clap::Subcommand)]
enum SettingsCommand {
    /// Write the given options where the menu keeps each; nothing is
    /// written if one is refused.
    Set {
        /// The game's executable.
        exe: PathBuf,
        /// `key=value`, any number.
        #[arg(required = true)]
        pairs: Vec<String>,
    },
    /// Every option of the menu that keeps a value, one tab-separated line
    /// each: store, key, page, label, value kept, value=name|...
    List {
        /// The game's executable.
        exe: PathBuf,
    },
}

/// Started with no arguments (a double-click): opens the launcher window instead of printing the
/// usage into a console that closes at once. False when no launcher is found or it would not start.
fn open_launcher() -> bool {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let Ok(exe) = std::env::current_exe() else { return false };
    // A release folder has bin\ocean-bay.exe beside launcher.ps1; a clone has target\release\
    // beside launcher\.
    let up = exe.parent().and_then(|bin| bin.parent());
    let script = [
        up.map(|root| root.join("launcher.ps1")),
        up.and_then(|target| target.parent()).map(|repo| repo.join("launcher").join("launcher.ps1")),
    ]
    .into_iter()
    .flatten()
    .find(|p| p.is_file());
    let Some(script) = script else { return false };
    std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-STA", "-WindowStyle", "Hidden", "-File"])
        .arg(script)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .is_ok()
}

fn main() -> Result<()> {
    if std::env::args_os().len() == 1 && open_launcher() {
        return Ok(());
    }
    let defaulted = defaults::apply();
    agility::choose();
    ocean_bay_core::logging::init();
    defaults::say(&defaulted);
    // GIMZZY: author notice (GPL-3.0 section 7(b), COPYRIGHT-GIMZZY.txt).
    tracing::info!("start: OceanBay v0.2.0");
    ocean_bay_tracy::thread_name("ocean-bay-main");
    ocean_bay_tracy::wait_for_profiler();
    let cli = Cli::parse();
    ocean_bay_core::i18n::initialize(cli.lang.as_deref());
    match cli.command {
        Command::Inspect {
            file,
            imports,
            exports,
        } => inspect::run(&file, imports, exports),
        Command::Census {
            paths,
            strict,
            missing,
        } => census::run(paths, strict, missing),
        Command::LibExports { lib, list } => inspect::lib_exports(&lib, list),
        Command::ShaderInfo {
            paths,
            verbose,
            disasm,
        } => shader::run(paths, verbose || disasm, disasm),
        Command::Translate {
            paths,
            validate,
            pipelines,
            list,
            jobs,
            conservative,
        } => {
            // `OCEAN_BAY_VIEW_LIMIT=<null slot>`: translate as on a host whose view heap is capped
            // there, with the end of the title's slots that follows from it.
            if let Some(n) = view_limit_from_env(std::env::var("OCEAN_BAY_VIEW_LIMIT").ok().as_deref()) {
                ocean_bay_hle::translate_as_host(n);
            }
            translate::run(paths, validate, pipelines, list, jobs.map(std::num::NonZeroUsize::get), conservative)
        }
        Command::Run {
            exe,
            unimplemented,
            strict,
            execute,
            console,
            stream_budget,
            card_budget,
            title_args,
        } => {
            // The start options chosen in the settings menu, where the
            // environment and the command line leave them.
            let (stream_budget, card_budget) = run::menu_choices(&exe, stream_budget, card_budget);
            advisor::check();
            run::run(&exe, unimplemented, strict, execute, console, stream_budget, card_budget, &title_args)
        }
        Command::Save { command } => save::run(command),
        Command::Settings { command: SettingsCommand::Set { exe, pairs } } => save::set_settings(&exe, &pairs),
        Command::Settings { command: SettingsCommand::List { exe } } => save::list_settings(&exe),
        Command::ZipLogs => ziplogs::run(),
        Command::Config => show_config(),
        Command::Nvprofile => std::process::exit(ocean_bay_hle::nvprofile::command()),
        Command::Precompile { paths, used_only, if_needed, jobs } => precompile::run(paths, used_only, if_needed, jobs),
    }
}

#[cfg(test)]
mod tests {
    use super::{describe_game_dir, parse_budget_mb, Cli};
    use clap::Parser;

    #[test]
    fn budget_parser_accepts_positive_values_without_shift_overflow() {
        assert_eq!(parse_budget_mb("1").unwrap(), 1);
        assert_eq!(parse_budget_mb("1048576").unwrap(), 1_048_576);
        assert!(parse_budget_mb("0").is_err());
        assert!(parse_budget_mb("1048577").is_err());
        assert!(parse_budget_mb("18446744073709551615").is_err());
    }

    #[test]
    fn run_budgets_reject_zero_and_values_above_one_tib() {
        for option in ["--stream-budget", "--card-budget"] {
            for value in ["0", "1048577"] {
                let parsed = Cli::try_parse_from(["ocean-bay", "run", "game.exe", option, value]);
                assert!(parsed.is_err(), "{option} {value} should be rejected");
            }
        }
        assert!(Cli::try_parse_from([
            "ocean-bay",
            "run",
            "game.exe",
            "--stream-budget",
            "1048576",
            "--card-budget",
            "1"
        ])
        .is_ok());
    }

    #[test]
    fn config_distinguishes_a_game_file_from_its_directory() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        assert_eq!(describe_game_dir(Some(dir)), dir.display().to_string());
        assert!(describe_game_dir(Some(&dir.join("Cargo.toml"))).contains("expected a directory"));
    }
}

fn describe_game_dir(path: Option<&std::path::Path>) -> String {
    match path {
        Some(p) if p.is_dir() => p.display().to_string(),
        Some(p) if p.is_file() => format!("{}  (expected a directory, got a file)", p.display()),
        Some(p) => format!("{}  (does not exist)", p.display()),
        None => "(not set)".to_owned(),
    }
}

fn show_config() -> Result<()> {
    let cfg = ocean_bay_core::Config::load()?;
    let game = describe_game_dir(cfg.game_dir.as_deref());
    let tag = ocean_bay_core::i18n::language();
    let lang_name = ocean_bay_core::i18n::language_name(tag).unwrap_or(tag);
    println!("language    : {tag} ({lang_name})");
    println!("game_dir    : {game}");
    println!("cache_dir   : {}", cfg.cache_dir.display());
    println!("data_dir    : {}", cfg.data_dir.display());
    for p in cfg.game_dir.iter().chain([&cfg.cache_dir, &cfg.data_dir]) {
        if let Err(e) = ocean_bay_core::ensure_outside_repo(p) {
            println!("POLICY VIOLATION: {e}");
        }
    }
    Ok(())
}

#[cfg(test)]
#[test]
fn translate_requires_a_positive_worker_count() {
    let zero = Cli::try_parse_from(["ocean-bay", "translate", "--jobs", "0"]);
    assert_eq!(zero.err().unwrap().kind(), clap::error::ErrorKind::ValueValidation);
    assert!(Cli::try_parse_from(["ocean-bay", "translate", "--jobs", "1"]).is_ok());
    assert!(Cli::try_parse_from(["ocean-bay", "translate"]).is_ok());
}

/// Paths given on the command line, or the game directory (`OCEAN_BAY_GAME_DIR`).
pub(crate) fn default_paths(paths: Vec<PathBuf>) -> Result<Vec<PathBuf>> {
    use anyhow::Context;

    let paths = if paths.is_empty() {
        vec![ocean_bay_core::Config::load()?.game_dir.context("no paths given and OCEAN_BAY_GAME_DIR is not set")?]
    } else {
        paths
    };
    for root in &paths {
        std::fs::metadata(root).with_context(|| format!("opening scan root {}", root.display()))?;
    }
    Ok(paths)
}

#[cfg(test)]
#[test]
fn scans_report_a_missing_root_even_when_another_exists() {
    let file = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let missing = file.join("missing");
    assert!(default_paths(vec![file.clone()]).is_ok());
    let err = default_paths(vec![file, missing.clone()]).unwrap_err();
    assert!(err.to_string().contains(&*missing.to_string_lossy()));
}

/// Parses the diagnostic null-slot override. Trim shell-added whitespace, as other switches do.
fn view_limit_from_env(value: Option<&str>) -> Option<u32> {
    value.and_then(|value| value.trim().parse().ok())
}

#[cfg(test)]
mod view_limit_tests {
    use super::view_limit_from_env;

    #[test]
    fn view_limit_accepts_shell_whitespace() {
        assert_eq!(view_limit_from_env(Some(" 1024 ")), Some(1024));
        assert_eq!(view_limit_from_env(Some("1024 ")), Some(1024));
        assert_eq!(view_limit_from_env(Some("\t1024\n")), Some(1024));
    }

    #[test]
    fn view_limit_ignores_missing_or_invalid_values() {
        for value in [None, Some(""), Some("   "), Some("abc"), Some("4294967296")] {
            assert_eq!(view_limit_from_env(value), None, "{value:?}");
        }
    }
}
