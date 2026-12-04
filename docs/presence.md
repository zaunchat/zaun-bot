# Presence and status

Every member sees a bot's presence next to its name, as they see anyone's: a status dot
(online, idle, do not disturb) and what it is doing — "Playing chess", "Listening to lofi
radio", "Watching the queue". A bot can also set a **custom status**: short text with an
emoji, shown under its name until it changes it or it expires.

## Status and activity

```rust
use zaun_bot::presence::{self, Activity, Status};

impl Bot for Dj {
    fn on_start(&mut self, _: &Config) {
        presence::set(Status::Online, Activity::listening("lofi radio").state("ChilledCow"));
    }
}
```

| Builder | Members see |
|---|---|
| `Activity::playing("chess")` | Playing chess |
| `Activity::streaming("speedrun", "https://…")` | Streaming speedrun (the link opens only after the member confirms) |
| `Activity::listening("lofi radio")` | Listening to lofi radio |
| `Activity::watching("the queue")` | Watching the queue |
| `Activity::competing("the cup")` | Competing in the cup |
| `Activity::custom("Taking requests").emoji("🎵")` | 🎵 Taking requests |

Add `.details(..)` and `.state(..)` for second and third lines (≤ 128 characters each) and
`.started_at(ms)` to show an elapsed time. `presence::set(Status::Online, None)` clears the
activity. Inside a handler, `ctx.set_presence(..)` does the same.

Statuses: `Online`, `Idle`, `Dnd` (do not disturb) and `Invisible` (everyone sees the bot as
offline, and no activity). A bot is `online`, without an activity, as soon as it starts, and
`offline` when it stops, crashes or is disabled.

**Rate:** the host shows at most one change every 3 seconds. Call `presence::set` as often as
you like — a newer call replaces one that has not gone out yet, so the latest always wins.

## Custom status text

```rust
presence::set_status_text("Type /play")?;                       // until changed
presence::set_status(Some("Back soon"), Some("☕"), Some(expires_ms))?; // cleared by the host
presence::clear_status()?;
```

Unlike presence, the host **keeps** a custom status (it survives restarts and is exported with
the community) and clears it at `expires_at`. Text is 1–128 characters of plain text; the
emoji is one Unicode emoji.

## Other members' presence

Subscribe to the `presence` event group (capability `presence`) and implement
`Bot::on_presence_update`: it gets `{member_id, status, activity}` with the same typed
activity (`activity.kind`, `activity.name`, …). Invisible members arrive as `offline`.

The music example sets "Listening to <track>" whenever a track starts
(`examples/rust/music`).

## No grant needed

Presence and custom status need no capability: they only describe the bot itself. Members can
always see what a bot says it is doing, as they can for any member.

## What clients do

Clients show the status dot, the activity line ("Listening to …") in the member list and on
the bot's card, and the custom status with its emoji. Activities carry no pictures and no links
except a streaming link, so showing them never makes a client fetch anything.

## Coming from Discord

`client.user.setPresence({ status, activities: [{ name, type }] })` and
`setActivity("…", { type: ActivityType.Listening })` map to `presence::set`. Discord's custom
status (`ActivityType.Custom` with `state`) is `Activity::custom(..)` for a live one, or
`presence::set_status_text` for one the host keeps.
