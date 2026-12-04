/** Select menus (component types 3, 5–8). */

import type * as wit from 'zaun:bot/types@0.2.0';
import { ZaunValidationError } from '../errors.js';
import { Limits } from '../limits.js';
import { count, customId, emoji, int, text } from '../validate.js';

/** One option of a string select. */
export class StringSelectMenuOptionBuilder {
  label = '';
  value = '';
  description?: string;
  emoji?: string;
  isDefault = false;

  setLabel(label: string): this {
    this.label = text('select.options.label', label, 1, Limits.selectOptionText);
    return this;
  }
  setValue(value: string): this {
    this.value = text('select.options.value', value, 1, Limits.selectOptionText);
    return this;
  }
  setDescription(description: string): this {
    this.description = text('select.options.description', description, 1, Limits.selectOptionText);
    return this;
  }
  setEmoji(value: string): this {
    this.emoji = emoji('select.options.emoji', value);
    return this;
  }
  setDefault(isDefault = true): this {
    this.isDefault = isDefault;
    return this;
  }
  toWit(): wit.SelectOption {
    if (!this.label || !this.value) throw new ZaunValidationError('select.options', 'needs a label and a value');
    return { label: this.label, value: this.value, description: this.description, emoji: this.emoji, isDefault: this.isDefault };
  }
}

type OptionInput = StringSelectMenuOptionBuilder | { label: string; value: string; description?: string; emoji?: string; default?: boolean };

/** Shared fields of every select. */
abstract class SelectBuilder {
  protected id = '';
  protected placeholder?: string;
  protected min?: number;
  protected max?: number;
  protected required?: boolean;
  protected disabled = false;

  setCustomId(id: string): this {
    this.id = customId('select.custom_id', id);
    return this;
  }
  setPlaceholder(placeholder: string): this {
    this.placeholder = text('select.placeholder', placeholder, 1, Limits.selectPlaceholder);
    return this;
  }
  setMinValues(n: number): this {
    this.min = int('select.min_values', n, 0, Limits.selectOptions);
    return this;
  }
  setMaxValues(n: number): this {
    this.max = int('select.max_values', n, 1, Limits.selectOptions);
    return this;
  }
  /** In a modal: whether an answer is needed (default true). */
  setRequired(required = true): this {
    this.required = required;
    return this;
  }
  setDisabled(disabled = true): this {
    this.disabled = disabled;
    return this;
  }
  get customId(): string {
    return this.id;
  }
  protected check(): void {
    customId('select.custom_id', this.id);
    if ((this.min ?? 1) > (this.max ?? 1)) throw new ZaunValidationError('select.min_values', 'above max_values');
  }
}

/** Type 3. */
export class StringSelectMenuBuilder extends SelectBuilder {
  private options: StringSelectMenuOptionBuilder[] = [];

  addOptions(...options: OptionInput[]): this {
    for (const o of options) {
      if (o instanceof StringSelectMenuOptionBuilder) {
        this.options.push(o);
        continue;
      }
      const b = new StringSelectMenuOptionBuilder().setLabel(o.label).setValue(o.value).setDefault(o.default ?? false);
      if (o.description) b.setDescription(o.description);
      if (o.emoji) b.setEmoji(o.emoji);
      this.options.push(b);
    }
    count('select.options', this.options.length, 0, Limits.selectOptions);
    return this;
  }

  toWit(): wit.StringSelect {
    this.check();
    count('select.options', this.options.length, 1, Limits.selectOptions);
    if ((this.max ?? 1) > this.options.length) throw new ZaunValidationError('select.max_values', 'above the number of options');
    return {
      id: undefined, customId: this.id, options: this.options.map((o) => o.toWit()),
      placeholder: this.placeholder, minValues: this.min, maxValues: this.max,
      required: this.required, disabled: this.disabled,
    };
  }
}

/** Types 5–8: members, roles, both, or channels. */
abstract class EntitySelectBuilder extends SelectBuilder {
  protected abstract readonly kind: wit.EntityKind;
  protected defaults: wit.DefaultValue[] = [];
  protected channelTypes: string[] = [];

  toWit(): wit.EntitySelect {
    this.check();
    return {
      id: undefined, kind: this.kind, customId: this.id, placeholder: this.placeholder,
      minValues: this.min, maxValues: this.max, defaultValues: this.defaults,
      channelTypes: this.channelTypes, required: this.required, disabled: this.disabled,
    };
  }
}

/** Type 5: members. */
export class UserSelectMenuBuilder extends EntitySelectBuilder {
  protected readonly kind = 'user' as const;
  setDefaultUsers(...ids: string[]): this {
    this.defaults = ids.map((id) => ({ id, kind: 'user' as const }));
    return this;
  }
}

/** Type 6: roles. */
export class RoleSelectMenuBuilder extends EntitySelectBuilder {
  protected readonly kind = 'role' as const;
  setDefaultRoles(...ids: string[]): this {
    this.defaults = ids.map((id) => ({ id, kind: 'role' as const }));
    return this;
  }
}

/** Type 7: members and roles. */
export class MentionableSelectMenuBuilder extends EntitySelectBuilder {
  protected readonly kind = 'mentionable' as const;
  addDefaultUsers(...ids: string[]): this {
    this.defaults.push(...ids.map((id) => ({ id, kind: 'user' as const })));
    return this;
  }
  addDefaultRoles(...ids: string[]): this {
    this.defaults.push(...ids.map((id) => ({ id, kind: 'role' as const })));
    return this;
  }
}

/** Type 8: channels. */
export class ChannelSelectMenuBuilder extends EntitySelectBuilder {
  protected readonly kind = 'channel' as const;
  /** Channel kinds offered (`text`, `voice`, `announcement`, …). */
  setChannelTypes(...kinds: string[]): this {
    this.channelTypes = kinds;
    return this;
  }
  setDefaultChannels(...ids: string[]): this {
    this.defaults = ids.map((id) => ({ id, kind: 'channel' as const }));
    return this;
  }
}
