//! `zbot`: scaffold, build, pack and inspect Zaun bots (ADR-0019, specification §4.9).

mod build_cmd;
mod config_keys;
mod dev;
mod inspect;
mod keys;
mod local_network;
mod manifest;
mod package;
mod perms;
mod scaffold;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};

/// Build, pack, sign and inspect Zaun bots.
#[derive(Parser)]
#[command(name = "zbot", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

/// Bot source languages `zbot` knows.
#[derive(Clone, Copy, ValueEnum)]
pub enum Lang {
    /// Rust with the `zaun-bot` crate.
    Rust,
    /// JavaScript or TypeScript (compiled with jco).
    Ts,
}

#[derive(Subcommand)]
enum Command {
    /// Create a new bot project.
    New {
        /// Directory and bot name.
        name: String,
        /// Source language.
        #[arg(long, value_enum, default_value = "rust")]
        lang: Lang,
    },
    /// Compile the bot in DIR to a WebAssembly component.
    Build {
        /// The bot project (default: current directory).
        #[arg(default_value = ".")]
        dir: PathBuf,
    },
    /// Pack a component and its manifest into a `.zbot` package.
    Pack {
        /// The bot project holding `zaun-bot.toml`.
        #[arg(default_value = ".")]
        dir: PathBuf,
        /// The component (default: what `zbot build` produced).
        #[arg(long)]
        component: Option<PathBuf>,
        /// Output file (default: `<app_id>-<version>.zbot`).
        #[arg(short, long)]
        out: Option<PathBuf>,
        /// Write an unsigned development package (hosts refuse it unless `allow_unsigned`).
        #[arg(long)]
        unsigned: bool,
        /// Publisher key file for signing.
        #[arg(long)]
        key: Option<PathBuf>,
    },
    /// Run the bot in a throwaway local community and chat with it from a console.
    ///
    /// Builds the bot in DIR, packs it unsigned and starts `zaun-host dev` (the Zaun host, a
    /// separate AGPL-3.0 program from zaun-community, not built into zbot: on PATH, --host or
    /// ZAUN_HOST_BIN). The community has #general, #moderation and #voice and two members,
    /// "you" (the owner) and "tester"; the bot gets everything it asks for (development
    /// only), and nothing reaches a SimpleX relay. Saving a source file rebuilds the bot and
    /// reloads it, keeping its storage; build errors show inline and the previous version
    /// keeps running.
    #[command(after_help = dev::AFTER_HELP)]
    Dev {
        /// The bot project (default: current directory).
        #[arg(default_value = ".")]
        dir: PathBuf,
        /// The `zaun-host` binary (default: $ZAUN_HOST_BIN, else `zaun-host` on PATH).
        #[arg(long)]
        host: Option<PathBuf>,
        /// A bot setting, KEY=VALUE (repeatable).
        #[arg(long = "config", value_name = "KEY=VALUE")]
        config: Vec<String>,
        /// Keep the community's state in this folder (new, empty or an earlier dev run's)
        /// rather than a temporary one; it starts afresh each run.
        #[arg(long)]
        data: Option<PathBuf>,
        /// Pass the dev protocol through: JSON requests on stdin, JSON lines on stdout.
        #[arg(long)]
        json: bool,
        /// Do not rebuild when the source changes (`:reload` still does).
        #[arg(long)]
        no_watch: bool,
    },
    /// Show what a `.zbot` package contains and asks for, in plain words.
    Inspect {
        /// The package.
        package: PathBuf,
    },
    /// Generate a publisher key (composite ML-DSA-65 + Ed25519).
    Keygen {
        /// Where to write the private key.
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Sign an unsigned package with a publisher key.
    Sign {
        /// The package.
        package: PathBuf,
        /// The publisher key.
        #[arg(long)]
        key: PathBuf,
    },
}

fn main() -> ExitCode {
    let result = match Cli::parse().command {
        Command::New { name, lang } => scaffold::run(&name, lang),
        Command::Build { dir } => build_cmd::run(&dir).map(|_| ()),
        Command::Pack {
            dir,
            component,
            out,
            unsigned,
            key,
        } => package::pack(&dir, component, out, unsigned, key),
        Command::Dev {
            dir,
            host,
            config,
            data,
            json,
            no_watch,
        } => dev::run(&dev::Options {
            dir,
            host,
            config,
            data,
            json,
            no_watch,
        }),
        Command::Inspect { package } => inspect::run(&package),
        Command::Keygen { out } => keys::keygen(&out),
        Command::Sign { package, key } => keys::sign(&package, &key),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("zbot: {e}");
            ExitCode::FAILURE
        }
    }
}
