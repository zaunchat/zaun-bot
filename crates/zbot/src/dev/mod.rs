//! `zbot dev`: build the bot, run it in a throwaway local community (`zaun-host dev`, a
//! separate program), chat with it from a console, and rebuild and reload it when its source
//! changes.

mod build;
mod event;
mod host;
mod message;
mod paint;
mod render;
mod repl;
mod step;
mod watch;

#[cfg(test)]
mod tests;

use std::io::{BufRead, IsTerminal, Write};
use std::path::PathBuf;
use std::sync::mpsc;

use serde_json::{Value, json};

pub use repl::AFTER_HELP;

use render::{Paint, View};
use step::Step;

/// `zbot dev` options.
pub struct Options {
    /// The bot project.
    pub dir: PathBuf,
    /// `--host`.
    pub host: Option<PathBuf>,
    /// `--config KEY=VALUE`.
    pub config: Vec<String>,
    /// `--data`.
    pub data: Option<PathBuf>,
    /// `--json`: pass the raw protocol through.
    pub json: bool,
    /// `--no-watch`.
    pub no_watch: bool,
}

/// What the console loop hears.
pub enum Msg {
    /// A typed line.
    Input(String),
    /// Standard input closed.
    InputEnded,
    /// A line the host wrote.
    Host(String),
    /// The host's output ended.
    HostEnded,
    /// The sources changed.
    Changed,
}

/// Runs `zbot dev`.
pub fn run(o: &Options) -> Result<(), String> {
    let host = host::find(o.host.as_deref())?;
    let out = build::package_path();
    eprintln!("building {}…", o.dir.display());
    build::build(&o.dir, &out)?;
    let (tx, rx) = mpsc::channel();
    let launch = host::Launch {
        host: &host,
        bot: &out,
        config: &o.config,
        data: o.data.as_deref(),
    };
    let (mut child, mut stdin) = host::spawn(&launch, tx.clone())?;
    let input = tx.clone();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines() {
            let Ok(line) = line else { break };
            if input.send(Msg::Input(line)).is_err() {
                return;
            }
        }
        let _ = input.send(Msg::InputEnded);
    });
    if !o.no_watch {
        watch::start(o.dir.clone(), tx);
    }
    let color = std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none();
    let mut view = View::new(Paint(color && !o.json));
    let mut ready = false;
    let result = loop {
        let Ok(msg) = rx.recv() else { break Ok(()) };
        let step = match msg {
            Msg::Input(line) if o.json => Step::Send(Value::String(line)),
            Msg::Input(line) => match repl::parse(&line).and_then(|a| step::step(a, &mut view)) {
                Ok(s) => s,
                Err(e) => Step::Print(vec![view.paint.red(&format!("✗ {e}"))]),
            },
            Msg::InputEnded => Step::Quit,
            Msg::Host(line) => {
                let parsed: Option<Value> = serde_json::from_str(&line).ok();
                ready |= parsed.as_ref().is_some_and(|v| v.get("ready").is_some());
                if o.json {
                    print(&[line]);
                } else if let Some(v) = parsed {
                    print(&view.render(&v));
                }
                Step::Nothing
            }
            Msg::HostEnded if !ready => break Err(host::early_exit(&mut child)),
            Msg::HostEnded => break Ok(()),
            Msg::Changed => Step::Rebuild,
        };
        match step {
            Step::Nothing => {}
            Step::Print(lines) => print(&lines),
            Step::Send(Value::String(raw)) => host::send(&mut stdin, &raw)?,
            Step::Send(v) => host::send(&mut stdin, &v.to_string())?,
            Step::Rebuild => rebuild(o, &out, &view, &mut stdin)?,
            Step::Quit => break Ok(()),
        }
    };
    drop(stdin);
    let _ = child.wait();
    let _ = std::fs::remove_file(&out);
    result
}

/// Rebuilds and, when it built, asks the host to reload; build errors are shown inline and
/// the running version stays.
fn rebuild(
    o: &Options,
    out: &std::path::Path,
    view: &View,
    stdin: &mut std::process::ChildStdin,
) -> Result<(), String> {
    let p = view.paint;
    eprintln!("{}", p.dim("↻ source changed: rebuilding…"));
    match build::build(&o.dir, out) {
        Ok(()) => {
            let path = out.to_string_lossy();
            host::send(stdin, &json!({ "reload": path }).to_string())
        }
        Err(e) => {
            eprintln!(
                "{}",
                p.red("✗ build failed; the previous version keeps running:")
            );
            for line in e.lines() {
                eprintln!("  {line}");
            }
            Ok(())
        }
    }
}

fn print(lines: &[String]) {
    let mut out = std::io::stdout().lock();
    for l in lines {
        let _ = writeln!(out, "{l}");
    }
    let _ = out.flush();
}
