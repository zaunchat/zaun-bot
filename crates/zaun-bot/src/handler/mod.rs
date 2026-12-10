//! [`EventHandler`]: the bot, as one handler per event, each getting the objects it is about.
//!
//! ```no_run
//! use zaun_bot::prelude::*;
//!
//! const WELCOME_ROLE: &str = "AAAAAAAAAAAAAAAAAAAAAQ";
//!
//! #[derive(Default)]
//! struct MyBot;
//!
//! impl EventHandler for MyBot {
//!     fn commands(&mut self, _: &Config) -> Vec<CreateCommand> {
//!         vec![CreateCommand::new("kick", "Kick a member")
//!             .option(CreateCommandOption::user("user", "Who").required())]
//!     }
//!     fn ready(&mut self, ctx: &Context, ready: Ready) -> Result {
//!         ctx.log().info(format!("ready as {}", ready.member_id));
//!         Ok(())
//!     }
//!     fn message_create(&mut self, _: &Context, msg: Message) -> Result {
//!         if msg.content == "!ping" {
//!             msg.reply("pong")?;
//!         }
//!         Ok(())
//!     }
//!     fn member_add(&mut self, _: &Context, member: Member) -> Result {
//!         member.roles().add(WELCOME_ROLE)?;
//!         Ok(())
//!     }
//!     fn interaction_create(&mut self, _: &Context, i: Interaction) -> Result {
//!         if let Interaction::Command(cmd) = i {
//!             if cmd.name() == "kick" {
//!                 cmd.option("user").member()?.kick(Some("bye"))?;
//!                 cmd.reply(CreateReply::new().content("done").ephemeral(true))?;
//!             }
//!         }
//!         Ok(())
//!     }
//! }
//!
//! export_bot!(MyBot);
//! ```

mod bridge;
mod trait_def;

pub use bridge::{dispatch_event, run_interaction};
pub use trait_def::EventHandler;
