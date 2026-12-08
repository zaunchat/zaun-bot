//! The paging of [`crate::moderation::purge`], apart from the host so it can be tested.

use crate::moderation::BULK_MAX;
use crate::types::{Id, Message};

/// Reads pages with `page(before)` (newest first after sorting; `before` is the oldest
/// sequence seen) and deletes each page's matches with `delete`, counting the ids it returns,
/// until `n` are deleted or a page comes back short.
pub(crate) fn run<E>(
    n: usize,
    mut keep: impl FnMut(&Message) -> bool,
    mut page: impl FnMut(Option<u64>) -> Result<Vec<Message>, E>,
    mut delete: impl FnMut(Vec<Id>) -> Result<Vec<Id>, E>,
) -> Result<Vec<Id>, E> {
    let mut deleted = Vec::new();
    let mut before = None;
    while deleted.len() < n {
        let mut messages = page(before)?;
        let Some(oldest) = messages.iter().map(|m| m.sequence).min() else {
            break;
        };
        before = Some(oldest);
        let last_page = messages.len() < BULK_MAX;
        messages.sort_by_key(|m| std::cmp::Reverse(m.sequence));
        let ids: Vec<Id> = messages
            .into_iter()
            .filter(|m| keep(m))
            .take(n - deleted.len())
            .map(|m| m.message_id)
            .collect();
        if !ids.is_empty() {
            deleted.extend(delete(ids)?);
        }
        if last_page {
            break;
        }
    }
    Ok(deleted)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Mentions;

    fn message(sequence: u64) -> Message {
        Message {
            message_id: format!("m{sequence}"),
            channel_id: "c".into(),
            sequence,
            author_id: if sequence % 2 == 0 { "even" } else { "odd" }.into(),
            created_at: sequence,
            edited_at: None,
            content: String::new(),
            embeds: Vec::new(),
            components: Vec::new(),
            flags: 0,
            reply_to: None,
            mentions: Mentions {
                everyone: false,
                members: Vec::new(),
                roles: Vec::new(),
            },
            attachments: Vec::new(),
            interaction: None,
        }
    }

    /// A channel of messages with sequences 1..=total; pages are oldest first, as a host may.
    fn history(total: u64) -> impl FnMut(Option<u64>) -> Result<Vec<Message>, ()> {
        move |before| {
            let top = before.unwrap_or(total + 1);
            let low = top.saturating_sub(BULK_MAX as u64).max(1);
            Ok((low..top).map(message).collect())
        }
    }

    #[test]
    fn deletes_the_newest_matches_across_pages_in_batches_of_100() {
        let mut batches = Vec::new();
        let deleted = run(
            120,
            |m| m.author_id == "even",
            history(500),
            |ids: Vec<Id>| {
                batches.push(ids.len());
                Ok::<_, ()>(ids)
            },
        );
        let deleted = deleted.unwrap_or_default();
        assert_eq!(deleted.len(), 120);
        assert_eq!(deleted.first().map(String::as_str), Some("m500"));
        assert_eq!(deleted.last().map(String::as_str), Some("m262"));
        assert!(batches.iter().all(|&b| b <= BULK_MAX));
        assert_eq!(batches, [50, 50, 20]);
    }

    #[test]
    fn stops_when_history_ends_and_counts_what_the_host_deleted() {
        let mut calls = 0;
        let deleted = run(
            1_000,
            |_| true,
            history(150),
            |mut ids: Vec<Id>| {
                calls += 1;
                ids.truncate(ids.len() - 1); // the host skipped one
                Ok::<_, ()>(ids)
            },
        );
        assert_eq!(calls, 2);
        assert_eq!(deleted.map(|d| d.len()), Ok(148));
    }

    #[test]
    fn nothing_to_do_never_deletes() {
        let none = run(0, |_| true, history(10), |_| Err(()));
        assert_eq!(none, Ok(Vec::new()));
        let no_match = run(5, |_| false, history(10), |_| Err(()));
        assert_eq!(no_match, Ok(Vec::new()));
        let empty = run(5, |_| true, history(0), |_| Err(()));
        assert_eq!(empty, Ok(Vec::new()));
    }

    #[test]
    fn the_first_refusal_stops_it() {
        let refused = run(5, |_| true, |_| Err("FORBIDDEN"), |ids| Ok(ids));
        assert_eq!(refused, Err("FORBIDDEN"));
    }
}
