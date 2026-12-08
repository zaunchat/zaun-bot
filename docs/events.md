# Events

Beyond its own commands and components, a bot can follow what happens in the community:
messages, reactions, members joining, channels and roles changing, typing, presence, and its
direct messages. It gets only what its manifest asks for, and some groups need a capability the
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
| `members` | `member.joined`, `member.updated`, `member.left`, `member.removed`, `member.roles_updated`, `member.timed_out` | capability `members` | `on_member_join`, `on_member_update`, `on_member_leave`, `on_removed`, `on_member_roles_update`, `on_member_timeout` |
| `channels` | `channel.created`, `channel.updated`, `channel.deleted`, `channel.reordered` | — | `on_channel_create`, `on_channel_update`, `on_channel_delete` |
| `roles` | `role.created`, `role.updated`, `role.deleted`, `role.reordered` | — | `on_role_create`, `on_role_update`, `on_role_delete` |
| `typing` | `signal.typing` | — | `on_typing_start` |
| `presence` | `signal.presence` | capability `presence` | `on_presence_update` |
| `community` | `community.updated` | — | `on_community_update` |
| `commands` | `command.updated` | — | `on_commands_update` |
| `dms` | `dm.created`, `dm.closed` | capability `dms` | `on_dm_open`, `on_dm_close` |

**Member names.** `member.joined` carries the name a member joined with, and `member.updated`
(`on_member_update`, `memberUpdate`) comes whenever a display name changes: the member renamed
itself, a moderator with `MANAGE_NICKNAMES` renamed it, or the host renamed a bot after an
update. A custom status change sends `member.updated` too, with the same name (the member
record carries no status), so a bot that acts on names compares with the name it last saw. The
host batches member events per community: the first after a quiet interval goes at once, later
ones wait for the next batch, at most 3 s. The `word-filter` example checks names this way.

Anything without a typed handler (for example `channel.reordered`) arrives in `on_raw` with
its wire type and JSON body. A bot only ever sees events for channels it can view.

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

TypeScript: `bot.on(name, (payload, ctx) => …)`, discord.js-style names, the same
`EventContext` (`send`, `reply`, `react`, `delete`, `dm`, `isMe`):

```ts
import { Bot } from '@zaun/bot';

const bot = new Bot();

bot.on('ready', (me) => bot.log.info(`up as ${me.memberId}`));

bot.on('messageCreate', (message, ctx) => {
  if (ctx.isMe(message.authorId)) return; // never answer yourself
  if (message.content.includes('hello')) {
    message.react('👋');
    message.reply('Hello!');
  }
  if (message.isDM) ctx.send(message.channelId, 'Thanks for writing.');
});

bot.on('memberAdd', (member) => {
  member.send('Welcome!'); // capability `dms`
});

export const { init, onConfigChange, onEvent, onInteraction, onAutocomplete, onTimer, onVoiceEvent, onReview } = bot.exports();
```

| Rust handler | TypeScript event |
|---|---|
| `on_ready` | `ready` (`init` fires earlier, when the instance starts) |
| `on_start` / `on_config` | `init` / `config`: the instance started, or the owner changed its [configuration](manifest.md#configuration-config) (always delivered, no `events` entry needed) |
| `on_message_create` / `_update` / `_delete` / `_delete_bulk` | `messageCreate` / `messageUpdate` / `messageDelete` / `messageDeleteBulk` (messages carry `isDM`) |
| `on_reaction_add` / `_remove` | `messageReactionAdd` / `messageReactionRemove` |
| `on_member_join` / `_update` / `_leave` | `memberAdd` / `memberUpdate` / `memberRemove` |
| `on_removed` | `removed` (this bot was kicked or banned) |
| `on_member_roles_update` / `on_member_timeout` | `memberRolesUpdate` / `memberTimeout` |
| `on_channel_*` / `on_role_*` | `channelCreate` / `channelUpdate` / `channelDelete`, `roleCreate` / `roleUpdate` / `roleDelete` |
| `on_typing_start`, `on_presence_update` | `typingStart`, `presenceUpdate` |
| `on_community_update`, `on_commands_update` | `communityUpdate`, `commandsUpdate` |
| `on_dm_open` / `on_dm_close` | `dmCreate` / `dmDelete` |
| `on_raw` | `raw` |

Members and messages carry their own actions, in events, interactions (`ctx.member`,
`interaction.member`, a component's message, resolved options) and reads
(`community.getMember`, `messages.history`):

| Rust | TypeScript | Does |
|---|---|---|
| `member.send(reply)` | `member.send(payload)` | a direct message (capability `dms`) |
| `member.kick(reason)` | `member.kick(reason?)` | removes them (`KICK_MEMBERS`) |
| `member.timeout(until, reason)` | `member.timeout(until \| null, reason?)` | times them out (`TIMEOUT_MEMBERS`) |
| `member.add_role(id)` / `remove_role(id)` / `has_role(id)` | `member.roles.add(id)` / `remove(id)` / `has(id)` | roles (`MANAGE_ROLES`) |
| `member.is_bot()` | `member.bot` | whether it is a bot |
| `message.reply(reply)` | `message.reply(payload)` | answers in the same channel |
| `message.react(emoji)` / `unreact(emoji)` | `message.react(emoji)` / `unreact(emoji)` | reactions |
| `message.edit(reply)` / `delete()` | `message.edit(payload)` / `delete()` | the bot's own messages (or any, with `MANAGE_MESSAGES`, for delete) |

TypeScript members and messages keep every field of the WIT record (`memberId`,
`content`, ...) and add discord.js's `id`, `joinedTimestamp` and `createdTimestamp`.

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

To see events before the typed handlers, override `on_event(ctx, event)`; call
`zaun_bot::dispatch(self, ctx, event)` to keep the typed handlers too.

Handlers run one at a time, so keep them short; long work blocks the bot's next events and
interactions. Every call is an ordinary command on the bot's member, checked by the host's
permission engine.
