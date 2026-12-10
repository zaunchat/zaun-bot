//! Components V2 layout: [`TextDisplay`], [`Section`], [`Container`].

use crate::types::{self, ContainerChild, SectionAccessory, SeparatorSpacing};
use crate::{CreateActionRow, CreateButton};

/// A Components V2 text block (markdown, ≤ 4 000 per message in all).
#[derive(Debug, Clone)]
pub struct TextDisplay;

impl TextDisplay {
    /// A text display.
    #[must_use]
    #[allow(clippy::new_ret_no_self)]
    pub fn new(content: impl Into<String>) -> types::TextDisplay {
        types::TextDisplay {
            id: None,
            content: content.into(),
        }
    }
}

/// A Components V2 section: 1–3 text blocks with a button beside them.
#[derive(Debug, Clone)]
pub struct Section;

impl Section {
    /// A section of `texts` with a button accessory.
    #[must_use]
    #[allow(clippy::new_ret_no_self)]
    pub fn with_button(texts: &[&str], button: CreateButton) -> types::Section {
        types::Section {
            id: None,
            components: texts.iter().map(|t| TextDisplay::new(*t)).collect(),
            accessory: SectionAccessory::Button(button.build()),
        }
    }
}

/// Builds a Components V2 [`types::Container`].
#[derive(Debug, Clone, Default)]
pub struct Container {
    children: Vec<ContainerChild>,
    accent: Option<u32>,
}

impl Container {
    /// An empty container.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Accent colour, `0xRRGGBB`.
    #[must_use]
    pub fn accent(mut self, rgb: u32) -> Self {
        self.accent = Some(rgb);
        self
    }

    /// Adds a text block.
    #[must_use]
    pub fn text(mut self, content: impl Into<String>) -> Self {
        self.children
            .push(ContainerChild::TextDisplay(TextDisplay::new(content)));
        self
    }

    /// Adds a section.
    #[must_use]
    pub fn section(mut self, section: types::Section) -> Self {
        self.children.push(ContainerChild::Section(section));
        self
    }

    /// Adds a row of buttons or a select.
    #[must_use]
    pub fn row(mut self, row: CreateActionRow) -> Self {
        self.children.push(ContainerChild::ActionRow(row.build()));
        self
    }

    /// Adds a divider line.
    #[must_use]
    pub fn separator(mut self) -> Self {
        let sep = types::Separator {
            id: None,
            divider: true,
            spacing: SeparatorSpacing::Small,
        };
        self.children.push(ContainerChild::Separator(sep));
        self
    }

    /// The finished container.
    #[must_use]
    pub fn build(self) -> types::Container {
        types::Container {
            id: None,
            components: self.children,
            accent_color: self.accent,
            spoiler: false,
        }
    }
}
