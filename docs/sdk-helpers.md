# SDK helpers and the bot framework

Both SDKs ship optional layers over the raw bindings: typed permissions, formatting, durations,
builders for the option kinds, custom ids that carry state, storage and timers that survive
restarts, pages, random numbers, and a small command framework. The raw API is still there and
nothing changed in it. A bot uses as much of these layers as it wants.

They came from the code the official bots (counting, dice, moderation, poll, quran, reminders,
tickets, welcome) each wrote by hand:

- permission constants such as `1 << 18`
- picking channels and members out of `resolved`
- two near-identical duration parsers
- `cut`/`plural`/`quote` helpers
- `<#id>` written by hand
- serde load/save in seven bots
- restart-safe reminder timers
- custom-id splitting
- `match cmd.sub_command`
- about a hundred lines answering errors to the invoker by hand

None of this adds anything to the WIT. Every helper is built on the WIT types the bot already
receives (`u64` permissions, command data, the interaction context, `storage`, `timers`), so it works the same
on any world. Under the 1.x worlds (ADR-0021) the WIT only grows, so these helpers keep working
there.

## What is where

| Need | Rust (`zaun-bot`) | TypeScript (`@zaun/bot`) |
|---|---|---|
| Permission bits as a set | `Permissions` (`permissions` module) | `Permissions`, `PermissionFlagsBits` |
| Markdown | `markdown::{escape, bold, code, code_block, quote, subtext, link, …}` | `escapeMarkdown`, `bold`, `inlineCode`, `codeBlock`, `quote`, … |
| Channel mention | `mention::channel` | `channelMention` |
| Text | `text::{plural, truncate, fill, split_list, key_values, member_id, color}` | `plural`, `truncate`, `fill`, `splitList`, `keyValues`, `parseMemberId`, `Colors` |
| Durations | `duration::{parse, parse_within, format, describe}` | `parseDuration`, `formatDuration`, `describeDuration` |
| Times as text | `time::{now_ms, utc, ago, until, after}` | `utc`, `ago`, `until` |
| Random | `Rng` | `Rng` (the same SplitMix64: a seed gives the same numbers) |
| Custom ids | `custom_id::{make, split, Args}` | `makeCustomId`, `splitCustomId` |
| Storage | `kv::Store` (namespaces, counters; JSON with the `json` feature) | `Store` |
| Persistent timers | `Scheduler` (`schedule` module) | `Scheduler` |
| Pages | `Pages` | `Pages` |
| Option kinds | `CreateCommandOption::{boolean, number, channel, role, mentionable, attachment, min, max, int_choice, channel_types}` | (already in the option builders) |
| Typed option reads | `cmd.get::<T>(name)`, `cmd.option(name).string()?` / `integer()?` / `member()?` / `role()?` / `channel()?` / `attachment()?`, `cmd.path()`, `form.value(id)` | `i.options.get…` (already) |
| Framework | `framework::{Router, App, Framework}`, `Error` | `Client`: `client.commands`, `.components`, `.modals`, guards and `UserError` |

The permission table matches `zaun-community-protocol`'s `bits.rs` bit for bit, including
`KEEP_FILES` (28), `PIN_MESSAGES` (29), `MANAGE_BOTS` (30) and the voice and media bits (32–38).
Both SDKs test their tables against a copy of it.

## Permissions

```rust
use zaun_bot::Permissions as P;

let needed = P::BAN_MEMBERS | P::MANAGE_MESSAGES;
let mine = cmd.app_permissions();                                  // the bot's, in this channel
if !mine.contains(needed) {
    return Err(format!("I need {} here.", mine.missing(needed).describe()).into());
}
CreateCommand::new("ban", "Ban a member").needs(P::BAN_MEMBERS);   // the host enforces it
"MANAGE_MESSAGES | BAN_MEMBERS".parse::<P>()?;                     // or "262400", "0x40100"
item.author_permission_set().contains(P::MANAGE_MESSAGES);         // review
```

```ts
const p = new Permissions(['ManageMessages', 'BanMembers']);
p.has('MANAGE_MESSAGES'); p.missing(PermissionFlagsBits.PinMessages); String(p); JSON.stringify(p);
```

`Display` and `toString()` print protocol names (`BAN_MEMBERS | MANAGE_MESSAGES`). `{:#}` and
`toJSON()` print the decimal string used on the wire. Unknown bits from a newer host are kept.

