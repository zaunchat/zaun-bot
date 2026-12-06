# Interactions and responses

An **interaction** is a member using one of the bot's commands, clicking a component on one of
its messages, typing in an autocomplete option, or submitting its modal.

| `type` | Interaction | Handler |
|---|---|---|
| 2 | application command | `on_command` |
| 3 | message component | `on_component` |
| 4 | autocomplete | `on_autocomplete` (return the choices) |
| 5 | modal submit | `on_modal` |

## Answering

The first answer must come **within 3 seconds** of the host receiving the interaction:

| Callback `type` | `Context` method | Allowed for | Effect |
|---|---|---|---|
| 4 `CHANNEL_MESSAGE_WITH_SOURCE` | `reply`, `reply_ephemeral` | command, component, modal | a message in the channel, or only for the invoker |
| 5 `DEFERRED_CHANNEL_MESSAGE_WITH_SOURCE` | `defer(ephemeral)` | command, component, modal | "thinking…"; finish with `edit_original` |
| 6 `DEFERRED_UPDATE_MESSAGE` | `defer_update` | component, modal from a component | nothing visible yet |
| 7 `UPDATE_MESSAGE` | `update_message` | component, modal from a component | replaces the clicked message (must be the bot's) |
| 8 `APPLICATION_COMMAND_AUTOCOMPLETE_RESULT` | return from `on_autocomplete` | autocomplete | ≤ 25 suggestions |
| 9 `MODAL` | `show_modal` | command, component | opens a form |

After the first answer, for **15 minutes**:

- `ctx.followup(..)`: up to 10 more messages (ephemeral or not);
- `ctx.edit_original(..)`: replace the first answer (ends a deferred "thinking" state);
- `ctx.delete_original()`.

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

`Context` carries the interaction id, the channel, the invoker (`member`), the bot's effective
permissions in the channel (`app_permissions`), the invoker's locale if known, and for components
the message holding the component. The data comes separately:

- `CommandData`: command id, name, kind, `group`/`sub_command` path, options (validated),
  `resolved` objects, `target_id` for user and message commands;
- `ComponentData`: `custom_id`, `component_type`, selected `values`, `resolved`;
- `ModalData`: the modal's `custom_id` and each input's `custom_id` with its `value` or
  `values` (`modal.text("subject")`).

## Security

Only the bot that received an interaction can answer it: the host checks that the answer comes
from that bot's own connection, so there are no tokens to leak. A component interaction is
accepted only if the member can read the message and the component exists and is enabled;
a modal submit only if this member has that modal open.
