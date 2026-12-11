/** The object layer's interaction classes, and the class for each WIT interaction. */

import type * as wit from 'zaun:bot/types@1.2.0';
import type { Client } from '../client.js';
import {
  AutocompleteInteraction, ChatInputCommandInteraction, MessageContextMenuCommandInteraction,
  UserContextMenuCommandInteraction,
} from './command.js';
import { componentInteraction } from './component.js';
import { ModalSubmitInteraction } from './modal.js';

export * from './base.js';
export * from './command.js';
export * from './component.js';
export * from './modal.js';
export { CommandInteractionOptionResolver } from './options.js';

/** Any interaction a bot receives. Narrow with `isChatInputCommand()`, `isButton()`, … */
export type Interaction =
  | ChatInputCommandInteraction | UserContextMenuCommandInteraction | MessageContextMenuCommandInteraction
  | AutocompleteInteraction | import('./component.js').MessageComponentInteraction | ModalSubmitInteraction;

/** The class for `raw`. */
export function createInteraction(client: Client, raw: wit.Interaction): Interaction {
  const d = raw.data;
  switch (d.tag) {
    case 'command':
      if (d.val.kind === 'user') return new UserContextMenuCommandInteraction(client, raw, d.val);
      if (d.val.kind === 'message') return new MessageContextMenuCommandInteraction(client, raw, d.val);
      return new ChatInputCommandInteraction(client, raw, d.val);
    case 'autocomplete':
      return new AutocompleteInteraction(client, raw, d.val);
    case 'component':
      return componentInteraction(client, raw, d.val);
    case 'modal-submit':
      return new ModalSubmitInteraction(client, raw, d.val);
  }
}
