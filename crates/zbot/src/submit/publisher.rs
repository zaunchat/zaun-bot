//! The publisher file of a submit: checked when it exists, started when it is new.

use zaun_registry::package::VerifiedPackage;
use zaun_registry::repo::RepoState;
use zaun_registry::spec::{AppId, KeyStatus, Publisher, read};
use zaun_registry::{Diagnostic, ErrorCode};

use super::plan::{Who, Write, refuse};
use super::starter;
use crate::output::Failure;

/// Checks the signing key and namespace against an existing publisher file.
fn existing(
    p: &Publisher,
    pkg: &VerifiedPackage,
    app_id: &AppId,
    file: &str,
) -> Result<(), Failure> {
    let key = pkg.key;
    match p.keys.iter().find(|k| k.id == key).map(|k| k.status) {
        Some(KeyStatus::Active) => {}
        Some(KeyStatus::Revoked) => {
            return Err(refuse(
                ErrorCode::KeyRevoked,
                format!("key {key} is revoked"),
                file,
            ));
        }
        Some(KeyStatus::Retired) | None => {
            let msg = format!(
                "the package is signed by {key}, which is not an active key of this publisher"
            );
            return Err(Diagnostic::error(ErrorCode::KeyUnknown, msg)
                .in_file(file)
                .with_hint(format!(
                    "Sign with an active key, or add a [[keys]] row with id = \"{key}\" in its own pull request first; submit the release after it merges."
                ))
                .into());
        }
    }
    if !p.namespaces.iter().any(|c| c.name.contains(app_id)) {
        let msg = format!("{app_id} is not under a namespace of this publisher");
        return Err(refuse(ErrorCode::Namespace, msg, file));
    }
    Ok(())
}

/// The publisher file to create, if the publisher is new.
pub fn publisher(
    state: &RepoState,
    who: &Who<'_>,
    pkg: &VerifiedPackage,
    app_id: &AppId,
) -> Result<Option<Write>, Failure> {
    let rel = format!("publishers/{}.toml", who.handle);
    if let Some(p) = state.publishers.get(who.handle.as_str()) {
        existing(p, pkg, app_id, &rel)?;
        return Ok(None);
    }
    if state.has(&rel) {
        let msg = "the publisher file does not parse; fix it first".to_owned();
        return Err(refuse(ErrorCode::Parse, msg, &rel));
    }
    let Some((login, id)) = &who.account else {
        return Err(Failure::Usage(format!(
            "{rel} is new: pass --github-login and --github-id of the GitHub account that opens the pull request \
             (`gh api users/LOGIN --jq .id` prints the id)"
        )));
    };
    let own = format!("io.github.{}.", login.as_str().to_ascii_lowercase());
    if app_id.as_str().starts_with("io.github.") && !app_id.as_str().starts_with(&own) {
        let msg = format!("{app_id} is under another GitHub account's namespace, not {login}'s");
        return Err(Diagnostic::error(ErrorCode::Namespace, msg)
            .in_file(&rel)
            .with_hint(format!(
                "Use an app id under {own}*, or the login of the account it names."
            ))
            .into());
    }
    let text = starter::publisher(app_id, login, *id, pkg.key, who.today);
    // The starter must read, or nothing is written.
    read::<Publisher>(&rel, text.as_bytes()).map_err(|d| {
        Failure::from(d.in_file(&rel).with_hint(
            "zbot cannot start a publisher file for this app id; write publishers/<handle>.toml by hand (see the registry's example).",
        ))
    })?;
    Ok(Some(Write {
        text,
        rel,
        create: true,
    }))
}
