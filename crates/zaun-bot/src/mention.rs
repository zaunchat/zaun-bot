//! Mentions: the text that shows them (`<@id>`, `<@&id>`, `@everyone`) and what a message
//! names in its `mentions`. Zaun names mentions explicitly: the host never reads them from the
//! text, so a message notifies only who its [`Mentions`] list.

use crate::types::{Id, Mentions};

/// The text that shows `@everyone`.
pub const EVERYONE: &str = "@everyone";
/// Most members one message may mention (spec §12).
pub const MAX_MEMBERS: usize = 50;
/// Most roles one message may mention (spec §12).
pub const MAX_ROLES: usize = 20;

/// The text that shows a member mention: `<@id>` (discord.js `userMention`).
#[must_use]
pub fn member(id: &str) -> String {
    format!("<@{id}>")
}

/// The text that shows a role mention: `<@&id>` (discord.js `roleMention`).
#[must_use]
pub fn role(id: &str) -> String {
    format!("<@&{id}>")
}

/// The text that shows a channel reference: `<#id>` (discord.js `channelMention`). It links
/// to the channel and notifies nobody.
#[must_use]
pub fn channel(id: &str) -> String {
    format!("<#{id}>")
}

/// No mentions.
#[must_use]
pub fn none() -> Mentions {
    Mentions {
        everyone: false,
        members: Vec::new(),
        roles: Vec::new(),
    }
}

/// Whether `id` is a well-formed Zaun id: 16 bytes in unpadded base64url (22 characters, the
/// last one of `A`, `Q`, `g`, `w`).
#[must_use]
pub fn is_id(id: &str) -> bool {
    let b = id.as_bytes();
    b.len() == 22
        && b.iter()
            .all(|c| c.is_ascii_alphanumeric() || *c == b'-' || *c == b'_')
        && matches!(b[21], b'A' | b'Q' | b'g' | b'w')
}

/// The mentions `content` shows: `<@id>` (and Discord's `<@!id>`) for members, `<@&id>` for
/// roles, `@everyone`. Each id once, in order, at most [`MAX_MEMBERS`] members and
/// [`MAX_ROLES`] roles; malformed ids are skipped. Use it only on text the bot wrote: on
/// text from members it would mention whoever they named.
#[must_use]
pub fn parse(content: &str) -> Mentions {
    let mut out = none();
    out.everyone = content.contains(EVERYONE);
    let mut rest = content;
    while let Some(start) = rest.find("<@") {
        rest = &rest[start + 2..];
        // A tag ends at the first `>`; a `<` or a space first means this was not one.
        let end = rest
            .find(|c: char| c == '>' || c == '<' || c.is_whitespace())
            .unwrap_or(rest.len());
        if !rest[end..].starts_with('>') {
            continue;
        }
        let inner = &rest[..end];
        let (is_role, id) = match inner.as_bytes().first() {
            Some(b'&') => (true, &inner[1..]),
            Some(b'!') => (false, &inner[1..]),
            _ => (false, inner),
        };
        if is_id(id) {
            let (list, max) = if is_role {
                (&mut out.roles, MAX_ROLES)
            } else {
                (&mut out.members, MAX_MEMBERS)
            };
            push_unique(list, id, max);
        }
        rest = &rest[end + 1..];
    }
    out
}

/// Adds `id` to `list` unless it is there or the list holds `max`.
pub(crate) fn push_unique(list: &mut Vec<Id>, id: &str, max: usize) {
    if list.len() < max && !list.iter().any(|x| x == id) {
        list.push(id.to_owned());
    }
}

/// Merges `more` into `into`: `everyone` if either has it, each member and role once.
pub(crate) fn merge(into: &mut Mentions, more: Mentions) {
    into.everyone |= more.everyone;
    for m in more.members {
        push_unique(&mut into.members, &m, usize::MAX);
    }
    for r in more.roles {
        push_unique(&mut into.roles, &r, usize::MAX);
    }
}

impl Mentions {
    /// Whether member `id` is named.
    #[must_use]
    pub fn has_member(&self, id: &str) -> bool {
        self.members.iter().any(|m| m == id)
    }

    /// Whether role `id` is named.
    #[must_use]
    pub fn has_role(&self, id: &str) -> bool {
        self.roles.iter().any(|r| r == id)
    }

    /// Whether a member with `member_id` and `role_ids` is mentioned: by id, by one of its
    /// roles, or by `@everyone`.
    #[must_use]
    pub fn includes(&self, member_id: &str, role_ids: &[Id]) -> bool {
        self.everyone || self.has_member(member_id) || role_ids.iter().any(|r| self.has_role(r))
    }

    /// Whether nobody is mentioned.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        !self.everyone && self.members.is_empty() && self.roles.is_empty()
    }
}

impl crate::types::Member {
    /// The text that shows a mention of this member: `<@member_id>`.
    #[must_use]
    pub fn mention(&self) -> String {
        member(&self.member_id)
    }
}

impl crate::types::Role {
    /// The text that shows a mention of this role: `<@&role_id>`.
    #[must_use]
    pub fn mention(&self) -> String {
        role(&self.role_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "AAAAAAAAAAAAAAAAAAAAAA";
    const B: &str = "BBBBBBBBBBBBBBBBBBBBBQ";

    #[test]
    fn parse_finds_members_roles_and_everyone_once_each() {
        // `<@ x` and `<@&` are not tags; the well-formed tags right after them still count.
        const C: &str = "CCCCCCCCCCCCCCCCCCCCCg";
        let text = format!("hi <@ x <@{C}> <@{A}> <@!{A}> <@&<@&{B}> @everyone <@{B}x> <@&short>");
        let m = parse(&text);
        assert!(m.everyone);
        assert_eq!(m.members, vec![C.to_owned(), A.to_owned()]);
        assert_eq!(m.roles, vec![B.to_owned()]);
        assert_eq!(member(A), format!("<@{A}>"));
        assert_eq!(role(B), format!("<@&{B}>"));
    }

    #[test]
    fn parse_skips_malformed_ids_and_stops_at_the_limits() {
        assert!(
            !is_id("AAAAAAAAAAAAAAAAAAAAAB"),
            "a 16-byte id ends in A, Q, g or w"
        );
        let many: String = (0..60).map(|n| format!("<@{n:0>21}A>")).collect();
        assert_eq!(parse(&many).members.len(), MAX_MEMBERS);
        assert!(parse("plain text").is_empty());
    }

    #[test]
    fn includes_counts_members_roles_and_everyone() {
        let m = parse(&format!("<@&{B}>"));
        assert!(m.includes(A, &[B.to_owned()]));
        assert!(!m.includes(A, &[]));
        assert!(parse("@everyone").includes(A, &[]));
    }
}
