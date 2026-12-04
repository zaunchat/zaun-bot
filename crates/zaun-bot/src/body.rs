//! [`Reply`]: a message body builder.

use crate::types::{Component, Embed, Id, Mentions, MessageBody, MessageFlags};
use crate::{ActionRow, Container, EmbedBuilder};

/// Builds a [`MessageBody`]. `Reply::from("text")` is the common case.
#[derive(Debug, Clone)]
pub struct Reply(MessageBody);

impl Default for Reply {
    fn default() -> Self {
        Self(MessageBody {
            content: None,
            embeds: Vec::new(),
            components: Vec::new(),
            attachments: Vec::new(),
            mentions: None,
            flags: MessageFlags::empty(),
        })
    }
}

impl Reply {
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
    pub fn row(mut self, row: ActionRow) -> Self {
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

    /// Only the invoker sees it (interaction answers only).
    #[must_use]
    pub fn ephemeral(mut self) -> Self {
        self.0.flags |= MessageFlags::EPHEMERAL;
        self
    }

    /// Delivers without notifying anyone.
    #[must_use]
    pub fn silent(mut self) -> Self {
        self.0.flags |= MessageFlags::SUPPRESS_NOTIFICATIONS;
        self
    }

    /// Attaches a file uploaded with [`crate::messages::upload`].
    #[must_use]
    pub fn attachment(mut self, id: impl Into<Id>) -> Self {
        self.0.attachments.push(id.into());
        self
    }

    /// Notifies these members.
    #[must_use]
    pub fn mention_members(mut self, members: Vec<Id>) -> Self {
        let m = self.0.mentions.get_or_insert_with(no_mentions);
        m.members.extend(members);
        self
    }

    /// The finished body.
    #[must_use]
    pub fn build(self) -> MessageBody {
        self.0
    }
}

fn no_mentions() -> Mentions {
    Mentions {
        everyone: false,
        members: Vec::new(),
        roles: Vec::new(),
    }
}

impl From<&str> for Reply {
    fn from(text: &str) -> Self {
        Self::new().content(text)
    }
}

impl From<String> for Reply {
    fn from(text: String) -> Self {
        Self::new().content(text)
    }
}

impl From<EmbedBuilder> for Reply {
    fn from(embed: EmbedBuilder) -> Self {
        Self::new().embed(embed)
    }
}
