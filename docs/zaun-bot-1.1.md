# zaun:bot 1.1

`zaun:bot@1.1.0` is the first additive minor of the 1.x world (ADR-0021 and ADR-0022 in
zaun-community). It adds what a moderation or utility bot still could not do. Every new item
is gated `@since(version = 1.1.0)`; nothing of 1.0.0 changes, is renamed or is removed. It
needs **zaun-host 0.10.0 (unreleased)**; a bot that imports nothing new keeps a 1.0.0 header
and still installs on zaun-host 0.9.0 ([the minimum world](host-requirements.md#13-zaunbot-110)).

Every community call is still an ordinary protocol command on the bot's own connection, so
the engine checks permissions, hierarchy, lockdowns and rate limits, and audits it, exactly as
for a member. No capability is added: each privacy boundary maps onto an existing one
(`message_content`, `members`, `presence`), so manifests, registries and `zbot inspect` are
unchanged.

## What 1.1 adds

| WIT | Protocol | Permission / grant | Limits | Docs |
|---|---|---|---|---|
| `roles.create/edit/delete/reorder` | `role.*` | `MANAGE_ROLES`, below the bot's top role, only held bits, never `MANAGE_BOTS` | 250 roles | [moderation](moderation.md#roles-roles) |
| `voice-moderation.mute/deafen/move/disconnect` | `voice.moderate` | `MUTE_MEMBERS` / `DEAFEN_MEMBERS` / `MOVE_MEMBERS`, hierarchy | — | [moderation](moderation.md#voice-moderation-voice-moderation) |
| `automod.list/create/edit/delete`; alerts as `other("automod.alert")` | `automod.rules.*` | `MANAGE_COMMUNITY`; `matched` empty without `message_content` | 10 rules | [moderation](moderation.md#automod-automod), [events](events.md#automod) |
| `audit.query` (adds `target`) | `audit.list` + `target_id` | `VIEW_AUDIT_LOG` | 1–100 | [moderation](moderation.md#the-audit-log-by-target-auditquery) |
| `invites.create/list/revoke/uses` | `invite.*` | `CREATE_INVITES`, `MANAGE_INVITES` | 1–100 a page | [moderation](moderation.md#invitations-invites) |
| `attachments.download/read` | `attachment.download` | history rules; without `message_content` only messages that concern the bot | 16 MiB whole, 4 MiB a read | [community data](community-data.md#attachment-bytes-attachments) |
| `messages.get` | `message.get` | `VIEW_CHANNEL` + `READ_MESSAGE_HISTORY` | — | [community data](community-data.md#one-message-messagesget) |
| `reactions.list/remove/clear` | `reaction.list`, `reaction.remove{member_id}`, `reaction.clear` | read; `MANAGE_MESSAGES` | 1–100 a page | [moderation](moderation.md#others-reactions-reactions) |
| `search.messages` | `message.search` | capability `message_content` | 1–25 a page | [community data](community-data.md#search-searchmessages) |
| `community-settings.get/edit` | `community.get`, `community.update` | any member / `MANAGE_COMMUNITY` | name, description, icon stay the owner's | [community data](community-data.md#the-communitys-settings-community-settings) |
| `community.search-members`, `members-with-role` | `member.list` + `query`, `role_id` | capability `members` | 1–100 | [community data](community-data.md#members-by-name-or-role-community) |
| `access.permissions-of/my-permissions` | `member.permissions` | any member; `members` for unseen members | — | [community data](community-data.md#effective-permissions-access) |
| `presences.get/list` | `presence.list` | capability `presence` | — | [presence](presence.md#reading-presence-zaunbot-11) |
| `expressions.list/create/edit/delete` | `expression.*` | `MANAGE_EXPRESSIONS` | the host's image caps | [community data](community-data.md#custom-emoji-and-stickers-expressions) |
| `storage.increment/compare-and-set/set-expiring` | runtime only | `storage_bytes` | TTL ≤ 365 days | [storage](storage-timers-http.md#counters-compare-and-set-and-expiring-keys-zaunbot-11) |
| `http.fetch-stream/read-stream/close-stream` | runtime only | `network` / `local_network` | 4 open, 1 MiB a read, 10 s wait, 256 MiB, 60 s idle | [HTTP](storage-timers-http.md#streamed-responses-zaunbot-11) |

In Rust each interface is a module of low-level calls under `zaun_bot::raw`
(`zaun_bot::raw::roles`, `zaun_bot::raw::automod`, …); in TypeScript, an object exported from
`@zaun/bot/raw` (`roles`, `voiceModeration`, `automod`, `invites`, `attachments`, `reactions`,
`search`, `communitySettings`, `access`, `presences`, `expressions`), and the new functions of
1.0 interfaces join `messages`, `community`, `audit`, `storage` and `http`. The object layer
has methods for most of them on its objects (Rust: `role.edit`, `member.voice().set_mute`,
`message.reactions()`, `ctx.community().automod()`, `.invites()`, `.emojis()`, …;
[objects](objects.md#zaunbot-11-in-the-object-layer)).

## Not in 1.1

- **Outbound WebSockets.** A bot runs one export at a time on one thread, and the host has no
  WebSocket client. A socket would need frames pushed into the bot between calls (a new
  delivery path) or a polled socket holding the bot's only thread. `fetch-stream` with
  `read-stream`'s wait covers server-sent events and long polls, which is what bots mostly
  use sockets for.
- **Relay-only attachments.** Since zaun-host 0.7.0 members' uploads stay on the file servers
  unless kept, so the host has no copy to hand a bot. 1.1 answers `UNSUPPORTED` with detail
  `relay_only`.
- **Typed new events.** The export types are frozen at 1.0: AutoMod alerts and rule changes
  arrive as `event::other` (Rust `raw`, TypeScript `raw`), decoded by the bot; the SDKs decode
  alerts for you (Rust `EventHandler::automod_action` with feature `json`).
