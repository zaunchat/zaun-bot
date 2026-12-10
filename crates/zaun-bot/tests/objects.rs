//! The object layer, natively: channel kinds, override edits, roles, the cache and
//! `on_interaction_create`. Host calls are not made here (they need a host).

mod common;

use common::{A, B, command, component, ctx, member, modal};
use zaun_bot::Bot;
use zaun_bot::framework::{App, Framework, HandlerResult, Router};
use zaun_bot::prelude::*;
use zaun_bot::types::{Event, InteractionData};

fn role(id: &str, position: u32, permissions: u64) -> Role {
    Role {
        role_id: id.to_owned(),
        name: format!("role {id}"),
        color: Some(0x00ff_8800),
        position,
        permissions,
        managed_by: None,
    }
}

fn channel(id: &str, kind: &str) -> Channel {
    Channel {
        channel_id: id.to_owned(),
        name: id.to_owned(),
        kind: kind.to_owned(),
        topic: None,
        parent_id: None,
        position: 0,
        participants: vec![],
        retention: None,
    }
}

#[test]
fn channel_kinds_parse_and_keep_new_ones() {
    assert_eq!(channel("C", "voice").kind(), ChannelKind::Voice);
    assert!(channel("C", "announcement").kind().holds_messages());
    assert!(!channel("C", "category").kind().holds_messages());
    assert_eq!(
        channel("C", "forum").kind(),
        ChannelKind::Other("forum".into())
    );
    assert_eq!(channel("C", "text").mention(), "<#C>");
}

#[test]
fn override_edits_keep_the_bits_they_do_not_name() {
    let target = OverrideTarget::Role("R".into());
    let current = PermissionOverride {
        target: target.clone(),
        allow: (Permissions::ADD_REACTIONS | Permissions::SEND_MESSAGES).bits(),
        deny: Permissions::ATTACH_FILES.bits(),
    };
    let edit = OverrideEdit::new()
        .deny(Permissions::SEND_MESSAGES)
        .allow(Permissions::EMBED_LINKS)
        .inherit(Permissions::ATTACH_FILES);
    let next = edit.apply(target.clone(), Some(&current));
    assert_eq!(
        next.allow,
        (Permissions::ADD_REACTIONS | Permissions::EMBED_LINKS).bits()
    );
    assert_eq!(next.deny, Permissions::SEND_MESSAGES.bits());
    let fresh = OverrideEdit::new()
        .allow(Permissions::VIEW_CHANNEL)
        .apply(target, None);
    assert_eq!(
        (fresh.allow, fresh.deny),
        (Permissions::VIEW_CHANNEL.bits(), 0)
    );
}

#[test]
fn roles_rank_and_members_read_them() {
    let roles = [
        role(
            zaun_bot::permissions::EVERYONE_ROLE_ID,
            0,
            Permissions::SEND_MESSAGES.bits(),
        ),
        role("R1", 3, Permissions::KICK_MEMBERS.bits()),
        role("R2", 7, 0),
    ];
    assert_eq!(roles[1].hex_color(), "#ff8800");
    assert!(roles[0].is_everyone());
    assert_eq!(
        roles[2].compare_position(&roles[1]),
        std::cmp::Ordering::Greater
    );
    let m = member(A, &["R1", "R2"]);
    assert_eq!(m.roles_in(&roles).len(), 3);
    assert_eq!(m.top_role(&roles).map(|r| r.role_id.as_str()), Some("R2"));
    let p = m.permissions(&roles);
    assert!(p.contains(Permissions::KICK_MEMBERS | Permissions::SEND_MESSAGES));
}

