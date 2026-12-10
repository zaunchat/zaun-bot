//! `Permissions` against the protocol's bit table (zaun-community-protocol `bits.rs`,
//! permissions.md §1.1).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use zaun_bot::Permissions as P;
use zaun_bot::types::Role;

/// The protocol's table, copied from `zaun-community-protocol::bits` (bit, name, scope).
const PROTOCOL: &[(u32, &str, bool)] = &[
    (0, "VIEW_CHANNEL", true),
    (1, "MANAGE_CHANNELS", true),
    (2, "MANAGE_ROLES", true),
    (3, "MANAGE_COMMUNITY", false),
    (4, "VIEW_AUDIT_LOG", false),
    (5, "CREATE_INVITE", true),
    (6, "MANAGE_INVITES", false),
    (7, "KICK_MEMBERS", false),
    (8, "BAN_MEMBERS", false),
    (9, "TIMEOUT_MEMBERS", false),
    (10, "MANAGE_WEBHOOKS", true),
    (11, "MANAGE_EMOJIS", false),
    (12, "ADMINISTRATOR", false),
    (13, "CHANGE_NICKNAME", false),
    (14, "MANAGE_NICKNAMES", false),
    (15, "APPROVE_MEMBERS", false),
    (16, "SEND_MESSAGES", true),
    (17, "READ_MESSAGE_HISTORY", true),
    (18, "MANAGE_MESSAGES", true),
    (19, "ATTACH_FILES", true),
    (20, "EMBED_LINKS", true),
    (21, "ADD_REACTIONS", true),
    (22, "MENTION_EVERYONE", true),
    (23, "CREATE_THREADS", true),
    (24, "MANAGE_THREADS", true),
    (25, "SEND_MESSAGES_IN_THREADS", true),
    (26, "BYPASS_SLOWMODE", true),
    (27, "USE_APPLICATION_COMMANDS", true),
    (28, "KEEP_FILES", true),
    (29, "PIN_MESSAGES", true),
    (30, "MANAGE_BOTS", false),
    (32, "CONNECT", true),
    (33, "SPEAK", true),
    (34, "STREAM", true),
    (35, "VIDEO", true),
    (36, "MUTE_MEMBERS", true),
    (37, "DEAFEN_MEMBERS", true),
    (38, "MOVE_MEMBERS", true),
    (48, "MANAGE_REPORTS", false),
    (49, "MANAGE_SAFETY", false),
];

#[test]
fn every_protocol_bit_has_its_name_and_position() {
    let mut known = 0u64;
    let mut channel = 0u64;
    for (bit, name, is_channel) in PROTOCOL {
        let p = P::from_name(name).unwrap_or_else(|| panic!("{name} is missing"));
        assert_eq!(p.bits(), 1 << bit, "{name}");
        assert_eq!(p.to_string(), *name);
        assert_eq!(name.parse::<P>(), Ok(p));
        known |= 1 << bit;
        if *is_channel {
            channel |= 1 << bit;
        }
    }
    assert_eq!(P::KNOWN.bits(), known);
    assert_eq!(P::KNOWN.names().len(), PROTOCOL.len());
    assert_eq!(P::CHANNEL_SCOPED.bits(), channel);
    assert_eq!(P::COMMUNITY_SCOPED.bits(), known & !channel);
    assert_eq!(
        P::VOICE,
        P::CONNECT
            | P::SPEAK
            | P::STREAM
            | P::VIDEO
            | P::MUTE_MEMBERS
            | P::DEAFEN_MEMBERS
            | P::MOVE_MEMBERS
    );
}

#[test]
fn set_operations() {
    let mut p = P::SEND_MESSAGES | P::EMBED_LINKS;
    assert!(p.contains(P::SEND_MESSAGES));
    assert!(!p.contains(P::SEND_MESSAGES | P::BAN_MEMBERS));
    assert!(p.intersects(P::BAN_MEMBERS | P::EMBED_LINKS));
    assert_eq!(p.missing(P::SEND_MESSAGES | P::BAN_MEMBERS), P::BAN_MEMBERS);
    p.insert(P::PIN_MESSAGES);
    p -= P::EMBED_LINKS;
    assert_eq!(p, P::SEND_MESSAGES | P::PIN_MESSAGES);
    assert_eq!(!P::KNOWN, P::NONE);
    assert!(!(!p).intersects(p));
    assert_eq!(u64::from(p), (1 << 16) | (1 << 29));
}

#[test]
fn text_forms_round_trip_and_unknown_bits_survive() {
    let p = P::MANAGE_MESSAGES | P::BAN_MEMBERS;
    assert_eq!(p.to_string(), "BAN_MEMBERS | MANAGE_MESSAGES");
    assert_eq!(format!("{p:#}"), "262400");
    assert_eq!("262400".parse::<P>(), Ok(p));
    assert_eq!("0x40100".parse::<P>(), Ok(p));
    assert_eq!("ban members, manage-messages".parse::<P>(), Ok(p));
    assert_eq!(p.to_string().parse::<P>(), Ok(p));
    assert_eq!("".parse::<P>(), Ok(P::NONE));
    assert_eq!(P::NONE.to_string(), "NONE");
    assert!("MANAGE_EVERYTHING".parse::<P>().is_err());
    let future = P::from_bits(1 << 63 | 1);
    assert_eq!(future.to_string(), "VIEW_CHANNEL | 0x8000000000000000");
    assert_eq!(future.to_string().parse::<P>(), Ok(future));
    assert_eq!(future.known(), P::VIEW_CHANNEL);
    assert_eq!(p.describe(), "Ban Members, Manage Messages");
}

fn role(id: &str, bits: P, position: u32) -> Role {
    Role {
        role_id: id.to_owned(),
        name: id.to_owned(),
        color: None,
        position,
        permissions: bits.bits(),
        managed_by: None,
    }
}

#[test]
fn from_roles_follows_the_base_algorithm() {
    let roles = [
        role(
            zaun_bot::permissions::EVERYONE_ROLE_ID,
            P::VIEW_CHANNEL | P::SEND_MESSAGES,
            0,
        ),
        role("mods", P::MANAGE_MESSAGES, 2),
        role("admins", P::ADMINISTRATOR, 3),
        role("bots", P::MANAGE_BOTS, 1),
    ];
    let ids = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        P::from_roles(&[], &roles),
        P::VIEW_CHANNEL | P::SEND_MESSAGES
    );
    assert_eq!(
        P::from_roles(&ids(&["mods"]), &roles),
        P::VIEW_CHANNEL | P::SEND_MESSAGES | P::MANAGE_MESSAGES
    );
    let admin = P::from_roles(&ids(&["admins"]), &roles);
    assert_eq!(
        admin,
        P::KNOWN - P::MANAGE_BOTS,
        "ADMINISTRATOR does not imply MANAGE_BOTS"
    );
    assert_eq!(P::from_roles(&ids(&["admins", "bots"]), &roles), P::KNOWN);
    assert_eq!(
        zaun_bot::permissions::top_position(&ids(&["mods", "bots"]), &roles),
        2
    );
    assert!(zaun_bot::permissions::outranks(
        &ids(&["admins"]),
        &ids(&["mods"]),
        &roles
    ));
    assert!(!zaun_bot::permissions::outranks(
        &ids(&["mods"]),
        &ids(&["mods"]),
        &roles
    ));
}
