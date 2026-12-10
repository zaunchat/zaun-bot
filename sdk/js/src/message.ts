/** What a bot sends: content, embeds, components, attachments, mentions and flags. */

import type * as wit from 'zaun:bot/types@1.1.0';
import { ActionRowBuilder } from './builders/components.js';
import { EmbedBuilder, type EmbedData } from './builders/embed.js';
import { componentToWit, type TopLevelComponent } from './builders/layout.js';
import { ZaunValidationError } from './errors.js';
import { Limits } from './limits.js';
import { MentionLimits, mergeMentions, parseMentions } from './mention.js';
import { count, text } from './validate.js';

/** A message to send, as discord.js's `MessageCreateOptions` / `InteractionReplyOptions`. */
export interface MessageOptions {
  content?: string;
  embeds?: (EmbedBuilder | EmbedData)[];
  components?: TopLevelComponent[];
  /** Attachment ids from `messages.upload` in `@zaun/bot/raw` (or `files`, uploaded for you by `send`). */
  attachments?: string[];
  /**
   * Who is notified (each id once; ≤ 50 members, ≤ 20 roles). Zaun names mentions explicitly:
   * the content only shows them (`userMention(id)`, `roleMention(id)`). On an edit, absent
   * leaves the mentions as they were, and `{}` clears them.
   */
  mentions?: { everyone?: boolean; members?: string[]; roles?: string[] };
  /**
   * Also notify whoever `content` shows (`<@id>`, `<@&id>`, `@everyone`; see
   * `parseMentions`). Only for text the bot wrote, never for text a member gave it.
   */
  mentionsFromContent?: boolean;
  /** Only the invoker sees it (interaction replies and follow-ups only). */
  ephemeral?: boolean;
  /** Mentions do not notify. */
  silent?: boolean;
  /** Embeds are not shown. */
  suppressEmbeds?: boolean;
  /**
   * Lay the message out with Components V2 (content and embeds must be empty). Set
   * automatically when a component other than an action row is used.
   */
  componentsV2?: boolean;
}

/** Anything `reply`, `send`, `followUp` and friends accept. */
export type MessagePayload = string | MessageOptions | EmbedBuilder;

/** The payload's mentions, each id once, within the limits; `undefined` when it names none. */
function mentionsOf(o: MessageOptions): wit.Mentions | undefined {
  const none: wit.Mentions = { everyone: false, members: [], roles: [] };
  let m = o.mentions && mergeMentions(none, o.mentions);
  if (o.mentionsFromContent) m = mergeMentions(m ?? none, parseMentions(o.content ?? ''));
  if (m) {
    count('mentions.members', m.members.length, 0, MentionLimits.members);
    count('mentions.roles', m.roles.length, 0, MentionLimits.roles);
  }
  return m;
}

function options(p: MessagePayload): MessageOptions {
  if (typeof p === 'string') return { content: p };
  if (p instanceof EmbedBuilder) return { embeds: [p] };
  return p;
}

/** The WIT `message-body` of a payload; `ephemeral` overrides the payload's own flag. */
export function toBody(payload: MessagePayload, ephemeral?: boolean): wit.MessageBody {
  const o = options(payload);
  const embeds = (o.embeds ?? []).map((e) => (e instanceof EmbedBuilder ? e : new EmbedBuilder(e)));
  count('embeds', embeds.length, 0, Limits.embeds);
  if (embeds.reduce((n, e) => n + e.length(), 0) > Limits.embedTotal) {
    throw new ZaunValidationError('embeds', `more than ${Limits.embedTotal} characters in all`);
  }
  const components = o.components ?? [];
  const v2 = o.componentsV2 ?? components.some((c) => !(c instanceof ActionRowBuilder));
  if (v2 && (o.content || embeds.length)) {
    throw new ZaunValidationError('content', 'a Components V2 message has no content or embeds');
  }
  if (!v2) count('components', components.length, 0, Limits.rows);
  if (o.content !== undefined) text('content', o.content, 0, Limits.messageContent);
  const body: wit.MessageBody = {
    content: o.content,
    embeds: embeds.map((e) => e.toWit()),
    components: components.map(componentToWit),
    attachments: o.attachments ?? [],
    mentions: mentionsOf(o),
    flags: {
      ephemeral: ephemeral ?? o.ephemeral ?? false,
      suppressEmbeds: o.suppressEmbeds ?? false,
      suppressNotifications: o.silent ?? false,
      componentsV2: v2,
    },
  };
  const shows = body.content || body.embeds.length || body.components.length || body.attachments.length;
  if (!shows) throw new ZaunValidationError('content', 'the message shows nothing');
  return body;
}
