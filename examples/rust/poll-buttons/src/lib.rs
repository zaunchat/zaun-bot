//! `/poll question` posts a yes/no poll; buttons update the counts in place, and its author
//! can close it.
//!
//! Written with routes (`zaun_bot::framework`): a `Router` sends the command and each button
//! to its own handler, errors become ephemeral answers, and votes live in storage
//! (`kv::Store`), so they survive a restart.

use serde::{Deserialize, Serialize};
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

impl EventHandler for Polls {}

impl Framework for Polls {
    fn router() -> Router<Self> {
        let question = CreateCommandOption::string("question", "What to ask")
            .required()
            .length(1, 80);
        Router::new()
            .command(
                CreateCommand::new("poll", "Start a yes/no poll").option(question),
                Self::open,
            )
            .cooldown(std::time::Duration::from_secs(10))
            .component("vote", Self::vote)
            .component("close", Self::close)
    }
}

fn store() -> Store {
    Store::new("polls")
}

fn render(id: &str, poll: &Poll) -> Result<CreateMessage> {
    let button = |name: &str, args: &[&str]| {
        custom_id::make(name, args).map_err(|e| Error::user(e.to_string()))
    };
    let embed = CreateEmbed::new()
        .title(poll.question.as_str())
        .color(if poll.closed {
            color::GRAY
        } else {
            color::GREEN
        })
        .field("Yes", plural(poll.yes.len(), "vote", "votes"), true)
        .field("No", plural(poll.no.len(), "vote", "votes"), true);
    let closed = poll.closed;
    Ok(CreateMessage::new()
        .embed(embed)
        .row(CreateActionRow::buttons([
            CreateButton::success(button("vote", &[id, "yes"])?, "Yes")
                .emoji("👍")
                .disabled(closed),
            CreateButton::danger(button("vote", &[id, "no"])?, "No")
                .emoji("👎")
                .disabled(closed),
            CreateButton::secondary(button("close", &[id])?, "Close").disabled(closed),
        ])))
}

impl Polls {
    fn open(&mut self, _: &Context, cmd: &CommandInteraction) -> Result {
        let poll = Poll {
            question: cmd.option("question").string()?.to_owned(),
            author: cmd.member().member_id.clone(),
            ..Poll::default()
        };
        store().save(cmd.id(), &poll)?;
        cmd.reply(render(cmd.id(), &poll)?)?;
        Ok(())
    }

    fn vote(&mut self, _: &Context, click: &ComponentInteraction, mut args: Args<'_>) -> Result {
        let (Some(id), Some(choice)) = (args.next(), args.next()) else {
            return Err("That button is broken.".into());
        };
        let mut poll: Poll = store().load(id)?.ok_or("This poll is gone.")?;
        if poll.closed {
            return Err("This poll is closed.".into());
        }
        let voter = &click.member().member_id;
        poll.yes.retain(|m| m != voter);
        poll.no.retain(|m| m != voter);
        let side = if choice == "yes" {
            &mut poll.yes
        } else {
            &mut poll.no
        };
        side.push(voter.clone());
        store().save(id, &poll)?;
        click.update(render(id, &poll)?)?;
        Ok(())
    }

    fn close(&mut self, _: &Context, click: &ComponentInteraction, mut args: Args<'_>) -> Result {
        let id = args.next().ok_or("That button is broken.")?;
        let mut poll: Poll = store().load(id)?.ok_or("This poll is gone.")?;
        if poll.author != click.member().member_id {
            return Err("Only the poll's author can close it.".into());
        }
        poll.closed = true;
        store().save(id, &poll)?;
        click.update(render(id, &poll)?)?;
        Ok(())
    }
}

export_bot!(App<Polls>);
