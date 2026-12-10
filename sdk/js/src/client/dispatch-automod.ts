/** The `automod` event group, which reaches bots as `other` events (zaun:bot 1.1). */

import type { Client } from './client.js';
import { AutoModerationActionExecution } from './structures/automod.js';

/** The `automod` group, which reaches bots as `other` events (zaun:bot 1.1). */
export function automod(client: Client, raw: { kind: string; json: string }): void {
  if (raw.kind === 'automod.alert') {
    client.emit('autoModerationActionExecution', new AutoModerationActionExecution(client, raw.json));
  } else if (raw.kind === 'automod.rules_updated') {
    const body = JSON.parse(raw.json) as { rule_id: string; rule?: unknown };
    const rules = client.community.autoModerationRules;
    const hit = rules.cache.get(body.rule_id);
    if (body.rule === undefined || body.rule === null) {
      rules.cache.delete(body.rule_id);
      if (hit) client.emit('autoModerationRuleDelete', hit);
      return;
    }
    // The body is the wire's form: read the rule as the WIT has it.
    rules.fetch().then((all) => {
      const now = all.get(body.rule_id);
      if (now && hit) client.emit('autoModerationRuleUpdate', hit, now);
      else if (now) client.emit('autoModerationRuleCreate', now);
    }, (err: unknown) => client.log.debug('automod rules:', err));
  }
}
