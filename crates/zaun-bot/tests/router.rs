//! `Router` dispatch: paths, custom-id names, guards, errors, fall-through and `App`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use zaun_bot::framework::{App, BotError, Framework, HandlerResult, Router, ensure, suggest};
use zaun_bot::types::{ChoiceValue, OptionKind, OptionValue};
use zaun_bot::{Bot, CommandOptionBuilder, Context, Permissions, SlashCommand};

mod common;
use common::*;

#[derive(Default)]
struct State {
    log: Vec<String>,
}

type Errors = Rc<RefCell<Vec<String>>>;

fn router(errors: &Errors) -> Router<State> {
    let errors = errors.clone();
    Router::new()
        .on_error(move |_, e: &BotError| errors.borrow_mut().push(e.message().to_owned()))
        .command(
            SlashCommand::new("tickets", "Tickets"),
            |s: &mut State, _: &Context, cmd| {
                s.log.push(format!("tickets ({})", cmd.path()));
                Ok(())
            },
        )
        .on("tickets settings set", |s: &mut State, _: &Context, cmd| {
            let limit = cmd.require::<u32>("limit")?;
            ensure(limit > 0, "The limit must be at least 1.")?;
            s.log.push(format!("set {limit}"));
            Ok(())
        })
        .on("ban", |s: &mut State, _: &Context, _| {
            s.log.push("ban".into());
            Ok(())
        })
        .bot_needs(Permissions::BAN_MEMBERS)
        .roles(["mods"])
        .on("roll", |s: &mut State, _: &Context, _| {
            s.log.push("roll".into());
            Ok(())
        })
        .cooldown(Duration::from_secs(10))
        .component("vote", |s: &mut State, _: &Context, _, mut args| {
            let poll = args.next().unwrap_or_default().to_owned();
            let choice: u8 = args.parse().ok_or("Bad vote.")?;
            s.log.push(format!("vote {poll} {choice}"));
            Ok(())
        })
        .modal("form", |s: &mut State, _: &Context, m, _| {
            s.log.push(format!("form {}", m.custom_id));
            Err(BotError::user("Form closed."))
        })
        .autocomplete("tickets", |_: &mut State, _: &Context, cmd| {
            let typed = match cmd.focused() {
                Some((_, OptionValue::Text(t))) => t.clone(),
                _ => String::new(),
            };
            suggest(&typed, [("Billing", "b"), ("Bugs", "x"), ("Rebuild", "r")])
        })
}

fn set(limit: i64) -> zaun_bot::types::CommandData {
    command(
        "tickets",
        Some("settings"),
        Some("set"),
        vec![opt(
            "limit",
            OptionKind::Integer,
            OptionValue::Integer(limit),
        )],
    )
}

#[test]
fn commands_route_by_the_longest_path() {
    let errors = Errors::default();
    let mut r = router(&errors);
    let mut s = State::default();
    assert!(r.dispatch_command(&mut s, ctx(A, &[], 0), set(3)).is_none());
    assert!(
        r.dispatch_command(
            &mut s,
            ctx(A, &[], 0),
            command("tickets", None, Some("open"), vec![])
        )
        .is_none()
    );
    assert_eq!(s.log, ["set 3", "tickets (tickets open)"]);
    let back = r.dispatch_command(&mut s, ctx(A, &[], 0), command("other", None, None, vec![]));
    assert_eq!(
        back.map(|(_, c)| c.name).as_deref(),
        Some("other"),
        "unrouted commands come back"
    );
    assert!(
        r.dispatch_command(
            &mut s,
            ctx(A, &[], 0),
            command("ticketsx", None, None, vec![])
        )
        .is_some()
    );
    assert_eq!(r.commands().len(), 1);
    assert!(errors.borrow().is_empty());
}

#[test]
fn handler_errors_reach_the_invoker() {
    let errors = Errors::default();
    let mut r = router(&errors);
    let mut s = State::default();
    r.dispatch_command(&mut s, ctx(A, &[], 0), set(0));
    r.dispatch_command(
        &mut s,
        ctx(A, &[], 0),
        command("tickets", Some("settings"), Some("set"), vec![]),
    );
    assert_eq!(
        *errors.borrow(),
        ["The limit must be at least 1.", "Missing option `limit`."]
    );
    assert!(s.log.is_empty());
}

