/**
 * Route guards (the bot's permissions, the member's roles, a custom check, a per-member cooldown)
 * and the sentence an error shows the invoker.
 */

import { roleMention } from './mention.js';
import { Permissions, type PermissionsResolvable } from './permissions.js';
import { ZaunError } from './errors.js';
import { DurationError, describeDuration } from './time.js';
import type { BaseInteraction } from './client/interactions/base.js';

/**
 * A refusal or mistake to tell the member as written. Thrown from a handler, the `Client` answers
 * it ephemerally (and does not report it as an error): `throw new UserError('Pick a text channel.')`.
 */
export class UserError extends Error {
  constructor(message: string) {
    super(message);
    this.name = 'UserError';
  }
}

/**
 * What a route checks before its handler runs (the third argument of `client.commands.add`,
 * `subcommand`, `client.components.add` and `client.modals.add`). A refusal answers the invoker
 * ephemerally with a sentence, and the handler does not run.
 */
export interface Guards {
  /** Bits the bot needs in the channel (the interaction's `appPermissions`). */
  botNeeds?: PermissionsResolvable;
  /** The member must hold at least one of these roles (ids). */
  roles?: readonly string[];
  /** Each member may use the route once per this many ms. */
  cooldown?: number;
  /** Throw a `UserError` (or return a sentence) to refuse. */
  check?: (interaction: BaseInteraction) => string | void;
}

/** Guards with their cooldown bookkeeping. */
export class GuardState {
  private readonly used = new Map<string, number>();

  constructor(readonly guards: Guards = {}) {}

  /** Whether any guard is set. */
  get empty(): boolean {
    const g = this.guards;
    return !g.botNeeds && !g.roles?.length && !g.cooldown && !g.check;
  }

  /** Throws a {@link UserError} when a guard refuses; records the use for the cooldown. */
  pass(i: BaseInteraction, now: number): void {
    const g = this.guards;
    if (g.roles?.length && !g.roles.some((r) => i.member.roles.has(r))) {
      throw new UserError(`You need one of these roles: ${g.roles.map(roleMention).join(', ')}.`);
    }
    if (g.botNeeds !== undefined) {
      const lacking = new Permissions(Permissions.resolve(g.botNeeds) & ~i.appPermissions.bitfield);
      if (lacking.bitfield) throw new UserError(`I need ${lacking.describe()} in this channel.`);
    }
    const refusal = g.check?.(i);
    if (typeof refusal === 'string') throw new UserError(refusal);
    if (g.cooldown) {
      const period = g.cooldown;
      const last = this.used.get(i.member.id);
      const left = last === undefined ? 0 : last + period - now;
      if (left > 0) throw new UserError(`Slow down: try again in ${describeDuration(Math.max(1000, left), 1)}.`);
      for (const [k, t] of this.used) if (t + period <= now) this.used.delete(k);
      this.used.set(i.member.id, now);
    }
  }
}

const SENTENCES: Record<string, string> = {
  FORBIDDEN: "I'm not allowed to do that here.",
  NOT_GRANTED: "The owner hasn't given me that capability.",
  NOT_FOUND: 'That no longer exists.',
  RATE_LIMITED: 'Too fast: try again in a moment.',
  BUSY: 'Too fast: try again in a moment.',
  QUOTA_EXCEEDED: 'My storage is full.',
  CONFLICT: "That can't be done right now.",
  UNSUPPORTED: "This community's host can't do that yet.",
};

/** The sentence the invoker sees for an error a handler threw (the same words as the Rust SDK). */
export function errorSentence(e: unknown): string {
  if (e instanceof UserError || e instanceof DurationError) return e.message;
  if (e instanceof ZaunError) {
    if (e.code === 'FORBIDDEN' && e.detail === 'dms_closed') return 'That member does not take direct messages from bots.';
    return SENTENCES[e.code] ?? `That didn't work (${e.code}).`;
  }
  return 'Something went wrong.';
}
