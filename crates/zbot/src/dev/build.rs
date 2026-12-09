//! Building and packing the bot for the dev host: `zbot build`, then an unsigned package in
//! a temporary file (never in the project, so the watcher does not see it).

use std::path::{Path, PathBuf};

use crate::build_cmd::{self, Output};
use crate::files::write_atomic;
use crate::package;

/// Where this run's package goes.
pub fn package_path() -> PathBuf {
    std::env::temp_dir().join(format!("zbot-dev-{}.zbot", std::process::id()))
}

/// Builds the bot in `dir` and packs it unsigned to `out`; the build's output when it fails.
pub fn build(dir: &Path, out: &Path) -> Result<(), String> {
    let component = build_cmd::compile(dir, Output::Captured)?;
    let built = package::build(dir, Some(component), None).map_err(|f| f.to_string())?;
    write_atomic(out, &built.bytes).map_err(|f| f.to_string())?;
    Ok(())
}
