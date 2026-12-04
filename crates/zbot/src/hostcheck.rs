//! The checks a host and a registry run on a manifest and a world, through their own code:
//! the protocol's `Manifest` type and `validate`, and the registry's rules for members the
//! host does not define and for display text.

use zaun_community_protocol::command::Validate as _;
use zaun_community_protocol::command::object::Manifest;
use zaun_community_protocol::signed::SUPPORTED_WORLDS;
use zaun_registry::spec::{ReleaseManifest, check_display_text};
use zaun_registry::{Diagnostic, ErrorCode};

const HINT: &str = "Fix zaun-bot.toml as the message says, then pack again; hosts refuse a bot whose manifest breaks their rules.";
const REGISTRY_HINT: &str =
    "Registries refuse this manifest; fix zaun-bot.toml if you will publish the bot to one.";

fn refuse(message: impl Into<String>) -> Diagnostic {
    Diagnostic::error(ErrorCode::Manifest, message).with_hint(HINT)
}

/// The host's rules on manifest JSON as packed. Returns the host's parsed manifest.
pub fn manifest(bytes: &[u8]) -> Result<Manifest, Diagnostic> {
    let parsed: Manifest = serde_json::from_slice(bytes)
        .map_err(|e| refuse(format!("manifest: the host would refuse it: {e}")))?;
    parsed
        .validate()
        .map_err(|e| refuse(format!("manifest: {e}")))?;
    Ok(parsed)
}

/// What a registry refuses beyond the host's rules: members the host does not define, and
/// display text that is not plain. Warnings: a bot that never goes to a registry may keep
/// them.
pub fn registry_rules(bytes: &[u8], parsed: &Manifest) -> Vec<Diagnostic> {
    let warn = |m: String| Diagnostic::warning(ErrorCode::Manifest, m).with_hint(REGISTRY_HINT);
    let mut out = Vec::new();
    let unknown = serde_json::from_slice(bytes)
        .map_err(|e| e.to_string())
        .and_then(ReleaseManifest::from_json)
        .map(|m| m.unknown_members());
    match unknown {
        Ok(list) if list.is_empty() => {}
        Ok(list) => out.push(warn(format!(
            "manifest: members the host does not define: {}",
            list.join(", ")
        ))),
        Err(e) => out.push(warn(format!("manifest: {e}"))),
    }
    if let Err(e) = check_display_text(parsed) {
        out.push(warn(e));
    }
    out
}

/// Refuses a world no host runs.
pub fn world(world: &str) -> Result<(), Diagnostic> {
    if SUPPORTED_WORLDS.contains(&world) {
        return Ok(());
    }
    Err(Diagnostic::error(
        ErrorCode::World,
        format!(
            "world {world} is not supported; hosts run {}",
            SUPPORTED_WORLDS.join(", ")
        ),
    )
    .with_hint("Build with a zbot and SDK release whose world hosts run."))
}
