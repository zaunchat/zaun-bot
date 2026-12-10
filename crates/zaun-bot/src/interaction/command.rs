//! [`CommandInteraction`] and its options ([`CommandOptionRef`]).

use super::answer::{answers, opens_modals};
use crate::types::{Attachment, Channel, CommandData, CommandKind, Member, OptionValue, Role};
use crate::{Error, FromOption, InteractionContext, Options};

/// A slash, user or message command was used.
#[derive(Debug, Clone)]
pub struct CommandInteraction {
    pub(crate) ctx: InteractionContext,
    data: CommandData,
}

answers!(CommandInteraction);
opens_modals!(CommandInteraction);

impl CommandInteraction {
    /// From its context and data.
    #[must_use]
    pub const fn new(ctx: InteractionContext, data: CommandData) -> Self {
        Self { ctx, data }
    }

    /// The command's name (`"kick"`).
    #[must_use]
    pub fn name(&self) -> &str {
        &self.data.name
    }

    /// Its name, group and sub-command joined by spaces (`"tickets settings set"`).
    #[must_use]
    pub fn path(&self) -> String {
        self.data.path()
    }

    /// The sub-command used, if any.
    #[must_use]
    pub fn sub_command(&self) -> Option<&str> {
        self.data.sub_command.as_deref()
    }

    /// Slash, user or message command.
    #[must_use]
    pub const fn kind(&self) -> CommandKind {
        self.data.kind
    }

    /// For a user or message command: the member or message it was used on.
    #[must_use]
    pub fn target_id(&self) -> Option<&str> {
        self.data.target_id.as_deref()
    }

    /// Option `name`, to read as the kind it is: `cmd.option("user").member()?`.
    #[must_use]
    pub fn option<'a>(&'a self, name: &'a str) -> CommandOptionRef<'a> {
        CommandOptionRef {
            data: &self.data,
            name,
        }
    }

    /// Option `name` as `T` (`String`, `i64`, `f64`, `bool`, `Duration`); `None` when absent.
    #[must_use]
    pub fn get<T: FromOption>(&self, name: &str) -> Option<T> {
        self.data.get(name)
    }

    /// The data as the host sent it.
    #[must_use]
    pub const fn data(&self) -> &CommandData {
        &self.data
    }
}

/// One option of a command, from [`CommandInteraction::option`]. Each reader fails with a
/// sentence the invoker sees ("Missing option `user`.") when the option is absent or of
/// another kind; `.ok()` makes an optional one an `Option`.
#[derive(Debug, Clone, Copy)]
pub struct CommandOptionRef<'a> {
    pub(crate) data: &'a CommandData,
    pub(crate) name: &'a str,
}

impl<'a> CommandOptionRef<'a> {
    fn missing(&self) -> Error {
        Error::user(format!("Missing option `{}`.", self.name))
    }

    fn need<T>(&self, v: Option<T>) -> Result<T, Error> {
        v.ok_or_else(|| self.missing())
    }

    /// Whether the invoker filled it in.
    #[must_use]
    pub fn is_set(&self) -> bool {
        self.data.value(self.name).is_some()
    }

    /// Its raw value.
    #[must_use]
    pub fn value(&self) -> Option<&'a OptionValue> {
        self.data.value(self.name)
    }

    /// A string option's text.
    ///
    /// # Errors
    /// Absent, or not text.
    pub fn string(&self) -> Result<&'a str, Error> {
        self.need(self.data.str(self.name))
    }

    /// An integer option.
    ///
    /// # Errors
    /// Absent, or not an integer.
    pub fn integer(&self) -> Result<i64, Error> {
        self.need(self.data.int(self.name))
    }

    /// A number option (an integer reads too).
    ///
    /// # Errors
    /// Absent, or not a number.
    pub fn number(&self) -> Result<f64, Error> {
        self.need(self.data.number(self.name))
    }

    /// A boolean option.
    ///
    /// # Errors
    /// Absent, or not a boolean.
    pub fn boolean(&self) -> Result<bool, Error> {
        self.need(self.data.bool(self.name))
    }

    /// The id a user, role, channel, mentionable or file option holds.
    ///
    /// # Errors
    /// Absent, or not an id.
    pub fn id(&self) -> Result<&'a str, Error> {
        self.need(self.data.id(self.name))
    }

    /// The member a user option names, from the interaction's resolved data, or read from the
    /// host when the host did not resolve it (one call).
    ///
    /// # Errors
    /// Absent, or the host's refusal (`NOT_FOUND`: not a member).
    pub fn member(&self) -> Result<Member, Error> {
        if let Some(m) = self.data.member(self.name) {
            return Ok(m.clone());
        }
        Ok(crate::host::community::get_member(self.id()?)?)
    }

    /// The role a role option names.
    ///
    /// # Errors
    /// Absent, or not a role.
    pub fn role(&self) -> Result<&'a Role, Error> {
        self.need(self.data.role(self.name))
    }

    /// The channel a channel option names.
    ///
    /// # Errors
    /// Absent, or not a channel.
    pub fn channel(&self) -> Result<&'a Channel, Error> {
        self.need(self.data.channel(self.name))
    }

    /// The file an attachment option holds.
    ///
    /// # Errors
    /// Absent, or not a file.
    pub fn attachment(&self) -> Result<&'a Attachment, Error> {
        self.need(self.data.attachment(self.name))
    }
}
