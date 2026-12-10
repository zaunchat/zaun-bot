//! Welcomes every new member with a direct message (with a button that shows the rules),
//! answers what they write back, answers a mention in a channel by mentioning its author back,
//! and offers `/dm-me` to open the conversation on demand.
//!
//! Written on the object layer: methods on what the handlers hold (`member.send`,
//! `message.reply`), every interaction in one `on_interaction_create`, and a [`Cache`] kept
//! from the events, which knows the bot's own roles for mentions.

use zaun_bot::prelude::*;

const RULES: &str = "1. Be kind. 2. No spam. 3. Have fun.";

#[derive(Default)]
struct Welcome {
    /// How many members this instance greeted.
    greeted: u32,
    /// Members and roles as the events reported them.
    cache: Cache,
}

fn rules_button() -> ActionRow {
    ActionRow::new().button(Button::secondary("rules", "Show the rules"))
}

impl Bot for Welcome {
    fn commands(&mut self, _: &Config) -> Vec<ApplicationCommand> {
        vec![SlashCommand::new("dm-me", "Get a direct message from the welcome bot").build()]
    }

    fn on_event(&mut self, ctx: EventContext, event: Event) {
        self.cache.apply(&event);
        zaun_bot::dispatch(self, ctx, event);
    }

    fn on_ready(&mut self, _: EventContext, me: Ready) {
        log_info!("welcome bot {} is up", me.member_id);
    }

    fn on_member_join(&mut self, _ctx: EventContext, member: Member) {
        if member.is_bot() {
            return;
        }
        let text = format!(
            "Welcome, {}! Reply here if you have a question.",
            member.display_name
        );
        match member.send(Reply::from(text).row(rules_button())) {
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
            let mine = self
                .cache
                .me()
                .and_then(|me| self.cache.member(&me.member_id));
            let named = match mine {
                Some(me) => message.mentions.includes(&me.member_id, &me.role_ids),
                None => ctx.mentions_me(&message),
            };
            if named && !message.mentions.everyone {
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
            RULES
        } else {
            "Thanks! A moderator will read this soon."
        };
        let _ = message.reply(answer);
    }

    fn on_interaction_create(&mut self, ctx: Context, interaction: InteractionData) {
        self.cache.remember(ctx.member.clone());
        let _ = match interaction {
            InteractionData::Command(c) if c.name == "dm-me" => {
                let answer = match ctx
                    .member
                    .send(Reply::from("Hi! What can I help you with?").row(rules_button()))
                {
                    Ok(_) => "Check your direct messages.",
                    Err(_) => "I can't message you: you have direct messages from bots turned off.",
                };
                ctx.reply_ephemeral(answer)
            }
            InteractionData::Component(c) if c.custom_id == "rules" => ctx.update_message(RULES),
            _ => Ok(None),
        };
    }
}

export_bot!(Welcome);
