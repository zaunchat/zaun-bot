//! Welcomes every new member with a direct message, answers what they write back, and offers
//! `/dm-me` to open the conversation on demand.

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

    fn on_member_join(&mut self, ctx: EventContext, member: Member) {
        if member.bot_id.is_some() {
            return;
        }
        let text = format!(
            "Welcome, {}! Reply here if you have a question, or type `rules` to see them.",
            member.display_name
        );
        match ctx.dm(&member.member_id, text) {
            Ok(_) => self.greeted += 1,
            // The member turned DMs from bots off: respect it.
            Err(e) => log_info!("no welcome DM for {}: {}", member.member_id, e.code),
        }
    }

    fn on_message_create(&mut self, ctx: EventContext, message: Message, is_dm: bool) {
        if !is_dm || ctx.is_me(&message.author_id) {
            return;
        }
        let answer = if message.content.trim().eq_ignore_ascii_case("rules") {
            "1. Be kind. 2. No spam. 3. Have fun."
        } else {
            "Thanks! A moderator will read this soon."
        };
        let _ = ctx.reply_to(&message, answer);
    }

    fn on_command(&mut self, ctx: Context, command: CommandData) {
        if command.name != "dm-me" {
            return;
        }
        let member_id = ctx.member.member_id.clone();
        let answer = match ctx.dm(&member_id, "Hi! What can I help you with?") {
            Ok(_) => "Check your direct messages.",
            Err(_) => "I can't message you: you have direct messages from bots turned off.",
        };
        let _ = ctx.reply_ephemeral(answer);
    }
}

export_bot!(Welcome);
