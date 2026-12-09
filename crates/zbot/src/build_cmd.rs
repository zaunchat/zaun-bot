//! `zbot build`: Rust through cargo, TypeScript/JavaScript through esbuild and jco.

mod js;

use std::path::{Path, PathBuf};
use std::process::Command;

/// How a build step runs: with the terminal (`zbot build`), or with its output kept and
/// handed back only when it fails (`zbot dev`, which shows build errors inline).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Output {
    /// Inherit standard output and error.
    Shown,
    /// Capture them; a failure's error holds them.
    Captured,
}

/// `cmd` without the signing key variables: a build tool never sees a key.
pub(crate) fn keyless(cmd: &mut Command) -> &mut Command {
    cmd.env_remove(zaun_registry::keys::ZBOT_SIGNING_KEY)
        .env_remove(zaun_registry::keys::ZREG_SIGNING_KEY)
}

pub(crate) fn status(cmd: &mut Command, output: Output) -> Result<(), String> {
    keyless(cmd);
    let program = cmd.get_program().to_string_lossy().into_owned();
    let spawn_err = |e: std::io::Error| {
        format!("cannot run {program}: {e}; install it, or check that it is on PATH")
    };
    if output == Output::Shown {
        let st = cmd.status().map_err(spawn_err)?;
        return if st.success() {
            Ok(())
        } else {
            Err(format!("{program} failed ({st})"))
        };
    }
    let out = cmd.output().map_err(spawn_err)?;
    if out.status.success() {
        return Ok(());
    }
    let mut text = String::from_utf8_lossy(&out.stderr).into_owned();
    text.push_str(&String::from_utf8_lossy(&out.stdout));
    Err(format!(
        "{program} failed ({}):\n{}",
        out.status,
        text.trim_end()
    ))
}

/// Builds the bot in `dir` and returns the component path.
pub fn run(dir: &Path) -> Result<PathBuf, String> {
    let out = compile(dir, Output::Shown)?;
    crate::stdio::out(&format!("built {}", out.display()));
    Ok(out)
}

/// Builds the bot in `dir` (Rust through cargo, TypeScript through esbuild and jco); the
/// component's path.
pub fn compile(dir: &Path, output: Output) -> Result<PathBuf, String> {
    if dir.join("Cargo.toml").exists() {
        let mut cargo = Command::new("cargo");
        cargo
            .args(["build", "--release", "--target", "wasm32-wasip2"])
            .current_dir(dir);
        if output == Output::Captured {
            cargo.args(["--message-format", "short", "--color", "never"]);
        }
        status(&mut cargo, output)?;
    } else if dir.join("package.json").exists() {
        js::build(dir, output)?;
    } else {
        return Err(format!("{}: no Cargo.toml or package.json", dir.display()));
    }
    self::output(dir)
}

/// Where `zbot build` puts the component for the project in `dir`.
pub fn output(dir: &Path) -> Result<PathBuf, String> {
    if dir.join("package.json").exists() {
        return Ok(js::component(dir));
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
    let out = keyless(&mut Command::new("cargo"))
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .current_dir(dir)
        .output()
        .map_err(|e| {
            format!(
                "cannot run cargo: {e}; install Rust (https://rustup.rs), or pass --component PATH"
            )
        })?;
    let meta: serde_json::Value =
        serde_json::from_slice(&out.stdout).map_err(|e| format!("cargo metadata: {e}"))?;
    meta["target_directory"]
        .as_str()
        .map(PathBuf::from)
        .ok_or_else(|| "cargo metadata has no target_directory".to_owned())
}
