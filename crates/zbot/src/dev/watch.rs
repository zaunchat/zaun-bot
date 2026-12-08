//! Watching a bot's sources by polling modification times (no dependency, every platform).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::time::{Duration, SystemTime};

use super::Msg;

/// How often the sources are looked at.
const EVERY: Duration = Duration::from_millis(400);

/// Folders never watched: build output, dependencies, version control.
const SKIP: &[&str] = &["target", "node_modules", "dist", "pkg"];

/// Every watched file under `dir` and when it last changed.
pub fn snapshot(dir: &Path) -> BTreeMap<PathBuf, SystemTime> {
    let mut out = BTreeMap::new();
    walk(dir, &mut out, 0);
    out
}

fn walk(dir: &Path, out: &mut BTreeMap<PathBuf, SystemTime>, depth: usize) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with('.') || SKIP.contains(&name.as_ref()) {
            continue;
        }
        let Ok(meta) = entry.metadata() else { continue };
        if meta.is_dir() {
            if depth < 12 {
                walk(&path, out, depth + 1);
            }
        } else if let Ok(at) = meta.modified() {
            out.insert(path, at);
        }
    }
}

/// Watches `dir` on a thread: [`Msg::Changed`] once the sources changed and then stayed
/// still for one look.
pub fn start(dir: PathBuf, tx: Sender<Msg>) {
    std::thread::spawn(move || {
        let mut seen = snapshot(&dir);
        let mut moving = false;
        loop {
            std::thread::sleep(EVERY);
            let now = snapshot(&dir);
            if now != seen {
                seen = now;
                moving = true;
            } else if moving {
                moving = false;
                if tx.send(Msg::Changed).is_err() {
                    return;
                }
            }
        }
    });
}
