//! Welcomes every new member with a direct message (with a button that shows the rules),
//! answers what they write back, answers a mention in a channel by mentioning its author back,
//! and offers `/dm-me` to open the conversation on demand.
//!
//! The objects act on their own (`member.send`, `message.reply`, `cmd.reply`), and the SDK's
//! member cache tells people from bots (`message.author().is_bot()`) and knows the bot's own
//! roles for mentions, with nothing to keep here.

use zaun_bot::prelude::*;

const RULES: &str = "1. Be kind. 2. No spam. 3. Have fun.";

#[derive(Default)]
struct Welcome {
    /// How many members this instance greeted.
    greeted: u32,
}

fn rules_button() -> CreateActionRow {
    CreateActionRow::new().button(CreateButton::secondary("rules", "Show the rules"))
}

impl EventHandler for Welcome {
    fn commands(&mut self, _: &Config) -> Vec<CreateCommand> {
        vec![CreateCommand::new(
            "dm-me",
            "Get a direct message from the welcome bot",
        )]
    }

    fn ready(&mut self, ctx: &Context, me: Ready) -> Result {
        ctx.log()
            .info(format!("welcome bot {} is up", me.member_id));
        Ok(())
    }

    fn member_add(&mut self, ctx: &Context, member: Member) -> Result {
        if member.is_bot() {
            return Ok(());
        }
        let text = format!(
            "Welcome, {}! Reply here if you have a question.",
            member.display_name
        );
        match member.send(CreateMessage::from(text).row(rules_button())) {
            Ok(_) => self.greeted += 1,
            // The member turned DMs from bots off: respect it.
            Err(e) => ctx.log().info(format!(
                "no welcome DM for {}: {}",
                member.member_id, e.code
            )),
        }
        Ok(())
    }

    /// In a channel: answer whoever mentions the bot (by name or by one of its roles; not
    /// `@everyone`), and mention them back so they are notified. Other bots get no answer, so
    /// two bots never talk to each other forever.
    fn message_create(&mut self, ctx: &Context, message: Message) -> Result {
        if message.author().is_bot() || message.mentions.everyone {
            return Ok(());
        }
        if ctx.mentions_me(&message) {
            let author = &message.author_id;
            let text = format!(
                "Hi {}! Use /dm-me to talk in private.",
                mention::member(author)
            );
            message.reply(CreateMessage::from(text).mention_member(author.clone()))?;
        }
        Ok(())
    }

    /// In the DM: answer what the member wrote.
    fn direct_message(&mut self, ctx: &Context, message: Message) -> Result {
        if ctx.is_me(&message.author_id) {
            return Ok(());
        }
        let answer = if message.content.trim().eq_ignore_ascii_case("rules") {
            RULES
        } else {
            "Thanks! A moderator will read this soon."
        };
        message.reply(answer)?;
        Ok(())
    }

    fn interaction_create(&mut self, _: &Context, interaction: Interaction) -> Result {
        match interaction {
            Interaction::Command(cmd) if cmd.name() == "dm-me" => {
                let hello =
                    CreateMessage::from("Hi! What can I help you with?").row(rules_button());
                let answer = match cmd.member().send(hello) {
                    Ok(_) => "Check your direct messages.",
                    Err(_) => "I can't message you: you have direct messages from bots turned off.",
                };
                cmd.reply(CreateReply::new().content(answer).ephemeral(true))?;
            }
            Interaction::Button(click) if click.custom_id() == "rules" => click.update(RULES)?,
            _ => {}
        }
        Ok(())
    }
}

export_bot!(Welcome);
