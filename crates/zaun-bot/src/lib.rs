//! # zaun-bot
//!
//! The Rust SDK for **Zaun bots**: WebAssembly components that run *inside* a community's own
//! `zaun-host`, in a sandbox, with only the permissions and capabilities the owner granted.
//!
//! A bot is an [`EventHandler`]: one method per event, each getting the bot's [`Context`] and
//! the objects the event is about, which act on their own.
//!
//! ```no_run
//! use zaun_bot::prelude::*;
//!
//! #[derive(Default)]
//! struct Ping;
//!
//! impl EventHandler for Ping {
//!     fn commands(&mut self, _: &Config) -> Vec<CreateCommand> {
//!         vec![CreateCommand::new("ping", "Check that the bot is alive")]
//!     }
//!     fn message_create(&mut self, _: &Context, msg: Message) -> Result {
//!         if msg.content == "!ping" {
//!             msg.reply("pong")?;
//!         }
//!         Ok(())
//!     }
//!     fn interaction_create(&mut self, _: &Context, i: Interaction) -> Result {
//!         if let Interaction::Command(cmd) = i {
//!             cmd.reply(CreateReply::new().content("pong").ephemeral(true))?;
//!         }
//!         Ok(())
//!     }
//! }
//!
//! export_bot!(Ping);
//! ```
//!
//! - **Objects** act on what they are: [`types::Message`] (`reply`, `edit`, `delete`, `react`,
//!   `pin`, `reactions()`), [`types::Member`] (`roles()`, `kick`, `ban`, `timeout`,
//!   `set_nickname`, `voice()`, `send`), [`types::Channel`] (`send`, `messages()`, `edit`,
//!   `delete`), [`types::Role`] (`edit`, `set_position`, `delete`), and the interactions
//!   ([`Interaction`]: `reply`, `defer`, `edit_reply`, `follow_up`, `update`, `show_modal`,
//!   `respond`).
//! - **Managers** hold the community's collections: `ctx.community()` →
//!   [`Community`]`.members()`, `.channels()`, `.roles()`, `.invites()`, `.emojis()`, `.bans()`.
//! - **Builders**: [`CreateMessage`] (also [`CreateReply`]), [`CreateEmbed`],
//!   [`CreateButton`], [`CreateActionRow`], [`CreateSelectMenu`], [`CreateModal`],
//!   [`CreateCommand`]; `"text"` converts where a message is expected.
//! - **Routes** ([`framework`]): a [`Router`](framework::Router) per command, button and modal,
//!   with guards and cooldowns, in front of the handler.
//! - Every call is synchronous and returns `Result<_, HostError>`; in a handler, `?` turns it
//!   into an [`Error`] whose sentence the invoker sees.
//!
//! Low level: [`raw`] has every host interface as plain calls, and [`Bot`] is the world's
//! exports over the plain records. The data shapes follow the Zaun specification §8.13–§8.14;
//! the WIT world in `wit/` is the source of truth.
//! In a native build (tests), the objects call the fake host in `zaun_bot::testing`.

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
mod encrypted;
mod events;
mod export;
pub mod framework;
mod handler;
pub(crate) mod host;
mod host_error;
mod interaction;
pub mod kv;
mod layout;
mod managers;
pub mod markdown;
pub mod member_cache;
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
#[cfg(not(target_arch = "wasm32"))]
pub mod testing;
pub mod text;
pub mod time;
pub mod voice;

/// Generated bindings for the `zaun:bot/bot-sdk` world: `zaun:bot/bot`, and the
/// `event-members` export a host 1.2.0 or newer calls with each event's members.
#[allow(missing_docs, clippy::all)]
pub mod bindings {
    wit_bindgen::generate!({
        world: "bot-sdk",
        path: "wit",
        pub_export_macro: true,
        default_bindings_module: "zaun_bot::bindings",
    });
}

pub use bindings::zaun::bot::types;

