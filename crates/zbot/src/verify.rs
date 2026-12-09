//! `zbot verify`: every check registry CI runs on a package file, in plain words.

use std::path::Path;

use zaun_registry::package::{PackageLimits, inspect};
use zaun_registry::spec::limits::PACKAGE_BYTES_MAX;

use crate::files::read_capped;
use crate::output::{Outcome, Report};

/// `zbot verify <file.zbot>`.
pub fn run(path: &Path) -> Outcome {
    let bytes = read_capped(path, PACKAGE_BYTES_MAX)?;
    let v = inspect(&bytes, &PackageLimits::default())
        .map_err(|d| d.in_file(path.display().to_string()))?;
    let m = v.manifest.manifest();
    let component = zaun_community_protocol::signed::parse_package(&bytes)
        .map(|p| p.component.len())
        .unwrap_or_default();
    let mut r = Report::default();
    r.line(format!("{} {} ({})", m.name, m.version, m.app_id));
    r.line(format!("  signature   valid, by publisher key {}", v.key));
    r.line(format!("  world       {} (hosts run it)", v.header.world));
    r.line("  manifest    passes the host's rules and the registry's text rules");
    r.line(format!(
        "  component   a valid WebAssembly component, {} KiB",
        component / 1024
    ));
    r.line(format!("  sha3        {}", v.sha3));
    r.line(format!("  header_hash {}", v.header_hash));
    r.line(format!("  size        {} bytes", v.size));
    r.line(
        "The file passes every check a registry runs on a package. Registry CI also checks \
         the release row, your publisher file and the download.",
    );
    r.set("app_id", m.app_id.clone());
    r.set("version", m.version.clone());
    r.set("world", v.header.world.clone());
    r.set("key", v.key.to_string());
    r.set("sha3", v.sha3.to_string());
    r.set("header_hash", v.header_hash.to_string());
    r.set("size", v.size);
    r.set("component_sha256", v.component_sha256.to_string());
    Ok(r)
}
