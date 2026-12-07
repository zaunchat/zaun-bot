# Reviewing posts before anyone sees them

A bot granted the `review` capability reads every member's post and edit in the channels it can
view **before anyone receives it**, and answers allow, block or flag. The sender notices nothing
special: an allowed post is sent a little later than usual; a blocked one fails like any other
refused send, with the bot's reason. There is no "pending" state and no "reviewed by" note.

```toml
# zaun-bot.toml
permissions = ["VIEW_CHANNEL"]

[capabilities]
review = true    # the owner sees and approves this at install; members see it in the bot's grants
```

Rust:

```rust
use zaun_bot::prelude::*;
use zaun_bot::review::permissions::MANAGE_MESSAGES;

impl Bot for Filter {
    fn on_review(&mut self, item: ReviewItem) -> Verdict {
        if item.author_has(MANAGE_MESSAGES) {
            return Verdict::Allow; // let moderators through: your choice, not the host's
        }
        if item.content.to_lowercase().contains("badword") {
            return Verdict::block("Please keep it civil.");
        }
        Verdict::Allow
    }
}
```

TypeScript:

```ts
import { Bot, PermissionFlagsBits, Verdict, authorHas } from '@zaun/bot';

const bot = new Bot().onReview((item) => {
  if (authorHas(item, PermissionFlagsBits.ManageMessages)) return Verdict.allow();
  if (item.content.toLowerCase().includes('badword')) return Verdict.block('Please keep it civil.');
  return Verdict.allow();
});
export const { init, onConfigChange, onEvent, onInteraction, onAutocomplete, onTimer, onVoiceEvent, onReview } = bot.exports();
```

`examples/rust/word-filter` is a complete bot with owner-set word lists.

## What the bot gets

`review-item` (WIT `zaun:bot@0.4.0`):

| Field | |
|---|---|
| `kind` | `post` (`message.send`) or `edit` (`message.edit`) |
| `channel-id`, `message-id` | the channel; the id the post will have, or the edited message's |
| `author-id`, `author-role-ids` | who wrote it, and their roles (`@everyone` left out) |
| `author-permissions` | the author's effective permissions in that channel |
| `content`, `embeds`, `attachments`, `mentions`, `reply-to` | what it will publish (attachments as metadata only) |
| `sticker-ids` | the community stickers it carries, in order (an edit keeps the post's); names and images come from the community's catalogue |
| `previous-content` | for an edit, the text before it |

## Verdicts

- **allow**: published when every review bot allowed or flagged it.
- **block(reason)**: refused. The sender's command fails with `BLOCKED` and `reason` (at most 200
  characters, longer is cut), which only the sender sees. Nothing is stored or announced; the
  audit log gets a `message.block` entry naming the bot and the author, without the content.
- **flag(reason)**: published, and a report goes to the moderators (`MANAGE_REPORTS`) with the
  reason, the bot as the reporter and the message as evidence.

## Rules the host keeps

- **Who is reviewed: everyone.** Moderators, administrators and the owner too. The host skips
  nobody; use `author-permissions` or `author-role-ids` to skip whom you choose. Bots' own
  messages and direct messages are not reviewed.
- **Several review bots** run one after another in install order. Every one must allow; the
  first block wins and later bots are not asked; flags add up.
- **Time.** The sender waits, so answer fast. Each bot has the host's review timeout (3 s by
  default, `[bots] review_timeout_ms`) for its answer, its `on-review` call included: a call
  still running then is stopped, which counts as a crash.
- **No answer** (a timeout, a crash, a disabled or removed bot, a handler that throws) is
  decided by the community's `review_failure` setting: `open` (the default) publishes as if the
  bot had allowed it; `closed` refuses with `BLOCKED` and the reason `review unavailable`. Only
  the owner sets it.
- **Edits.** The old version stays visible until the edit is allowed; a blocked edit leaves it
  as it was.
- **Limits.** At most 5 posts per member and 200 per community wait at once; past that the
  `review_failure` setting decides at once.
- **Order.** A post takes its place in the channel when it is published, not when it was sent.
- Answer synchronously: `on-review` returns its verdict; it cannot wait for a timer or an
  interaction. Host calls (storage, HTTP) work but count against the time.
- Bots built for `zaun:bot` 0.1.0 to 0.3.0 cannot ask for `review` (the host refuses the
  package); they keep running as before.
