//! `/ping` → "pong". Shows "Listening to /ping" as its activity.

use zaun_bot::prelude::*;
use zaun_bot::presence;

#[derive(Default)]
struct Ping;

impl EventHandler for Ping {
    fn start(&mut self, _: &Context, _: &Config) -> Result {
        presence::set(Status::Online, Activity::listening("/ping"));
        Ok(())
    }

    fn commands(&mut self, _: &Config) -> Vec<CreateCommand> {
        vec![CreateCommand::new("ping", "Check that the bot is alive")]
    }

    fn interaction_create(&mut self, _: &Context, interaction: Interaction) -> Result {
        if let Interaction::Command(cmd) = interaction
            && cmd.name() == "ping"
        {
            cmd.reply("pong 🏓")?;
        }
        Ok(())
    }
}

export_bot!(Ping);
