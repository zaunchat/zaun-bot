//! Command options: [`CommandOptionBuilder`] to declare them, [`Options`] to read them.

use crate::types::{
    Choice, ChoiceValue, CommandData, CommandOption, ModalData, OptionKind, OptionValue,
};

/// Builds a [`CommandOption`].
#[derive(Debug, Clone)]
pub struct CommandOptionBuilder(pub(crate) CommandOption);

impl CommandOptionBuilder {
    /// An option of `kind`. `name`: 1–32 lowercase; `description`: 1–100.
    #[must_use]
    pub fn new(kind: OptionKind, name: impl Into<String>, description: impl Into<String>) -> Self {
        Self(CommandOption {
            kind,
            name: name.into(),
            name_localizations: Vec::new(),
            description: description.into(),
            description_localizations: Vec::new(),
            required: false,
            choices: Vec::new(),
            channel_types: Vec::new(),
            min_value: None,
            max_value: None,
            min_length: None,
            max_length: None,
            autocomplete: false,
        })
    }

    /// A text option.
    #[must_use]
    pub fn string(name: impl Into<String>, description: impl Into<String>) -> Self {
        Self::new(OptionKind::String, name, description)
    }

    /// An integer option.
    #[must_use]
    pub fn integer(name: impl Into<String>, description: impl Into<String>) -> Self {
        Self::new(OptionKind::Integer, name, description)
    }

    /// A member option.
    #[must_use]
    pub fn user(name: impl Into<String>, description: impl Into<String>) -> Self {
        Self::new(OptionKind::User, name, description)
    }

    /// Must be filled.
    #[must_use]
    pub fn required(mut self) -> Self {
        self.0.required = true;
        self
    }

    /// Ask the bot for suggestions as the invoker types (`Bot::on_autocomplete`).
    #[must_use]
    pub fn autocomplete(mut self) -> Self {
        self.0.autocomplete = true;
        self
    }

    /// Adds a fixed text choice (≤ 25; not with autocomplete).
    #[must_use]
    pub fn choice(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.0.choices.push(text_choice(name, value));
        self
    }

    /// Numeric bounds (integer and number options).
    #[must_use]
    pub fn range(mut self, min: f64, max: f64) -> Self {
        (self.0.min_value, self.0.max_value) = (Some(min), Some(max));
        self
    }

    /// Length bounds (text options, 0–6 000).
    #[must_use]
    pub fn length(mut self, min: u16, max: u16) -> Self {
        (self.0.min_length, self.0.max_length) = (Some(min), Some(max));
        self
    }

    /// The finished option.
    #[must_use]
    pub fn build(self) -> CommandOption {
        self.0
    }
}

/// A text [`Choice`] (autocomplete results and fixed choices).
#[must_use]
pub fn text_choice(name: impl Into<String>, value: impl Into<String>) -> Choice {
    Choice {
        name: name.into(),
        name_localizations: Vec::new(),
        value: ChoiceValue::Text(value.into()),
    }
}

/// Reads option and modal values by name.
pub trait Options {
    /// The value named `name`.
    fn value(&self, name: &str) -> Option<&OptionValue>;

    /// A text value (string options, modal text inputs).
    fn str(&self, name: &str) -> Option<&str> {
        match self.value(name)? {
            OptionValue::Text(s) | OptionValue::Id(s) => Some(s),
            _ => None,
        }
    }

    /// An integer value.
    fn int(&self, name: &str) -> Option<i64> {
        match self.value(name)? {
            OptionValue::Integer(i) => Some(*i),
            _ => None,
        }
    }

    /// A boolean value.
    fn bool(&self, name: &str) -> Option<bool> {
        match self.value(name)? {
            OptionValue::Boolean(b) => Some(*b),
            _ => None,
        }
    }
}

impl Options for CommandData {
    fn value(&self, name: &str) -> Option<&OptionValue> {
        self.options
            .iter()
            .find(|o| o.name == name)
            .map(|o| &o.value)
    }
}

impl ModalData {
    /// The text a modal input with `custom_id` held.
    #[must_use]
    pub fn text(&self, custom_id: &str) -> Option<&str> {
        let input = self.components.iter().find(|c| c.custom_id == custom_id)?;
        input.value.as_deref()
    }
}

impl CommandData {
    /// The option the invoker is typing in (autocomplete).
    #[must_use]
    pub fn focused(&self) -> Option<(&str, &OptionValue)> {
        self.options
            .iter()
            .find(|o| o.focused)
            .map(|o| (o.name.as_str(), &o.value))
    }
}
