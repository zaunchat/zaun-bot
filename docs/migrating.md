# Migrating a bot

A Zaun bot is not a service you run somewhere and connect to a chat platform. It is a
WebAssembly component that the community's own host runs, in a sandbox, with only what the
owner granted. If your bot runs as a server today, most of its interaction code carries over;
the way it starts, connects and stores data changes.

## What replaces what

| A bot you host yourself | A Zaun bot |
|---|---|
| An application you register and invite with a link | a signed `.zbot` package the community's owner installs |
| A token the bot logs in with | none: the host gives the bot its own member key and connection |
| A long-lived connection with chosen event categories | the manifest's `events` (groups such as `messages`, `members`, `dms`); `message_content`, `members`, `presence` and `dms` are capabilities shown to every member |
| Registering commands over HTTP | return them from `EventHandler::commands` (Rust) or `client.commands.add(..)` (TypeScript); the host registers them at start |
| Answering interactions over HTTP with a per-interaction token | `cmd.reply`, `defer`, `update`, `show_modal`, `edit_reply`, `follow_up` (Rust); `reply`, `deferReply`, `update`, `showModal`, `editReply`, `followUp` (TypeScript) |
| Numeric ids | Zaun ids (base64url, 16 bytes) |
| Your own database | `storage` (granted bytes): Rust `kv::Store`, TypeScript `client.storage` |
| Your own scheduler | `timers`: Rust `Scheduler`, TypeScript `client.timers` and the `timer` event |
| Any HTTP request | `raw::http::fetch` / `client.http.fetch`, to granted hosts only |
| A permissions integer in the invite | the manifest's `permissions`, granted through a managed role |

## The SDKs

Both SDKs have the same shape: events that carry objects, objects that act on their own,
managers for the community's collections, and builders. See [the object layer](objects.md)
for every name in both languages.

- **Rust**: `impl EventHandler for MyBot` and `export_bot!(MyBot)`. There is no client to
  build and no token: the host starts the bot. Handlers are synchronous
  (`fn message_create(&mut self, ctx: &Context, msg: Message) -> Result`); every call has
  finished when it returns. Builders: `CreateMessage` / `CreateReply`, `CreateEmbed`,
  `CreateButton`, `CreateActionRow`, `CreateSelectMenu`, `CreateModal`, `CreateInputText`,
  `CreateCommand`, `CreateCommandOption`. Routes with guards and cooldowns:
  `framework::Router` ([SDK helpers](sdk-helpers.md)).
- **TypeScript**: `const client = new Client()` and `export default client`. There is no
  `login`: the host starts the bot. Events: `client.on('messageCreate', …)`,
  `'guildMemberAdd'`, `'interactionCreate'`, …; routes: `client.commands.add(..)`,
  `client.components.add(..)`, `client.modals.add(..)`. Builders: `SlashCommandBuilder`,
  `EmbedBuilder`, `ButtonBuilder`, `ActionRowBuilder`, the select menu builders,
  `ModalBuilder`, `LabelBuilder`, `TextInputBuilder`, and the layout builders
  (`ContainerBuilder`, `SectionBuilder`, `TextDisplayBuilder`, …).

## Type numbers

Command types 1–3, option types 1–11, interaction types 2–5, callback types 4–9, component
types 1–14, 17–19, 21–23, button styles 1–5, message flags `SUPPRESS_EMBEDS` 4, `EPHEMERAL` 64,
`SUPPRESS_NOTIFICATIONS` 4096, `IS_COMPONENTS_V2` 32768 (specification §8.13–§8.14). Limits:
25 options, 5 buttons per row, 40 V2 components, 3 s to answer, 15 min for follow-ups
([limits](limits.md)).

## On purpose

- **No tokens.** The bot's bound connection is the credential; only that bot can answer its
  interactions.
- **Explicit mentions.** Messages name their mentions (`mentions`); the host reads nothing from
  text. The SDKs can derive the list from text the bot wrote (opt-in); see
  [mentions](mentions.md).
- **Pictures are attachments, never URLs**: embed images, thumbnails, media galleries and files
  name attachments of the same message. Link buttons take `https://` only and open after the
  reader confirms.
- **Not available:** premium buttons and SKUs, entitlements, activities and entry-point
  commands, polls, webhooks (reserved), custom emoji in components (Unicode only).
- **The 3-second clock starts when the host receives the interaction.** An in-process bot is far
  inside it, and the runtime defers at 2.5 s for you.
- **One handler at a time** per bot instance; state in fields can vanish on restart.
- **Owner-only installs**: members cannot add bots; transparency is enforced by the host.
