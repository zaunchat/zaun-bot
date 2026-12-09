//! `zaun-bot.toml` (source form) → the manifest JSON inside a package (specification §8.13).

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::config_keys::ConfigTable;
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

/// Reads `<dir>/zaun-bot.toml`.
pub fn load(dir: &Path) -> Result<Manifest, String> {
    load_file(&dir.join("zaun-bot.toml"))
}

/// Reads a source manifest; errors do not repeat the path. The host's rules are checked on the JSON it becomes
/// ([`crate::hostcheck::manifest`]), never restated here.
pub fn load_file(path: &Path) -> Result<Manifest, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    // A parse error quotes the line it stopped at: never let that be a key.
    if zaun_registry::keys::looks_like_secret(text.as_bytes()) {
        return Err(
            "this is a secret key file, not a manifest; its contents are never shown".to_owned(),
        );
    }
    let src: Source = toml::from_str(&text).map_err(|e| e.to_string())?;
    Ok(Manifest {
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
    })
}
