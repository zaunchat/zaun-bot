//! `zbot inspect`: what a package is and what it asks for, in plain words.

use std::path::Path;

use zaun_community_protocol::signed::{parse_package, verify_package};
use zaun_registry::signing::package_diagnostic;
use zaun_registry::spec::limits::PACKAGE_BYTES_MAX;
use zaun_registry::spec::{KeyId, to_hex};
use zaun_registry::{Diagnostic, ErrorCode};

use crate::files::read_capped;
use crate::hostcheck;
use crate::manifest::Manifest;
use crate::output::{Failure, Outcome, Report};
use crate::perms;

/// `zbot inspect`. Unsigned development packages are shown too, and said to be unsigned.
pub fn run(path: &Path) -> Outcome {
    let at = path.display().to_string();
    let file = read_capped(path, PACKAGE_BYTES_MAX)?;
    let pkg = parse_package(&file)
        .and_then(|p| verify_package(p, true))
        .map_err(|e| package_diagnostic(&e).in_file(&at))?;
    hostcheck::manifest(&pkg.manifest).map_err(|d| d.in_file(&at))?;
    let m: Manifest = serde_json::from_slice(&pkg.manifest).map_err(|e| {
        Diagnostic::error(ErrorCode::Manifest, format!("manifest: {e}")).in_file(&at)
    })?;
    let h = &pkg.header;
    let mut r = Report::default();
    r.line(format!("{} {} ({})", m.name, m.version, m.app_id));
    if let Some(d) = &m.description {
        r.line(format!("  {d}"));
    }
    let built = crate::package::built_world(&pkg.component);
    if built == h.world {
        r.line(format!("  world      {}", h.world));
    } else {
        r.line(format!(
            "  world      {} (minimum host world; built for {built})",
            h.world
        ));
    }
    r.line(format!(
        "  component  {} KiB, sha3-256 {}",
        pkg.component.len() / 1024,
        to_hex(&h.component_sha3)
    ));
    let day = crate::clock::date_of(h.created_at / 86_400_000)
        .map_or_else(|_| format!("{} ms", h.created_at), |d| format!("{d} (UTC)"));
    r.line(format!("  built at   {day}"));
    match pkg.publisher {
        None => {
            r.line("  signature  NONE (development package; hosts refuse it unless allow_unsigned)")
        }
        Some(id) => r.line(format!(
            "  signature  valid, by publisher key {}",
            KeyId(id)
        )),
    }
    r.line("");
    r.line("If granted everything it asks for, this bot can:");
    for line in wants(&m)
        .map_err(|e| Failure::from(Diagnostic::error(ErrorCode::Manifest, e).in_file(&at)))?
    {
        r.line(format!("  - {line}"));
    }
    if !m.config.is_empty() {
        r.line("");
        r.line("Settings the owner sets (zaun-host bot config):");
        for line in crate::config_keys::describe(&m.config) {
            r.line(format!("  - {line}"));
        }
    }
    Ok(r)
}

/// The manifest's request in plain words.
fn wants(m: &Manifest) -> Result<Vec<String>, String> {
    let bits: u64 = m
        .permissions
        .parse()
        .map_err(|_| "permissions is not a decimal".to_owned())?;
    let mut out = vec!["answer its own slash commands, buttons and forms".to_owned()];
    out.extend(perms::describe(bits));
    let c = &m.capabilities;
    if c.message_content == Some(true) {
        out.push("READ EVERY MESSAGE in the channels it can see (message content)".to_owned());
    }
    if c.members == Some(true) {
        out.push("list all members".to_owned());
    }
    if c.presence == Some(true) {
        out.push("see who is online".to_owned());
    }
    if c.timers == Some(true) {
        out.push("run on a timer".to_owned());
    }
    if c.attachments == Some(true) {
        out.push("upload files".to_owned());
    }
    if c.voice == Some(true) {
        out.push(
            "join voice channels and play audio (end-to-end encrypted, like a member)".to_owned(),
        );
    }
    if c.dms == Some(true) {
        out.push("send direct messages to members who allow them, and read theirs".to_owned());
    }
    if c.review == Some(true) {
        out.push(
            "READ EVERY POST AND EDIT BEFORE ANYONE ELSE, in the channels it can see, and block \
             or report it (moderators and the owner included)"
                .to_owned(),
        );
    }
    if !m.events.is_empty() {
        out.push(format!("receive these events: {}", m.events.join(", ")));
    }
    if let Some(bytes) = c.storage_bytes {
        out.push(format!("store up to {} KiB of its own data", bytes / 1024));
    }
    match c.network.as_deref() {
        Some(hosts) if !hosts.is_empty() => out.push(format!(
            "contact these internet hosts: {} (they learn your host's network address)",
            hosts.join(", ")
        )),
        _ => out.push("no internet access".to_owned()),
    }
    for addr in c.local_network.iter().flatten() {
        let place = if crate::local_network::is_loopback(addr) {
            "a server on the host's own machine"
        } else {
            "a server on the host's local network"
        };
        out.push(format!(
            "may reach {place} ({addr}, plain http allowed), only if the operator allows that address"
        ));
    }
    Ok(out)
}
