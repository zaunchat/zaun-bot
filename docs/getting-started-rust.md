# Getting started (Rust)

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

## 3. Handlers

A bot is a type implementing [`Bot`](../crates/zaun-bot/src/bot.rs), exported once with
`export_bot!`. Every handler has a no-op default:

| Handler | Called when |
|---|---|
| `commands(&Config)` | the bot starts: return the commands to register |
| `on_command(ctx, CommandData)` | someone used a slash, user or message command |
| `on_component(ctx, ComponentData)` | someone clicked a button or changed a select on the bot's message |
| `on_modal(ctx, ModalData)` | someone submitted a modal the bot opened |
| `on_autocomplete(ctx, CommandData) -> Vec<Choice>` | someone is typing in an `autocomplete` option |
| `on_ready(ctx, Ready)`, `on_message_create(ctx, Message, is_dm)`, `on_member_join(ctx, Member)`, … | an event the manifest subscribed to ([events](events.md)) |
| `on_timer(id, tag)` | a timer fired |

```rust
use zaun_bot::prelude::*;
use zaun_bot::types::OptionKind;

#[derive(Default)]
struct Weather;

impl Bot for Weather {
    fn commands(&mut self, _: &Config) -> Vec<ApplicationCommand> {
        let city = CommandOptionBuilder::new(OptionKind::String, "city", "Which city")
            .required()
            .autocomplete();
        vec![SlashCommand::new("weather", "Today's weather").option(city).build()]
    }

    fn on_autocomplete(&mut self, _: Context, cmd: CommandData) -> Vec<Choice> {
        let typed = cmd.str("city").unwrap_or_default().to_lowercase();
        ["Berlin", "Cairo", "Lagos", "Lima"]
            .into_iter()
            .filter(|c| c.to_lowercase().starts_with(&typed))
            .map(|c| text_choice(c, c))
            .collect()
    }

    fn on_command(&mut self, ctx: Context, cmd: CommandData) {
        let city = cmd.str("city").unwrap_or("?");
        let _ = ctx.reply(EmbedBuilder::new().title(format!("Weather in {city}")).description("☀️ 24 °C"));
    }
}

export_bot!(Weather);
```

Answer every interaction within **3 seconds**: with a reply, a modal, an update, or
`ctx.defer(..)` followed later by `ctx.edit_original(..)`. The host defers for you 2.5 s after
an interaction arrives if the bot has not answered, but slow handlers block the bot's other
events: one handler runs at a time, so an interaction queued behind one may be deferred before
its handler starts.

## 4. Build, pack, inspect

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
