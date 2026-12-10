/** Command options (Discord's option types 3–11). */

import type * as wit from 'zaun:bot/types@1.1.0';
import { ZaunValidationError } from '../errors.js';
import { Limits } from '../limits.js';
import { commandName, count, int, text } from '../validate.js';

/** Option types (Discord's numbers; 1 and 2 are sub-commands and groups). */
export const ApplicationCommandOptionType = {
  Subcommand: 1, SubcommandGroup: 2, String: 3, Integer: 4, Boolean: 5, User: 6, Channel: 7,
  Role: 8, Mentionable: 9, Number: 10, Attachment: 11,
} as const;
export type ApplicationCommandOptionType = (typeof ApplicationCommandOptionType)[keyof typeof ApplicationCommandOptionType];

const KINDS: Record<number, wit.OptionKind> = {
  3: 'string', 4: 'integer', 5: 'boolean', 6: 'user', 7: 'channel', 8: 'role', 9: 'mentionable', 10: 'number', 11: 'attachment',
};

/** The WIT option kind of a value option type. */
export function toOptionKind(t: ApplicationCommandOptionType): wit.OptionKind {
  const k = KINDS[t];
  if (!k) throw new ZaunValidationError('options.type', 'is not a value option');
  return k;
}

/** One value option (used through `addStringOption(o => …)` and friends). */
export class OptionBuilder {
  name = '';
  description = '';
  required = false;
  private nameLoc?: Record<string, string>;
  private descLoc?: Record<string, string>;
  private choices: { name: string; value: string | number; nameLocalizations?: Record<string, string> }[] = [];
  private channelTypes: string[] = [];
  private minValue?: number;
  private maxValue?: number;
  private minLength?: number;
  private maxLength?: number;
  private autocomplete = false;

  constructor(readonly type: ApplicationCommandOptionType) {}

  setName(name: string): this {
    this.name = commandName('options.name', name);
    return this;
  }
  setDescription(description: string): this {
    this.description = text('options.description', description, 1, Limits.commandDescription);
    return this;
  }
  setRequired(required = true): this {
    this.required = required;
    return this;
  }
  setNameLocalizations(map: Record<string, string>): this {
    this.nameLoc = map;
    return this;
  }
  setDescriptionLocalizations(map: Record<string, string>): this {
    this.descLoc = map;
    return this;
  }
  /** Fixed choices (string, integer and number options). */
  addChoices(...choices: { name: string; value: string | number; nameLocalizations?: Record<string, string> }[]): this {
    for (const c of choices) text('options.choices.name', c.name, 1, Limits.choiceText);
    this.choices.push(...choices);
    count('options.choices', this.choices.length, 0, Limits.choices);
    return this;
  }
  /** Channel kinds offered (channel options). */
  addChannelTypes(...kinds: string[]): this {
    this.channelTypes.push(...kinds);
    return this;
  }
  setMinValue(n: number): this {
    this.minValue = n;
    return this;
  }
  setMaxValue(n: number): this {
    this.maxValue = n;
    return this;
  }
  setMinLength(n: number): this {
    this.minLength = int('options.min_length', n, 0, Limits.optionLength);
    return this;
  }
  setMaxLength(n: number): this {
    this.maxLength = int('options.max_length', n, 1, Limits.optionLength);
    return this;
  }
  /** Suggest values as the invoker types (the command's `autocomplete` handler); not with choices. */
  setAutocomplete(autocomplete = true): this {
    this.autocomplete = autocomplete;
    return this;
  }

  private choice(c: { value: string | number }): wit.ChoiceValue {
    if (this.type === 3) {
      if (typeof c.value !== 'string') throw new ZaunValidationError('options.choices.value', 'must be a string');
      return { tag: 'text', val: text('options.choices.value', c.value, 1, Limits.choiceText) };
    }
    if (typeof c.value !== 'number') throw new ZaunValidationError('options.choices.value', 'must be a number');
    if (this.type === 4) {
      if (!Number.isSafeInteger(c.value)) throw new ZaunValidationError('options.choices.value', 'must be an integer');
      return { tag: 'integer', val: BigInt(c.value) };
    }
    return { tag: 'number', val: c.value };
  }

  toWit(): wit.CommandOption {
    if (!this.name || !this.description) throw new ZaunValidationError('options', 'needs a name and a description');
    const choosable = this.type === 3 || this.type === 4 || this.type === 10;
    if ((this.choices.length || this.autocomplete) && !choosable) {
      throw new ZaunValidationError('options.choices', 'only on string, integer or number options');
    }
    if (this.choices.length && this.autocomplete) {
      throw new ZaunValidationError('options.autocomplete', 'not together with choices');
    }
    if (this.minValue !== undefined && this.maxValue !== undefined && this.minValue > this.maxValue) {
      throw new ZaunValidationError('options.min_value', 'above max_value');
    }
    const loc = (m?: Record<string, string>) => Object.entries(m ?? {}).map(([locale, t]) => ({ locale, text: t }));
    return {
      kind: toOptionKind(this.type),
      name: this.name,
      nameLocalizations: loc(this.nameLoc),
      description: this.description,
      descriptionLocalizations: loc(this.descLoc),
      required: this.required,
      choices: this.choices.map((c) => ({ name: c.name, nameLocalizations: loc(c.nameLocalizations), value: this.choice(c) })),
      channelTypes: this.channelTypes,
      minValue: this.minValue,
      maxValue: this.maxValue,
      minLength: this.minLength,
      maxLength: this.maxLength,
      autocomplete: this.autocomplete,
    };
  }
}
