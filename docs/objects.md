# The object layer

The object style is the API of both SDKs. A bot gets events with objects that act on their
own: a message replies to itself, a member gives itself a role, a channel sends and reads its
messages, an interaction answers itself. The community's collections are managers
(`members`, `channels`, `roles`, `invites`, …). Builders make messages, embeds, buttons,
selects, modals and commands. The plain host calls are still there, under `raw`, for what the
objects do not cover.

```rust
use zaun_bot::prelude::*;

const NEWCOMER: &str = "AAAAAAAAAAAAAAAAAAAAAQ";

#[derive(Default)]
struct MyBot;

impl EventHandler for MyBot {
    fn commands(&mut self, _: &Config) -> Vec<CreateCommand> {
        vec![CreateCommand::new("kick", "Kick a member")
            .option(CreateCommandOption::user("user", "Who").required())
            .needs(Permissions::KICK_MEMBERS)]
    }

    fn ready(&mut self, ctx: &Context, ready: Ready) -> Result {
        ctx.log().info(format!("ready as {}", ready.member_id));
        Ok(())
    }

    fn message_create(&mut self, _: &Context, msg: Message) -> Result {
        if msg.content == "!ping" {
            msg.reply("pong")?;
        }
        Ok(())
    }

    fn member_add(&mut self, _: &Context, member: Member) -> Result {
        member.roles().add(NEWCOMER)?;
        Ok(())
    }

    fn interaction_create(&mut self, _: &Context, i: Interaction) -> Result {
        match i {
            Interaction::Command(cmd) if cmd.name() == "kick" => {
                cmd.option("user").member()?.kick(Some("bye"))?;
                cmd.reply(CreateReply::new().content("done").ephemeral(true))?;
            }
            Interaction::Button(click) if click.custom_id() == "x" => click.update("clicked")?,
            _ => {}
        }
        Ok(())
    }
}

export_bot!(MyBot);
```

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

## Rust and TypeScript side by side

The two SDKs have the same objects, managers and events. Rust names are snake case and its
builders are `Create*`; TypeScript names are camel case and its builders are `*Builder`.

### Events

| Rust `EventHandler` | TypeScript `client.on(..)` |
|---|---|
| `start(ctx, config)`, `config_update(ctx, config)` | `init`, `config` |
| `ready` | `ready` (also `clientReady`) |
| `message_create`, `direct_message` (a DM; by default it calls `message_create`) | `messageCreate` (DMs too: `message.channel.isDMBased()`) |
| `message_update(ctx, old_content, message)`, `message_delete`, `message_delete_bulk` | `messageUpdate(old, new)`, `messageDelete`, `messageDeleteBulk(messages, channel)` |
| `reaction_add`, `reaction_remove` | `messageReactionAdd(reaction, user)`, `messageReactionRemove(reaction, user)` |
| `member_add`, `member_update`, `member_remove` | `guildMemberAdd`, `guildMemberUpdate(old, new)`, `guildMemberRemove` |
| `member_roles_update`, `member_timeout` | `guildMemberUpdate(old, new)` |
| `ban_add`, `ban_remove` | `guildBanAdd`, `guildBanRemove` |
| `removed(ctx, reason)` (the bot itself) | `guildDelete(community, reason)` |
| `channel_create`, `channel_update`, `channel_delete` | `channelCreate`, `channelUpdate(old, new)`, `channelDelete` |
| `role_create`, `role_update`, `role_delete` | `roleCreate`, `roleUpdate(old, new)`, `roleDelete` |
| `typing_start` (the whole list) | `typingStart` (once per member typing) |
| `presence_update` | `presenceUpdate(old, new)` |
| `community_update` | `guildUpdate(old, community)` |
| `commands_update` | `commandsUpdate` |
| `dm_open`, `dm_close` | `dmCreate`, `dmDelete` |
| `voice_state_update` | `voiceStateUpdate(old, new)` |
| `invite_create`, `invite_use` | `inviteCreate`, `inviteUse(invite, user)` |
| `automod_action` (feature `json`) | `autoModerationActionExecution` (and `autoModerationRuleCreate/Update/Delete`) |
| `raw` | `raw` |
| `before_event` (every event, first: feed a `Cache`) | — (the client keeps its caches itself) |
| `interaction_create(ctx, Interaction)`, after the routes | `interactionCreate`, after the routes |
| `timer(ctx, id, tag)` | `timer({ id, tag })` |
| `voice_event(ctx, VoiceEvent)` | `voiceEvent`, and `trackStart`, `trackEnd`, `trackError`, `voiceMemberJoin`, `voiceMemberLeave`, `voiceEnd`, `queueEnd`, `audioLow`, `audioClose` |
| `review(ctx, item) -> Verdict` | `client.onReview(handler)` |

