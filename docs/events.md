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
| `messages` | `message.created`, `message.updated`, `message.deleted`, `messages.bulk_deleted` | — | `on_message_create`, `on_message_update`, `on_message_delete`, `on_message_delete_bulk` |
| `reactions` | `reaction.added`, `reaction.removed` | — | `on_reaction_add`, `on_reaction_remove` |
| `members` | `member.joined`, `member.updated`, `member.left`, `member.removed`, `member.roles_updated`, `member.timed_out` | capability `members` | `on_member_join`, `on_member_update`, `on_member_leave`, `on_removed`, `on_member_roles_update`, `on_member_timeout` |
| `channels` | `channel.created`, `channel.updated`, `channel.deleted`, `channel.reordered` | — | `on_channel_create`, `on_channel_update`, `on_channel_delete` |
| `roles` | `role.created`, `role.updated`, `role.deleted`, `role.reordered` | — | `on_role_create`, `on_role_update`, `on_role_delete` |
| `typing` | `signal.typing` | — | `on_typing_start` |
| `presence` | `signal.presence` | capability `presence` | `on_presence_update` |
| `community` | `community.updated` | — | `on_community_update` |
| `commands` | `command.updated` | — | `on_commands_update` |
| `dms` | `dm.created`, `dm.closed` | capability `dms` | `on_dm_open`, `on_dm_close` |

Anything without a typed handler (for example `channel.reordered`) arrives in `on_raw` with
its wire type and JSON body. A bot only ever sees events for channels it can view.

**Message content.** Without the `message_content` capability, message events of other
members arrive with empty content, no embeds and no attachments, except messages that mention
the bot, reply to it, or are in a direct message with it. Every member can see on the bot card
whether a bot reads all messages.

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
            let _ = ctx.react(&message, "👋");
            let _ = ctx.reply_to(&message, "Hello!");
        }
        if is_dm {
            let _ = ctx.send(&message.channel_id, "Thanks for writing.");
        }
    }

    fn on_member_join(&mut self, ctx: EventContext, member: Member) {
        let _ = ctx.dm(&member.member_id, "Welcome!"); // capability `dms`
    }
}

export_bot!(Greeter);
```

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
