//! More [`CommandOptionBuilder`] constructors and settings: every option kind, numeric
//! choices, single bounds and channel kinds.

use crate::CommandOptionBuilder;
use crate::types::{Choice, ChoiceValue, OptionKind};

impl CommandOptionBuilder {
    /// A true/false option.
    #[must_use]
    pub fn boolean(name: impl Into<String>, description: impl Into<String>) -> Self {
        Self::new(OptionKind::Boolean, name, description)
    }

    /// A decimal number option.
    #[must_use]
    pub fn number(name: impl Into<String>, description: impl Into<String>) -> Self {
        Self::new(OptionKind::Number, name, description)
    }

    /// A channel option (narrow it with [`channel_types`](Self::channel_types)).
    #[must_use]
    pub fn channel(name: impl Into<String>, description: impl Into<String>) -> Self {
        Self::new(OptionKind::Channel, name, description)
    }

    /// A role option.
    #[must_use]
    pub fn role(name: impl Into<String>, description: impl Into<String>) -> Self {
        Self::new(OptionKind::Role, name, description)
    }

    /// A member-or-role option.
    #[must_use]
    pub fn mentionable(name: impl Into<String>, description: impl Into<String>) -> Self {
        Self::new(OptionKind::Mentionable, name, description)
    }

    /// A file option.
    #[must_use]
    pub fn attachment(name: impl Into<String>, description: impl Into<String>) -> Self {
        Self::new(OptionKind::Attachment, name, description)
    }

    /// Adds a fixed integer choice (integer options).
    #[must_use]
    pub fn int_choice(self, name: impl Into<String>, value: i64) -> Self {
        self.push_choice(name.into(), ChoiceValue::Integer(value))
    }

    /// Adds a fixed number choice (number options).
    #[must_use]
    pub fn number_choice(self, name: impl Into<String>, value: f64) -> Self {
        self.push_choice(name.into(), ChoiceValue::Number(value))
    }

    fn push_choice(mut self, name: String, value: ChoiceValue) -> Self {
        let choice = Choice {
            name,
            name_localizations: Vec::new(),
            value,
        };
        self.0.choices.push(choice);
        self
    }

    /// The smallest value allowed (integer and number options).
    #[must_use]
    pub fn min(mut self, min: f64) -> Self {
        self.0.min_value = Some(min);
        self
    }

    /// The largest value allowed (integer and number options).
    #[must_use]
    pub fn max(mut self, max: f64) -> Self {
        self.0.max_value = Some(max);
        self
    }

    /// The channel kinds offered (`"text"`, `"voice"`, `"announcement"`, `"category"`, …).
    #[must_use]
    pub fn channel_types<S: Into<String>>(mut self, kinds: impl IntoIterator<Item = S>) -> Self {
        self.0.channel_types = kinds.into_iter().map(Into::into).collect();
        self
    }

    /// Adds a translated description (BCP 47 locale).
    #[must_use]
    pub fn localized_description(mut self, locale: &str, text: &str) -> Self {
        let l = crate::types::Localized {
            locale: locale.to_owned(),
            text: text.to_owned(),
        };
        self.0.description_localizations.push(l);
        self
    }
}
