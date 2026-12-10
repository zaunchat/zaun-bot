//! [`CreateMessage`]'s mentions: who the message notifies. Each id is kept once; more than 50 members or
//! 20 roles is refused (`BAD_REQUEST`). The host drops `@everyone` and roles that are not
//! mentionable unless the bot has `MENTION_EVERYONE`, and members not in the community.

use crate::CreateMessage;
use crate::mention::{self, push_unique};
use crate::types::{Id, Mentions};

impl CreateMessage {
    fn mentions_mut(&mut self) -> &mut Mentions {
        self.0.mentions.get_or_insert_with(mention::none)
    }

    /// Notifies member `id` (write [`mention::member`] in the text to show where).
    #[must_use]
    pub fn mention_member(mut self, id: impl Into<Id>) -> Self {
        push_unique(&mut self.mentions_mut().members, &id.into(), usize::MAX);
        self
    }

    /// Notifies these members.
    #[must_use]
    pub fn mention_members(self, ids: impl IntoIterator<Item = Id>) -> Self {
        ids.into_iter().fold(self, Self::mention_member)
    }

    /// Notifies the members with role `id` (write [`mention::role`] in the text).
    #[must_use]
    pub fn mention_role(mut self, id: impl Into<Id>) -> Self {
        push_unique(&mut self.mentions_mut().roles, &id.into(), usize::MAX);
        self
    }

    /// Notifies the members with these roles.
    #[must_use]
    pub fn mention_roles(self, ids: impl IntoIterator<Item = Id>) -> Self {
        ids.into_iter().fold(self, Self::mention_role)
    }

    /// Notifies everyone who can see the channel (needs `MENTION_EVERYONE`).
    #[must_use]
    pub fn mention_everyone(mut self) -> Self {
        self.mentions_mut().everyone = true;
        self
    }

    /// Sets the mentions to exactly `mentions` (`mention::none()`: nobody; on an edit, clears
    /// them).
    #[must_use]
    pub fn mentions(mut self, mentions: Mentions) -> Self {
        self.0.mentions = Some(mention::none());
        mention::merge(self.mentions_mut(), mentions);
        self
    }

    /// Adds the mentions the content shows (`<@id>`, `<@&id>`, `@everyone`; see
    /// [`mention::parse`]). Call it after [`content`](Self::content), and only for text the
    /// bot wrote itself, never for text a member gave it.
    #[must_use]
    pub fn mentions_from_content(mut self) -> Self {
        let found = mention::parse(self.0.content.as_deref().unwrap_or_default());
        mention::merge(self.mentions_mut(), found);
        self
    }
}
