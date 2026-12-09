//! The manifest's `[config]` table: the settings an owner sets for a bot, with their
//! descriptions, defaults and which ones are secret.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// One setting the bot reads (`Config::get` in Rust, `bot.config.get` in TypeScript).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConfigKey {
    /// What it is for, shown to the owner (1-200 characters).
    pub description: String,
    /// The value until the owner sets one. Public: it is part of the signed manifest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
    /// A token or password: the host never shows its value, and it may not have a default.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub secret: bool,
}

/// The `[config]` table, in key order.
pub type ConfigTable = BTreeMap<String, ConfigKey>;

/// The table in plain words, one line per key, for `zbot inspect`.
#[must_use]
pub fn describe(table: &ConfigTable) -> Vec<String> {
    table
        .iter()
        .map(|(key, k)| {
            let value = if k.secret {
                "secret: the value is never shown".to_owned()
            } else {
                k.default
                    .as_ref()
                    .map_or_else(|| "no default".to_owned(), |d| format!("default `{d}`"))
            };
            format!("{key}: {} ({value})", k.description)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{ConfigKey, ConfigTable, describe};

    fn key(default: Option<&str>, secret: bool) -> ConfigKey {
        ConfigKey {
            description: "Where the media server listens".to_owned(),
            default: default.map(str::to_owned),
            secret,
        }
    }

    #[test]
    fn rules() {
        let mut t = ConfigTable::new();
        t.insert(
            "media_server".into(),
            key(Some("http://127.0.0.1:8787"), false),
        );
        t.insert("api_token".into(), key(None, true));
        assert_eq!(
            describe(&t),
            [
                "api_token: Where the media server listens (secret: the value is never shown)",
                "media_server: Where the media server listens (default `http://127.0.0.1:8787`)"
            ]
        );
    }
}
