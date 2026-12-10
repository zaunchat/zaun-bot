/** `VoiceState`: where a member is in voice, and its mutes. */

import type * as wit from 'zaun:bot/types@1.1.0';
import type { Client } from '../client.js';
import type { BaseChannel } from './channels.js';
import type { GuildMember } from './member.js';

/** A member's voice state, from the `voice` events (or the member's own `voiceChannel`). */
export class VoiceState {
  /** The member's id. */
  readonly id: string;
  /** The voice channel it is in; `null` when in none (or one the bot cannot see). */
  readonly channelId: string | null;
  readonly selfMute: boolean;
  readonly selfDeaf: boolean;
  /** Muted by a moderator (`MUTE_MEMBERS`). */
  readonly serverMute: boolean;
  /** Deafened by a moderator (`DEAFEN_MEMBERS`). */
  readonly serverDeaf: boolean;

  constructor(readonly client: Client, data: Partial<wit.VoiceStateChange> & { memberId: string }) {
    this.id = data.memberId;
    this.channelId = data.channelId ?? null;
    this.selfMute = data.selfMute ?? false;
    this.selfDeaf = data.selfDeaf ?? false;
    this.serverMute = data.serverMute ?? false;
    this.serverDeaf = data.serverDeaf ?? false;
  }

  /** Muted, by itself or a moderator. */
  get mute(): boolean {
    return this.selfMute || this.serverMute;
  }

  /** Deafened, by itself or a moderator. */
  get deaf(): boolean {
    return this.selfDeaf || this.serverDeaf;
  }

  /** The channel, when the bot has it cached. */
  get channel(): BaseChannel | null {
    return this.channelId === null ? null : this.client.channels.cache.get(this.channelId) ?? null;
  }

  /** The member, when cached. */
  get member(): GuildMember | undefined {
    return this.client.community.members.cache.get(this.id);
  }
}
