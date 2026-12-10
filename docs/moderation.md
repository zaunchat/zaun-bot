# Moderation (zaun:bot 1.1)

Roles, voice moderation, AutoMod, invitations, the audit log by target, and others'
reactions. Bans, timeouts, kicks, bulk deletion and pins (1.0) are in
[events](events.md#moderation).

Every call is the protocol command named below, sent on the bot's own member: the host's
permission engine checks the permission, the hierarchy (the bot must rank above the role or
member it acts on), lockdowns and rate limits, and writes the audit entry, exactly as for any
member. A refusal is a `host-error` (`ZaunError` in TypeScript): `FORBIDDEN` (detail
`hierarchy` when the bot ranks too low), `NOT_FOUND`, `CONFLICT`, `RATE_LIMITED`, …. Ask for
the permissions in the manifest's `permissions`; no new capability exists.

These are raw calls, named as in the WIT: `zaun_bot::<interface>::<function>` in Rust and
`<interface>.<function>` (camelCase) from `@zaun/bot/raw` in TypeScript (also `raw.<interface>`
from `@zaun/bot`; the object layer wraps them too, see [objects](objects.md)). A bot that
imports any of them needs a host that runs zaun:bot 1.1.0
([host requirements](host-requirements.md#13-zaunbot-110)).

## Roles (`roles`)

| Rust | TypeScript | Command | Needs |
|---|---|---|---|
| `roles::create(&NewRole)` | `roles.create({ name, color?, hoist?, mentionable?, permissions? })` | `role.create` | `MANAGE_ROLES` |
| `roles::edit(id, &RoleEdit)` | `roles.edit(id, { name?, color?, hoist?, mentionable?, permissions? })` | `role.update` | `MANAGE_ROLES`, role below the bot's top role |
| `roles::delete(id)` | `roles.delete(id)` | `role.delete` | the same |
| `roles::reorder(&[RolePosition])` | `roles.reorder([{ roleId, position }])` | `role.reorder` | the same; positions below the bot's top role |

- A new role sits just above `@everyone`; a name is 1–100 characters; `color` is
  `0x000000`–`0xFFFFFF`. At most 250 roles in a community.
- A role's permissions may hold only bits the bot holds itself, and never `MANAGE_BOTS`
  (only the owner gives it). `@everyone` takes only `permissions` in an edit.
- In `RoleEdit`, `None` keeps a field; `color: Some(None)` clears it. TypeScript: leave a field
  out to keep it, `color: null` clears it.
- Position 0 is `@everyone`'s; moving a role at or above the bot's top role is `FORBIDDEN`
  (`hierarchy`). Deleting a role takes it from every member.

## Voice moderation (`voice-moderation`)

| Rust | TypeScript | Needs |
|---|---|---|
| `voice_moderation::mute(member, muted)` | `voiceModeration.mute(member, muted = true)` | `MUTE_MEMBERS` in the member's voice channel |
| `voice_moderation::deafen(member, deafened)` | `voiceModeration.deafen(member, deafened = true)` | `DEAFEN_MEMBERS` there |
| `voice_moderation::move_(member, channel)` | `voiceModeration.move(member, channel)` | `MOVE_MEMBERS` in both channels; the member needs `CONNECT` in the new one |
| `voice_moderation::disconnect(member)` | `voiceModeration.disconnect(member)` | `MOVE_MEMBERS` |

All four are `voice.moderate`, audited as such, and need the bot above the member.
`NOT_FOUND` when the member is in no voice channel. (`move` is a Rust keyword, hence
`move_`.)

## AutoMod (`automod`)

| Rust | TypeScript | Command |
|---|---|---|
| `automod::list()` | `automod.list()` | `automod.rules.list` |
| `automod::create(&NewAutomodRule)` | `automod.create(rule)` | `automod.rules.create` |
| `automod::edit(id, &AutomodRuleEdit)` | `automod.edit(id, edit)` | `automod.rules.update` |
| `automod::delete(id)` | `automod.delete(id)` | `automod.rules.delete` |

- All need `MANAGE_COMMUNITY`. At most **10 rules** (`CONFLICT`, `limit_reached`).
- Triggers: `keyword` (words with Discord's `*` wildcards, regular expressions in the host's
  linear-time dialect, `allow` exceptions), `mention-spam` (more than 1–50 unique mentions),
  `links` (every link, or links to listed domains and their subdomains, minus `allow`) and
  `member-profile` (display names and custom status text). An edit keeps the trigger's kind.
- Actions, 1–3, each kind once: `block` (with an optional message of at most 150 characters),
  `alert` (posts `automod.alert` in a text channel), `timeout` (1 s to 28 days).
- Rule changes and matches arrive as `other` events in the `automod` group
  ([events](events.md#automod)).

## Invitations (`invites`)

| Rust | TypeScript | Command | Needs |
|---|---|---|---|
| `invites::create(&NewInvite)` | `invites.create({ channelId?, maxUses?, maxAgeS? })` | `invite.create` | `CREATE_INVITES` |
| `invites::list(after, limit)` | `invites.list({ after?, limit? })` | `invite.list` | `MANAGE_INVITES` |
| `invites::revoke(id)` | `invites.revoke(id)` | `invite.revoke` | `MANAGE_INVITES` for another member's |
| `invites::uses(id, after, limit)` | `invites.uses(id, { after?, limit? })` | `invite.uses` | `MANAGE_INVITES` |

- Pages are 1–100, in id order after `after` (TypeScript default 100). `list` carries no links.
- `create` returns the invitation's `link`: it lets people join. Post it only where the bot
  means to, and never write it to logs.
- `uses` counts pending requests; an invitation with `requires-approval` admits people only
  after a moderator approves them. The `invite.used` event (1.0, group `invites`) says which
  invitation a new member came through.

## The audit log by target (`audit::query`)

| Rust | TypeScript | Command | Needs |
|---|---|---|---|
| `audit::query(&AuditQuery)` | `audit.query({ before?, limit?, action?, actor?, target? })` | `audit.list` with `target_id` | `VIEW_AUDIT_LOG` |

`audit::list` (1.0) with one more filter: `target`, the id as an entry's `target-id` gives
it ("who changed this role?"). Newest first, 1–100 a page (TypeScript default 50); entries
about channels the bot cannot see are left out, and entries never carry message content.

## Others' reactions (`reactions`)

| Rust | TypeScript | Command | Needs |
|---|---|---|---|
| `reactions::list(channel, message, emoji, after, limit)` | `reactions.list(channel, message, emoji, { after?, limit? })` | `reaction.list` | `VIEW_CHANNEL` + `READ_MESSAGE_HISTORY` |
| `reactions::remove(channel, message, emoji, member)` | `reactions.remove(channel, message, emoji, member)` | `reaction.remove` with `member_id` | `MANAGE_MESSAGES`; never the owner's |
| `reactions::clear(channel, message, emoji)` | `reactions.clear(channel, message, emoji?)` | `reaction.clear` | `MANAGE_MESSAGES` |

`list` returns member ids in id order after `after`, 1–100 a page (TypeScript default 100).
`clear` removes every reaction on the message, or every one with `emoji`; each goes out as a
`reaction.removed` event. The bot's own reactions stay `messages::react` / `unreact`.
