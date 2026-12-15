//! `zbot new`: a ping bot to start from.

use std::path::Path;

use crate::Lang;
use crate::stdio;

const RUST_LIB: &str = r#"use zaun_bot::prelude::*;

#[derive(Default)]
struct MyBot;

impl EventHandler for MyBot {
    fn commands(&mut self, _: &Config) -> Vec<CreateCommand> {
        vec![CreateCommand::new("ping", "Check that the bot is alive")]
    }

    fn ready(&mut self, ctx: &Context, ready: Ready) -> Result {
        ctx.log().info(format!("up as {}", ready.member_id));
        Ok(())
    }

    fn interaction_create(&mut self, _: &Context, interaction: Interaction) -> Result {
        if let Interaction::Command(cmd) = interaction
            && cmd.name() == "ping"
        {
            cmd.reply("pong")?;
        }
        Ok(())
    }
}

export_bot!(MyBot);
"#;

const TS_BOT: &str = r#"import { Client, SlashCommandBuilder } from '@zaun/bot';

const client = new Client();

client.on('ready', (c) => c.log.info(`up as ${c.user?.id}`));

client.commands.add(
  new SlashCommandBuilder().setName('ping').setDescription('Check that the bot is alive'),
  async (interaction) => {
    await interaction.reply('pong');
  },
);

// The host calls the client's world functions: `zbot build` exports them from this default export.
export default client;
"#;

/// Exact versions, as tested with this `zbot`. The overrides lift tar and minimatch, which
/// componentize-js and jco pull in, past their security advisories.
const TS_PACKAGE: &str = r#"{
  "name": "NAME",
  "private": true,
  "type": "module",
  "scripts": {
    "build": "zbot build .",
    "typecheck": "tsc --noEmit"
  },
  "dependencies": {
    "@zaun/bot": "0.10.0"
  },
  "devDependencies": {
    "@bytecodealliance/componentize-js": "0.25.0",
    "@bytecodealliance/jco": "1.43.0",
    "esbuild": "0.28.2",
    "typescript": "7.0.2"
  },
  "overrides": {
    "tar": "^8.1.2",
    "minimatch": "^11.0.10"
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

/// The app id `zbot new` writes without `--app-id`: a placeholder under an example domain,
/// which `zbot check` and `zbot release` warn about until it is changed.
fn default_app_id(name: &str) -> String {
    format!(
        "com.example.{}",
        name.to_ascii_lowercase()
            .replace(|c: char| !c.is_ascii_alphanumeric(), "-")
    )
}

fn manifest(name: &str, app_id: &str) -> String {
    format!(
        "# Before you publish, set app_id to io.github.<your GitHub login>.<name>, or to a\n\
         # domain you own: a registry refuses com.example.\napp_id = \"{app_id}\"\nversion = \"0.1.0\"\nname = \"{name}\"\n\
         description = \"A new Zaun bot.\"\npermissions = [\"VIEW_CHANNEL\", \"SEND_MESSAGES\"]\n\n\
         [capabilities]\n# message_content = true   # read every message (privileged)\n\
         # review = true   # hold each post until on_review allows it (privileged)\n\
         # network = [\"api.example.com\"]   # the host's address is visible to these servers\n",
    )
}

/// `name` quoted for a POSIX shell when it needs it.
fn shell_word(name: &str) -> String {
    if name
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b"-_./".contains(&b))
    {
        name.to_owned()
    } else {
        format!("'{}'", name.replace('\'', "'\\''"))
    }
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

/// `zbot new`.
pub fn run(name: &str, lang: Lang, app_id: Option<&str>) -> Result<(), String> {
    let dir = Path::new(name);
    if dir.exists() {
        return Err(format!("{name} already exists"));
    }
    let app_id = app_id.map_or_else(|| default_app_id(name), str::to_owned);
    write(&dir.join("zaun-bot.toml"), &manifest(name, &app_id))?;
    let cd = shell_word(name);
    let next = format!(
        "Next: `cd {cd} && zbot build`, then `zbot keygen` once, and `zbot release` to pack, sign and check it (docs/publishing.md)."
    );
    match lang {
        Lang::Rust => {
            let cargo = format!(
                "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n\
                 [lib]\ncrate-type = [\"cdylib\"]\n\n[dependencies]\n\
                 zaun-bot = {{ git = \"https://github.com/zaunchat/zaun-bot\" }}\n\n\
                 [profile.release]\nopt-level = \"s\"\nlto = true\nstrip = true\n\n\
                 # Its own workspace, so it builds inside another Cargo workspace too.\n[workspace]\n"
            );
            write(&dir.join("Cargo.toml"), &cargo)?;
            write(&dir.join("src/lib.rs"), RUST_LIB)?;
            write(&dir.join(".gitignore"), "target/\ndist/\n*.zbot\n*.key\n")?;
        }
        Lang::Ts => {
            write(&dir.join("package.json"), &TS_PACKAGE.replace("NAME", name))?;
            write(&dir.join("tsconfig.json"), TS_CONFIG)?;
            write(&dir.join("src/index.ts"), TS_BOT)?;
            write(
                &dir.join(".gitignore"),
                "node_modules/\ntarget/\ndist/\n*.zbot\n*.key\n",
            )?;
            stdio::out(&format!("created {name}"));
            stdio::out(
                "The TypeScript SDK (@zaun/bot) is not published to npm yet, so `npm install` cannot fetch it; see docs/getting-started-ts.md.",
            );
            stdio::out(&next);
            return Ok(());
        }
    }
    stdio::out(&format!("created {name} (app id {app_id})"));
    stdio::out(&next);
    Ok(())
}
