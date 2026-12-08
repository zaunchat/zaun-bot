/** Modal choice inputs: radio and checkbox groups, checkboxes, file uploads (types 19, 21–23). */

import type * as wit from 'zaun:bot/types@0.6.0';
import { Limits } from '../limits.js';
import { count, customId, int, text } from '../validate.js';

export interface ChoiceInput { label: string; value: string; description?: string }

function choices(field: string, list: ChoiceInput[], [min, max]: readonly [number, number]): wit.ChoiceOption[] {
  count(field, list.length, min, max);
  return list.map((o) => ({
    label: text(`${field}.label`, o.label, 1, Limits.selectOptionText),
    value: text(`${field}.value`, o.value, 1, Limits.selectOptionText),
    description: o.description,
  }));
}

/** Type 21: one choice of 2–10. */
export class RadioGroupBuilder {
  private id = '';
  private options: ChoiceInput[] = [];
  private required?: boolean;
  setCustomId(id: string): this {
    this.id = customId('radio_group.custom_id', id);
    return this;
  }
  addOptions(...options: ChoiceInput[]): this {
    this.options.push(...options);
    return this;
  }
  setRequired(required = true): this {
    this.required = required;
    return this;
  }
  toWit(): wit.RadioGroup {
    return { id: undefined, customId: customId('radio_group.custom_id', this.id), options: choices('radio_group.options', this.options, Limits.radioOptions), required: this.required };
  }
}

/** Type 22: several choices of 1–10. */
export class CheckboxGroupBuilder {
  private id = '';
  private options: ChoiceInput[] = [];
  private min?: number;
  private max?: number;
  private required?: boolean;
  setCustomId(id: string): this {
    this.id = customId('checkbox_group.custom_id', id);
    return this;
  }
  addOptions(...options: ChoiceInput[]): this {
    this.options.push(...options);
    return this;
  }
  setMinValues(n: number): this {
    this.min = int('checkbox_group.min_values', n, 0, 10);
    return this;
  }
  setMaxValues(n: number): this {
    this.max = int('checkbox_group.max_values', n, 1, 10);
    return this;
  }
  setRequired(required = true): this {
    this.required = required;
    return this;
  }
  toWit(): wit.CheckboxGroup {
    return {
      id: undefined, customId: customId('checkbox_group.custom_id', this.id),
      options: choices('checkbox_group.options', this.options, Limits.checkboxOptions),
      minValues: this.min, maxValues: this.max, required: this.required,
    };
  }
}

/** Type 23: one yes/no box (never required). */
export class CheckboxBuilder {
  private id = '';
  private checked = false;
  setCustomId(id: string): this {
    this.id = customId('checkbox.custom_id', id);
    return this;
  }
  setDefault(checked = true): this {
    this.checked = checked;
    return this;
  }
  toWit(): wit.Checkbox {
    return { id: undefined, customId: customId('checkbox.custom_id', this.id), isDefault: this.checked };
  }
}

/** Type 19: files the invoker uploads. */
export class FileUploadBuilder {
  private id = '';
  private min?: number;
  private max?: number;
  private required?: boolean;
  setCustomId(id: string): this {
    this.id = customId('file_upload.custom_id', id);
    return this;
  }
  setMinValues(n: number): this {
    this.min = int('file_upload.min_values', n, 0, Limits.fileUploads);
    return this;
  }
  setMaxValues(n: number): this {
    this.max = int('file_upload.max_values', n, 1, Limits.fileUploads);
    return this;
  }
  setRequired(required = true): this {
    this.required = required;
    return this;
  }
  toWit(): wit.FileUpload {
    return { id: undefined, customId: customId('file_upload.custom_id', this.id), minValues: this.min, maxValues: this.max, required: this.required };
  }
}
