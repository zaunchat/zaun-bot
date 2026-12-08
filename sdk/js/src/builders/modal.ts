/** Modals (spec §8.14): labels around inputs, and text. */

import type * as wit from 'zaun:bot/types@0.5.0';
import { ZaunValidationError } from '../errors.js';
import { Limits } from '../limits.js';
import { count, customId, text } from '../validate.js';
import { CheckboxBuilder, CheckboxGroupBuilder, FileUploadBuilder, RadioGroupBuilder } from './choices.js';
import { ActionRowBuilder, StringSelectMenuBuilder, type RowComponent } from './components.js';
import { TextDisplayBuilder } from './layout.js';
import { TextInputBuilder } from './text-input.js';

export { CheckboxBuilder, CheckboxGroupBuilder, FileUploadBuilder, RadioGroupBuilder } from './choices.js';
export { TextInputBuilder, TextInputStyle } from './text-input.js';

/** What a label may hold. */
export type LabelComponent =
  | TextInputBuilder | Exclude<RowComponent, import('./components.js').ButtonBuilder>
  | FileUploadBuilder | RadioGroupBuilder | CheckboxGroupBuilder | CheckboxBuilder;

/** Type 18: a modal field's label around one input. */
export class LabelBuilder {
  private label = '';
  private description?: string;
  private component?: LabelComponent;
  setLabel(label: string): this {
    this.label = text('label.label', label, 1, Limits.labelText);
    return this;
  }
  setDescription(description: string): this {
    this.description = text('label.description', description, 1, Limits.labelDescription);
    return this;
  }
  setComponent(component: LabelComponent): this {
    this.component = component;
    return this;
  }
  /** discord.js-style aliases. */
  setTextInputComponent(c: TextInputBuilder): this {
    return this.setComponent(c);
  }
  setStringSelectMenuComponent(c: StringSelectMenuBuilder): this {
    return this.setComponent(c);
  }
  toWit(): wit.Label {
    const c = this.component;
    if (!c) throw new ZaunValidationError('label.component', 'needs an input');
    text('label.label', this.label, 1, Limits.labelText);
    let child: wit.LabelChild;
    if (c instanceof TextInputBuilder) child = { tag: 'text-input', val: c.toWit() };
    else if (c instanceof StringSelectMenuBuilder) child = { tag: 'string-select', val: c.toWit() };
    else if (c instanceof FileUploadBuilder) child = { tag: 'file-upload', val: c.toWit() };
    else if (c instanceof RadioGroupBuilder) child = { tag: 'radio-group', val: c.toWit() };
    else if (c instanceof CheckboxGroupBuilder) child = { tag: 'checkbox-group', val: c.toWit() };
    else if (c instanceof CheckboxBuilder) child = { tag: 'checkbox', val: c.toWit() };
    else child = { tag: 'entity-select', val: c.toWit() };
    return { id: undefined, label: this.label, description: this.description, component: child };
  }
}

/** A modal (callback type 9): 1–5 labels or text displays. */
export class ModalBuilder {
  private id = '';
  private title = '';
  private items: (LabelBuilder | TextDisplayBuilder)[] = [];

  setCustomId(id: string): this {
    this.id = customId('modal.custom_id', id);
    return this;
  }
  setTitle(title: string): this {
    this.title = text('modal.title', title, 1, Limits.modalTitle);
    return this;
  }
  addLabelComponents(...labels: LabelBuilder[]): this {
    this.items.push(...labels);
    return this;
  }
  addTextDisplayComponents(...texts: TextDisplayBuilder[]): this {
    this.items.push(...texts);
    return this;
  }
  /** Shortcut: a labelled text input. */
  addTextInput(label: string, input: TextInputBuilder): this {
    return this.addLabelComponents(new LabelBuilder().setLabel(label).setComponent(input));
  }
  /**
   * discord.js v14 style: rows each holding one text input become labelled inputs (the label is
   * the input's custom id unless `setLabel` was called on a {@link LabelBuilder}).
   */
  addComponents(...rows: ActionRowBuilder<never>[] | (LabelBuilder | TextDisplayBuilder)[]): this {
    for (const r of rows) {
      if (r instanceof ActionRowBuilder) throw new ZaunValidationError('modal.components', 'use labels (LabelBuilder) in modals');
      this.items.push(r);
    }
    return this;
  }
  toWit(): wit.Modal {
    customId('modal.custom_id', this.id);
    text('modal.title', this.title, 1, Limits.modalTitle);
    count('modal.components', this.items.length, 1, Limits.modalItems);
    return {
      customId: this.id,
      title: this.title,
      components: this.items.map((i) => i instanceof LabelBuilder
        ? { tag: 'label' as const, val: i.toWit() }
        : { tag: 'text-display' as const, val: i.toWit() }),
    };
  }
}
