/** Action rows (component type 1). */

import type * as wit from 'zaun:bot/types@1.1.0';
import { ZaunValidationError } from '../errors.js';
import { Limits } from '../limits.js';
import { ButtonBuilder } from './button.js';
import {
  ChannelSelectMenuBuilder, MentionableSelectMenuBuilder, RoleSelectMenuBuilder, StringSelectMenuBuilder,
  UserSelectMenuBuilder,
} from './select.js';

/** What an action row may hold. */
export type RowComponent =
  | ButtonBuilder | StringSelectMenuBuilder | UserSelectMenuBuilder | RoleSelectMenuBuilder
  | MentionableSelectMenuBuilder | ChannelSelectMenuBuilder;

function rowItem(c: RowComponent): wit.RowItem {
  if (c instanceof ButtonBuilder) return { tag: 'button', val: c.toWit() };
  if (c instanceof StringSelectMenuBuilder) return { tag: 'string-select', val: c.toWit() };
  return { tag: 'entity-select', val: c.toWit() };
}

/** Type 1: up to five buttons, or one select. */
export class ActionRowBuilder<T extends RowComponent = RowComponent> {
  readonly components: T[] = [];

  constructor(components: T[] = []) {
    this.addComponents(...components);
  }

  addComponents(...components: T[]): this {
    this.components.push(...components);
    return this;
  }
  setComponents(...components: T[]): this {
    this.components.length = 0;
    return this.addComponents(...components);
  }

  toWit(): wit.ActionRow {
    const n = this.components.length;
    const buttons = this.components.filter((c) => c instanceof ButtonBuilder).length;
    if (n === 0 || (n > 1 && buttons !== n) || buttons > Limits.buttonsPerRow) {
      throw new ZaunValidationError('action_row', 'holds 1–5 buttons or exactly one select');
    }
    return { id: undefined, components: this.components.map(rowItem) };
  }
}
