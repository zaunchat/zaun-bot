/** `Attachment`: a file of a message. */

import type * as wit from 'zaun:bot/types@1.2.0';
import { ZaunValidationError } from '../../errors.js';
import * as w from '../../wit.js';
import { request } from '../request.js';

const utf8 = new TextDecoder();

/**
 * A message's file. Zaun files have no URL: they travel end-to-end encrypted and are checked by
 * their SHA3-256. A bot reads the description here, and the bytes with `download()` or `read()`
 * (zaun:bot 1.1, as the history rules allow). Relay-only files the host does not keep are
 * refused with `UNSUPPORTED` (detail `relay_only`).
 */
export class Attachment {
  /** @param channelId the channel of the message it belongs to (needed to read it). */
  constructor(readonly raw: wit.Attachment, readonly channelId?: string) {}

  get id(): string { return this.raw.attachmentId; }
  get name(): string { return this.raw.name; }
  /** Bytes. */
  get size(): number { return Number(this.raw.size); }
  /** The MIME type. */
  get contentType(): string { return this.raw.mime; }
  /** base64url SHA3-256 of the bytes. */
  get sha3_256(): string { return this.raw.sha3256; }
  /** Whether it is a picture. */
  get isImage(): boolean { return this.raw.mime.startsWith('image/'); }

  private channel(): string {
    if (this.channelId === undefined) throw new ZaunValidationError('attachment', 'its channel is not known');
    return this.channelId;
  }

  /** The whole file, up to 16 MiB (`PAYLOAD_TOO_LARGE` beyond: use `read`). */
  download(): Promise<Uint8Array> {
    return request('attachments.download', () => w.attachments.download(this.channel(), this.id));
  }

  /** `length` bytes (1 B–4 MiB) from `offset`; fewer at the end. */
  read(offset: number, length: number): Promise<Uint8Array> {
    return request('attachments.read', () => w.attachments.read(this.channel(), this.id, BigInt(offset), length));
  }

  /** The whole file as UTF-8 text. */
  async text(): Promise<string> {
    return utf8.decode(await this.download());
  }
}
