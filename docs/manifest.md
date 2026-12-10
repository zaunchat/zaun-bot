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
review = false                     # read posts and edits before anyone, allow/block/flag (see review.md)
storage_bytes = 1048576            # private key-value storage (≤ 1 GiB)
network = ["api.open-meteo.com"]   # HTTPS hosts; "*.example.org" allowed as a leading label
local_network = ["127.0.0.1:8787"] # exact host:port next to the host; http allowed (operator-only)

[limits]                           # requests; the host may lower them
memory_bytes = 33554432
cpu_ms = 200

[config.units]                     # settings the owner sets; see "Configuration" below
description = "metric or imperial"
default = "metric"

[config.api_key]
description = "Your weather service key"
secret = true                      # never shown; cannot have a default
```

## Permission names

`VIEW_CHANNEL`, `MANAGE_CHANNELS`, `MANAGE_ROLES`, `MANAGE_COMMUNITY`, `VIEW_AUDIT_LOG`,
`CREATE_INVITE`, `MANAGE_INVITES`, `KICK_MEMBERS`, `BAN_MEMBERS`, `TIMEOUT_MEMBERS`,
`ADMINISTRATOR`, `CHANGE_NICKNAME`, `MANAGE_NICKNAMES`, `APPROVE_MEMBERS`, `SEND_MESSAGES`,
`READ_MESSAGE_HISTORY`, `MANAGE_MESSAGES`, `ATTACH_FILES`, `EMBED_LINKS`, `ADD_REACTIONS`,
`MENTION_EVERYONE`, `BYPASS_SLOWMODE`, `USE_APPLICATION_COMMANDS`, `PIN_MESSAGES`,
`MANAGE_REPORTS`, `MANAGE_SAFETY`.

`PIN_MESSAGES` (pin and unpin, `zaun:bot@0.6.0`) is its own bit: holding
`MANAGE_MESSAGES` does not let a bot pin.

Ask for the least you need. Owners see the request in plain words (`zbot inspect` shows the same
text), and a request for `ADMINISTRATOR` or `message_content` is a good reason to refuse a bot.

A bot granted `message_content` that keeps what it reads takes on a duty: it drops a message's
content when the message is deleted, and keeps nothing past the channel's `retention`. The host
always sends it the deletions for this, retention's included ([events](events.md#asking-for-events)).

Answering an interaction does not need `SEND_MESSAGES`. Posting on its own
(`messages.send`: `ctx.send`, `channel.send`, `message.reply`) does.

## `local_network`: a server next to the host

`network` reaches public HTTPS hosts only: the host refuses loopback, private and link-local
addresses, so a bot cannot probe the host's own network. A bot that needs a helper running
beside the host (a media resolver on `127.0.0.1:8787`, a speech service in the next container)
asks for its exact address:

```toml
[capabilities]
local_network = ["127.0.0.1:8787"]   # host:port; localhost, an IP ([::1] for IPv6) or a name
```

- Each entry is `host:port` exactly: no scheme, path or wildcard; at most 8. `zbot pack` refuses
  anything else.
- Requests to these addresses may use `http://` as well as `https://`, for `http.fetch` and
  `voice` `play_url` alike. The SDKs pass URLs through unchanged; the host checks them.
- **It is a request the host may refuse.** Only the operator can allow it: the address must be
  in the operator's ceiling (`zaun-host.toml`), which the community owner cannot widen. Most
  hosts allow none, and a bot should work without it, or say clearly what it is missing.
- `zbot inspect` and the bot card show it in plain words: "may reach a server on the host's own
  machine (127.0.0.1:8787)".

## Configuration (`[config]`)

Settings a bot reads at run time: a server address, an API key, a default volume. Each key
under `[config]` has:

| Field | Meaning |
|---|---|
| `description` | what it is for, shown to the owner (1–200 characters) |
| `default` | the value until the owner sets one (≤ 4 KiB). It is part of the signed, public manifest |
| `secret` | `true` for tokens and passwords: hosts never show or log the value. A secret cannot have a default |

Keys are 1–64 of `a-z`, `0-9` and `_`, starting with a letter; at most 32. `zbot inspect`
lists them ("Settings the owner sets"), with secrets marked.

**Who sets the values.** Only whoever controls the host, like installing: the operator on the
host's command line and the community owner from their client's bot settings. The bot never
sets its own configuration, and members never see secret values. The host side is specified
in [host-requirements.md](host-requirements.md#2-bot-configuration); hosts that predate it
start every bot with the defaults only.

**Reading it.** The bot gets every value (the owner's, or else the default; keys with neither
are absent) when it starts, and again whenever the owner changes one. It is not restarted.

```ts
const server = client.config.get('media_server');                      // from `init` on
client.on('config', (config) => client.log.info('now', config.get('media_server')));
```

```rust
impl EventHandler for Music {
    fn start(&mut self, _: &Context, config: &Config) -> Result {
        self.media = config.get("media_server").map(str::to_owned);
        Ok(())
    }
    fn config_update(&mut self, ctx: &Context, config: &Config) -> Result {
        self.start(ctx, config) // the owner changed a value
    }
}
```

## Updates and grants

If a new version asks for nothing beyond the current grants, it replaces the running one. If it
asks for more, the bot stays on its version and becomes `pending_approval` until the owner grants
the new request.
