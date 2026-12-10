# Presence and status

Every member sees a bot's presence next to its name, as they see anyone's: a status dot
(online, idle, do not disturb) and what it is doing — "Playing chess", "Listening to lofi
radio", "Watching the queue". A bot can also set a **custom status**: short text with an
emoji, shown under its name until it changes it or it expires.

## Status and activity

TypeScript:

```ts
import { Activity, Client } from '@zaun/bot';

const client = new Client();
client.on('init', () =>
  client.presence.set('online', Activity.listening('lofi radio').setState('ChilledCow')),
);
export default client;
```

Rust:

```rust
use zaun_bot::presence::{self, Activity, Status};

impl Bot for Dj {
    fn on_start(&mut self, _: &Config) {
        presence::set(Status::Online, Activity::listening("lofi radio").state("ChilledCow"));
    }
}
```

| TypeScript | Rust | Members see |
|---|---|---|
| `Activity.playing('chess')` | `Activity::playing("chess")` | Playing chess |
| `Activity.streaming('speedrun', 'https://…')` | `Activity::streaming("speedrun", "https://…")` | Streaming speedrun (the link opens only after the member confirms) |
| `Activity.listening('lofi radio')` | `Activity::listening("lofi radio")` | Listening to lofi radio |
| `Activity.watching('the queue')` | `Activity::watching("the queue")` | Watching the queue |
| `Activity.competing('the cup')` | `Activity::competing("the cup")` | Competing in the cup |
| `Activity.custom('Taking requests').setEmoji('🎵')` | `Activity::custom("Taking requests").emoji("🎵")` | 🎵 Taking requests |

Add `setDetails` / `.details(..)` and `setState` / `.state(..)` for second and third lines
(≤ 128 characters each) and `setStartedAt` / `.started_at(ms)` to show an elapsed time.
`client.presence.set('online')` / `presence::set(Status::Online, None)` clears the activity.
Inside a handler, `ctx.set_presence(..)` does the same in Rust; TypeScript's
`client.user.setPresence(..)` / `setActivity(..)` take discord.js's arguments.

Statuses: `online`, `idle`, `dnd` (do not disturb) and `invisible` (Rust: `Online`, `Idle`,
`Dnd`, `Invisible`) (everyone sees the bot as
offline, and no activity). A bot is `online`, without an activity, as soon as it starts, and
`offline` when it stops, crashes or is disabled.

**Rate:** the host shows at most one change every 3 seconds. Call `presence::set` as often as
you like — a newer call replaces one that has not gone out yet, so the latest always wins.

## Custom status text

TypeScript:

```ts
client.presence.setStatusText('Type /play');            // until changed
client.presence.setStatus('Back soon', '☕', expiresMs); // cleared by the host
client.presence.clearStatus();
```

Rust:

```rust
presence::set_status_text("Type /play")?;                       // until changed
presence::set_status(Some("Back soon"), Some("☕"), Some(expires_ms))?; // cleared by the host
presence::clear_status()?;
```

Unlike presence, the host **keeps** a custom status (it survives restarts and is exported with
the community) and clears it at `expires_at`. Text is 1–128 characters of plain text; the
emoji is one Unicode emoji.

## Other members' presence

Subscribe to the `presence` event group (capability `presence`) and listen for
`presenceUpdate` (TypeScript: `client.on('presenceUpdate', (oldPresence, presence) => …)`,
a `Presence` with `userId`, `status` and `activities`) or implement
`Bot::on_presence_update` (Rust): it gets `{member_id, status, activity}` with the same typed
activity (`activity.kind`, `activity.name`, …). Invisible members arrive as `offline`.

The music example sets "Listening to <track>" whenever a track starts
(`examples/ts/music`, `examples/rust/music`).

## Reading presence (zaun:bot 1.1)

Events tell a bot about changes; `presences` reads the current state (`presence.list`,
capability `presence`, as for the events):

| Rust (`zaun_bot::presences`) | TypeScript | Returns |
|---|---|---|
| `get(member)` | `client.community.presences.fetch(member)` | that member's presence (`offline` when the host has none) |
| `list()` | `client.community.presences.fetch()` | every presence the host has; offline members are left out |

Each is `{member_id, status, activity}`, as in `presence-updated`; invisible members are
`offline`. Note the names: `presence` (`client.presence`) sets the bot's own; `presences`
(`community.presences`) reads members'. A bot
that uses them needs a host that runs zaun:bot 1.1.0
([host requirements](host-requirements.md#13-zaunbot-110)).

## No grant needed

The bot's own presence and custom status need no capability: they only describe the bot itself. Members can
always see what a bot says it is doing, as they can for any member.

## What clients do

Clients show the status dot, the activity line ("Listening to …") in the member list and on
the bot's card, and the custom status with its emoji. Activities carry no pictures and no links
except a streaming link, so showing them never makes a client fetch anything.

## Coming from Discord

`client.user.setPresence({ status, activities: [{ name, type }] })` and
`setActivity("…", { type: ActivityType.Listening })` work as they are, or map to `client.presence.set` (Rust: `presence::set`). Discord's custom
status (`ActivityType.Custom` with `state`) is `Activity.custom(..)` for a live one, or
`client.presence.setStatusText` (Rust: `presence::set_status_text`) for one the host keeps.
