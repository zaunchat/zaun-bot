//! [`CreateButton`] (§8.14, type 2).

use crate::types::{self, ButtonStyle};

/// Builds a [`types::Button`].
#[derive(Debug, Clone)]
pub struct CreateButton(types::Button);

impl CreateButton {
    fn styled(style: ButtonStyle, custom_id: Option<String>, label: String) -> Self {
        Self(types::Button {
            id: None,
            style,
            label: Some(label),
            emoji: None,
            custom_id,
            url: None,
            disabled: false,
        })
    }

    /// A primary (blurple) button.
    #[must_use]
    pub fn primary(custom_id: impl Into<String>, label: impl Into<String>) -> Self {
        Self::styled(ButtonStyle::Primary, Some(custom_id.into()), label.into())
    }

    /// A secondary (grey) button.
    #[must_use]
    pub fn secondary(custom_id: impl Into<String>, label: impl Into<String>) -> Self {
        Self::styled(ButtonStyle::Secondary, Some(custom_id.into()), label.into())
    }

    /// A success (green) button.
    #[must_use]
    pub fn success(custom_id: impl Into<String>, label: impl Into<String>) -> Self {
        Self::styled(ButtonStyle::Success, Some(custom_id.into()), label.into())
    }

    /// A danger (red) button.
    #[must_use]
    pub fn danger(custom_id: impl Into<String>, label: impl Into<String>) -> Self {
        Self::styled(ButtonStyle::Danger, Some(custom_id.into()), label.into())
    }

    /// A link button: `https://` only; clients ask before opening it. Sends no interaction.
    #[must_use]
    pub fn link(url: impl Into<String>, label: impl Into<String>) -> Self {
        let mut b = Self::styled(ButtonStyle::Link, None, label.into());
        b.0.url = Some(url.into());
        b
    }

    /// Adds a Unicode emoji.
    #[must_use]
    pub fn emoji(mut self, emoji: impl Into<String>) -> Self {
        self.0.emoji = Some(emoji.into());
        self
    }

    /// Greys it out.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.0.disabled = disabled;
        self
    }

    /// The finished button.
    #[must_use]
    pub fn build(self) -> types::Button {
        self.0
    }
}
