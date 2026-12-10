//! The assigned bits (permissions.md §1.1), named as `zaun-community-protocol` names them.
//! Bit positions are frozen by the protocol: never renumber one.

use super::Permissions as P;

/// Every assigned bit with its protocol name, lowest first.
pub(super) const TABLE: &[(&str, P)] = &[
    ("VIEW_CHANNEL", P::VIEW_CHANNEL),
    ("MANAGE_CHANNELS", P::MANAGE_CHANNELS),
    ("MANAGE_ROLES", P::MANAGE_ROLES),
    ("MANAGE_COMMUNITY", P::MANAGE_COMMUNITY),
    ("VIEW_AUDIT_LOG", P::VIEW_AUDIT_LOG),
    ("CREATE_INVITE", P::CREATE_INVITE),
    ("MANAGE_INVITES", P::MANAGE_INVITES),
    ("KICK_MEMBERS", P::KICK_MEMBERS),
    ("BAN_MEMBERS", P::BAN_MEMBERS),
    ("TIMEOUT_MEMBERS", P::TIMEOUT_MEMBERS),
    ("MANAGE_WEBHOOKS", P::MANAGE_WEBHOOKS),
    ("MANAGE_EMOJIS", P::MANAGE_EMOJIS),
    ("ADMINISTRATOR", P::ADMINISTRATOR),
    ("CHANGE_NICKNAME", P::CHANGE_NICKNAME),
    ("MANAGE_NICKNAMES", P::MANAGE_NICKNAMES),
    ("APPROVE_MEMBERS", P::APPROVE_MEMBERS),
    ("SEND_MESSAGES", P::SEND_MESSAGES),
    ("READ_MESSAGE_HISTORY", P::READ_MESSAGE_HISTORY),
    ("MANAGE_MESSAGES", P::MANAGE_MESSAGES),
    ("ATTACH_FILES", P::ATTACH_FILES),
    ("EMBED_LINKS", P::EMBED_LINKS),
    ("ADD_REACTIONS", P::ADD_REACTIONS),
    ("MENTION_EVERYONE", P::MENTION_EVERYONE),
    ("CREATE_THREADS", P::CREATE_THREADS),
    ("MANAGE_THREADS", P::MANAGE_THREADS),
    ("SEND_MESSAGES_IN_THREADS", P::SEND_MESSAGES_IN_THREADS),
    ("BYPASS_SLOWMODE", P::BYPASS_SLOWMODE),
    ("USE_APPLICATION_COMMANDS", P::USE_APPLICATION_COMMANDS),
    ("KEEP_FILES", P::KEEP_FILES),
    ("PIN_MESSAGES", P::PIN_MESSAGES),
    ("MANAGE_BOTS", P::MANAGE_BOTS),
    ("CONNECT", P::CONNECT),
    ("SPEAK", P::SPEAK),
    ("STREAM", P::STREAM),
    ("VIDEO", P::VIDEO),
    ("MUTE_MEMBERS", P::MUTE_MEMBERS),
    ("DEAFEN_MEMBERS", P::DEAFEN_MEMBERS),
    ("MOVE_MEMBERS", P::MOVE_MEMBERS),
    ("MANAGE_REPORTS", P::MANAGE_REPORTS),
    ("MANAGE_SAFETY", P::MANAGE_SAFETY),
];

const fn bit(n: u32) -> P {
    P::from_bits(1 << n)
}

