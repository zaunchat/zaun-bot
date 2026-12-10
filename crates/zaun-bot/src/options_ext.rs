//! Typed option reads: `cmd.get::<u32>("count")`, `cmd.require::<String>("question")?`, the
//! resolved member, role, channel or file behind an option, and modal select values.

use std::time::Duration;

use crate::Options;
use crate::framework::BotError;
use crate::types::{Attachment, Channel, CommandData, Member, ModalData, OptionValue, Role};

/// A Rust type an option value reads as.
pub trait FromOption: Sized {
    /// The value as `Self`, or `None` when it is of another kind or out of range.
    fn from_option(value: &OptionValue) -> Option<Self>;
}

impl FromOption for String {
    fn from_option(value: &OptionValue) -> Option<Self> {
        match value {
            OptionValue::Text(s) | OptionValue::Id(s) => Some(s.clone()),
            _ => None,
        }
    }
}

impl FromOption for i64 {
    fn from_option(value: &OptionValue) -> Option<Self> {
        match value {
            OptionValue::Integer(i) => Some(*i),
            _ => None,
        }
    }
}

macro_rules! narrow_int {
    ($($t:ty),*) => {$(
        impl FromOption for $t {
            fn from_option(value: &OptionValue) -> Option<Self> {
                i64::from_option(value).and_then(|i| <$t>::try_from(i).ok())
            }
        }
    )*};
}
narrow_int!(i32, u32, u64, usize, u16, u8);

impl FromOption for f64 {
    #[allow(clippy::cast_precision_loss)]
    fn from_option(value: &OptionValue) -> Option<Self> {
        match value {
            OptionValue::Number(n) => Some(*n),
            OptionValue::Integer(i) => Some(*i as f64),
            _ => None,
        }
    }
}

impl FromOption for bool {
    fn from_option(value: &OptionValue) -> Option<Self> {
        match value {
            OptionValue::Boolean(b) => Some(*b),
            _ => None,
        }
    }
}

/// A text option holding a duration (`"1h30m"`), read with [`crate::duration::parse`].
impl FromOption for Duration {
    fn from_option(value: &OptionValue) -> Option<Self> {
        match value {
            OptionValue::Text(s) => crate::duration::parse(s).ok(),
            _ => None,
        }
    }
}

impl CommandData {
    /// Option `name` as `T`; `None` when absent or of another kind.
    #[must_use]
    pub fn get<T: FromOption>(&self, name: &str) -> Option<T> {
        self.value(name).and_then(T::from_option)
    }

    /// Option `name` as `T`, or a [`BotError`] the [`Router`](crate::framework::Router)
    /// answers with (`"Missing option \`name\`."`).
    ///
    /// # Errors
    /// The option is absent or does not read as `T`.
    pub fn require<T: FromOption>(&self, name: &str) -> Result<T, BotError> {
        let v = self
            .value(name)
            .ok_or_else(|| BotError::user(format!("Missing option `{name}`.")))?;
        T::from_option(v)
            .ok_or_else(|| BotError::user(format!("Option `{name}` has the wrong kind of value.")))
    }

    /// A decimal number option (an integer reads too).
    #[must_use]
    pub fn number(&self, name: &str) -> Option<f64> {
        self.get(name)
    }

    /// The id a user, role, channel, mentionable or file option holds.
    #[must_use]
    pub fn id(&self, name: &str) -> Option<&str> {
        match self.value(name)? {
            OptionValue::Id(id) => Some(id),
            _ => None,
        }
    }

    /// The member a user (or mentionable) option names, from the interaction's resolved data.
    /// For a member the host did not resolve, ask [`crate::raw::community::get_member`].
    #[must_use]
    pub fn member(&self, name: &str) -> Option<&Member> {
        let id = self.id(name)?;
        self.resolved.members.iter().find(|m| m.member_id == id)
    }

    /// The role a role (or mentionable) option names.
    #[must_use]
    pub fn role(&self, name: &str) -> Option<&Role> {
        let id = self.id(name)?;
        self.resolved.roles.iter().find(|r| r.role_id == id)
    }

    /// The channel a channel option names (its id and name, so a bot can store both).
    #[must_use]
    pub fn channel(&self, name: &str) -> Option<&Channel> {
        let id = self.id(name)?;
        self.resolved.channels.iter().find(|c| c.channel_id == id)
    }

    /// The file an attachment option holds.
    #[must_use]
    pub fn attachment(&self, name: &str) -> Option<&Attachment> {
        let id = self.id(name)?;
        self.resolved
            .attachments
            .iter()
            .find(|a| a.attachment_id == id)
    }

    /// The command's route: its name, group and sub-command joined by spaces
    /// (`"tickets settings set"`), as the [`Router`](crate::framework::Router) keys handlers.
    #[must_use]
    pub fn path(&self) -> String {
        [
            Some(self.name.as_str()),
            self.group.as_deref(),
            self.sub_command.as_deref(),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ")
    }
}

impl ModalData {
    /// What a modal input held: a text input's text, or a select's (or radio group's) first
    /// chosen value.
    #[must_use]
    pub fn value(&self, custom_id: &str) -> Option<&str> {
        let c = self.components.iter().find(|c| c.custom_id == custom_id)?;
        c.values.first().map(String::as_str).or(c.value.as_deref())
    }

    /// Every value a modal select, checkbox group or file upload held.
    #[must_use]
    pub fn values(&self, custom_id: &str) -> &[String] {
        self.components
            .iter()
            .find(|c| c.custom_id == custom_id)
            .map_or(&[], |c| c.values.as_slice())
    }
}
