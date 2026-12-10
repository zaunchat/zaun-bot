//! [`Pages`]: a long list split into pages, with ◀ ▶ buttons whose custom ids say which page
//! to show.
//!
//! ```
//! use zaun_bot::Pages;
//!
//! let lines: Vec<String> = (1..=25).map(|n| format!("{n}. item")).collect();
//! let pages = Pages::new(lines, 10);
//! assert_eq!(pages.len(), 3);
//! assert!(pages.page(2).starts_with("21. item"));
//! // Buttons route to "page" with the list's key and the target page:
//! // "page:warns:1" (◀), "page:warns:3" (▶), the middle one reads "Page 3 of 3".
//! let reply = pages.reply("page", "warns", 2);
//! ```

use crate::{CreateActionRow, CreateButton, CreateMessage};

/// A list split into pages of text. Always at least one (maybe empty) page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pages(Vec<String>);

impl Pages {
    /// `per_page` lines a page (at least 1), joined by line breaks.
    #[must_use]
    pub fn new<S: Into<String>>(lines: impl IntoIterator<Item = S>, per_page: usize) -> Self {
        let lines: Vec<String> = lines.into_iter().map(Into::into).collect();
        let pages: Vec<String> = lines
            .chunks(per_page.max(1))
            .map(|c| c.join("\n"))
            .collect();
        Self::from_pages(pages)
    }

    /// As many whole lines a page as fit in `max_scalars` (an embed description holds 4 096,
    /// a message 4 000). A single longer line gets a page of its own, cut to fit.
    #[must_use]
    pub fn by_length<S: Into<String>>(
        lines: impl IntoIterator<Item = S>,
        max_scalars: usize,
    ) -> Self {
        let mut pages = Vec::new();
        let mut page = String::new();
        let mut len = 0;
        for line in lines {
            let line = crate::text::truncate(&line.into(), max_scalars);
            let n = line.chars().count();
            if len > 0 && len + 1 + n > max_scalars {
                pages.push(core::mem::take(&mut page));
                len = 0;
            }
            if len > 0 {
                page.push('\n');
                len += 1;
            }
            page.push_str(&line);
            len += n;
        }
        if len > 0 {
            pages.push(page);
        }
        Self::from_pages(pages)
    }

    /// Pages made elsewhere.
    #[must_use]
    pub fn from_pages(mut pages: Vec<String>) -> Self {
        if pages.is_empty() {
            pages.push(String::new());
        }
        Self(pages)
    }

    /// How many pages there are (at least 1).
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Always `false`: there is at least one page. (For clippy's `len_without_is_empty`.)
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        false
    }

    /// Page `index` (0-based), clamped to the last one.
    #[must_use]
    pub fn page(&self, index: usize) -> &str {
        let i = index.min(self.0.len() - 1);
        self.0.get(i).map_or("", String::as_str)
    }

    /// ◀ "Page n of N" ▶: buttons with custom ids `"<route>:<key>:<page>"` for the pages
    /// before and after `index`, disabled at the ends. `None` for a single page.
    #[must_use]
    pub fn buttons(&self, route: &str, key: &str, index: usize) -> Option<CreateActionRow> {
        let n = self.len();
        if n < 2 {
            return None;
        }
        let i = index.min(n - 1);
        let id = |p: usize| format!("{route}:{key}:{p}");
        let label = format!("Page {} of {n}", i + 1);
        Some(CreateActionRow::buttons([
            CreateButton::secondary(id(i.saturating_sub(1)), "◀").disabled(i == 0),
            CreateButton::secondary(format!("{route}:{key}:{i}:at"), label).disabled(true),
            CreateButton::secondary(id(i + 1), "▶").disabled(i + 1 >= n),
        ]))
    }

    /// Page `index` as a message with its buttons: answer the first view with it, and a
    /// button click with `ctx.update_message(pages.reply(…))`.
    #[must_use]
    pub fn reply(&self, route: &str, key: &str, index: usize) -> CreateMessage {
        let reply = CreateMessage::new().content(self.page(index));
        match self.buttons(route, key, index) {
            Some(row) => reply.row(row),
            None => reply,
        }
    }
}
