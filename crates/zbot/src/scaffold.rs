//! `zbot new`: a ping bot to start from.

use std::path::Path;

use crate::Lang;

const RUST_LIB: &str = r#"use zaun_bot::prelude::*;

#[derive(Default)]
struct MyBot;

impl Bot for MyBot {
    fn commands(&mut self, _: &Config) -> Vec<ApplicationCommand> {
        vec![SlashCommand::new("ping", "Check that the bot is alive").build()]
    }

    fn on_command(&mut self, ctx: Context, command: CommandData) {
        if command.name == "ping" {
            let _ = ctx.reply("pong");
        }
    }
}

export_bot!(MyBot);
"#;

const JS_BOT: &str = r#"// Exports of the zaun:bot/bot world. The TypeScript SDK (@zaun/bot) is planned; until then,
// use the generated bindings directly. Types: `npx jco types wit -o types`.
import { respond } from 'zaun:bot/interactions@0.1.0';

export function init(_config) {
  return { commands: [{ kind: 'chat-input', name: 'ping', nameLocalizations: [],
    description: 'Check that the bot is alive', descriptionLocalizations: [], options: [],
    defaultMemberPermissions: undefined }] };
}
export function onEvent(_event) {}
export function onInteraction(i) {
  if (i.data.tag === 'command' && i.data.val.name === 'ping') {
    respond(i.interactionId, { tag: 'message', val: { content: 'pong', embeds: [],
      components: [], attachments: [], mentions: undefined, flags: {} } });
  }
}
export function onAutocomplete(_i) { return []; }
export function onTimer(_id, _tag) {}
"#;

fn manifest(name: &str) -> String {
    format!(
        "app_id = \"com.example.{id}\"\nversion = \"0.1.0\"\nname = \"{name}\"\n\
         description = \"A new Zaun bot.\"\npermissions = [\"VIEW_CHANNEL\", \"SEND_MESSAGES\"]\n\n\
         [capabilities]\n# message_content = true   # read every message (privileged)\n\
         # network = [\"api.example.com\"]   # the host's address is visible to these servers\n",
        id = name
            .to_ascii_lowercase()
            .replace(|c: char| !c.is_ascii_alphanumeric(), "-"),
    )
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

/// `zbot new`.
pub fn run(name: &str, lang: Lang) -> Result<(), String> {
    let dir = Path::new(name);
    if dir.exists() {
        return Err(format!("{name} already exists"));
    }
    write(&dir.join("zaun-bot.toml"), &manifest(name))?;
    match lang {
        Lang::Rust => {
            let cargo = format!(
                "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n\
                 [lib]\ncrate-type = [\"cdylib\"]\n\n[dependencies]\n\
                 zaun-bot = {{ git = \"https://github.com/zaunchat/zaun-bot\" }}\n\n\
                 [profile.release]\nopt-level = \"s\"\nlto = true\nstrip = true\n"
            );
            write(&dir.join("Cargo.toml"), &cargo)?;
            write(&dir.join("src/lib.rs"), RUST_LIB)?;
        }
        Lang::Ts => {
            let pkg = format!(
                "{{\n  \"name\": \"{name}\",\n  \"private\": true,\n  \"type\": \"module\",\n  \
                 \"devDependencies\": {{\n    \"@bytecodealliance/jco\": \"^1\",\n    \
                 \"@bytecodealliance/componentize-js\": \"^0\"\n  }}\n}}\n"
            );
            write(&dir.join("package.json"), &pkg)?;
            write(&dir.join("bot.js"), JS_BOT)?;
            println!("copy the zaun-bot `wit/` folder into {name}/wit before `zbot build`");
        }
    }
    println!("created {name}: `cd {name} && zbot build && zbot pack --unsigned`");
    Ok(())
}
