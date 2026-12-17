// Copyright (C) 2026 OceanBay contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
//! The desktop process verifies signatures and selects a signed asset.
//! This process only streams bytes from OceanBay's release feed to stdout.
use anyhow::{Result, ensure};
use std::io::{self, Read};
use std::time::Duration;

const ROOT: &str = "https://github.com/JulioCacko/OceanBay/releases";

fn url(tag: &str, name: &str) -> Result<String> {
    if tag == "latest" {
        ensure!(name == "stable.json", "invalid stable feed");
        return Ok(format!("{ROOT}/latest/download/stable.json"));
    }
    let version = tag.strip_prefix('v').unwrap_or("");
    ensure!(
        version.split('.').count() == 3
            && version.split('.').all(|n| !n.is_empty()
                && n.len() <= 9
                && n.bytes().all(|c| c.is_ascii_digit())
                && (n.len() == 1 || !n.starts_with('0'))),
        "invalid stable version"
    );
    ensure!(
        name.len() <= 200
            && name.starts_with(|c: char| c.is_ascii_alphanumeric())
            && !name.contains("..")
            && name.bytes().all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c)),
        "invalid release asset"
    );
    Ok(format!("{ROOT}/download/{tag}/{name}"))
}

pub fn run() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(2).collect();
    ensure!(args.len() == 2, "expected tag and filename");
    let endpoint = url(&args[0], &args[1])?;
    let manifest = args[1] == "stable.json";
    let limit = if manifest { 4_u64 << 20 } else { 8_u64 << 30 };
    let agent = ureq::Agent::config_builder()
        .https_only(true)
        .max_redirects(5)
        .timeout_global(Some(Duration::from_secs(if manifest { 20 } else { 1800 })))
        .build()
        .new_agent();
    let mut response = agent.get(&endpoint).call()?;
    ensure!(response.status() == 200, "unexpected HTTP status");
    let mut stream = response.body_mut().as_reader().take(limit + 1);
    let count = io::copy(&mut stream, &mut io::stdout().lock())?;
    ensure!(count > 0 && count <= limit, "invalid response length");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_stable_assets() {
        assert_eq!(url("latest", "stable.json").unwrap(), format!("{ROOT}/latest/download/stable.json"));
        assert!(url("v0.3.1", "OceanBay-0.3.1.zip").is_ok());
        for tag in ["latest", "v0.3.2-test.1", "v..", "v0.03.1", "v1.0.1/other"] {
            assert!(url(tag, "package.zip").is_err());
        }
        for name in ["", "../a", "a/b", "a?b", "a%2fb", "https://example.org"] {
            assert!(url("v0.3.1", name).is_err());
        }
    }
}
