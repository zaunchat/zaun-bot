//! `/poll question` posts a yes/no poll; buttons update the counts in place, and its author
//! can close it.
//!
//! Written with the opt-in framework (`zaun_bot::framework`): a `Router` sends the command
//! and each button to its own handler, errors become ephemeral answers, and votes live in
//! storage (`kv::Store`), so they survive a restart.

use serde::{Deserialize, Serialize};
use zaun_bot::framework::{App, BotError, Framework, HandlerResult, Router};
use zaun_bot::kv::Store;
use zaun_bot::prelude::*;
use zaun_bot::text::{color, plural};
use zaun_bot::{custom_id, custom_id::Args};

/// One poll, stored under `polls:<interaction id>`.
#[derive(Serialize, Deserialize, Default)]
struct Poll {
    question: String,
    author: String,
    yes: Vec<String>,
    no: Vec<String>,
    closed: bool,
}

#[derive(Default)]
struct Polls;

impl Bot for Polls {}

impl Framework for Polls {
    fn router() -> Router<Self> {
        let question = CommandOptionBuilder::string("question", "What to ask")
            .required()
            .length(1, 80);
        Router::new()
            .command(
                SlashCommand::new("poll", "Start a yes/no poll").option(question),
                Self::start,
            )
            .cooldown(std::time::Duration::from_secs(10))
            .component("vote", Self::vote)
            .component("close", Self::close)
    }
}

fn store() -> Store {
    Store::new("polls")
}

fn render(id: &str, poll: &Poll) -> Result<Reply, BotError> {
    let button = |name: &str, args: &[&str]| {
        custom_id::make(name, args).map_err(|e| BotError::user(e.to_string()))
    };
    let embed = EmbedBuilder::new()
        .title(poll.question.as_str())
        .color(if poll.closed {
            color::GRAY
        } else {
            color::GREEN
        })
        .field("Yes", plural(poll.yes.len(), "vote", "votes"), true)
        .field("No", plural(poll.no.len(), "vote", "votes"), true);
    let closed = poll.closed;
    Ok(Reply::new().embed(embed).row(ActionRow::buttons([
        Button::success(button("vote", &[id, "yes"])?, "Yes")
            .emoji("👍")
            .disabled(closed),
        Button::danger(button("vote", &[id, "no"])?, "No")
            .emoji("👎")
            .disabled(closed),
        Button::secondary(button("close", &[id])?, "Close").disabled(closed),
    ])))
}

impl Polls {
    fn start(&mut self, ctx: &Context, cmd: &CommandData) -> HandlerResult {
        let poll = Poll {
            question: cmd.require("question")?,
            author: ctx.member.member_id.clone(),
            ..Poll::default()
        };
        store().save(&ctx.id, &poll)?;
        ctx.reply(render(&ctx.id, &poll)?)?;
        Ok(())
    }

    fn vote(&mut self, ctx: &Context, _: &ComponentData, mut args: Args<'_>) -> HandlerResult {
        let (Some(id), Some(choice)) = (args.next(), args.next()) else {
            return Err("That button is broken.".into());
        };
        let mut poll: Poll = store().load(id)?.ok_or("This poll is gone.")?;
        if poll.closed {
            return Err("This poll is closed.".into());
        }
        let voter = &ctx.member.member_id;
        poll.yes.retain(|m| m != voter);
        poll.no.retain(|m| m != voter);
        let side = if choice == "yes" {
            &mut poll.yes
        } else {
            &mut poll.no
        };
        side.push(voter.clone());
        store().save(id, &poll)?;
        ctx.update_message(render(id, &poll)?)?;
        Ok(())
    }

    fn close(&mut self, ctx: &Context, _: &ComponentData, mut args: Args<'_>) -> HandlerResult {
        let id = args.next().ok_or("That button is broken.")?;
        let mut poll: Poll = store().load(id)?.ok_or("This poll is gone.")?;
        if poll.author != ctx.member.member_id {
            return Err("Only the poll's author can close it.".into());
        }
        poll.closed = true;
        store().save(id, &poll)?;
        ctx.update_message(render(id, &poll)?)?;
        Ok(())
    }
}

export_bot!(App<Polls>);
