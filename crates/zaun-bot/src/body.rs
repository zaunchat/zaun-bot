//! [`CreateMessage`] (also [`CreateReply`]): what a message, a reply or an interaction answer
//! says.

use crate::types::{Component, Embed, Id, MessageBody, MessageFlags};
use crate::{Container, CreateActionRow, CreateEmbed};

/// A message to send: text, embeds, components, attachments, mentions and flags, and for a
/// channel message the message it replies to. Every method that sends takes
/// `impl Into<CreateMessage>`, so `"text"`, a `String` and a [`CreateEmbed`] work as they are.
///
/// ```
/// # use zaun_bot::prelude::*;
/// let answer = CreateReply::new().content("done").ephemeral(true);
/// let post = CreateMessage::new()
///     .content("New poll")
///     .embed(CreateEmbed::new().title("Lunch?"))
///     .row(CreateActionRow::buttons([CreateButton::primary("vote:yes", "Yes")]));
/// # let _ = (answer, post);
/// ```
#[derive(Debug, Clone)]
pub struct CreateMessage(pub(crate) MessageBody, pub(crate) Option<Id>);

/// The same builder, named for interaction answers (`interaction.reply(..)`), as in serenity.
pub type CreateReply = CreateMessage;

impl Default for CreateMessage {
    fn default() -> Self {
        Self(
            MessageBody {
                content: None,
                embeds: Vec::new(),
                components: Vec::new(),
                attachments: Vec::new(),
                mentions: None,
                flags: MessageFlags::empty(),
            },
            None,
        )
    }
}

impl CreateMessage {
    /// An empty body.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the text (≤ 4 000 scalars).
    #[must_use]
    pub fn content(mut self, text: impl Into<String>) -> Self {
        self.0.content = Some(text.into());
        self
    }

    /// Adds an embed (≤ 10).
    #[must_use]
    pub fn embed(mut self, embed: impl Into<Embed>) -> Self {
        self.0.embeds.push(embed.into());
        self
    }

    /// Adds a row of buttons or one select.
    #[must_use]
    pub fn row(mut self, row: CreateActionRow) -> Self {
        self.0.components.push(Component::ActionRow(row.build()));
        self
    }

    /// Adds any top-level component. Anything but an action row needs [`v2`](Self::v2).
    #[must_use]
    pub fn component(mut self, component: Component) -> Self {
        self.0.components.push(component);
        self
    }

    /// Adds a Components V2 container and switches the message to V2 layout.
    #[must_use]
    pub fn container(self, container: Container) -> Self {
        self.v2().component(Component::Container(container.build()))
    }

    /// Uses Components V2 layout: no `content` or embeds, components carry everything.
    #[must_use]
    pub fn v2(mut self) -> Self {
        self.0.flags |= MessageFlags::COMPONENTS_V2;
        self
    }

    /// Only the invoker sees it (interaction answers only; a channel message ignores it).
    #[must_use]
    pub fn ephemeral(mut self, ephemeral: bool) -> Self {
        self.0.flags.set(MessageFlags::EPHEMERAL, ephemeral);
        self
    }

    /// Answers message `message_id` of the same channel (channel messages only: an
    /// interaction answer has no reply-to, and ignores it).
    #[must_use]
    pub fn reply_to(mut self, message_id: impl Into<Id>) -> Self {
        self.1 = Some(message_id.into());
        self
    }

    /// Adds embeds (≤ 10 in all).
    #[must_use]
    pub fn embeds<E: Into<Embed>>(self, embeds: impl IntoIterator<Item = E>) -> Self {
        embeds.into_iter().fold(self, Self::embed)
    }

    /// Adds rows of buttons or selects (≤ 5).
    #[must_use]
    pub fn components(self, rows: impl IntoIterator<Item = CreateActionRow>) -> Self {
        rows.into_iter().fold(self, Self::row)
    }

    /// Delivers without notifying anyone.
    #[must_use]
    pub fn silent(mut self) -> Self {
        self.0.flags |= MessageFlags::SUPPRESS_NOTIFICATIONS;
        self
    }

    /// Attaches a file uploaded with [`crate::raw::messages::upload`].
    #[must_use]
    pub fn attachment(mut self, id: impl Into<Id>) -> Self {
        self.0.attachments.push(id.into());
        self
    }

    /// The finished body (without its reply-to: [`reply_to_id`](Self::reply_to_id)).
    #[must_use]
    pub fn build(self) -> MessageBody {
        self.0
    }

    /// The message it answers, if any.
    #[must_use]
    pub fn reply_to_id(&self) -> Option<&str> {
        self.1.as_deref()
    }

    /// The body and the reply-to.
    #[must_use]
    pub fn into_parts(self) -> (MessageBody, Option<Id>) {
        (self.0, self.1)
    }
}

impl From<&str> for CreateMessage {
    fn from(text: &str) -> Self {
        Self::new().content(text)
    }
}

impl From<String> for CreateMessage {
    fn from(text: String) -> Self {
        Self::new().content(text)
    }
}

impl From<CreateEmbed> for CreateMessage {
    fn from(embed: CreateEmbed) -> Self {
        Self::new().embed(embed)
    }
}
