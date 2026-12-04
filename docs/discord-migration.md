# Coming from Discord

Zaun keeps Discord's interaction model, field names and type numbers, so most of what you know
carries over. The way a bot *runs* is different: it is a WebAssembly component inside the
community's own host, not a server you operate.

## Mapping

| Discord | Zaun |
|---|---|
| Bot application + OAuth2 invite | a signed `.zbot` package the community's owner installs |
| Bot token | none: the host gives the bot its own member key and connection |
| Gateway + intents | the manifest's `events` (groups such as `messages`, `members`, `dms`); `message_content`, `members`, `presence` and `dms` are capabilities shown to every member |
| `messageCreate`, `guildMemberAdd`, `messageReactionAdd`, … | `on_message_create`, `on_member_join`, `on_reaction_add`, … ([events](events.md)) |
| `user.send()` / DM channels | `ctx.dm(member_id, …)` with capability `dms`; the member can turn bot DMs off ([direct messages](direct-messages.md)) |
| Interactions endpoint / gateway `INTERACTION_CREATE` | `on_command`, `on_component`, `on_modal`, `on_autocomplete` |
| `POST /interactions/{id}/{token}/callback` | `ctx.reply`, `defer`, `update_message`, `show_modal`, … |
| `PATCH /webhooks/{app}/{token}/messages/@original` | `ctx.edit_original` |
| `POST /webhooks/{app}/{token}` (follow-up) | `ctx.followup` |
| `PUT /applications/{id}/commands` | return from `Bot::commands`, or `commands::set` |
| Snowflake ids | Zaun ids (base64url, 16 bytes) |
| Your own database / Redis | `storage` (granted bytes) |
| `setTimeout` / cron | `timers` |
| Any HTTP request | `http::fetch` to granted hosts only |
| Bot permissions integer in the invite | the manifest's `permissions`, granted through a managed role |

## Same numbers

Command types 1–3, option types 1–11, interaction types 2–5, callback types 4–9, component
types 1–14, 17–19, 21–23, button styles 1–5, message flags `SUPPRESS_EMBEDS` 4, `EPHEMERAL` 64,
`SUPPRESS_NOTIFICATIONS` 4096, `IS_COMPONENTS_V2` 32768. Limits match Discord's (25 options,
5 buttons per row, 40 V2 components, 3 s, 15 min).

## Deliberate differences

- **No tokens.** The bot's bound connection is the credential; only that bot can answer its
  interactions.
- **No `allowed_mentions`.** Zaun messages name their mentions explicitly (`mentions`); nothing
  is parsed from text.
- **Pictures are attachments, never URLs**: embed images, thumbnails, media galleries and files
  name attachments of the same message. Link buttons take `https://` only and open after the
  reader confirms.
- **Not available:** premium buttons and SKUs, entitlements, activities and entry-point
  commands, polls, webhooks (reserved), stickers, custom emoji in components (Unicode only).
- **The 3-second clock starts when the host receives the interaction.** An in-process bot is far
  inside it, and the runtime defers at 2.5 s for you.
- **One handler at a time** per bot instance; state in fields can vanish on restart.
- **Owner-only installs**: no "Add App" for members; transparency is enforced by the host.
