//! The fake host's 1.0 interfaces (see [`super`]). Each module keeps the real one's types and
//! replaces the functions the SDK calls.
#![allow(clippy::wildcard_imports, hidden_glob_reexports, missing_docs)]

pub use super::fake_admin::{automod, community_settings, expressions, invites, roles, search};

use super::{default as d, fake_fns};

pub mod messages {
    use super::{d, fake_fns};
    pub use crate::bindings::zaun::bot::messages::*;
    use crate::types::{HostError, Id, Message, MessageBody, PinnedMessage};
    fake_fns! { "messages":
        fn send(channel_id: &str, body: &MessageBody, reply_to: Option<&str>) -> Result<Id, HostError> = d::id;
        fn edit(channel_id: &str, message_id: &str, body: &MessageBody) -> Result<(), HostError> = d::unit;
        fn delete(channel_id: &str, message_id: &str) -> Result<(), HostError> = d::unit;
        fn react(channel_id: &str, message_id: &str, emoji: &str) -> Result<(), HostError> = d::unit;
        fn unreact(channel_id: &str, message_id: &str, emoji: &str) -> Result<(), HostError> = d::unit;
        fn history(channel_id: &str, before: Option<u64>, limit: u32) -> Result<Vec<Message>, HostError> = d::empty;
        fn bulk_delete(channel_id: &str, message_ids: &[Id]) -> Result<Vec<Id>, HostError> = d::empty;
        fn pin(channel_id: &str, message_id: &str) -> Result<(), HostError> = d::unit;
        fn unpin(channel_id: &str, message_id: &str) -> Result<(), HostError> = d::unit;
        fn pins(channel_id: &str, before: Option<u64>, limit: u32) -> Result<Vec<PinnedMessage>, HostError> = d::empty;
        fn dm(member_id: &str, body: &MessageBody) -> Result<(Id, Id), HostError> = d::missing;
        fn get(channel_id: &str, message_id: &str) -> Result<Message, HostError> = d::missing;
    }
}

pub mod dms {
    use super::{d, fake_fns};
    pub use crate::bindings::zaun::bot::dms::*;
    use crate::types::{Channel, HostError};
    fake_fns! { "dms":
        fn open(member_id: &str) -> Result<Channel, HostError> = d::missing;
        fn close(channel_id: &str) -> Result<(), HostError> = d::unit;
    }
}

pub mod interactions {
    use super::{d, fake_fns};
    use crate::types::{HostError, Id, MessageBody, Response};
    fake_fns! { "interactions":
        fn respond(interaction_id: &str, response: &Response) -> Result<Option<Id>, HostError> = d::none;
        fn followup(interaction_id: &str, body: &MessageBody) -> Result<Option<Id>, HostError> = d::none;
        fn edit_original(interaction_id: &str, body: &MessageBody) -> Result<(), HostError> = d::unit;
        fn delete_original(interaction_id: &str) -> Result<(), HostError> = d::unit;
    }
}

pub mod community {
    use super::{d, fake_fns};
    pub use crate::bindings::zaun::bot::community::*;
    use crate::types::{Channel, HostError, Member, Role};
    fake_fns! { "community":
        fn get_member(member_id: &str) -> Result<Member, HostError> = d::missing;
        fn list_members(after: Option<&str>, limit: u32) -> Result<Vec<Member>, HostError> = d::empty;
        fn get_channel(channel_id: &str) -> Result<Channel, HostError> = d::missing;
        fn list_channels() -> Result<Vec<Channel>, HostError> = d::empty;
        fn get_role(role_id: &str) -> Result<Role, HostError> = d::missing;
        fn list_roles() -> Result<Vec<Role>, HostError> = d::empty;
        fn add_role(member_id: &str, role_id: &str) -> Result<(), HostError> = d::unit;
        fn remove_role(member_id: &str, role_id: &str) -> Result<(), HostError> = d::unit;
        fn timeout(member_id: &str, until: Option<u64>, reason: Option<&str>) -> Result<(), HostError> = d::unit;
        fn set_display_name(member_id: &str, display_name: &str) -> Result<(), HostError> = d::unit;
        fn kick(member_id: &str, reason: Option<&str>) -> Result<(), HostError> = d::unit;
        fn ban(member_id: &str, reason: Option<&str>, delete_message_seconds: Option<u32>) -> Result<(), HostError> = d::unit;
        fn unban(member_id: &str, reason: Option<&str>) -> Result<(), HostError> = d::unit;
        fn search_members(prefix: &str, limit: u32) -> Result<Vec<Member>, HostError> = d::empty;
        fn members_with_role(role_id: &str, after: Option<&str>, limit: u32) -> Result<Vec<Member>, HostError> = d::empty;
    }
}

