//! Interactions built by hand, for tests that run natively (no host).
#![allow(dead_code)]

use zaun_bot::InteractionContext;
use zaun_bot::types::{
    CommandData, CommandKind, ComponentData, Member, ModalData, OptionKind, OptionValue,
    ReceivedOption, Resolved,
};

pub const A: &str = "AAAAAAAAAAAAAAAAAAAAAQ";
pub const B: &str = "BBBBBBBBBBBBBBBBBBBBBQ";

pub fn member(id: &str, roles: &[&str]) -> Member {
    Member {
        member_id: id.to_owned(),
        display_name: "Sam".to_owned(),
        role_ids: roles.iter().map(|r| (*r).to_owned()).collect(),
        joined_at: 0,
        bot_id: None,
        voice_channel: None,
        status_text: None,
        status_emoji: None,
    }
}

pub fn ctx(member_id: &str, roles: &[&str], app_permissions: u64) -> InteractionContext {
    InteractionContext {
        id: "I1".to_owned(),
        bot_id: "BOT".to_owned(),
        channel_id: "C1".to_owned(),
        member: member(member_id, roles),
        app_permissions,
        locale: None,
        message: None,
        created_at: 0,
    }
}

pub fn resolved() -> Resolved {
    Resolved {
        members: vec![],
        roles: vec![],
        channels: vec![],
        messages: vec![],
        attachments: vec![],
    }
}

pub fn opt(name: &str, kind: OptionKind, value: OptionValue) -> ReceivedOption {
    ReceivedOption {
        name: name.to_owned(),
        kind,
        value,
        focused: false,
    }
}

pub fn command(
    name: &str,
    group: Option<&str>,
    sub: Option<&str>,
    options: Vec<ReceivedOption>,
) -> CommandData {
    CommandData {
        command_id: "CMD".to_owned(),
        name: name.to_owned(),
        kind: CommandKind::ChatInput,
        group: group.map(str::to_owned),
        sub_command: sub.map(str::to_owned),
        options,
        resolved: resolved(),
        target_id: None,
    }
}

pub fn component(custom_id: &str) -> ComponentData {
    ComponentData {
        custom_id: custom_id.to_owned(),
        component_type: 2,
        values: vec![],
        resolved: resolved(),
    }
}

pub fn modal(custom_id: &str) -> ModalData {
    ModalData {
        custom_id: custom_id.to_owned(),
        components: vec![],
        resolved: resolved(),
    }
}

use zaun_bot::Interaction;
use zaun_bot::types::InteractionData;

pub fn i_command(ctx: InteractionContext, data: CommandData) -> Interaction {
    Interaction::new(ctx, InteractionData::Command(data))
}

pub fn i_button(ctx: InteractionContext, custom_id: &str) -> Interaction {
    Interaction::new(ctx, InteractionData::Component(component(custom_id)))
}

pub fn i_modal(ctx: InteractionContext, custom_id: &str) -> Interaction {
    Interaction::new(ctx, InteractionData::ModalSubmit(modal(custom_id)))
}

pub fn i_autocomplete(ctx: InteractionContext, data: CommandData) -> Interaction {
    Interaction::new(ctx, InteractionData::Autocomplete(data))
}

/// A `Context` for a bot whose `ready` said it is member `B`.
pub fn bot_ctx() -> zaun_bot::Context {
    zaun_bot::Context {
        me: Some(zaun_bot::types::Ready {
            bot_id: "BOT".into(),
            member_id: B.into(),
            community_id: "COMMUNITY".into(),
        }),
    }
}

pub fn message(id: &str, channel: &str, author: &str, content: &str) -> zaun_bot::types::Message {
    zaun_bot::types::Message {
        message_id: id.into(),
        channel_id: channel.into(),
        sequence: 1,
        author_id: author.into(),
        created_at: 0,
        edited_at: None,
        content: content.into(),
        embeds: vec![],
        components: vec![],
        flags: 0,
        reply_to: None,
        mentions: zaun_bot::types::Mentions {
            everyone: false,
            members: vec![],
            roles: vec![],
        },
        attachments: vec![],
        interaction: None,
    }
}
