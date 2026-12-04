//! The [`Bot`] trait and [`export_bot!`](crate::export_bot).

use crate::Context;
use crate::types::{ApplicationCommand, Choice, CommandData, ComponentData, Event, ModalData};

/// The operator's per-bot configuration (`key = value` pairs), passed to `init`.
#[derive(Debug, Clone, Default)]
pub struct Config(pub Vec<(String, String)>);

impl Config {
    /// The value of `key`, if set.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }
}

/// A Zaun bot. Every handler has a no-op default; implement the ones you need.
///
/// The host calls one handler at a time, so `&mut self` state is safe. State lives only as
/// long as the instance; use [`crate::storage`] for anything that must survive a restart.
pub trait Bot: Default + 'static {
    /// The application commands to register when the bot starts.
    fn commands(&mut self, config: &Config) -> Vec<ApplicationCommand> {
        let _ = config;
        Vec::new()
    }

    /// A slash, user or message command was used. Answer within 3 s (or call
    /// [`Context::defer`]); the runtime defers automatically at 2.5 s.
    fn on_command(&mut self, ctx: Context, command: CommandData) {
        let _ = (ctx, command);
    }

    /// A button was clicked or a select changed on one of the bot's messages.
    fn on_component(&mut self, ctx: Context, component: ComponentData) {
        let _ = (ctx, component);
    }

    /// A modal the bot opened was submitted.
    fn on_modal(&mut self, ctx: Context, modal: ModalData) {
        let _ = (ctx, modal);
    }

    /// The invoker is typing in an option with `autocomplete`. Return up to 25 choices.
    fn on_autocomplete(&mut self, ctx: Context, command: CommandData) -> Vec<Choice> {
        let _ = (ctx, command);
        Vec::new()
    }

    /// An event the manifest subscribed to.
    fn on_event(&mut self, event: Event) {
        let _ = event;
    }

    /// A timer from [`crate::timers`] fired.
    fn on_timer(&mut self, id: u64, tag: String) {
        let _ = (id, tag);
    }

    /// Something happened in the bot's voice stay or player ([`crate::Voice`]): a track
    /// started, ended or failed, someone joined or left, or the stay ended.
    fn on_voice_event(&mut self, event: crate::voice::VoiceEvent) {
        let _ = event;
    }
}

/// Exports a [`Bot`] type as the component's `zaun:bot/bot` implementation.
///
/// The type must implement [`Bot`] (and so [`Default`]). Use it once, in the bot crate's
/// root.
#[macro_export]
macro_rules! export_bot {
    ($bot:ty) => {
        struct __ZaunBotExport;

        ::std::thread_local! {
            static __ZAUN_BOT: ::core::cell::RefCell<$bot> =
                ::core::cell::RefCell::new(<$bot as ::core::default::Default>::default());
        }

        impl $crate::bindings::Guest for __ZaunBotExport {
            fn init(
                config: ::std::vec::Vec<(::std::string::String, ::std::string::String)>,
            ) -> $crate::types::Registration {
                __ZAUN_BOT.with_borrow_mut(|bot| $crate::run::init(bot, config))
            }
            fn on_event(event: $crate::types::Event) {
                __ZAUN_BOT.with_borrow_mut(|bot| $crate::Bot::on_event(bot, event))
            }
            fn on_interaction(interaction: $crate::types::Interaction) {
                __ZAUN_BOT.with_borrow_mut(|bot| $crate::run::interaction(bot, interaction))
            }
            fn on_autocomplete(
                interaction: $crate::types::Interaction,
            ) -> ::std::vec::Vec<$crate::types::Choice> {
                __ZAUN_BOT.with_borrow_mut(|bot| $crate::run::autocomplete(bot, interaction))
            }
            fn on_timer(id: u64, tag: ::std::string::String) {
                __ZAUN_BOT.with_borrow_mut(|bot| $crate::Bot::on_timer(bot, id, tag))
            }
            fn on_voice_event(event: $crate::voice::VoiceEvent) {
                __ZAUN_BOT.with_borrow_mut(|bot| $crate::Bot::on_voice_event(bot, event))
            }
        }

        $crate::bindings::export!(__ZaunBotExport with_types_in $crate::bindings);
    };
}
