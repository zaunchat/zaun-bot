//! Application command builders (§8.14).

use crate::CreateCommandOption;
use crate::types::{ApplicationCommand, CommandEntry, CommandKind, SubCommand as WitSub};

/// Builds an [`ApplicationCommand`]: a slash command, or a user or message context command.
#[derive(Debug, Clone)]
pub struct CreateCommand(ApplicationCommand);

impl CreateCommand {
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
    pub fn option(mut self, option: CreateCommandOption) -> Self {
        self.0
            .options
            .push(CommandEntry::ValueOption(option.build()));
        self
    }

    /// Adds a sub-command.
    #[must_use]
    pub fn sub_command(mut self, sub: CreateSubCommand) -> Self {
        self.0.options.push(CommandEntry::SubCommand(sub.0));
        self
    }

    /// Adds a group of sub-commands.
    #[must_use]
    pub fn group(mut self, group: CreateSubCommandGroup) -> Self {
        self.0.options.push(CommandEntry::Group(group.0));
        self
    }

    /// Bits the invoker needs in the channel; `0` makes it owner-only.
    #[must_use]
    pub fn default_member_permissions(mut self, bits: u64) -> Self {
        self.0.default_member_permissions = Some(bits);
        self
    }

    /// Only members holding every bit of `needed` in the channel may use it (and see it in
    /// their command list). The host enforces this, the owner and channel overrides included;
    /// [`owner_only`](Self::owner_only) for nobody but the owner.
    #[must_use]
    pub fn needs(self, needed: crate::Permissions) -> Self {
        self.default_member_permissions(needed.bits())
    }

    /// Only the owner may use it (`default_member_permissions: 0`).
    #[must_use]
    pub fn owner_only(self) -> Self {
        self.default_member_permissions(0)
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
pub struct CreateSubCommand(WitSub);

impl CreateSubCommand {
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
    pub fn option(mut self, option: CreateCommandOption) -> Self {
        self.0.options.push(option.build());
        self
    }
}

/// Builds a group of sub-commands (`/name group sub`).
#[derive(Debug, Clone)]
pub struct CreateSubCommandGroup(crate::types::SubCommandGroup);

impl CreateSubCommandGroup {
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
    pub fn sub_command(mut self, sub: CreateSubCommand) -> Self {
        self.0.sub_commands.push(sub.0);
        self
    }
}