A bot sees the real value in only two places: `app_permissions()` (the bot's own, in the channel)
and a review item's `author_permissions`. An interaction does not carry the invoker's
permissions. `Permissions::from_roles` / `Permissions.fromRoles` work out what a member's roles
grant at community level (`ADMINISTRATOR` included, and it never implies `MANAGE_BOTS`), but
the owner, channel overrides, timeouts and lockdowns are invisible to a bot. Use them only to
show or pre-check. To restrict a command, use `needs` (Rust) or `setDefaultMemberPermissions`
(TypeScript): the host enforces it, owner and overrides included.

## The framework

### Rust

Rust bots opt in with `App`. The bot implements `EventHandler` as before (for events, timers
and review) and also `Framework`, which builds a `Router`. Then it exports `App<Self>`:

```rust
impl Framework for Polls {
    fn router() -> Router<Self> {
        Router::new()
            .command(CreateCommand::new("poll", "Start a poll").option(question), Self::start)
            .cooldown(Duration::from_secs(10))             // guards apply to the route just added
            .define(CreateCommand::new("tickets", "…").sub_command(open).sub_command(close))
            .on("tickets open", Self::open)                // one handler per sub-command path
            .on("tickets", Self::other)                    // the longest matching path wins
            .bot_needs(Permissions::MANAGE_CHANNELS)
            .component("vote", Self::vote)                 // custom ids "vote" and "vote:…"
            .modal("form", Self::form)
            .autocomplete("tickets", |_, _, a| suggest(a.query(), topics()))
    }
}

impl Polls {
    fn vote(&mut self, _: &Context, click: &ComponentInteraction, mut args: Args<'_>) -> Result {
        let poll: Poll = store().load(args.next().ok_or("Broken button.")?)?.ok_or("This poll is gone.")?;
        ensure(!poll.closed, "This poll is closed.")?;
        click.update(render(&poll))?;                // a HostError becomes a sentence
        Ok(())
    }
}

export_bot!(App<Polls>);
```

- **Handlers** take the bot, its `Context` and the interaction object:
  `fn(&mut S, &Context, &CommandInteraction) -> Result` for commands and sub-commands;
  components (`&ComponentInteraction`) and modals (`&ModalInteraction`) also get the custom id's
  `Args`; an autocomplete route (`&AutocompleteInteraction`) returns its `Vec<Choice>`. A
  closure works too. `suggest`, `ensure` and `Args` come from `zaun_bot::framework` and
  `zaun_bot::custom_id`.
- **Errors.** When a handler returns `Err(Error)`, the invoker gets an ephemeral answer, or a
  follow-up if the interaction was already answered. Host errors also go to the bot's log.
  `?` converts the error types a bot meets:
  - `&str` and `String` (written to the member as they are; `Error::user(..)` too)
  - `HostError` (a sentence for each common code: `FORBIDDEN`, `NOT_GRANTED`, `NOT_FOUND`,
    `RATE_LIMITED`, …)
  - `DurationError`

  `Router::on_error` replaces how errors are reported.
- **Guards** apply to the route added just before them:
  - `bot_needs(P)` checks `app_permissions`
  - `roles([..])` lets in members holding any of these roles
  - `cooldown(d)` limits each member to one use per period
  - `check(fn)` runs a custom test on the `InteractionContext`

  For the invoker's own permissions, use `CreateCommand::needs`, which the host enforces.
- **Fall-through.** An interaction that no route takes, and every event, timer, voice event and
  review, reaches the bot's own `EventHandler` handlers (`interaction_create` for the
  interactions). A bot can also keep its own `EventHandler` and call
  `router.dispatch(&mut state, ctx, interaction)` itself: it gives the interaction back when no
  route takes it.
