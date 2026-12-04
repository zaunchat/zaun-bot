//! The release record `zbot release` writes next to a package
//! (`<app_id>-<version>.release.toml`), so `zbot submit` knows the source it was built from.
//! It is a local file for `zbot`, never part of a registry.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use zaun_registry::spec::{GitRev, HttpsUrl, Sha3Hex};

use crate::files::read_capped;
use crate::output::Failure;

/// What `zbot release` knew when it built a package.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    /// `SHA3-256` of the package it describes.
    pub sha3: Sha3Hex,
    /// The source repository, `https://github.com/<owner>/<name>`.
    pub source_repo: HttpsUrl,
    /// The commit the package was built from.
    pub source_rev: GitRev,
    /// The repository's numeric GitHub id, when it was given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo_id: Option<u64>,
}

/// `dist/x-1.0.0.zbot` → `dist/x-1.0.0.release.toml`.
pub fn path_for(package: &Path) -> PathBuf {
    package.with_extension("release.toml")
}

/// The release record's fields a flag may set: source repository, commit, repository id.
pub type Overrides = (Option<String>, Option<String>, Option<u64>);

impl Record {
    /// The record next to `package`, with `overrides` laid over it. Without a record, the
    /// repository and commit flags are required.
    pub fn resolve(package: &Path, sha3: &Sha3Hex, overrides: &Overrides) -> Result<Self, Failure> {
        let found = Self::read_for(package)?;
        if let Some(r) = found.as_ref().filter(|r| r.sha3 != *sha3) {
            return Err(Failure::Usage(format!(
                "{} describes another file (sha3 {}); run `zbot release` again",
                path_for(package).display(),
                r.sha3
            )));
        }
        let (repo, rev, repo_id) = overrides;
        let missing = || {
            Failure::Usage(
                "no release record beside the package: pass --source-repo and --source-rev, or build it with `zbot release`".to_owned(),
            )
        };
        Ok(Self {
            sha3: sha3.clone(),
            source_repo: match (repo, &found) {
                (Some(r), _) => github_source(r)?,
                (None, Some(f)) => f.source_repo.clone(),
                (None, None) => return Err(missing()),
            },
            source_rev: match (rev, &found) {
                (Some(r), _) => r
                    .trim()
                    .parse()
                    .map_err(|e| Failure::Usage(format!("--source-rev: {e}")))?,
                (None, Some(f)) => f.source_rev.clone(),
                (None, None) => return Err(missing()),
            },
            repo_id: repo_id.or(found.and_then(|f| f.repo_id)),
        })
    }

    /// The record's text.
    pub fn to_text(&self) -> Result<String, Failure> {
        let body = toml::to_string(self).map_err(|e| Failure::Usage(e.to_string()))?;
        Ok(format!(
            "# Written by `zbot release` for `zbot submit`. Not part of a registry.\n{body}"
        ))
    }

    /// The record next to `package`, if there is one.
    pub fn read_for(package: &Path) -> Result<Option<Self>, Failure> {
        let path = path_for(package);
        if !path.exists() {
            return Ok(None);
        }
        let bytes = read_capped(&path, 4096)?;
        let text = String::from_utf8(bytes)
            .map_err(|_| Failure::Usage(format!("{}: not UTF-8", path.display())))?;
        toml::from_str(&text)
            .map(Some)
            .map_err(|e| Failure::Usage(format!("{}: {e}", path.display())))
    }
}

/// `OWNER/NAME` on GitHub (or a full `https://` repository link) as the link a listing
/// names.
pub fn github_source(text: &str) -> Result<HttpsUrl, Failure> {
    let text = text.trim().trim_end_matches('/');
    let full = if text.starts_with("https://") {
        text.to_owned()
    } else {
        format!("https://github.com/{text}")
    };
    let bad = || {
        Failure::Usage(format!(
            "--source-repo {text}: use OWNER/NAME of the GitHub repository the bot is built from"
        ))
    };
    let url: HttpsUrl = full.parse().map_err(|_| bad())?;
    if url.host() == "github.com" && zaun_registry::validate::github_repo(&url).is_none() {
        return Err(bad());
    }
    Ok(url)
}
