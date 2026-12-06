//! The project's own name, statically: no file in this repository may carry the
//! identity it forked from, nor a credit line or link to a project it does not ship.
//!
//! The list is exact. This file is not exempt, which is why each needle is
//! spelled in two pieces and joined before matching. Two holes exist, both
//! required by the licence: the credit files ([`EXEMPT`]) name the projects this
//! one is based on, and the one credit phrase ([`credit`]) may appear in the
//! files of [`CREDIT_FILES`]. Uppercase markers in code comments are not on the
//! list: the licence's attribution term requires them to stay.
//!
//! Lowercase `victory` as an ordinary English noun ("a small victory over the
//! bug") is not on the list: it is prose, not an identity, and blanking it
//! would make sentences mean something else.
//!
//! Base64 is not a hiding place either: every base64 run in a line is decoded
//! and the needles are looked for in the plain text of the result, which is how
//! one device identity that had been encoded in `ocean-bay-hle` was found.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};

/// What may never appear in a tracked file, with why. Each entry is the needle
/// in pieces, joined at run time: `xtask/src/identity.rs` is itself a tracked
/// file, and it must pass its own check. Matched case-sensitively, as bytes,
/// anywhere in the file or its path: a prefix of an environment variable, a
/// piece of a crate path, a file name, a URL, a mention.
const FORBIDDEN: &[(&[&str], &str)] = &[
    (&["VI", "ctory"], "the forked project's name"),
    (
        &["Vic", "tory"],
        "the forked project's name, spelled in the other capitalisation",
    ),
    (
        &["VIC", "TORY_"],
        "the forked project's environment-variable prefix",
    ),
    (
        &["vic", "tory-"],
        "the forked project's crate, file and thread names",
    ),
    (&["vic", "tory_"], "the forked project's module paths"),
    (&["fox", "hound"], "an earlier fork's name"),
    (&["Fox", "hound"], "an earlier fork's name"),
    (&["gim", "zzy"], "the base project's author, outside the credit files"),
    (&["Gim", "zzy"], "the base project's author, outside the credit files"),
    (&["DAR", "NER_"], "another fork's environment-variable prefix"),
    (&["trust", "no1"], "the forked repository's owner"),
    (
        &["dash", "dogy"],
        "a third-party mod this project does not ship or support",
    ),
    (
        &["nexus", "mods"],
        "a third-party mod page this project does not link to",
    ),
    (
        &["claude", ".com"],
        "an assistant credit line, not part of this project",
    ),
    (
        &["claude", "-code"],
        "an assistant credit line, not part of this project",
    ),
];

/// The base project's name, matched only where no letter comes before it, so
/// that a word merely containing it (`scalarProduct`) is not a hit.
const WORDS: &[&[&str]] = &[&["la", "rp"], &["La", "rp"], &["LA", "RP"]];

/// Files that name the projects this one is based on: the licence and credit
/// files, and the harness report reader, which parses the old names out of
/// runs recorded before the rename.
const EXEMPT: &[&str] = &["LICENSE", "CREDITS", "COPYRIGHT", "CHANGES.txt", "THIRD-PARTY", "xtask/src/perf/"];

/// The files that may carry the credit phrase.
const CREDIT_FILES: &[&str] = &[
    "apps/ocean-bay/src/main.rs",
    "crates/ocean-bay-gpu/src/host/meter.rs",
    "crates/ocean-bay-hle/src/settings/menu.rs",
    "README.md",
    "README.pt-BR.md",
    "README.es.md",
];

/// The one credit phrase, joined at run time like the needles.
fn credit() -> String {
    ["based on GIMZZY la", "rp"].concat()
}

/// Whether `word` is in `text` with no ASCII letter right before it.
fn word_hit(text: &str, word: &str) -> bool {
    text.match_indices(word)
        .any(|(at, _)| at == 0 || !text.as_bytes()[at - 1].is_ascii_alphabetic())
}

/// [`FORBIDDEN`] with each needle joined.
fn needles() -> Vec<(String, &'static str)> {
    FORBIDDEN
        .iter()
        .map(|(parts, why)| (parts.concat(), *why))
        .collect()
}

pub fn run(root: &Path, staged: bool) -> Result<()> {
    let files = list_files(root, staged)?;
    let needles = needles();
    let mut violations = Vec::new();
    for path in &files {
        if EXEMPT.iter().any(|e| path.starts_with(e)) {
            continue;
        }
        // The path itself is an identity too: a directory named after the fork
        // would carry it through every diff, log and archive.
        for (needle, why) in &needles {
            if path.contains(needle.as_str()) {
                violations.push(format!("{path}: {why} in the file name"));
            }
        }
        let content = if staged {
            let out = Command::new("git")
                .args(["show", &format!(":{path}")])
                .current_dir(root)
                .output()?;
            if !out.status.success() {
                continue; // deleted in the index
            }
            out.stdout
        } else {
            match std::fs::read(root.join(path)) {
                Ok(c) => c,
                Err(_) => continue,
            }
        };
        let credit = credit();
        let may_credit = CREDIT_FILES.contains(&path.as_str());
        for (line, text) in text_lines(&content) {
            let text = if may_credit { text.replace(&credit, "") } else { text.to_owned() };
            violations.extend(line_hits(path, line, &text, &needles));
        }
    }
    if violations.is_empty() {
        println!("identity: {} files ok", files.len());
        return Ok(());
    }
    for v in &violations {
        eprintln!("IDENTITY: {v}");
    }
    bail!(
        "{} identity hit(s). This repository carries its own name only; \
         see the module docs in xtask/src/identity.rs",
        violations.len()
    )
}

