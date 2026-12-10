/** `EventContext`: what an event listener can do in reply (discord.js's `message.reply`, …). */

import type * as wit from 'zaun:bot/types@1.1.0';
import { call } from './errors.js';
import { toBody, type MessagePayload } from './message.js';
import { type Activity, type PresenceStatus, presence } from './presence.js';
import * as w from './wit.js';
import type { Message } from './message-object.js';

/** Who the bot is in its community, from the host's `ready` event. */
export interface Me {
  /** The installation. */
  botId: string;
  /** The bot's own member. */
  memberId: string;
  /** The community it runs for. */
  communityId: string;
}

/** A message as events deliver it, with whether it is in a DM with the bot. */
export type EventMessage = Message & { readonly isDM: boolean };
/** An edited message: the new version, and its text before the edit (`undefined` when the
 * bot does not read the message whole). */
export type EventMessageUpdate = EventMessage & { readonly before: string | undefined };

/** Passed to every event listener. */
export class EventContext {
  constructor(private readonly me: Me | undefined) {}

  /** Posts in `channelId`; returns the new message's id. */
  send(channelId: string, payload: MessagePayload): string {
    return call(() => w.messages.send(channelId, toBody(payload), undefined));
  }

  /** Replies to `message` in its channel. */
  reply(message: wit.Message, payload: MessagePayload): string {
    return call(() => w.messages.send(message.channelId, toBody(payload), message.messageId));
  }

  /** Adds a reaction to `message`. */
  react(message: wit.Message, emoji: string): void {
    call(() => w.messages.react(message.channelId, message.messageId, emoji));
  }

  /** Deletes `message` (the bot's own, or any with `MANAGE_MESSAGES`). */
  delete(message: wit.Message): void {
    call(() => w.messages.delete(message.channelId, message.messageId));
  }

  /** Sends a direct message to `memberId` (capability `dms`), opening the DM when needed. */
  dm(memberId: string, payload: MessagePayload): { channelId: string; messageId: string } {
    const [channelId, messageId] = call(() => w.messages.dm(memberId, toBody(payload)));
    return { channelId, messageId };
  }

  /** Sets the bot's status and activity (none: no activity). */
  setPresence(status: PresenceStatus, activity?: Activity): void {
    presence.set(status, activity);
  }

  /** Sets the bot's custom status text, kept until changed. */
  setStatusText(text: string): void {
    presence.setStatusText(text);
  }

  /** Whether `memberId` is the bot itself (known once `ready` arrived). */
  isMe(memberId: string): boolean {
    return this.me?.memberId === memberId;
  }

  /**
   * Whether `message` mentions the bot: by its member id, by `@everyone`, or by one of its
   * roles. Only when the message names roles does it ask the host for the bot's own roles
   * (`community.getMember`); a refusal there counts as not mentioned.
   */
  mentionsMe(message: wit.Message): boolean {
    const me = this.me;
    if (!me) return false;
    const m = message.mentions;
    if (m.everyone || m.members.includes(me.memberId)) return true;
    if (m.roles.length === 0) return false;
    try {
      const mine = w.community.getMember(me.memberId);
      return mine.roleIds.some((r) => m.roles.includes(r));
    } catch {
      return false;
    }
  }
}
