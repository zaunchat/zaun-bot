//! [`InteractionContext`]: one interaction and the ways to answer it, under the interaction
//! objects ([`crate::Interaction`]) and the low-level [`Bot`](crate::Bot) trait.

use crate::host::interactions;
use crate::types::{
    HostError, Id, Interaction, InteractionData, Member, Message, MessageBody, Modal, Response,
};
use crate::{CreateMessage, CreateModal as ModalBuilder};

/// The interaction being handled, without its data (handlers get the data separately).
///
/// The first answer must be one of [`reply`](Self::reply),
/// [`reply_ephemeral`](Self::reply_ephemeral), [`respond`](Self::respond),
/// [`defer`](Self::defer), [`defer_update`](Self::defer_update),
/// [`update_message`](Self::update_message) or [`show_modal`](Self::show_modal), within 3 s.
/// After it, use [`followup`](Self::followup) and [`edit_original`](Self::edit_original) for
/// 15 minutes.
#[derive(Debug, Clone)]
pub struct InteractionContext {
    /// The interaction id.
    pub id: Id,
    /// The bot's id in this community.
    pub bot_id: Id,
    /// The channel it happened in.
    pub channel_id: Id,
    /// Who triggered it.
    pub member: Member,
    /// The bot's effective permissions in the channel.
    pub app_permissions: u64,
    /// The invoker's locale (BCP 47), if their client sent one.
    pub locale: Option<String>,
    /// For component interactions: the message holding the component.
    pub message: Option<Message>,
    /// When the host received it (ms).
    pub created_at: u64,
}

impl InteractionContext {
    /// Splits an interaction into its context and data.
    #[must_use]
    pub fn split(i: Interaction) -> (Self, InteractionData) {
        let ctx = Self {
            id: i.interaction_id,
            bot_id: i.bot_id,
            channel_id: i.channel_id,
            member: i.member,
            app_permissions: i.app_permissions,
            locale: i.locale,
            message: i.message,
            created_at: i.created_at,
        };
        (ctx, i.data)
    }

    /// Sends any initial [`Response`]. Returns the created message id, if any.
    ///
    /// # Errors
    /// The host's refusal (already answered, too late, a message the bot may not send).
    pub fn respond(&self, response: Response) -> Result<Option<Id>, HostError> {
        interactions::respond(&self.id, &response)
    }

    /// Answers with a message in the channel.
    ///
    /// # Errors
    /// See [`respond`](Self::respond).
    pub fn reply(&self, reply: impl Into<CreateMessage>) -> Result<Option<Id>, HostError> {
        self.respond(Response::Message(reply.into().build()))
    }

    /// Answers with a message only the invoker sees.
    ///
    /// # Errors
    /// See [`respond`](Self::respond).
    pub fn reply_ephemeral(
        &self,
        reply: impl Into<CreateMessage>,
    ) -> Result<Option<Id>, HostError> {
        self.respond(Response::Message(reply.into().ephemeral(true).build()))
    }

    /// Shows "thinking…" and buys 15 minutes; finish with [`edit_original`](Self::edit_original).
    ///
    /// # Errors
    /// See [`respond`](Self::respond).
    pub fn defer(&self, ephemeral: bool) -> Result<Option<Id>, HostError> {
        self.respond(Response::DeferredMessage(ephemeral))
    }

    /// Acknowledges a component click without changing anything yet.
    ///
    /// # Errors
    /// See [`respond`](Self::respond).
    pub fn defer_update(&self) -> Result<Option<Id>, HostError> {
        self.respond(Response::DeferredUpdate)
    }

    /// Replaces the message holding the clicked component (it must be the bot's).
    ///
    /// # Errors
    /// See [`respond`](Self::respond).
    pub fn update_message(&self, reply: impl Into<CreateMessage>) -> Result<Option<Id>, HostError> {
        self.respond(Response::UpdateMessage(reply.into().build()))
    }

    /// Opens a modal for the invoker. Not allowed in answer to a modal submit.
    ///
    /// # Errors
    /// See [`respond`](Self::respond).
    pub fn show_modal(&self, modal: impl Into<Modal>) -> Result<Option<Id>, HostError> {
        self.respond(Response::Modal(modal.into()))
    }

    /// Sends a follow-up message (at most 10).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn followup(&self, reply: impl Into<CreateMessage>) -> Result<Option<Id>, HostError> {
        interactions::followup(&self.id, &reply.into().build())
    }

    /// Replaces the original response.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn edit_original(&self, reply: impl Into<CreateMessage>) -> Result<(), HostError> {
        let body: MessageBody = reply.into().build();
        interactions::edit_original(&self.id, &body)
    }

    /// Deletes the original response.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn delete_original(&self) -> Result<(), HostError> {
        interactions::delete_original(&self.id)
    }

    /// Sends a direct message to a member (capability `dms`), for example the invoker:
    /// `ctx.dm(&ctx.member.member_id, "details")`. Returns the DM's channel id and the
    /// message id.
    ///
    /// # Errors
    /// The host's refusal (`FORBIDDEN` with reason `dms_closed` when the member does not take
    /// DMs from bots).
    pub fn dm(
        &self,
        member_id: &str,
        reply: impl Into<CreateMessage>,
    ) -> Result<(Id, Id), HostError> {
        let body: MessageBody = reply.into().build();
        crate::host::messages::dm(member_id, &body)
    }
}

impl From<ModalBuilder> for Modal {
    fn from(m: ModalBuilder) -> Self {
        m.build()
    }
}

/// Presence shortcuts, for handlers that already hold a [`InteractionContext`].
impl InteractionContext {
    /// Sets the bot's status and activity ([`crate::presence::set`]).
    pub fn set_presence(
        &self,
        status: crate::presence::Status,
        activity: impl Into<Option<crate::presence::Activity>>,
    ) {
        crate::presence::set(status, activity);
    }

    /// Sets the bot's custom status text ([`crate::presence::set_status_text`]).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn set_status_text(&self, text: impl Into<String>) -> Result<(), HostError> {
        crate::presence::set_status_text(text)
    }
}
