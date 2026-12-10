# Upgrading to 0.8

zaun-bot 0.8 makes the object style the API of both SDKs and is a breaking release. The WIT
world does not change: a bot built with 0.8 runs on the same hosts as before, and `zbot pack`
still writes the oldest world the bot needs.

## Rust

A bot implements `EventHandler` instead of `Bot`. Each handler gets `ctx: &Context` and the
objects, and returns `Result`:

```rust
// 0.7
impl Bot for Ping {
    fn commands(&mut self, _: &Config) -> Vec<ApplicationCommand> {
        vec![SlashCommand::new("ping", "Pong").build()]
    }
    fn on_command(&mut self, ctx: Context, cmd: CommandData) {
        if cmd.name == "ping" {
            let _ = ctx.reply_ephemeral("pong");
        }
    }
}

// 0.8
impl EventHandler for Ping {
    fn commands(&mut self, _: &Config) -> Vec<CreateCommand> {
        vec![CreateCommand::new("ping", "Pong")]
    }
    fn interaction_create(&mut self, _: &Context, i: Interaction) -> Result {
        if let Interaction::Command(cmd) = i && cmd.name() == "ping" {
            cmd.reply(CreateReply::new().content("pong").ephemeral(true))?;
        }
        Ok(())
    }
}
```

| 0.7 | 0.8 |
|---|---|
| `zaun_bot::messages`, `community`, `storage`, `http`, `timers`, `log`, `channels`, `audit`, `dms`, `commands`, `interactions`, and the 1.1 `roles`, `invites`, `reactions`, … | `zaun_bot::raw::messages`, `raw::community`, … (only there) |
| `impl Bot` with `on_*(&mut self, ctx, ..)` | `impl EventHandler` with `message_create(&mut self, ctx: &Context, ..) -> Result`, …; `Bot` stays as the low-level trait |
| `on_message_create(ctx, message, is_dm)` | `message_create(ctx, message)`, and `direct_message(ctx, message)` for DMs |
| `on_member_join`, `on_member_leave`, `on_member_ban`, `on_member_unban` | `member_add`, `member_remove`, `ban_add`, `ban_remove` |
| `on_command`, `on_component`, `on_modal`, `on_autocomplete -> Vec<Choice>` | `interaction_create(ctx, Interaction)`: `Command`, `Button`, `Select`, `Modal`, `Autocomplete` (`respond(choices)`) |
| `on_start(&Config)`, `on_config`, `on_timer`, `on_voice_event`, `on_review` | `start(ctx, config)`, `config_update`, `timer(ctx, id, tag)`, `voice_event(ctx, event)`, `review(ctx, item)` |
| `on_event` override to feed a `Cache` | `before_event(ctx, &event)` |
| `EventContext` | `Context` (also in interaction handlers) |
| `Context` (the interaction's) | `InteractionContext`, under each interaction object (`cmd.context()`) |
| `ctx.reply`, `reply_ephemeral`, `defer(bool)`, `followup`, `edit_original`, `delete_original`, `update_message` | `cmd.reply(..)`, `CreateReply::new()..ephemeral(true)`, `defer()` / `defer_ephemeral()`, `follow_up`, `edit_reply`, `delete_reply`, `update` |
| `cmd.str("x")`, `cmd.member("user")`, `cmd.require::<T>("x")` | `cmd.option("x").string()?`, `cmd.option("user").member()?`, `cmd.get::<T>("x")` |
| `Reply` (`.ephemeral()`) | `CreateMessage` / `CreateReply` (`.ephemeral(true)`, `.reply_to(id)`) |
| `EmbedBuilder`, `Button`, `ActionRow`, `Select`, `Modal`, `TextInput`, `SlashCommand`, `CommandOptionBuilder`, `SubCommand`, `SubCommandGroup` | `CreateEmbed`, `CreateButton`, `CreateActionRow`, `CreateSelectMenu`, `CreateModal`, `CreateInputText`, `CreateCommand`, `CreateCommandOption`, `CreateSubCommand`, `CreateSubCommandGroup` |
| `community.member(id)`, `members()`, `members_with_role`, `search_members`, `kick` | `community.members().fetch(id)`, `.list()`, `.with_role(id)`, `.search(..)`, `.kick(..)` |
| `community.channel(id)`, `channels()`, `create_channel` | `community.channels().fetch(id)`, `.fetch_all()`, `.create(..)` |
| `community.role(id)`, `roles()`, `create_role`, `reorder_roles` | `community.roles().fetch(id)`, `.fetch_all()`, `.create(..)`, `.set_positions(..)` |
| `community.create_invite`, `invites(..)` | `community.invites().create(..)`, `.fetch(..)` |
| `community.ban`, `unban` | `community.bans().create(..)`, `.remove(..)` |
| `community.expressions()`, `automod_rules()` | `community.emojis()` / `stickers()`, `community.automod()` |
| `member.add_role`, `remove_role` | `member.roles().add(..)`, `.remove(..)` |
| `member.set_display_name` | `member.set_nickname` |
| `member.set_mute`, `set_deaf`, `move_to`, `disconnect` | `member.voice().set_mute(..)`, `set_deaf`, `set_channel`, `disconnect` |
| `message.reactors`, `remove_reaction`, `clear_reactions` | `message.reactions().users(..)`, `.remove(..)`, `.remove_emoji(..)` / `.remove_all()` |
| `channel.history`, `pins`, `bulk_delete`, `message(id)` | `channel.messages().history(..)`, `.pins(..)`, `.bulk_delete(..)`, `.fetch(id)` |
| Routes `|s, ctx: &Context, cmd: &CommandData|`, `Framework: Bot` | `|s, ctx: &Context, cmd: &CommandInteraction|` (and `&ComponentInteraction`, `&ModalInteraction`, `&AutocompleteInteraction`); `Framework: EventHandler` |
| `BotError`, `HandlerResult` | `Error`, `Result` (the old names remain in `framework`) |

New: `zaun_bot::testing`, a fake host for native tests.

## TypeScript

The `Client` is the API. `Bot`, `@zaun/bot/classic`, `EventContext`, `BotMessage` and the old
interaction classes are gone.

| 0.7 | 0.8 |
|---|---|
| `messages`, `community`, `storage`, `http`, `timers`, `log`, `presence`, `voice`, `audio`, `dms`, `channels`, `audit`, `setCommands` from `@zaun/bot`, and the `raw` namespace | `@zaun/bot/raw` only; its reads return plain records |
| `new Bot()`, `bot.command(..)`, `bot.subcommand(..)`, `bot.component(..)`, `bot.modal(..)`, chained guards | `new Client()`, `client.commands.add(def, execute, { cooldown, botNeeds, roles, check, autocomplete })`, `client.commands.subcommand('a b', ..)`, `client.components.add(..)`, `client.modals.add(..)` |
| `export const { init, … } = bot.exports()` | `export default client` (or `client.exports()`) |
| `@zaun/bot/classic` | removed |

See [Getting started (TypeScript)](getting-started-ts.md) and [the object layer](objects.md).
