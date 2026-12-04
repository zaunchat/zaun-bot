//! Welcomes every new member with a direct message, answers what they write back, answers a
//! mention in a channel by mentioning its author back, and offers `/dm-me` to open the
//! conversation on demand.

use zaun_bot::prelude::*;

#[derive(Default)]
struct Welcome {
    /// How many members this instance greeted.
    greeted: u32,
}

impl Bot for Welcome {
    fn commands(&mut self, _: &Config) -> Vec<ApplicationCommand> {
        vec![SlashCommand::new("dm-me", "Get a direct message from the welcome bot").build()]
    }

    fn on_ready(&mut self, _: EventContext, me: Ready) {
        log_info!("welcome bot {} is up", me.member_id);
    }

    fn on_member_join(&mut self, _ctx: EventContext, member: Member) {
        if member.is_bot() {
            return;
        }
        let text = format!(
            "Welcome, {}! Reply here if you have a question, or type `rules` to see them.",
            member.display_name
        );
        match member.send(text) {
            Ok(_) => self.greeted += 1,
            // The member turned DMs from bots off: respect it.
            Err(e) => log_info!("no welcome DM for {}: {}", member.member_id, e.code),
        }
    }

    fn on_message_create(&mut self, ctx: EventContext, message: Message, is_dm: bool) {
        if ctx.is_me(&message.author_id) {
            return;
        }
        if !is_dm {
            // In a channel, answer whoever mentions the bot (by name or by one of its roles; not
            // `@everyone`), and mention them back so they are notified.
            if ctx.mentions_me(&message) && !message.mentions.everyone {
                let author = &message.author_id;
                let text = format!(
                    "Hi {}! Use /dm-me to talk in private.",
                    mention::member(author)
                );
                let _ = message.reply(Reply::from(text).mention_member(author.clone()));
            }
            return;
        }
        let answer = if message.content.trim().eq_ignore_ascii_case("rules") {
            "1. Be kind. 2. No spam. 3. Have fun."
        } else {
            "Thanks! A moderator will read this soon."
        };
        let _ = message.reply(answer);
    }

    fn on_command(&mut self, ctx: Context, command: CommandData) {
        if command.name != "dm-me" {
            return;
        }
        let answer = match ctx.member.send("Hi! What can I help you with?") {
            Ok(_) => "Check your direct messages.",
            Err(_) => "I can't message you: you have direct messages from bots turned off.",
        };
        let _ = ctx.reply_ephemeral(answer);
    }
}

export_bot!(Welcome);
