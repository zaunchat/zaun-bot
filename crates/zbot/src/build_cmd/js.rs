//! TypeScript and JavaScript bots: bundle the entry with esbuild into one ES module (the
//! `zaun:bot/*` host modules stay external), then turn it into a component with jco. Both tools
//! come from the project's own `node_modules` (`npm install` first).

use std::path::{Path, PathBuf};
use std::process::Command;

use super::{Output, status};

/// jco features turned off so the component needs no `wasi:http` (ADR-0019).
const JCO_DISABLE: [&str; 4] = ["--disable", "http", "--disable", "fetch-event"];

/// The entry module: `src/index.ts`, `src/index.js`, `index.ts`, `index.js` or `bot.js`.
fn entry(dir: &Path) -> Result<&'static str, String> {
    [
        "src/index.ts",
        "src/index.js",
        "index.ts",
        "index.js",
        "bot.js",
    ]
    .into_iter()
    .find(|e| dir.join(e).exists())
    .ok_or_else(|| format!("{}: no src/index.ts (or index.js, bot.js)", dir.display()))
}

/// The `zaun:bot` WIT package: the project's `wit/`, the one shipped in `@zaun/bot`, or the
/// nearest ancestor's `wit/` (inside the zaun-bot repository).
fn wit(dir: &Path) -> Result<PathBuf, String> {
    let near = [dir.join("wit"), dir.join("node_modules/@zaun/bot/wit")];
    if let Some(w) = near.into_iter().find(|w| w.join("host.wit").exists()) {
        return Ok(w);
    }
    let abs = dir
        .canonicalize()
        .map_err(|e| format!("{}: {e}", dir.display()))?;
    abs.ancestors()
        .map(|a| a.join("wit"))
        .find(|w| w.join("host.wit").exists())
        .ok_or_else(|| {
            "no zaun:bot WIT found: `npm install @zaun/bot` or copy its wit/ folder".to_owned()
        })
}

/// The world a TypeScript bot is built as when its WIT has it (zaun:bot 1.2 and newer): `bot`
/// and the exports newer hosts call (`event-members`), which older hosts ignore. An older
/// `@zaun/bot` has only `bot`.
fn world_name(wit: &Path) -> &'static str {
    let sdk = std::fs::read_to_string(wit.join("host.wit")).is_ok_and(|w| {
        w.lines()
            .any(|l| l.trim_start().starts_with("world bot-sdk"))
    });
    if sdk { "bot-sdk" } else { "bot" }
}

/// The `zaun:bot/bot` world's exports, as a TypeScript bot names them.
const WORLD_EXPORTS: [&str; 8] = [
    "init",
    "onConfigChange",
    "onEvent",
    "onInteraction",
    "onAutocomplete",
    "onTimer",
    "onVoiceEvent",
    "onReview",
];

/// The module esbuild bundles (in `target/`): each world function from the entry's named
/// exports, else from its default export's `exports()` (`export default client`), so either
/// form of entry builds. A missing one stops the build with a sentence, not a jco error.
pub fn shim(entry: &str, sdk_world: bool) -> String {
    let mut s = format!(
        "import * as entry from '../{entry}';\n\
         const ns = entry;\n\
         const made = ns.default && typeof ns.default.exports === 'function' ? ns.default.exports() : {{}};\n\
         const pick = (name) => {{\n\
         \x20 const f = ns[name] ?? made[name];\n\
         \x20 if (typeof f !== 'function') throw new Error(`{entry} exports no ${{name}}: export default your Client, or export const {{ init, ... }} = client.exports()`);\n\
         \x20 return f;\n\
         }};\n"
    );
    for name in WORLD_EXPORTS {
        s.push_str(&format!("export const {name} = pick('{name}');\n"));
    }
    // `bot-sdk`'s `event-members` export: the client's, else the world's `onEvent` without the
    // members (an entry from before zaun:bot 1.2).
    if sdk_world {
        s.push_str(
            "export const eventMembers = ns.eventMembers ?? made.eventMembers ?? \
         { onEvent: (event, _members) => onEvent(event) };\n",
        );
    }
    s
}

/// Where the component goes.
pub fn component(dir: &Path) -> PathBuf {
    dir.join("target/bot.wasm")
}

fn npx(dir: &Path, tool: &str) -> Command {
    let mut c = Command::new("npx");
    // `--no`: never download a tool; it must be in the project's node_modules.
    c.args(["--no", tool]).current_dir(dir);
    c
}

/// esbuild, then jco componentize.
pub fn build(dir: &Path, output: Output) -> Result<(), String> {
    let entry = entry(dir)?;
    let wit = wit(dir)?;
    let world = world_name(&wit);
    std::fs::create_dir_all(dir.join("target")).map_err(|e| e.to_string())?;
    std::fs::write(
        dir.join("target/entry.mjs"),
        shim(entry, world == "bot-sdk"),
    )
    .map_err(|e| e.to_string())?;
    status(
        npx(dir, "esbuild").args([
            "target/entry.mjs",
            "--bundle",
            "--format=esm",
            "--platform=neutral",
            "--target=es2022",
            "--external:zaun:bot/*",
            "--outfile=target/bot.js",
            "--log-level=warning",
        ]),
        output,
    )?;
    status(
        npx(dir, "jco")
            .args(["componentize", "target/bot.js", "--wit"])
            .arg(&wit)
            .args(["--world-name", world])
            .args(JCO_DISABLE)
            .args(["-o", "target/bot.wasm"]),
        output,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shim_takes_named_exports_or_the_default_export() {
        let s = shim("src/index.ts", true);
        assert!(s.starts_with("import * as entry from '../src/index.ts';\n"));
        assert!(s.contains("ns.default.exports()"));
        for name in WORLD_EXPORTS {
            assert!(s.contains(&format!("export const {name} = pick('{name}');")));
        }
        assert!(s.contains("export const eventMembers = ns.eventMembers ?? made.eventMembers"));
        assert!(!shim("src/index.ts", false).contains("eventMembers"));
    }
}
