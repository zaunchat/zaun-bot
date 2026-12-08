//! Permission bit names (Zaun permissions.md §1.1) and their plain-words meaning.

/// `(bit, NAME, what it lets a bot do)`.
pub const BITS: &[(u32, &str, &str)] = &[
    (0, "VIEW_CHANNEL", "see channels and their live messages"),
    (1, "MANAGE_CHANNELS", "create, edit and delete channels"),
    (
        2,
        "MANAGE_ROLES",
        "create, edit and assign roles below its own",
    ),
    (3, "MANAGE_COMMUNITY", "edit community settings"),
    (4, "VIEW_AUDIT_LOG", "read the audit log"),
    (5, "CREATE_INVITE", "create invitations"),
    (6, "MANAGE_INVITES", "list and revoke every invitation"),
    (7, "KICK_MEMBERS", "kick members"),
    (8, "BAN_MEMBERS", "ban and unban members"),
    (9, "TIMEOUT_MEMBERS", "time members out"),
    (12, "ADMINISTRATOR", "do everything (administrator)"),
    (13, "CHANGE_NICKNAME", "change its own nickname"),
    (14, "MANAGE_NICKNAMES", "change other members' nicknames"),
    (
        15,
        "APPROVE_MEMBERS",
        "approve or reject membership requests",
    ),
    (16, "SEND_MESSAGES", "post messages"),
    (17, "READ_MESSAGE_HISTORY", "read message history"),
    (18, "MANAGE_MESSAGES", "delete other members' messages"),
    (19, "ATTACH_FILES", "attach files"),
    (20, "EMBED_LINKS", "post embeds and links"),
    (21, "ADD_REACTIONS", "add reactions"),
    (22, "MENTION_EVERYONE", "notify @everyone and roles"),
    (26, "BYPASS_SLOWMODE", "ignore slowmode"),
    (27, "USE_APPLICATION_COMMANDS", "use other bots' commands"),
    (29, "PIN_MESSAGES", "pin and unpin messages"),
    (32, "CONNECT", "join voice channels"),
    (33, "SPEAK", "speak (play audio) in voice channels"),
    (34, "STREAM", "share a screen"),
    (35, "VIDEO", "send video"),
    (36, "MUTE_MEMBERS", "server-mute others in voice"),
    (37, "DEAFEN_MEMBERS", "server-deafen others in voice"),
    (38, "MOVE_MEMBERS", "move others between voice channels"),
    (48, "MANAGE_REPORTS", "read and resolve reports"),
    (49, "MANAGE_SAFETY", "change admission policy and lockdowns"),
];

/// The bits named in `names`, as the manifest's decimal string.
pub fn encode(names: &[String]) -> Result<u64, String> {
    names.iter().try_fold(0u64, |acc, name| {
        let (bit, _, _) = BITS
            .iter()
            .find(|(_, n, _)| n.eq_ignore_ascii_case(name))
            .ok_or_else(|| format!("unknown permission `{name}`"))?;
        Ok(acc | (1u64 << bit))
    })
}

/// The plain-words list of what `bits` grants; unknown bits are reported as such.
pub fn describe(bits: u64) -> Vec<String> {
    let mut out: Vec<String> = BITS
        .iter()
        .filter(|(bit, _, _)| bits & (1u64 << bit) != 0)
        .map(|(_, name, words)| format!("{words} ({name})"))
        .collect();
    let known = BITS
        .iter()
        .fold(0u64, |acc, (bit, _, _)| acc | (1u64 << bit));
    if bits & !known != 0 {
        out.push(format!("unknown permission bits {:#x}", bits & !known));
    }
    out
}