### Objects and managers

| Rust | TypeScript |
|---|---|
| `ctx: &Context`: `me()`, `community()`, `channel(id)`, `log()`, `send`, `dm`, `is_me`, `mentions_me` | `client`: `user`, `community`, `channels`, `log`, … |
| `ctx.community()` → `Community` | `client.community` (also `client.guild`) |
| `.members()`: `fetch`, `list()` (every page), `with_role`, `search`, `kick` | `community.members`: `fetch`, `list`, `fetchWithRole`, `search`, `kick`, `ban`, `unban` |
| `.channels()`: `get` (a handle), `fetch`, `fetch_all`, `create` | `community.channels` / `client.channels`: `fetch`, `create`, `delete`, `resolve` |
| `.roles()`: `fetch`, `fetch_all`, `create`, `set_positions` | `community.roles`: `fetch`, `create`, `edit`, `delete`, `setPositions` |
| `.invites()`: `create`, `fetch`, `uses`, `delete` | `community.invites`: `fetch`, `create`, `delete` |
| `.emojis()`, `.stickers()`: `fetch_all`, `create`, `edit`, `delete` | `community.emojis`, `community.stickers` |
| `.bans()`: `create`, `remove` | `community.bans`: `create`, `remove` |
| `.automod()`: `fetch_all`, `create`, `edit`, `delete` | `community.autoModerationRules` |
| `member.roles()`: `add`, `remove`, `has`, `ids`; `member.set_roles(&ids)` | `member.roles`: `add`, `remove`, `set`, `has` |
| `member.kick`, `ban`, `timeout(until)`, `timeout_for(duration)`, `remove_timeout`, `set_nickname`, `send` | `kick`, `ban({ reason, deleteMessageSeconds })`, `disableCommunicationUntil`, `timeout(ms)`, `setNickname`, `send` |
| `member.voice()`: `channel_id`, `set_mute`, `set_deaf`, `set_channel`, `disconnect` | `member.voice`: `channel`, `setMute`, `setDeaf`, `setChannel`, `disconnect` |
| `member.permissions_in(channel)`, `member.presence()` | `member.permissionsIn(channel)`, `member.presence` |
| `channel.send`, `edit`, `set_name`, `set_topic`, `set_slowmode`, `set_locked`, `delete`, overrides | `channel.send`, `edit`, `setName`, `setTopic`, `setRateLimitPerUser`, `setLocked`, `delete`, `permissionOverwrites` |
| `channel.messages()`: `fetch(id)`, `history(before, limit)`, `pins`, `bulk_delete` | `channel.messages.fetch(id)`, `fetch({ before, limit })`, `fetchPins`, `channel.bulkDelete` |
| `message.reply`, `edit`, `delete`, `react`, `unreact`, `pin`, `unpin`, `refresh`, `referenced` | `reply`, `edit`, `delete`, `react`, `pin`, `unpin`, `fetch`, `fetchReference` |
| `message.reactions()`: `users`, `remove`, `remove_emoji`, `remove_all` | `message.reactions`: `resolve(emoji).users.fetch/remove`, `removeAll` |
| `role.edit`, `set_name`, `set_color`, `set_permissions`, `set_position`, `delete`, `members()` | `role.edit`, `setName`, `setColor`, `setPermissions`, `setPosition`, `delete`, `fetchMembers` |

### Interactions and builders

