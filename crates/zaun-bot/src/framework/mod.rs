//! Routes in front of an [`EventHandler`](crate::EventHandler): a [`Router`] that sends each
//! command, sub-command, click and modal to its own handler, reads typed options, answers
//! errors ephemerally, and guards routes (the bot's permissions, the member's roles,
//! cooldowns). Implement [`Framework`] next to `EventHandler` and export [`App`]:
//!
//! ```no_run
//! use zaun_bot::prelude::*;
//!
//! #[derive(Default)]
//! struct Dice;
//!
//! impl EventHandler for Dice {} // events, timers, review, and what no route takes
//!
//! impl Framework for Dice {
//!     fn router() -> Router<Self> {
//!         Router::new()
//!             .command(
//!                 CreateCommand::new("roll", "Roll a die")
//!                     .option(CreateCommandOption::integer("sides", "How many sides").min(2.0)),
//!                 Dice::roll,
//!             )
//!             .cooldown(std::time::Duration::from_secs(3))
//!     }
//! }
//!
//! impl Dice {
//!     fn roll(&mut self, _: &Context, cmd: &CommandInteraction) -> Result {
//!         let sides = cmd.get::<i64>("sides").unwrap_or(6);
//!         cmd.reply(format!("🎲 {}", Rng::new().range(1, sides)))?;
//!         Ok(())
//!     }
//! }
//!
//! export_bot!(App<Dice>);
//! ```
//!
//! What no route takes reaches [`EventHandler::interaction_create`](crate::EventHandler::interaction_create).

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
