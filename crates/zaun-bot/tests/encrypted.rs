//! End-to-end encrypted channels (zaun:bot 1.3) over the fake host: asking whether a channel
//! is encrypted, creating one, and telling the host's refusal of a post there.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::*;
use zaun_bot::channel_admin::NewChannel;
use zaun_bot::testing;
use zaun_bot::types::{Channel, HostError};

type R<T> = std::result::Result<T, HostError>;

fn channel(id: &str) -> Channel {
    Channel {
        channel_id: id.into(),
        name: "private".into(),
        kind: "text".into(),
        topic: None,
        parent_id: None,
        position: 0,
        participants: vec![],
        retention: None,
    }
}

fn sealed() -> HostError {
    HostError {
        code: "BAD_REQUEST".into(),
        detail: Some("sealed".into()),
        retry_after_ms: None,
    }
}

#[test]
fn a_channel_says_whether_it_is_encrypted() {
    testing::reset();
    testing::answer::<R<bool>>("channels.encrypted", Ok(true));
    testing::answer::<R<bool>>("channels.encrypted", Ok(false));
    let ctx = bot_ctx();
    assert!(ctx.channel("C1").is_encrypted().unwrap());
    assert!(!channel("C2").is_encrypted().unwrap());
    let msg = message("M1", "C3", A, "");
    assert!(
        msg.channel().is_encrypted().is_err(),
        "unanswered: NOT_FOUND"
    );
    let calls = testing::calls();
    let names: Vec<_> = calls.iter().map(|c| c.name).collect();
    assert_eq!(names, ["channels.encrypted"; 3]);
    let ids: Vec<_> = calls.iter().map(|c| c.args[0].as_str()).collect();
    assert_eq!(ids, ["\"C1\"", "\"C2\"", "\"C3\""]);
}

#[test]
fn an_encrypted_channel_is_created_with_its_own_call() {
    testing::reset();
    testing::answer::<R<Channel>>("channels.create_encrypted", Ok(channel("C9")));
    let made = NewChannel::text("private")
        .topic("members only")
        .create_encrypted()
        .unwrap();
    assert_eq!(made.channel_id, "C9");
    bot_ctx()
        .community()
        .channels()
        .create_encrypted(&NewChannel::text("second"))
        .unwrap_err();
    let calls = testing::calls();
    assert_eq!(
        calls.iter().map(|c| c.name).collect::<Vec<_>>(),
        ["channels.create_encrypted"; 2]
    );
    assert!(calls[0].args[0].contains("members only"));
    assert!(calls[1].args[0].contains("second"));
}

#[test]
fn a_refused_post_in_an_encrypted_channel_is_recognised() {
    testing::reset();
    testing::answer::<R<String>>("messages.send", Err(sealed()));
    let err = bot_ctx().channel("C1").send("hello").unwrap_err();
    assert!(err.is_encrypted_channel());
    let other = HostError {
        detail: Some("content".into()),
        ..sealed()
    };
    assert!(!other.is_encrypted_channel());
    let forbidden = HostError {
        code: "FORBIDDEN".into(),
        ..sealed()
    };
    assert!(!forbidden.is_encrypted_channel());
}
