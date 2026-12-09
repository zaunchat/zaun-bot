//! Appending the release row to `releases.toml` as text, so the file's comments survive, and
//! re-reading the result with the registry's own rules before it is written.

use zaun_registry::repo::RepoState;
use zaun_registry::spec::{AppId, Handle, ReleaseRow, ReleasesFile, read};
use zaun_registry::{Diagnostic, ErrorCode};

use super::plan::Write;
use super::starter;
use crate::output::Failure;
use crate::row;

/// What happens to `releases.toml`.
pub enum Append {
    /// The row is new: write this file.
    Write(Write),
    /// The same file is already listed under this version.
    AlreadyListed,
}

/// The new `releases.toml` with `row` at the end.
pub fn append(state: &RepoState, app_id: &AppId, new: &ReleaseRow) -> Result<Append, Failure> {
    let rel = format!("bots/{app_id}/releases.toml");
    let bot = state.bots.get(app_id.as_str());
    let current = bot.and_then(|b| b.releases.as_ref());
    if current.is_none() && state.has(&rel) {
        let msg = "releases.toml does not parse; fix it first".to_owned();
        return Err(Diagnostic::error(ErrorCode::Parse, msg).in_file(rel).into());
    }
    if let Some(same) = current
        .into_iter()
        .flat_map(|f| f.releases.iter())
        .find(|r| r.version == new.version)
    {
        if same.sha3 == new.sha3 {
            return Ok(Append::AlreadyListed);
        }
        let msg = format!(
            "version {} is already listed, with another file",
            new.version
        );
        return Err(Diagnostic::error(ErrorCode::VersionOrder, msg)
            .in_file(rel)
            .with_hint(
                "A version is released once: raise the version, then run `zbot release` again.",
            )
            .into());
    }
    let existing = state
        .files
        .get(&rel)
        .map(|b| String::from_utf8_lossy(b).into_owned());
    let mut text = existing.unwrap_or_else(|| starter::RELEASES.to_owned());
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push('\n');
    text.push_str(&row::text(new)?);
    read::<ReleasesFile>(&rel, text.as_bytes()).map_err(|d| {
        let hint = if d.code == ErrorCode::VersionOrder {
            "A new version must be higher than every earlier version of its channel and every stable one."
        } else {
            "Fix releases.toml so it reads, then submit again."
        };
        Failure::from(d.in_file(&rel).with_hint(hint))
    })?;
    let create = !state.has(&rel);
    Ok(Append::Write(Write { rel, text, create }))
}

/// Whether no bot of publisher `handle` has a release row besides those of this submit, so
/// its publisher file may not be merged yet.
pub fn first_release(state: &RepoState, handle: &Handle) -> bool {
    let rows = state
        .bots
        .values()
        .filter(|b| b.listing.as_ref().is_some_and(|l| l.publisher == *handle))
        .filter_map(|b| b.releases.as_ref())
        .map(|r| r.releases.len())
        .sum::<usize>();
    rows <= 1
}
