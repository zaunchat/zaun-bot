//! `zbot build`: Rust through cargo, JavaScript through jco.

use std::path::{Path, PathBuf};
use std::process::Command;

/// jco features turned off so the component needs no `wasi:http` (ADR-0019).
const JCO_DISABLE: [&str; 4] = ["--disable", "http", "--disable", "fetch-event"];

fn status(cmd: &mut Command) -> Result<(), String> {
    let program = cmd.get_program().to_string_lossy().into_owned();
    let st = cmd
        .status()
        .map_err(|e| format!("cannot run {program}: {e}"))?;
    if st.success() {
        Ok(())
    } else {
        Err(format!("{program} failed ({st})"))
    }
}

/// Builds the bot in `dir` and returns the component path.
pub fn run(dir: &Path) -> Result<PathBuf, String> {
    if dir.join("Cargo.toml").exists() {
        status(
            Command::new("cargo")
                .args(["build", "--release", "--target", "wasm32-wasip2"])
                .current_dir(dir),
        )?;
    } else if dir.join("package.json").exists() {
        let out = output(dir)?;
        status(
            Command::new("npx")
                .args([
                    "jco",
                    "componentize",
                    "bot.js",
                    "--wit",
                    "wit",
                    "--world-name",
                    "bot",
                ])
                .args(JCO_DISABLE)
                .arg("-o")
                .arg(&out)
                .current_dir(dir),
        )?;
    } else {
        return Err(format!("{}: no Cargo.toml or package.json", dir.display()));
    }
    let out = output(dir)?;
    println!("built {}", out.display());
    Ok(out)
}

/// Where `zbot build` puts the component for the project in `dir`.
pub fn output(dir: &Path) -> Result<PathBuf, String> {
    if dir.join("package.json").exists() {
        return Ok(dir.join("bot.wasm"));
    }
    let toml = std::fs::read_to_string(dir.join("Cargo.toml")).map_err(|e| e.to_string())?;
    let name = toml
        .lines()
        .find_map(|l| l.trim().strip_prefix("name = \"")?.strip_suffix('"'))
        .ok_or_else(|| "Cargo.toml has no package name".to_owned())?;
    let target = target_dir(dir)?;
    Ok(target
        .join("wasm32-wasip2/release")
        .join(format!("{}.wasm", name.replace('-', "_"))))
}

/// Cargo's target directory for `dir` (a workspace member builds into the workspace's).
fn target_dir(dir: &Path) -> Result<PathBuf, String> {
    let out = Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .current_dir(dir)
        .output()
        .map_err(|e| format!("cannot run cargo: {e}"))?;
    let meta: serde_json::Value =
        serde_json::from_slice(&out.stdout).map_err(|e| format!("cargo metadata: {e}"))?;
    meta["target_directory"]
        .as_str()
        .map(PathBuf::from)
        .ok_or_else(|| "cargo metadata has no target_directory".to_owned())
}
