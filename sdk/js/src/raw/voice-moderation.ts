/**
 * Voice moderation (zaun:bot 1.1, `voice.moderate`): `MUTE_MEMBERS`, `DEAFEN_MEMBERS` or
 * `MOVE_MEMBERS` in the member's voice channel, and above the member. `NOT_FOUND` when the
 * member is in no voice channel.
 */

import { call } from '../errors.js';
import * as w from '../wit.js';

/** Server mute and deafen, moving and disconnecting members in voice. */
export const voiceModeration = {
  /** Server-mutes (`true`) or unmutes a member. */
  mute(memberId: string, muted = true): void {
    call(() => w.voiceModeration.mute(memberId, muted));
  },
  /** Server-deafens (`true`) or undeafens a member. */
  deafen(memberId: string, deafened = true): void {
    call(() => w.voiceModeration.deafen(memberId, deafened));
  },
  /** Moves a member to another voice channel (`MOVE_MEMBERS` in both). */
  move(memberId: string, channelId: string): void {
    call(() => w.voiceModeration.move(memberId, channelId));
  },
  /** Disconnects a member from voice. */
  disconnect(memberId: string): void {
    call(() => w.voiceModeration.disconnect(memberId));
  },
};
