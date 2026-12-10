/**
 * The bot's presence and custom status, shown to every member next to its name:
 * "Listening to lofi radio", "🎵 Type /play".
 *
 * ```ts
 * client.presence.set('online', Activity.listening('lofi radio').setState('ChilledCow'));
 * client.presence.setStatusText('Type /play');
 * ```
 *
 * The host shows a change at most every 3 s; a later call within that time replaces an earlier
 * one that has not gone out yet. A bot is `online`, without an activity, when it starts.
 *
 * @module
 */

import type * as wit from 'zaun:bot/types@1.1.0';
import { call } from './errors.js';
import * as w from './wit.js';

/** `online`, `idle`, `dnd`, or `invisible` (looks offline to everyone). */
export type PresenceStatus = 'online' | 'idle' | 'dnd' | 'invisible';

/** What the bot is doing. Build one with `Activity.playing(…)`, `Activity.listening(…)`, … */
export class Activity {
  private constructor(readonly data: wit.Activity) {}

  private static of(kind: wit.ActivityType, name: string): Activity {
    return new Activity({ kind, name });
  }

  /** "Playing {name}". */
  static playing(name: string): Activity {
    return Activity.of('playing', name);
  }

  /** "Streaming {name}", with an `https://` link members may open (after confirming). */
  static streaming(name: string, url: string): Activity {
    return new Activity({ kind: 'streaming', name, url });
  }

  /** "Listening to {name}". */
  static listening(name: string): Activity {
    return Activity.of('listening', name);
  }

  /** "Watching {name}". */
  static watching(name: string): Activity {
    return Activity.of('watching', name);
  }

  /** "Competing in {name}". */
  static competing(name: string): Activity {
    return Activity.of('competing', name);
  }

  /** Free text, with an optional emoji (`setEmoji`). */
  static custom(text: string): Activity {
    return Activity.of('custom', text);
  }

  /** A second line, e.g. the track (≤ 128 characters). */
  setDetails(details: string): Activity {
    return new Activity({ ...this.data, details });
  }

  /** A third line, e.g. the artist (≤ 128 characters). */
  setState(state: string): Activity {
    return new Activity({ ...this.data, state });
  }

  /** When it started, ms since the epoch (clients show the elapsed time). */
  setStartedAt(ms: number | bigint): Activity {
    return new Activity({ ...this.data, startedAt: BigInt(ms) });
  }

  /** A Unicode emoji, for `Activity.custom` only. */
  setEmoji(emoji: string): Activity {
    return new Activity({ ...this.data, emoji });
  }
}

/** The bot's presence and custom status text. */
export const presence = {
  /** Sets the status and activity (none: no activity). */
  set(status: PresenceStatus, activity?: Activity): void {
    w.presence.set(status, activity?.data);
  },
  /** Sets the custom status text, kept until changed. */
  setStatusText(text: string): void {
    call(() => w.presence.setStatusText(text, undefined, undefined));
  },
  /** Sets the custom status text and emoji, cleared by the host at `expiresAt` (ms) if given. */
  setStatus(text?: string, emoji?: string, expiresAt?: number | bigint): void {
    call(() =>
      w.presence.setStatusText(text, emoji, expiresAt === undefined ? undefined : BigInt(expiresAt)),
    );
  },
  /** Clears the custom status text and emoji. */
  clearStatus(): void {
    call(() => w.presence.setStatusText(undefined, undefined, undefined));
  },
};
