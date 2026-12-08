//! `zbot dev` against a real `zaun-host` (named by `ZAUN_HOST_BIN`; skipped without it):
//! builds `examples/rust/ping`, and `/ping` is answered both through the console and through
//! `--json`. Needs the `wasm32-wasip2` target.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

/// The first build compiles the SDK: give it time.
const WAIT: Duration = Duration::from_secs(600);

struct Zbot {
    child: Child,
    stdin: Option<ChildStdin>,
    lines: Receiver<String>,
}

impl Zbot {
    fn start(json: bool) -> Option<Self> {
        let Some(host) = std::env::var_os("ZAUN_HOST_BIN") else {
            eprintln!("set ZAUN_HOST_BIN to a zaun-host with `dev` to run");
            return None;
        };
        let ping = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/rust/ping");
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_zbot"));
        cmd.arg("dev")
            .arg(ping)
            .arg("--no-watch")
            .arg("--host")
            .arg(host);
        if json {
            cmd.arg("--json");
        }
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let stdout = child.stdout.take().unwrap();
        let (tx, lines) = channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let Ok(line) = line else { break };
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        let stdin = child.stdin.take();
        Some(Self {
            child,
            stdin,
            lines,
        })
    }

    fn send(&mut self, line: &str) {
        let stdin = self.stdin.as_mut().unwrap();
        writeln!(stdin, "{line}").unwrap();
        stdin.flush().unwrap();
    }

    fn wait(&self, pred: impl Fn(&str) -> bool) -> String {
        loop {
            let line = self.lines.recv_timeout(WAIT).expect("zbot dev went quiet");
            if pred(&line) {
                return line;
            }
        }
    }

    fn stop(mut self) {
        drop(self.stdin.take());
        let status = self.child.wait().unwrap();
        assert!(status.success(), "{status}");
    }
}

#[test]
fn ping_answers_through_the_console() {
    let Some(mut z) = Zbot::start(false) else {
        return;
    };
    z.wait(|l| l.contains("is running in a throwaway local community"));
    z.send("/ping");
    let pong = z.wait(|l| l.contains("Ping:") && l.contains("pong"));
    assert!(pong.starts_with("#general"), "{pong}");
    z.send(":as tester");
    z.send("hello from tester");
    z.send(":quit");
    z.stop();
}

#[test]
fn ping_answers_through_the_raw_protocol() {
    let Some(mut z) = Zbot::start(true) else {
        return;
    };
    let ready = z.wait(|l| l.starts_with("{\"ready\""));
    let ready: serde_json::Value = serde_json::from_str(&ready).unwrap();
    assert_eq!(ready["ready"]["bot"]["app_id"], "org.zaun.examples.ping");
    z.send(r#"{"command": {"name": "ping"}, "id": 1}"#);
    z.wait(|l| {
        let v: serde_json::Value = serde_json::from_str(l).unwrap();
        v["event"]["to"] == "you"
            && v["event"]["event"]["type"] == "message.created"
            && v["event"]["event"]["body"]["content"]
                .as_str()
                .is_some_and(|c| c.starts_with("pong"))
    });
    z.stop();
}
