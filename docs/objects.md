# The object layer

Both SDKs let a bot act on what it holds. A message replies to itself, a member gives itself a
role, a channel renames itself. In TypeScript this layer is a `Client` whose events carry
objects, with managers that keep a small cache. In Rust it is methods on the records handlers
already receive, plus a `Community` handle, a `Cache` and `on_interaction_create`.

```ts
import { Client, PermissionFlagsBits, SlashCommandBuilder } from '@zaun/bot';

const client = new Client();

client.on('messageCreate', async (message) => {
  if (message.content === '!ping') await message.reply('pong');
});

client.commands.add(
  new SlashCommandBuilder().setName('kick').setDescription('Kick a member')
    .addUserOption((o) => o.setName('user').setDescription('Who').setRequired(true))
    .setDefaultMemberPermissions(PermissionFlagsBits.KickMembers),
  async (interaction) => {
    const member = interaction.options.getMember('user');
    await member?.kick('bye');
    await interaction.reply({ content: 'done', ephemeral: true });
  },
);

client.on('interactionCreate', async (i) => {
  if (i.isButton() && i.customId === 'x') await i.update({ content: 'clicked' });
});

client.on('guildMemberAdd', (member) => member.roles.add(newcomerRoleId));

export default client;
```

The lower layers are unchanged: the raw bindings, the typed wrappers (`messages`, `community`,
…), and the `Bot` framework with its routes and guards ([SDK helpers](sdk-helpers.md)). Use
whichever fits; they can be mixed in one bot.

## The entry point

There is no `login`. The host starts the bot and gives it its connection. A TypeScript bot
exports the client:

```ts
export default client;                                   // zbot build takes the world functions from it
export const { init, onEvent, … } = client.exports();    // or name them, as before
```

`zbot build` accepts either form, for a `Client` or a `Bot`.

## Every call is a promise, and it has already run

A bot's host calls are synchronous. The component model gives the JavaScript engine no async
imports. The object layer still returns a `Promise` from every call, so `await`, `.then`,
`.catch` and `Promise.all` work. Each promise is settled by the time the method returns:

- The host call happens before the method returns. `message.pin()` without `await` has pinned.
- An `await` on it, and every `.then` after it, finishes inside the same call from the host.
  This was checked in a real component (`sdk/js/test/component.test.mjs`).
- A refusal rejects with `ZaunAPIError` (`code`, `detail`, `retryAfterMs`, and `method`, such as
  `messages.send`). It is a `ZaunError`, so code that catches those keeps working. Await the
  call or `.catch` it, or the rejection goes unhandled.
- Timers in JavaScript (`setTimeout`) never fire between calls. Use `client.timers` and the
  `timer` event.
- An autocomplete handler must call `respond` before it waits on anything that is not a host
  call. The choices go back when the handler returns.

A handler that throws or rejects is reported to `error` listeners and the log. The invoker gets
an ephemeral answer, or a follow-up if the interaction was already answered. A `UserError` shows
its own words, and a host refusal shows a sentence. Anything else shows "Something went wrong."

## The objects (TypeScript)

