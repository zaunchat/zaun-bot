/** `EmbedBuilder` (spec §8.5): pictures are attachments of the same message, never URLs. */

import type * as wit from 'zaun:bot/types@1.0.0';
import { ZaunValidationError } from '../errors.js';
import { Limits } from '../limits.js';
import { color, count, httpsUrl, scalars, text } from '../validate.js';

/** The data `EmbedBuilder` holds (discord.js names). */
export interface EmbedData {
  title?: string;
  description?: string;
  url?: string;
  color?: number;
  timestamp?: number;
  author?: { name: string; url?: string; iconAttachment?: string };
  footer?: { text: string; iconAttachment?: string };
  imageAttachment?: string;
  thumbnailAttachment?: string;
  fields?: { name: string; value: string; inline?: boolean }[];
}

/** A rich embed. */
export class EmbedBuilder {
  readonly data: EmbedData;

  constructor(data: EmbedData = {}) {
    this.data = { ...data, fields: [...(data.fields ?? [])] };
  }

  setTitle(title: string): this {
    this.data.title = text('embed.title', title, 1, Limits.embedTitle);
    return this;
  }
  setDescription(description: string): this {
    this.data.description = text('embed.description', description, 1, Limits.embedDescription);
    return this;
  }
  /** The title's link (`https://` only). */
  setURL(url: string): this {
    this.data.url = httpsUrl('embed.url', url);
    return this;
  }
  setColor(value: number | `#${string}`): this {
    this.data.color = color('embed.color', value);
    return this;
  }
  setTimestamp(at: Date | number = Date.now()): this {
    this.data.timestamp = typeof at === 'number' ? at : at.getTime();
    return this;
  }
  /** `iconAttachment` is an attachment id of the same message. */
  setAuthor(author: { name: string; url?: string; iconAttachment?: string }): this {
    text('embed.author.name', author.name, 1, Limits.embedAuthor);
    if (author.url) httpsUrl('embed.author.url', author.url);
    this.data.author = author;
    return this;
  }
  setFooter(footer: { text: string; iconAttachment?: string }): this {
    text('embed.footer.text', footer.text, 1, Limits.embedFooter);
    this.data.footer = footer;
    return this;
  }
  /** An image attachment of the same message (Zaun never loads remote pictures). */
  setImage(attachmentId: string): this {
    this.data.imageAttachment = attachmentId;
    return this;
  }
  setThumbnail(attachmentId: string): this {
    this.data.thumbnailAttachment = attachmentId;
    return this;
  }
  addFields(...fields: { name: string; value: string; inline?: boolean }[]): this {
    for (const f of fields) {
      text('embed.fields.name', f.name, 1, Limits.embedFieldName);
      text('embed.fields.value', f.value, 1, Limits.embedFieldValue);
    }
    const all = [...(this.data.fields ?? []), ...fields];
    count('embed.fields', all.length, 0, Limits.embedFields);
    this.data.fields = all;
    return this;
  }

  /** The WIT `embed`. */
  toWit(): wit.Embed {
    const d = this.data;
    const empty = !d.title && !d.description && !d.author && !d.footer && !d.imageAttachment
      && !d.thumbnailAttachment && !(d.fields?.length);
    if (empty) throw new ZaunValidationError('embed', 'an embed must show something');
    if (d.url && !d.title) throw new ZaunValidationError('embed.url', 'needs a title');
    return {
      title: d.title,
      description: d.description,
      url: d.url,
      color: d.color,
      timestamp: d.timestamp === undefined ? undefined : BigInt(d.timestamp),
      author: d.author && { name: d.author.name, url: d.author.url, icon: d.author.iconAttachment },
      footer: d.footer && { text: d.footer.text, icon: d.footer.iconAttachment },
      image: d.imageAttachment,
      thumbnail: d.thumbnailAttachment,
      fields: (d.fields ?? []).map((f) => ({ name: f.name, value: f.value, inline: f.inline ?? false })),
    };
  }

  /** Characters this embed counts towards the 6 000 per message. */
  length(): number {
    const d = this.data;
    const s = (v?: string) => (v ? scalars(v) : 0);
    return s(d.title) + s(d.description) + s(d.author?.name) + s(d.footer?.text)
      + (d.fields ?? []).reduce((n, f) => n + scalars(f.name) + scalars(f.value), 0);
  }
}
