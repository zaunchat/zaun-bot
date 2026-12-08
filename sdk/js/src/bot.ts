/**
 * `Bot`: a discord.js-style client for one Zaun bot. Register commands and handlers, then export
 * its world functions:
 *
 * ```ts
 * const bot = new Bot();
 * bot.command(new SlashCommandBuilder().setName('ping').setDescription('Pong'), (i) => i.reply('pong'));
 * export const { init, onConfigChange, onEvent, onInteraction, onAutocomplete, onTimer, onVoiceEvent, onReview } = bot.exports();
 * ```
 */

import type * as wit from 'zaun:bot/types@0.5.0';
import * as api from './api.js';
import type { CommandLike } from './builders/command.js';
import { EventContext, type Me } from './context.js';
import { audit } from './audit.js';
import { dms } from './dms.js';
import { presence } from './presence.js';
import { emitEvent, emitVoiceEvent, type BotEvents } from './events.js';
import { voice } from './voice.js';
import { audio } from './audio.js';
import type { ReviewHandler } from './review.js';
import {
  AutocompleteInteraction, MessageComponentInteraction,
  ModalSubmitInteraction, interactionFromWit, type Interaction,
} from './interactions/index.js';

/** Handlers may return anything (a reply's id, a promise); the result is ignored. */
type Maybe<_T> = unknown;
type Match = string | RegExp | ((customId: string) => boolean);

/** A registered command (discord.js's `{ data, execute, autocomplete }`). */
export interface Command {
  data: CommandLike;
  execute?: (i: Exclude<Interaction, AutocompleteInteraction | MessageComponentInteraction | ModalSubmitInteraction>) => Maybe<void>;
  autocomplete?: (i: AutocompleteInteraction) => Maybe<void>;
}

/** `exact`, or a prefix when the string ends with `:` (`"vote:"` matches `"vote:yes"`). */
function matches(m: Match, id: string): boolean {
  if (typeof m === 'function') return m(id);
  if (m instanceof RegExp) return m.test(id);
  return m.endsWith(':') ? id.startsWith(m) : id === m;
}

/** One Zaun bot. */
export class Bot {
  /** Host APIs (also importable on their own). */
  readonly messages = api.messages;
  readonly storage = api.storage;
  readonly timers = api.timers;
  readonly http = api.http;
  readonly log = api.log;
  readonly community = api.community;
  /** Direct messages (capability `dms`). */
  readonly dms = dms;
  /** The community's audit log (`VIEW_AUDIT_LOG`). */
  readonly audit = audit;
  /** Voice channels and music (capability `voice`). */
  readonly voice = voice;
  /** Low-level audio output in the bot's voice channel: write Opus or PCM yourself. */
  readonly audio = audio;
  /** The bot's status, activity and custom status text. */
  readonly presence = presence;
  /** Who the bot is, once the host's `ready` event arrived. */
  me: Me | undefined;
  /** Commands by name. */
  readonly commands = new Map<string, Command>();
  /**
   * The bot's configuration: the keys its manifest declares in `[config]`, with the owner's
   * values or the defaults. Set at `init`, replaced on every change (`config` event).
   */
  config: ReadonlyMap<string, string> = new Map<string, string>();

  private readonly listeners = new Map<keyof BotEvents, ((...a: never[]) => unknown)[]>();
  private reviewer: ReviewHandler | undefined;
  private readonly componentRoutes: [Match, (i: MessageComponentInteraction) => Maybe<void>][] = [];
  private readonly modalRoutes: [Match, (i: ModalSubmitInteraction) => Maybe<void>][] = [];

  /** Registers a command; `execute` answers it (or handle it in `interactionCreate`). */
  command(data: CommandLike, execute?: Command['execute'], autocomplete?: Command['autocomplete']): this;
  command(command: Command): this;
  command(a: CommandLike | Command, execute?: Command['execute'], autocomplete?: Command['autocomplete']): this {
    const c: Command = 'data' in a ? a : { data: a, execute, autocomplete };
    this.commands.set(c.data.name, c);
    return this;
  }

  /** Handles clicks and choices whose custom id matches. */
  component(match: Match, handler: (i: MessageComponentInteraction) => Maybe<void>): this {
    this.componentRoutes.push([match, handler]);
    return this;
  }

  /** Handles submitted modals whose custom id matches. */
  modal(match: Match, handler: (i: ModalSubmitInteraction) => Maybe<void>): this {
    this.modalRoutes.push([match, handler]);
    return this;
  }

