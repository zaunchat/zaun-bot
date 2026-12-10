/**
 * `@zaun/bot/classic`: everything `@zaun/bot` exports, with the names the `Bot` framework's
 * objects had before the object layer (`Client`) took them: `Message`, the interaction classes
 * (`ChatInputCommandInteraction`, …, `Interaction`) and `VoiceState` (the player's state).
 * Import from here when code that uses `Bot` names those types.
 *
 * @packageDocumentation
 */

export * from './index.js';
export { Message } from './message-object.js';
export type { VoiceState } from './voice.js';
export {
  BaseInteraction, RepliableInteraction, ModalCapableInteraction, ChatInputCommandInteraction,
  UserContextMenuCommandInteraction, MessageContextMenuCommandInteraction, AutocompleteInteraction,
  MessageComponentInteraction, ModalSubmitInteraction, ModalSubmitFields, CommandInteractionOptionResolver,
  type ButtonInteraction, type StringSelectMenuInteraction, type UserSelectMenuInteraction,
  type RoleSelectMenuInteraction, type MentionableSelectMenuInteraction, type ChannelSelectMenuInteraction,
  type Interaction,
} from './interactions/index.js';
