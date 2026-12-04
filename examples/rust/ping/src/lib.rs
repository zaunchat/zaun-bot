//! `/ping` → "pong", with the round trip the bot saw. Shows "Listening to /ping" as its
//! activity.

use zaun_bot::prelude::*;
use zaun_bot::presence;

#[derive(Default)]
struct Ping;

impl Bot for Ping {
    fn on_start(&mut self, _: &Config) {
        presence::set(Status::Online, Activity::listening("/ping"));
    }

    fn commands(&mut self, _: &Config) -> Vec<ApplicationCommand> {
        vec![SlashCommand::new("ping", "Check that the bot is alive").build()]
    }

    fn on_command(&mut self, ctx: Context, command: CommandData) {
        if command.name == "ping"
            && let Err(e) = ctx.reply("pong 🏓")
        {
            log_info!("reply refused: {}", e.code);
        }
    }
}

export_bot!(Ping);
