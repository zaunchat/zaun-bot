//! Application command builders (§8.14).

use crate::CommandOptionBuilder;
use crate::types::{ApplicationCommand, CommandEntry, CommandKind, SubCommand as WitSub};

/// Builds an [`ApplicationCommand`]: a slash command, or a user or message context command.
#[derive(Debug, Clone)]
pub struct SlashCommand(ApplicationCommand);

impl SlashCommand {
    fn of(kind: CommandKind, name: String, description: String) -> Self {
        Self(ApplicationCommand {
            kind,
            name,
            name_localizations: Vec::new(),
            description,
            description_localizations: Vec::new(),
            options: Vec::new(),
            default_member_permissions: None,
        })
    }

    /// A slash command. `name`: 1–32 lowercase letters, digits, `-` or `_`; `description`:
    /// 1–100.
    #[must_use]
    pub fn new(name: impl Into<String>, description: impl Into<String>) -> Self {
        Self::of(CommandKind::ChatInput, name.into(), description.into())
    }

    /// A user context-menu command ("Apps → name" on a member).
    #[must_use]
    pub fn user(name: impl Into<String>) -> Self {
        Self::of(CommandKind::User, name.into(), String::new())
    }

    /// A message context-menu command.
    #[must_use]
    pub fn message(name: impl Into<String>) -> Self {
        Self::of(CommandKind::Message, name.into(), String::new())
    }

    /// Adds an option (≤ 25; required ones first).
    #[must_use]
    pub fn option(mut self, option: CommandOptionBuilder) -> Self {
        self.0
            .options
            .push(CommandEntry::ValueOption(option.build()));
        self
    }

    /// Adds a sub-command.
    #[must_use]
    pub fn sub_command(mut self, sub: SubCommand) -> Self {
        self.0.options.push(CommandEntry::SubCommand(sub.0));
        self
    }

    /// Adds a group of sub-commands.
    #[must_use]
    pub fn group(mut self, group: SubCommandGroup) -> Self {
        self.0.options.push(CommandEntry::Group(group.0));
        self
    }

    /// Bits the invoker needs in the channel; `0` makes it owner-only.
    #[must_use]
    pub fn default_member_permissions(mut self, bits: u64) -> Self {
        self.0.default_member_permissions = Some(bits);
        self
    }

    /// Adds a translated name (BCP 47 locale).
    #[must_use]
    pub fn localized_name(mut self, locale: &str, name: &str) -> Self {
        let l = crate::types::Localized {
            locale: locale.to_owned(),
            text: name.to_owned(),
        };
        self.0.name_localizations.push(l);
        self
    }

    /// The finished command.
    #[must_use]
    pub fn build(self) -> ApplicationCommand {
        self.0
    }
}

/// Builds a sub-command.
#[derive(Debug, Clone)]
pub struct SubCommand(WitSub);

impl SubCommand {
    /// A sub-command (`/name sub`).
    #[must_use]
    pub fn new(name: impl Into<String>, description: impl Into<String>) -> Self {
        Self(WitSub {
            name: name.into(),
            name_localizations: Vec::new(),
            description: description.into(),
            description_localizations: Vec::new(),
            options: Vec::new(),
        })
    }

    /// Adds an option.
    #[must_use]
    pub fn option(mut self, option: CommandOptionBuilder) -> Self {
        self.0.options.push(option.build());
        self
    }
}

/// Builds a group of sub-commands (`/name group sub`).
#[derive(Debug, Clone)]
pub struct SubCommandGroup(crate::types::SubCommandGroup);

impl SubCommandGroup {
    /// A group.
    #[must_use]
    pub fn new(name: impl Into<String>, description: impl Into<String>) -> Self {
        Self(crate::types::SubCommandGroup {
            name: name.into(),
            name_localizations: Vec::new(),
            description: description.into(),
            description_localizations: Vec::new(),
            sub_commands: Vec::new(),
        })
    }

    /// Adds a sub-command.
    #[must_use]
    pub fn sub_command(mut self, sub: SubCommand) -> Self {
        self.0.sub_commands.push(sub.0);
        self
    }
}
