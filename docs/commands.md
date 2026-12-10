# Application commands

Three kinds, each with its type number:

| Kind | `type` | Shown as | Builder |
|---|---|---|---|
| Slash command | 1 `CHAT_INPUT` | `/name options…` in the composer | `CreateCommand::new(name, description)` |
| User command | 2 `USER` | Apps → name on a member | `CreateCommand::user(name)` |
| Message command | 3 `MESSAGE` | Apps → name on a message | `CreateCommand::message(name)` |

Return them from `EventHandler::commands`; the runtime registers them when the bot starts
(`command.set`, a bulk overwrite: commands keep their id when their name stays). With routes,
`Router::command(definition, handler)` registers the definition too. To change them at run
time call the low-level `zaun_bot::raw::commands::set` (it takes the built records:
`CreateCommand::build()`).

## Options

| `type` | Kind | Value the bot receives |
|---|---|---|
| 1 | sub-command | (path: `CommandData.sub_command`) |
| 2 | sub-command group | (path: `CommandData.group`) |
| 3 | string | `OptionValue::Text` |
| 4 | integer (\|x\| < 2^53) | `OptionValue::Integer` |
| 5 | boolean | `OptionValue::Boolean` |
| 6 | user | `OptionValue::Id` + `resolved.members` |
| 7 | channel | `OptionValue::Id` + `resolved.channels` |
| 8 | role | `OptionValue::Id` + `resolved.roles` |
| 9 | mentionable | `OptionValue::Id` + member or role in `resolved` |
| 10 | number | `OptionValue::Number` |
| 11 | attachment | `OptionValue::Id` + `resolved.attachments` |

Per option: `required` (required options come first), up to 25 `choices` (string, integer,
number), `min_value`/`max_value`, `min_length`/`max_length` (0–6 000), `channel_types`,
`autocomplete` (not together with choices), localizations.

The host **validates values before the bot sees them**: types, choices, bounds and required
options. A bot never receives an integer out of range or a missing required option.

```rust
use zaun_bot::prelude::*;
use zaun_bot::types::OptionKind;

CreateCommand::new("remind", "Reminders")
    .sub_command(
        CreateSubCommand::new("add", "Add a reminder")
            .option(CreateCommandOption::string("what", "What to remind").required())
            .option(CreateCommandOption::integer("minutes", "In how many minutes").required().range(1.0, 1440.0)),
    )
    .sub_command(CreateSubCommand::new("list", "Your reminders"));
```

TypeScript:

```ts
new SlashCommandBuilder().setName('remind').setDescription('Reminders')
  .addSubcommand((s) => s.setName('add').setDescription('Add a reminder')
    .addStringOption((o) => o.setName('what').setDescription('What to remind').setRequired(true))
    .addIntegerOption((o) => o.setName('minutes').setDescription('In how many minutes').setRequired(true).setMinValue(1).setMaxValue(1440)))
  .addSubcommand((s) => s.setName('list').setDescription('Your reminders'));
```

Read values on the [`CommandInteraction`](../crates/zaun-bot/src/interaction/command.rs):
`cmd.option("what").string()?`, `cmd.option("minutes").integer()?`, `.boolean()`, `.number()`,
`.member()`, `.role()`, `.channel()`, `.attachment()`, `.id()`. Each fails with a sentence the
invoker sees ("Missing option `what`.") when the option is absent or of another kind; `.ok()`
makes an optional one an `Option`. `cmd.get::<i64>("minutes")` reads a typed value or `None`,
and `cmd.sub_command()` / `cmd.path()` (`"remind add"`) tell which sub-command was used.

## Who can use a command

- Members need `USE_APPLICATION_COMMANDS` (on `@everyone` by default) and `VIEW_CHANNEL`.
- `default_member_permissions(bits)` (Rust also `.needs(Permissions)`) additionally requires
  those bits in the channel; `default_member_permissions(0)` (`.owner_only()`) makes a command
  owner-only.
- Clients list commands of enabled bots with `command.list` and show the bot's name beside
  each, since two bots may register the same name.

## Limits

100 slash, 15 user and 15 message commands per bot; ≤ 25 options and ≤ 25 choices; names 1–32
(slash: lowercase letters, digits, `-`, `_`); descriptions 1–100; ≤ 8 000 scalars of text per
command.
