/**
 * What the object layer's `send`, `reply`, `edit` and `followUp` take: everything
 * `MessageOptions` takes, plus `flags`, `allowedMentions` and `files`.
 */

import type * as wit from 'zaun:bot/types@1.1.0';
import { EmbedBuilder } from '../builders/embed.js';
import { parseMentions } from '../mention.js';
import { toBody, type MessageOptions } from '../message.js';
import * as w from '../wit.js';

/** Message flag bits (`Ephemeral` only for interaction answers). */
export const MessageFlags = {
  SuppressEmbeds: 1 << 2,
  Ephemeral: 1 << 6,
  SuppressNotifications: 1 << 12,
  IsComponentsV2: 1 << 15,
} as const;

/** A file to upload with the message (capability `attachments`). */
export interface AttachmentPayload {
  /** The bytes, or text (sent as UTF-8). Never a path or URL: a bot has neither. */
  attachment: Uint8Array | string;
  name: string;
  /** The MIME type; guessed from `name`'s extension when absent. */
  contentType?: string;
}

/** A message to send, reply with or edit to. */
export interface BaseMessageOptions extends MessageOptions {
  /** `MessageFlags` bits, or their names: `Ephemeral`, `SuppressEmbeds`, `SuppressNotifications`, `IsComponentsV2`. */
  flags?: number | readonly (number | keyof typeof MessageFlags)[];
  /**
   * Who is notified. Zaun names mentions explicitly and notifies nobody by default: `users` and `roles` name them, and `parse` reads the
   * content's `<@id>`, `<@&id>` and `@everyone` of those kinds. `repliedUser` is ignored.
   */
  allowedMentions?: { parse?: readonly ('users' | 'roles' | 'everyone')[]; users?: readonly string[]; roles?: readonly string[]; repliedUser?: boolean };
  /** Files to upload first; their ids join `attachments`. */
  files?: readonly AttachmentPayload[];
}

/** Anything the object layer's message methods accept. */
export type MessageCreateOptions = string | EmbedBuilder | BaseMessageOptions;

const MIME: Record<string, string> = {
  png: 'image/png', jpg: 'image/jpeg', jpeg: 'image/jpeg', gif: 'image/gif', webp: 'image/webp',
  txt: 'text/plain', md: 'text/markdown', json: 'application/json', csv: 'text/csv', pdf: 'application/pdf',
  ogg: 'audio/ogg', opus: 'audio/ogg', mp3: 'audio/mpeg', wav: 'audio/wav', mp4: 'video/mp4', webm: 'video/webm',
};

function mimeOf(name: string): string {
  return MIME[name.split('.').pop()?.toLowerCase() ?? ''] ?? 'application/octet-stream';
}

function flagBits(f: BaseMessageOptions['flags']): number {
  if (f === undefined) return 0;
  if (typeof f === 'number') return f;
  return f.reduce<number>((all, x) => all | (typeof x === 'number' ? x : MessageFlags[x]), 0);
}

function mentions(o: BaseMessageOptions): MessageOptions['mentions'] {
  const a = o.allowedMentions;
  if (!a) return o.mentions;
  const parsed = parseMentions(typeof o.content === 'string' ? o.content : '');
  const parse = new Set(a.parse ?? []);
  return {
    everyone: (o.mentions?.everyone ?? false) || (parse.has('everyone') && parsed.everyone),
    members: [...(o.mentions?.members ?? []), ...(a.users ?? []), ...(parse.has('users') ? parsed.members : [])],
    roles: [...(o.mentions?.roles ?? []), ...(a.roles ?? []), ...(parse.has('roles') ? parsed.roles : [])],
  };
}

const utf8 = new TextEncoder();

/**
 * The WIT body of `payload` for a message in `channelId`: flags and mentions mapped, `files`
 * uploaded (one `messages.upload` each, before the message is sent). Throws on a broken payload.
 */
export function bodyOf(channelId: string, payload: MessageCreateOptions, ephemeral?: boolean): wit.MessageBody {
  if (typeof payload === 'string' || payload instanceof EmbedBuilder) return toBody(payload, ephemeral);
  const bits = flagBits(payload.flags);
  const uploaded = (payload.files ?? []).map((f) => {
    const bytes = typeof f.attachment === 'string' ? utf8.encode(f.attachment) : f.attachment;
    return w.messages.upload(channelId, f.name, f.contentType ?? mimeOf(f.name), bytes);
  });
  const options: MessageOptions = {
    ...payload,
    attachments: [...(payload.attachments ?? []), ...uploaded],
    mentions: mentions(payload),
    ephemeral: payload.ephemeral || (bits & MessageFlags.Ephemeral) !== 0 || undefined,
    silent: payload.silent || (bits & MessageFlags.SuppressNotifications) !== 0 || undefined,
    suppressEmbeds: payload.suppressEmbeds || (bits & MessageFlags.SuppressEmbeds) !== 0 || undefined,
    componentsV2: payload.componentsV2 ?? ((bits & MessageFlags.IsComponentsV2) !== 0 || undefined),
  };
  return toBody(options, ephemeral);
}
