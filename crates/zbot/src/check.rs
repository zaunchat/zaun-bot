//! `zbot check`: the host's manifest rules and world support, on a bot project, its
//! `zaun-bot.toml`, or a `.zbot` package.

use std::path::Path;

use zaun_community_protocol::signed::{PACKAGE_MAGIC, parse_package};
use zaun_registry::signing::package_diagnostic;
use zaun_registry::spec::limits::PACKAGE_BYTES_MAX;
use zaun_registry::{Diagnostic, ErrorCode};

use crate::files::read_capped;
use crate::output::{Failure, Outcome, Report};
use crate::{hostcheck, manifest, package};

/// The manifest JSON and world of `path`.
fn read(path: &Path) -> Result<(Vec<u8>, String, String), Failure> {
    let at = path.display().to_string();
    if path.is_dir() {
        return read(&path.join("zaun-bot.toml"));
    }
    let bytes = read_capped(path, PACKAGE_BYTES_MAX)?;
    if bytes.starts_with(PACKAGE_MAGIC) {
        let parsed = parse_package(&bytes).map_err(|e| package_diagnostic(&e).in_file(&at))?;
        return Ok((parsed.manifest, parsed.header.world, at));
    }
    let m = manifest::load_file(path).map_err(|e| {
        Diagnostic::error(ErrorCode::Manifest, e)
            .in_file(&at)
            .with_hint("Fix zaun-bot.toml as the message says; docs/manifest.md lists every field.")
    })?;
    let json = serde_json::to_vec(&m).map_err(|e| Failure::Usage(e.to_string()))?;
    Ok((json, package::WORLD.to_owned(), at))
}

/// `zbot check [DIR|FILE]`.
pub fn run(path: &Path) -> Outcome {
    let (json, world, at) = read(path)?;
    let mut report = Report::default();
    let mut found = Vec::new();
    match hostcheck::manifest(&json) {
        Ok(m) => {
            report.line(format!("{} {} ({})", m.name, m.version, m.app_id));
            let warnings = hostcheck::registry_rules(&json, &m);
            found.extend(warnings.into_iter().map(|d| d.in_file(&at)));
            found.extend(crate::naming::warning(&m.app_id).map(|d| d.in_file(&at)));
            report.set("app_id", m.app_id);
            report.set("version", m.version);
        }
        Err(d) => found.push(d.in_file(&at)),
    }
    if let Err(d) = hostcheck::world(&world) {
        found.push(d.in_file(&at));
    }
    found.extend(hostcheck::world_warning(&world).map(|d| d.in_file(&at)));
    if !found
        .iter()
        .any(|d| d.severity == zaun_registry::Severity::Error)
    {
        report.line(format!(
            "  manifest passes the host's rules; world {world} is supported"
        ));
    }
    report.set("world", world);
    report.extend(found);
    Ok(report)
}
