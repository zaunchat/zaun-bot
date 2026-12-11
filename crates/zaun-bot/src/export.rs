//! [`export_bot!`](crate::export_bot).

/// Exports a [`Bot`](crate::Bot) type as the component's `zaun:bot/bot-sdk` implementation (the
/// `zaun:bot/bot` world, and the `event-members` export newer hosts call).
///
/// The type must implement [`Bot`](crate::Bot) (and so [`Default`]). Use it once, in the
/// bot crate's root.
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
            fn on_config_change(
                config: ::std::vec::Vec<(::std::string::String, ::std::string::String)>,
            ) {
                __ZAUN_BOT.with_borrow_mut(|bot| $crate::run::config(bot, config))
            }
            fn on_event(event: $crate::types::Event) {
                __ZAUN_BOT.with_borrow_mut(|bot| $crate::run::event(bot, event))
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
            fn on_review(item: $crate::types::ReviewItem) -> $crate::types::Verdict {
                __ZAUN_BOT.with_borrow_mut(|bot| $crate::Bot::on_review(bot, item))
            }
        }

        impl $crate::bindings::exports::zaun::bot::event_members::Guest for __ZaunBotExport {
            fn on_event(
                event: $crate::types::Event,
                members: ::std::vec::Vec<$crate::MemberSummary>,
            ) {
                __ZAUN_BOT.with_borrow_mut(|bot| $crate::run::event_with(bot, event, &members))
            }
        }

        $crate::bindings::export!(__ZaunBotExport with_types_in $crate::bindings);
    };
}
