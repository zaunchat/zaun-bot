/** Voice and category channels, and the class for each kind. */

import type * as wit from 'zaun:bot/types@1.2.0';
import { Collection } from '../../collection.js';
import { voice } from '../../voice.js';
import { request } from '../request.js';
import type { Client } from '../client.js';
import { BaseChannel, GuildChannel } from './channel-base.js';
import type { GuildMember } from './member.js';
import { AnnouncementChannel, DMChannel, TextChannel } from './text-channels.js';

export { BaseChannel, GuildChannel, ChannelType, kindOf, type ChannelTypeValue, type ChannelEditOptions } from './channel-base.js';
export { AnnouncementChannel, DMChannel, TextChannel } from './text-channels.js';

/** A voice channel. */
export class VoiceChannel extends GuildChannel {
  /** The members in it, from the voice states the bot saw (group `voice`). */
  get members(): Collection<string, GuildMember> {
    const out = new Collection<string, GuildMember>();
    for (const s of this.client.community.voiceStates.values()) {
      if (s.channelId === this.id) out.set(s.id, this.client.community.members._add({ memberId: s.id }, false));
    }
    return out;
  }

  /**
   * The bot joins it (capability `voice`, `CONNECT` and `SPEAK`), leaving another first; resolves
   * once audio can flow. Then play with `client.voice`.
   */
  join(): Promise<this> {
    return request('voice.join', () => (voice.join(this.id), this));
  }
}

/** A category. */
export class CategoryChannel extends GuildChannel {
  /** The cached channels in it. */
  get children(): Collection<string, GuildChannel> {
    return this.client.channels.cache.filter((c): c is GuildChannel => c instanceof GuildChannel && c.parentId === this.id);
  }
}

/** Any channel class. */
export type Channel = TextChannel | AnnouncementChannel | VoiceChannel | CategoryChannel | DMChannel | GuildChannel;

/** The class for a channel record's kind. */
export function makeChannel(client: Client, data: wit.Channel | { channelId: string; kind?: string }): Channel {
  const kind = 'kind' in data ? data.kind : undefined;
  switch (kind) {
    case 'text': case undefined: return new TextChannel(client, data);
    case 'announcement': return new AnnouncementChannel(client, data);
    case 'voice': return new VoiceChannel(client, data);
    case 'category': return new CategoryChannel(client, data);
    case 'dm': return new DMChannel(client, data);
    default: return new GuildChannel(client, data);
  }
}

/** Whether `c` holds messages. */
export function isTextChannel(c: BaseChannel | undefined): c is TextChannel | DMChannel {
  return c instanceof TextChannel || c instanceof DMChannel;
}
