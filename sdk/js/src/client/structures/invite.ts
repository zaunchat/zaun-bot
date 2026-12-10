/** `Invite`: an invitation, from an event, a fetch or `invites.create`. */

import type * as wit from 'zaun:bot/types@1.1.0';
import { Collection } from '../../collection.js';
import * as w from '../../wit.js';
import type { invitesTypes as t } from '../../wit.js';
import { request } from '../request.js';
import type { Client } from '../client.js';
import type { User } from './user.js';

/** Any record an invitation comes as. */
export type InviteData = { inviteId: string } & Partial<wit.Invite & t.InviteDetails & t.CreatedInvite>;

/** Who joined through an invitation, and how far they got (`state`). */
export interface InviteUse { userId: string; joinedTimestamp: number; state: string }

/**
 * An invitation. Only one the bot just created carries its `url`; events and lists never do.
 */
export class Invite {
  constructor(readonly client: Client, readonly raw: InviteData) {}
  get id(): string { return this.raw.inviteId; }
  get channelId(): string | null { return this.raw.channelId ?? null; }
  /** Who created it. */
  get inviterId(): string | null { return this.raw.by ?? this.raw.creatorId ?? null; }
  get inviter(): User | null { const id = this.inviterId; return id === null ? null : this.client.users._add(id); }
  /** `null` for unlimited. */
  get maxUses(): number | null { return this.raw.maxUses ?? null; }
  /** How many used it (from a fetch). */
  get uses(): number | null { return this.raw.uses ?? null; }
  get expiresTimestamp(): number | null { return this.raw.expiresAt === undefined ? null : Number(this.raw.expiresAt); }
  /** Whether joining through it waits for approval (from a fetch). */
  get requiresApproval(): boolean | null { return this.raw.requiresApproval ?? null; }
  /** The link, only on one the bot just created. Post it only where you mean to. */
  get url(): string | null { return this.raw.link ?? null; }

  /** Revokes it (`MANAGE_INVITES` for another member's). */
  delete(): Promise<this> {
    return request('invites.revoke', () => (w.invites.revoke(this.id), this));
  }

  /** Who joined through it, a page of 100 at a time (or the first `limit`). */
  fetchUses(options: { limit?: number } = {}): Promise<Collection<string, InviteUse>> {
    const limit = options.limit ?? Infinity;
    return request('invites.uses', () => {
      const out = new Collection<string, InviteUse>();
      let after: string | undefined;
      while (out.size < limit) {
        const want = Math.min(100, limit - out.size);
        const page = w.invites.uses(this.id, after, want);
        for (const u of page) out.set(u.memberId, { userId: u.memberId, joinedTimestamp: Number(u.joinedAt), state: u.state });
        if (page.length < want) break;
        after = page.at(-1)?.memberId;
      }
      return out;
    });
  }
}
