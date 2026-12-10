/** `client.components` and `client.modals`: handlers by custom id, each behind optional guards. */

import { GuardState, type Guards } from '../guards.js';
import type { Route } from './commands.js';
import type { MessageComponentInteraction, ModalSubmitInteraction } from './interactions/index.js';

/**
 * What a route's custom id matches: exactly, or as a prefix when the string ends with `:`
 * (`'vote:'` matches `'vote:yes'`, the form `makeCustomId` writes), a pattern, or a test.
 */
export type CustomIdMatch = string | RegExp | ((customId: string) => boolean);

function matches(m: CustomIdMatch, id: string): boolean {
  if (typeof m === 'function') return m(id);
  if (m instanceof RegExp) return m.test(id);
  return m.endsWith(':') ? id.startsWith(m) : id === m;
}

/**
 * `client.components` (buttons and selects) and `client.modals` (submitted modals): handlers by
 * custom id. The first route added that matches runs; `interactionCreate` is emitted either way.
 *
 * ```ts
 * client.components.add('vote:', (interaction) => interaction.update(render()), { cooldown: 2_000 });
 * ```
 */
export class InteractionRoutes<I extends MessageComponentInteraction | ModalSubmitInteraction> {
  private readonly routes: [CustomIdMatch, Route<I>][] = [];

  constructor(private readonly kind: string) {}

  /** Handles the interactions whose custom id matches `match`, behind `guards`. */
  add(match: CustomIdMatch, handler: (interaction: I) => unknown, guards: Guards = {}): this {
    this.routes.push([match, { handler, guards: new GuardState(guards), where: this.kind }]);
    return this;
  }

  /** How many routes there are. */
  get size(): number {
    return this.routes.length;
  }

  /** @internal The route for `customId`. */
  _route(customId: string): Route<I> | undefined {
    const hit = this.routes.find(([m]) => matches(m, customId))?.[1];
    return hit && { ...hit, where: `${this.kind} ${customId}` };
  }
}
