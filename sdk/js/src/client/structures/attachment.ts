/** `Attachment`: a file of a message, described, not downloaded. */

import type * as wit from 'zaun:bot/types@1.1.0';

/**
 * A message's file. Zaun files have no URL: they travel end-to-end encrypted and are checked by
 * their SHA3-256, so a bot reads the description here.
 */
export class Attachment {
  constructor(readonly raw: wit.Attachment) {}

  get id(): string {
    return this.raw.attachmentId;
  }

  get name(): string {
    return this.raw.name;
  }

  /** Bytes. */
  get size(): number {
    return Number(this.raw.size);
  }

  /** The MIME type. */
  get contentType(): string {
    return this.raw.mime;
  }

  /** base64url SHA3-256 of the bytes. */
  get sha3_256(): string {
    return this.raw.sha3256;
  }

  /** Whether it is a picture. */
  get isImage(): boolean {
    return this.raw.mime.startsWith('image/');
  }
}
