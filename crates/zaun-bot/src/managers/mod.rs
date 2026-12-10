//! Managers: what a community, a channel, a member or a message holds, with the calls that
//! read and change it (`community.roles().create(..)`, `channel.messages().fetch(id)`,
//! `member.roles().add(id)`, `message.reactions().clear()`). A manager is a few ids; making
//! one costs nothing, and each method is one host call (or one per page).

mod channel;
mod channels;
mod community;
mod member;
mod members;
mod message;

pub use channel::{ChannelHandle, MessageManager};
pub use channels::ChannelManager;
pub use community::{AutomodManager, ExpressionManager, InviteManager, RoleManager};
pub use member::{BanManager, MemberManager, MemberRoleManager, MemberVoice};
pub use members::Members;
pub use message::ReactionManager;
