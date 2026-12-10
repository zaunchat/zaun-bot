/**
 * The community's settings, effective permissions, members' presence, and custom emoji and
 * stickers (zaun:bot 1.1).
 */

import type * as wit from 'zaun:bot/types@1.1.0';
import { call } from '../errors.js';
import * as w from '../wit.js';
import type { communitySettingsTypes as cs, expressionsTypes as ex } from '../wit.js';
import { clearable } from './edit.js';

/** What `communitySettings.edit` changes; `systemChannelId: null` clears it. */
export interface CommunityEdit {
  systemChannelId?: string | null;
  /** 0–21 600 s. */
  defaultSlowmodeS?: number;
  /** What happens to a post when a review bot fails. Owner only: a bot's change is `FORBIDDEN`. */
  reviewFailure?: 'open' | 'closed';
}

/** `community.get` and `community.update` (`MANAGE_COMMUNITY`). */
export const communitySettings = {
  get(): cs.CommunityInfo {
    return call(() => w.communitySettings.get());
  },
  /** The name, description and icon are the owner's signed descriptor: no bot changes them. */
  edit(edit: CommunityEdit): cs.CommunityInfo {
    return call(() => w.communitySettings.edit({ ...edit, systemChannelId: clearable(edit.systemChannelId) }));
  },
};

/** Effective permissions (`member.permissions`), as the host's permission engine computes them. */
export const access = {
  /** A member's permissions in `channelId`, or community-wide without it. */
  permissionsOf(memberId: string, channelId?: string): bigint {
    return call(() => w.access.permissionsOf(memberId, channelId));
  },
  /** The bot's own. */
  myPermissions(channelId?: string): bigint {
    return call(() => w.access.myPermissions(channelId));
  },
};

/** Members' presence (`presence.list`, capability `presence`). */
export const presences = {
  /** One member's presence (`offline` when the host has none). */
  get(memberId: string): wit.Presence {
    return call(() => w.presences.get(memberId));
  },
  /** Every presence the host has; offline members are left out. */
  list(): wit.Presence[] {
    return call(() => w.presences.list());
  },
};

/** What `expressions.edit` changes; `null` removes a sticker's description or tag. */
export interface ExpressionEdit {
  name?: string;
  description?: string | null;
  tag?: string | null;
}

/** Custom emoji and stickers; changing them needs `MANAGE_EXPRESSIONS`. */
export const expressions = {
  list(): ex.Expression[] {
    return call(() => w.expressions.list());
  },
  /** Uploads the image, then creates the emoji or sticker. */
  create(expression: ex.NewExpression): ex.Expression {
    return call(() => w.expressions.create(expression));
  },
  edit(expressionId: string, edit: ExpressionEdit): ex.Expression {
    return call(() => w.expressions.edit(expressionId, {
      name: edit.name, description: clearable(edit.description), tag: clearable(edit.tag),
    }));
  },
  delete(expressionId: string): void {
    call(() => w.expressions.delete(expressionId));
  },
};
