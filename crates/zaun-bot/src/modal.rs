//! [`CreateModal`] and [`CreateInputText`] builders (§8.14, types 4, 10, 18).

use crate::types::{self, Label, LabelChild, ModalItem, TextInputStyle};
use crate::{CreateSelectMenu, layout::TextDisplay};

/// Builds a [`types::TextInput`] for a modal.
#[derive(Debug, Clone)]
pub struct CreateInputText(types::TextInput);

impl CreateInputText {
    fn styled(custom_id: impl Into<String>, style: TextInputStyle) -> Self {
        Self(types::TextInput {
            id: None,
            custom_id: custom_id.into(),
            style,
            min_length: None,
            max_length: None,
            required: None,
            value: None,
            placeholder: None,
        })
    }

    /// A one-line input.
    #[must_use]
    pub fn short(custom_id: impl Into<String>) -> Self {
        Self::styled(custom_id, TextInputStyle::Short)
    }

    /// A multi-line input.
    #[must_use]
    pub fn paragraph(custom_id: impl Into<String>) -> Self {
        Self::styled(custom_id, TextInputStyle::Paragraph)
    }

    /// Length bounds (0–4 000).
    #[must_use]
    pub fn length(mut self, min: u16, max: u16) -> Self {
        (self.0.min_length, self.0.max_length) = (Some(min), Some(max));
        self
    }

    /// Whether it must be filled (default true).
    #[must_use]
    pub fn required(mut self, required: bool) -> Self {
        self.0.required = Some(required);
        self
    }

    /// Placeholder (≤ 100).
    #[must_use]
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.0.placeholder = Some(text.into());
        self
    }

    /// Pre-filled value.
    #[must_use]
    pub fn value(mut self, text: impl Into<String>) -> Self {
        self.0.value = Some(text.into());
        self
    }
}

/// Builds a [`types::Modal`]: 1–5 labelled inputs and text blocks.
#[derive(Debug, Clone)]
pub struct CreateModal {
    custom_id: String,
    title: String,
    items: Vec<ModalItem>,
}

impl CreateModal {
    /// A modal; `title` ≤ 45 scalars.
    #[must_use]
    pub fn new(custom_id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            custom_id: custom_id.into(),
            title: title.into(),
            items: Vec::new(),
        }
    }

    fn labelled(mut self, label: String, component: LabelChild) -> Self {
        let label = Label {
            id: None,
            label,
            description: None,
            component,
        };
        self.items.push(ModalItem::Label(label));
        self
    }

    /// Adds a text input under `label` (≤ 45).
    #[must_use]
    pub fn input(self, label: impl Into<String>, input: CreateInputText) -> Self {
        self.labelled(label.into(), LabelChild::TextInput(input.0))
    }

    /// Adds a select under `label`.
    #[must_use]
    pub fn select(self, label: impl Into<String>, select: CreateSelectMenu) -> Self {
        let child = match select {
            CreateSelectMenu::Strings(s) => LabelChild::StringSelect(s),
            CreateSelectMenu::Entities(s) => LabelChild::EntitySelect(s),
        };
        self.labelled(label.into(), child)
    }

    /// Adds a block of text.
    #[must_use]
    pub fn text(mut self, content: impl Into<String>) -> Self {
        self.items
            .push(ModalItem::TextDisplay(TextDisplay::new(content)));
        self
    }

    /// The finished modal.
    #[must_use]
    pub fn build(self) -> types::Modal {
        types::Modal {
            custom_id: self.custom_id,
            title: self.title,
            components: self.items,
        }
    }
}
