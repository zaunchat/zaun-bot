/**
 * `Seen`: the messages whose creation and deletion the bot was already handed, so the `Client`
 * and the classic `Bot` never run a handler twice for one (a host that delivers an event again,
 * after a restart say: zaun-host 0.9.0 and older replayed the channels' history to every bot on
 * restart). The same as the Rust SDK's `framework::Seen`, with the same storage key and format.
 */

import type * as wit from 'zaun:bot/types@1.0.0';
import { storage } from './api.js';

/** How many events are remembered (about 1.5 KB of storage). */
export const SEEN_KEPT = 64;
/** The storage key (needs `storage_bytes`; without it, `Seen` remembers only until the bot stops). */
export const SEEN_KEY = 'zaun-bot:seen';

/** Where `Seen` keeps its list: the host's storage, or `MemoryStorage` in tests. */
export interface SeenBackend {
  getString(key: string): string | null;
  setString(key: string, value: string): void;
}

/** The most recent message events handled, oldest first, kept in storage when the bot has it. */
export class Seen {
  private keys: string[] = [];
  private loaded = false;
  /** Storage refused once (no `storage_bytes`, or its quota): memory only from then on. */
  private memoryOnly = false;

  constructor(private readonly backend: SeenBackend = storage) {}

  /**
   * What identifies `event` once and for all: a message's creation or deletion (a message is
   * created and deleted once). Other events (edits, reactions, members) can happen again for
   * real, and are never held back.
   */
  static keyOf(event: wit.Event): string | null {
    if (event.tag === 'message-created') return `c${event.val.message.messageId}`;
    if (event.tag === 'message-deleted') return `d${event.val.messageId}`;
    return null;
  }

  /** Whether `event` is new: true the first time, false when it was handled already. */
  firstTime(event: wit.Event): boolean {
    const key = Seen.keyOf(event);
    if (key === null) return true;
    this.load();
    if (this.keys.includes(key)) return false;
    this.keys.push(key);
    if (this.keys.length > SEEN_KEPT) this.keys.splice(0, this.keys.length - SEEN_KEPT);
    this.store();
    return true;
  }

  private load(): void {
    if (this.loaded) return;
    this.loaded = true;
    try {
      const text = this.backend.getString(SEEN_KEY);
      if (text !== null) this.keys = text.split('\n').filter((k) => k !== '');
    } catch {
      this.memoryOnly = true;
    }
  }

  private store(): void {
    if (this.memoryOnly) return;
    try {
      this.backend.setString(SEEN_KEY, this.keys.join('\n'));
    } catch {
      this.memoryOnly = true;
    }
  }
}
