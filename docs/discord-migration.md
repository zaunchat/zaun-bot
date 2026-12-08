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
| `messageCreate`, `guildMemberAdd`, `messageReactionAdd`, … | Rust `on_message_create`, `on_member_join`, `on_reaction_add`, …; TS `bot.on('messageCreate', …)`, `'memberAdd'`, `'messageReactionAdd'`, … ([events](events.md)) |
| `member.voice.channelId` | Rust `member.voice_channel`, TS `member.voiceChannelId` (always set for an interaction's invoker in voice) |
| `user.send()` / DM channels | `member.send(…)` in both (Rust `ctx.member.send(..)`, TS `interaction.member.send(…)`), with capability `dms`; the member can turn bot DMs off ([direct messages](direct-messages.md)) |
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

## discord.js → `@zaun/bot`

Most discord.js interaction code ports by changing the import and the entry point.

| discord.js | `@zaun/bot` |
|---|---|
| `new Client({ intents })` + `client.login(token)` | `const bot = new Bot()` and `export const { init, onConfigChange, onEvent, onInteraction, onAutocomplete, onTimer, onVoiceEvent, onReview } = bot.exports()`; intents are the manifest's `events` |
| `client.on('ready')` | `bot.on('ready')` (the instance started) |
| `client.on('interactionCreate', …)` | the same, or `bot.command(..)`, `bot.component(..)`, `bot.modal(..)` |
| `REST.put(Routes.applicationCommands(..), { body })` | `bot.command(builder, execute)`; the host registers them at start (`setCommands(..)` at run time) |
| `SlashCommandBuilder`, `ContextMenuCommandBuilder`, option builders | same names and methods |
| `EmbedBuilder` | same, but `setImage`/`setThumbnail`/icons take **attachment ids** (`bot.messages.upload`), never URLs |
| `ButtonBuilder`, `ButtonStyle`, `ActionRowBuilder`, select menu builders | same names |
| `ContainerBuilder`, `SectionBuilder`, `TextDisplayBuilder`, `SeparatorBuilder`, `MediaGalleryBuilder`, `ThumbnailBuilder`, `FileBuilder` | same names; Components V2 is switched on for you when you use them |
| `ModalBuilder` + `TextInputBuilder` in `ActionRowBuilder`s | `ModalBuilder` + `LabelBuilder` (or `.addTextInput(label, input)`), like Discord's newer modals; plus `RadioGroupBuilder`, `CheckboxGroupBuilder`, `CheckboxBuilder`, `FileUploadBuilder` |
| `interaction.reply({ content, embeds, components, ephemeral })` | same (`ephemeral: true`, not `flags`) |
| `deferReply`, `editReply`, `deleteReply`, `followUp`, `showModal`, `update`, `deferUpdate` | same |
| `interaction.options.getString/getInteger/getUser/getSubcommand/getFocused` | same (`getUser` returns the Zaun member) |
| `interaction.fields.getTextInputValue` | same, plus `getStringSelectValues`, `getRadioValue`, `getCheckbox`, `getUploadedFiles` |
| `autocomplete: interaction.respond(choices)` | same; call it before the first `await` |
| `PermissionFlagsBits.ManageMessages` | same object with Zaun's bits (`TimeoutMembers` for `ModerateMembers`) |
| `interaction.user.id` | `interaction.userId` (`interaction.member.memberId`) |
| `channel.send(..)`, `message.react(..)` | `bot.messages.send(channelId, ..)`, `bot.messages.react(channelId, messageId, emoji)` |
| `allowedMentions` | `mentions: { members, roles, everyone }` (explicit; `mentionsFromContent: true` to read `<@id>` from text the bot wrote) |
| `userMention(id)`, `roleMention(id)`, `${member}` | same names; `` `${member}` `` is `<@member_id>` |
| `message.mentions.users.has(id)`, `message.mentions.has(member)` | `message.mentions.hasMember(id)`, `message.mentions.includes(memberId, roleIds)`, `ctx.mentionsMe(message)` |
| `client.on('messageCreate')`, `guildMemberAdd`, `guildMemberRemove` | `messageCreate`, `memberAdd`, `memberRemove` (subscribe in the manifest's `events`) |
| `messageUpdate(old, new)`, `guildBanAdd`, `guildBanRemove`, `voiceStateUpdate`, `inviteCreate` | `messageUpdate` (`message.before` is the old text), `memberBan`, `memberUnban`, `voiceStateUpdate`, `inviteCreate` / `inviteUse` |
| `guild.members.ban(id, { reason, deleteMessageSeconds })`, `member.ban(..)`, `guild.bans.remove(id)` | `bot.community.ban(id, { reason, deleteMessageSeconds })`, `member.ban(..)`, `bot.community.unban(id, reason)` |
| `channel.bulkDelete(ids)`, `guild.fetchAuditLogs({ type, user, before, limit })` | `bot.messages.bulkDelete(channelId, ids)` (and `purge`), `bot.audit.list({ action, actor, before, limit })` |
| `message.pin()`, `message.unpin()`, `channel.messages.fetchPins()` | `message.pin()`, `message.unpin()`, `bot.messages.pins(channelId, { before, limit })` (`PIN_MESSAGES`, ≤ 250 per channel) |
| `setTimeout` | `bot.timers.after(ms, tag)` + `bot.on('timer')` |
| `fetch` | `bot.http.fetch(url)` to granted hosts |
| a database | `bot.storage.getJSON/setJSON` (granted bytes) |

## Same numbers

Command types 1–3, option types 1–11, interaction types 2–5, callback types 4–9, component
types 1–14, 17–19, 21–23, button styles 1–5, message flags `SUPPRESS_EMBEDS` 4, `EPHEMERAL` 64,
`SUPPRESS_NOTIFICATIONS` 4096, `IS_COMPONENTS_V2` 32768. Limits match Discord's (25 options,
5 buttons per row, 40 V2 components, 3 s, 15 min).

## Deliberate differences

- **No tokens.** The bot's bound connection is the credential; only that bot can answer its
  interactions.
- **No `allowed_mentions`.** Zaun messages name their mentions explicitly (`mentions`); the host
  reads nothing from text. The SDKs can derive the list from text the bot wrote (opt-in); see
  [mentions](mentions.md).
- **Pictures are attachments, never URLs**: embed images, thumbnails, media galleries and files
  name attachments of the same message. Link buttons take `https://` only and open after the
  reader confirms.
- **Not available:** premium buttons and SKUs, entitlements, activities and entry-point
  commands, polls, webhooks (reserved), stickers, custom emoji in components (Unicode only).
- **The 3-second clock starts when the host receives the interaction.** An in-process bot is far
  inside it, and the runtime defers at 2.5 s for you.
- **One handler at a time** per bot instance; state in fields can vanish on restart.
- **Owner-only installs**: no "Add App" for members; transparency is enforced by the host.
