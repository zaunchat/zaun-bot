//! The console's parser, what its actions send, and how the host's lines render.
#![allow(clippy::unwrap_used)]

use serde_json::json;

use super::render::{Paint, View};
use super::repl::{Action, parse, words};
use super::step::{Step, step};

#[test]
fn console_lines_parse() {
    assert_eq!(parse("  "), Ok(Action::Nothing));
    assert_eq!(parse("hello there"), Ok(Action::Say("hello there".into())));
    assert_eq!(
        parse("//not a command"),
        Ok(Action::Say("/not a command".into()))
    );
    assert_eq!(
        parse("/roll sides:20  loud"),
        Ok(Action::Slash {
            name: "roll".into(),
            args: "sides:20  loud".into()
        })
    );
    assert_eq!(
        parse("/ping"),
        Ok(Action::Slash {
            name: "ping".into(),
            args: String::new()
        })
    );
    assert!(parse("/").is_err());
    assert_eq!(
        parse("#moderation"),
        Ok(Action::Channel("moderation".into()))
    );
    assert_eq!(
        parse("#tag in a sentence"),
        Ok(Action::Say("#tag in a sentence".into()))
    );
    assert_eq!(parse(":as tester"), Ok(Action::As("tester".into())));
    assert_eq!(parse(":click 2"), Ok(Action::Click(2)));
    assert!(parse(":click 0").is_err());
    assert!(parse(":click x").is_err());
    assert_eq!(
        parse(":select 1 red blue"),
        Ok(Action::Select(1, vec!["red".into(), "blue".into()]))
    );
    assert_eq!(
        parse(r#":submit name="Ada L" age=36"#),
        Ok(Action::Submit(vec![
            ("name".into(), "Ada L".into()),
            ("age".into(), "36".into())
        ]))
    );
    assert!(parse(":submit oops").is_err());
    assert_eq!(
        parse(":config greeting=hi"),
        Ok(Action::Config("greeting".into(), "hi".into()))
    );
    assert!(parse(":config a=1 b=2").is_err());
    assert_eq!(parse(":reload"), Ok(Action::Reload));
    assert_eq!(parse(":q"), Ok(Action::Quit));
    assert_eq!(
        parse(":raw {\"quit\":null}"),
        Ok(Action::Raw("{\"quit\":null}".into()))
    );
    assert!(parse(":frobnicate").is_err());
    assert_eq!(words(r#"a "b c"  d"#), ["a", "b c", "d"]);
}

fn view() -> View {
    let mut v = View::new(Paint(false));
    v.render(
        &json!({"ready": {"channels": {"general": "G", "moderation": "M", "voice": "V"},
        "bot": {"name": "Ping", "version": "0.1.0-dev.1"}}}),
    );
    v
}

#[test]
fn actions_become_requests_as_the_current_member_and_channel() {
    let mut v = view();
    let say = step(parse("hi").unwrap(), &mut v).unwrap();
    assert_eq!(
        say,
        Step::Send(json!({"say": {"as": "you", "channel": "general", "text": "hi"}}))
    );
    assert_eq!(
        step(parse("#moderation").unwrap(), &mut v),
        Ok(Step::Nothing)
    );
    assert!(step(parse("#nope").unwrap(), &mut v).is_err());
    assert_eq!(
        step(parse(":as tester").unwrap(), &mut v),
        Ok(Step::Nothing)
    );
    assert!(step(parse(":as mallory").unwrap(), &mut v).is_err());
    let cmd = step(parse("/echo a b").unwrap(), &mut v).unwrap();
    assert_eq!(
        cmd,
        Step::Send(json!({"command": {"as": "tester", "channel": "moderation",
            "name": "echo", "args": "a b"}}))
    );
    // Clicks need something to click.
    assert!(step(Action::Click(1), &mut v).is_err());
    assert!(step(Action::Submit(Vec::new()), &mut v).is_err());
    assert_eq!(step(Action::Reload, &mut v), Ok(Step::Rebuild));
    assert_eq!(step(Action::Quit, &mut v), Ok(Step::Quit));
}

fn event(to: &str, e: serde_json::Value) -> serde_json::Value {
    json!({"event": {"to": to, "channel": "general", "author": "Ping", "event": e}})
}

#[test]
fn a_reply_with_embeds_and_buttons_renders_and_can_be_clicked() {
    let mut v = view();
    let msg = json!({"type": "message.created", "channel_id": "G", "body": {
        "message_id": "m1", "content": "pong 🏓",
        "embeds": [{"title": "Stats", "description": "fast", "fields": [{"name": "rtt", "value": "1 ms"}]}],
        "components": [{"type": 1, "components": [
            {"type": 2, "label": "Again", "custom_id": "again", "style": 1},
            {"type": 2, "label": "Docs", "url": "https://example.org", "style": 5}]},
            {"type": 1, "components": [{"type": 3, "custom_id": "pick", "placeholder": "Pick",
                "options": [{"label": "Red", "value": "r"}]}]}]}});
    let lines = v.render(&event("you", msg.clone())).join("\n");
    assert!(lines.contains("#general Ping: pong 🏓"), "{lines}");
    assert!(
        lines.contains("┃ Stats") && lines.contains("┃ rtt: 1 ms"),
        "{lines}"
    );
    assert!(
        lines.contains("[1 Again]") && lines.contains("[↗ Docs https://example.org]"),
        "{lines}"
    );
    assert!(lines.contains("[2 ▾ Pick: Red=r]"), "{lines}");
    let click = step(Action::Click(1), &mut v).unwrap();
    assert_eq!(
        click,
        Step::Send(json!({"click": {"as": "you", "message_id": "m1", "custom_id": "again"}}))
    );
    assert!(
        step(Action::Click(2), &mut v).is_err(),
        "a select is not clicked"
    );
    let select = step(Action::Select(2, vec!["r".into()]), &mut v).unwrap();
    assert_eq!(
        select,
        Step::Send(
            json!({"click": {"as": "you", "message_id": "m1", "custom_id": "pick",
            "values": ["r"]}})
        )
    );
    // Another member's copy is not shown twice.
    assert!(v.render(&event("tester", msg)).is_empty());
}

#[test]
fn private_answers_modals_logs_crashes_and_errors_render() {
    let mut v = view();
    let thinking = json!({"type": "interaction.message", "body": {"interaction_id": "i",
        "op": "created", "message": {"flags": 192, "content": ""}}});
    assert_eq!(
        v.render(&event("you", thinking)),
        ["  (only you) Ping is thinking…"]
    );
    let hush = json!({"type": "interaction.message", "body": {"interaction_id": "i",
        "op": "updated", "message": {"flags": 64, "content": "hush"}}});
    assert_eq!(v.render(&event("you", hush)), ["(only you) Ping: hush"]);
    let modal = json!({"type": "interaction.modal", "body": {"interaction_id": "i2",
        "custom_id": "fb", "title": "Feedback", "components": [{"type": 18, "label": "Your idea",
        "component": {"type": 4, "custom_id": "idea"}}]}});
    let lines = v.render(&event("you", modal)).join("\n");
    assert!(
        lines.contains("Feedback") && lines.contains("Your idea: idea=…"),
        "{lines}"
    );
    let submit = step(parse(":submit idea=more").unwrap(), &mut v).unwrap();
    assert_eq!(
        submit,
        Step::Send(
            json!({"submit": {"as": "you", "modal_id": "i2", "custom_id": "fb",
            "fields": {"idea": "more"}}})
        )
    );
    let log = json!({"log": {"bot": "b", "level": "info", "line": "started", "at": "1"}});
    assert_eq!(v.render(&log), ["   info │ started"]);
    let crash = json!({"crash": {"bot": "b", "kind": "trap", "error": "unreachable"}});
    assert_eq!(v.render(&crash), ["✗ bot trap: unreachable"]);
    let refused = json!({"reply": {"to": "command", "ok": false,
        "error": {"code": "DEV", "message": "no command /x"}}});
    assert_eq!(v.render(&refused), ["✗ command: DEV no command /x"]);
    let reloaded = json!({"reply": {"to": "reload", "ok": true,
        "result": {"name": "Ping", "version": "0.1.0-dev.2"}}});
    assert_eq!(v.render(&reloaded), ["↻ reloaded Ping 0.1.0-dev.2"]);
    // Colour only when asked.
    assert!(Paint(true).dim("x").starts_with("\x1b[2m"));
    assert_eq!(Paint(false).dim("x"), "x");
}
