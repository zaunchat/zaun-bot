# Messages, members and the community (zaun:bot 1.1)

Reads that 1.0 lacked (one message, attachment bytes, search, members by name or role,
effective permissions, the community's settings) and custom emoji and stickers. Each is the
protocol command named below on the bot's own member, under the same visibility rules as a
member's: the bot only ever reads channels it can view, under their history rules. Refusals
are `host-error`s (`ZaunError` in TypeScript). Moderation calls are in
[moderation](moderation.md); presence reads in [presence](presence.md#reading-presence-zaunbot-11).

The TypeScript calls below come from `@zaun/bot/raw` (or `raw.` from `@zaun/bot`); the object
layer's methods for them are in [objects](objects.md#zaunbot-11-in-the-object-layer).

A bot that imports any of these needs a host that runs zaun:bot 1.1.0
([host requirements](host-requirements.md#13-zaunbot-110)).

## One message (`messages::get`)

| Rust | TypeScript | Command | Needs |
|---|---|---|---|
| `messages::get(channel, message)` | `messages.get(channel, message)` (a `Message`) | `message.get` | `VIEW_CHANNEL` + `READ_MESSAGE_HISTORY` |

The message as `history` returns it. `NOT_FOUND` for a message the bot may not read under the
history rules, a deleted one, or one in another channel. Without `message_content` its
content is empty unless it concerns the bot (its own, one naming it or replying to it, or in
a DM with it), as in `history`.

## Attachment bytes (`attachments`)

| Rust | TypeScript | Needs |
|---|---|---|
| `attachments::download(channel, attachment)` | `attachments.download(channel, attachment)` | the whole file, up to **16 MiB** (`PAYLOAD_TOO_LARGE` beyond) |
| `attachments::read(channel, attachment, offset, length)` | `attachments.read(channel, attachment, offset, length)` | `length` (1 B to **4 MiB**) bytes from `offset`; fewer at the end, none past it |

- `attachment.download`, only of a message the bot may read under the history rules, and,
  without `message_content`, only of one that concerns it; `NOT_FOUND` otherwise.
- The host serves the copy it keeps, which it checked against the attachment's size and
  SHA3-256 when it received it. Since zaun-host 0.7.0 members' uploads are relay-only unless kept: such a file is
  `UNSUPPORTED` with detail `relay_only` (see [Not in 1.1](zaun-bot-1.1.md#not-in-11)).

## Search (`search::messages`)

| Rust | TypeScript | Command | Needs |
|---|---|---|---|
| `search::messages(&SearchQuery)` | `search.messages({ content?, authorIds?, … })` | `message.search` | capability `message_content` (`NOT_GRANTED` otherwise) |

- Filters: `content` (up to 256 characters: words, `"phrases"`, `prefix*`), `author-ids`,
  `mentions`, `has` (all of `link`, `embed`, `file`, `image`, `video`, `sound`, `sticker`),
  `channel-ids` (empty: every channel the bot may read), `author-type` (`member` or `bot`),
  `before` / `after` (exclusive times), `sort` (`newest`, `oldest`, `relevance`).
- 1–25 results a page (default 25). The page has `total` (counted up to the host's cap,
  `total-capped` when it stopped there) and `next`: pass it as `cursor` with the same query.
- It needs `message_content` because a match reveals text, whatever the content shown.

## Members by name or role (`community`)

| Rust | TypeScript | Command | Needs |
|---|---|---|---|
| `community::search_members(prefix, limit)` | `community.searchMembers(prefix, limit = 25)` | `member.list` with `query` | capability `members` |
| `community::members_with_role(role, after, limit)` | `community.membersWithRole(role, { after?, limit? })` | `member.list` with `role_id` | capability `members` |

`search_members` matches display names starting with `prefix` (1–32 characters,
case-insensitive). Both return 1–100 members in id order; `members_with_role` pages by `after`.

## Effective permissions (`access`)

| Rust | TypeScript | Command |
|---|---|---|
| `access::permissions_of(member, channel)` | `access.permissionsOf(member, channel?)` | `member.permissions` |
| `access::my_permissions(channel)` | `access.myPermissions(channel?)` | `member.permissions` for the bot |

The permissions the host's engine would check: roles, channel overrides, timeouts and
lockdowns, in a channel the bot can see or community-wide (`None`). A bot may always ask for
its own (`my_permissions`); another member's need capability `members`. The result is a `u64` / `bigint`: test bits
with `Permissions` ([SDK helpers](sdk-helpers.md)).

## The community's settings (`community-settings`)

| Rust | TypeScript | Command | Needs |
|---|---|---|---|
| `community_settings::get()` | `communitySettings.get()` | `community.get` | — |
| `community_settings::edit(&CommunityEdit)` | `communitySettings.edit({ systemChannelId?, defaultSlowmodeS? })` | `community.update` | `MANAGE_COMMUNITY` |

`get` gives the name, description, icon hash, languages, categories and rules (from the
owner's signed descriptor), the owner, the admitted member count, the system channel, the
default slowmode and `review-failure` (`open` or `closed`). `edit` changes only the system
channel (`Some(None)` / `null` clears it) and the default slowmode (0–21 600 s). The name,
description and icon are the owner's signed descriptor and `review-failure` is the owner's
setting: no bot changes them.

## Custom emoji and stickers (`expressions`)

| Rust | TypeScript | Command | Needs |
|---|---|---|---|
| `expressions::list()` | `expressions.list()` | the snapshot's `expressions` | — |
| `expressions::create(&NewExpression)` | `expressions.create(expression)` | `expression.upload`, then `expression.create` | `MANAGE_EXPRESSIONS` |
| `expressions::edit(id, &ExpressionEdit)` | `expressions.edit(id, { name?, description?, tag? })` | `expression.update` | `MANAGE_EXPRESSIONS` |
| `expressions::delete(id)` | `expressions.delete(id)` | `expression.delete` | `MANAGE_EXPRESSIONS` |

- An emoji's name is `[a-z0-9_]`, 2–32; a sticker's is 2–32 characters, with an optional
  description (1–100) and `tag` (one Unicode emoji).
- The image is `image/png` (APNG included), `image/gif` or `image/webp`, and the bytes must be
  that type, within the host's size cap for the kind.
- In an edit, a sticker's `description` and `tag` take `Some(None)` / `null` to remove them.
