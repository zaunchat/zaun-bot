# Concepts

## A bot is a member the host runs

When a bot is installed in a community, the host:

1. verifies the package (signature and hashes, [packaging](packaging-and-updates.md));
2. creates a **member** for it, with its own composite (ML-DSA-65 + Ed25519) member key kept on
   the host, and a visible BOT marker;
3. creates a **managed role** holding exactly the granted permission bits, and gives it to the
   bot;
4. starts the component in a sandbox and connects it to the community engine **in-process**.

From then on the bot acts through ordinary protocol commands (`message.send`,
`interaction.respond`, …). The host's permission engine checks every one of them exactly as it
checks a human member's. There is no bot shortcut.

## Who installs: only the owner

Only whoever controls the host can install, update, grant, enable, disable or remove a bot:

- the **operator**, on the host's command line (`zaun-host bot …`);
- the **community owner**, over the protocol (`bot.install` and friends).

No permission bit delegates this; not even `ADMINISTRATOR`. The operator's `[bots]`
configuration is a ceiling: for example, if the operator turned network access off, no owner can
grant it.

## Grants

What a bot may do is the intersection of:

- what its [manifest](manifest.md) asks for;
- what the installer chose to grant;
- the operator's ceiling.

Grants are **permission bits** (through the managed role) and **capabilities**:

| Capability | Meaning |
|---|---|
| `message_content` | receive the text of messages that do not mention it (privileged) |
| `members` | list and fetch members beyond those it sees in events |
| `presence` | receive online-status events |
| `timers` | schedule timers |
| `attachments` | upload files for its messages |
| `voice` | join voice channels and play audio ([voice and music](voice-and-music.md)) |
| `storage_bytes` | size of its private key-value store |
| `network` | the internet hosts it may contact over HTTPS |

Without `message_content`, the host blanks the content, embeds and attachments of messages
delivered to the bot, except messages that mention it, reply to it, or that it wrote.
Interactions always arrive whole. A bot with `message_content` always gets message deletions,
and must drop any content it kept when they arrive ([events](events.md#asking-for-events)).

## Encrypted channels

A text or announcement channel can be created **end-to-end encrypted** (zaun:bot 1.3). Its
messages are encrypted between the members who may view it; the host stores only ciphertext and
cannot read them. The setting is fixed when the channel is created.

A bot the host runs is inside the host, so it never holds an encrypted channel's keys, whatever
it is granted (`message_content` included). In an encrypted channel the bot:

- **sees metadata only.** `message-created` and `message-updated` arrive with empty `content`,
  no embeds and no components, and no `before`; `history`, `get` and `pins` return the same.
  The author, time, mentions, reply, attachment ids, reactions and pins stay. Attachment bytes
  are encrypted by their uploader, so the bot cannot read them either.
- **cannot write.** `messages.send` and `messages.edit` there are refused with `BAD_REQUEST`,
  detail `sealed` (`HostError::is_encrypted_channel()` in Rust, `isEncryptedChannel()` in
  TypeScript), as is an interaction response or follow-up that would post in the channel.
  Ephemeral responses go to the invoker only, so they still work.
- **is never asked to review.** The host cannot read the posts, so `on-review` is not called for
  them.
- **can still manage the channel**: rename it, move it, change its overrides, delete it, pin and
  react.

Ask whether a channel is encrypted with `channels.encrypted(channel-id)` (`channel.is_encrypted()`
in Rust, `channel.isEncrypted()` in TypeScript); a bot that reads or answers messages should check
it before treating empty content as empty. A bot with `MANAGE_CHANNELS` creates one with
`channels.create-encrypted` (`NewChannel::create_encrypted()`, `channels.create({ …, encrypted:
true })`).

A bot that must read an encrypted channel has to be an [external bot](#external-bots): a client
that holds keys like any member.

## Transparency: the bot card

Every member can open any bot's **card**: name, publisher, version, signed or not, state, its
permissions, whether it can read message content, the hosts it may contact, its storage and its
events. Every install, update, grant change, disable and removal is announced to every member and
written to the audit log. Clients mark bots wherever a name appears.

## Lifecycle

| State | Meaning |
|---|---|
| `enabled` | running |
| `disabled` | stopped by the owner; its commands are hidden and interactions fail |
| `pending_approval` | an update asks for more than the current grants; the old version keeps running |
| `crashed` | trapped 5 times in 10 minutes; disabled until the owner re-enables it |

An instance may be restarted at any time (crash, update, host restart). Keep anything that must
survive in [storage](storage-timers-http.md), not in struct fields.

## External bots

A client that joined over SimpleX can be marked a bot by the owner (`bot.register`) and then
uses the same commands and interactions. It is slower (every exchange crosses SimpleX) and is
not sandboxed by the host, but the protocol is identical. Unlike a bot the host runs, it holds
the keys of the [encrypted channels](#encrypted-channels) it may view, like any member.
