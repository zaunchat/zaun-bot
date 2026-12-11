/** Text inputs (component type 4), for modals. */

import type * as wit from 'zaun:bot/types@1.2.0';
import { ZaunValidationError } from '../errors.js';
import { Limits } from '../limits.js';
import { customId, int, text } from '../validate.js';

/** Text input styles (the protocol's numbers). */
export const TextInputStyle = { Short: 1, Paragraph: 2 } as const;
export type TextInputStyle = (typeof TextInputStyle)[keyof typeof TextInputStyle];

/** Type 4. Put it in a {@link LabelBuilder} (or pass it to `ModalBuilder.addTextInput`). */
export class TextInputBuilder {
  private id = '';
  private style: TextInputStyle = TextInputStyle.Short;
  private min?: number;
  private max?: number;
  private required?: boolean;
  private value?: string;
  private placeholder?: string;

  setCustomId(id: string): this {
    this.id = customId('text_input.custom_id', id);
    return this;
  }
  setStyle(style: TextInputStyle): this {
    this.style = style;
    return this;
  }
  setMinLength(n: number): this {
    this.min = int('text_input.min_length', n, 0, Limits.textInput);
    return this;
  }
  setMaxLength(n: number): this {
    this.max = int('text_input.max_length', n, 1, Limits.textInput);
    return this;
  }
  setRequired(required = true): this {
    this.required = required;
    return this;
  }
  setValue(value: string): this {
    this.value = text('text_input.value', value, 0, Limits.textInput);
    return this;
  }
  setPlaceholder(placeholder: string): this {
    this.placeholder = text('text_input.placeholder', placeholder, 1, Limits.textInputPlaceholder);
    return this;
  }
  get customId(): string {
    return this.id;
  }
  toWit(): wit.TextInput {
    customId('text_input.custom_id', this.id);
    if ((this.min ?? 0) > (this.max ?? Limits.textInput)) throw new ZaunValidationError('text_input.min_length', 'above max_length');
    return {
      id: undefined, customId: this.id, style: this.style === 2 ? 'paragraph' : 'short',
      minLength: this.min, maxLength: this.max, required: this.required,
      value: this.value, placeholder: this.placeholder,
    };
  }
}