  /**
   * Reviews members' posts and edits before anyone receives them (capability `review`): return
   * `Verdict.allow()`, `Verdict.block(reason)` or `Verdict.flag(reason)`, synchronously. Without
   * a handler every item is allowed. A handler that throws (or returns a promise) gives no
   * verdict: the community's `review_failure` decides, as for a bot that timed out.
   */
  onReview(handler: ReviewHandler): this {
    this.reviewer = handler;
    return this;
  }

  on<K extends keyof BotEvents>(event: K, listener: BotEvents[K]): this {
    const list = this.listeners.get(event) ?? [];
    list.push(listener as (...a: never[]) => unknown);
    this.listeners.set(event, list);
    return this;
  }

  off<K extends keyof BotEvents>(event: K, listener: BotEvents[K]): this {
    const list = this.listeners.get(event) ?? [];
    this.listeners.set(event, list.filter((l) => l !== listener));
    return this;
  }

  /** Calls every listener of `event`; errors go to `error` listeners and the log. */
  emit<K extends keyof BotEvents>(event: K, ...args: Parameters<BotEvents[K]>): void {
    for (const l of this.listeners.get(event) ?? []) this.guard(() => l(...(args as unknown as never[])), String(event));
  }

  /** Runs `f`, reporting a thrown error or a rejected promise. */
  private guard(f: () => unknown, where: string, i?: Interaction): void {
    const fail = (e: unknown) => {
      this.log.error(`${where}:`, e);
      if (where !== 'error') this.emit('error', e instanceof Error ? e : new Error(String(e)));
      if (i && i.isRepliable() && !i.replied && 'reply' in i) {
        try {
          i.reply({ content: 'Something went wrong.', ephemeral: true });
        } catch {
          // Too late or already answered: nothing more to do.
        }
      }
    };
    try {
      const r = f();
      if (r instanceof Promise) r.catch(fail);
    } catch (e) {
      fail(e);
    }
  }

  private interaction(raw: wit.Interaction): void {
    const i = interactionFromWit(raw);
    if (i instanceof MessageComponentInteraction) {
      const route = this.componentRoutes.find(([m]) => matches(m, i.customId));
      if (route) this.guard(() => route[1](i), `component ${i.customId}`, i);
    } else if (i instanceof ModalSubmitInteraction) {
      const route = this.modalRoutes.find(([m]) => matches(m, i.customId));
      if (route) this.guard(() => route[1](i), `modal ${i.customId}`, i);
    } else if (!(i instanceof AutocompleteInteraction)) {
      const c = this.commands.get(i.commandName);
      if (c?.execute) this.guard(() => c.execute?.(i), `/${i.commandName}`, i);
    }
    this.emit('interactionCreate', i);
  }

  private autocomplete(raw: wit.Interaction): wit.Choice[] {
    const i = interactionFromWit(raw);
    if (!(i instanceof AutocompleteInteraction)) return [];
    const c = this.commands.get(i.commandName);
    if (c?.autocomplete) this.guard(() => c.autocomplete?.(i), `autocomplete ${i.commandName}`);
    this.emit('interactionCreate', i);
    return i.choices;
  }

  private review(item: wit.ReviewItem): wit.Verdict {
    const handler = this.reviewer;
    if (!handler) return { tag: 'allow' };
    try {
      const v: unknown = handler(item);
      if (v instanceof Promise) throw new Error('an onReview handler must answer synchronously');
      return v as wit.Verdict;
    } catch (e) {
      this.log.error('onReview:', e);
      throw e;
    }
  }

  /** The `zaun:bot/bot` world's exports; export them from your entry module. */
  exports() {
    return {
      init: (config: [string, string][]): wit.Registration => {
        this.config = new Map(config);
        this.emit('init', this);
        return { commands: [...this.commands.values()].map((c) => c.data.toWit()) };
      },
      onConfigChange: (config: [string, string][]): void => {
        this.config = new Map(config);
        this.emit('config', this.config, this);
      },
      onEvent: (event: wit.Event): void => {
        if (event.tag === 'ready') this.me = event.val;
        emitEvent(this, event, new EventContext(this.me));
      },
      onInteraction: (interaction: wit.Interaction): void => this.interaction(interaction),
      onAutocomplete: (interaction: wit.Interaction): wit.Choice[] => this.autocomplete(interaction),
      onTimer: (id: bigint, tag: string): void => this.emit('timer', { id: Number(id), tag }),
      onVoiceEvent: (event: import('./wit.js').voiceTypes.VoiceEvent): void => emitVoiceEvent(this, event),
      onReview: (item: wit.ReviewItem): wit.Verdict => this.review(item),
    };
  }
}
