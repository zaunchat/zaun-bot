//! `EventHandler` over the fake host: events reach the right handler, errors are logged or
//! answered, message events handed over twice run once, and autocomplete responds.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::*;
use zaun_bot::Bot;
use zaun_bot::prelude::*;
use zaun_bot::testing;
use zaun_bot::types::{Event, InteractionData, MessageEvent, OptionKind, OptionValue};

#[derive(Default)]
struct Recorder {
    seen: Vec<String>,
}

impl EventHandler for Recorder {
    fn ready(&mut self, ctx: &Context, ready: Ready) -> Result {
        self.seen.push(format!("ready {}", ready.member_id));
        assert!(ctx.is_me(B));
        Ok(())
    }
    fn message_create(&mut self, ctx: &Context, msg: Message) -> Result {
        self.seen.push(format!("message {}", msg.content));
        if ctx.is_me(&msg.author_id) {
            return Ok(());
        }
        if msg.content == "!ping" {
            msg.reply("pong")?;
        }
        if msg.content == "!fail" {
            return Err("nope".into());
        }
        Ok(())
    }
    fn member_add(&mut self, _: &Context, member: Member) -> Result {
        self.seen.push(format!("join {}", member.display_name));
        member.roles().add("WELCOME")?;
        Ok(())
    }
    fn member_remove(&mut self, _: &Context, id: Id) -> Result {
        self.seen.push(format!("left {id}"));
        Ok(())
    }
    fn reaction_add(&mut self, _: &Context, r: Reaction) -> Result {
        self.seen.push(format!("react {}", r.emoji));
        Ok(())
    }
    fn raw(&mut self, _: &Context, e: zaun_bot::types::RawEvent) -> Result {
        self.seen.push(format!("raw {}", e.kind));
        Ok(())
    }
    fn interaction_create(&mut self, _: &Context, i: Interaction) -> Result {
        match i {
            Interaction::Command(cmd) if cmd.name() == "kick" => {
                let m = cmd.option("user").member()?;
                m.kick(Some("bye"))?;
                cmd.reply(CreateReply::new().content("done").ephemeral(true))?;
            }
            Interaction::Command(cmd) => cmd.option("missing").string().map(drop)?,
            Interaction::Autocomplete(a) => {
                a.respond(zaun_bot::framework::suggest(
                    a.query(),
                    [("Apple", "a"), ("Banana", "b")],
                ));
            }
            Interaction::Button(b) => b.update("clicked")?,
            _ => {}
        }
        Ok(())
    }
}

fn created(id: &str, content: &str, is_dm: bool) -> Event {
    Event::MessageCreated(MessageEvent {
        message: message(id, "C1", A, content),
        is_dm,
    })
}

fn ready() -> Event {
    Event::Ready(Ready {
        bot_id: "BOT".into(),
        member_id: B.into(),
        community_id: "COMMUNITY".into(),
    })
}

#[test]
fn events_reach_their_handlers_and_objects_act() {
    testing::reset();
    let mut bot = Recorder::default();
    for e in [
        ready(),
        created("M1", "!ping", false),
        created("M2", "hi there", true),
        Event::MemberJoined(member(A, &[])),
        Event::MemberLeft(A.into()),
        Event::ReactionAdded(Reaction {
            channel_id: "C1".into(),
            message_id: "M1".into(),
            emoji: "👍".into(),
            member_id: A.into(),
        }),
        Event::Other(zaun_bot::types::RawEvent {
            kind: "x.y".into(),
            json: "{}".into(),
        }),
    ] {
        zaun_bot::run::event(&mut bot, e);
    }
    assert_eq!(
        bot.seen,
        [
            "ready BBBBBBBBBBBBBBBBBBBBBQ",
            "message !ping",
            "message hi there",
            "join Sam",
            "left AAAAAAAAAAAAAAAAAAAAAQ",
            "react 👍",
            "raw x.y"
        ]
    );
    let calls: Vec<_> = testing::calls()
        .into_iter()
        .filter(|c| !c.name.starts_with("storage."))
        .collect();
    assert_eq!(calls[0].name, "messages.send");
    assert_eq!(calls[0].args[0], "\"C1\"");
    assert!(calls[0].args[1].contains("\"pong\""));
    assert_eq!(
        calls[0].args[2], "Some(\"M1\")",
        "a reply names the message"
    );
    assert_eq!(calls[1].name, "community.add_role");
    assert_eq!(calls[1].args, [format!("{A:?}"), "\"WELCOME\"".to_owned()]);
    assert_eq!(calls.len(), 2);
}

#[test]
fn a_message_handed_over_twice_runs_once() {
    testing::reset();
    let mut bot = Recorder::default();
    zaun_bot::run::event(&mut bot, created("M9", "once", false));
    zaun_bot::run::event(&mut bot, created("M9", "once", false));
    assert_eq!(bot.seen, ["message once"]);
}

#[test]
fn errors_are_logged_from_events_and_answered_from_interactions() {
    testing::reset();
    let mut bot = Recorder::default();
    zaun_bot::run::event(&mut bot, created("M3", "!fail", false));
    let log = testing::calls()
        .into_iter()
        .find(|c| c.name == "log.write")
        .unwrap();
    assert!(
        log.args[1].contains("message_create: nope"),
        "{:?}",
        log.args
    );

    bot.on_interaction_create(
        ctx(A, &[], 0),
        InteractionData::Command(command("other", None, None, vec![])),
    );
    let respond = testing::calls()
        .into_iter()
        .find(|c| c.name == "interactions.respond")
        .unwrap();
    assert!(
        respond.args[1].contains("Missing option `missing`."),
        "{:?}",
        respond.args
    );
    assert!(respond.args[1].contains("EPHEMERAL"));
}

#[test]
fn commands_resolve_members_and_answer() {
    testing::reset();
    let mut bot = Recorder::default();
    let mut data = command(
        "kick",
        None,
        None,
        vec![opt("user", OptionKind::User, OptionValue::Id(A.into()))],
    );
    // Not resolved: the option reads the member from the host.
    testing::answer::<std::result::Result<Member, HostError>>(
        "community.get_member",
        Ok(member(A, &[])),
    );
    bot.on_interaction_create(ctx(B, &[], 0), InteractionData::Command(data.clone()));
    assert_eq!(
        testing::call_names(),
        [
            "community.get_member",
            "community.kick",
            "interactions.respond"
        ]
    );
    // Resolved: no read.
    data.resolved.members.push(member(A, &[]));
    bot.on_interaction_create(ctx(B, &[], 0), InteractionData::Command(data));
    let calls = testing::calls();
    assert_eq!(calls[0].name, "community.kick");
    assert_eq!(calls[0].args[1], "Some(\"bye\")");
    assert!(calls[1].args[1].contains("Message(") && calls[1].args[1].contains("EPHEMERAL"));
}

#[test]
fn buttons_update_and_autocomplete_responds() {
    testing::reset();
    let mut bot = Recorder::default();
    bot.on_interaction_create(ctx(A, &[], 0), InteractionData::Component(component("b")));
    let calls = testing::calls();
    assert!(calls[0].args[1].contains("UpdateMessage("));
    let mut data = command(
        "fruit",
        None,
        None,
        vec![opt(
            "name",
            OptionKind::String,
            OptionValue::Text("ban".into()),
        )],
    );
    data.options[0].focused = true;
    let choices = bot.on_autocomplete_raw(ctx(A, &[], 0), InteractionData::Autocomplete(data));
    assert_eq!(
        choices.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(),
        ["Banana"]
    );
}
