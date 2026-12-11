/**
 * `User` and `ClientUser`. Zaun has no global accounts: a person is a member of one community,
 * and a bot sees only its own. A `User` is that member's identity (its member id) and the calls
 * that need nothing else; its `GuildMember` has the rest.
 */

import { request, requestSync } from '../request.js';
import { Permissions } from '../../permissions.js';
import { userMention } from '../../mention.js';
import { Activity, presence, type PresenceStatus } from '../../presence.js';
import * as w from '../../wit.js';
import { bodyOf, type MessageCreateOptions } from '../payload.js';
import type { Client } from '../client.js';
import type { GuildMember } from './member.js';
import type { Message } from './message.js';
import type { DMChannel } from './channels.js';

/** A member's identity: `user.send(..)`, `${user}`. */
export class User {
  constructor(readonly client: Client, readonly id: string) {}

  /** The member, when the bot has seen it (`community.members.fetch(id)` asks the host). */
  get member(): GuildMember | undefined {
    return this.client.community.members.cache.get(this.id);
  }

  /** Whether the bot has not seen this member yet: only `id` is known. */
  get partial(): boolean {
    return this.member === undefined;
  }

  /**
   * Whether it is a bot. No host call once the bot has seen the member (a host running zaun:bot
   * 1.2 hands over every message's author); else one, remembered. Unknown counts as a person.
   */
  get bot(): boolean {
    return this.client.community.members.isBot(this.id);
  }

  /** The member's display name (Zaun has no separate handle), when seen; else the id. No host call. */
  get username(): string {
    return this.client.community.members.summary(this.id)?.displayName ?? this.id;
  }

  /** The same as {@link username}. */
  get displayName(): string {
    return this.username;
  }

  /** The same as {@link username}. */
  get tag(): string {
    return this.username;
  }

  /** `<@id>`: shows a mention (it notifies only when the message's `mentions` names the member). */
  toString(): string {
    return userMention(this.id);
  }

  /**
   * Sends a direct message (capability `dms`), opening the DM when needed. Rejects with
   * `FORBIDDEN`, detail `dms_closed`, when the member does not take DMs from bots.
   */
  send(payload: MessageCreateOptions): Promise<Message> {
    return request('messages.dm', () => {
      const body = bodyOf('', payload);
      const [channelId, messageId] = w.messages.dm(this.id, body);
      return this.client._sentMessage(channelId, messageId, body);
    });
  }

  /** The DM channel with this member, opened when there is none (capability `dms`). */
  createDM(): Promise<DMChannel> {
    return request('dms.open', () => this.client.channels._add(w.dms.open(this.id)) as DMChannel);
  }

  /** Asks the host for the member, then returns this user. */
  async fetch(): Promise<User> {
    await this.client.community.members.fetch(this.id);
    return this;
  }
}

/** Activity kinds, as numbers. */
export const ActivityType = { Playing: 0, Streaming: 1, Listening: 2, Watching: 3, Custom: 4, Competing: 5 } as const;

/** An activity, as `setPresence` / `setActivity` take it. */
export interface ActivityOptions {
  name: string;
  type?: (typeof ActivityType)[keyof typeof ActivityType];
  /** Streaming only: an `https://` link. */
  url?: string;
  state?: string;
  details?: string;
}

function activity(a: ActivityOptions): Activity {
  const t = a.type ?? ActivityType.Playing;
  let out = t === ActivityType.Streaming ? Activity.streaming(a.name, a.url ?? '')
    : t === ActivityType.Listening ? Activity.listening(a.name)
      : t === ActivityType.Watching ? Activity.watching(a.name)
        : t === ActivityType.Competing ? Activity.competing(a.name)
          : t === ActivityType.Custom ? Activity.custom(a.state ?? a.name)
            : Activity.playing(a.name);
  if (a.details) out = out.setDetails(a.details);
  if (a.state && t !== ActivityType.Custom) out = out.setState(a.state);
  return out;
}

/** The bot itself, from the host's `ready` event. */
export class ClientUser extends User {
  private status: PresenceStatus = 'online';
  private activity: Activity | undefined;

  /** @param id the bot's member id. */
  constructor(client: Client, id: string, readonly botId: string, readonly communityId: string) {
    super(client, id);
  }

  override get bot(): boolean {
    return true;
  }

  /** The bot's own permissions in `channel`, or community-wide (zaun:bot 1.1). A host call. */
  permissionsIn(channel?: { id: string } | string): Permissions {
    const id = channel === undefined ? undefined : typeof channel === 'string' ? channel : channel.id;
    return new Permissions(requestSync('access.myPermissions', () => w.access.myPermissions(id)));
  }

  /**
   * Sets the status and the first activity (Zaun shows one). The host shows a change at most
   * every 3 s; a later call within that time replaces this one.
   */
  setPresence(data: { status?: PresenceStatus; activities?: readonly ActivityOptions[] }): void {
    this.status = data.status ?? this.status;
    if (data.activities) this.activity = data.activities[0] && activity(data.activities[0]);
    presence.set(this.status, this.activity);
  }

  /** Sets the activity (`setActivity('lofi', { type: ActivityType.Listening })`); none clears it. */
  setActivity(name?: string | ActivityOptions, options: Omit<ActivityOptions, 'name'> = {}): void {
    if (name === undefined) return this.setPresence({ activities: [] });
    this.setPresence({ activities: [typeof name === 'string' ? { ...options, name } : name] });
  }

  /** Sets the status, keeping the activity. */
  setStatus(status: PresenceStatus): void {
    this.setPresence({ status });
  }

  /** Sets the custom status text and emoji (until `expiresAt`, ms); no text clears it. */
  setCustomStatus(text?: string, emoji?: string, expiresAt?: number): Promise<void> {
    return request('presence.setStatusText', () =>
      w.presence.setStatusText(text, emoji, expiresAt === undefined ? undefined : BigInt(expiresAt)));
  }
}