pub mod channels {
    use super::{d, fake_fns};
    pub use crate::bindings::zaun::bot::channels::*;
    use crate::types::{
        Channel, ChannelEdit, HostError, NewChannel, OverrideTarget, PermissionOverride,
    };
    fake_fns! { "channels":
        fn create(channel: &NewChannel) -> Result<Channel, HostError> = d::missing;
        fn edit(channel_id: &str, edit: &ChannelEdit) -> Result<Channel, HostError> = d::missing;
        fn delete(channel_id: &str) -> Result<(), HostError> = d::unit;
        fn overrides(channel_id: &str) -> Result<Vec<PermissionOverride>, HostError> = d::empty;
        fn set_overrides(channel_id: &str, set: &[PermissionOverride], remove: &[OverrideTarget]) -> Result<(), HostError> = d::unit;
        fn encrypted(channel_id: &str) -> Result<bool, HostError> = d::missing;
        fn create_encrypted(channel: &NewChannel) -> Result<Channel, HostError> = d::missing;
    }
}

pub mod audit {
    use super::{d, fake_fns};
    pub use crate::bindings::zaun::bot::audit::*;
    use crate::types::{AuditEntry, HostError};
    fake_fns! { "audit":
        fn list(before: Option<&str>, limit: u32, action: Option<&str>, actor: Option<&str>) -> Result<Vec<AuditEntry>, HostError> = d::empty;
        fn query(query: &AuditQuery) -> Result<Vec<AuditEntry>, HostError> = d::empty;
    }
}

pub mod storage {
    use super::{d, fake_fns};
    pub use crate::bindings::zaun::bot::storage::*;
    use crate::types::HostError;
    fake_fns! { "storage":
        fn get(key: &str) -> Result<Option<Vec<u8>>, HostError> = d::none;
        fn set(key: &str, value: &[u8]) -> Result<(), HostError> = d::unit;
        fn delete(key: &str) -> Result<(), HostError> = d::unit;
        fn list_keys(prefix: &str, after: Option<&str>, limit: u32) -> Result<Vec<String>, HostError> = d::empty;
    }
}

pub mod log {
    use super::fake_fns;
    pub use crate::bindings::zaun::bot::log::*;
    fake_fns! { "log":
        fn write(level: Level, message: &str) -> () = |_| ();
    }
}

pub mod access {
    use super::{d, fake_fns};
    pub use crate::bindings::zaun::bot::access::*;
    use crate::types::HostError;
    fake_fns! { "access":
        fn permissions_of(member_id: &str, channel_id: Option<&str>) -> Result<u64, HostError> = d::missing;
        fn my_permissions(channel_id: Option<&str>) -> Result<u64, HostError> = d::missing;
    }
}

pub mod attachments {
    use super::{d, fake_fns};
    pub use crate::bindings::zaun::bot::attachments::*;
    use crate::types::HostError;
    fake_fns! { "attachments":
        fn download(channel_id: &str, attachment_id: &str) -> Result<Vec<u8>, HostError> = d::empty;
        fn read(channel_id: &str, attachment_id: &str, offset: u64, length: u32) -> Result<Vec<u8>, HostError> = d::empty;
    }
}

pub mod presences {
    use super::{d, fake_fns};
    pub use crate::bindings::zaun::bot::presences::*;
    use crate::types::{HostError, Presence};
    fake_fns! { "presences":
        fn get(member_id: &str) -> Result<Presence, HostError> = d::missing;
        fn list() -> Result<Vec<Presence>, HostError> = d::empty;
    }
}

pub mod reactions {
    use super::{d, fake_fns};
    use crate::types::{HostError, Id};
    fake_fns! { "reactions":
        fn list(channel_id: &str, message_id: &str, emoji: &str, after: Option<&str>, limit: u32) -> Result<Vec<Id>, HostError> = d::empty;
        fn remove(channel_id: &str, message_id: &str, emoji: &str, member_id: &str) -> Result<(), HostError> = d::unit;
        fn clear(channel_id: &str, message_id: &str, emoji: Option<&str>) -> Result<(), HostError> = d::unit;
    }
}

pub mod voice_moderation {
    use super::{d, fake_fns};
    pub use crate::bindings::zaun::bot::voice_moderation::*;
    use crate::types::HostError;
    fake_fns! { "voice_moderation":
        fn mute(member_id: &str, muted: bool) -> Result<(), HostError> = d::unit;
        fn deafen(member_id: &str, deafened: bool) -> Result<(), HostError> = d::unit;
        fn move_(member_id: &str, channel_id: &str) -> Result<(), HostError> = d::unit;
        fn disconnect(member_id: &str) -> Result<(), HostError> = d::unit;
    }
}
