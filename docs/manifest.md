# The manifest (`zaun-bot.toml`)

`zbot pack` turns `zaun-bot.toml` into the JSON manifest inside the package (Zaun specification
§8.13). Unknown keys in the TOML are refused, so a typo cannot silently drop a request.

```toml
app_id = "org.example.weather"     # lowercase reverse-DNS, 3-64 bytes; one install per community
version = "1.2.0"                  # MAJOR.MINOR.PATCH[-pre]; updates must increase it
name = "Weather"                   # the bot member's display name, 1-32
description = "Forecasts on demand."   # ≤ 400
permissions = ["VIEW_CHANNEL", "SEND_MESSAGES", "EMBED_LINKS"]   # names from permissions.md
events = ["messages", "members"]   # event types or groups, or "*" (default: only interactions); see events.md
update_url = "https://example.org/weather/"   # optional, https only

[capabilities]
message_content = false            # read every message (privileged; shown to all members)
members = false                    # list members
presence = false                   # online status
timers = true                      # schedule timers
attachments = false                # upload files
voice = false                      # join voice channels and play audio (CONNECT, SPEAK too)
dms = false                        # direct messages with members (see direct-messages.md)
storage_bytes = 1048576            # private key-value storage (≤ 1 GiB)
network = ["api.open-meteo.com"]   # HTTPS hosts; "*.example.org" allowed as a leading label

[limits]                           # requests; the host may lower them
memory_bytes = 33554432
cpu_ms = 200
```

## Permission names

`VIEW_CHANNEL`, `MANAGE_CHANNELS`, `MANAGE_ROLES`, `MANAGE_COMMUNITY`, `VIEW_AUDIT_LOG`,
`CREATE_INVITE`, `MANAGE_INVITES`, `KICK_MEMBERS`, `BAN_MEMBERS`, `TIMEOUT_MEMBERS`,
`ADMINISTRATOR`, `CHANGE_NICKNAME`, `MANAGE_NICKNAMES`, `APPROVE_MEMBERS`, `SEND_MESSAGES`,
`READ_MESSAGE_HISTORY`, `MANAGE_MESSAGES`, `ATTACH_FILES`, `EMBED_LINKS`, `ADD_REACTIONS`,
`MENTION_EVERYONE`, `BYPASS_SLOWMODE`, `USE_APPLICATION_COMMANDS`, `MANAGE_REPORTS`,
`MANAGE_SAFETY`.

Ask for the least you need. Owners see the request in plain words (`zbot inspect` shows the same
text), and a request for `ADMINISTRATOR` or `message_content` is a good reason to refuse a bot.

Answering an interaction does not need `SEND_MESSAGES`, as on Discord. Posting on its own
(`messages.send`) does.

## Updates and grants

If a new version asks for nothing beyond the current grants, it replaces the running one. If it
asks for more, the bot stays on its version and becomes `pending_approval` until the owner grants
the new request.
