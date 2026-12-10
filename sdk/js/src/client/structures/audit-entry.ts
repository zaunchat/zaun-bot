/** `GuildAuditLogsEntry`: one audit-log entry. */

import type * as wit from 'zaun:bot/types@1.1.0';
import type { Client } from '../client.js';
import type { User } from './user.js';

/** One audit-log entry. Never message content. */
export class GuildAuditLogsEntry {
  constructor(readonly client: Client, readonly raw: wit.AuditEntry) {}
  get id(): string { return this.raw.auditId; }
  /** `member.ban`, `message.delete`, `channel.update`, … (Zaun's action names, not numbers). */
  get action(): string { return this.raw.action; }
  get executorId(): string | null { return this.raw.actorId ?? null; }
  /** Who acted; `null` when the host did. */
  get executor(): User | null { return this.raw.actorId === undefined ? null : this.client.users._add(this.raw.actorId); }
  /** `member`, `channel`, `role`, `message`, `invite`, … */
  get targetType(): string { return this.raw.targetKind; }
  get targetId(): string | null { return this.raw.targetId ?? null; }
  get reason(): string | null { return this.raw.reason ?? null; }
  /** Changed fields; `old` and `new` are JSON text. */
  get changes(): { key: string; old: string; new: string }[] { return this.raw.changes.map((c) => ({ key: c.field, old: c.old, new: c.new })); }
  get createdTimestamp(): number { return Number(this.raw.at); }
  get createdAt(): Date { return new Date(this.createdTimestamp); }
}
