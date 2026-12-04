//! A reader that went away (`zbot … | head`) ends the output quietly instead of a panic.

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::process::{Command, Stdio};

/// Runs `zbot new` (which prints lines) with stdout, and with `both` stderr too, writing to a
/// pipe whose reader is already closed.
fn closed_reader(env: &common::Env, name: &str, both: bool) -> (i32, String) {
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_zbot"));
    cmd.args(["new", name])
        .current_dir(env.path(""))
        .env("HOME", env.path("home"))
        .env("XDG_CONFIG_HOME", env.path("config"))
        .env_remove("ZBOT_SIGNING_KEY")
        .stdin(Stdio::null());
    if both {
        cmd.stderr(Stdio::from(writer.try_clone().unwrap()));
    } else {
        cmd.stderr(Stdio::piped());
    }
    let out = cmd.stdout(Stdio::from(writer)).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    (out.status.code().unwrap_or(-1), stderr)
}

#[test]
fn a_closed_stdout_is_not_a_panic() {
    let env = common::Env::new();
    let (code, stderr) = closed_reader(&env, "pipe-bot", false);
    assert_eq!(code, 0, "{stderr}");
    assert!(stderr.is_empty(), "{stderr}");
    assert!(env.path("pipe-bot/zaun-bot.toml").exists());
}

#[test]
fn closed_stdout_and_stderr_are_not_a_panic() {
    let env = common::Env::new();
    let (code, _) = closed_reader(&env, "pipe-bot-2", true);
    assert_eq!(code, 0);
}
