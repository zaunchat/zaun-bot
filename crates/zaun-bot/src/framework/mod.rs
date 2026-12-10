//! An opt-in framework over the [`Bot`](crate::Bot) trait: a [`Router`] that sends each command,
//! sub-command, click and modal to its own handler, reads typed options, answers errors
//! ephemerally, and guards routes (the bot's permissions, the member's roles, cooldowns).
//!
//! The raw API stays: a bot that implements [`Bot`](crate::Bot) by hand loses nothing. To use the
//! framework, implement [`Framework`] next to `Bot` and export [`App`]:
//!
//! ```ignore
//! use zaun_bot::prelude::*;
//! use zaun_bot::framework::{App, Framework, HandlerResult, Router};
//!
//! #[derive(Default)]
//! struct Dice;
//!
//! impl Bot for Dice {} // events, timers, review: as with any bot
//!
//! impl Framework for Dice {
//!     fn router() -> Router<Self> {
//!         Router::new()
//!             .command(
//!                 SlashCommand::new("roll", "Roll a die")
//!                     .option(CommandOptionBuilder::integer("sides", "How many sides").min(2.0)),
//!                 Dice::roll,
//!             )
//!             .cooldown(std::time::Duration::from_secs(3))
//!     }
//! }
//!
//! impl Dice {
//!     fn roll(&mut self, ctx: &Context, cmd: &CommandData) -> HandlerResult {
//!         let sides = cmd.get::<i64>("sides").unwrap_or(6);
//!         ctx.reply(format!("🎲 {}", Rng::new().range(1, sides)))?;
//!         Ok(())
//!     }
//! }
//!
//! export_bot!(App<Dice>);
//! ```
//!
//! What no route takes still reaches the bot's own [`Bot`](crate::Bot) handlers.

mod app;
mod dispatch;
mod error;
mod guard;
mod router;
pub mod seen;

pub use app::{App, Framework};
pub use dispatch::{reply_error, suggest};
pub use error::{BotError, HandlerResult, ensure};
pub use router::{AutocompleteFn, CommandFn, ComponentFn, ErrorFn, ModalFn, Router};
pub use seen::Seen;