/// The host's interfaces as raw calls: one module per WIT interface, taking and returning the
/// plain WIT records. The object layer ([`Context`], [`Community`], the methods on
/// [`types::Message`], [`types::Member`], …) is built on them; reach for them only for what
/// it does not cover.
///
/// Those added by `zaun:bot` 1.1.0 ([`raw::roles`], [`raw::voice_moderation`], [`raw::automod`],
/// [`raw::invites`], [`raw::attachments`], [`raw::reactions`], [`raw::search`],
/// [`raw::community_settings`], [`raw::access`], [`raw::presences`], [`raw::expressions`], and
/// new functions in older ones) need a host that runs 1.1.0 or newer. `zbot pack` writes the
/// oldest world that has every function a bot imports, so a bot that uses none of them still
/// runs on a 1.0.0 host.
pub mod raw {
    pub use crate::bindings::zaun::bot::types;
    pub use crate::bindings::zaun::bot::{
        audio, audit, channels, commands, community, dms, http, interactions, log, messages,
        presence, storage, timers, voice,
    };
    // zaun:bot 1.1.0.
    pub use crate::bindings::zaun::bot::{
        access, attachments, automod, community_settings, expressions, invites, presences,
        reactions, roles, search, voice_moderation,
    };
}

pub use audio::Audio;
pub use body::{CreateMessage, CreateReply};
pub use bot::Bot;
pub use button::CreateButton;
pub use cache::Cache;
pub use channel_object::ChannelKind;
pub use channel_overrides::OverrideEdit;
pub use command::{CreateCommand, CreateSubCommand, CreateSubCommandGroup};
pub use community_object::Community;
pub use config::Config;
pub use context::InteractionContext;
pub use embed::CreateEmbed;
pub use events::Log;
pub use events::{Context, dispatch};
pub use handler::EventHandler;
pub use interaction::{
    AutocompleteInteraction, CommandInteraction, CommandOptionRef, ComponentInteraction,
    Interaction, ModalInteraction,
};
pub use layout::{Container, Section, TextDisplay};
pub use managers::{
    AutomodManager, BanManager, ChannelHandle, ChannelManager, ExpressionManager, InviteManager,
    MemberManager, MemberRoleManager, MemberVoice, Members, MessageManager, ReactionManager,
    RoleManager,
};
pub use member_cache::{MemberCache, MemberRef, MemberSummary};
pub use modal::{CreateInputText, CreateModal};
pub use options::{CreateCommandOption, Options, text_choice};
pub use options_ext::FromOption;
pub use paginate::Pages;
pub use permissions::Permissions;
pub use rng::Rng;
pub use schedule::Scheduler;
pub use select::{CreateActionRow, CreateSelectMenu};
pub use voice::Voice;

/// Why a handler stopped: a sentence for the member, and the host's refusal behind it, if any.
/// `?` converts a [`types::HostError`], a `&str` or a `String`.
pub type Error = framework::BotError;

/// What handlers and most helpers return: `Result<()>` is `Result<(), Error>`.
pub type Result<T = (), E = Error> = core::result::Result<T, E>;

/// Everything a bot needs: `use zaun_bot::prelude::*;`.
pub mod prelude {
    pub use crate::framework::{App, Framework, Router};
    pub use crate::presence::{Activity, Status};
    pub use crate::review::{ReviewItem, Verdict};
    pub use crate::types::{
        ApplicationCommand, Attachment, Channel, ChannelEdit, Choice, ChoiceValue, HostError, Id,
        Member, MemberBan, MemberRoles, MemberTimeout, MemberUnban, Mentions, Message, NewChannel,
        OverrideTarget, PermissionOverride, Presence, Reaction, Ready, Role, Typing,
        VoiceStateChange,
    };
    pub use crate::voice::VoiceEvent;
    pub use crate::{
        Audio, AutocompleteInteraction, Cache, ChannelKind, CommandInteraction, Community,
        ComponentInteraction, Config, Container, Context, CreateActionRow, CreateButton,
        CreateCommand, CreateCommandOption, CreateEmbed, CreateInputText, CreateMessage,
        CreateModal, CreateReply, CreateSelectMenu, CreateSubCommand, CreateSubCommandGroup, Error,
        EventHandler, Interaction, MemberCache, MemberRef, ModalInteraction, OverrideEdit,
        Permissions, Result, Voice, export_bot, log_info, mention, text_choice,
    };
    pub use crate::{FromOption, Pages, Rng};
}

/// Writes an `info` line to the bot's log (`zaun-host bot logs`).
#[macro_export]
macro_rules! log_info {
    ($($arg:tt)*) => {
        $crate::raw::log::write($crate::raw::log::Level::Info, &::std::format!($($arg)*))
    };
}
