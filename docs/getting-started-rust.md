# Rust quick start

## 1. Tools

```sh
rustup target add wasm32-wasip2
cargo install --git https://github.com/zaunchat/zaun-bot zbot
```

## 2. A new bot

```sh
zbot new weather && cd weather
```

This writes `Cargo.toml` (a `cdylib` depending on `zaun-bot`), `src/lib.rs` (a `/ping` bot) and
`zaun-bot.toml`, the [manifest](manifest.md) that says what the bot asks for.

## 3. ## 3. Handlers and objects

A bot is a type implementing [`EventHandler`](../crates/zaun-bot/src/handler/trait_def.rs),
exported once with `export_bot!`. There is one method per event; each gets the bot's
`Context` and the objects the event is about, and those objects act on their own:

```rust
use zaun_bot::prelude::*;

const NEWCOMER: &str = "AAAAAAAAAAAAAAAAAAAAAQ"; // a role id

#[derive(Default)]
struct Weather;

impl EventHandler for Weather {
    fn commands(&mut self, _: &Config) -> Vec<CreateCommand> {
        let city = CreateCommandOption::string("city", "Which city")
            .required()
            .autocomplete();
        vec![CreateCommand::new("weather", "Today's weather").option(city)]
    }

    fn ready(&mut self, ctx: &Context, ready: Ready) -> Result {
        ctx.log().info(format!("up in {}", ready.community_id));
        Ok(())
    }

    fn message_create(&mut self, ctx: &Context, msg: Message) -> Result {
        if msg.content == "!ping" && !ctx.is_me(&msg.author_id) {
            msg.reply("pong")?;
        }
        Ok(())
    }

    fn member_add(&mut self, _: &Context, member: Member) -> Result {
        member.roles().add(NEWCOMER)?;
        Ok(())
    }

    fn interaction_create(&mut self, _: &Context, interaction: Interaction) -> Result {
        match interaction {
            Interaction::Autocomplete(a) => {
                let typed = a.query().to_lowercase();
                a.respond(
                    ["Berlin", "Cairo", "Lagos", "Lima"]
                        .into_iter()
                        .filter(|c| c.to_lowercase().starts_with(&typed))
                        .map(|c| text_choice(c, c))
                        .collect(),
                );
            }
            Interaction::Command(cmd) if cmd.name() == "weather" => {
                let city = cmd.option("city").string()?;
                cmd.reply(
                    CreateEmbed::new()
                        .title(format!("Weather in {city}"))
                        .description("☀️ 24 °C"),
                )?;
            }
            _ => {}
        }
        Ok(())
    }
}

export_bot!(Weather);
```

What to know:

- **Every handler returns `Result`**, so `?` works on every call. A host refusal becomes an
  `Error` with a plain sentence ("I'm not allowed to do that here."). From
  `interaction_create`, the invoker sees it ephemerally (and host refusals go to the bot's log);
  from any other handler it goes to the log.
- **Calls are synchronous.** The host runs the call before the method returns; there is nothing
  to await. One handler runs at a time, so `&mut self` state is safe.
- **The objects**: `Message` (`reply`, `edit`, `delete`, `react`, `pin`, `reactions()`,
  `channel()`), `Member` (`roles()`, `kick`, `ban`, `timeout_for`, `set_nickname`, `voice()`,
  `send` for a DM), `Channel` (`send`, `messages()`, `edit`, `delete`), `Role` (`edit`,
  `set_position`, `delete`), and the interactions (`reply`, `defer`, `edit_reply`,
  `follow_up`, `update`, `show_modal`, `respond`). The community's collections are managers:
  `ctx.community().members().fetch(id)?`, `.channels()`, `.roles()`, `.invites()`, `.bans()`.
- **Builders**: `CreateMessage` / `CreateReply`, `CreateEmbed`, `CreateButton`,
  `CreateActionRow`, `CreateSelectMenu`, `CreateModal`, `CreateCommand`. A `&str` or `String`
  works wherever a message goes.
- **Events** arrive only for what the manifest's `events` asks for ([events](events.md)). A
  direct message goes to `direct_message`, which by default calls `message_create`.
- **Members**: `msg.author().is_bot()`, `.display_name()`, `.has_role(id)`, and
  `ctx.members()` for any member id, answer from the SDK's member cache, with no host call on a
  host that hands over each message's author ([members](members.md)). Don't keep a cache of
  your own.
- **Routes**: for one handler per command or button with guards and cooldowns, add a `Router`
  ([SDK helpers](sdk-helpers.md)); routes run first and the rest reaches `interaction_create`.

Answer every interaction within **3 seconds**: with a reply, a modal, an update, or `defer()`
followed later by `edit_reply(..)`. The host defers for you 2.5 s after an interaction arrives
if the bot has not answered, but slow handlers block the bot's other events: one handler runs
at a time, so an interaction queued behind one may be deferred before its handler starts.

## 3b. Testing

In a native build (`cargo test`), the objects call a fake host instead of the host's imports.
It records each call and answers what the test queued:

```rust
use zaun_bot::testing;

testing::reset();
message.reply("pong")?;
assert_eq!(testing::call_names(), ["messages.send"]);
```

`testing::answer("messages.get", Ok::<_, HostError>(a_message))` queues an answer. The
low-level calls in `zaun_bot::raw` are the real imports and cannot run natively.

Build, pack, inspect

```sh
zbot build                     # cargo build --release --target wasm32-wasip2
zbot pack --unsigned           # <app_id>-<version>.zbot
zbot inspect *.zbot            # what it is and what it asks for, in plain words
```

Unsigned packages are for development: a host loads them only with `allow_unsigned = true`.
Sign with a publisher key for anything you share: `zbot keygen` once, then `zbot pack` signs.
See [packaging-and-updates.md](packaging-and-updates.md) for signing, and
[Publishing to a registry](publishing.md) to list the bot in a registry.

## 4b. Try it locally: `zbot dev`

```sh
zbot dev                       # build, run in a throwaway local community, chat with it
```

`zbot dev` builds the bot, packs it unsigned and runs it with `zaun-host dev` in a throwaway
community on your machine: `#general`, `#moderation`, `#voice` (signalling only) and two
members, `you` (the owner) and `tester`. Nothing reaches a SimpleX relay, and the bot gets
everything its manifest asks for (development only). It needs the `zaun-host` binary (from
[zaun-community](https://github.com/zaunchat/zaun-community), run as a separate program): on
`PATH`, `--host <path>` or `ZAUN_HOST_BIN`.

At the console, text is said in the current channel, `/ping` runs a slash command (values in
order, or `option:value`), `#moderation` switches channel, `:as tester` switches member,
`:click 1` presses the first button of the last message, `:submit id=value` answers a modal and
`:help` lists the rest. Replies, embeds and buttons show as text and the bot's log lines are
dimmed. Saving a source file rebuilds the bot and reloads it with its storage kept; a build
error is shown and the running version stays. `--config KEY=VALUE` sets a setting, `--json`
passes the raw JSON-lines protocol through for your own front end.

## 5. Install

Only whoever controls the host installs bots: the operator with `zaun-host bot install`, or the
community owner from the community's bot settings. Both show the grant review first. See
[concepts.md](concepts.md).
