//! The full-tree check after a submit: the registry's own `check_repo`, with the official
//! catalog when one is given, plus the TODO lines the starter files left.

use std::path::Path;

use zaun_registry::keys::{KeyKind, PublicKeyFile, public_key_from_b64};
use zaun_registry::repo::RepoState;
use zaun_registry::signing::{SIGNATURE_TEXT_BYTES_MAX, VerifiedCatalog, verify_catalog};
use zaun_registry::spec::limits::CATALOG_BYTES_MAX;
use zaun_registry::spec::{AppId, RegistryConfig, RegistryKey};
use zaun_registry::validate::{RepoContext, check_repo};
use zaun_registry::{Diagnostic, ErrorCode};

use super::starter;
use crate::files::read_capped;
use crate::output::Failure;

/// The official catalog a community registry checks app ids against: `--official FILE`, or
/// else `catalog.json` in the registry checkout or the directory above it, with `.sig`
/// beside it, verified offline with `policy.official.key` from `registry.toml`.
/// `--official-key` only confirms that key. `None` for a registry with no official policy.
pub fn official(
    root: &Path,
    registry: &RegistryConfig,
    file: Option<&Path>,
    key: Option<&str>,
    now: u64,
) -> Result<Option<VerifiedCatalog>, Failure> {
    let Some(policy) = &registry.policy.official else {
        return Ok(None);
    };
    if let Some(key) = key {
        let key_path = Path::new(key);
        let given = if key_path.is_file() {
            PublicKeyFile::read(key_path)?
                .expect_kind(KeyKind::Registry)?
                .key
        } else {
            public_key_from_b64(key)?
        };
        if given != policy.key.0 {
            return Err(Diagnostic::error(
                ErrorCode::CatalogRegistry,
                "--official-key is not the policy.official.key in registry.toml",
            )
            .in_file("registry.toml")
            .with_hint("Leave out --official-key: zbot reads the official key from registry.toml.")
            .into());
        }
    }
    let found = file.map(Path::to_path_buf).or_else(|| {
        [root.join("catalog.json"), root.join("../catalog.json")]
            .into_iter()
            .find(|p| p.is_file())
    });
    let Some(file) = found else {
        return Err(Diagnostic::error(
            ErrorCode::Fetch,
            "this community registry checks app ids against the official catalog, and none was found",
        )
        .in_file("registry.toml")
        .with_hint(format!(
            "Download catalog.json and catalog.json.sig from {} into the registry checkout (Git ignores them), or pass --official FILE.",
            policy.catalog_url
        ))
        .into());
    };
    let file = file.as_path();
    let pk = policy.key.0.clone();
    let bytes = read_capped(file, u64::try_from(CATALOG_BYTES_MAX).unwrap_or(u64::MAX))?;
    let mut sig_path = file.as_os_str().to_owned();
    sig_path.push(".sig");
    if !Path::new(&sig_path).is_file() {
        return Err(Diagnostic::error(
            ErrorCode::Fetch,
            format!("{} has no catalog.json.sig beside it", file.display()),
        )
        .with_hint("Download catalog.json.sig from the same place as catalog.json.")
        .into());
    }
    let sig = read_capped(
        Path::new(&sig_path),
        u64::try_from(SIGNATURE_TEXT_BYTES_MAX).unwrap_or(u64::MAX),
    )?;
    let sig = String::from_utf8_lossy(&sig);
    let verified = verify_catalog(&RegistryKey(pk), &bytes, &sig, now, None)
        .map_err(|d| d.in_file(file.display().to_string()))?;
    Ok(Some(verified))
}

/// Lines a starter file marked for the publisher, still in the bot's listing or README.
/// This is a `zbot` check; `zreg validate` does not look for the mark.
pub fn todos(state: &RepoState, app_id: &AppId) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for (rel, code) in [
        ("listing.toml", ErrorCode::Parse),
        ("README.md", ErrorCode::Readme),
    ] {
        let path = format!("bots/{app_id}/{rel}");
        let Some(bytes) = state.bytes(&path) else {
            continue;
        };
        let lines: Vec<String> = String::from_utf8_lossy(bytes)
            .lines()
            .enumerate()
            .filter(|(_, l)| l.contains(starter::TODO))
            .map(|(i, _)| (i + 1).to_string())
            .collect();
        if !lines.is_empty() {
            let msg = format!(
                "{rel} still has {} on line {}",
                starter::TODO,
                lines.join(", ")
            );
            out.push(
                Diagnostic::error(code, msg)
                    .in_file(path)
                    .with_hint("Do what each TODO(zbot) line asks and delete the mark, then run `zbot submit` again."),
            );
        }
    }
    out
}

/// Every finding of the whole registry checkout at `root`.
pub fn check(root: &Path, app_id: &AppId, official: Option<&VerifiedCatalog>) -> Vec<Diagnostic> {
    let loaded = RepoState::load(root);
    let mut out = loaded.diagnostics;
    let ctx = RepoContext { official };
    out.extend(check_repo(&loaded.state, &ctx).into_iter().map(|d| {
        let fetch = d.code == ErrorCode::Fetch && d.file.as_deref() == Some("registry.toml");
        if official.is_none() && fetch {
            let url = loaded.state.registry.as_ref().and_then(|r| r.policy.official.as_ref());
            let url = url.map_or_else(String::new, |o| format!(" from {}", o.catalog_url));
            return d.with_hint(format!(
                "Download catalog.json and catalog.json.sig{url}, then pass --official catalog.json --official-key <official registry key>."
            ));
        }
        d
    }));
    out.extend(todos(&loaded.state, app_id));
    out
}
