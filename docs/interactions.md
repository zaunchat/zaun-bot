# Interactions and responses

An **interaction** is a member using one of the bot's commands, clicking a component on one of
its messages, typing in an autocomplete option, or submitting its modal.

Each reaches `EventHandler::interaction_create(ctx, interaction)` as one case of `Interaction`
(or its route, with the [framework](sdk-helpers.md#the-framework)):

| `type` | Interaction | Rust (`Interaction::…`) |
|---|---|---|
| 2 | application command | `Command(CommandInteraction)` |
| 3 | message component | `Button(ComponentInteraction)`, `Select(ComponentInteraction)` |
| 4 | autocomplete | `Autocomplete(AutocompleteInteraction)` (answer with `respond(choices)`) |
| 5 | modal submit | `Modal(ModalInteraction)` |

```rust
use zaun_bot::prelude::*;

#[derive(Default)]
struct Hello;

impl EventHandler for Hello {
    fn commands(&mut self, _: &Config) -> Vec<CreateCommand> {
        vec![CreateCommand::new("hello", "Say hello")]
    }

    fn interaction_create(&mut self, _: &Context, interaction: Interaction) -> Result {
        match interaction {
            Interaction::Command(cmd) if cmd.name() == "hello" => {
                cmd.reply(CreateReply::new().content("Hello!").ephemeral(true))?;
            }
            Interaction::Button(click) if click.custom_id() == "again" => {
                click.update("Hello again!")?;
            }
            _ => {}
        }
        Ok(())
    }
}

export_bot!(Hello);
```

An `Err` from `interaction_create` answers the invoker ephemerally with its sentence (host
refusals in plain words; `Error::user("…")` for your own).

## Answering

The first answer must come **within 3 seconds** of the host receiving the interaction:

| Callback `type` | Rust method | Allowed for | Effect |
|---|---|---|---|
| 4 `CHANNEL_MESSAGE_WITH_SOURCE` | `reply(..)` (`.ephemeral(true)` on the `CreateReply` for the invoker only) | command, component, modal | a message in the channel, or only for the invoker |
| 5 `DEFERRED_CHANNEL_MESSAGE_WITH_SOURCE` | `defer()`, `defer_ephemeral()` | command, component, modal | "thinking…"; finish with `edit_reply` |
| 6 `DEFERRED_UPDATE_MESSAGE` | `defer_update()` | component, modal from a component | nothing visible yet |
| 7 `UPDATE_MESSAGE` | `update(..)` | component, modal from a component | replaces the clicked message (must be the bot's) |
| 8 `APPLICATION_COMMAND_AUTOCOMPLETE_RESULT` | `respond(choices)` | autocomplete | ≤ 25 suggestions |
| 9 `MODAL` | `show_modal(..)` | command, component | opens a form |

After the first answer, for **15 minutes**:

- `follow_up(..)`: up to 10 more messages (ephemeral or not);
- `edit_reply(..)`: replace the first answer (ends a deferred "thinking" state);
- `delete_reply()`.

The low-level calls (`respond(Response)`, `reply_ephemeral`, `followup`, `edit_original`, …)
stay on `InteractionContext`, which every interaction object gives with `context()`.

If no answer arrives in time, the invoker sees "the bot did not respond"
(`interaction.failed`). The runtime sends a deferral automatically when the bot has not answered
2.5 s after the interaction reached it, even if your handler has not started yet (it waited
behind a slow handler). Its later message or update still lands: the runtime routes it to the
deferred response (an ephemeral answer edits it; a public one becomes a follow-up). A later
`defer` does nothing, and a later modal is refused (`CONFLICT`, detail `deferred`): show a modal
first thing in the handler. In practice "did not respond" happens only when the bot traps.

## Ephemeral messages

A reply with the ephemeral flag reaches only the invoker. It is never stored in the channel and
disappears with the interaction (15 minutes). Use it for confirmations, errors and private
results.

## What the bot receives

Commands, components and modal submits have `id()`, the channel (`channel_id()`, `channel()`
to send to it), the invoker (`member()`), the bot's effective permissions in the channel
(`app_permissions()`) and the invoker's locale if known (`locale()`); an autocomplete has
`id()`, `member()` and `channel_id()` (the rest through `context()`), and
`Interaction::member()` works on any. Then, by kind:

- `CommandInteraction`: `name()`, `kind()`, `sub_command()`, `path()` (`"tickets open"`),
  options (validated) through `option(name).string()` / `integer()` / `member()` / … or
  `get::<T>(name)`, their `resolved` objects, `target_id()` for user and message commands;
- `ComponentInteraction`: `custom_id()`, `is_button()`, selected `values()`, and `message()`,
  the message holding the component;
- `ModalInteraction`: the modal's `custom_id()` and each input's value by its custom id
  (`form.value("subject")`, `form.values("area")`);
- `AutocompleteInteraction`: `path()`, the `focused()` option, what was typed (`query()`)
  and the other options (`option(name)`).

`data()` gives the record as the host sent it (`CommandData`, `ComponentData`, `ModalData`).

## Security

Only the bot that received an interaction can answer it: the host checks that the answer comes
from that bot's own connection, so there are no tokens to leak. A component interaction is
accepted only if the member can read the message and the component exists and is enabled;
a modal submit only if this member has that modal open.
