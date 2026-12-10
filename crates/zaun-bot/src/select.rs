//! [`CreateSelectMenu`] menus (types 3, 5–8) and [`CreateActionRow`] (type 1).

use crate::CreateButton;
use crate::types::{self, EntityKind, RowItem, SelectOption};

/// Builds a select menu: string options or members, roles, mentionables or channels.
#[derive(Debug, Clone)]
pub enum CreateSelectMenu {
    /// Type 3.
    Strings(types::StringSelect),
    /// Types 5–8.
    Entities(types::EntitySelect),
}

impl CreateSelectMenu {
    /// A string select with these `(label, value)` options (≤ 25).
    #[must_use]
    pub fn strings(custom_id: impl Into<String>, options: &[(&str, &str)]) -> Self {
        let options = options
            .iter()
            .map(|(label, value)| SelectOption {
                label: (*label).to_owned(),
                value: (*value).to_owned(),
                description: None,
                emoji: None,
                is_default: false,
            })
            .collect();
        Self::Strings(types::StringSelect {
            id: None,
            custom_id: custom_id.into(),
            options,
            placeholder: None,
            min_values: None,
            max_values: None,
            required: None,
            disabled: false,
        })
    }

    /// A string select from owned `(label, value)` pairs (≤ 25): rows from storage, say.
    #[must_use]
    pub fn string_options<L: Into<String>, V: Into<String>>(
        custom_id: impl Into<String>,
        options: impl IntoIterator<Item = (L, V)>,
    ) -> Self {
        let mut select = Self::strings(custom_id, &[]);
        if let Self::Strings(s) = &mut select {
            s.options = options
                .into_iter()
                .map(|(label, value)| SelectOption {
                    label: label.into(),
                    value: value.into(),
                    description: None,
                    emoji: None,
                    is_default: false,
                })
                .collect();
        }
        select
    }

    /// A member, role, mentionable or channel select.
    #[must_use]
    pub fn entities(kind: EntityKind, custom_id: impl Into<String>) -> Self {
        Self::Entities(types::EntitySelect {
            id: None,
            kind,
            custom_id: custom_id.into(),
            placeholder: None,
            min_values: None,
            max_values: None,
            default_values: Vec::new(),
            channel_types: Vec::new(),
            required: None,
            disabled: false,
        })
    }

    /// Placeholder text (≤ 150).
    #[must_use]
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        match &mut self {
            Self::Strings(s) => s.placeholder = Some(text.into()),
            Self::Entities(s) => s.placeholder = Some(text.into()),
        }
        self
    }

    /// How many values may be picked (0–25).
    #[must_use]
    pub fn range(mut self, min: u8, max: u8) -> Self {
        match &mut self {
            Self::Strings(s) => (s.min_values, s.max_values) = (Some(min), Some(max)),
            Self::Entities(s) => (s.min_values, s.max_values) = (Some(min), Some(max)),
        }
        self
    }

    pub(crate) fn row_item(self) -> RowItem {
        match self {
            Self::Strings(s) => RowItem::StringSelect(s),
            Self::Entities(s) => RowItem::EntitySelect(s),
        }
    }
}

/// Builds a [`types::ActionRow`]: up to 5 buttons, or one select.
#[derive(Debug, Clone, Default)]
pub struct CreateActionRow(Vec<RowItem>);

impl CreateActionRow {
    /// An empty row.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A row of buttons.
    #[must_use]
    pub fn buttons(buttons: impl IntoIterator<Item = CreateButton>) -> Self {
        Self(
            buttons
                .into_iter()
                .map(|b| RowItem::Button(b.build()))
                .collect(),
        )
    }

    /// A row holding one select.
    #[must_use]
    pub fn select(select: CreateSelectMenu) -> Self {
        Self(vec![select.row_item()])
    }

    /// Adds a button.
    #[must_use]
    pub fn button(mut self, button: CreateButton) -> Self {
        self.0.push(RowItem::Button(button.build()));
        self
    }

    /// The finished row.
    #[must_use]
    pub fn build(self) -> types::ActionRow {
        types::ActionRow {
            id: None,
            components: self.0,
        }
    }
}
