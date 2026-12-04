//! The flags of `zbot release` and `zbot submit`.

use std::path::PathBuf;

use clap::Args;
use zaun_registry::spec::Channel;

use crate::cli::ChannelArg;
use crate::output::OutputArgs;
use crate::release::ReleaseArgs;
use crate::submit::SubmitArgs;

/// `zbot release`.
#[derive(Args)]
pub struct Release {
    /// The bot project holding `zaun-bot.toml`.
    #[arg(default_value = ".")]
    pub dir: PathBuf,
    /// The component (default: what `zbot build` produced).
    #[arg(long)]
    pub component: Option<PathBuf>,
    /// Publisher key file (default: ZBOT_SIGNING_KEY, then the keygen default path).
    #[arg(long)]
    pub key: Option<PathBuf>,
    /// The channel you expect; the version decides it.
    #[arg(long, value_enum)]
    pub channel: Option<ChannelArg>,
    /// The GitHub repository the bot is built from, OWNER/NAME.
    #[arg(long)]
    pub source_repo: String,
    /// The full commit id the package is built from.
    #[arg(long)]
    pub source_rev: String,
    /// The source repository's numeric GitHub id (`gh api repos/OWNER/NAME --jq .id`).
    #[arg(long)]
    pub repo_id: Option<u64>,
    /// Output directory.
    #[arg(short = 'o', long = "out", default_value = "dist")]
    pub out: PathBuf,
    #[command(flatten)]
    pub output: OutputArgs,
}

impl Release {
    /// The arguments `release::run` takes.
    pub fn into_args(self) -> ReleaseArgs {
        ReleaseArgs {
            dir: self.dir,
            component: self.component,
            key: self.key,
            channel: self.channel.map(|c| match c {
                ChannelArg::Stable => Channel::Stable,
                ChannelArg::Prerelease => Channel::Prerelease,
            }),
            source_repo: self.source_repo,
            source_rev: self.source_rev,
            repo_id: self.repo_id,
            out: self.out,
        }
    }
}

/// `zbot submit`.
#[derive(Args)]
pub struct Submit {
    /// Your local checkout (fork) of the registry.
    #[arg(long)]
    pub registry: PathBuf,
    /// The signed package `zbot release` wrote.
    #[arg(long)]
    pub package: PathBuf,
    /// Where you uploaded the package (a GitHub release asset of the source repository).
    #[arg(long)]
    pub url: String,
    /// Your publisher handle (`publishers/<handle>.toml`).
    #[arg(long)]
    pub publisher: String,
    /// For a new publisher: your GitHub login.
    #[arg(long, requires = "github_id")]
    pub github_login: Option<String>,
    /// For a new publisher: your numeric GitHub account id (`gh api users/LOGIN --jq .id`).
    #[arg(long, requires = "github_login")]
    pub github_id: Option<u64>,
    /// Overrides the release record's source repository, OWNER/NAME.
    #[arg(long)]
    pub source_repo: Option<String>,
    /// Overrides the release record's commit id.
    #[arg(long)]
    pub source_rev: Option<String>,
    /// The source repository's numeric GitHub id, if `zbot release` was not given it.
    #[arg(long)]
    pub repo_id: Option<u64>,
    /// A downloaded official catalog (with FILE.sig beside it), for a community registry
    /// (default: catalog.json in the registry checkout or the directory above it).
    #[arg(long)]
    pub official: Option<PathBuf>,
    /// Optional: the official registry key to confirm (base64url or a registry `.pub` file);
    /// the key used is always policy.official.key in registry.toml.
    #[arg(long)]
    pub official_key: Option<String>,
    #[command(flatten)]
    pub output: OutputArgs,
}

impl Submit {
    /// The arguments `submit::run` takes.
    pub fn into_args(self) -> SubmitArgs {
        SubmitArgs {
            registry: self.registry,
            package: self.package,
            url: self.url,
            publisher: self.publisher,
            github: (self.github_login, self.github_id),
            source: (self.source_repo, self.source_rev, self.repo_id),
            official: (self.official, self.official_key),
        }
    }
}
