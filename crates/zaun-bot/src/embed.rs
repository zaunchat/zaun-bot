//! [`EmbedBuilder`].

use crate::types::{Embed, EmbedAuthor, EmbedField, EmbedFooter, Id};

/// Builds an [`Embed`] (§8.5). Pictures are attachment ids of the same message.
#[derive(Debug, Clone)]
pub struct EmbedBuilder(Embed);

impl Default for EmbedBuilder {
    fn default() -> Self {
        Self(Embed {
            title: None,
            description: None,
            url: None,
            color: None,
            timestamp: None,
            author: None,
            footer: None,
            image: None,
            thumbnail: None,
            fields: Vec::new(),
        })
    }
}

impl EmbedBuilder {
    /// An empty embed; give it at least a title, description, field, author or footer.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Title (≤ 256).
    #[must_use]
    pub fn title(mut self, t: impl Into<String>) -> Self {
        self.0.title = Some(t.into());
        self
    }

    /// Description (≤ 4 096).
    #[must_use]
    pub fn description(mut self, d: impl Into<String>) -> Self {
        self.0.description = Some(d.into());
        self
    }

    /// The title's `https://` link.
    #[must_use]
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.0.url = Some(url.into());
        self
    }

    /// Side colour, `0xRRGGBB`.
    #[must_use]
    pub fn color(mut self, rgb: u32) -> Self {
        self.0.color = Some(rgb);
        self
    }

    /// Timestamp, ms since the epoch.
    #[must_use]
    pub fn timestamp(mut self, ms: u64) -> Self {
        self.0.timestamp = Some(ms);
        self
    }

    /// Author line.
    #[must_use]
    pub fn author(mut self, name: impl Into<String>) -> Self {
        self.0.author = Some(EmbedAuthor {
            name: name.into(),
            url: None,
            icon: None,
        });
        self
    }

    /// Footer text.
    #[must_use]
    pub fn footer(mut self, text: impl Into<String>) -> Self {
        self.0.footer = Some(EmbedFooter {
            text: text.into(),
            icon: None,
        });
        self
    }

    /// Large picture: an image attachment of the same message.
    #[must_use]
    pub fn image(mut self, attachment: impl Into<Id>) -> Self {
        self.0.image = Some(attachment.into());
        self
    }

    /// Small picture: an image attachment of the same message.
    #[must_use]
    pub fn thumbnail(mut self, attachment: impl Into<Id>) -> Self {
        self.0.thumbnail = Some(attachment.into());
        self
    }

    /// A field (≤ 25).
    #[must_use]
    pub fn field(
        mut self,
        name: impl Into<String>,
        value: impl Into<String>,
        inline: bool,
    ) -> Self {
        let field = EmbedField {
            name: name.into(),
            value: value.into(),
            inline,
        };
        self.0.fields.push(field);
        self
    }

    /// The finished embed.
    #[must_use]
    pub fn build(self) -> Embed {
        self.0
    }
}

impl From<EmbedBuilder> for Embed {
    fn from(b: EmbedBuilder) -> Self {
        b.build()
    }
}
