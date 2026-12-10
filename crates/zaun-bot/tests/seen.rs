//! `Seen`: a message's creation or deletion runs the bot's handler once, across restarts.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use zaun_bot::framework::Seen;
use zaun_bot::framework::seen::{KEPT, KEY};
use zaun_bot::kv::{Backend, Memory};
use zaun_bot::types::{Event, Mentions, Message, MessageDeleted, MessageEvent, Reaction};

fn created(id: &str) -> Event {
    Event::MessageCreated(MessageEvent {
        message: Message {
            message_id: id.into(),
            channel_id: "c".into(),
            sequence: 1,
            author_id: "a".into(),
            created_at: 1,
            edited_at: None,
            content: "1".into(),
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
        },
        is_dm: false,
    })
}

fn deleted(id: &str) -> Event {
    Event::MessageDeleted(MessageDeleted {
        channel_id: "c".into(),
        message_id: id.into(),
    })
}

#[test]
fn a_message_event_runs_once() {
    let mut seen = Seen::with_backend(Memory::new());
    assert!(seen.first_time(&created("m1")));
    assert!(!seen.first_time(&created("m1")));
    // Its deletion is another event, once too.
    assert!(seen.first_time(&deleted("m1")));
    assert!(!seen.first_time(&deleted("m1")));
    assert!(seen.first_time(&created("m2")));
}

#[test]
fn a_restart_remembers_what_was_handled() {
    let storage = Memory::new();
    let mut before = Seen::with_backend(storage.clone());
    for n in 0..80 {
        assert!(before.first_time(&created(&format!("m{n}"))));
    }
    // A new instance over the same storage: the latest `KEPT` are known.
    let mut after = Seen::with_backend(storage.clone());
    for n in (80 - KEPT)..80 {
        assert!(!after.first_time(&created(&format!("m{n}"))), "m{n}");
    }
    assert!(after.first_time(&created("m80")));
    let stored = storage.get(KEY).unwrap().unwrap();
    assert!(stored.len() < 2_000, "{}", stored.len());
}

#[test]
fn other_events_are_never_held_back() {
    let mut seen = Seen::with_backend(Memory::new());
    let reaction = || {
        Event::ReactionAdded(Reaction {
            channel_id: "c".into(),
            message_id: "m".into(),
            member_id: "a".into(),
            emoji: "👍".into(),
        })
    };
    assert!(seen.first_time(&reaction()));
    assert!(seen.first_time(&reaction()));
}
