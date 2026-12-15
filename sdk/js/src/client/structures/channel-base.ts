/** `BaseChannel` and `GuildChannel`: what every channel has, and what community channels add. */

import type * as wit from 'zaun:bot/types@1.3.0';
import { channelMention } from '../../format.js';
import * as w from '../../wit.js';
import { request, requestSync } from '../request.js';
import { Permissions } from '../../permissions.js';
import type { Client } from '../client.js';
import { PermissionOverwriteManager } from '../managers/overwrites.js';
import type { AnnouncementChannel, DMChannel, TextChannel } from './text-channels.js';
import type { VoiceChannel } from './channels.js';
import type { Community } from './community.js';

/**
 * Channel kinds as numbers. `Unknown` (-1) is a kind this SDK
 * does not know yet (a newer host's); its Zaun name is in `channel.kind`.
 */
export const ChannelType = { GuildText: 0, DM: 1, GuildVoice: 2, GuildCategory: 4, GuildAnnouncement: 5, Unknown: -1 } as const;
/** One of {@link ChannelType}'s values. */
export type ChannelTypeValue = (typeof ChannelType)[keyof typeof ChannelType];

const KINDS: Record<string, ChannelTypeValue> = {
  text: ChannelType.GuildText, dm: ChannelType.DM, voice: ChannelType.GuildVoice,
  category: ChannelType.GuildCategory, announcement: ChannelType.GuildAnnouncement,
};

/** The Zaun kind (`text`, `voice`, …) of a `ChannelType`. */
export function kindOf(type: ChannelTypeValue | string): string {
  if (typeof type === 'string') return type;
  return Object.entries(KINDS).find(([, t]) => t === type)?.[0] ?? 'text';
}

/** What `channel.edit` changes; absent fields stay. */
export interface ChannelEditOptions {
  name?: string;
  /** `null` clears it. */
  topic?: string | null;
  /** A category (or its id); `null` moves the channel to the top level. */
  parent?: GuildChannel | string | null;
  /** Seconds between a member's messages, 0–21 600. */
  rateLimitPerUser?: number;
  /** A locked channel takes the sending bits from everyone without `MANAGE_CHANNELS`. */
  locked?: boolean;
  /** `true` takes the category's overrides again. */
  lockPermissions?: boolean;
}

/** Any channel. */
export class BaseChannel {
  /** The WIT record; `partial` channels have only `channelId` filled in. */
  raw: wit.Channel;
  /** Whether only the id is known. */
  partial: boolean;
  /** Whether it is end-to-end encrypted, once asked (it never changes). */
  private encrypted: boolean | undefined;

  constructor(readonly client: Client, data: wit.Channel | { channelId: string; kind?: string }) {
    this.partial = !('name' in data);
    this.raw = 'name' in data ? data : {
      channelId: data.channelId, name: '', kind: data.kind ?? 'text', topic: undefined, parentId: undefined,
      position: 0, participants: [], retention: undefined,
    };
  }

  /** @internal Replaces the data with a newer record. */
  _patch(data: wit.Channel): this {
    this.raw = data;
    this.partial = false;
    return this;
  }

  get id(): string {
    return this.raw.channelId;
  }

  /** The Zaun kind: `text`, `announcement`, `voice`, `category`, `dm`, or a newer host's. */
  get kind(): string {
    return this.raw.kind;
  }

  get type(): ChannelTypeValue {
    return KINDS[this.raw.kind] ?? ChannelType.Unknown;
  }

  get name(): string {
    return this.raw.name;
  }

  /** Whether messages can be sent in it (a text, announcement or DM channel). */
  isTextBased(): this is TextChannel | AnnouncementChannel | DMChannel {
    return this.type === ChannelType.GuildText || this.type === ChannelType.GuildAnnouncement || this.type === ChannelType.DM;
  }

  isVoiceBased(): this is VoiceChannel {
    return this.type === ChannelType.GuildVoice;
  }

  isDMBased(): this is DMChannel {
    return this.type === ChannelType.DM;
  }

