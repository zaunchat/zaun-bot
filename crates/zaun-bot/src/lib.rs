//! # zaun-bot
//!
//! The Rust SDK for **Zaun bots**: WebAssembly components that run *inside* a community's own
//! `zaun-host`, in a sandbox, with only the permissions and capabilities the owner granted.
//!
//! ```ignore
//! use zaun_bot::prelude::*;
//!
//! #[derive(Default)]
//! struct Ping;
//!
//! impl Bot for Ping {
//!     fn commands(&mut self, _: &Config) -> Vec<ApplicationCommand> {
//!         vec![SlashCommand::new("ping", "Check that the bot is alive").build()]
//!     }
//!     fn on_command(&mut self, ctx: Context, cmd: CommandData) {
//!         if cmd.name == "ping" {
//!             let _ = ctx.reply("pong");
//!         }
//!     }
//! }
//!
//! export_bot!(Ping);
//! ```
//!
//! The data shapes follow the Zaun specification §8.13–§8.14, which follow Discord's
//! interaction model. The WIT world in `wit/` is the source of truth.
//!
//! The host's interfaces are re-exported as modules of raw calls: [`messages`], [`community`],
//! [`channels`], [`storage`], [`http`], [`audit`], … Those added by `zaun:bot` 1.1.0 are
//! [`roles`], [`voice_moderation`], [`automod`], [`invites`], [`attachments`], [`reactions`],
//! [`search`], [`community_settings`], [`access`], [`presences`] and [`expressions`], with new
//! functions in [`messages`] (`get`), [`community`] (`search_members`, `members_with_role`),
//! [`audit`] (`query`), [`storage`] (`increment`, `compare_and_set`, `set_expiring`) and
//! [`http`] (`fetch_stream`, `read_stream`, `close_stream`). `zbot pack` writes the oldest
//! world that has every function a bot imports, so a bot that uses none of them still runs on
//! a 1.0.0 host.

pub mod audio;
#[cfg(feature = "json")]
pub mod automod_alert;
mod body;
mod body_mentions;
mod bot;
mod button;
pub mod cache;
pub mod channel_admin;
mod channel_object;
pub mod channel_overrides;
mod command;
mod community_admin;
mod community_object;
mod config;
mod context;
pub mod custom_id;
pub mod duration;
mod embed;
mod events;
mod export;
pub mod framework;
mod host_error;
pub mod kv;
mod layout;
pub mod markdown;
mod member_object;
pub mod mention;
mod message_object;
mod modal;
pub mod moderation;
mod objects;
mod option_kinds;
mod options;
mod options_ext;
mod paginate;
pub mod permissions;
pub mod presence;
mod purge;
pub mod review;
pub mod rng;
mod role_admin;
mod role_object;
#[doc(hidden)]
pub mod run;
pub mod schedule;
mod select;
pub mod text;
pub mod time;
pub mod voice;

/// Generated bindings for the `zaun:bot/bot` world.
#[allow(missing_docs, clippy::all)]
pub mod bindings {
    wit_bindgen::generate!({
        world: "bot",
        path: "wit",
        pub_export_macro: true,
        default_bindings_module: "zaun_bot::bindings",
    });
}

pub use bindings::zaun::bot::types;
pub use bindings::zaun::bot::{
    audit, channels, commands, community, dms, http, interactions, log, messages, storage, timers,
};
// zaun:bot 1.1.0: a bot importing any of these needs a host that runs 1.1.0 or newer.
pub use bindings::zaun::bot::{
    access, attachments, automod, community_settings, expressions, invites, presences, reactions,
    roles, search, voice_moderation,
};

pub use audio::Audio;
pub use body::Reply;
pub use bot::Bot;
pub use button::Button;
pub use cache::Cache;
pub use channel_object::ChannelKind;
pub use channel_overrides::OverrideEdit;
pub use command::{SlashCommand, SubCommand, SubCommandGroup};
pub use community_object::{Community, Members};
pub use config::Config;
pub use context::Context;
pub use embed::EmbedBuilder;
pub use events::{EventContext, dispatch};
pub use layout::{Container, Section, TextDisplay};
pub use modal::{Modal, TextInput};
pub use options::{CommandOptionBuilder, Options, text_choice};
pub use options_ext::FromOption;
pub use paginate::Pages;
pub use permissions::Permissions;
pub use rng::Rng;
pub use schedule::Scheduler;
pub use select::{ActionRow, Select};
pub use voice::Voice;

/// Everything a typical bot needs.
pub mod prelude {
    pub use crate::presence::{Activity, Status};
    pub use crate::types::{
        ApplicationCommand, Channel, ChannelEdit, Choice, ChoiceValue, CommandData, ComponentData,
        Event, HostError, InteractionData, Member, Mentions, Message, ModalData, NewChannel,
        OverrideTarget, PermissionOverride, Reaction, Ready, Retention, ReviewItem, ReviewKind,
        Role, Verdict,
    };
    pub use crate::{
        ActionRow, Audio, Bot, Button, Cache, ChannelKind, CommandOptionBuilder, Community, Config,
        Container, Context, EmbedBuilder, EventContext, Modal, Options, OverrideEdit, Reply,
        Section, Select, SlashCommand, SubCommand, SubCommandGroup, TextDisplay, TextInput, Voice,
        export_bot, log_info, mention, text_choice,
    };
    pub use crate::{FromOption, Pages, Permissions, Rng};
}

/// Writes an `info` line to the bot's log (`zaun-host bot logs`).
#[macro_export]
macro_rules! log_info {
    ($($arg:tt)*) => {
        $crate::log::write($crate::log::Level::Info, &::std::format!($($arg)*))
    };
}
