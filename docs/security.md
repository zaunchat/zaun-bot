# Security model

## What the sandbox guarantees

- **No ambient authority.** A bot can call only the `zaun:bot` interfaces plus minimal WASI
  (clocks, random, and stdout/stderr, which go to the host log). There is no file system, no
  environment, no arguments and no sockets.
- **Every action is a checked command.** Messages, reactions, role changes and kicks go through
  the same permission engine as a human member's commands, with the bot's managed role.
- **Network only by grant.** HTTPS to hosts in the grant ∩ the operator's ceiling; private,
  loopback, link-local and reserved addresses are refused.
- **Resource limits.** Memory (default 64 MiB), CPU time per call (default 500 ms), storage
  quota, rate limits like any member. A bot that traps five times in ten minutes is disabled.
- **Owner-only control.** Only the operator or the community owner installs or grants.

## What it does not guarantee

- A bot granted `message_content` **and** `network` can send the messages it reads to its
  allowed hosts. The grant review and the bot card say so plainly.
- A bot granted `review` reads every post and edit in the channels it can view **before anyone
  else**, moderators' and the owner's included, and can refuse them; with `network` it could
  also send them away. Its grants say so, and the community's `review_failure` decides what
  happens when it does not answer ([review.md](review.md)).
- A network request reveals the **host's** network address to the remote server.
- An update within the same grants can change behaviour without review. Pin bots from
  publishers you trust; the update rules are in
  [packaging-and-updates.md](packaging-and-updates.md).
- The host itself can read everything a bot can (it already reads host-readable channels).
- A wasmtime vulnerability would expose the host process; hosts should keep it current.

## For bot authors

- Ask for the least you need; owners refuse bots that ask for `ADMINISTRATOR` or
  `message_content` without a reason.
- Never log message content, member data or secrets.
- If you keep message content, drop it when `message.deleted` or `messages.bulk_deleted` names
  it (a bot with `message_content` always gets both, a channel's retention sweep included), and
  keep nothing past the channel's `retention`.
- Validate `custom_id` values you parse back: members can only click components that exist on
  your message, but your own encoding (`"vote:yes:<id>"`) is yours to check.
- Keep your publisher key offline.

Report sandbox escapes, grant bypasses or signature problems privately to the maintainers.
