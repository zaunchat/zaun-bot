//! [`Community`]: the one community a bot runs in, with its managers:
//! `ctx.community().members().fetch(id)?`, `.channels().create(&NewChannel::text("logs"))?`,
//! `.roles().fetch_all()?`, `.invites()`, `.emojis()`, `.stickers()`, `.bans()`, `.automod()`.

use crate::host::expressions::ExpressionKind;
use crate::managers::{
    AutomodManager, BanManager, ChannelManager, ExpressionManager, InviteManager, MemberManager,
    RoleManager,
};
use crate::types::Id;

/// The community the bot runs in. Its calls need no id (the host knows where the bot is);
/// [`id`](Self::id) is filled from the `ready` event when it comes from a
/// [`Context`](crate::Context).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Community {
    /// The community's id, when known.
    pub id: Option<Id>,
}

impl Community {
    /// A handle without an id.
    #[must_use]
    pub const fn new() -> Self {
        Self { id: None }
    }

    /// Its members: `fetch`, `list` (every page), `with_role`, `search`, `kick`.
    #[must_use]
    pub const fn members(&self) -> MemberManager {
        MemberManager
    }

    /// Its channels: `get` (a handle), `fetch`, `fetch_all`, `create`.
    #[must_use]
    pub const fn channels(&self) -> ChannelManager {
        ChannelManager
    }

    /// Its roles: `fetch`, `fetch_all`, `create`, `set_positions`.
    #[must_use]
    pub const fn roles(&self) -> RoleManager {
        RoleManager
    }

    /// Its invitations: `create`, `fetch`, `uses`, `delete` (zaun:bot 1.1).
    #[must_use]
    pub const fn invites(&self) -> InviteManager {
        InviteManager
    }

    /// Its custom emoji (zaun:bot 1.1).
    #[must_use]
    pub const fn emojis(&self) -> ExpressionManager {
        ExpressionManager {
            kind: ExpressionKind::Emoji,
        }
    }

    /// Its stickers (zaun:bot 1.1).
    #[must_use]
    pub const fn stickers(&self) -> ExpressionManager {
        ExpressionManager {
            kind: ExpressionKind::Sticker,
        }
    }

    /// Bans: `create`, `remove`.
    #[must_use]
    pub const fn bans(&self) -> BanManager {
        BanManager
    }

    /// Its AutoMod rules (zaun:bot 1.1, `MANAGE_COMMUNITY`).
    #[must_use]
    pub const fn automod(&self) -> AutomodManager {
        AutomodManager
    }
}

impl crate::InteractionContext {
    /// The community the bot runs in (its id is not in an interaction).
    #[must_use]
    pub const fn community(&self) -> Community {
        Community::new()
    }
}
