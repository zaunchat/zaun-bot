//! The answers every interaction object shares, written once.

/// Adds the context accessors and the answers every interaction has (all but autocomplete's).
macro_rules! answers {
    ($ty:ty) => {
        impl $ty {
            /// The interaction id.
            #[must_use]
            pub fn id(&self) -> &str {
                &self.ctx.id
            }

            /// Who used it.
            #[must_use]
            pub const fn member(&self) -> &$crate::types::Member {
                &self.ctx.member
            }

            /// The channel it happened in.
            #[must_use]
            pub fn channel_id(&self) -> &str {
                &self.ctx.channel_id
            }

            /// The channel it happened in, to send to or read from.
            #[must_use]
            pub fn channel(&self) -> $crate::ChannelHandle {
                $crate::ChannelHandle::new(self.ctx.channel_id.clone())
            }

            /// The invoker's locale (BCP 47), if their client sent one.
            #[must_use]
            pub fn locale(&self) -> Option<&str> {
                self.ctx.locale.as_deref()
            }

            /// The bot's effective permissions in the channel.
            #[must_use]
            pub const fn app_permissions(&self) -> $crate::Permissions {
                $crate::Permissions::from_bits(self.ctx.app_permissions)
            }

            /// The context under it (for the low-level calls and route guards).
            #[must_use]
            pub const fn context(&self) -> &$crate::InteractionContext {
                &self.ctx
            }

            /// Answers with a message (`CreateReply::new().content(..).ephemeral(true)` for
            /// one only the invoker sees). Returns the message's id, if the host made one.
            ///
            /// # Errors
            /// The host's refusal (already answered, too late, a message the bot may not send).
            pub fn reply(
                &self,
                reply: impl Into<$crate::CreateReply>,
            ) -> Result<Option<$crate::types::Id>, $crate::types::HostError> {
                self.ctx.reply(reply)
            }

            /// Shows "thinking…" in the channel and buys 15 minutes; finish with
            /// [`edit_reply`](Self::edit_reply).
            ///
            /// # Errors
            /// See [`reply`](Self::reply).
            pub fn defer(&self) -> Result<(), $crate::types::HostError> {
                self.ctx.defer(false).map(drop)
            }

            /// As [`defer`](Self::defer), seen by the invoker only.
            ///
            /// # Errors
            /// See [`reply`](Self::reply).
            pub fn defer_ephemeral(&self) -> Result<(), $crate::types::HostError> {
                self.ctx.defer(true).map(drop)
            }

            /// Replaces the first answer (after [`defer`](Self::defer), say).
            ///
            /// # Errors
            /// The host's refusal (15 minutes have passed, nothing to edit).
            pub fn edit_reply(
                &self,
                reply: impl Into<$crate::CreateReply>,
            ) -> Result<(), $crate::types::HostError> {
                self.ctx.edit_original(reply)
            }

            /// Deletes the first answer.
            ///
            /// # Errors
            /// The host's refusal.
            pub fn delete_reply(&self) -> Result<(), $crate::types::HostError> {
                self.ctx.delete_original()
            }

            /// Sends another message after the first answer (at most 10). Returns its id, if
            /// the host made a channel message.
            ///
            /// # Errors
            /// The host's refusal.
            pub fn follow_up(
                &self,
                reply: impl Into<$crate::CreateReply>,
            ) -> Result<Option<$crate::types::Id>, $crate::types::HostError> {
                self.ctx.followup(reply)
            }
        }
    };
}

/// Adds [`show_modal`] to the interactions that may open one (not modal submits).
macro_rules! opens_modals {
    ($ty:ty) => {
        impl $ty {
            /// Opens a modal for the invoker; its submit arrives as
            /// [`Interaction::Modal`](crate::Interaction::Modal).
            ///
            /// # Errors
            /// The host's refusal.
            pub fn show_modal(
                &self,
                modal: impl Into<$crate::types::Modal>,
            ) -> Result<(), $crate::types::HostError> {
                self.ctx.show_modal(modal).map(drop)
            }
        }
    };
}

/// Adds [`update`] and [`defer_update`] to the interactions that come from a message's
/// component (clicks, selects, and modals opened from one).
macro_rules! updates {
    ($ty:ty) => {
        impl $ty {
            /// Replaces the message holding the component (it must be the bot's).
            ///
            /// # Errors
            /// The host's refusal.
            pub fn update(
                &self,
                message: impl Into<$crate::CreateMessage>,
            ) -> Result<(), $crate::types::HostError> {
                self.ctx.update_message(message).map(drop)
            }

            /// Acknowledges it without changing anything yet; edit later with
            /// [`edit_reply`](Self::edit_reply).
            ///
            /// # Errors
            /// The host's refusal.
            pub fn defer_update(&self) -> Result<(), $crate::types::HostError> {
                self.ctx.defer_update().map(drop)
            }
        }
    };
}

pub(super) use {answers, opens_modals, updates};
