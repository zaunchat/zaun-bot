//! Builders become the WIT records, and object and manager methods become the raw calls they
//! stand for, checked over the fake host.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::*;
use zaun_bot::prelude::*;
use zaun_bot::testing;
use zaun_bot::types::{Component, MessageFlags, RowItem};

#[test]
fn create_message_builds_the_body_and_reply_to() {
    let msg = CreateMessage::new()
        .content("hi")
        .embeds([CreateEmbed::new().title("a"), CreateEmbed::new().title("b")])
        .components([CreateActionRow::buttons([CreateButton::primary("x", "X")])])
        .reply_to("M1")
        .silent();
    assert_eq!(msg.reply_to_id(), Some("M1"));
    let body = msg.build();
    assert_eq!(body.content.as_deref(), Some("hi"));
    assert_eq!(body.embeds.len(), 2);
    assert!(
        matches!(&body.components[..], [Component::ActionRow(r)] if matches!(&r.components[..], [RowItem::Button(b)] if b.custom_id.as_deref() == Some("x")))
    );
    assert!(body.flags.contains(MessageFlags::SUPPRESS_NOTIFICATIONS));
    let reply = CreateReply::new().content("x").ephemeral(true);
    assert!(
        reply
            .clone()
            .build()
            .flags
            .contains(MessageFlags::EPHEMERAL)
    );
    assert!(
        !reply
            .ephemeral(false)
            .build()
            .flags
            .contains(MessageFlags::EPHEMERAL)
    );
    assert_eq!(
        CreateMessage::from("text").build().content.as_deref(),
        Some("text")
    );
}

#[test]
fn create_command_builds_options_and_sub_commands() {
    let cmd = CreateCommand::new("tickets", "Tickets")
        .sub_command(
            CreateSubCommand::new("open", "Open one")
                .option(CreateCommandOption::string("topic", "About").required()),
        )
        .build();
    assert_eq!(cmd.name, "tickets");
    assert_eq!(cmd.options.len(), 1);
}

#[test]
fn messages_and_channels_call_the_host() {
    testing::reset();
    let msg = message("M1", "C1", A, "hello");
    msg.react("👍").unwrap();
    msg.pin().unwrap();
    msg.reactions().remove_all().unwrap();
    msg.reactions().remove("👍", A).unwrap();
    msg.channel().messages().fetch("M0").unwrap_err();
    msg.channel()
        .send(CreateMessage::new().content("x").reply_to("M1"))
        .unwrap();
    msg.delete().unwrap();
    msg.channel().messages().unpin("M1").unwrap();
    let calls = testing::calls();
    let names: Vec<_> = calls.iter().map(|c| c.name).collect();
    assert_eq!(
        names,
        [
            "messages.react",
            "messages.pin",
            "reactions.clear",
            "reactions.remove",
            "messages.get",
            "messages.send",
            "messages.delete",
            "messages.unpin"
        ]
    );
    assert_eq!(calls[2].args[2], "None");
    assert_eq!(calls[5].args[2], "Some(\"M1\")");
}

#[test]
fn members_call_the_host() {
    testing::reset();
    let m = member(A, &["R1"]);
    assert!(m.roles().has("R1"));
    m.roles().add("R2").unwrap();
    m.roles().remove("R1").unwrap();
    m.voice().set_channel("V2").unwrap();
    m.voice().set_mute(true).unwrap();
    m.set_nickname("Sammy").unwrap();
    m.timeout_for(std::time::Duration::from_secs(60), Some("calm"))
        .unwrap();
    m.ban(Some("spam"), Some(3600)).unwrap();
    assert_eq!(
        testing::call_names(),
        [
            "community.add_role",
            "community.remove_role",
            "voice_moderation.move_",
            "voice_moderation.mute",
            "community.set_display_name",
            "community.timeout",
            "community.ban"
        ]
    );
}

#[test]
fn the_community_managers_call_the_host() {
    testing::reset();
    let ctx = bot_ctx();
    let community = ctx.community();
    assert_eq!(community.id.as_deref(), Some("COMMUNITY"));
    testing::answer::<std::result::Result<Vec<Member>, HostError>>(
        "community.list_members",
        Ok(vec![member(A, &[]), member(B, &[])]),
    );
    let all: Vec<_> = community
        .members()
        .list()
        .collect::<std::result::Result<_, _>>()
        .unwrap();
    assert_eq!(all.len(), 2, "a short page ends the list");
    community.members().search("sa", 10).unwrap();
    community
        .channels()
        .create(&NewChannel::text("logs"))
        .unwrap_err();
    community.roles().fetch_all().unwrap();
    community.bans().remove(A, None).unwrap();
    community.invites().delete("I1").unwrap();
    community.emojis().fetch_all().unwrap();
    community.automod().fetch_all().unwrap();
    ctx.channel("C9").messages().history(None, 50).unwrap();
    assert_eq!(
        testing::call_names(),
        [
            "community.list_members",
            "community.search_members",
            "channels.create",
            "community.list_roles",
            "community.unban",
            "invites.revoke",
            "expressions.list",
            "automod.list",
            "messages.history"
        ]
    );
}

#[test]
fn queued_answers_come_back_in_order() {
    testing::reset();
    testing::answer::<std::result::Result<String, HostError>>("messages.send", Ok("first".into()));
    testing::answer::<std::result::Result<String, HostError>>(
        "messages.send",
        Err(HostError {
            code: "FORBIDDEN".into(),
            detail: None,
            retry_after_ms: None,
        }),
    );
    let ch = bot_ctx().channel("C1");
    assert_eq!(ch.send("a").unwrap(), "first");
    assert_eq!(ch.send("b").unwrap_err().code, "FORBIDDEN");
    assert_eq!(ch.send("c").unwrap(), "FAKE", "then the default");
}
