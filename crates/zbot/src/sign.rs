//! `zbot sign`: signs a package (unsigned, or signed by another key) with the publisher key,
//! then checks it as a host would.

use std::path::{Path, PathBuf};

use zaun_community_protocol::signed::parse_package;
use zaun_registry::signing::{package_diagnostic, sign_package};
use zaun_registry::spec::limits::PACKAGE_BYTES_MAX;

use crate::files::{read_capped, write_atomic};
use crate::keys;
use crate::output::{Outcome, Report};

/// `zbot sign <in.zbot> [--key PATH] [-o OUT]`. Without `-o` the input is replaced.
pub fn run(input: &Path, key: Option<&Path>, out: Option<PathBuf>) -> Outcome {
    let key = keys::load(key)?;
    let file = read_capped(input, PACKAGE_BYTES_MAX)?;
    // Keep the package's own `created_at`, so signing the same file twice gives the same
    // header.
    let parsed = parse_package(&file)
        .map_err(|e| package_diagnostic(&e).in_file(input.display().to_string()))?;
    let created_at = parsed.header.created_at;
    let before = parsed
        .header
        .publisher_key
        .as_ref()
        .map(zaun_registry::spec::KeyId::of);
    let signed = sign_package(&file, &key, created_at)
        .map_err(|d| d.in_file(input.display().to_string()))?;
    let out = out.unwrap_or_else(|| input.to_path_buf());
    write_atomic(&out, &signed.bytes)?;
    let mut report = Report::default();
    report.line(format!("signed {} with key {}", out.display(), signed.key));
    report.line(format!("  sha3         {}", signed.sha3));
    report.line(format!("  header_hash  {}", signed.header_hash));
    if let Some(old) = before.filter(|old| *old != signed.key) {
        report.line(format!(
            "WARNING: this replaced a signature by key {old}. Hosts that installed the bot signed by that key treat this as a different bot and ask for a reinstall."
        ));
    }
    report.set("file", out.display().to_string());
    report.set("key", signed.key.to_string());
    report.set("sha3", signed.sha3.to_string());
    report.set("header_hash", signed.header_hash.to_string());
    Ok(report)
}
