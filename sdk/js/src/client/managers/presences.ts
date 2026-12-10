/** `community.presences`: members' presence (capability `presence`). */

import { Collection } from '../../collection.js';
import * as w from '../../wit.js';
import { request } from '../request.js';
import type { Client } from '../client.js';
import { Presence } from '../structures/event-objects.js';
import { userId, type UserResolvable } from './members.js';

/** Presences from `presenceUpdate`, and the host's on `fetch` (zaun:bot 1.1). */
export class PresenceManager {
  readonly cache = new Collection<string, Presence>();

  constructor(readonly client: Client) {}

  /** @internal */
  _add(p: Presence): Presence {
    this.cache.set(p.userId, p);
    return p;
  }

  /** One member's presence (`offline` when the host has none). */
  fetch(user: UserResolvable): Promise<Presence>;
  /** Every presence the host has; offline members are left out. The cache becomes these. */
  fetch(): Promise<Collection<string, Presence>>;
  fetch(user?: UserResolvable): Promise<Presence | Collection<string, Presence>> {
    if (user !== undefined) {
      return request('presences.get', () => this._add(new Presence(this.client, w.presences.get(userId(user)))));
    }
    return request('presences.list', () => {
      this.cache.clear();
      for (const p of w.presences.list()) this._add(new Presence(this.client, p));
      return this.cache.clone();
    });
  }
}