#[test]
fn the_cache_follows_events() {
    let mut cache = Cache::new(2);
    cache.apply(&Event::MemberJoined(member(A, &[])));
    cache.apply(&Event::MemberRolesUpdated(MemberRoles {
        member_id: A.into(),
        role_ids: vec!["R1".into()],
    }));
    assert_eq!(
        cache.member(A).map(|m| m.role_ids.clone()),
        Some(vec!["R1".into()])
    );
    cache.apply(&Event::RoleCreated(role(
        "R1",
        1,
        Permissions::BAN_MEMBERS.bits(),
    )));
    assert!(
        cache
            .permissions_of(A)
            .is_some_and(|p| p.contains(Permissions::BAN_MEMBERS))
    );
    cache.apply(&Event::MemberTimedOut(MemberTimeout {
        member_id: A.into(),
        until: Some(99),
    }));
    assert_eq!(cache.timeout_until(A), Some(99));
    cache.apply(&Event::ChannelCreated(channel("V", "voice")));
    let state = VoiceStateChange {
        member_id: A.into(),
        channel_id: Some("V".into()),
        self_mute: false,
        self_deaf: false,
        server_mute: false,
        server_deaf: false,
    };
    cache.apply(&Event::VoiceStateUpdated(state.clone()));
    assert_eq!(cache.voice_members("V"), [&A.to_owned()]);
    cache.apply(&Event::VoiceStateUpdated(VoiceStateChange {
        channel_id: None,
        ..state
    }));
    assert!(cache.voice_members("V").is_empty());
    cache.apply(&Event::MemberLeft(A.into()));
    assert!(cache.member(A).is_none() && cache.timeout_until(A).is_none());
    cache.apply(&Event::ChannelDeleted("V".into()));
    assert!(cache.channel("V").is_none());
}

#[test]
fn the_cache_keeps_the_most_recent_members() {
    let mut cache = Cache::new(2);
    for id in [A, B, "C"] {
        cache.remember(member(id, &[]));
    }
    assert!(cache.member(A).is_none());
    assert!(cache.member(B).is_some() && cache.member("C").is_some());
}

/// Takes every interaction in one place.
#[derive(Default)]
struct OnePlace {
    seen: Vec<String>,
}

impl EventHandler for OnePlace {
    fn interaction_create(&mut self, _: &Context, interaction: Interaction) -> Result {
        self.seen.push(match interaction {
            Interaction::Command(c) => format!("command {}", c.name()),
            Interaction::Button(c) => format!("button {}", c.custom_id()),
            Interaction::Select(c) => format!("select {}", c.custom_id()),
            Interaction::Modal(m) => format!("modal {}", m.custom_id()),
            Interaction::Autocomplete(_) => "autocomplete".into(),
        });
        Ok(())
    }
}

impl Framework for OnePlace {
    fn router() -> Router<Self> {
        Router::new().command(
            CreateCommand::new("routed", "Routed"),
            |s: &mut Self, _: &Context, _: &CommandInteraction| -> HandlerResult {
                s.seen.push("router".into());
                Ok(())
            },
        )
    }
}

#[test]
fn interaction_create_sees_every_kind() {
    let mut bot = OnePlace::default();
    bot.on_interaction_create(
        ctx(A, &[], 0),
        InteractionData::Command(command("x", None, None, vec![])),
    );
    bot.on_interaction_create(ctx(A, &[], 0), InteractionData::Component(component("b")));
    let mut select = component("s");
    select.component_type = 3;
    bot.on_interaction_create(ctx(A, &[], 0), InteractionData::Component(select));
    bot.on_interaction_create(ctx(A, &[], 0), InteractionData::ModalSubmit(modal("m")));
    assert_eq!(bot.seen, ["command x", "button b", "select s", "modal m"]);
}

#[test]
fn app_routes_first_then_falls_through_to_interaction_create() {
    let mut app = App::<OnePlace>::default();
    app.on_interaction_create(
        ctx(A, &[], 0),
        InteractionData::Command(command("routed", None, None, vec![])),
    );
    app.on_interaction_create(
        ctx(A, &[], 0),
        InteractionData::Command(command("other", None, None, vec![])),
    );
    app.on_interaction_create(ctx(A, &[], 0), InteractionData::Component(component("b")));
    assert_eq!(app.state.seen, ["router", "command other", "button b"]);
}