  /**
   * Whether it is end-to-end encrypted (zaun:bot 1.3). A bot never holds an encrypted channel's
   * keys: its messages arrive with empty content and no embeds, and the host refuses the bot's
   * posts and public interaction responses there (`ZaunError.isEncryptedChannel()`); ephemeral
   * responses work. Fixed when the channel was created, so the host is asked once per channel
   * object. A host call; throws `ZaunAPIError`.
   */
  isEncrypted(): boolean {
    this.encrypted ??= requestSync('channels.encrypted', () => w.channels.encrypted(this.id));
    return this.encrypted;
  }

  /** @internal Records what the host said (a channel the bot just created encrypted). */
  _knowEncrypted(encrypted: boolean): this {
    this.encrypted = encrypted;
    return this;
  }

  /** `<#id>`. */
  toString(): string {
    return channelMention(this.id);
  }

  /** Asks the host for the channel again. */
  fetch(): Promise<this> {
    return request('community.getChannel', () => this._patch(w.community.getChannel(this.id)));
  }
}

/** A community channel: text, announcement, voice or category. */
export class GuildChannel extends BaseChannel {
  /** Its permission overrides (`MANAGE_ROLES` to change them). */
  readonly permissionOverwrites = new PermissionOverwriteManager(this);

  get parentId(): string | null {
    return this.raw.parentId ?? null;
  }

  /** The category, when cached. */
  get parent(): GuildChannel | null {
    const p = this.parentId;
    return p === null ? null : (this.client.channels.cache.get(p) as GuildChannel | undefined) ?? null;
  }

  /** Its position among its siblings. */
  get position(): number {
    return this.raw.position;
  }

  /** Its message retention, when it has one. */
  get retention(): wit.Retention | undefined {
    return this.raw.retention;
  }

  get community(): Community {
    return this.client.community;
  }

  /** The same as {@link community}. */
  get guild(): Community {
    return this.client.community;
  }

  /**
   * A member's permissions here, overrides included, as the host computes them (zaun:bot 1.1);
   * the bot's own when `member` is the bot. A host call; throws `ZaunAPIError`.
   */
  permissionsFor(member: { id: string } | string): Permissions {
    const id = typeof member === 'string' ? member : member.id;
    if (id === this.client.user?.id) return new Permissions(requestSync('access.myPermissions', () => w.access.myPermissions(this.id)));
    return new Permissions(requestSync('access.permissionsOf', () => w.access.permissionsOf(id, this.id)));
  }

  /** Changes it (`MANAGE_CHANNELS`); resolves with the channel as the host now has it. */
  edit(options: ChannelEditOptions): Promise<this> {
    const opt = <T>(v: T | null | undefined): { tag: 'none' } | { tag: 'some'; val: T | undefined } =>
      v === undefined ? { tag: 'none' } : { tag: 'some', val: v ?? undefined };
    const parent = options.parent === undefined || options.parent === null ? options.parent
      : typeof options.parent === 'string' ? options.parent : options.parent.id;
    const edit: wit.ChannelEdit = {
      name: options.name, topic: opt(options.topic), parentId: opt(parent), slowmodeS: options.rateLimitPerUser,
      locked: options.locked, syncWithParent: options.lockPermissions,
    };
    return request('channels.edit', () => this._patch(w.channels.edit(this.id, edit)));
  }

  setName(name: string): Promise<this> {
    return this.edit({ name });
  }

  /** Moves it into a category; `null` to the top level. */
  setParent(parent: GuildChannel | string | null): Promise<this> {
    return this.edit({ parent });
  }

  /** Takes the category's overrides again, replacing its own. */
  lockPermissions(): Promise<this> {
    return this.edit({ lockPermissions: true });
  }

  /** Deletes it, with its messages (`MANAGE_CHANNELS`). */
  delete(): Promise<this> {
    return request('channels.delete', () => {
      w.channels.delete(this.id);
      this.client.channels.cache.delete(this.id);
      return this;
    });
  }
}
