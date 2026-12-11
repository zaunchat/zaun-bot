# Members: who wrote it, without asking

A bot often needs to know about the member behind an event: is the author a bot, what is
their name, do they hold a role. Both SDKs answer that from a **built-in member cache**, so a
bot needs no cache of its own and, on a newer host, no host call at all.

```rust
use zaun_bot::prelude::*;

#[derive(Default)]
struct Counter;

impl EventHandler for Counter {
    fn message_create(&mut self, ctx: &Context, msg: Message) -> Result {
        if msg.author().is_bot() {
            return Ok(()); // bots never count
        }
        if msg.author().has_role(MOD_ROLE) { /* … */ }
        let name = ctx.members().display_name(&msg.author_id).unwrap_or_default();
        Ok(())
    }
}
```

```ts
client.on('messageCreate', (message) => {
  if (message.author.bot) return; // bots never count
  const members = client.community.members;
  if (members.hasRole(message.author.id, MOD_ROLE)) { /* … */ }
  const name = members.displayName(message.author.id);
});
```

## Where the answers come from

1. **The event itself (zaun:bot 1.2, zaun-host after 0.11.0).** The host hands a bot each
   message's author and each reaction's member with the event: member id, bot id for bots,
   display name and roles, what every member sees beside a message. It needs no capability. The
   SDK keeps them in the cache before your handler runs, so `msg.author().is_bot()` /
   `message.author.bot` makes **no host call**.
2. **What the bot saw.** Member events (`member_add`, `member_update`, roles, leaves and bans,
   when the manifest asks for the `members` group), interactions (the invoker and the members a
   command or select resolved) and fetches fill the cache too, and role deletions are applied
   to it.
3. **The host, once.** On a miss, the cache asks `community.get_member` once. That needs the
   `members` capability for a member the bot has not seen. A refusal is remembered as "unknown"
   until the entry expires, so a bot without `members` does not ask again on every message.
   Unknown counts as a person.

On an older host, step 1 is skipped and the rest works as before.

## Freshness and size

- At most **5 000** members are kept; the least recently used go first.
- An entry is trusted for **10 minutes** after the host last vouched for it (an event, an
  interaction or a fetch). After that, `display_name`, `has_role`, `permissions` and `fetch`
  ask the host again.
- Whether a member is a bot never changes, so `is_bot` answers from an entry of any age.
- A new connection (`ready`) empties it.

Change the limits in `start` (Rust) or the client's options (TypeScript):

```rust
ctx.members().configure(20_000, 60_000); // capacity, ttl in ms
```

```ts
const client = new Client({ cache: { members: 20_000, memberTtl: 60_000 } });
```

## The calls

| Need | Rust (`ctx.members()` or `msg.author()`) | TypeScript (`client.community.members`) |
|---|---|---|
| Bot or person | `is_bot(id)`, `msg.author().is_bot()`, `reaction.member().is_bot()` | `isBot(id)`, `message.author.bot` |
| Display name | `display_name(id) -> Option<String>` | `displayName(id)` (`null` when unknown), `user.username` (no host call) |
| Holds a role | `has_role(id, role)` | `hasRole(id, roleId)` |
| What the roles grant (an estimate: no owner, no channel overrides) | `permissions(id)` | `permissionsOf(id)` |
| What is known, no host call | `summary(id)`, `get(id)` (a whole record) | `summary(id)`, `cache.get(id)` |
| The whole member | `fetch(id)` (cached while trusted) | `fetch(id)` (cached while trusted; `{ force: true }` asks the host) |
| Forget | `forget(id)`, `clear()` | `forget(id)` |

For the host's own answer on permissions (the owner, overrides and timeouts included), use
`member.permissions_in(channel)` / `member.permissionsIn(channel)`; the host checks every call
anyway.

## For SDK authors: the `event-members` export

zaun:bot 1.2.0 adds an exported interface, `event-members`, with one function:
`on-event(event, members: list<member-summary>)`. It lives in the world `bot-sdk`, which is
`bot` plus that export; the SDKs build `bot-sdk`, hosts bind `bot`. A host that knows it
calls it instead of the world's `on-event` (for every event; most name nobody, so the list is
empty). An older host never looks for it. Exporting it does not change a bot's minimum world,
which comes from its imports, so a bot built with this SDK still installs on every 1.x host.