/// The assigned bits (permissions.md §1.1).
impl P {
    /// See the channel, its metadata and live messages.
    pub const VIEW_CHANNEL: Self = bit(0);
    /// Create, edit and delete channels and categories.
    pub const MANAGE_CHANNELS: Self = bit(1);
    /// Create, edit, assign and reorder roles below one's top role; edit channel overrides.
    pub const MANAGE_ROLES: Self = bit(2);
    /// Edit the community's settings and AutoMod rules.
    pub const MANAGE_COMMUNITY: Self = bit(3);
    /// Read the audit log.
    pub const VIEW_AUDIT_LOG: Self = bit(4);
    /// Create invitations.
    pub const CREATE_INVITE: Self = bit(5);
    /// List and revoke every invitation.
    pub const MANAGE_INVITES: Self = bit(6);
    /// Remove a member (they may rejoin).
    pub const KICK_MEMBERS: Self = bit(7);
    /// Ban and unban members.
    pub const BAN_MEMBERS: Self = bit(8);
    /// Time members out.
    pub const TIMEOUT_MEMBERS: Self = bit(9);
    /// Reserved: webhooks are a future extension.
    pub const MANAGE_WEBHOOKS: Self = bit(10);
    /// Create, rename and delete custom emoji and stickers.
    pub const MANAGE_EMOJIS: Self = bit(11);
    /// Every permission except [`MANAGE_BOTS`](Self::MANAGE_BOTS); still bound by the
    /// hierarchy.
    pub const ADMINISTRATOR: Self = bit(12);
    /// Change one's own nickname.
    pub const CHANGE_NICKNAME: Self = bit(13);
    /// Change other members' nicknames.
    pub const MANAGE_NICKNAMES: Self = bit(14);
    /// Approve or reject membership requests.
    pub const APPROVE_MEMBERS: Self = bit(15);
    /// Post messages.
    pub const SEND_MESSAGES: Self = bit(16);
    /// Read messages sent before the live session.
    pub const READ_MESSAGE_HISTORY: Self = bit(17);
    /// Delete others' messages and remove others' reactions.
    pub const MANAGE_MESSAGES: Self = bit(18);
    /// Attach files.
    pub const ATTACH_FILES: Self = bit(19);
    /// Post links and send embeds.
    pub const EMBED_LINKS: Self = bit(20);
    /// Add a new reaction emoji.
    pub const ADD_REACTIONS: Self = bit(21);
    /// `@everyone` and role mentions notify.
    pub const MENTION_EVERYONE: Self = bit(22);
    /// Future: create threads.
    pub const CREATE_THREADS: Self = bit(23);
    /// Future: manage threads.
    pub const MANAGE_THREADS: Self = bit(24);
    /// Future: post in threads.
    pub const SEND_MESSAGES_IN_THREADS: Self = bit(25);
    /// Ignore the channel's slowmode.
    pub const BYPASS_SLOWMODE: Self = bit(26);
    /// Use bots' application commands and components.
    pub const USE_APPLICATION_COMMANDS: Self = bit(27);
    /// Keep files permanently (granted only by the owner or administrators).
    pub const KEEP_FILES: Self = bit(28);
    /// Pin and unpin messages.
    pub const PIN_MESSAGES: Self = bit(29);
    /// Manage the community's bots (granted only by the owner; administrators lack it).
    pub const MANAGE_BOTS: Self = bit(30);
    /// Join a voice channel.
    pub const CONNECT: Self = bit(32);
    /// Speak in a voice channel.
    pub const SPEAK: Self = bit(33);
    /// Send camera video or share a screen.
    pub const STREAM: Self = bit(34);
    /// Future: send camera video.
    pub const VIDEO: Self = bit(35);
    /// Server-mute others.
    pub const MUTE_MEMBERS: Self = bit(36);
    /// Server-deafen others.
    pub const DEAFEN_MEMBERS: Self = bit(37);
    /// Move others between voice channels, or disconnect them.
    pub const MOVE_MEMBERS: Self = bit(38);
    /// List, review and resolve member reports.
    pub const MANAGE_REPORTS: Self = bit(48);
    /// Edit the admission policy and emergency lockdowns.
    pub const MANAGE_SAFETY: Self = bit(49);

    /// Every assigned bit. "All permissions" means this, never `u64::MAX`.
    pub const KNOWN: Self = {
        let mut all = 0;
        let mut i = 0;
        while i < TABLE.len() {
            all |= TABLE[i].1.bits();
            i += 1;
        }
        Self::from_bits(all)
    };

    /// The voice and media bits (32–38), which text channels do not apply.
    pub const VOICE: Self = Self::from_bits(0x7f << 32);

    /// The bits whose scope is "channel": the only ones a channel override may hold.
    pub const CHANNEL_SCOPED: Self = Self::from_bits(
        Self::VIEW_CHANNEL.bits()
            | Self::MANAGE_CHANNELS.bits()
            | Self::MANAGE_ROLES.bits()
            | Self::CREATE_INVITE.bits()
            | Self::MANAGE_WEBHOOKS.bits()
            | (0x3fff << 16) // SEND_MESSAGES (16) through PIN_MESSAGES (29)
            | Self::VOICE.bits(),
    );

    /// Every known bit that is not channel-scoped.
    pub const COMMUNITY_SCOPED: Self = Self::KNOWN.difference(Self::CHANNEL_SCOPED);

    /// Bits only the owner and administrators may grant or take away.
    pub const ADMIN_GRANTED: Self = Self::KEEP_FILES;

    /// Bits only the owner may grant or take away, and that `ADMINISTRATOR` does not imply.
    pub const OWNER_GRANTED: Self = Self::MANAGE_BOTS;
}
