//! The built-in member cache over the fake host: members handed over with events answer with
//! no call, a miss asks once, refusals are remembered, and member and role events keep it in
//! step.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::*;
use zaun_bot::prelude::*;
use zaun_bot::testing;
use zaun_bot::types::{Event, MemberRoles, MessageEvent, Reaction};
use zaun_bot::{MemberCache, MemberSummary, run};

#[derive(Default)]
struct Watcher {
    bots: Vec<bool>,
}

impl EventHandler for Watcher {
    fn message_create(&mut self, _: &Context, msg: Message) -> Result {
        self.bots.push(msg.author().is_bot());
        Ok(())
    }
    fn reaction_add(&mut self, ctx: &Context, r: Reaction) -> Result {
        self.bots.push(ctx.members().is_bot(r.member().id()));
        Ok(())
    }
}

/// The host calls made since the last look, but the event dedupe's storage.
fn asked() -> Vec<&'static str> {
    let mut names = testing::call_names();
    names.retain(|n| !n.starts_with("storage."));
    names
}

fn created(author: &str, seq: u64) -> Event {
    let mut message = message(&format!("M{seq}"), "C1", author, "hi");
    message.sequence = seq;
    Event::MessageCreated(MessageEvent {
        message,
        is_dm: false,
    })
}

fn summary(id: &str, bot: bool, roles: &[&str]) -> MemberSummary {
    MemberSummary {
        member_id: id.to_owned(),
        bot_id: bot.then(|| "BOT1".to_owned()),
        display_name: format!("name of {id}"),
        role_ids: roles.iter().map(|r| (*r).to_owned()).collect(),
    }
}

#[test]
fn members_handed_over_with_events_answer_without_a_call() {
    testing::reset();
    let mut bot = Watcher::default();
    run::event_with(&mut bot, created(A, 1), &[summary(A, true, &["R1"])]);
    run::event_with(&mut bot, created(B, 2), &[summary(B, false, &[])]);
    assert_eq!(bot.bots, [true, false]);
    let cache = MemberCache;
    assert_eq!(cache.display_name(A), Some(format!("name of {A}")));
    assert!(cache.has_role(A, "R1") && !cache.has_role(B, "R1"));
    assert!(asked().is_empty(), "no host call");
}

#[test]
fn a_miss_asks_the_host_once() {
    testing::reset();
    let mut someone = member(A, &[]);
    someone.bot_id = Some("BOT1".into());
    testing::answer("community.get_member", Ok::<_, HostError>(someone));
    let mut bot = Watcher::default();
    run::event(&mut bot, created(A, 1));
    run::event(&mut bot, created(A, 2));
    assert_eq!(bot.bots, [true, true]);
    assert_eq!(asked(), ["community.get_member"]);
    assert_eq!(MemberCache.fetch(A).unwrap().display_name, "Sam");
    assert!(asked().is_empty(), "fetch is served from the cache");
}

#[test]
fn a_refusal_counts_as_a_person_and_is_not_asked_again() {
    testing::reset();
    let mut bot = Watcher::default();
    run::event(&mut bot, created(A, 1));
    run::event(&mut bot, created(A, 2));
    assert_eq!(bot.bots, [false, false]);
    assert_eq!(asked(), ["community.get_member"]);
    assert_eq!(MemberCache.display_name(A), None);
}

#[test]
fn member_and_role_events_keep_it_in_step() {
    testing::reset();
    let mut bot = Watcher::default();
    run::event(&mut bot, Event::MemberJoined(member(A, &["R1"])));
    assert!(MemberCache.has_role(A, "R1"));
    let roles = MemberRoles {
        member_id: A.into(),
        role_ids: vec!["R2".into()],
    };
    run::event(&mut bot, Event::MemberRolesUpdated(roles));
    assert!(MemberCache.has_role(A, "R2") && !MemberCache.has_role(A, "R1"));
    run::event(&mut bot, Event::RoleDeleted("R2".into()));
    assert_eq!(MemberCache.get(A).unwrap().role_ids, Vec::<String>::new());
    run::event(&mut bot, Event::MemberLeft(A.into()));
    assert!(MemberCache.summary(A).is_none());
    assert!(asked().is_empty());
}

#[test]
fn reactions_and_interactions_feed_it() {
    testing::reset();
    let mut bot = Watcher::default();
    let reaction = Reaction {
        channel_id: "C1".into(),
        message_id: "M1".into(),
        emoji: "👍".into(),
        member_id: B.into(),
    };
    run::event_with(
        &mut bot,
        Event::ReactionAdded(reaction),
        &[summary(B, true, &[])],
    );
    assert_eq!(bot.bots, [true]);
    let raw = zaun_bot::types::Interaction {
        interaction_id: "I1".into(),
        bot_id: "BOT".into(),
        channel_id: "C1".into(),
        member: member(A, &["MOD"]),
        app_permissions: 0,
        locale: None,
        message: None,
        data: zaun_bot::types::InteractionData::Component(component("x")),
        created_at: 0,
    };
    run::interaction(&mut bot, raw);
    assert!(MemberCache.has_role(A, "MOD"));
    assert!(
        testing::calls()
            .iter()
            .all(|c| c.name != "community.get_member")
    );
}

#[test]
fn it_is_bounded_and_entries_expire() {
    testing::reset();
    let cache = MemberCache;
    cache.configure(2, 600_000);
    let mut bot = Watcher::default();
    for (i, id) in ["X1", "X2", "X3"].into_iter().enumerate() {
        run::event_with(&mut bot, created(id, i as u64), &[summary(id, false, &[])]);
    }
    assert_eq!(cache.len(), 2);
    assert!(
        cache.summary("X1").is_none(),
        "the least recently used went"
    );
    cache.configure(2, 0);
    assert!(!cache.is_bot("X3"), "bot-ness answers at any age");
    assert!(asked().is_empty());
    assert_eq!(
        cache.display_name("X3"),
        None,
        "an expired entry asks again (refused here)"
    );
    assert_eq!(asked(), ["community.get_member"]);
}

#[test]
fn permissions_are_estimated_from_roles_read_once() {
    testing::reset();
    let mods = zaun_bot::types::Role {
        role_id: "MOD".into(),
        name: "Mods".into(),
        color: None,
        position: 3,
        permissions: Permissions::KICK_MEMBERS.bits(),
        managed_by: None,
    };
    testing::answer("community.list_roles", Ok::<_, HostError>(vec![mods]));
    let mut bot = Watcher::default();
    run::event_with(
        &mut bot,
        created(A, 1),
        &[summary(A, false, &["MOD"]), summary(B, false, &[])],
    );
    assert!(
        MemberCache
            .permissions(A)
            .unwrap()
            .contains(Permissions::KICK_MEMBERS)
    );
    assert!(
        !MemberCache
            .permissions(B)
            .unwrap()
            .contains(Permissions::KICK_MEMBERS)
    );
    assert_eq!(asked(), ["community.list_roles"]);
}
