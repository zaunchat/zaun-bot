//! What `zbot submit` will write, decided before anything is written: a refused submit
//! leaves the registry checkout as it was.

use zaun_registry::package::VerifiedPackage;
use zaun_registry::repo::RepoState;
use zaun_registry::spec::{AppId, Date, Handle, HttpsUrl, Listing, Login, read};
use zaun_registry::{Diagnostic, ErrorCode};

use super::starter;
use crate::output::Failure;

/// A file to write, relative to the registry root.
pub struct Write {
    /// Repository-relative path.
    pub rel: String,
    /// Its new text.
    pub text: String,
    /// Whether it is a new file (never replaces one).
    pub create: bool,
}

/// The publisher half of a submit.
pub struct Who<'a> {
    /// The handle.
    pub handle: &'a Handle,
    /// For a new publisher file: the maintainer's login and numeric id.
    pub account: Option<(Login, u64)>,
    /// Today.
    pub today: &'a Date,
}

pub(super) fn refuse(code: ErrorCode, message: String, file: &str) -> Failure {
    Diagnostic::error(code, message).in_file(file).into()
}

/// The listing to create, or a check of the existing one. Returns the source repository the
/// listing names.
pub fn listing(
    state: &RepoState,
    handle: &Handle,
    source: &HttpsUrl,
    pkg: &VerifiedPackage,
    app_id: &AppId,
    writes: &mut Vec<Write>,
) -> Result<HttpsUrl, Failure> {
    let dir = format!("bots/{app_id}");
    let rel = format!("{dir}/listing.toml");
    let listing = state
        .bots
        .get(app_id.as_str())
        .and_then(|b| b.listing.as_ref());
    let repo = match listing {
        Some(l) if l.publisher != *handle => {
            let msg = format!("the listing names publisher {}, not {handle}", l.publisher);
            return Err(refuse(ErrorCode::Ownership, msg, &rel));
        }
        Some(l) => l.source.repo.clone(),
        None if state.has(&rel) => {
            let msg = "listing.toml does not parse; fix it first".to_owned();
            return Err(refuse(ErrorCode::Parse, msg, &rel));
        }
        None => {
            let text = starter_listing(handle, source, pkg, &rel)?;
            writes.push(Write {
                rel,
                text,
                create: true,
            });
            source.clone()
        }
    };
    if !repo.as_str().eq_ignore_ascii_case(source.as_str()) {
        let msg =
            format!("the package was built from {source}, but the listing's source.repo is {repo}");
        return Err(Diagnostic::error(ErrorCode::SourceRepo, msg)
            .in_file(format!("{dir}/listing.toml"))
            .with_hint("Release from the listing's repository, or ask registry maintainers to confirm a move.")
            .into());
    }
    let readme = format!("{dir}/README.md");
    if !state.has(&readme) {
        let text = starter::readme(pkg.manifest.manifest());
        writes.push(Write {
            rel: readme,
            text,
            create: true,
        });
    }
    Ok(repo)
}

/// The starter listing, read back before it is written. A description that is not a valid
/// summary falls back to a marked line.
fn starter_listing(
    handle: &Handle,
    source: &HttpsUrl,
    pkg: &VerifiedPackage,
    rel: &str,
) -> Result<String, Failure> {
    let m = pkg.manifest.manifest();
    let text = starter::listing(handle, source, m.description.as_deref());
    if read::<Listing>(rel, text.as_bytes()).is_ok() {
        return Ok(text);
    }
    let text = starter::listing(handle, source, None);
    read::<Listing>(rel, text.as_bytes()).map_err(|d| Failure::from(d.in_file(rel)))?;
    Ok(text)
}