#[test]
fn guards_check_roles_bot_permissions_and_cooldowns() {
    let errors = Errors::default();
    let mut r = router(&errors).with_clock(|| 1_000_000);
    let mut s = State::default();
    let ban = || command("ban", None, None, vec![]);
    r.dispatch_command(&mut s, ctx(A, &[], Permissions::BAN_MEMBERS.bits()), ban());
    r.dispatch_command(&mut s, ctx(A, &["mods"], 0), ban());
    r.dispatch_command(
        &mut s,
        ctx(A, &["mods"], Permissions::BAN_MEMBERS.bits()),
        ban(),
    );
    let roll = || command("roll", None, None, vec![]);
    r.dispatch_command(&mut s, ctx(A, &[], 0), roll());
    r.dispatch_command(&mut s, ctx(A, &[], 0), roll());
    r.dispatch_command(&mut s, ctx(B, &[], 0), roll());
    assert_eq!(s.log, ["ban", "roll", "roll"]);
    assert_eq!(
        *errors.borrow(),
        [
            "You need one of these roles: <@&mods>.",
            "I need Ban Members in this channel.",
            "Slow down: try again in 10 seconds.",
        ]
    );
}

#[test]
fn components_and_modals_route_by_custom_id_name() {
    let errors = Errors::default();
    let mut r = router(&errors);
    let mut s = State::default();
    assert!(
        r.dispatch_component(&mut s, ctx(A, &[], 0), component("vote:P1:2"))
            .is_none()
    );
    r.dispatch_component(&mut s, ctx(A, &[], 0), component("vote:P1:x"));
    assert!(
        r.dispatch_component(&mut s, ctx(A, &[], 0), component("voter:P1:2"))
            .is_some()
    );
    r.dispatch_modal(&mut s, ctx(A, &[], 0), modal("form:7"));
    assert_eq!(s.log, ["vote P1 2", "form form:7"]);
    assert_eq!(*errors.borrow(), ["Bad vote.", "Form closed."]);
}

#[test]
fn autocomplete_suggests_prefix_matches_first() {
    let r = router(&Errors::default());
    let mut cmd = command(
        "tickets",
        None,
        Some("open"),
        vec![opt(
            "topic",
            OptionKind::String,
            OptionValue::Text("bu".into()),
        )],
    );
    cmd.options[0].focused = true;
    let choices = r
        .dispatch_autocomplete(&mut State::default(), &ctx(A, &[], 0), &cmd)
        .unwrap();
    let names: Vec<&str> = choices.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["Bugs", "Rebuild"]);
    assert!(matches!(&choices[0].value, ChoiceValue::Text(v) if v == "x"));
    assert!(
        r.dispatch_autocomplete(
            &mut State::default(),
            &ctx(A, &[], 0),
            &command("x", None, None, vec![])
        )
        .is_none()
    );
}

/// A bot made with `App`: routed commands go to the router, the rest to the bot.
#[derive(Default)]
struct Echo {
    seen: Vec<String>,
}

impl Bot for Echo {
    fn commands(&mut self, _: &zaun_bot::Config) -> Vec<zaun_bot::types::ApplicationCommand> {
        vec![SlashCommand::new("raw", "Handled by hand").build()]
    }
    fn on_command(&mut self, _: Context, command: zaun_bot::types::CommandData) {
        self.seen.push(format!("raw {}", command.name));
    }
}

impl Framework for Echo {
    fn router() -> Router<Self> {
        let say = CommandOptionBuilder::string("text", "Text").required();
        Router::new().command(
            SlashCommand::new("echo", "Echo").option(say),
            |s: &mut Echo, _: &Context, cmd| -> HandlerResult {
                s.seen
                    .push(format!("echo {}", cmd.require::<String>("text")?));
                Ok(())
            },
        )
    }
}

#[test]
fn app_registers_both_and_falls_through() {
    let mut app = App::<Echo>::default();
    let names: Vec<String> = app
        .commands(&zaun_bot::Config::default())
        .into_iter()
        .map(|c| c.name)
        .collect();
    assert_eq!(names, ["echo", "raw"]);
    app.on_command(
        ctx(A, &[], 0),
        command(
            "echo",
            None,
            None,
            vec![opt(
                "text",
                OptionKind::String,
                OptionValue::Text("hi".into()),
            )],
        ),
    );
    app.on_command(ctx(A, &[], 0), command("raw", None, None, vec![]));
    assert_eq!(app.state.seen, ["echo hi", "raw raw"]);
}
