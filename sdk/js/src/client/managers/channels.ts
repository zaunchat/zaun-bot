/** `community.channels` / `client.channels`. */

import type * as wit from 'zaun:bot/types@1.3.0';
import { Collection } from '../../collection.js';
import * as w from '../../wit.js';
import { request } from '../request.js';
import type { Client } from '../client.js';
import { BaseChannel, kindOf, makeChannel, type Channel, type ChannelTypeValue } from '../structures/channels.js';
import { overwritesToWit, type OverwriteData } from './overwrites.js';

/** What `channels.create` takes. */
export interface ChannelCreateOptions {
  /** 1–100 characters. */
  name: string;
  /** `ChannelType.GuildText` (default), `GuildAnnouncement`, `GuildVoice`, `GuildCategory`, or a Zaun kind. */
  type?: ChannelTypeValue | string;
  topic?: string;
  /** The category (or its id). */
  parent?: BaseChannel | string;
  position?: number;
  /** Seconds between a member's messages, 0–21 600. */
  rateLimitPerUser?: number;
  /** Its own overrides; without them a channel in a category follows the category's. */
  permissionOverwrites?: readonly OverwriteData[];
  /**
   * End-to-end encrypted (zaun:bot 1.3; text and announcement channels only), fixed for the
   * channel's life. The bot can manage it but never read or post in it.
   */
  encrypted?: boolean;
}

/** A channel, or its id. */
export type ChannelResolvable = BaseChannel | string;

const idOf = (c: ChannelResolvable): string => (typeof c === 'string' ? c : c.id);

/**
 * The channels the bot can see (and its DMs). The client fills `cache` at `ready` (unless
 * `prefetch` is off) and keeps it from the `channels` and `dms` events; `fetch` asks the host.
 */
export class GuildChannelManager {
  readonly cache = new Collection<string, Channel>();

  constructor(readonly client: Client) {}

  /** @internal The channel object for `data`: the cached one updated, or a new cached one. */
  _add(data: wit.Channel): Channel {
    const hit = this.cache.get(data.channelId);
    if (hit && hit.kind === data.kind) return hit._patch(data);
    const c = makeChannel(this.client, data);
    this.cache.set(c.id, c);
    return c;
  }

  /** @internal A channel known by id only (not cached). */
  _partial(id: string, kind: string): Channel {
    return makeChannel(this.client, { channelId: id, kind });
  }

  resolve(c: ChannelResolvable): Channel | undefined {
    return this.cache.get(idOf(c));
  }

  /** Asks the host for one channel. */
  fetch(channel: ChannelResolvable, options?: { force?: boolean }): Promise<Channel>;
  /** Every channel the bot can see; the cache keeps these and its DMs. */
  fetch(): Promise<Collection<string, Channel>>;
  fetch(channel?: ChannelResolvable, _options?: { force?: boolean }): Promise<Channel | Collection<string, Channel>> {
    if (channel !== undefined) return request('community.getChannel', () => this._add(w.community.getChannel(idOf(channel))));
    return request('community.listChannels', () => {
      const all = w.community.listChannels();
      const keep = new Set(all.map((c) => c.channelId));
      this.cache.sweep((c, id) => !keep.has(id) && !c.isDMBased());
      return new Collection(all.map((c) => [c.channelId, this._add(c)] as const));
    });
  }

  /** Creates a channel (`MANAGE_CHANNELS`, in the category too); `encrypted` makes it end-to-end encrypted. */
  create(options: ChannelCreateOptions): Promise<Channel> {
    const method = options.encrypted ? 'channels.createEncrypted' : 'channels.create';
    return request(method, () => {
      const parent = options.parent === undefined ? undefined : idOf(options.parent);
      const channel: wit.NewChannel = {
        kind: kindOf(options.type ?? 'text'), name: options.name, topic: options.topic, parentId: parent,
        position: options.position, slowmodeS: options.rateLimitPerUser,
        overrides: options.permissionOverwrites && overwritesToWit(this.client, options.permissionOverwrites),
      };
      if (!options.encrypted) return this._add(w.channels.create(channel));
      return this._add(w.channels.createEncrypted(channel))._knowEncrypted(true);
    });
  }

  /** Deletes a channel, with its messages (`MANAGE_CHANNELS`). */
  delete(channel: ChannelResolvable): Promise<string> {
    const id = idOf(channel);
    return request('channels.delete', () => {
      w.channels.delete(id);
      this.cache.delete(id);
      return id;
    });
  }
}
