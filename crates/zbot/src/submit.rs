//! `zbot submit`: adds a verified release to a local checkout of a registry (a fork), with a
//! starter listing and publisher file when they are new, then runs the registry's full-tree
//! check, as `zreg validate` does.

mod plan;
mod publisher;
mod releases;
mod starter;
mod tree;

use std::path::PathBuf;

use zaun_registry::package::{PackageLimits, inspect};
use zaun_registry::repo::RepoState;
use zaun_registry::spec::{AppId, Handle, HttpsUrl, Login};
use zaun_registry::validate::check_artifact_url;
use zaun_registry::{Diagnostic, ErrorCode};

use crate::files::{read_capped, write_atomic, write_new};
use crate::output::{Failure, Outcome, Report};
use crate::record::{Overrides, Record};
use crate::{clock, row};

/// What `zbot submit` takes.
pub struct SubmitArgs {
    /// The registry checkout.
    pub registry: PathBuf,
    /// The signed package.
    pub package: PathBuf,
    /// Where the package was uploaded.
    pub url: String,
    /// The publisher's handle.
    pub publisher: String,
    /// For a new publisher file: the GitHub login and numeric id of its maintainer.
    pub github: (Option<String>, Option<u64>),
    /// Overrides of the release record: source repository, commit and repository id.
    pub source: Overrides,
    /// A downloaded official catalog, for a community registry, and a key to confirm.
    pub official: (Option<PathBuf>, Option<String>),
}

fn usage(what: &str) -> impl Fn(String) -> Failure + '_ {
    move |e| Failure::Usage(format!("{what}: {e}"))
}

/// `zbot submit`.
pub fn run(args: SubmitArgs) -> Outcome {
    let root = &args.registry;
    let state = RepoState::load(root).state;
    let Some(registry) = state.registry.clone() else {
        return Err(Failure::Usage(format!(
            "{}: not a registry checkout (no valid registry.toml)",
            root.display()
        )));
    };
    let limits = PackageLimits::from(&registry.policy);
    let bytes = read_capped(&args.package, limits.max_bytes)?;
    let pkg =
        inspect(&bytes, &limits).map_err(|d| d.in_file(args.package.display().to_string()))?;
    let rec = Record::resolve(&args.package, &pkg.sha3, &args.source)?;
    let handle: Handle = args.publisher.parse().map_err(usage("--publisher"))?;
    let url: HttpsUrl = args
        .url
        .parse()
        .map_err(|e: String| Diagnostic::error(ErrorCode::Link, format!("--url: {e}")))?;
    let app_id: AppId = pkg.header.app_id.parse().map_err(usage("app_id"))?;
    let account = match &args.github {
        (Some(login), Some(id)) => Some((
            login.parse::<Login>().map_err(usage("--github-login"))?,
            *id,
        )),
        (None, None) => None,
        _ => {
            return Err(Failure::Usage(
                "pass --github-login and --github-id together".to_owned(),
            ));
        }
    };
    // Before anything is written: a community registry needs the official catalog.
    let official = tree::official(
        root,
        &registry,
        args.official.0.as_deref(),
        args.official.1.as_deref(),
        clock::unix_secs()?,
    )?;
    let today = clock::today()?;
    let who = plan::Who {
        handle: &handle,
        account,
        today: &today,
    };
    let mut writes: Vec<plan::Write> = publisher::publisher(&state, &who, &pkg, &app_id)?
        .into_iter()
        .collect();
    let new_publisher = !writes.is_empty();
    let repo = plan::listing(
        &state,
        &handle,
        &rec.source_repo,
        &pkg,
        &app_id,
        &mut writes,
    )?;
    check_artifact_url(&url, Some(&repo), &registry.policy)?;
    if repo.host() == "github.com" && rec.repo_id.is_none() {
        return Err(Diagnostic::error(
            ErrorCode::SourceRepo,
            format!("the release needs repo_id, the numeric id of {repo}"),
        )
        .with_hint("Pass --repo-id (`gh api repos/OWNER/NAME --jq .id` prints it).")
        .into());
    }
    let new = row::row(&pkg, url, &rec, today)?;
    let added = match releases::append(&state, &app_id, &new)? {
        releases::Append::Write(w) => {
            writes.push(w);
            true
        }
        releases::Append::AlreadyListed => false,
    };
    let mut r = Report::default();
    r.extend(crate::naming::warning(app_id.as_str()));
    if let (true, Some(login)) = (new_publisher, &args.github.0) {
        r.extend(crate::naming::login_warning(app_id.as_str(), login));
    }
    for w in &writes {
        let path = root.join(&w.rel);
        if w.create {
            write_new(&path, &w.text)?;
            r.line(format!("created {}", w.rel));
        } else {
            write_atomic(&path, w.text.as_bytes())?;
            r.line(format!("updated {}", w.rel));
        }
    }
    if added {
        r.line(format!("added release {} of {app_id}", new.version));
    } else {
        r.line(format!(
            "release {} of {app_id} is already listed with this file",
            new.version
        ));
    }
    let found = tree::check(root, &app_id, official.as_ref());
    r.line(String::new());
    if found
        .iter()
        .any(|d| d.severity == zaun_registry::Severity::Error)
    {
        r.line(
            "Fix the errors below, then run `zbot submit` again: it keeps what is already right.",
        );
    } else {
        let after = RepoState::load(root).state;
        r.line(starter::next_steps(
            &handle,
            &app_id,
            new.version.as_str(),
            releases::first_release(&after, &handle),
        ));
    }
    r.set("app_id", app_id.to_string());
    r.set("version", new.version.to_string());
    r.set("row_added", added);
    r.set("new_publisher", new_publisher);
    r.set(
        "written",
        writes.iter().map(|w| w.rel.clone()).collect::<Vec<_>>(),
    );
    r.extend(found);
    Ok(r)
}
