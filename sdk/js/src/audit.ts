/** The community's audit log (permission `VIEW_AUDIT_LOG`). */

import type * as wit from 'zaun:bot/types@1.1.0';
import { call } from './errors.js';
import * as w from './wit.js';

/** Which entries to read: older than `before`, of one `action`, by one `actor`. */
export interface AuditQuery {
  /** An audit id: only older entries. */
  before?: string;
  /** 1–100; 50 when absent. */
  limit?: number;
  /** An audit action such as `member.ban`. */
  action?: string;
  /** A member id: only what they did. */
  actor?: string;
  /** One target, as `AuditEntry.targetId` gives it (`query` only, zaun:bot 1.1). */
  target?: string;
}

/** Reads the audit log, newest first. Entries about channels the bot cannot see are left out. */
export const audit = {
  list(query: AuditQuery = {}): wit.AuditEntry[] {
    return call(() => w.audit.list(query.before, query.limit ?? 50, query.action, query.actor));
  },
  /** `list` with every filter, `target` included (zaun:bot 1.1). */
  query(query: AuditQuery = {}): wit.AuditEntry[] {
    return call(() => w.audit.query({ ...query, limit: query.limit ?? 50 }));
  },
};
