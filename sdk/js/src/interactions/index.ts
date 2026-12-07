/** Turns a WIT interaction into the matching class. */

import type * as wit from 'zaun:bot/types@0.4.0';
import {
  AutocompleteInteraction, ChatInputCommandInteraction, MessageContextMenuCommandInteraction,
  UserContextMenuCommandInteraction,
} from './command.js';
import { MessageComponentInteraction } from './component.js';
import { ModalSubmitInteraction } from './modal.js';

export * from './base.js';
export * from './command.js';
export * from './component.js';
export * from './modal.js';
export { CommandInteractionOptionResolver } from './options.js';

/** Any interaction a bot can receive. */
export type Interaction =
  | ChatInputCommandInteraction | UserContextMenuCommandInteraction | MessageContextMenuCommandInteraction
  | MessageComponentInteraction | ModalSubmitInteraction | AutocompleteInteraction;

/** The class for `raw`. */
export function interactionFromWit(raw: wit.Interaction): Interaction {
  const d = raw.data;
  switch (d.tag) {
    case 'command':
      if (d.val.kind === 'user') return new UserContextMenuCommandInteraction(raw, d.val);
      if (d.val.kind === 'message') return new MessageContextMenuCommandInteraction(raw, d.val);
      return new ChatInputCommandInteraction(raw, d.val);
    case 'autocomplete':
      return new AutocompleteInteraction(raw, d.val);
    case 'component':
      return new MessageComponentInteraction(raw, d.val);
    case 'modal-submit':
      return new ModalSubmitInteraction(raw, d.val);
  }
}
