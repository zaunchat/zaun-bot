/**
 * Invitations (zaun:bot 1.1): `CREATE_INVITES` to create; `MANAGE_INVITES` to list them, read
 * their uses or revoke another member's.
 */

import { call } from '../errors.js';
import * as w from '../wit.js';
import type { invitesTypes as t } from '../wit.js';

/** `invite.create`, `invite.list`, `invite.revoke` and `invite.uses`. */
export const invites = {
  /**
   * `invite.create`. The returned `link` lets people join: post it only where you mean to,
   * never in logs.
   */
  create(invite: t.NewInvite = {}): t.CreatedInvite {
    return call(() => w.invites.create(invite));
  },
  /** Up to `limit` (1–100, default 100) invitations after `after`, in id order (no links). */
  list(options: { after?: string; limit?: number } = {}): t.InviteDetails[] {
    return call(() => w.invites.list(options.after, options.limit ?? 100));
  },
  /** `invite.revoke`. */
  revoke(inviteId: string): void {
    call(() => w.invites.revoke(inviteId));
  },
  /** Who joined through `inviteId`: up to `limit` (1–100, default 100) after `after`. */
  uses(inviteId: string, options: { after?: string; limit?: number } = {}): t.InviteMember[] {
    return call(() => w.invites.uses(inviteId, options.after, options.limit ?? 100));
  },
};