- **Once per message.** `App` hands a message's creation (`message_create`) and its
  deletion (`message_delete`) to the bot once, even if the host delivers the event again
  (zaun-host 0.9.0 and older replayed every channel's history to bots on each restart). It
  remembers the last 64 such events under the storage key `zaun-bot:seen` (about 1.5 KB of
  `storage_bytes`), or only in memory without storage. Edits, reactions and member events can
  really happen twice and always pass. A bare `EventHandler` gets the same, and a low-level
  `Bot` can use `framework::Seen` the same way. In TypeScript the `Client` does the same
  (`Seen`, same key and format; `client.seen`).
- **Typed options:**
  - `cmd.get::<u32>("n")` returns `None` if the option is absent, of another kind or out of range.
  - `cmd.option("q").string()?` gives a "Missing option" error; `.ok()` makes it optional.
  - `Duration` reads a typed text like `"1h30m"` (`cmd.get::<Duration>("in")`).
  - `cmd.option("where").channel()?` returns the resolved `Channel` with its name.
  - `form.value("category")` covers selects as well as text inputs.

### TypeScript

The `Client` routes commands, sub-commands, components and modals to handlers, each behind
optional guards (`botNeeds`, `roles`, `cooldown`, `check`), and treats `UserError` as an answer
to the invoker:

```ts
client.commands.add(def)                                         // the definition
  .subcommand('tickets open', open, { botNeeds: PermissionFlagsBits.ManageChannels })
  .subcommand('tickets settings set', set)
  .add(roll, run, { cooldown: 3_000 });
client.components.add('vote:', vote, { check: (i) => (i.member.roles.has(voters) ? undefined : 'Only voters vote.') });

function vote(i: MessageComponentInteraction) {
  const [pollId, choice] = splitCustomId(i.customId).args;
  const poll = polls.get<Poll>(pollId);
  if (!poll) throw new UserError('This poll is gone.');          // an ephemeral answer, not a bug
}
```

A thrown `UserError` or `DurationError` shows its own message. A `ZaunError` shows the same
sentences the Rust SDK uses. Anything else shows "Something went wrong." and goes to the `error`
listeners and the log. A deferred or answered interaction gets the message as a follow-up.

## Storage and timers

```rust
let polls = Store::new("polls");                         // keys "polls:…"
polls.save(&id, &poll)?;                                 // feature "json" (serde_json)
let poll: Option<Poll> = polls.load(&id)?;               // INVALID_DATA if it no longer decodes
let settings: Settings = Store::new("").load_or_default("settings")?;
let n = polls.incr("made", 1)?;                          // decimal counter
let all = polls.keys()?;                                 // follows list_keys pages
```

`Scheduler` keeps named timers with a payload in storage (`~timers:<name>`):

- `schedule(name, delay, payload)` fires once.
- `repeat(name, every, payload)` fires until cancelled.
- `cancel(name)`.
- `restore()` re-arms everything at start (call it in `start` / `client.on('init')`). Timers
  that came due while the bot was down fire right away.
- `fired(id, tag)` in `timer` returns the name and payload, or `None` for timers it does not
  own. A replaced timer's stale firing also returns `None`.

The scheduler needs the `timers` and `storage_bytes` capabilities.

For native tests, use `kv::Memory` / `MemoryStorage` and the `Timers` / `TimerBackend` traits.
With them a bot's storage and timer logic runs under `cargo test` / `node --test` without a host.

In a native Rust build the objects themselves (`message.reply`, `member.kick`,
`cmd.reply`, the managers) call a fake host, `zaun_bot::testing`, instead of panicking: it
records each call, and a test queues answers. `zaun_bot::raw` stays the real imports.

```rust
use zaun_bot::testing;

testing::reset();
testing::answer("messages.send", Ok::<_, HostError>("M2".to_owned()));
assert_eq!(message.reply("pong")?, "M2");
assert_eq!(testing::call_names(), ["messages.send"]);   // or testing::calls() with the arguments
```

## How an official bot would shrink

Take the reminders bot. Today its timer code is `armed: HashMap<String, u64>` plus `arm`,
`rearm_all` (in `on_start`), a `store.rs` with `load`/`save`/`all_keys` over `list_keys` pages,
a 60-line duration parser and its `say`, and a `timer.rs` that looks the tag up, sends the
message and deletes the record. With the helpers it becomes:

```rust
use zaun_bot::prelude::*;
use zaun_bot::{Scheduler, duration, time};

#[derive(Default)]
struct Reminders { timers: Scheduler }

impl EventHandler for Reminders {
    fn start(&mut self, _: &Context, _: &Config) -> Result {
        self.timers.restore()?;
        Ok(())
    }
    fn timer(&mut self, ctx: &Context, id: u64, tag: String) -> Result {
        if let Some(f) = self.timers.fired(id, &tag)
            && let Some((channel, text)) = f.payload.split_once('\n')
        {
            ctx.channel(channel).send(text)?;
        }
        Ok(())
    }
}

impl Framework for Reminders {
    fn router() -> Router<Self> {
        Router::new().command(remind_def(), |s: &mut Self, _: &Context, cmd: &CommandInteraction| {
            let d = duration::parse_within(cmd.option("in").string()?, secs(10), days(365))?;
            let text = cmd.option("text").string()?;
            s.timers.schedule(&format!("r:{}", cmd.id()), d, &format!("{}\n{text}", cmd.channel_id()))?;
            let when = time::until(time::after(d), time::now_ms());
            cmd.reply(CreateReply::new().content(format!("I'll remind you {when}.")).ephemeral(true))?;
            Ok(())
        })
    }
}

export_bot!(App<Reminders>);
```

Other bots would gain like this:

- **Moderation** keeps its rank rules. It drops its constants, `parse`/`say`/`ago`, `cut`,
  `quote`, `refused()` (now `From<HostError>`) and the `match cmd.name` dispatch.
- **Tickets** drops its `channel_named` closure (`cmd.channel(..)`), its counter (`incr`) and
  its custom-id splitting (`Args::parse::<u32>()`).
- **Dice** drops its `getrandom` dependency and its `below`/`between` (`Rng::range`).

The official bots are not changed by this work. Porting them is up to their maintainers.

## Rules the helpers keep

- No new capability. Everything goes through WIT calls the bot could already make, checked by
  the host as before.
- No new dependency in the default build. `serde`/`serde_json` come only with the Rust `json`
  feature. The TypeScript side adds nothing.
- Nothing fetches or embeds remote content.
- The helpers use no Unicode property escapes and no JS timers, which StarlingMonkey lacks.
- `Rng::new` seeds from WASI `random` (an import every host provides).
