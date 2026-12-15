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
| `messages` | `message.created`, `message.updated`, `message.deleted`, `messages.bulk_deleted` | — (with `message_content`, the two deletions always arrive) | `message_create` (`direct_message` in a DM), `message_update`, `message_delete`, `message_delete_bulk` |
| `reactions` | `reaction.added`, `reaction.removed` | — | `reaction_add`, `reaction_remove` |
| `members` | `member.joined`, `member.updated`, `member.left`, `member.removed`, `member.roles_updated`, `member.timed_out`, `member.banned`, `member.unbanned` | capability `members`; the two ban events only to a bot holding `BAN_MEMBERS` or `VIEW_AUDIT_LOG` | `member_add`, `member_update`, `member_remove`, `removed`, `member_roles_update`, `member_timeout`, `ban_add`, `ban_remove` |
| `channels` | `channel.created`, `channel.updated`, `channel.deleted`, `channel.reordered` | — | `channel_create`, `channel_update`, `channel_delete` |
| `roles` | `role.created`, `role.updated`, `role.deleted`, `role.reordered` | — | `role_create`, `role_update`, `role_delete` |
| `typing` | `signal.typing` | — | `typing_start` |
| `presence` | `signal.presence` | capability `presence` | `presence_update` |
| `community` | `community.updated` | — | `community_update` |
| `commands` | `command.updated` | — | `commands_update` |
| `dms` | `dm.created`, `dm.closed` | capability `dms` | `dm_open`, `dm_close` |
| `voice` | `voice.joined`, `voice.updated`, `voice.left` | — | `voice_state_update` |
| `invites` | `invite.created`, `invite.used` | capability `members`, and only to a bot holding `MANAGE_INVITES` | `invite_create`, `invite_use` |
| `automod` | `automod.alert`, `automod.rules_updated` (zaun:bot 1.1 hosts) | — (an alert reaches a bot that can view its alert channel; rule changes, a bot holding `MANAGE_COMMUNITY`) | `automod_action` (feature `json`) for alerts, `raw` for the rest (see [AutoMod](#automod)) |

**Member names.** `member.joined` carries the name a member joined with, and `member.updated`
(`member_update`, `guildMemberUpdate`) comes whenever a display name changes: the member renamed
itself, a moderator with `MANAGE_NICKNAMES` renamed it, or the host renamed a bot after an
update. A custom status change sends `member.updated` too, with the same name (the member
record carries no status), so a bot that acts on names compares with the name it last saw. The
host batches member events per community: the first after a quiet interval goes at once, later
ones wait for the next batch, at most 3 s. The `word-filter` example checks names this way.

Anything without a typed handler (for example `channel.reordered`) arrives in `raw` with
its wire type and JSON body. A bot only ever sees events for channels it can view.

From `zaun:bot@0.5.0`:

- **Edits carry the old text.** `message_update(ctx, old_content, message)` (TypeScript:
  `messageUpdate(oldMessage, newMessage)`, with `oldMessage.content`) gets the text before the
  edit, kept by the host, only when the bot reads the message whole (capability
  `message_content`, or the bot's own message, one that mentions it, or a DM); `None`
  otherwise (TypeScript: the cached copy's text, or empty).
- **Bans.** A banned member also leaves (`member_remove`); `member.banned` adds who banned
  them (`by`, `None` when the host did) and the reason.
- **Voice.** The three `voice.*` types are one handler, with the member's voice channel
  (`None` once they left; a move is a leave, then a join) and their mute and deafen flags.
  They concern any member in a voice channel the bot can see; the bot's own stay and player
  are [`voice_event`](voice-and-music.md).
- **Invitations** never carry the invitation's link.

**Who it is about (zaun:bot 1.2).** On a host after zaun-host 0.11.0, message and reaction
events come with the member they name (a message's author, a reaction's member: id, bot id,
display name, roles), through the `event-members` export. The SDKs keep it in their member
cache before the handler runs, so `msg.author().is_bot()` / `message.author.bot` needs no host
call ([members](members.md)).

**Message content.** Without the `message_content` capability, message events of other
members arrive with empty content, no embeds and no attachments, except messages that mention
the bot, reply to it, or are in a direct message with it. Every member can see on the bot card
whether a bot reads all messages.

**Encrypted channels.** In an end-to-end encrypted channel (zaun:bot 1.3) message events carry
metadata only, with `message_content` too: empty content, no embeds or components, no `before`.
Check `channel.is_encrypted()` / `channel.isEncrypted()` before treating empty content as
empty ([encrypted channels](concepts.md#encrypted-channels)).

**Deletions.** A bot holding `message_content` always gets `message.deleted` and
`messages.bulk_deleted` (`message_delete`, `message_delete_bulk`), whatever its `events`
say. That includes the host's own bulk deletion when a channel's retention removes messages. A
bot that keeps message content (in its storage or anywhere else) **must** drop what those events
name, and must respect a channel's `retention` for anything it keeps from history it read
itself. The channel record carries it from `zaun:bot@0.3.0`: `retention.max_age_s` and
`max_count` in Rust (`Option<u64>`), `retention.maxAgeS` and `maxCount` in TypeScript (`bigint`).

## Handlers

A bot implements [`EventHandler`](../crates/zaun-bot/src/handler/trait_def.rs): one method per
event, each with a default that does nothing. `ready` always runs first, once the bot's
connection is up, with its own ids and community. Every handler gets the bot's
[`Context`](../crates/zaun-bot/src/events.rs) and the objects the event is about, which act on
their own, and returns `zaun_bot::Result`: `?` works on every call. An error is logged (from
`interaction_create`, the invoker sees its sentence).

```rust
use zaun_bot::prelude::*;

#[derive(Default)]
struct Greeter;

impl EventHandler for Greeter {
    fn message_create(&mut self, ctx: &Context, message: Message) -> Result {
        if ctx.is_me(&message.author_id) {
            return Ok(()); // never answer yourself
        }
        if message.content.contains("hello") {
            message.react("👋")?;
            message.reply("Hello!")?;
        }
        Ok(())
    }

    fn direct_message(&mut self, ctx: &Context, message: Message) -> Result {
        if !ctx.is_me(&message.author_id) {
            ctx.send(&message.channel_id, "Thanks for writing.")?;
        }
        Ok(())
    }

    fn member_add(&mut self, _: &Context, member: Member) -> Result {
        member.send("Welcome!")?; // capability `dms`
        Ok(())
    }
}

export_bot!(Greeter);
```

TypeScript: `client.on(name, (...args) => …)` with the event names below. The objects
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

| Rust handler (`EventHandler`) | TypeScript event |
|---|---|
| `ready` | `ready` (`init` fires earlier, when the instance starts) |
| `start` / `config_update` | `init` / `config`: the instance started, or the owner changed its [configuration](manifest.md#configuration-config) (always delivered, no `events` entry needed) |
| `message_create` / `direct_message` / `message_update` / `message_delete` / `message_delete_bulk` | `messageCreate` / `messageUpdate(old, new)` / `messageDelete` / `messageDeleteBulk` (messages carry `isDM`) |
| `reaction_add` / `reaction_remove` | `messageReactionAdd` / `messageReactionRemove` (`reaction, user`) |
| `member_add` / `member_update` / `member_remove` | `guildMemberAdd` / `guildMemberUpdate(old, new)` / `guildMemberRemove` |
| `removed` | `guildDelete(community, reason)` (this bot was kicked or banned) |
| `member_roles_update` / `member_timeout` | `guildMemberUpdate` (`newMember.roles`, `newMember.communicationDisabledUntilTimestamp`) |
| `ban_add` / `ban_remove` | `guildBanAdd` / `guildBanRemove` |
| `voice_state_update` | `voiceStateUpdate(old, new)` |
| `invite_create` / `invite_use` | `inviteCreate` / `inviteUse` |
| `channel_*` / `role_*` (`create`, `update`, `delete`) | `channelCreate` / `channelUpdate` / `channelDelete`, `roleCreate` / `roleUpdate` / `roleDelete` |
| `typing_start`, `presence_update` | `typingStart`, `presenceUpdate(old, new)` |
| `community_update`, `commands_update` | `guildUpdate(old, community)`, `commandsUpdate` |
| `dm_open` / `dm_close` | `dmCreate` / `dmDelete` |
| `automod_action` | `autoModerationActionExecution` |
| `raw` | `raw` |
| `interaction_create`, `timer`, `voice_event`, `review` | `interactionCreate`, `timer`, the voice events, `onReview` |

Members and messages carry their own actions, in events, interactions (`cmd.member()`,
`click.message()`, resolved options such as `cmd.option("user").member()?`) and reads (Rust:
`ctx.community().members().fetch(id)?`, `ctx.channel(id).messages().history(None, 50)?`;
TypeScript: `client.community.members.fetch(id)`, `channel.messages.fetch()`):

| Rust | TypeScript | Does |
|---|---|---|
| `member.send(reply)` | `member.send(payload)` | a direct message (capability `dms`) |
| `member.kick(reason)` | `member.kick(reason?)` | removes them (`KICK_MEMBERS`) |
| `member.timeout(until, reason)`, `timeout_for(duration, reason)`, `remove_timeout(reason)` | `member.timeout(ms \| null, reason?)` (for `ms` from now), `disableCommunicationUntil(until)` | times them out (`TIMEOUT_MEMBERS`) |
| `member.ban(reason, delete_message_seconds)` | `member.ban({ reason?, deleteMessageSeconds? })` | bans them (`BAN_MEMBERS`) |
| `member.set_nickname(name)` | `member.setNickname(name)` | renames them, 1–32 characters (`MANAGE_NICKNAMES`) |
| `member.roles().add(id)` / `remove(id)` / `has(id)` | `member.roles.add(id)` / `remove(id)` / `has(id)` | roles (`MANAGE_ROLES`) |
| `member.is_bot()` | `member.user.bot` | whether it is a bot |
| `message.reply(reply)` | `message.reply(payload)` | answers in the same channel |
| `message.react(emoji)` / `unreact(emoji)`, `message.reactions()` | `message.react(emoji)` / `message.reactions.resolve(emoji).users.remove()` | reactions |
| `message.edit(reply)` / `delete()` | `message.edit(payload)` / `delete()` | the bot's own messages (or any, with `MANAGE_MESSAGES`, for delete) |
| `message.pin()` / `unpin()` | `message.pin()` / `unpin()` | pins and unpins it (`PIN_MESSAGES`, `zaun:bot@0.6.0`) |

TypeScript objects keep the WIT record in `raw` and read it through getters
(`id`, `displayName`, `content`, `joinedTimestamp`, `createdTimestamp`, …). From `zaun:bot@0.5.0` a
member also carries its custom status (`status_text`, `status_emoji`; TypeScript
`member.customStatus`).

The context is the bot itself, for when you hold only an id:

| `Context` | Does |
|---|---|
| `send(channel_id, message)` | posts a message (`CreateMessage::from(..).reply_to(id)` for a reply) |
| `channel(id)` | a channel handle: `send`, `messages()` (`fetch`, `history`, `pins`, `bulk_delete`), `fetch`, `edit`, `delete` |
| `dm(member_id, message)` | sends a direct message ([direct messages](direct-messages.md)) |
| `community()` | the community's managers: `members()`, `channels()`, `roles()`, `invites()`, `emojis()`, `stickers()`, `bans()`, `automod()` |
| `log()` | the bot's log: `info`, `warn`, `error`, `debug` |
| `is_me(member_id)`, `mentions_me(&message)` | whether that is the bot itself; whether a message mentions it |
| `me()` | the `ready` identity (`None` before `ready`) |

To fetch a message by id and act on it: `ctx.channel(id).messages().fetch(&message_id)?`, then
`.react(..)`, `.delete()`, ….

TypeScript has no context: `client.channels.fetch(id)`, then `channel.send(..)` once
`channel.isTextBased()`; `channel.messages.react(id, emoji)` / `delete(id)`;
`client.users.fetch(id)`, then `user.send(..)` for a DM; `client.user` is the bot itself.

To see every event before its handler, implement `before_event(ctx, &event)` (a `Cache` is fed
there: `self.cache.apply(event)`); the typed handler still runs after it.

Handlers run one at a time, so keep them short; long work blocks the bot's next events and
interactions. Every call is an ordinary command on the bot's member, checked by the host's
permission engine.

## Moderation

Bans, bulk deletion and the audit log (`zaun:bot@0.5.0`). Each is a command on the bot's
member: the host checks the permission and that the bot ranks above the member it acts on.

| Rust | TypeScript | Does |
|---|---|---|
| `ctx.community().bans().create(id, reason, delete_message_seconds)`, `member.ban(reason, delete_message_seconds)` | `community.bans.create(id, { reason?, deleteMessageSeconds? })` | bans (`BAN_MEMBERS`); deletes their messages of the last ≤ 604 800 s |
| `ctx.community().bans().remove(id, reason)` | `community.bans.remove(id, reason?)` | lifts a ban; only above whoever banned, so a bot cannot lift its own bans |
| `channel.messages().bulk_delete(&ids)` | `channel.bulkDelete(ids)` | deletes many messages (`MANAGE_MESSAGES`), 100 per host call; returns the ids deleted |
| `zaun_bot::moderation::purge(channel_id, n, filter)`, `cmd.context().purge(n, filter)` (the interaction's channel) | `channel.messages.purge(n, filter?)`, `channel.bulkDelete(n, filter?)` | the `n` newest messages `filter` keeps: reads history 100 at a time and bulk-deletes the matches |
| `ctx.community().audit_log(before, limit, action, actor)` | `community.fetchAuditLogs({ before?, limit?, type?, user? })` | audit-log entries, newest first (`VIEW_AUDIT_LOG`); never message content |

`channel.messages()` works on any channel handle: `ctx.channel(id)`, `cmd.channel()`,
`message.channel()`. The
low-level calls are `zaun_bot::raw::community::ban` / `unban` / `set_display_name` and
`zaun_bot::raw::messages::bulk_delete` in Rust; in TypeScript, `community.setDisplayName(id, name)` and
the rest from `@zaun/bot/raw`.

```rust
// `/purge count:20` in a slash command: the invoker's last 20 messages here.
let me = cmd.member().member_id.clone();
cmd.context().purge(20, |m| m.author_id == me)?;
```

```ts
await channel.messages.purge(50, (m) => m.author.id === spammer);
```

## Pins

Pinning (`zaun:bot@0.6.0`). Each is a command on the bot's member, checked as for any member.

| Rust | TypeScript | Does |
|---|---|---|
| `message.pin()`, `channel.messages().pin(id)` | `channel.messages.pin(id)`, `message.pin()` | pins a message (`VIEW_CHANNEL` + `PIN_MESSAGES` in the channel) |
| `message.unpin()`, `raw::messages::unpin(channel, id)` | `channel.messages.unpin(id)`, `message.unpin()` | unpins it (the same bits) |
| `channel.messages().pins(before, limit)` | `channel.messages.fetchPins({ before?, limit? })`, `fetchPinned()` (all) | the channel's pins, newest first, 1–50 a page (`VIEW_CHANNEL` + `READ_MESSAGE_HISTORY`) |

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
// A "Pin" message command (right-click a message → Apps → Pin). With only the message's id,
// the channel's messages pin it without fetching it first.
fn interaction_create(&mut self, _: &Context, interaction: Interaction) -> Result {
    if let Interaction::Command(cmd) = interaction
        && let Some(id) = cmd.target_id()
    {
        let text = match cmd.channel().messages().pin(id) {
            Ok(()) => "Pinned.".to_owned(),
            Err(e) => format!("Could not pin: {}", e.code),
        };
        cmd.reply(CreateReply::new().content(text).ephemeral(true))?;
    }
    Ok(())
}
```

## AutoMod

The `automod` event group comes from hosts that run zaun:bot 1.1 (zaun-host 0.10.0). Its
events have no typed case in the WIT (the event type is frozen at 1.0), so they arrive as
`other`, with the wire type and its JSON body. The SDKs read alerts for you: Rust's
`EventHandler::automod_action` (feature `json`) gets each one as an `AutomodAlert`;
TypeScript's `autoModerationActionExecution`. Rule changes arrive in `raw` in both
(TypeScript also emits `autoModerationRuleCreate` / `Update` / `Delete`).

- `automod.alert`: a rule matched, on the stream of the text channel its `alert` action names,
  so only a bot that can view that channel gets it. Body: `rule_id`, `rule_name`, `trigger`
  (its kind), `member_id`, `source` (`message`, `edit`, `display_name`, `status`, `join`),
  `source_channel_id?`, `message_id?`, `matched` (at most 100 characters of the matched text),
  `actions` (the rule's action kinds), `timeout_until?`. **Without `message_content`,
  `matched` is empty.**
- `automod.rules_updated`: `rule_id` and `rule?` (the rule as it is now; absent once deleted),
  to bots holding `MANAGE_COMMUNITY`.

```rust
use zaun_bot::automod_alert::AutomodAlert;
use zaun_bot::types::RawEvent;

fn automod_action(&mut self, ctx: &Context, alert: AutomodAlert) -> Result {
    ctx.log().info(format!("{} matched {}", alert.rule_name, alert.member_id));
    Ok(())
}

fn raw(&mut self, _: &Context, event: RawEvent) -> Result {
    if event.kind == "automod.rules_updated" {
        // serde_json::from_str(&event.json) with the fields above.
    }
    Ok(())
}
```

```ts
client.on('autoModerationActionExecution', (alert) => {
  client.log.info(`${alert.ruleName} matched ${alert.userId}: ${alert.matchedContent}`);
});
```

Rules are managed with the `automod` interface ([moderation](moderation.md#automod-automod)).
