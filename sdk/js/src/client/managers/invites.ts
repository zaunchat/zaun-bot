/** `community.invites` (zaun:bot 1.1): create, list, revoke and read the uses of invitations. */

import { Collection } from '../../collection.js';
import * as w from '../../wit.js';
import { request } from '../request.js';
import type { Client } from '../client.js';
import type { BaseChannel } from '../structures/channel-base.js';
import { Invite } from '../structures/invite.js';

/** What `invites.create` takes. */
export interface InviteCreateOptions {
  /** Where it lands. */
  channel?: BaseChannel | string;
  /** Uses before it expires; none for unlimited. */
  maxUses?: number;
  /** Seconds before it expires; none for never. */
  maxAge?: number;
}

/** Invitations: `CREATE_INVITES` to create, `MANAGE_INVITES` to list, revoke others' and read uses. */
export class InviteManager {
  constructor(readonly client: Client) {}

  /**
   * Creates one. Its `url` lets people join: post it only where you mean to, never in logs.
   */
  create(options: InviteCreateOptions = {}): Promise<Invite> {
    const channelId = options.channel === undefined ? undefined : typeof options.channel === 'string' ? options.channel : options.channel.id;
    return request('invites.create', () => {
      const made = w.invites.create({
        channelId, maxUses: options.maxUses, maxAgeS: options.maxAge === undefined ? undefined : BigInt(options.maxAge),
      });
      return new Invite(this.client, { ...made, channelId, by: this.client.user?.id });
    });
  }

  /** Every invitation (no links), a page of 100 at a time, or the first `limit`. */
  fetch(options: { limit?: number } = {}): Promise<Collection<string, Invite>> {
    const limit = options.limit ?? Infinity;
    return request('invites.list', () => {
      const out = new Collection<string, Invite>();
      let after: string | undefined;
      while (out.size < limit) {
        const want = Math.min(100, limit - out.size);
        const page = w.invites.list(after, want);
        for (const d of page) out.set(d.inviteId, new Invite(this.client, d));
        if (page.length < want) break;
        after = page.at(-1)?.inviteId;
      }
      return out;
    });
  }

  /** Revokes one. */
  delete(invite: Invite | string): Promise<string> {
    const id = typeof invite === 'string' ? invite : invite.id;
    return request('invites.revoke', () => (w.invites.revoke(id), id));
  }
}
