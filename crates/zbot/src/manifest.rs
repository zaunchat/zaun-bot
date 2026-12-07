//! `zaun-bot.toml` (source form) → the manifest JSON inside a package (specification §8.13).

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::config_keys::{self, ConfigTable};
use crate::perms;

/// The source manifest: like the package manifest, but permissions are names.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Source {
    app_id: String,
    version: String,
    name: String,
    description: Option<String>,
    #[serde(default)]
    permissions: Vec<String>,
    #[serde(default)]
    capabilities: Capabilities,
    #[serde(default)]
    events: Vec<String>,
    limits: Option<Limits>,
    update_url: Option<String>,
    #[serde(default)]
    config: ConfigTable,
}

/// What the bot asks for beyond permission bits.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Capabilities {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_content: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub members: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub presence: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timers: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachments: Option<bool>,
    /// Direct messages with members (§8.15).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dms: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice: Option<bool>,
    /// Read members' posts and edits before anyone receives them, and allow, block or flag
    /// each (`on-review`, §8.13 "Review"). The owner approves it at install.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub storage_bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub network: Option<Vec<String>>,
    /// Exact `host:port` addresses next to the host (a media server on the same machine),
    /// reachable over `http://` too. Operator-only: hosts refuse it unless their ceiling lists
    /// the address.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_network: Option<Vec<String>>,
}

/// Requested resource limits; the host may lower them.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpu_ms: Option<u32>,
}

/// The manifest as packed (JSON).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub app_id: String,
    pub version: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Decimal permission bits.
    pub permissions: String,
    #[serde(default)]
    pub capabilities: Capabilities,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limits: Option<Limits>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub update_url: Option<String>,
    /// Settings the owner sets (`[config]`).
    #[serde(default, skip_serializing_if = "ConfigTable::is_empty")]
    pub config: ConfigTable,
}

/// Reads and checks `<dir>/zaun-bot.toml`.
pub fn load(dir: &Path) -> Result<Manifest, String> {
    let path = dir.join("zaun-bot.toml");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let src: Source = toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let manifest = Manifest {
        permissions: perms::encode(&src.permissions)?.to_string(),
        app_id: src.app_id,
        version: src.version,
        name: src.name,
        description: src.description,
        capabilities: src.capabilities,
        events: src.events,
        limits: src.limits,
        update_url: src.update_url,
        config: src.config,
    };
    check(&manifest)?;
    Ok(manifest)
}

/// The state-free rules of §4.9 and §8.13.
pub fn check(m: &Manifest) -> Result<(), String> {
    let labels: Vec<&str> = m.app_id.split('.').collect();
    let label_ok = |l: &&str| {
        !l.is_empty()
            && l.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    };
    if !(3..=64).contains(&m.app_id.len()) || labels.len() < 2 || !labels.iter().all(label_ok) {
        return Err(format!(
            "app_id `{}` must be lowercase reverse-DNS, 3-64 bytes",
            m.app_id
        ));
    }
    let core = m.version.split('-').next().unwrap_or_default();
    let semver = core.split('.').count() == 3 && core.split('.').all(|p| p.parse::<u64>().is_ok());
    if !semver || m.version.contains('+') || m.version.len() > 64 {
        return Err(format!(
            "version `{}` must be MAJOR.MINOR.PATCH[-pre]",
            m.version
        ));
    }
    if !(1..=32).contains(&m.name.chars().count()) {
        return Err("name must be 1-32 characters".to_owned());
    }
    if m.description
        .as_ref()
        .is_some_and(|d| d.chars().count() > 400)
    {
        return Err("description must be at most 400 characters".to_owned());
    }
    if m.capabilities
        .network
        .as_ref()
        .is_some_and(|n| n.len() > 32)
    {
        return Err("at most 32 network hosts".to_owned());
    }
    config_keys::check(&m.config)?;
    for addr in m.capabilities.local_network.iter().flatten() {
        crate::local_network::check(addr)?;
    }
    if m.capabilities
        .local_network
        .as_ref()
        .is_some_and(|n| n.len() > 8)
    {
        return Err("at most 8 local_network addresses".to_owned());
    }
    if m.update_url
        .as_ref()
        .is_some_and(|u| !u.to_ascii_lowercase().starts_with("https://"))
    {
        return Err("update_url must be an https:// link".to_owned());
    }
    Ok(())
}