| Rust | TypeScript |
|---|---|
| `Interaction::Command(CommandInteraction)` | `ChatInputCommandInteraction`, `UserContextMenuCommandInteraction`, `MessageContextMenuCommandInteraction` |
| `Interaction::Button`, `Interaction::Select` (`ComponentInteraction`) | `ButtonInteraction`, the `…SelectMenuInteraction` classes |
| `Interaction::Modal(ModalInteraction)`, `Interaction::Autocomplete(..)` | `ModalSubmitInteraction`, `AutocompleteInteraction` |
| `reply`, `defer`, `defer_ephemeral`, `edit_reply`, `delete_reply`, `follow_up` | `reply`, `deferReply`, `editReply`, `deleteReply`, `followUp` |
| `update`, `defer_update`, `show_modal`, `respond` | `update`, `deferUpdate`, `showModal`, `respond` |
| `cmd.option("user").member()?`, `.string()`, `.integer()`, `.role()`, `.channel()`, … | `interaction.options.getMember('user')`, `getString`, `getInteger`, `getRole`, `getChannel`, … |
| `modal.value("body")` | `interaction.fields.getTextInputValue('body')` |
| `CreateMessage` / `CreateReply` (`content`, `embed`, `row`, `ephemeral(true)`, `reply_to`, `mention_member`, `silent`) | message options objects (`{ content, embeds, components, ephemeral, reply, allowedMentions, flags }`) or a string |
| `CreateEmbed`, `CreateButton`, `CreateActionRow`, `CreateSelectMenu` | `EmbedBuilder`, `ButtonBuilder`, `ActionRowBuilder`, `StringSelectMenuBuilder` and the other selects |
| `CreateModal`, `CreateInputText` | `ModalBuilder`, `TextInputBuilder`, `LabelBuilder` |
| `CreateCommand`, `CreateCommandOption`, `CreateSubCommand`, `CreateSubCommandGroup` | `SlashCommandBuilder`, its option builders, `SlashCommandSubcommandBuilder`, `SlashCommandSubcommandGroupBuilder`, `ContextMenuCommandBuilder` |
| `Router`: `command`, `on("a b")`, `component`, `modal`, `autocomplete`, with `bot_needs`, `roles`, `cooldown`, `check`; export `App<S>` | `client.commands.add`, `.subcommand('a b')`, `client.components.add`, `client.modals.add`, with `{ botNeeds, roles, cooldown, check }` |
| `Error` (`?` on a host refusal; `Error::user("…")` or a `&str`) | `UserError`, `ZaunAPIError` |
| `Permissions`, `Colors` in `text::color` | `Permissions`, `PermissionFlagsBits`, `Colors` |

## Rust

`EventHandler` has one method per event, each with a default that does nothing. Each gets
`ctx: &Context` (the bot: who it is, its community, its log) and the objects the event is
about, and returns `Result`:

- `?` works on every call. An error from `interaction_create` answers the invoker
  ephemerally with its sentence (host refusals in plain words, and logged for the operator);
  from any other handler it is logged.
- Calls are synchronous: the host has run the call when the method returns. Methods return
  `Result<T, HostError>`; in a handler `?` turns that into an `Error`.
- One handler runs at a time, so `&mut self` state is safe. It lasts as long as the instance;
  keep what must survive a restart in storage (`kv::Store`).
- A message's creation or deletion handed over again (after a restart) reaches the handler
  once.
- For one handler per command, button or modal, with guards and cooldowns, implement
  `Framework` and export `App<MyBot>`:

```rust
impl Framework for MyBot {
    fn router() -> Router<Self> {
        Router::new()
            .command(CreateCommand::new("roll", "Roll a die"), |_, _, cmd: &CommandInteraction| {
                cmd.reply(format!("🎲 {}", Rng::new().range(1, 6)))?;
                Ok(())
            })
            .cooldown(std::time::Duration::from_secs(3))
            .component("vote", |_, _, click: &ComponentInteraction, mut args| {
                click.update(format!("voted {}", args.next().unwrap_or("?")))?;
                Ok(())
            })
    }
}

export_bot!(App<MyBot>);
```

Routes run first; what no route takes reaches `interaction_create`.

- An id without its record: `ctx.channel(id)` (a `ChannelHandle`: `send`, `messages()`,
  `fetch`, `edit`, `delete`, `permissions_for`), `message.channel()`, `interaction.channel()`.
- A cache: `Cache`, fed in `before_event` (`self.cache.apply(event)`), `remember(member)` from
  interactions, `prefetch()` for channels and roles.
- Tests: in a native build the objects call the fake host in `zaun_bot::testing`, which records
  each call (`testing::calls()`, `call_names()`) and answers what the test queued
  (`testing::answer("messages.get", Ok::<_, HostError>(message))`).

