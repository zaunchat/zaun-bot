/** The events a `Bot` emits, and how WIT events become them. */

import type * as wit from 'zaun:bot/types@0.1.0';
import type { Bot } from './bot.js';
import type { Interaction } from './interactions/index.js';

/** Handlers may return anything (a reply's id, a promise); the result is ignored. */
type Maybe<_T> = unknown;

/** Listener signatures by event name (Zaun's names; discord.js's in comments). */
export interface BotEvents {
  /** The instance started (`init`); the bot's commands register right after. (`ready`) */
  ready: (bot: Bot) => Maybe<void>;
  /** Any interaction, after its command/component/modal handler ran. (`interactionCreate`) */
  interactionCreate: (interaction: Interaction) => Maybe<void>;
  /** A message in a channel the bot can see (needs the `messages` events in the manifest). */
  messageCreate: (message: wit.Message) => Maybe<void>;
  messageUpdate: (message: wit.Message) => Maybe<void>;
  messageDelete: (message: { channelId: string; messageId: string }) => Maybe<void>;
  messageReactionAdd: (reaction: wit.Reaction) => Maybe<void>;
  messageReactionRemove: (reaction: wit.Reaction) => Maybe<void>;
  /** (`guildMemberAdd`) */
  memberAdd: (member: wit.Member) => Maybe<void>;
  /** (`guildMemberUpdate`) */
  memberUpdate: (member: wit.Member) => Maybe<void>;
  /** (`guildMemberRemove`) */
  memberRemove: (memberId: string) => Maybe<void>;
  /** An event without a typed form: its type and JSON body. (`raw`) */
  raw: (event: { kind: string; json: string }) => Maybe<void>;
  /** A timer from `bot.timers` fired. */
  timer: (timer: { id: number; tag: string }) => Maybe<void>;
  /** A handler threw or rejected. */
  error: (error: Error) => Maybe<void>;
}

/** Emits the `BotEvents` form of a WIT event. */
export function emitEvent(bot: Bot, e: wit.Event): void {
  switch (e.tag) {
    case 'message-created': return bot.emit('messageCreate', e.val);
    case 'message-updated': return bot.emit('messageUpdate', e.val);
    case 'message-deleted': return bot.emit('messageDelete', e.val);
    case 'reaction-added': return bot.emit('messageReactionAdd', e.val);
    case 'reaction-removed': return bot.emit('messageReactionRemove', e.val);
    case 'member-joined': return bot.emit('memberAdd', e.val);
    case 'member-updated': return bot.emit('memberUpdate', e.val);
    case 'member-left': return bot.emit('memberRemove', e.val);
    case 'other': return bot.emit('raw', e.val);
  }
}
