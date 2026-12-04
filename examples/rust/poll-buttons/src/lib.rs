//! `/poll question` posts a yes/no poll; buttons update the counts in place.
//!
//! Votes live in the instance (lost on restart); a real bot would use `zaun_bot::storage`.

use std::collections::HashMap;

use zaun_bot::prelude::*;
use zaun_bot::types::OptionKind;

#[derive(Default)]
struct Poll {
    /// Keyed by the poll's question: `(yes, no)` voters.
    votes: HashMap<String, (Vec<String>, Vec<String>)>,
}

fn render(question: &str, yes: usize, no: usize) -> Reply {
    Reply::new()
        .embed(
            EmbedBuilder::new()
                .title(question)
                .field("Yes", yes.to_string(), true)
                .field("No", no.to_string(), true),
        )
        .row(ActionRow::buttons([
            Button::success(format!("yes:{question}"), "Yes").emoji("👍"),
            Button::danger(format!("no:{question}"), "No").emoji("👎"),
        ]))
}

impl Bot for Poll {
    fn commands(&mut self, _: &Config) -> Vec<ApplicationCommand> {
        let question = CommandOptionBuilder::new(OptionKind::String, "question", "What to ask")
            .required()
            .length(1, 80);
        vec![
            SlashCommand::new("poll", "Start a yes/no poll")
                .option(question)
                .build(),
        ]
    }

    fn on_command(&mut self, ctx: Context, command: CommandData) {
        let Some(question) = command.str("question") else {
            return;
        };
        self.votes.entry(question.to_owned()).or_default();
        let _ = ctx.reply(render(question, 0, 0));
    }

    fn on_component(&mut self, ctx: Context, component: ComponentData) {
        let Some((choice, question)) = component.custom_id.split_once(':') else {
            return;
        };
        let (yes, no) = self.votes.entry(question.to_owned()).or_default();
        let voter = ctx.member.member_id.clone();
        yes.retain(|m| *m != voter);
        no.retain(|m| *m != voter);
        if choice == "yes" {
            yes.push(voter)
        } else {
            no.push(voter)
        }
        let (y, n) = (yes.len(), no.len());
        let _ = ctx.update_message(render(question, y, n));
    }
}

export_bot!(Poll);
