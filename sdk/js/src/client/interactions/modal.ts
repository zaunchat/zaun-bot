/** Modal submissions and their fields. */

import type * as wit from 'zaun:bot/types@1.1.0';
import { Collection } from '../../collection.js';
import { ModalSubmitFields as Values } from '../../interactions/modal.js';
import { bodyOf } from '../payload.js';
import type { Client } from '../client.js';
import { Attachment } from '../structures/attachment.js';
import type { GuildMember } from '../structures/member.js';
import { Message } from '../structures/message.js';
import { InteractionType, RepliableInteraction, type InteractionReplyOptions, type InteractionResponse } from './base.js';

/** The submitted values, by `custom_id`. */
export class ModalSubmitFields {
  private readonly values: Values;

  constructor(readonly client: Client, private readonly data: wit.ModalData, private readonly channelId?: string) {
    this.values = new Values(data);
  }

  /** Every submitted value. */
  get fields(): Collection<string, wit.ModalValue> {
    return new Collection(this.data.components.map((c) => [c.customId, c] as const));
  }

  getField(customId: string, required = true): wit.ModalValue | null { return this.values.getField(customId, required); }
  /** A text input's value (`''` when left empty and optional). */
  getTextInputValue(customId: string): string { return this.values.getTextInputValue(customId); }
  /** Values of a select, radio group or checkbox group. */
  getStringSelectValues(customId: string): string[] { return this.values.getStringSelectValues(customId); }
  getRadioValue(customId: string): string | null { return this.values.getRadioValue(customId); }
  getCheckbox(customId: string): boolean { return this.values.getCheckbox(customId); }

  /** Members chosen in a user select. */
  getSelectedMembers(customId: string): Collection<string, GuildMember> {
    const ids = new Set(this.getStringSelectValues(customId));
    const picked = this.data.resolved.members.filter((m) => ids.has(m.memberId));
    return new Collection(picked.map((m) => [m.memberId, this.client.community.members._add(m)] as const));
  }

  /** Files uploaded in a file upload. */
  getUploadedFiles(customId: string): Collection<string, Attachment> {
    const ids = new Set(this.getStringSelectValues(customId));
    const files = this.data.resolved.attachments.filter((a) => ids.has(a.attachmentId));
    return new Collection(files.map((a) => [a.attachmentId, new Attachment(a, this.channelId)] as const));
  }
}

/** A submitted modal. */
export class ModalSubmitInteraction extends RepliableInteraction {
  readonly type = InteractionType.ModalSubmit;
  readonly customId: string;
  readonly fields: ModalSubmitFields;
  /** For a modal opened from a component: the message holding it. */
  readonly message: Message | null;

  constructor(client: Client, raw: wit.Interaction, data: wit.ModalData) {
    super(client, raw);
    this.customId = data.customId;
    this.fields = new ModalSubmitFields(client, data, raw.channelId);
    this.message = raw.message ? new Message(client, raw.message) : null;
  }

  override isModalSubmit(): this is ModalSubmitInteraction { return true; }

  /** Whether it was opened from a component on a message. */
  isFromMessage(): boolean {
    return this.message !== null;
  }

  /** For a modal opened from a component: replaces that message. */
  update(payload: InteractionReplyOptions): Promise<InteractionResponse> {
    return this.respond(() => ({ tag: 'update-message', val: bodyOf(this.channelId, payload) }));
  }

  deferUpdate(): Promise<InteractionResponse> {
    return this.respond(() => ({ tag: 'deferred-update' }), true);
  }
}
