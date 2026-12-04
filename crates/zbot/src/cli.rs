//! The command line.

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};

/// Build, pack, sign and inspect Zaun bots.
#[derive(Parser)]
#[command(name = "zbot", version, about)]
pub struct Cli {
    /// The command.
    #[command(subcommand)]
    pub command: Command,
}

/// Bot source languages `zbot` knows.
#[derive(Clone, Copy, ValueEnum)]
pub enum Lang {
    /// Rust with the `zaun-bot` crate.
    Rust,
    /// JavaScript or TypeScript (compiled with jco).
    Ts,
}

/// A release channel; the version decides it, so this only double-checks.
#[derive(Clone, Copy, ValueEnum)]
pub enum ChannelArg {
    /// A version without a pre-release part.
    Stable,
    /// A version with a pre-release part (`1.2.0-beta.1`).
    Prerelease,
}

/// Every command.
#[derive(Subcommand)]
pub enum Command {
    /// Create a new bot project.
    New {
        /// Directory and bot name.
        name: String,
        /// Source language.
        #[arg(long, value_enum, default_value = "rust")]
        lang: Lang,
        /// The app id, such as `io.github.<your login>.<name>` (default: a com.example
        /// placeholder that must be changed before you publish).
        #[arg(long)]
        app_id: Option<String>,
    },
    /// Compile the bot in DIR to a WebAssembly component.
    Build {
        /// The bot project (default: current directory).
        #[arg(default_value = ".")]
        dir: PathBuf,
    },
    /// Pack a component and its manifest into a `.zbot` package, signed with your key.
    Pack {
        /// The bot project holding `zaun-bot.toml`.
        #[arg(default_value = ".")]
        dir: PathBuf,
        /// The component (default: what `zbot build` produced).
        #[arg(long)]
        component: Option<PathBuf>,
        /// Output file (default: `<app_id>-<version>.zbot`).
        #[arg(short = 'o', long = "out")]
        out: Option<PathBuf>,
        /// Write an unsigned development package (hosts refuse it unless `allow_unsigned`).
        #[arg(long, conflicts_with = "key")]
        unsigned: bool,
        /// Publisher key file (default: ZBOT_SIGNING_KEY, then the keygen default path).
        #[arg(long)]
        key: Option<PathBuf>,
        #[command(flatten)]
        output: OutputArgs,
    },
    /// Show what a `.zbot` package contains and asks for, in plain words.
    Inspect {
        /// The package.
        package: PathBuf,
    },
    /// Generate a publisher key (composite ML-DSA-65 + Ed25519).
    Keygen {
        /// Where to write the secret key (default: $XDG_CONFIG_HOME/zbot/publisher.key).
        #[arg(short = 'o', long = "out")]
        out: Option<PathBuf>,
        #[command(flatten)]
        output: OutputArgs,
    },
    /// Sign a package with your publisher key.
    Sign {
        /// The package.
        package: PathBuf,
        /// Publisher key file (default: ZBOT_SIGNING_KEY, then the keygen default path).
        #[arg(long)]
        key: Option<PathBuf>,
        /// Output file (default: replace the input).
        #[arg(short = 'o', long = "out")]
        out: Option<PathBuf>,
        #[command(flatten)]
        output: OutputArgs,
    },
    /// Verify a package as registries and hosts do: signature, world, manifest, component.
    Verify {
        /// The package.
        package: PathBuf,
        #[command(flatten)]
        output: OutputArgs,
    },
    /// Check a manifest with the host's rules: a project, its `zaun-bot.toml`, or a package.
    Check {
        /// A bot project, a `zaun-bot.toml` or a `.zbot` file.
        #[arg(default_value = ".")]
        path: PathBuf,
        #[command(flatten)]
        output: OutputArgs,
    },
    /// Pack, sign and verify a release into `dist/`, and print its `releases.toml` row.
    Release(Box<crate::cli_release::Release>),
    /// Add a release to a local checkout of a registry, then check the whole registry.
    Submit(Box<crate::cli_release::Submit>),
}

/// How a command prints its result.
#[derive(Clone, Copy, Default, PartialEq, Eq, ValueEnum)]
pub enum Format {
    /// Plain words for people.
    #[default]
    Text,
    /// One JSON object on stdout.
    Json,
}

/// The `--format` flag.
#[derive(Args, Clone, Copy)]
pub struct OutputArgs {
    /// Print plain words (`text`) or one JSON report (`json`).
    #[arg(long, value_enum, default_value = "text")]
    pub format: Format,
}
