/** AutoMod (zaun:bot 1.1): rules as objects, their manager, and an alert as an object. */

import { Collection } from '../../collection.js';
import * as w from '../../wit.js';
import type { automodTypes as t } from '../../wit.js';
import { request } from '../request.js';
import type { Client } from '../client.js';
import type { GuildMember } from './member.js';
import type { User } from './user.js';

/** A rule (`MANAGE_COMMUNITY` to read or change; at most 10). */
export class AutoModerationRule {
  constructor(readonly client: Client, public raw: t.AutomodRule) {}
  get id(): string { return this.raw.ruleId; }
  get name(): string { return this.raw.name; }
  get enabled(): boolean { return this.raw.enabled; }
  /** `keyword`, `mention-spam`, `links` or `member-profile`, with its settings. */
  get trigger(): t.AutomodTrigger { return this.raw.trigger; }
  get actions(): t.AutomodAction[] { return this.raw.actions; }
  get exemptRoles(): string[] { return this.raw.exemptRoles; }
  get exemptChannels(): string[] { return this.raw.exemptChannels; }
  get creatorId(): string { return this.raw.creatorId; }

  /** Changes it; leave a field out to keep it. The trigger keeps its kind. */
  edit(data: t.AutomodRuleEdit): Promise<this> {
    return request('automod.edit', () => {
      this.raw = w.automod.edit(this.id, data);
      this.client.community.autoModerationRules.cache.set(this.id, this);
      return this;
    });
  }

  setEnabled(enabled = true): Promise<this> { return this.edit({ enabled }); }

  delete(): Promise<this> {
    return request('automod.delete', () => {
      w.automod.delete(this.id);
      this.client.community.autoModerationRules.cache.delete(this.id);
      return this;
    });
  }
}

/** `community.autoModerationRules`. */
export class AutoModerationRuleManager {
  /** As last fetched, made or reported by `automod.rules_updated`. */
  readonly cache = new Collection<string, AutoModerationRule>();

  constructor(readonly client: Client) {}

  /** @internal */
  _add(raw: t.AutomodRule): AutoModerationRule {
    const hit = this.cache.get(raw.ruleId);
    if (hit) {
      hit.raw = raw;
      return hit;
    }
    const r = new AutoModerationRule(this.client, raw);
    this.cache.set(r.id, r);
    return r;
  }

  /** Every rule; the cache becomes these. */
  fetch(): Promise<Collection<string, AutoModerationRule>> {
    return request('automod.list', () => {
      const all = w.automod.list();
      this.cache.clear();
      for (const r of all) this._add(r);
      return this.cache.clone();
    });
  }

  create(rule: t.NewAutomodRule): Promise<AutoModerationRule> {
    return request('automod.create', () => this._add(w.automod.create(rule)));
  }

  delete(rule: AutoModerationRule | string): Promise<string> {
    const id = typeof rule === 'string' ? rule : rule.id;
    return request('automod.delete', () => (w.automod.delete(id), this.cache.delete(id), id));
  }
}

/** The wire body of `automod.alert`. */
interface AlertJson {
  rule_id: string; rule_name: string; trigger: string; member_id: string; source: string;
  source_channel_id?: string; message_id?: string; matched?: string; actions?: string[]; timeout_until?: number;
}

/** A rule matched (`autoModerationActionExecution`), from the `automod` event group. */
export class AutoModerationActionExecution {
  readonly ruleId: string;
  readonly ruleName: string;
  /** The rule's trigger kind. */
  readonly ruleTriggerType: string;
  readonly userId: string;
  /** `message`, `edit`, `display_name`, `status` or `join`. */
  readonly source: string;
  readonly channelId: string | null;
  readonly messageId: string | null;
  /** At most 100 characters of the matched text; empty without `message_content`. */
  readonly matchedContent: string;
  /** The rule's action kinds. */
  readonly actions: string[];
  readonly timeoutUntilTimestamp: number | null;

  constructor(readonly client: Client, json: string) {
    const a = JSON.parse(json) as AlertJson;
    this.ruleId = a.rule_id;
    this.ruleName = a.rule_name;
    this.ruleTriggerType = a.trigger;
    this.userId = a.member_id;
    this.source = a.source;
    this.channelId = a.source_channel_id ?? null;
    this.messageId = a.message_id ?? null;
    this.matchedContent = a.matched ?? '';
    this.actions = a.actions ?? [];
    this.timeoutUntilTimestamp = a.timeout_until ?? null;
  }

  get user(): User { return this.client.users._add(this.userId); }
  get member(): GuildMember | undefined { return this.client.community.members.cache.get(this.userId); }
  /** The rule, when cached. */
  get autoModerationRule(): AutoModerationRule | undefined { return this.client.community.autoModerationRules.cache.get(this.ruleId); }
}
