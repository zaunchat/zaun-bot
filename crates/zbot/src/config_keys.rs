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

/// At most 32 keys: `[a-z0-9_]`, 1-64 bytes, starting with a letter; descriptions 1-200
/// characters; defaults at most 4 KiB; no default on a secret.
pub fn check(table: &ConfigTable) -> Result<(), String> {
    if table.len() > 32 {
        return Err("at most 32 config keys".to_owned());
    }
    for (key, k) in table {
        let ok = (1..=64).contains(&key.len())
            && key.starts_with(|c: char| c.is_ascii_lowercase())
            && key
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
        if !ok {
            return Err(format!(
                "config key `{key}` must be 1-64 of a-z, 0-9 and _, starting with a letter"
            ));
        }
        if !(1..=200).contains(&k.description.chars().count()) {
            return Err(format!("config.{key}.description must be 1-200 characters"));
        }
        if k.default.as_ref().is_some_and(|d| d.len() > 4096) {
            return Err(format!("config.{key}.default must be at most 4 KiB"));
        }
        if k.secret && k.default.is_some() {
            return Err(format!(
                "config.{key} is secret, so it cannot have a default: the manifest is public"
            ));
        }
    }
    Ok(())
}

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
    use super::{ConfigKey, ConfigTable, check, describe};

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
        assert!(check(&t).is_ok());
        assert_eq!(
            describe(&t),
            [
                "api_token: Where the media server listens (secret: the value is never shown)",
                "media_server: Where the media server listens (default `http://127.0.0.1:8787`)"
            ]
        );
        t.insert("leaky".into(), key(Some("hunter2"), true));
        assert!(check(&t).is_err_and(|e| e.contains("secret")));
        let mut t = ConfigTable::new();
        for bad in ["Media", "1st", "", "media-server"] {
            t.clear();
            t.insert(bad.into(), key(None, false));
            assert!(check(&t).is_err(), "{bad}");
        }
    }
}
