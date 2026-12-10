//! Markdown for message text: emphasis, code, quotes, and escaping what members typed.
//!
//! Zaun clients render Discord-flavoured Markdown: `**bold**`, `*italic*`, `__underline__`,
//! `~~strike~~`, `||spoiler||`, `` `code` ``, fenced blocks, `> ` quotes, `# ` headings, `-# `
//! subtext, lists, `[label](https://…)` links and the mention tags of [`crate::mention`]. A
//! backslash keeps the next character as typed. There is no timestamp tag (`<t:…>`): write
//! times as text ([`crate::time::utc`], [`crate::time::ago`]).
//!
//! ```
//! use zaun_bot::markdown::{bold, code, escape};
//!
//! let name = "*star* <@everyone>";
//! assert_eq!(bold(&escape(name)), r"**\*star\* \<\@everyone>**");
//! assert_eq!(code("a`b"), "`` a`b ``");
//! ```

/// Characters that start inline Markdown or a tag anywhere in a line.
const INLINE: &[char] = &['\\', '*', '_', '~', '`', '|', '<', '[', '@'];
/// Characters that start a block (heading, list, quote) at the start of a line.
const LINE_START: &[char] = &['#', '-', '>'];

/// `text` with every Markdown character escaped, so it shows exactly as typed: names, titles
/// and anything else a member wrote. Also defuses `@everyone` and mention tags.
#[must_use]
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    let mut line_start = true;
    for c in text.chars() {
        let at_start = line_start && !c.is_whitespace();
        if INLINE.contains(&c) || (at_start && LINE_START.contains(&c)) {
            out.push('\\');
        }
        if !c.is_whitespace() || c == '\n' {
            line_start = c == '\n';
        }
        out.push(c);
    }
    out
}

/// `**text**`.
#[must_use]
pub fn bold(text: &str) -> String {
    format!("**{text}**")
}

/// `*text*`.
#[must_use]
pub fn italic(text: &str) -> String {
    format!("*{text}*")
}

/// `__text__`.
#[must_use]
pub fn underline(text: &str) -> String {
    format!("__{text}__")
}

/// `~~text~~`.
#[must_use]
pub fn strike(text: &str) -> String {
    format!("~~{text}~~")
}

/// `||text||`: hidden until clicked.
#[must_use]
pub fn spoiler(text: &str) -> String {
    format!("||{text}||")
}

/// Inline code. Line breaks become spaces (inline code is one line); text holding a backtick
/// is wrapped in double backticks.
#[must_use]
pub fn code(text: &str) -> String {
    let one_line = text.replace(['\r', '\n'], " ");
    if one_line.contains('`') {
        format!("`` {one_line} ``")
    } else {
        format!("`{one_line}`")
    }
}

/// A fenced code block, highlighted as `lang` when given (`"rust"`, `"json"`, or `""`). A
/// fence inside `text` is broken with a zero-width space so it cannot end the block early.
#[must_use]
pub fn code_block(lang: &str, text: &str) -> String {
    let body = text.replace("```", "`\u{200b}``");
    let nl = if body.ends_with('\n') { "" } else { "\n" };
    format!("```{lang}\n{body}{nl}```")
}

/// Each line of `text` as a quote (`> `). An empty text quotes an empty line.
#[must_use]
pub fn quote(text: &str) -> String {
    let lines: Vec<String> = text.split('\n').map(|l| format!("> {l}")).collect();
    lines.join("\n")
}

/// `-# text`: small, muted text under a message.
#[must_use]
pub fn subtext(text: &str) -> String {
    format!("-# {text}")
}

/// `[label](url)`: a masked link (`https://` only; clients ask before opening it).
#[must_use]
pub fn link(label: &str, url: &str) -> String {
    format!("[{}]({url})", label.replace(['[', ']'], ""))
}
