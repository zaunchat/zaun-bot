//! What a console [`Action`] does: a dev-protocol request, a change of member or channel, a
//! rebuild, or help.

use serde_json::{Value, json};

use super::render::View;
use super::repl::{Action, HELP};

/// The members of a dev community.
pub const MEMBERS: [&str; 2] = ["you", "tester"];

/// What the console does next.
#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    /// Nothing.
    Nothing,
    /// Send this request to the host.
    Send(Value),
    /// Print these lines.
    Print(Vec<String>),
    /// Rebuild and reload the bot.
    Rebuild,
    /// Stop.
    Quit,
}

/// Turns `action` into a [`Step`], switching `view`'s member or channel.
///
/// # Errors
/// Why the action cannot be done (no such member, channel, button or modal).
pub fn step(action: Action, view: &mut View) -> Result<Step, String> {
    let (who, channel) = (view.member.clone(), view.channel.clone());
    Ok(match action {
        Action::Nothing => Step::Nothing,
        Action::Say(text) => {
            Step::Send(json!({"say": {"as": who, "channel": channel, "text": text}}))
        }
        Action::Slash { name, args } => Step::Send(
            json!({"command": {"as": who, "channel": channel, "name": name, "args": args}}),
        ),
        Action::Channel(name) => {
            if !view.channels.is_empty() && !view.channels.contains(&name) {
                let all: Vec<String> = view.channels.iter().map(|c| format!("#{c}")).collect();
                return Err(format!("no channel #{name} (there is {})", all.join(", ")));
            }
            view.channel = name;
            Step::Nothing
        }
        Action::As(name) => {
            if !MEMBERS.contains(&name.as_str()) {
                return Err(format!("no member {name} (there is you, tester)"));
            }
            view.member = name;
            view.pressable.clear();
            view.modal = None;
            Step::Nothing
        }
        Action::Click(n) | Action::Select(n, _) => {
            let values = match &action {
                Action::Select(_, v) => Some(v.clone()),
                _ => None,
            };
            let Some(p) = view.pressable.get(n - 1) else {
                return Err(format!("no button or select {n} in the last message"));
            };
            if p.select != values.is_some() {
                let use_ = if p.select {
                    ":select N VALUE..."
                } else {
                    ":click N"
                };
                return Err(format!("{n} is not that kind of component: use {use_}"));
            }
            let mut click =
                json!({"as": who, "message_id": p.message_id, "custom_id": p.custom_id});
            if let Some(v) = values {
                click["values"] = json!(v);
            }
            Step::Send(json!({ "click": click }))
        }
        Action::Submit(fields) => {
            let Some(m) = &view.modal else {
                return Err("no modal is open".to_owned());
            };
            let fields: serde_json::Map<String, Value> =
                fields.into_iter().map(|(k, v)| (k, json!(v))).collect();
            Step::Send(json!({"submit": {"as": who, "modal_id": m.interaction_id,
                "custom_id": m.custom_id, "fields": fields}}))
        }
        Action::Config(k, v) => Step::Send(json!({"config": { k: v }})),
        Action::Commands => Step::Send(json!({"commands": {"as": who}})),
        Action::Raw(text) => {
            let v: Value = serde_json::from_str(&text).map_err(|e| format!(":raw: {e}"))?;
            Step::Send(v)
        }
        Action::Reload => Step::Rebuild,
        Action::Help => Step::Print(HELP.lines().map(str::to_owned).collect()),
        Action::Quit => Step::Quit,
    })
}
