/** Modal submissions and their fields. */

import type * as wit from 'zaun:bot/types@0.5.0';
import { ZaunValidationError } from '../errors.js';
import { toBody, type MessagePayload } from '../message.js';
import { RepliableInteraction } from './base.js';
import { Member, member } from '../member.js';
import { type Message, message } from '../message-object.js';

/** The submitted values by `custom_id` (discord.js's `ModalSubmitFields`). */
export class ModalSubmitFields {
  constructor(private readonly data: wit.ModalData) {}

  /** Every submitted value. */
  get all(): readonly wit.ModalValue[] {
    return this.data.components;
  }

  getField(customId: string, required = true): wit.ModalValue | null {
    const f = this.data.components.find((c) => c.customId === customId) ?? null;
    if (!f && required) throw new ZaunValidationError(`fields.${customId}`, 'was not submitted');
    return f;
  }
  /** A text input's value (`''` when left empty and optional). */
  getTextInputValue(customId: string): string {
    return this.getField(customId)?.value ?? '';
  }
  /** Values of a select, radio group or checkbox group. */
  getStringSelectValues(customId: string): string[] {
    return this.getField(customId, false)?.values ?? [];
  }
  /** A radio group's choice. */
  getRadioValue(customId: string): string | null {
    return this.getStringSelectValues(customId)[0] ?? null;
  }
  /** A checkbox. */
  getCheckbox(customId: string): boolean {
    return this.getField(customId, false)?.value === 'true';
  }
  /** Members chosen in a user select. */
  getSelectedMembers(customId: string): Member[] {
    const ids = new Set(this.getStringSelectValues(customId));
    return this.data.resolved.members.filter((m) => ids.has(m.memberId)).map((m) => member(m));
  }
  /** Files uploaded in a file upload. */
  getUploadedFiles(customId: string): wit.Attachment[] {
    const ids = new Set(this.getStringSelectValues(customId));
    return this.data.resolved.attachments.filter((a) => ids.has(a.attachmentId));
  }
}

/** A submitted modal. */
export class ModalSubmitInteraction extends RepliableInteraction {
  readonly customId: string;
  readonly fields: ModalSubmitFields;
  /** For a modal opened from a component: the message holding it. */
  readonly message: Message | undefined;

  constructor(raw: wit.Interaction, data: wit.ModalData) {
    super(raw);
    this.customId = data.customId;
    this.fields = new ModalSubmitFields(data);
    this.message = message(raw.message);
  }

  override isModalSubmit(): this is ModalSubmitInteraction { return true; }

  /** For a modal opened from a component: replaces that message. */
  update(payload: MessagePayload): void {
    this.sendResponse({ tag: 'update-message', val: toBody(payload) });
  }
  deferUpdate(): void {
    this.sendResponse({ tag: 'deferred-update' });
    this.deferred = true;
  }
}
