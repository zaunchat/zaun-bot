//! Small text helpers bots keep writing: plurals, cutting to a limit, templates, lists.
//!
//! ```
//! use zaun_bot::text::{fill, plural, split_list, truncate};
//!
//! assert_eq!(plural(3, "vote", "votes"), "3 votes");
//! assert_eq!(truncate("Hello, world", 6), "Hello…");
//! assert_eq!(fill("Welcome, {name}!", &[("name", "Sam")]), "Welcome, Sam!");
//! assert_eq!(split_list("red, green , ,blue"), ["red", "green", "blue"]);
//! ```

/// `"1 vote"`, `"2 votes"`, `"0 votes"`; any integer type.
#[must_use]
pub fn plural<N>(n: N, one: &str, many: &str) -> String
where
    N: Copy + core::fmt::Display + TryInto<u8>,
{
    let is_one = n.try_into().ok() == Some(1);
    format!("{n} {}", if is_one { one } else { many })
}

/// `text` cut to at most `max` Unicode scalars (the unit Zaun's limits count), ending in `…`
/// when cut. `max` 0 gives the empty text.
#[must_use]
pub fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_owned();
    }
    let Some(keep) = max.checked_sub(1) else {
        return String::new();
    };
    let mut out: String = text.chars().take(keep).collect();
    out.push('…');
    out
}

/// `template` with each `{key}` replaced by its value: `fill("Hi {member}", &[("member",
/// &mention)])`. Unknown `{…}` stay as written; values are not escaped.
#[must_use]
pub fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut out = template.to_owned();
    for (key, value) in values {
        out = out.replace(&format!("{{{key}}}"), value);
    }
    out
}

/// The items of a list a member typed: split on `|` or `;` when the text holds either (so
/// items may contain commas), else on `,`; trimmed, empty items dropped.
#[must_use]
pub fn split_list(text: &str) -> Vec<String> {
    let items: Vec<&str> = if text.contains(['|', ';']) {
        text.split(['|', ';']).collect()
    } else {
        text.split(',').collect()
    };
    items
        .into_iter()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

/// `**key:** value` lines joined by line breaks: the body of a log or details embed.
#[must_use]
pub fn key_values(pairs: &[(&str, &str)]) -> String {
    let lines: Vec<String> = pairs.iter().map(|(k, v)| format!("**{k}:** {v}")).collect();
    lines.join("\n")
}

/// A member id from what a member typed: a bare id, or a mention (`<@id>`, `<@!id>`). `None`
/// when it is neither.
#[must_use]
pub fn member_id(text: &str) -> Option<String> {
    let t = text.trim();
    let inner = t
        .strip_prefix("<@")
        .and_then(|r| r.strip_suffix('>'))
        .map_or(t, |r| r.strip_prefix('!').unwrap_or(r));
    crate::mention::is_id(inner).then(|| inner.to_owned())
}

/// Ordinary colours for embeds and containers (`0xRRGGBB`), so a bot's red is everyone's red.
pub mod color {
    /// Errors, bans, deletions.
    pub const RED: u32 = 0xe0_3131;
    /// Warnings, kicks.
    pub const ORANGE: u32 = 0xf0_8c00;
    /// Timeouts, pending things.
    pub const YELLOW: u32 = 0xf5_9f00;
    /// Success, joins.
    pub const GREEN: u32 = 0x2f_9e44;
    /// Information.
    pub const BLUE: u32 = 0x1c_7ed6;
    /// Highlights.
    pub const VIOLET: u32 = 0x70_48e8;
    /// Closed, neutral.
    pub const GRAY: u32 = 0x86_8e96;
}
