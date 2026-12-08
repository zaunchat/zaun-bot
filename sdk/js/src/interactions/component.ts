/** Component interactions: button clicks and select menus. */

import type * as wit from 'zaun:bot/types@0.5.0';
import { toBody, type MessagePayload } from '../message.js';
import { ModalCapableInteraction } from './base.js';
import { type Message, message } from '../message-object.js';

/** Component types (Discord's numbers). */
export const ComponentType = {
  ActionRow: 1, Button: 2, StringSelect: 3, TextInput: 4, UserSelect: 5, RoleSelect: 6,
  MentionableSelect: 7, ChannelSelect: 8, Section: 9, TextDisplay: 10, Thumbnail: 11,
  MediaGallery: 12, File: 13, Separator: 14, Container: 17, Label: 18, FileUpload: 19,
  RadioGroup: 21, CheckboxGroup: 22, Checkbox: 23,
} as const;

/** A click on a button or a choice in a select (discord.js's `MessageComponentInteraction`). */
export class MessageComponentInteraction extends ModalCapableInteraction {
  readonly customId: string;
  readonly componentType: number;
  /** The message holding the component. */
  readonly message: Message | undefined;
  /** The WIT component data. */
  readonly component: wit.ComponentData;

  constructor(raw: wit.Interaction, data: wit.ComponentData) {
    super(raw);
    this.component = data;
    this.customId = data.customId;
    this.componentType = data.componentType;
    this.message = message(raw.message);
  }

  override isMessageComponent(): this is MessageComponentInteraction { return true; }
  override isButton(): boolean { return this.componentType === ComponentType.Button; }
  override isStringSelectMenu(): boolean { return this.componentType === ComponentType.StringSelect; }
  override isUserSelectMenu(): boolean { return this.componentType === ComponentType.UserSelect; }
  override isRoleSelectMenu(): boolean { return this.componentType === ComponentType.RoleSelect; }
  override isMentionableSelectMenu(): boolean { return this.componentType === ComponentType.MentionableSelect; }
  override isChannelSelectMenu(): boolean { return this.componentType === ComponentType.ChannelSelect; }
  override isAnySelectMenu(): boolean {
    return this.componentType >= ComponentType.StringSelect && this.componentType !== ComponentType.TextInput
      && this.componentType <= ComponentType.ChannelSelect;
  }

  /** Chosen values of a select (option values or ids). */
  get values(): string[] {
    return this.component.values;
  }

  /** Replaces the message holding the component (it must be the bot's). */
  update(payload: MessagePayload): void {
    this.sendResponse({ tag: 'update-message', val: toBody(payload) });
  }

  /** Acknowledges the click without changing anything yet; finish with `editReply`. */
  deferUpdate(): void {
    this.sendResponse({ tag: 'deferred-update' });
    this.deferred = true;
  }
}

/** discord.js names for narrowing. */
export type ButtonInteraction = MessageComponentInteraction;
export type StringSelectMenuInteraction = MessageComponentInteraction;
export type UserSelectMenuInteraction = MessageComponentInteraction;
export type RoleSelectMenuInteraction = MessageComponentInteraction;
export type MentionableSelectMenuInteraction = MessageComponentInteraction;
export type ChannelSelectMenuInteraction = MessageComponentInteraction;
