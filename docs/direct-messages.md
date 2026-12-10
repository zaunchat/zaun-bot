# Direct messages

A bot can talk to a member privately, in a **direct message** (DM): a channel only the bot and
that member can see. The owner and administrators cannot see it either. The host relays it
like any channel, so it is as private as the rest of the community: it never leaves the host,
and no third party gets it.

## What the bot needs

- The **`dms` capability** in its manifest, granted by the owner (the operator can forbid it
  host-wide with `[bots] allow_dms = false`). Members see "can send direct messages" on the
  bot card.
- `events = ["dms"]` (or `*`) to hear `dm_open` / `dm_close`, and `messages` to hear what
  members write in the DM. A DM to the bot always arrives whole, even without
  `message_content`.

```toml
events = ["dms", "messages"]

[capabilities]
dms = true
```

## Sending

```rust
// To a member you hold (an event's member, a command's invoker):
let (channel_id, message_id) = member.send("Hi! Your report was received.")?;

// From a command, to the person who used it:
cmd.member().send(CreateMessage::from("Here are your details").embed(details))?;
cmd.reply(CreateReply::new().content("Check your direct messages.").ephemeral(true))?;

// By id only: ctx.dm(&member_id, "..."), or the low-level zaun_bot::raw::messages::dm.
```

TypeScript:

```ts
// To a member you hold (an event's member, a command's invoker):
const sent = await member.send('Hi! Your report was received.');   // a Message: sent.channelId, sent.id

// From a command, to the person who used it:
await interaction.member.send({ content: 'Here are your details', embeds: [details] });
await interaction.reply({ content: 'Check your direct messages.', ephemeral: true });

// By id only: (await client.users.fetch(memberId)).send('...')
// The DM channel itself: const dm = await member.createDM(); await dm.send('...'); await dm.delete() closes it
// Lower level: import { dms } from '@zaun/bot/raw': dms.open(memberId), dms.close(channelId), dms.listOpen()
```

A refusal (the member turned DMs from bots off) rejects with `ZaunAPIError` (a `ZaunError`) with
`code: 'FORBIDDEN'` and `detail: 'dms_closed'`.

`ctx.dm` and `member.send` open the DM when there is none (`dm.open`) and send. The
lower-level calls are in `zaun_bot::raw::dms`: `open(member_id)`, `close(channel_id)`,
`list_open()`. A DM's channel object has
kind `dm` and `participants` (the bot's member and the person).

Replies, reactions, embeds, components and modals all work in a DM, and so do the bot's own
slash commands (only that bot's commands work there). A message in a DM goes to
`EventHandler::direct_message` (by default it calls `message_create`, so a bot that treats
both alike implements only that one; TypeScript: `message.isDM` on `messageCreate`; `dmCreate`
and `dmDelete` for the DM opening and closing). `message.reply(..)` answers in the DM.

## The member decides

- A member can turn **DMs from bots off** (`member.settings.update {dms_from_bots: false}`).
  Then a bot can't open a new DM with them: the call fails with `FORBIDDEN` and reason
  `dms_closed`. Handle it; it is not an error in your bot.
- A member can **close** a DM. Until they open it again (or write in it), the bot can't write
  into it (`dms_closed`).
- Members can open a DM with a bot themselves, if the bot has `dms`.

## Limits against spam

- A bot opens at most **10 new DMs per minute**.
- Into a DM the member has never written in, a bot writes at most **5 messages per hour**.
  Once the member writes (or uses a command or button there), the limit lifts.
- Beyond either: `RATE_LIMITED` with category `dms` and `retry_after_ms`.

Answers to interactions are never limited this way: the member asked.

## Example

`examples/rust/welcome-dm` greets new members by DM, answers what they write back, and offers
`/dm-me`.
