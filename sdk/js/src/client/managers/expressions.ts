/** `community.emojis` and `community.stickers` (zaun:bot 1.1): custom emoji and stickers. */

import { Collection } from '../../collection.js';
import * as w from '../../wit.js';
import type { expressionsTypes as ex } from '../../wit.js';
import { clearable } from '../../raw/edit.js';
import { request } from '../request.js';
import type { Client } from '../client.js';

/** A custom emoji or sticker. Changing it needs `MANAGE_EXPRESSIONS`. */
export class Expression {
  constructor(readonly client: Client, public raw: ex.Expression) {}
  get id(): string { return this.raw.expressionId; }
  get name(): string { return this.raw.name; }
  get animated(): boolean { return this.raw.animated; }
  /** The picture's MIME type, bytes and size in pixels. */
  get contentType(): string { return this.raw.mime; }
  get size(): number { return Number(this.raw.size); }
  get width(): number { return this.raw.width; }
  get height(): number { return this.raw.height; }
  /** Stickers only. */
  get description(): string | null { return this.raw.description ?? null; }
  /** Stickers only: the emoji it stands for. */
  get tags(): string | null { return this.raw.tag ?? null; }
  get createdTimestamp(): number { return Number(this.raw.createdAt); }

  /** Renames it, or (stickers) changes the description and tag; `null` removes those. */
  edit(data: { name?: string; description?: string | null; tags?: string | null }): Promise<this> {
    return request('expressions.edit', () => {
      this.raw = w.expressions.edit(this.id, { name: data.name, description: clearable(data.description), tag: clearable(data.tags) });
      return this;
    });
  }

  setName(name: string): Promise<this> { return this.edit({ name }); }

  delete(): Promise<this> {
    return request('expressions.delete', () => (w.expressions.delete(this.id), this));
  }
}

/** A custom emoji. */
export class GuildEmoji extends Expression {}
/** A sticker. */
export class Sticker extends Expression {}

/** What `emojis.create` / `stickers.create` take. */
export interface ExpressionCreateOptions {
  /** The picture's bytes. */
  attachment: Uint8Array;
  name: string;
  /** `image/png`, `image/gif`, `image/webp`, …; guessed from nothing, so give it. */
  contentType: string;
  /** Stickers only. */
  description?: string;
  /** Stickers only: the emoji it stands for. */
  tags?: string;
}

/** One kind's expressions. */
export class ExpressionManager<T extends Expression> {
  /** As last fetched or made. */
  readonly cache = new Collection<string, T>();

  constructor(readonly client: Client, private readonly kind: ex.ExpressionKind, private readonly make: (c: Client, raw: ex.Expression) => T) {}

  /** Every one of this kind; the cache becomes these. */
  fetch(): Promise<Collection<string, T>> {
    return request('expressions.list', () => {
      this.cache.clear();
      for (const e of w.expressions.list()) if (e.kind === this.kind) this.cache.set(e.expressionId, this.make(this.client, e));
      return this.cache.clone();
    });
  }

  /** Uploads the picture and creates it. */
  create(options: ExpressionCreateOptions): Promise<T> {
    return request('expressions.create', () => {
      const e = this.make(this.client, w.expressions.create({
        kind: this.kind, name: options.name, mime: options.contentType, image: options.attachment,
        description: options.description, tag: options.tags,
      }));
      this.cache.set(e.id, e);
      return e;
    });
  }

  delete(expression: Expression | string): Promise<string> {
    const id = typeof expression === 'string' ? expression : expression.id;
    return request('expressions.delete', () => (w.expressions.delete(id), this.cache.delete(id), id));
  }
}
