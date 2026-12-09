//! A `releases.toml` row for a verified package, as the registry's own type writes it.

use serde::Serialize;
use zaun_registry::package::VerifiedPackage;
use zaun_registry::spec::{Date, HttpsUrl, ReleaseRow, Version};
use zaun_registry::{Diagnostic, ErrorCode};

use crate::output::Failure;
use crate::record::Record;

/// The row for `package`, uploaded at `url`, built as `record` says, added on `date`.
pub fn row(
    package: &VerifiedPackage,
    url: HttpsUrl,
    record: &Record,
    date: Date,
) -> Result<ReleaseRow, Failure> {
    let version: Version = package
        .header
        .version
        .parse()
        .map_err(|e: String| Diagnostic::error(ErrorCode::Version, e))?;
    Ok(ReleaseRow {
        channel: version.channel(),
        version,
        url,
        sha3: package.sha3.clone(),
        header_hash: package.header_hash.clone(),
        size: package.size,
        key: package.key,
        source_rev: record.source_rev.clone(),
        repo_id: record.repo_id,
        date,
        changelog: None,
        yanked: None,
    })
}

#[derive(Serialize)]
struct One<'a> {
    release: [&'a ReleaseRow; 1],
}

/// The row as a `[[release]]` table.
pub fn text(row: &ReleaseRow) -> Result<String, Failure> {
    toml::to_string(&One { release: [row] }).map_err(|e| Failure::Usage(e.to_string()))
}