| Object | What it has | What it does |
|---|---|---|
| `Client` | `user`, `community` (also `guild`), `channels`, `users`, `commands`, `voice`, `storage`, `timers`, `http`, `log`, `config` | `on`/`once`/`off`, `commands.add(..)`, `onReview(..)`, `exports()` |
| `ClientUser` | the bot's member id, `botId`, `communityId` | `setPresence`, `setActivity`, `setStatus`, `setCustomStatus` |
| `Community` (`Guild`) | `id`, `members`, `channels`, `roles`, `bans`, `voiceStates`, `presences`, `systemChannel` | `fetchAuditLogs({ type, user, before, limit })` |
| `GuildMember` | `id`, `user`, `displayName`, `roles`, `voice`, `permissions`, `joinedAt`, `customStatus` | `send`, `kick`, `ban`, `timeout(ms)`, `disableCommunicationUntil`, `setNickname`, `roles.add/remove/set`, `fetch` |
| `User` | `id`, `username`, `bot`, `member` | `send`, `createDM`, `fetch` |
| `Role` | `id`, `name`, `color`, `hexColor`, `position`, `permissions`, `managed`, `members` | `comparePositionTo`, `fetch` |
| `TextChannel`, `AnnouncementChannel` | `id`, `name`, `topic`, `parent`, `messages`, `permissionOverwrites` | `send`, `bulkDelete`, `setName`, `setTopic`, `setParent`, `setRateLimitPerUser`, `setLocked`, `lockPermissions`, `edit`, `delete` |
| `VoiceChannel` | `members` (from voice events) | `join` (the bot's stay; then `client.voice.play(..)`), and what every channel does |
| `CategoryChannel` | `children` | as every channel |
| `DMChannel` | `recipient`, `messages` | `send`, `delete` (closes it) |
| `Message` | `id`, `content`, `author`, `member`, `channel`, `attachments`, `embeds`, `mentions`, `reference`, `createdAt`, `editedAt` | `reply`, `edit`, `delete`, `react`, `pin`, `unpin`, `mentionsMe` |
| interactions | `ChatInputCommandInteraction`, `UserContextMenuCommandInteraction`, `MessageContextMenuCommandInteraction`, `ButtonInteraction`, `StringSelectMenuInteraction` (and the user, role, mentionable and channel selects), `ModalSubmitInteraction`, `AutocompleteInteraction` | `reply`, `deferReply`, `editReply`, `deleteReply`, `followUp`, `showModal`, `update`, `deferUpdate`, `respond`; `options.getString/getInteger/getUser/getMember/getChannel/getRole/getAttachment/getSubcommand/getFocused`; `fields.getTextInputValue/...` |

Builders are the ones the SDK already had: `SlashCommandBuilder` (with sub-commands),
`ContextMenuCommandBuilder`, `EmbedBuilder`, `ButtonBuilder`, `ActionRowBuilder`,
`StringSelectMenuBuilder`, `ModalBuilder`, `TextInputBuilder` and the layout builders.
`Collection` is a `Map` with `find`, `filter`, `map`, `first`, `partition`, `sort`, ….
`PermissionFlagsBits` and `Permissions` (also `PermissionsBitField`) name the bits.
`userMention`, `roleMention`, `channelMention` and `time(date, style)` format text.

Message options take `flags` (`MessageFlags.Ephemeral`, `SuppressNotifications`, …),
`allowedMentions` and `files` too. `files` uploads each one first, which needs the
`attachments` capability.

## Events (TypeScript)

| `client.on(..)` | Arguments | Group |
|---|---|---|
| `ready` (also `clientReady`) | `client` | always first |
| `messageCreate`, `messageUpdate`, `messageDelete`, `messageDeleteBulk` | `message`; `(old, new)`; `message`; `(messages, channel)` | `messages` |
| `messageReactionAdd`, `messageReactionRemove` | `(reaction, user)` | `reactions` |
| `guildMemberAdd`, `guildMemberUpdate`, `guildMemberRemove` | `member`; `(old, new)` for names, roles and timeouts; `member` | `members` |
| `guildBanAdd`, `guildBanRemove` | `ban` | `members` |
| `guildDelete` | `(community, reason)`: the bot itself was removed | `members` |
| `channelCreate`, `channelUpdate`, `channelDelete` | `channel`; `(old, new)`; `channel` | `channels` |
| `roleCreate`, `roleUpdate`, `roleDelete` | `role`; `(old, new)`; `role` | `roles` |
| `typingStart` | `typing`, once per member typing | `typing` |
| `presenceUpdate` | `(old, new)` | `presence` |
| `guildUpdate` | `(old settings, community)` | `community` |
| `voiceStateUpdate` | `(old, new)` | `voice` |
| `inviteCreate`, `inviteUse` | `invite`; `(invite, user)` | `invites` |
| `dmCreate`, `dmDelete`, `commandsUpdate`, `raw` | the channel; the bot id; `{ kind, json }` | `dms`, `commands`, any |
| `interactionCreate` | `interaction`, after its command's handler | — |
| `init`, `config`, `timer`, `trackStart`, `trackEnd`, `queueEnd`, `audioLow`, … | as on `Bot` | — |

An "old" object is the cached copy from before the change. When the bot had none, it is a
partial one with only the id and what the event says. For example, `old.content` of an edit is
the text before it, when the bot reads the message whole.

## zaun:bot 1.1 in the object layer

These need a host that runs zaun:bot 1.1 (zaun-host 0.10.0); on an older one they reject with
`UNSUPPORTED`.

| Need | TypeScript | Rust |
|---|---|---|
| Roles | `community.roles.create({ name, color, permissions })`, `role.edit({ … })`, `setName`, `setColor(null)`, `setPermissions`, `setPosition`, `delete`, `roles.setPositions([...])` | `community.create_role(&NewRole::named(..))`, `role.edit(&RoleEdit::new()..)`, `set_position`, `delete`, `community.reorder_roles` |
| Voice moderation | `member.voice.setMute()`, `setDeaf()`, `setChannel(channel)`, `disconnect()` | `member.set_mute`, `set_deaf`, `move_to`, `disconnect` |
| One message | `channel.messages.fetch(id)`, `message.fetch()` (completes a partial one), `message.fetchReference()` | `channel.message(id)`, `message.refresh()`, `message.referenced()` |
| Reactions | `message.reactions.resolve('👍').users.fetch()`, `.users.remove(user)`, `reaction.remove()` (every one with that emoji), `message.reactions.removeAll()` | `message.reactors(emoji, after, limit)`, `remove_reaction`, `clear_reactions` |
| Attachment bytes | `attachment.download()`, `read(offset, length)`, `text()` | `attachment.download(channel)`, `read(..)`, `message.download(&attachment)` |
| The community | `community.fetch()` (then `name`, `ownerId`, `memberCount`, `rules`; done at `ready`), `community.edit({ systemChannel, defaultRateLimitPerUser })` | `community.info()`, `edit_settings` |
| Finding members | `community.members.search({ query })`, `role.fetchMembers()`, `members.fetchWithRole(id)` | `community.search_members`, `community.members_with_role(id)` (an iterator) |
| Permissions | `member.permissions` and `member.permissionsIn(channel)`, `channel.permissionsFor(member)`, `client.user.permissionsIn(channel)`: the host's own answer, owner, overrides and timeouts included. `member.rolePermissions` is the old estimate from cached roles | `member.permissions_in(Some(channel))`, `channel.permissions_for(member)`, `channel.my_permissions()` |
| Presence | `community.presences.fetch(id)` / `fetch()`, `member.presence` | `member.presence()`, `community.presences()` |
| Invitations | `community.invites.create({ channel, maxUses, maxAge })` (its `url` is the link: post it only where you mean to), `invites.fetch()`, `invite.fetchUses()`, `invite.delete()` | `community.create_invite`, `invites(after, limit)` |
| Emoji and stickers | `community.emojis` / `community.stickers`: `fetch()`, `create({ attachment, name, contentType })`, `emoji.edit`, `delete` | `community.expressions()` |
| AutoMod | `client.on('autoModerationActionExecution', (e) => …)`, `autoModerationRuleCreate/Update/Delete`, `community.autoModerationRules.fetch/create`, `rule.edit/delete` | `event.automod_alert()` in `on_raw` (feature `json`), `community.automod_rules()` |
| Message search | `community.searchMessages({ content, authorIds, … })` | `community.search_messages(&query)` |
| Audit by target | `community.fetchAuditLogs({ target })` | `community.audit_query(&query)` |
| Atomic storage | `client.storage.increment(key)`, `compareAndSet`, `setExpiring`, and `update(key, fn)` / `updateJSON(key, fn)`, which retry the read-change-write until no other write came between | `storage::increment`, `compare_and_set`, `set_expiring` |
| Streamed HTTP | `const s = client.http.stream(url)`, then `for await (const chunk of s)`, `for await (const line of s.lines())`, `s.text()`, `s.close()` | `http::fetch_stream`, `read_stream`, `close_stream` |

`member.permissions` and `permissionsIn` stay synchronous getters and methods, as the rest of
the API expects. Each read is a host call, and a refusal throws `ZaunAPIError`. Storage and
HTTP helpers are synchronous too. A stream's reads wait up to 10 s each for bytes, inside the
call that reads them.

## Caches

Managers keep what the bot saw. Their `fetch` always asks the host.

- **Channels and roles** are read once at `ready` (two host calls; `new Client({ prefetch: false })`
  skips them). After that, the `channels`, `roles` and `dms` events keep them up to date.
- **Members** come from events, interactions (the invoker and resolved options) and fetches.
  At most `cache.members` are kept (1 000 by default), dropping the least recently seen.
- **Messages** come from `messageCreate` and `messageUpdate` only. At most `cache.messages` are
  kept (200 by default; 0 keeps none). Deletions belong to the same `messages` group, so a
  deleted message leaves the cache, content included. `channel.messages.fetch()` does not cache
  unless asked (`cache: true`).
- **Voice states and presences** come from their events.

A cache is only as fresh as the events the manifest asks for. Getters that read it
(`member.permissions`, `role.members`, `voiceChannel.members`) are estimates. The host is the
truth and checks every call.

## How Zaun differs, and why

- **One community.** A bot is installed in one community, so `client.community` is the only one
  and `client.guilds` holds just it.
- **Members, not accounts.** A `User` is a member's identity in this community. Zaun has one name
  per member, so `setNickname` renames the member for everyone, and a name cannot be cleared.
- **Sent messages are partial.** `send`, `reply` and `followUp` get only the new id back from
  the host, so the message they return is the bot's own as it sent it (`partial: true`, no
  `sequence`). `followUp` resolves with `null` when the host made no channel message.
  `editReply` resolves with nothing.
