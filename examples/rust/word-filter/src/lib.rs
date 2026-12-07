//! A word filter on `on_review`: a post or edit with a blocked word is refused (its sender sees
//! the reason), one with a flagged word is published and reported to the moderators. The
//! word lists are the owner's settings.
//!
//! Members holding `MANAGE_MESSAGES` in the channel are let through. The host reviews
//! everyone, moderators and the owner included; skipping them is this bot's choice, made from
//! the author's permissions the item carries.

use zaun_bot::prelude::*;
use zaun_bot::review::permissions::MANAGE_MESSAGES;

#[derive(Default)]
struct WordFilter {
    blocked: Vec<String>,
    flagged: Vec<String>,
}

/// `"a, B ,c"` → `["a", "b", "c"]`.
fn words(list: &str) -> Vec<String> {
    list.split(',')
        .map(|w| w.trim().to_lowercase())
        .filter(|w| !w.is_empty())
        .collect()
}

impl WordFilter {
    fn configure(&mut self, config: &Config) {
        self.blocked = words(config.get_or("blocked_words", ""));
        self.flagged = words(config.get_or("flagged_words", ""));
    }

    /// The first word of `list` in `text`.
    fn find<'a>(list: &'a [String], text: &str) -> Option<&'a str> {
        list.iter()
            .find(|w| text.contains(w.as_str()))
            .map(String::as_str)
    }
}

/// Everything a reader would see: the text and the embeds' titles, descriptions and fields.
fn visible_text(item: &ReviewItem) -> String {
    let mut text = item.content.to_lowercase();
    for e in &item.embeds {
        for part in [&e.title, &e.description].into_iter().flatten() {
            text.push('\n');
            text.push_str(&part.to_lowercase());
        }
        for f in &e.fields {
            text.push('\n');
            text.push_str(&format!("{} {}", f.name, f.value).to_lowercase());
        }
    }
    text
}

impl Bot for WordFilter {
    fn on_start(&mut self, config: &Config) {
        self.configure(config);
    }

    fn on_config(&mut self, config: &Config) {
        self.configure(config);
    }

    fn on_review(&mut self, item: ReviewItem) -> Verdict {
        if item.author_has(MANAGE_MESSAGES) {
            return Verdict::Allow;
        }
        let text = visible_text(&item);
        if Self::find(&self.blocked, &text).is_some() {
            return Verdict::block("Your message has a word this community does not allow.");
        }
        if let Some(word) = Self::find(&self.flagged, &text) {
            return Verdict::flag(format!("contains \"{word}\""));
        }
        Verdict::Allow
    }
}

export_bot!(WordFilter);
