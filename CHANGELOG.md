# Changelog

Notable changes to the zaun-bot SDKs (`zaun-bot` crate, `@zaun/bot` package) and `zbot`.
Each GitHub release also lists its commits.

## 0.8.0

The object style is the API of both SDKs. This is a breaking release for bot source code;
the WIT world does not change, so a bot built with 0.8 runs on the same hosts as one built
with 0.7, and `zbot pack` still writes the oldest world the bot needs.

### Breaking

- **Rust:** a bot implements `EventHandler` (one method per event, each taking `&Context` and
  the event's objects and returning `Result`). `EventContext` is now `Context`; the
  interaction's old `Context` is `InteractionContext`. Builders are the `Create*` family.
  Community, member, message and channel calls moved to managers. `Framework` requires
  `EventHandler`, and routes take the interaction objects.
- **Rust:** the raw WIT wrappers live only under `zaun_bot::raw` (`zaun_bot::messages` is
  `zaun_bot::raw::messages`, and so on for every interface). No deprecated aliases remain.
- **TypeScript:** `Client` is the API. `Bot`, `@zaun/bot/classic`, `EventContext`, the old
  `BotEvents`, the earlier `Member`/`Message` objects and interaction classes, and the root
  `raw` namespace are removed. The typed host wrappers live only in `@zaun/bot/raw` and take
  and return plain WIT records.

### Added

- Rust `Interaction` (`Command`, `Button`, `Select`, `Modal`, `Autocomplete`) with `reply`,
  `defer`, `edit_reply`, `follow_up`, `delete_reply`, `update`, `defer_update`, `show_modal`,
  `respond`.
- Managers: `community.members()`, `channels()`, `roles()`, `invites()`, `emojis()`,
  `stickers()`, `bans()`, `automod()`; `channel.messages()` (with `pin(id)`, `unpin(id)` and
  `delete(id)` for a message known only by id); `member.roles()`, `member.voice()`,
  `message.reactions()`; `ChannelHandle` for a channel id.
- `AutocompleteInteraction::{id, member, channel_id}`.
- `zaun_bot::testing`: a fake host for native (non-wasm) tests.
- TypeScript `client.commands.add(def, execute, { cooldown, botNeeds, roles, check,
  autocomplete })`, `client.commands.subcommand(path, ..)` (longest-path routing),
  `client.components` and `client.modals` (routes by custom id, `'prefix:'`, `RegExp` or test,
  with guards), `UserError` (answers the invoker), `client.now` as the cooldown clock.
- Message events delivered twice run once, in both SDKs (`Seen`).

### Migration (old call → new call)

Rust:

| 0.7 | 0.8 |
|---|---|
| `impl Bot for X` with `on_*(&mut self, ctx, ..)` | `impl EventHandler for X` with `message_create(&mut self, ctx: &Context, ..) -> Result`, … |
| `zaun_bot::messages::send(..)` (any interface) | `zaun_bot::raw::messages::send(..)` |
| `on_message_create(ctx, message, is_dm)` | `message_create(ctx, message)` and `direct_message(ctx, message)` |
| `on_member_join` / `on_member_leave` / `on_member_ban` / `on_member_unban` | `member_add` / `member_remove` / `ban_add` / `ban_remove` |
| `on_command`, `on_component`, `on_modal`, `on_autocomplete -> Vec<Choice>` | `interaction_create(ctx, Interaction)`; `Autocomplete(a)` → `a.respond(choices)` |
| `on_start(&Config)`, `on_config`, `on_timer`, `on_voice_event`, `on_review` | `start(ctx, config)`, `config_update`, `timer(ctx, id, tag)`, `voice_event`, `review` |
| `on_event` override to feed a `Cache` | `before_event(ctx, &event)` |
| `ctx.reply(..)` / `ctx.reply_ephemeral(..)` | `cmd.reply(CreateReply::new().content(..))` / `.ephemeral(true)` |
| `ctx.defer(true)`, `followup`, `edit_original`, `delete_original`, `update_message` | `cmd.defer_ephemeral()`, `follow_up`, `edit_reply`, `delete_reply`, `update` |
| `cmd.str("x")`, `cmd.member("user")`, `cmd.require::<T>("x")` | `cmd.option("x").string()?`, `cmd.option("user").member()?`, `cmd.get::<T>("x")` |
| `Reply::new(..).ephemeral()` | `CreateMessage` / `CreateReply` with `.ephemeral(true)` |
| `EmbedBuilder`, `Button`, `ActionRow`, `Select`, `Modal`, `TextInput`, `SlashCommand`, `SubCommand` | `CreateEmbed`, `CreateButton`, `CreateActionRow`, `CreateSelectMenu`, `CreateModal`, `CreateInputText`, `CreateCommand`, `CreateSubCommand` |
| `community.member(id)`, `members()`, `kick`, `ban`, `unban` | `community.members().fetch(id)`, `.list()`, `.kick(..)`; `community.bans().create(..)`, `.remove(..)` |
| `community.channel(id)`, `create_channel`, `role(id)`, `create_role` | `community.channels().fetch(id)`, `.create(..)`; `community.roles().fetch(id)`, `.create(..)` |
| `member.add_role`, `remove_role`, `set_display_name` | `member.roles().add(..)`, `.remove(..)`; `member.set_nickname` |
| `member.set_mute`, `set_deaf`, `move_to`, `disconnect` | `member.voice().set_mute(..)`, `set_deaf`, `set_channel`, `disconnect` |
| `channel.history`, `pins`, `bulk_delete`, `message(id)` | `channel.messages().history(..)`, `.pins(..)`, `.bulk_delete(..)`, `.fetch(id)` |
| `message.reactors`, `remove_reaction`, `clear_reactions` | `message.reactions().users(..)`, `.remove(..)`, `.remove_all()` |
| Routes `\|s, ctx: &Context, cmd: &CommandData\|` | `\|s, ctx: &Context, cmd: &CommandInteraction\|` |

TypeScript:

| 0.7 | 0.8 |
|---|---|
| `import { messages, storage, … } from '@zaun/bot'`, `raw.*` | `import { messages, storage, … } from '@zaun/bot/raw'` (plain records) |
| `new Bot()`, `bot.command(..)`, `bot.subcommand(..)` | `new Client()`, `client.commands.add(def, execute, guards)`, `client.commands.subcommand('a b', ..)` |
| `bot.component(..)`, `bot.modal(..)` | `client.components.add(..)`, `client.modals.add(..)` |
| `export const { init, … } = bot.exports()` | `export default client` (or `client.exports()`) |
| `@zaun/bot/classic` | removed |

The full table, with every renamed builder and manager, is in
[docs/upgrading-0.8.md](docs/upgrading-0.8.md).
