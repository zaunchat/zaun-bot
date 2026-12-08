//! Building and packing the bot for the dev host: `zbot build`, then an unsigned package in
//! a temporary file (never in the project, so the watcher does not see it).

use std::path::{Path, PathBuf};

use crate::build_cmd::{self, Output};
use crate::{manifest, package};

/// Where this run's package goes.
pub fn package_path() -> PathBuf {
    std::env::temp_dir().join(format!("zbot-dev-{}.zbot", std::process::id()))
}

/// Builds the bot in `dir` and packs it unsigned to `out`; the build's output when it fails.
pub fn build(dir: &Path, out: &Path) -> Result<(), String> {
    let m = manifest::load(dir)?;
    let component = build_cmd::compile(dir, Output::Captured)?;
    package::write_unsigned(&m, &component, out)?;
    Ok(())
}
