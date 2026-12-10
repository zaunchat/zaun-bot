/**
 * AutoMod rules (zaun:bot 1.1): `MANAGE_COMMUNITY`, at most 10 rules. Alerts arrive as the
 * `other` event `automod.alert` (group `automod`).
 */

import { call } from '../errors.js';
import * as w from '../wit.js';
import type { automodTypes as t } from '../wit.js';

/** `automod.rules.list`, `.create`, `.update` and `.delete`. */
export const automod = {
  /** Every rule. */
  list(): t.AutomodRule[] {
    return call(() => w.automod.list());
  },
  /** `automod.rules.create`; the new rule. */
  create(rule: t.NewAutomodRule): t.AutomodRule {
    return call(() => w.automod.create(rule));
  },
  /** `automod.rules.update`; leave a field `undefined` to keep it. The trigger keeps its kind. */
  edit(ruleId: string, edit: t.AutomodRuleEdit): t.AutomodRule {
    return call(() => w.automod.edit(ruleId, edit));
  },
  /** `automod.rules.delete`. */
  delete(ruleId: string): void {
    call(() => w.automod.delete(ruleId));
  },
};