- **Mentions are explicit.** Nobody is notified unless the message names them. Use
  `allowedMentions: { users, roles }`, or `parse` to read the content's own mentions; see
  [Mentions](mentions.md).
- **Files have no URL.** Attachments are described (name, size, type, SHA3-256). Embed pictures
  are attachment ids of the same message.
- **Reactions name one member.** `messageReactionAdd` says who reacted with what, without a
  count. A bot removes only its own reaction.
- **Times are text.** Zaun's markdown has no timestamp tag, so `time()` writes UTC or "in 3
  hours" when the message is made.
- **No waiting between calls.** A bot runs only while the host calls it, so there are no
  collectors and no `awaitModalSubmit`. A modal's submit arrives as a new interaction; route it
  by `customId`.
- **`messages.fetch({ before })` takes a message the bot read**, or its `sequence`. History is
  ordered by sequence, not by id.
- **`bulkDelete` takes messages of any age.**
- **Audit entries name their action** (`member.ban`) instead of a number.

## Rust

The Rust layer adds methods to the records handlers receive, and fits the `Bot` trait and the
`Router`:

```rust
impl Bot for Mods {
    fn on_message_create(&mut self, _: EventContext, message: Message, _: bool) {
        if message.content == "!ping" {
            let _ = message.reply("pong");
        }
    }

    fn on_interaction_create(&mut self, ctx: Context, interaction: InteractionData) {
        let _ = match interaction {
            InteractionData::Command(c) if c.name == "kick" => match c.member("user") {
                Some(m) => m.kick(Some("bye")).and_then(|()| ctx.reply_ephemeral("done")),
                None => ctx.reply_ephemeral("Who?"),
            },
            InteractionData::Component(c) if c.custom_id == "x" => ctx.update_message("clicked"),
            _ => Ok(None),
        };
    }

    fn on_member_join(&mut self, _: EventContext, member: Member) {
        let _ = member.add_role(NEWCOMER);
    }
}
```

