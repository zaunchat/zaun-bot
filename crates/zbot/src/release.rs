//! `zbot release`: pack, sign and verify a bot as a registry would, write it to `dist/`, and
//! print the `releases.toml` row it needs.

use std::path::{Path, PathBuf};

use zaun_registry::package::{PackageLimits, inspect};
use zaun_registry::spec::{Channel, GitRev, HttpsUrl, Version};
use zaun_registry::{Diagnostic, ErrorCode};

use crate::files::{io_failure, write_atomic};
use crate::output::{Failure, Outcome, Report};
use crate::record::{self, Record};
use crate::{clock, keys, package, row};

/// What `zbot release` takes.
pub struct ReleaseArgs {
    /// The bot project.
    pub dir: PathBuf,
    /// The component (default: what `zbot build` produced).
    pub component: Option<PathBuf>,
    /// The publisher key file.
    pub key: Option<PathBuf>,
    /// `stable` or `prerelease`, checked against the version.
    pub channel: Option<Channel>,
    /// `OWNER/NAME` of the source repository.
    pub source_repo: String,
    /// The commit built.
    pub source_rev: String,
    /// The source repository's numeric GitHub id.
    pub repo_id: Option<u64>,
    /// The output directory.
    pub out: PathBuf,
}

fn channel_name(c: Channel) -> &'static str {
    match c {
        Channel::Stable => "stable",
        Channel::Prerelease => "prerelease",
    }
}

fn check_channel(version: &str, asked: Option<Channel>) -> Result<(), Failure> {
    let version: Version = version
        .parse()
        .map_err(|e: String| Diagnostic::error(ErrorCode::Version, e))?;
    match asked {
        Some(c) if c != version.channel() => Err(Diagnostic::error(
            ErrorCode::Channel,
            format!(
                "{version} is a {} version, not {}",
                channel_name(version.channel()),
                channel_name(c)
            ),
        )
        .with_hint("The version decides the channel: add a pre-release part (1.2.0-beta.1) for prerelease.")
        .into()),
        _ => Ok(()),
    }
}

/// `zbot release`.
pub fn run(args: ReleaseArgs) -> Outcome {
    let source_repo = record::github_source(&args.source_repo)?;
    let source_rev: GitRev = args.source_rev.trim().parse().map_err(|_| {
        Failure::Usage("--source-rev: use the full commit id (`git rev-parse HEAD`)".to_owned())
    })?;
    // The component path comes first: finding it may run cargo, which never sees the key.
    let component = match args.component {
        Some(path) => path,
        None => crate::build_cmd::output(&args.dir).map_err(Failure::Usage)?,
    };
    let key = keys::load(args.key.as_deref())?;
    let built = package::build(&args.dir, Some(component), Some(&key))?;
    check_channel(&built.manifest.version, args.channel)?;
    let verified = inspect(&built.bytes, &PackageLimits::default())?;
    let name = format!("{}-{}", built.manifest.app_id, built.manifest.version);
    std::fs::create_dir_all(&args.out).map_err(|e| io_failure(&args.out, &e))?;
    let file = args.out.join(format!("{name}.zbot"));
    if file.exists() {
        return Err(Failure::Usage(format!(
            "{} exists; a version is released once. Raise the version, or delete the file if it was never uploaded.",
            file.display()
        )));
    }
    let rec = Record {
        sha3: verified.sha3.clone(),
        source_repo: source_repo.clone(),
        source_rev,
        repo_id: args.repo_id,
    };
    write_atomic(&file, &built.bytes)?;
    write_atomic(&record::path_for(&file), rec.to_text()?.as_bytes())?;
    let url = suggested_url(&source_repo, &verified.header.version, &name)?;
    let row = row::row(&verified, url, &rec, clock::today()?)?;
    let mut r = Report::default();
    r.extend(crate::naming::warning(&verified.header.app_id));
    r.line(format!(
        "wrote {} (signed by {})",
        file.display(),
        verified.key
    ));
    r.line(String::new());
    r.line("The releases.toml row (`zbot submit --url` sets url to where you upload the file):");
    r.line(String::new());
    r.line(row::text(&row)?.trim_end().to_owned());
    r.line(String::new());
    r.line(next_steps(
        &file,
        &source_repo,
        &row.url,
        args.repo_id.is_some(),
    ));
    r.set("file", file.display().to_string());
    r.set("key", verified.key.to_string());
    r.set("sha3", verified.sha3.to_string());
    r.set("header_hash", verified.header_hash.to_string());
    r.set("size", verified.size);
    r.set("row", row::text(&row)?);
    Ok(r)
}

fn suggested_url(repo: &HttpsUrl, version: &str, name: &str) -> Result<HttpsUrl, Failure> {
    format!("{repo}/releases/download/v{version}/{name}.zbot")
        .parse()
        .map_err(Failure::Usage)
}

fn next_steps(file: &Path, repo: &HttpsUrl, url: &HttpsUrl, has_repo_id: bool) -> String {
    let mut text = format!(
        "Next: upload {} to a release of {repo} (for example the tag in the url above), then run\n  \
         zbot submit --registry <your fork of the registry> --package {} --url {url} --publisher <handle>",
        file.display(),
        file.display()
    );
    if !has_repo_id && repo.host() == "github.com" {
        text.push_str(
            "\nRegistries need the repository's numeric id: pass --repo-id to zbot submit \
             (`gh api repos/OWNER/NAME --jq .id` prints it).",
        );
    }
    text
}
