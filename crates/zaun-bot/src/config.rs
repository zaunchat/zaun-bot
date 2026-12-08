//! [`Config`]: the bot's configuration values.

/// The bot's configuration: the keys its manifest declares in `[config]`, each with the
/// value the owner set or else its default. Keys with neither are absent. Given to
/// [`Bot::on_start`] and [`Bot::commands`] at start and to [`Bot::on_config`] on a change.
///
/// [`Bot::on_start`]: crate::Bot::on_start
/// [`Bot::commands`]: crate::Bot::commands
/// [`Bot::on_config`]: crate::Bot::on_config
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Config(pub Vec<(String, String)>);

impl Config {
    /// The value of `key`, if set (by the owner, or the manifest's default).
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    /// The value of `key`, or `default` when it is not set.
    #[must_use]
    pub fn get_or<'a>(&'a self, key: &str, default: &'a str) -> &'a str {
        self.get(key).unwrap_or(default)
    }
}
