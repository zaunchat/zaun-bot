//! `/feedback` opens a form; the answer is thanked privately and posted to the channel.

use zaun_bot::prelude::*;

#[derive(Default)]
struct Feedback;

impl Bot for Feedback {
    fn commands(&mut self, _: &Config) -> Vec<ApplicationCommand> {
        vec![SlashCommand::new("feedback", "Send feedback to the moderators").build()]
    }

    fn on_command(&mut self, ctx: Context, _: CommandData) {
        let modal = Modal::new("feedback", "Feedback")
            .input("Subject", TextInput::short("subject").length(1, 80))
            .input(
                "What should we know?",
                TextInput::paragraph("body")
                    .length(10, 2000)
                    .placeholder("Be specific"),
            );
        let _ = ctx.show_modal(modal);
    }

    fn on_modal(&mut self, ctx: Context, modal: ModalData) {
        let subject = modal.text("subject").unwrap_or("(none)");
        let body = modal.text("body").unwrap_or_default();
        let _ = ctx.reply_ephemeral("Thanks — your feedback was posted.");
        let card = EmbedBuilder::new()
            .title(format!("Feedback: {subject}"))
            .description(body)
            .footer(format!("from {}", ctx.member.display_name));
        let _ = ctx.followup(card);
    }
}

export_bot!(Feedback);
