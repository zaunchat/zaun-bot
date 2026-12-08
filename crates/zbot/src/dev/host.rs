//! The `zaun-host dev` child process. `zbot` never links the host (AGPL-3.0, in
//! zaun-community): it runs it as a separate program and speaks JSON lines with it.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::Sender;

use super::Msg;

/// Names the host binary when `--host` does not.
pub const HOST_ENV: &str = "ZAUN_HOST_BIN";

const HOW_TO_GET: &str = "zbot dev runs the Zaun host as a separate program (`zaun-host`, \
AGPL-3.0, from zaun-community; it is not built into zbot). Install it from \
https://github.com/zaunchat/zaun-community/releases (or `cargo install --git \
https://github.com/zaunchat/zaun-community zaun-host`) and put it on PATH, or pass --host \
<path> or set ZAUN_HOST_BIN";

/// The host binary: `--host`, else `$ZAUN_HOST_BIN`, else `zaun-host` on `PATH`.
pub fn find(flag: Option<&Path>) -> Result<PathBuf, String> {
    let given = flag
        .map(Path::to_path_buf)
        .or_else(|| std::env::var_os(HOST_ENV).map(PathBuf::from));
    if let Some(path) = given {
        return if path.is_file() {
            Ok(path)
        } else {
            Err(format!("{}: no such file. {HOW_TO_GET}", path.display()))
        };
    }
    let name = format!("zaun-host{}", std::env::consts::EXE_SUFFIX);
    std::env::var_os("PATH")
        .iter()
        .flat_map(std::env::split_paths)
        .map(|dir| dir.join(&name))
        .find(|p| p.is_file())
        .ok_or_else(|| format!("zaun-host not found. {HOW_TO_GET}"))
}

/// What `zaun-host dev` is started with.
pub struct Launch<'a> {
    /// The host binary.
    pub host: &'a Path,
    /// The packed bot.
    pub bot: &'a Path,
    /// `KEY=VALUE` settings.
    pub config: &'a [String],
    /// `--data`.
    pub data: Option<&'a Path>,
}

/// Starts the host; its output lines go to `tx` as [`Msg::Host`], then [`Msg::HostEnded`].
pub fn spawn(l: &Launch<'_>, tx: Sender<Msg>) -> Result<(Child, ChildStdin), String> {
    let mut cmd = Command::new(l.host);
    cmd.arg("dev").arg("--bot").arg(l.bot);
    for kv in l.config {
        cmd.arg("--config").arg(kv);
    }
    if let Some(d) = l.data {
        cmd.arg("--data").arg(d);
    }
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| format!("cannot run {}: {e}", l.host.display()))?;
    let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
        return Err("the host's standard input or output is missing".to_owned());
    };
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            let Ok(line) = line else { break };
            if tx.send(Msg::Host(line)).is_err() {
                return;
            }
        }
        let _ = tx.send(Msg::HostEnded);
    });
    Ok((child, stdin))
}

/// Writes one request line to the host.
pub fn send(stdin: &mut ChildStdin, line: &str) -> Result<(), String> {
    writeln!(stdin, "{line}")
        .and_then(|()| stdin.flush())
        .map_err(|e| format!("the host stopped reading: {e}"))
}

/// Why the host ended before it was ready.
pub fn early_exit(child: &mut Child) -> String {
    let status = child
        .wait()
        .map_or_else(|e| e.to_string(), |s| s.to_string());
    format!(
        "zaun-host dev ended before it was ready ({status}); see its message above. A \
         zaun-host without the `dev` command is too old: update it. {HOW_TO_GET}"
    )
}
