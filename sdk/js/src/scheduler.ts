/** `Scheduler`: named timers with a payload that survive restarts, over the raw `timers`. */

import { storage as hostStorage, timers as hostTimers } from './api.js';
import { Store, type StorageBackend } from './store.js';

/** The timer calls a {@link Scheduler} makes (the host's `timers` has this shape). */
export interface TimerBackend {
  after(ms: number, tag: string): number;
  every(ms: number, tag: string): number;
  cancel(id: number): void;
}

/** A timer that fired. */
export interface Fired<P = unknown> { name: string; payload: P; repeating: boolean }

interface TimerRecord { due: number; every: number; payload: unknown }

/** The storage namespace (and timer tag prefix) of a {@link Scheduler}. */
export const SCHEDULER_NAMESPACE = '~timers';

/**
 * Named timers that survive restarts (capabilities `timers` and `storage_bytes`): each one's due
 * time and payload are stored; {@link restore} re-arms them at start, and {@link fired} says which
 * one a `timer` event is.
 *
 * ```ts
 * const reminders = new Scheduler();
 * client.on('init', () => reminders.restore());
 * reminders.schedule(`r:${i.id}`, 10 * 60_000, { channel: i.channelId, text });
 * client.on('timer', async (t) => {
 *   const fired = reminders.fired<{ channel: string; text: string }>(t);
 *   const channel = fired && (await client.channels.fetch(fired.payload.channel));
 *   if (fired && channel?.isTextBased()) await channel.send(fired.payload.text);
 * });
 * ```
 */
export class Scheduler {
  private readonly store: Store;
  private readonly armed = new Map<string, number>();

  constructor(backend: StorageBackend = hostStorage, private readonly timers: TimerBackend = hostTimers,
    private readonly now: () => number = Date.now) {
    this.store = new Store(SCHEDULER_NAMESPACE, backend);
  }

  private arm(name: string, delay: number, every: number): void {
    this.disarm(name);
    const tag = `${SCHEDULER_NAMESPACE}:${name}`;
    this.armed.set(name, every > 0 ? this.timers.every(every, tag) : this.timers.after(Math.max(1, delay), tag));
  }

  private disarm(name: string): void {
    const id = this.armed.get(name);
    if (id !== undefined) this.timers.cancel(id);
    this.armed.delete(name);
  }

  /** Fires `name` once, `delayMs` from now, with `payload` (JSON); replaces a timer of that name. */
  schedule(name: string, delayMs: number, payload: unknown = null): void {
    this.store.set(name, { due: this.now() + delayMs, every: 0, payload } satisfies TimerRecord);
    this.arm(name, delayMs, 0);
  }

  /** Fires `name` every `intervalMs` (≥ 1000) until cancelled. */
  repeat(name: string, intervalMs: number, payload: unknown = null): void {
    const every = Math.max(1000, intervalMs);
    this.store.set(name, { due: 0, every, payload } satisfies TimerRecord);
    this.arm(name, every, every);
  }

  /** Cancels and forgets `name`. */
  cancel(name: string): void {
    this.disarm(name);
    this.store.delete(name);
  }

  /** The stored timers: name, due time (0 for repeating) and payload. */
  pending(): { name: string; due: number; payload: unknown }[] {
    return this.store.entries<TimerRecord>().map(([name, r]) => ({ name, due: r.due, payload: r.payload }));
  }

  /** Re-arms every stored timer (call it at start); those past due fire right away. */
  restore(): number {
    const all = this.store.entries<TimerRecord>();
    for (const [name, r] of all) this.arm(name, r.due - this.now(), r.every);
    return all.length;
  }

  /** The scheduler's timer behind a `timer` event, if it is one; a one-shot is forgotten. */
  fired<P = unknown>(event: { id: number; tag: string }): Fired<P> | undefined {
    const prefix = `${SCHEDULER_NAMESPACE}:`;
    if (!event.tag.startsWith(prefix)) return undefined;
    const name = event.tag.slice(prefix.length);
    const armed = this.armed.get(name);
    if (armed !== undefined && armed !== event.id) return undefined;
    const r = this.store.get<TimerRecord>(name);
    if (!r) return undefined;
    if (r.every === 0) {
      this.armed.delete(name);
      this.store.delete(name);
    }
    return { name, payload: r.payload as P, repeating: r.every > 0 };
  }
}