/// Every hit in one line: the needles in the bytes, and again in the plain text
/// of every base64 run — a name can be carried past a byte-level search by
/// encoding it, which is how one device identity in `ocean-bay-hle` was found.
fn line_hits(path: &str, line: usize, text: &str, needles: &[(String, &'static str)]) -> Vec<String> {
    let mut found = Vec::new();
    for (needle, why) in needles {
        if text.contains(needle.as_str()) {
            found.push(format!("{path}:{line}: {why} ({needle})"));
        }
    }
    for word in WORDS {
        let word = word.concat();
        if word_hit(text, &word) {
            found.push(format!("{path}:{line}: the base project's name ({word})"));
        }
    }
    for decoded in encoded_blobs(text) {
        let plain = String::from_utf8_lossy(&decoded).to_ascii_lowercase();
        // Once decoded, the two capitalisations of the same name are one hit.
        let mut seen: Vec<String> = Vec::new();
        for (needle, why) in needles {
            let lower = needle.to_ascii_lowercase();
            if plain.contains(&lower) && !seen.contains(&lower) {
                seen.push(lower.clone());
                found.push(format!("{path}:{line}: {why} in base64 ({lower})"));
            }
        }
    }
    found
}

/// Every base64 run in `text` long enough to hold a word, decoded. Standard and
/// URL-safe alphabets both, padding optional; anything that does not decode is
/// skipped rather than reported, since hex digests and minified scripts are not
/// encodings of anything.
fn encoded_blobs(text: &str) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    let mut run = String::new();
    for ch in text.chars().chain(std::iter::once(' ')) {
        let part = ch.is_ascii_alphanumeric() || matches!(ch, '+' | '/' | '=' | '-' | '_');
        if part {
            run.push(ch);
            continue;
        }
        // Twelve characters is the shortest run that can carry one of these
        // names: seven bytes, base64, is exactly twelve.
        if run.len() >= 12
            && let Some(bytes) = decode_base64(&run)
            && !bytes.is_empty()
        {
            out.push(bytes);
        }
        run.clear();
    }
    out
}

/// Base64 to bytes, or `None` when a character is not part of the alphabet.
fn decode_base64(token: &str) -> Option<Vec<u8>> {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = Vec::new();
    let mut acc: u32 = 0;
    let mut bits = 0;
    for byte in token.bytes() {
        if byte == b'=' {
            break;
        }
        let value = match byte {
            b'-' => 62,
            b'_' => 63,
            other => ALPHABET.iter().position(|&a| a == other)? as u32,
        };
        acc = (acc << 6) | value;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    Some(out)
}

/// Every non-empty line that is not NUL-containing, as `(1-based line, text)`.
/// Lines are split on `\n` only; the byte check keeps a stray binary file from
/// producing noise instead of a readable report.
fn text_lines(content: &[u8]) -> impl Iterator<Item = (usize, &str)> {
    content
        .split(|&b| b == b'\n')
        .enumerate()
        .filter_map(|(i, line)| {
            if line.contains(&0) {
                return None;
            }
            let text = std::str::from_utf8(line).ok()?;
            if text.is_empty() {
                return None;
            }
            Some((i + 1, text))
        })
}

fn list_files(root: &Path, staged: bool) -> Result<Vec<String>> {
    let git = |args: &[&str]| -> Result<Option<Vec<String>>> {
        let out = Command::new("git")
            .args(args)
            .current_dir(root)
            .output()
            .context("running git")?;
        if !out.status.success() {
            return Ok(None);
        }
        Ok(Some(
            out.stdout
                .split(|&b| b == 0)
                .filter(|s| !s.is_empty())
                .map(|s| String::from_utf8_lossy(s).replace('\\', "/"))
                .collect(),
        ))
    };
    if staged {
        return git(&[
            "diff",
            "--cached",
            "--name-only",
            "--diff-filter=ACMR",
            "-z",
        ])?
        .context("--staged needs a git repository");
    }
    if let Some(mut tracked) = git(&["ls-files", "-z", "--cached"])? {
        tracked.sort();
        tracked.dedup();
        return Ok(tracked);
    }
    Ok(walkdir::WalkDir::new(root)
        .into_iter()
        .filter_entry(|e| !matches!(e.file_name().to_str(), Some("target" | ".git")))
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| {
            e.path()
                .strip_prefix(root)
                .ok()
                .map(|p| p.to_string_lossy().replace('\\', "/"))
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hits(content: &str) -> Vec<String> {
        let needles = needles();
        text_lines(content.as_bytes())
            .flat_map(|(line, text)| line_hits("test", line, text, &needles))
            .collect()
    }

    /// The encoding half of [`hits`]: base64 of `bytes`, padded as a writer would.
    fn encode(bytes: &[u8]) -> String {
        const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut out = String::new();
        for chunk in bytes.chunks(3) {
            let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
            let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
            for i in 0..4 {
                if i <= chunk.len() {
                    out.push(A[((n >> (18 - 6 * i)) & 63) as usize] as char);
                } else {
                    out.push('=');
                }
            }
        }
        out
    }

    /// Enforces the policy wherever tests run, even in clones without the hook.
    #[test]
    fn repository_passes_identity() {
        super::run(&crate::workspace_root(), false).unwrap();
    }

    fn planted() -> String {
        // Built at run time so this file does not contain one.
        ["VIC", "TORY_LOG"].concat()
    }

    fn planted_module() -> String {
        ["vic", "tory_core::Config"].concat()
    }

    /// A directory of our own, outside the repository, with what a check sees.
    fn scratch(name: &str, file: &str, content: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "ocean-bay-identity-{}-{name}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(file), content).unwrap();
        dir
    }

    #[test]
    fn a_tree_with_one_planted_hit_fails() {
        let dir = scratch("hit", "notes.txt", &format!("{}\n", planted()));
        let result = super::run(&dir, false);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(result.is_err(), "one planted hit must fail the check");
    }

    #[test]
    fn a_clean_tree_passes() {
        let dir = scratch("clean", "notes.txt", "let x = OCEAN_BAY_LOG;\n");
        let result = super::run(&dir, false);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(result.is_ok(), "a clean tree must pass the check");
    }

    #[test]
    fn a_clean_file_has_no_hits() {
        assert!(hits("let x = OCEAN_BAY_LOG;\nuse ocean_bay_core::Config;\n").is_empty());
    }

    #[test]
    fn the_environment_prefix_is_caught() {
        assert_eq!(hits(&planted()).len(), 1);
    }

    #[test]
    fn the_module_path_is_caught() {
        assert_eq!(hits(&planted_module()).len(), 1);
    }

    #[test]
    fn every_line_is_reported_once_per_needle() {
        let text = format!("{}\n{}\n", planted(), planted());
        assert_eq!(hits(&text).len(), 2);
    }

    #[test]
    fn a_binary_line_is_skipped_not_matched() {
        let mut content = vec![0u8, b'x'];
        content.extend_from_slice(planted().as_bytes());
        assert_eq!(text_lines(&content).count(), 0);
    }

    #[test]
    fn the_word_as_an_english_noun_passes() {
        assert!(hits("a small victory over the bug\n").is_empty());
    }

    /// A name spelled only in base64 is still a name: the tree held one.
    #[test]
    fn an_encoded_identity_is_caught() {
        let needle = needles()[0].0.clone();
        let line = format!("const ID: &str = \"{}\";\n", encode(needle.as_bytes()));
        assert_eq!(hits(&line).len(), 1);
    }

    #[test]
    fn base64_runs_decode_and_short_runs_are_ignored() {
        assert_eq!(decode_base64("T2NlYW5CYXk=").as_deref(), Some(&b"OceanBay"[..]));
        assert_eq!(decode_base64("T2NlY W5C"), None);
        let encoded = encode(b"ocean-bay-root");
        let blobs = encoded_blobs(&format!("a {encoded} c"));
        assert_eq!(String::from_utf8_lossy(&blobs[0]), "ocean-bay-root");
    }

    #[test]
    fn the_base_name_is_caught_as_a_word_only() {
        let word = WORDS[0].concat();
        assert_eq!(hits(&format!("run {word}.exe\n")).len(), 1);
        assert!(hits("let scalarProduct = 1;\n").is_empty());
    }

    #[test]
    fn the_credit_phrase_passes_only_where_allowed() {
        let line = format!("{}\n", credit());
        let allowed = scratch("credit", "README.md", &line);
        let ok = super::run(&allowed, false);
        let _ = std::fs::remove_dir_all(&allowed);
        assert!(ok.is_ok());
        let other = scratch("credit-other", "notes.txt", &line);
        let bad = super::run(&other, false);
        let _ = std::fs::remove_dir_all(&other);
        assert!(bad.is_err());
    }

    #[test]
    fn credit_files_are_not_read() {
        let dir = scratch("exempt", "CREDITS.txt", &format!("{}\n", planted()));
        let result = super::run(&dir, false);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(result.is_ok());
    }

    #[test]
    fn every_pattern_is_listed_with_a_reason() {
        for (parts, why) in FORBIDDEN {
            assert!(!why.trim().is_empty(), "{} has no reason", parts.join(""));
            assert!(parts.len() > 1, "{} is not split", why);
        }
    }
}
