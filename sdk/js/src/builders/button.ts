/** Buttons (component type 2). */

import type * as wit from 'zaun:bot/types@1.1.0';
import { ZaunValidationError } from '../errors.js';
import { Limits } from '../limits.js';
import { customId, emoji, httpsUrl, text } from '../validate.js';

/** Button styles (the protocol's numbers; premium 6 is not supported). */
export const ButtonStyle = { Primary: 1, Secondary: 2, Success: 3, Danger: 4, Link: 5 } as const;
export type ButtonStyle = (typeof ButtonStyle)[keyof typeof ButtonStyle];

const STYLE: Record<ButtonStyle, wit.ButtonStyle> = {
  1: 'primary', 2: 'secondary', 3: 'success', 4: 'danger', 5: 'link',
};

/** Type 2. */
export class ButtonBuilder {
  private style: ButtonStyle = ButtonStyle.Secondary;
  private label?: string;
  private emojiValue?: string;
  private id?: string;
  private url?: string;
  private disabled = false;

  setStyle(style: ButtonStyle): this {
    this.style = style;
    return this;
  }
  setLabel(label: string): this {
    this.label = text('button.label', label, 1, Limits.buttonLabel);
    return this;
  }
  setEmoji(value: string): this {
    this.emojiValue = emoji('button.emoji', value);
    return this;
  }
  setCustomId(id: string): this {
    this.id = customId('button.custom_id', id);
    return this;
  }
  /** A link button (`https://` only; opened after the reader confirms). Sets the style. */
  setURL(url: string): this {
    this.url = httpsUrl('button.url', url);
    this.style = ButtonStyle.Link;
    return this;
  }
  setDisabled(disabled = true): this {
    this.disabled = disabled;
    return this;
  }
  /** The custom id, if any. */
  get customId(): string | undefined {
    return this.id;
  }

  toWit(): wit.Button {
    if (!this.label && !this.emojiValue) throw new ZaunValidationError('button', 'needs a label or an emoji');
    const link = this.style === ButtonStyle.Link;
    if (link ? !this.url || this.id : !this.id || this.url) {
      throw new ZaunValidationError('button', link ? 'a link button needs a URL and no custom id'
        : 'needs a custom id and no URL');
    }
    return {
      id: undefined,
      style: STYLE[this.style],
      label: this.label,
      emoji: this.emojiValue,
      customId: this.id,
      url: this.url,
      disabled: this.disabled,
    };
  }
}