## TypeScript

### The entry point

There is no `login`. The host starts the bot and gives it its connection. A TypeScript bot
exports the client:

```ts
export default client;                                   // zbot build takes the world functions from it
export const { init, onEvent, … } = client.exports();    // or name them, as before
```

`zbot build` accepts either form.

### Every call is a promise, and it has already run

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

### The objects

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

### Events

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
| `init`, `config`, `timer`, `trackStart`, `trackEnd`, `queueEnd`, `audioLow`, … | the host's call: the configuration, the timer, the player's event | — |

An "old" object is the cached copy from before the change. When the bot had none, it is a
partial one with only the id and what the event says. For example, `old.content` of an edit is
the text before it, when the bot reads the message whole.

### Caches

Managers keep what the bot saw. Their `fetch` asks the host (a member's answers from the cache
while it is trusted; see [members](members.md)).

- **Channels and roles** are read once at `ready` (two host calls; `new Client({ prefetch: false })`
  skips them). After that, the `channels`, `roles` and `dms` events keep them up to date.
- **Members** come from events (on zaun-host after 0.11.0, every message's author and
  reaction's member too), interactions (the invoker and resolved options) and fetches. At most
  `cache.members` are kept (5 000 by default), dropping the least recently seen, each trusted for
  `cache.memberTtl` ms (ten minutes). `message.author.bot`, `members.isBot(id)`,
  `displayName(id)`, `hasRole(id, role)` and `permissionsOf(id)` answer from it, asking the host
  once on a miss ([members](members.md)).
- **Messages** come from `messageCreate` and `messageUpdate` only. At most `cache.messages` are
  kept (200 by default; 0 keeps none). Deletions belong to the same `messages` group, so a
  deleted message leaves the cache, content included. `channel.messages.fetch()` does not cache
  unless asked (`cache: true`).
- **Voice states and presences** come from their events.

A cache is only as fresh as the events the manifest asks for. Getters that read it
(`member.permissions`, `role.members`, `voiceChannel.members`) are estimates. The host is the
truth and checks every call.

## zaun:bot 1.1 in the object layer

These need a host that runs zaun:bot 1.1 (zaun-host 0.10.0); on an older one they reject with
`UNSUPPORTED`.

| Need | TypeScript | Rust |
|---|---|---|
| Roles | `community.roles.create({ name, color, permissions })`, `role.edit({ … })`, `setName`, `setColor(null)`, `setPermissions`, `setPosition`, `delete`, `roles.setPositions([...])` | `community.roles().create(&NewRole::named(..))`, `role.edit(&RoleEdit::new()..)`, `set_name`, `set_color`, `set_permissions`, `set_position`, `delete`, `community.roles().set_positions(..)` |
| Voice moderation | `member.voice.setMute()`, `setDeaf()`, `setChannel(channel)`, `disconnect()` | `member.voice().set_mute(true)`, `set_deaf`, `set_channel(id)`, `disconnect()` |
| One message | `channel.messages.fetch(id)`, `message.fetch()` (completes a partial one), `message.fetchReference()` | `channel.messages().fetch(id)`, `message.refresh()`, `message.referenced()` |
| Reactions | `message.reactions.resolve('👍').users.fetch()`, `.users.remove(user)`, `reaction.remove()` (every one with that emoji), `message.reactions.removeAll()` | `message.reactions().users(emoji, after, limit)`, `.remove(emoji, member)`, `.remove_emoji(emoji)`, `.remove_all()` |
| Attachment bytes | `attachment.download()`, `read(offset, length)`, `text()` | `attachment.download(channel)`, `read(..)`, `message.download(&attachment)` |
| The community | `community.fetch()` (then `name`, `ownerId`, `memberCount`, `rules`; done at `ready`), `community.edit({ systemChannel, defaultRateLimitPerUser })` | `community.info()`, `edit_settings` |
| Finding members | `community.members.search({ query })`, `role.fetchMembers()`, `members.fetchWithRole(id)` | `community.members().search(prefix, limit)`, `community.members().with_role(id)` and `role.members()` (iterators) |
| Permissions | `member.permissions` and `member.permissionsIn(channel)`, `channel.permissionsFor(member)`, `client.user.permissionsIn(channel)`: the host's own answer, owner, overrides and timeouts included. `member.rolePermissions` is the old estimate from cached roles | `member.permissions_in(Some(channel))`, `channel.permissions_for(member)`, `channel.my_permissions()` |
| Presence | `community.presences.fetch(id)` / `fetch()`, `member.presence` | `member.presence()`, `community.presences()` |
| Invitations | `community.invites.create({ channel, maxUses, maxAge })` (its `url` is the link: post it only where you mean to), `invites.fetch()`, `invite.fetchUses()`, `invite.delete()` | `community.invites().create(..)`, `.fetch(after, limit)`, `.uses(id, ..)`, `.delete(id)` |
| Emoji and stickers | `community.emojis` / `community.stickers`: `fetch()`, `create({ attachment, name, contentType })`, `emoji.edit`, `delete` | `community.emojis()` / `community.stickers()`: `fetch_all`, `create`, `edit`, `delete` |
| AutoMod | `client.on('autoModerationActionExecution', (e) => …)`, `autoModerationRuleCreate/Update/Delete`, `community.autoModerationRules.fetch/create`, `rule.edit/delete` | `EventHandler::automod_action` (feature `json`), `community.automod()`: `fetch_all`, `create`, `edit`, `delete` |
| Message search | `community.searchMessages({ content, authorIds, … })` | `community.search_messages(&query)` |
| Audit by target | `community.fetchAuditLogs({ target })` | `community.audit_query(&query)` |
| Atomic storage | `client.storage.increment(key)`, `compareAndSet`, `setExpiring`, and `update(key, fn)` / `updateJSON(key, fn)`, which retry the read-change-write until no other write came between | `raw::storage::increment`, `compare_and_set`, `set_expiring` (and `kv::Store`) |
| Streamed HTTP | `const s = client.http.stream(url)`, then `for await (const chunk of s)`, `for await (const line of s.lines())`, `s.text()`, `s.close()` | `raw::http::fetch_stream`, `read_stream`, `close_stream` |

`member.permissions` and `permissionsIn` stay synchronous getters and methods, as the rest of
the API expects. Each read is a host call, and a refusal throws `ZaunAPIError`. Storage and
HTTP helpers are synchronous too. A stream's reads wait up to 10 s each for bytes, inside the
call that reads them.

## zaun:bot 1.3: encrypted channels

These need a host that runs zaun:bot 1.3 ([encrypted channels](concepts.md#encrypted-channels)).

| Need | TypeScript | Rust |
|---|---|---|
| Is it encrypted? | `channel.isEncrypted()` (asked once per channel object), raw `channels.encrypted(id)` | `channel.is_encrypted()`, `ctx.channel(id).is_encrypted()`, `message.channel().is_encrypted()` |
| Create one | `community.channels.create({ name, encrypted: true })`, raw `channels.createEncrypted(..)` | `NewChannel::text(..).create_encrypted()`, `community.channels().create_encrypted(&..)` |
| A post refused there | `e.isEncryptedChannel()` on a `ZaunError` / `ZaunAPIError` | `err.is_encrypted_channel()` on a `HostError` |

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

## Low level

Under the objects are the host's interfaces as plain calls, one module per WIT interface,
taking and returning the WIT records:

- **Rust**: `zaun_bot::raw::messages`, `raw::community`, `raw::storage`, `raw::http`,
  `raw::timers`, `raw::log`, …, and the 1.1 ones (`raw::roles`, `raw::invites`,
  `raw::reactions`, …). The records are in `zaun_bot::types` (also `raw::types`). The `Bot`
  trait is the world's exports over those records, with an `InteractionContext` beside each
  interaction's data; every `EventHandler` is a `Bot`, and a bot may implement `Bot` itself.
- **TypeScript**: `@zaun/bot/raw` (`messages`, `community`, `storage`, `http`, `timers`, `log`,
  `voice`, `audio`, `presence`, `roles`, …), throwing synchronously and returning plain
  records. Nothing of it is exported from `@zaun/bot` itself.

A bot that only uses 1.0 calls still runs on a 1.0 host: `zbot pack` writes the oldest world
that has every function the bot imports, objects or raw.

Upgrading from 0.7: see [Upgrading to 0.8](upgrading-0.8.md).
