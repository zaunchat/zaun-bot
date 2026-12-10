//! `/feedback` opens a form; the answer is thanked privately and posted to the channel.

use zaun_bot::prelude::*;

#[derive(Default)]
struct Feedback;

impl EventHandler for Feedback {
    fn commands(&mut self, _: &Config) -> Vec<CreateCommand> {
        vec![CreateCommand::new(
            "feedback",
            "Send feedback to the moderators",
        )]
    }

    fn interaction_create(&mut self, _: &Context, interaction: Interaction) -> Result {
        match interaction {
            Interaction::Command(cmd) if cmd.name() == "feedback" => {
                let form = CreateModal::new("feedback", "Feedback")
                    .input("Subject", CreateInputText::short("subject").length(1, 80))
                    .input(
                        "What should we know?",
                        CreateInputText::paragraph("body")
                            .length(10, 2000)
                            .placeholder("Be specific"),
                    );
                cmd.show_modal(form)?;
            }
            Interaction::Modal(form) if form.custom_id() == "feedback" => {
                let subject = form.value("subject").unwrap_or("(none)");
                let body = form.value("body").unwrap_or_default();
                form.reply(
                    CreateReply::new()
                        .content("Thanks — your feedback was posted.")
                        .ephemeral(true),
                )?;
                let card = CreateEmbed::new()
                    .title(format!("Feedback: {subject}"))
                    .description(body)
                    .footer(format!("from {}", form.member().display_name));
                form.follow_up(card)?;
            }
            _ => {}
        }
        Ok(())
    }
}

export_bot!(Feedback);
