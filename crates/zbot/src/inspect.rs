//! `zbot inspect`: what a package is and what it asks for, in plain words.

use std::path::Path;

use crate::manifest::{self, Manifest};
use crate::package::{self, PUBLIC_KEY_LEN, Reader};
use crate::perms;

/// The signed header's fields.
struct Header {
    app_id: String,
    version: String,
    publisher_key: Vec<u8>,
    world: String,
    manifest_sha3: [u8; 32],
    component_sha3: [u8; 32],
    created_at: u64,
}

fn text(r: &mut Reader<'_>) -> Result<String, String> {
    String::from_utf8(r.bytes(256)?.to_vec()).map_err(|_| "header text is not UTF-8".to_owned())
}

fn array<const N: usize>(r: &mut Reader<'_>) -> Result<[u8; N], String> {
    r.take(N)?
        .try_into()
        .map_err(|_| "truncated header".to_owned())
}

fn header(bytes: &[u8]) -> Result<Header, String> {
    let mut r = Reader(bytes);
    if r.take(1)? != [0x01] || text(&mut r)? != "zaun-bot/v1" {
        return Err("unknown header format".to_owned());
    }
    let h = Header {
        app_id: text(&mut r)?,
        version: text(&mut r)?,
        publisher_key: r.take(PUBLIC_KEY_LEN)?.to_vec(),
        world: text(&mut r)?,
        manifest_sha3: array(&mut r)?,
        component_sha3: array(&mut r)?,
        created_at: u64::from_be_bytes(array(&mut r)?),
    };
    if !r.0.is_empty() {
        return Err("trailing bytes in the header".to_owned());
    }
    Ok(h)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// `zbot inspect`.
pub fn run(path: &Path) -> Result<(), String> {
    let file = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let pkg = package::read(&file)?;
    let h = header(&pkg.header)?;
    if package::sha3(&pkg.manifest) != h.manifest_sha3
        || package::sha3(&pkg.component) != h.component_sha3
    {
        return Err("hash mismatch: the package was modified after it was built".to_owned());
    }
    let m: Manifest =
        serde_json::from_slice(&pkg.manifest).map_err(|e| format!("manifest: {e}"))?;
    manifest::check(&m)?;
    if m.app_id != h.app_id || m.version != h.version {
        return Err("the manifest does not match the signed header".to_owned());
    }
    let unsigned = pkg.signature.iter().all(|b| *b == 0);
    println!("{} {} ({})", m.name, m.version, m.app_id);
    if let Some(d) = &m.description {
        println!("  {d}");
    }
    println!("  world      {}", h.world);
    println!(
        "  component  {} KiB, sha3-256 {}",
        pkg.component.len() / 1024,
        hex(&h.component_sha3)
    );
    println!("  built at   {} ms", h.created_at);
    if unsigned {
        println!("  signature  NONE (development package; hosts refuse it unless allow_unsigned)");
    } else {
        println!(
            "  publisher  key sha3 {} (signature not verified by zbot yet)",
            hex(&package::sha3(&h.publisher_key))
        );
    }
    println!("\nIf granted everything it asks for, this bot can:");
    for line in wants(&m)? {
        println!("  - {line}");
    }
    if !m.config.is_empty() {
        println!("\nSettings the owner sets (zaun-host bot config):");
        for line in crate::config_keys::describe(&m.config) {
            println!("  - {line}");
        }
    }
    Ok(())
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
