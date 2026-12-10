# Mentions

A Zaun message names who it mentions in its `mentions`: members, roles and `@everyone`. The
host never reads mentions from the text. `<@id>` in the content only *shows* a mention; the
`mentions` list is what notifies. So a bot that repeats what a member typed can never ping
`@everyone` by accident.

| What | Text that shows it | Rust | TypeScript |
|---|---|---|---|
| A member | `<@member_id>` | `mention::member(id)`, `member.mention()` | `userMention(id)` (or `memberMention`), `` `${member}` `` |
| A role | `<@&role_id>` | `mention::role(id)`, `role.mention()` | `roleMention(id)`, `` `${role}` `` |
| Everyone who can see the channel | `@everyone` | `mention::EVERYONE` | `everyoneMention` |

## Sending

Write the text, and name the same people in `mentions`:

```rust
let text = format!("{} and {} are on duty", mention::member(&a), mention::role(&staff));
let message = CreateMessage::from(text).mention_member(a.clone()).mention_role(staff.clone());
ctx.channel(&channel_id).send(message)?;
```

```ts
await channel.send({
  content: `${userMention(a)} and ${roleMention(staff)} are on duty`,
  mentions: { members: [a], roles: [staff] },
});
```

TypeScript's `allowedMentions: { users, roles, parse }` works too, but notifies nobody by
default.

| Rust (`CreateMessage`) | TypeScript (`MessageOptions`) | Meaning |
|---|---|---|
| `.mention_member(id)`, `.mention_members(ids)` | `mentions: { members }` | notify these members |
| `.mention_role(id)`, `.mention_roles(ids)` | `mentions: { roles }` | notify the members with these roles |
| `.mention_everyone()` | `mentions: { everyone: true }` | notify everyone who can see the channel |
| `.mentions(m)` | `mentions: m` | exactly these (`mention::none()` / `{}`: nobody) |
| `.mentions_from_content()` | `mentionsFromContent: true` | also notify whoever the content shows |
| `.silent()` | `silent: true` | deliver without notifying anyone |

Each id counts once; a message mentions at most 50 members and 20 roles. The TypeScript SDK
refuses more before sending (`ZaunValidationError`), the host otherwise (`BAD_REQUEST`).

`mentions_from_content()` / `mentionsFromContent` read `<@id>`, `<@!id>`, `<@&id>` and
`@everyone` from the content (`mention::parse` / `parseMentions` do the same and return the
list). Use them only on text the bot wrote itself, never on text a member gave it, or the bot
would mention whoever that member named.

The host keeps only what the bot may send, without an error:

- `@everyone`, and roles that are not mentionable, need `MENTION_EVERYONE` (in the manifest's
  `permissions`, granted by the owner); a lockdown that disables mass mentions takes it away;
- members who are not in the community, and roles that do not exist, are dropped.

The message as members receive it carries what the host kept.

### Edits

An edit with mentions replaces the message's mentions; an edit without them (`mentions` absent,
no `mention_*` call) leaves them as they were. `.mentions(mention::none())` or `mentions: {}`
clears them. This works for `message.edit` and for interaction edits (`editReply`, `update`).
Naming anyone in an edit needs `SEND_MESSAGES`, as a new message does.

Edits with mentions, mentions in history and the history of a mentioned bot (below) need a
host that keeps mentions with the message ([host requirements](host-requirements.md#9-mentions));
an older host ignores mentions on edits and returns only `everyone` in history.

## Reading

`message.mentions` is what the host honoured: `everyone`, `members` and `roles`.

| Rust (`Mentions`) | TypeScript (`MessageMentions`) | |
|---|---|---|
| `has_member(id)` | `hasMember(id)` | member `id` is named |
| `has_role(id)` | `hasRole(id)` | role `id` is named |
| `includes(member_id, role_ids)` | `includes(memberId, roleIds)` | that member is mentioned: by id, by one of its roles, or by `@everyone` |
| `is_empty()` | `isEmpty()` | nobody is mentioned |
| `ctx.mentions_me(&message)` | `message.mentionsMe()` | the bot is mentioned |

`mentions_me` / `mentionsMe` need the `ready` event (always delivered first). When the message
names roles, they ask the host for the bot's own roles (`community.get-member`); a refusal
counts as not mentioned.

A bot without the `message_content` capability still receives the content of messages whose
`mentions.members` names it (live, in `message.history`, and their edits). A role or `@everyone`
mention does not lift that: the content stays empty, but `mentions` is there.

In an edit event (`message_update` / `messageUpdate`'s new message), `mentions` holds the edit's new
mentions, and is empty when the edit left them unchanged.

See the [welcome-dm example](../examples/rust/welcome-dm/src/lib.rs)
([TypeScript](../examples/ts/welcome-dm/src/index.ts)): it answers a mention in a channel by
mentioning the author back.