| Need | Rust |
|---|---|
| Every interaction in one place | `Bot::on_interaction_create(ctx, InteractionData)`. By default it calls `on_command`, `on_component` and `on_modal`. Under `App`, the router goes first and the rest reach it. |
| A message | `message.reply`, `edit`, `delete`, `react`, `unreact`, `pin`, `unpin` |
| A member | `member.send`, `kick`, `ban`, `timeout`, `timeout_for(Duration)`, `remove_timeout`, `set_display_name`, `add_role`, `remove_role`, `set_roles`, `has_role`, `roles_in(&roles)`, `top_role(&roles)`, `permissions(&roles)`, `mention` |
| A role | `role.permission_set()`, `is_everyone`, `is_managed`, `hex_color`, `compare_position`, `mention` |
| A channel | `channel.kind()` (`ChannelKind`), `mention`, `send`, `history`, `pins`, `bulk_delete`, `edit`, `set_name`, `set_topic`, `set_parent`, `set_slowmode`, `set_locked`, `sync_with_parent`, `delete` |
| Overrides | `channel.overrides()`, `set_override`, `edit_override(target, OverrideEdit::new().allow(..).deny(..).inherit(..))`, `remove_override` |
| The community | `ctx.community()` → `Community`: `member`, `members()` (an iterator over every page), `channel`, `channels`, `role`, `roles`, `create_channel`, `kick`, `ban`, `unban`, `audit_log` |
| A cache | `Cache`: feed it with `cache.apply(&event)` in `on_event`, and `remember(member)` from interactions. Members are bounded; `prefetch()` reads channels and roles. |

Rust calls return `Result<_, HostError>` and need no context argument: the host knows which
bot is calling. `?` turns a `HostError` into the router's `BotError`, with the same sentences as
TypeScript.

## Raw wrappers

The wrappers the object layer is built on, one object per WIT interface (`messages`, `roles`,
`voiceModeration`, …), take and return plain records and throw synchronously. They come from
`@zaun/bot/raw`, or from `@zaun/bot` as the namespace `raw` (`raw.roles.create(..)`). The 1.0
ones (`messages`, `community`, `storage`, `http`, …) are also exported from `@zaun/bot` itself,
as before. The 1.1 ones (`roles`, `invites`, `presences`, `reactions`, `attachments`, `search`,
`access`, `expressions`, `automod`, `communitySettings`, `voiceModeration`) are not: their
lowercase names would sit next to the object layer's `community.roles`, `community.invites`, …,
which do the same calls. No released version exported them from the root.

## Names that moved

The object layer took a few names from the earlier `Bot` objects. Code that uses `Bot` keeps
working. If it names those types, import them from `@zaun/bot/classic`. That module exports
everything `@zaun/bot` does, with the earlier `Message`, interaction classes (`Interaction`,
`ChatInputCommandInteraction`, …) and `VoiceState` (the player's state). From `@zaun/bot`,
the earlier `Message` is also exported as `BotMessage` and the player's state as `PlayerState`.
