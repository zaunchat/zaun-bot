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

const TS_BOT: &str = r#"import { Bot, SlashCommandBuilder } from '@zaun/bot';

const bot = new Bot();

bot.command(
  new SlashCommandBuilder().setName('ping').setDescription('Check that the bot is alive'),
  (interaction) => {
    interaction.reply('pong');
  },
);

// The zaun:bot world's exports: the host calls these.
export const { init, onConfigChange, onEvent, onInteraction, onAutocomplete, onTimer, onVoiceEvent, onReview } = bot.exports();
"#;

/// Exact versions, as tested with this `zbot`.
const TS_PACKAGE: &str = r#"{
  "name": "NAME",
  "private": true,
  "type": "module",
  "scripts": {
    "build": "zbot build .",
    "typecheck": "tsc --noEmit"
  },
  "dependencies": {
    "@zaun/bot": "0.4.1"
  },
  "devDependencies": {
    "@bytecodealliance/componentize-js": "0.25.0",
    "@bytecodealliance/jco": "1.43.0",
    "esbuild": "0.28.2",
    "typescript": "7.0.2"
  }
}
"#;

const TS_CONFIG: &str = r#"{
  "compilerOptions": {
    "target": "ES2022",
    "module": "ESNext",
    "moduleResolution": "Bundler",
    "strict": true,
    "noEmit": true,
    "types": []
  },
  "include": ["src"]
}
"#;

fn manifest(name: &str) -> String {
    format!(
        "app_id = \"com.example.{id}\"\nversion = \"0.1.0\"\nname = \"{name}\"\n\
         description = \"A new Zaun bot.\"\npermissions = [\"VIEW_CHANNEL\", \"SEND_MESSAGES\"]\n\n\
         [capabilities]\n# message_content = true   # read every message (privileged)\n\
         # review = true   # hold each post until on_review allows it (privileged)\n\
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
            write(&dir.join("package.json"), &TS_PACKAGE.replace("NAME", name))?;
            write(&dir.join("tsconfig.json"), TS_CONFIG)?;
            write(&dir.join("src/index.ts"), TS_BOT)?;
            write(&dir.join(".gitignore"), "node_modules/\ntarget/\n*.zbot\n")?;
            println!(
                "created {name}: `cd {name} && npm install && zbot build && zbot pack --unsigned`"
            );
            return Ok(());
        }
    }
    println!("created {name}: `cd {name} && zbot build && zbot pack --unsigned`");
    Ok(())
}
