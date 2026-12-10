# Events

Beyond its own commands and components, a bot can follow what happens in the community:
messages, reactions, members joining or being banned, channels and roles changing, typing,
presence, voice channels, invitations, and its direct messages. It gets only what its manifest asks for, and some groups need a capability the
owner grants.

## Asking for events

In `zaun-bot.toml`, `events` lists wire event types, groups, or `*` for everything:

```toml
events = ["messages", "reactions", "members"]   # groups
# events = ["message.created", "member.joined"] # or exact types
# events = ["*"]                                # everything the capabilities allow

[capabilities]
members = true   # needed for the members group
```

| Group | Event types | Needs | Rust handlers |
|---|---|---|---|
| `messages` | `message.created`, `message.updated`, `message.deleted`, `messages.bulk_deleted` | — (with `message_content`, the two deletions always arrive) | `on_message_create`, `on_message_update`, `on_message_delete`, `on_message_delete_bulk` |
| `reactions` | `reaction.added`, `reaction.removed` | — | `on_reaction_add`, `on_reaction_remove` |
| `members` | `member.joined`, `member.updated`, `member.left`, `member.removed`, `member.roles_updated`, `member.timed_out`, `member.banned`, `member.unbanned` | capability `members`; the two ban events only to a bot holding `BAN_MEMBERS` or `VIEW_AUDIT_LOG` | `on_member_join`, `on_member_update`, `on_member_leave`, `on_removed`, `on_member_roles_update`, `on_member_timeout`, `on_member_ban`, `on_member_unban` |
| `channels` | `channel.created`, `channel.updated`, `channel.deleted`, `channel.reordered` | — | `on_channel_create`, `on_channel_update`, `on_channel_delete` |
| `roles` | `role.created`, `role.updated`, `role.deleted`, `role.reordered` | — | `on_role_create`, `on_role_update`, `on_role_delete` |
| `typing` | `signal.typing` | — | `on_typing_start` |
| `presence` | `signal.presence` | capability `presence` | `on_presence_update` |
| `community` | `community.updated` | — | `on_community_update` |
| `commands` | `command.updated` | — | `on_commands_update` |
| `dms` | `dm.created`, `dm.closed` | capability `dms` | `on_dm_open`, `on_dm_close` |
| `voice` | `voice.joined`, `voice.updated`, `voice.left` | — | `on_voice_state_update` |
| `invites` | `invite.created`, `invite.used` | capability `members`, and only to a bot holding `MANAGE_INVITES` | `on_invite_create`, `on_invite_use` |
| `automod` | `automod.alert`, `automod.rules_updated` (zaun:bot 1.1 hosts) | — (an alert reaches a bot that can view its alert channel; rule changes, a bot holding `MANAGE_COMMUNITY`) | `on_raw` (see [AutoMod](#automod)) |

**Member names.** `member.joined` carries the name a member joined with, and `member.updated`
(`on_member_update`, `guildMemberUpdate`) comes whenever a display name changes: the member renamed
itself, a moderator with `MANAGE_NICKNAMES` renamed it, or the host renamed a bot after an
update. A custom status change sends `member.updated` too, with the same name (the member
record carries no status), so a bot that acts on names compares with the name it last saw. The
host batches member events per community: the first after a quiet interval goes at once, later
ones wait for the next batch, at most 3 s. The `word-filter` example checks names this way.

Anything without a typed handler (for example `channel.reordered`) arrives in `on_raw` with
its wire type and JSON body. A bot only ever sees events for channels it can view.

From `zaun:bot@0.5.0`:

- **Edits carry the old text.** `on_message_update(ctx, before, message, is_dm)` (TypeScript:
  `messageUpdate(oldMessage, newMessage)`, with `oldMessage.content`) gets the text before the
  edit, kept by the host, only when the bot reads the message whole (capability
  `message_content`, or the bot's own message, one that mentions it, or a DM); `None`
  otherwise (TypeScript: the cached copy's text, or empty).
- **Bans.** A banned member also leaves (`on_member_leave`); `member.banned` adds who banned
  them (`by`, `None` when the host did) and the reason.
- **Voice.** The three `voice.*` types are one handler, with the member's voice channel
  (`None` once they left; a move is a leave, then a join) and their mute and deafen flags.
  They concern any member in a voice channel the bot can see; the bot's own stay and player
  are [`on_voice_event`](voice-and-music.md).
- **Invitations** never carry the invitation's link.

**Message content.** Without the `message_content` capability, message events of other
members arrive with empty content, no embeds and no attachments, except messages that mention
the bot, reply to it, or are in a direct message with it. Every member can see on the bot card
whether a bot reads all messages.

**Deletions.** A bot holding `message_content` always gets `message.deleted` and
`messages.bulk_deleted` (`on_message_delete`, `on_message_delete_bulk`), whatever its `events`
say. That includes the host's own bulk deletion when a channel's retention removes messages. A
bot that keeps message content (in its storage or anywhere else) **must** drop what those events
name, and must respect a channel's `retention` for anything it keeps from history it read
itself. The channel record carries it from `zaun:bot@0.3.0`: `retention.max_age_s` and
`max_count` in Rust (`Option<u64>`), `retention.maxAgeS` and `maxCount` in TypeScript (`bigint`).

## Handlers

`on_ready` always runs first, once the bot's connection is up, with its own ids and community.
Every handler gets an [`EventContext`](../crates/zaun-bot/src/events.rs) to act with:

```rust
use zaun_bot::prelude::*;

#[derive(Default)]
struct Greeter;

impl Bot for Greeter {
    fn on_message_create(&mut self, ctx: EventContext, message: Message, is_dm: bool) {
        if ctx.is_me(&message.author_id) {
            return; // never answer yourself
        }
        if message.content.contains("hello") {
            let _ = message.react("👋");
            let _ = message.reply("Hello!");
        }
        if is_dm {
            let _ = ctx.send(&message.channel_id, "Thanks for writing.");
        }
    }

    fn on_member_join(&mut self, _ctx: EventContext, member: Member) {
        let _ = member.send("Welcome!"); // capability `dms`
    }
}

export_bot!(Greeter);
```

TypeScript: `client.on(name, (...args) => …)` with discord.js names and arguments. The objects
act on themselves; calls that reach the host return Promises, and a refusal rejects with
`ZaunAPIError`:

```ts
import { Client } from '@zaun/bot';

const client = new Client();

client.on('ready', (c) => c.log.info(`up as ${c.user?.id}`));

client.on('messageCreate', async (message) => {
  if (message.author.id === client.user?.id) return; // never answer yourself
  if (message.content.includes('hello')) {
    await message.react('👋');
    await message.reply('Hello!');
  }
  if (message.isDM) await message.channel.send('Thanks for writing.');
});

client.on('guildMemberAdd', async (member) => {
  await member.send('Welcome!'); // capability `dms`
});

export default client;
```

| Rust handler | TypeScript event |
|---|---|
| `on_ready` | `ready` (`init` fires earlier, when the instance starts) |
| `on_start` / `on_config` | `init` / `config`: the instance started, or the owner changed its [configuration](manifest.md#configuration-config) (always delivered, no `events` entry needed) |
| `on_message_create` / `_update` / `_delete` / `_delete_bulk` | `messageCreate` / `messageUpdate(old, new)` / `messageDelete` / `messageDeleteBulk` (messages carry `isDM`) |
| `on_reaction_add` / `_remove` | `messageReactionAdd` / `messageReactionRemove` (`reaction, user`) |
| `on_member_join` / `_update` / `_leave` | `guildMemberAdd` / `guildMemberUpdate(old, new)` / `guildMemberRemove` |
| `on_removed` | `guildDelete(community, reason)` (this bot was kicked or banned) |
| `on_member_roles_update` / `on_member_timeout` | `guildMemberUpdate` (`newMember.roles`, `newMember.communicationDisabledUntilTimestamp`) |
| `on_member_ban` / `on_member_unban` | `guildBanAdd` / `guildBanRemove` |
| `on_voice_state_update` | `voiceStateUpdate(old, new)` |
| `on_invite_create` / `on_invite_use` | `inviteCreate` / `inviteUse` |
| `on_channel_*` / `on_role_*` | `channelCreate` / `channelUpdate` / `channelDelete`, `roleCreate` / `roleUpdate` / `roleDelete` |
| `on_typing_start`, `on_presence_update` | `typingStart`, `presenceUpdate(old, new)` |
| `on_community_update`, `on_commands_update` | `guildUpdate(old, community)`, `commandsUpdate` |
| `on_dm_open` / `on_dm_close` | `dmCreate` / `dmDelete` |
| `on_raw` | `raw` |

Members and messages carry their own actions, in events, interactions (`ctx.member`,
`interaction.member`, a component's message, resolved options) and reads (Rust:
`community::get_member`, `messages::history`; TypeScript: `client.community.members.fetch(id)`,
`channel.messages.fetch()`):

| Rust | TypeScript | Does |
|---|---|---|
| `member.send(reply)` | `member.send(payload)` | a direct message (capability `dms`) |
| `member.kick(reason)` | `member.kick(reason?)` | removes them (`KICK_MEMBERS`) |
| `member.timeout(until, reason)` | `member.timeout(ms \| null, reason?)` (for `ms` from now), `disableCommunicationUntil(until)` | times them out (`TIMEOUT_MEMBERS`) |
| `member.ban(reason, delete_message_seconds)` | `member.ban({ reason?, deleteMessageSeconds? })` | bans them (`BAN_MEMBERS`) |
| `member.set_display_name(name)` | `member.setNickname(name)` | renames them, 1–32 characters (`MANAGE_NICKNAMES`) |
| `member.add_role(id)` / `remove_role(id)` / `has_role(id)` | `member.roles.add(id)` / `remove(id)` / `has(id)` | roles (`MANAGE_ROLES`) |
| `member.is_bot()` | `member.user.bot` | whether it is a bot |
| `message.reply(reply)` | `message.reply(payload)` | answers in the same channel |
| `message.react(emoji)` / `unreact(emoji)` | `message.react(emoji)` / `message.reactions.resolve(emoji).users.remove()` | reactions |
| `message.edit(reply)` / `delete()` | `message.edit(payload)` / `delete()` | the bot's own messages (or any, with `MANAGE_MESSAGES`, for delete) |
| `message.pin()` / `unpin()` | `message.pin()` / `unpin()` | pins and unpins it (`PIN_MESSAGES`, `zaun:bot@0.6.0`) |

TypeScript objects keep the WIT record in `raw` and read it through discord.js's getters
(`id`, `displayName`, `content`, `joinedTimestamp`, `createdTimestamp`, …). From `zaun:bot@0.5.0` a
member also carries its custom status (`status_text`, `status_emoji`; TypeScript
`member.customStatus`).

The context offers the same by id, for when you hold only an id:

| `EventContext` | Does |
|---|---|
| `send(channel_id, reply)` | posts a message |
| `reply_to(&message, reply)` | posts a reply in the message's channel |
| `react(&message, emoji)` | adds a reaction |
| `delete_message(&message)` | deletes it (the bot's own, or any with `MANAGE_MESSAGES`) |
| `dm(member_id, reply)` | sends a direct message ([direct messages](direct-messages.md)) |
| `is_me(member_id)` | whether that is the bot itself |
| `me` | the `ready` identity |

TypeScript has no context: `client.channels.fetch(id)`, then `channel.send(..)` once
`channel.isTextBased()`; `channel.messages.react(id, emoji)` / `delete(id)`;
`client.users.fetch(id)`, then `user.send(..)` for a DM; `client.user` is the bot itself.

To see events before the typed handlers, override `on_event(ctx, event)`; call
`zaun_bot::dispatch(self, ctx, event)` to keep the typed handlers too.

Handlers run one at a time, so keep them short; long work blocks the bot's next events and
interactions. Every call is an ordinary command on the bot's member, checked by the host's
permission engine.

## Moderation

Bans, bulk deletion and the audit log (`zaun:bot@0.5.0`). Each is a command on the bot's
member: the host checks the permission and that the bot ranks above the member it acts on.

| Rust | TypeScript | Does |
|---|---|---|
| `moderation::ban(id, reason, delete_message_seconds)` | `community.bans.create(id, { reason?, deleteMessageSeconds? })` | bans (`BAN_MEMBERS`); deletes their messages of the last ≤ 604 800 s |
| `moderation::unban(id, reason)` | `community.bans.remove(id, reason?)` | lifts a ban; only above whoever banned, so a bot cannot lift its own bans |
| `moderation::bulk_delete(channel, &ids)` | `channel.bulkDelete(ids)` | deletes many messages (`MANAGE_MESSAGES`), 100 per host call; returns the ids deleted |
| `moderation::purge(channel, n, filter)`, `ctx.purge(n, filter)` | `channel.messages.purge(n, filter?)`, `channel.bulkDelete(n, filter?)` | the `n` newest messages `filter` keeps: reads history 100 at a time and bulk-deletes the matches |
| `audit::list(before, limit, action, actor)` | `community.fetchAuditLogs({ before?, limit?, type?, user? })` | audit-log entries, newest first (`VIEW_AUDIT_LOG`); never message content |

The raw calls are `community::ban` / `unban` / `set_display_name` and
`messages::bulk_delete` in Rust; in TypeScript, `community.setDisplayName(id, name)` and
the rest from `@zaun/bot/raw`.

```rust
// `/purge count:20` in a slash command: the invoker's last 20 messages here.
let me = ctx.member.member_id.clone();
let _ = ctx.purge(20, |m| m.author_id == me);
```

```ts
await channel.messages.purge(50, (m) => m.author.id === spammer);
```

## Pins

Pinning (`zaun:bot@0.6.0`). Each is a command on the bot's member, checked as for any member.

| Rust | TypeScript | Does |
|---|---|---|
| `messages::pin(channel, id)`, `message.pin()` | `channel.messages.pin(id)`, `message.pin()` | pins a message (`VIEW_CHANNEL` + `PIN_MESSAGES` in the channel) |
| `messages::unpin(channel, id)`, `message.unpin()` | `channel.messages.unpin(id)`, `message.unpin()` | unpins it (the same bits) |
| `messages::pins(channel, before, limit)` | `channel.messages.fetchPins({ before?, limit? })`, `fetchPinned()` (all) | the channel's pins, newest first, 1–50 a page (`VIEW_CHANNEL` + `READ_MESSAGE_HISTORY`) |

- At most **250 pins per channel**: the 251st is `CONFLICT` with detail `limit_reached`. A
  system message (such as the host's "pinned a message" notice) cannot be pinned (`CONFLICT`,
  `invalid_state`).
- The message must be a live message of that channel the bot may read under the history
  rules, else `NOT_FOUND`. A timed-out bot is refused (`TIMED_OUT`). Pinning a pinned message,
  or unpinning one that is not pinned, changes nothing and succeeds.
- Pinning posts a system message in the channel for the bot ("pinned a message"); unpinning
  posts none. Both are in the audit log (`message.pin`, `message.unpin`) and count against the
  `messages` rate limit.
- `pins` returns `pinned-message { pinned-at, pinned-by, message }`. `pinned-at` is distinct
  within a channel: pass the last one's as `before` for the next page; an empty page is the end.
  Without `message_content` the messages' content is empty, as in `history`.
- `PIN_MESSAGES` is not `MANAGE_MESSAGES`: ask for it in the manifest's `permissions`.
- Bots hear pin changes (`channel.pins_updated`, in the `channels` group) as an `other` event
  for now; the WIT has no typed case for it yet.

```rust
// A "Pin" message command (right-click a message → Apps → Pin).
fn on_command(&mut self, ctx: Context, cmd: CommandData) {
    if let Some(id) = &cmd.target_id {
        let _ = match zaun_bot::messages::pin(&ctx.channel_id, id) {
            Ok(()) => ctx.reply_ephemeral("Pinned."),
            Err(e) => ctx.reply_ephemeral(format!("Could not pin: {}", e.code)),
        };
    }
}
```

## AutoMod

The `automod` event group comes from hosts that run zaun:bot 1.1 (zaun-host 0.10.0). Its
events have no typed case (the event type is frozen at 1.0), so they arrive as `other`:
`on_raw` in Rust, `raw` in TypeScript, with the wire type and its JSON body. TypeScript also
reads them for you: `autoModerationActionExecution` for an alert, and
`autoModerationRuleCreate` / `Update` / `Delete` for rule changes.

- `automod.alert`: a rule matched, on the stream of the text channel its `alert` action names,
  so only a bot that can view that channel gets it. Body: `rule_id`, `rule_name`, `trigger`
  (its kind), `member_id`, `source` (`message`, `edit`, `display_name`, `status`, `join`),
  `source_channel_id?`, `message_id?`, `matched` (at most 100 characters of the matched text),
  `actions` (the rule's action kinds), `timeout_until?`. **Without `message_content`,
  `matched` is empty.**
- `automod.rules_updated`: `rule_id` and `rule?` (the rule as it is now; absent once deleted),
  to bots holding `MANAGE_COMMUNITY`.

```rust
fn on_raw(&mut self, _ctx: EventContext, event: RawEvent) {
    if event.kind == "automod.alert" {
        // serde_json::from_str(&event.json) with the fields above.
    }
}
```

```ts
client.on('autoModerationActionExecution', (alert) => {
  client.log.info(`${alert.ruleName} matched ${alert.userId}: ${alert.matchedContent}`);
});
```

Rules are managed with the `automod` interface ([moderation](moderation.md#automod-automod)).
