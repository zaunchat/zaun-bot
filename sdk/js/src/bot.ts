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

import type * as wit from 'zaun:bot/types@1.1.0';
import * as api from './api.js';
import type { CommandLike } from './builders/command.js';
import { EventContext, type Me } from './context.js';
import { audit } from './audit.js';
import { channels } from './channels.js';
import { dms } from './dms.js';
import { presence } from './presence.js';
import { emitEvent, emitVoiceEvent, type BotEvents } from './events.js';
import { Seen } from './seen.js';
import { voice } from './voice.js';
import { audio } from './audio.js';
import type { ReviewHandler } from './review.js';
import { GuardState, UserError, errorSentence, type Guards } from './guards.js';
import type { PermissionsResolvable } from './permissions.js';
import {
  AutocompleteInteraction, MessageComponentInteraction,
  ModalSubmitInteraction, interactionFromWit, type Interaction,
} from './interactions/index.js';

/** Handlers may return anything (a reply's id, a promise); the result is ignored. */
type Maybe<_T> = unknown;
type Match = string | RegExp | ((customId: string) => boolean);

/** A command interaction: slash, user or message command. */
export type CommandInteractionAny = Exclude<Interaction, AutocompleteInteraction | MessageComponentInteraction | ModalSubmitInteraction>;

/** A registered command (discord.js's `{ data, execute, autocomplete }`). */
export interface Command {
  data: CommandLike;
  execute?: (i: CommandInteractionAny) => Maybe<void>;
  autocomplete?: (i: AutocompleteInteraction) => Maybe<void>;
}

/** A command path: the name, then the group and sub-command, joined by spaces. */
function pathOf(i: { commandName: string; options: { getSubcommandGroup(r?: boolean): string | null; getSubcommand(r?: boolean): string | null } }): string {
  return [i.commandName, i.options.getSubcommandGroup(false), i.options.getSubcommand(false)].filter(Boolean).join(' ');
}

/** The entry whose key is the longest one `path` falls under (`'a b'` under `'a'`). */
function best<T>(entries: Iterable<[string, T]>, path: string): [string, T] | undefined {
  let hit: [string, T] | undefined;
  for (const e of entries) {
    const under = path === e[0] || path.startsWith(`${e[0]} `);
    if (under && (!hit || e[0].length > hit[0].length)) hit = e;
  }
  return hit;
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
  /** Channels and their permission overrides (`MANAGE_CHANNELS`, `MANAGE_ROLES`). */
  readonly channels = channels;
  /** Voice channels and music (capability `voice`). */
  readonly voice = voice;
  /** Low-level audio output in the bot's voice channel: write Opus or PCM yourself. */
  readonly audio = audio;
  /** The bot's status, activity and custom status text. */
  readonly presence = presence;
  /** Who the bot is, once the host's `ready` event arrived. */
  me: Me | undefined;
  /** The message events already handled: one the host hands over again is not emitted twice. */
  seen = new Seen();
  /** Commands by name. */
  readonly commands = new Map<string, Command>();
  /**
   * The bot's configuration: the keys its manifest declares in `[config]`, with the owner's
   * values or the defaults. Set at `init`, replaced on every change (`config` event).
   */
  config: ReadonlyMap<string, string> = new Map<string, string>();

  private readonly listeners = new Map<keyof BotEvents, ((...a: never[]) => unknown)[]>();
  private reviewer: ReviewHandler | undefined;
  private readonly componentRoutes: [Match, (i: MessageComponentInteraction) => Maybe<void>, GuardState][] = [];
  private readonly modalRoutes: [Match, (i: ModalSubmitInteraction) => Maybe<void>, GuardState][] = [];
  /** Handlers by command path (`'tickets open'`), from {@link subcommand}. */
  private readonly paths = new Map<string, (i: CommandInteractionAny) => Maybe<void>>();
  private readonly guardsByPath = new Map<string, GuardState>();
  private lastGuards: GuardState | undefined;
  /** The clock cooldowns read (ms); replace it in tests. */
  now: () => number = Date.now;

  /** Registers a command; `execute` answers it (or handle it in `interactionCreate`). */
  command(data: CommandLike, execute?: Command['execute'], autocomplete?: Command['autocomplete']): this;
  command(command: Command): this;
  command(a: CommandLike | Command, execute?: Command['execute'], autocomplete?: Command['autocomplete']): this {
    const c: Command = 'data' in a ? a : { data: a, execute, autocomplete };
    this.commands.set(c.data.name, c);
    this.lastGuards = this.guardsFor(c.data.name);
    return this;
  }

  /**
   * Handles one sub-command, by path: `'tickets open'`, or `'tickets settings set'` for a group's.
   * The longest registered path wins; a command's own `execute` catches the rest. Register the
   * command's definition with {@link command} (without `execute` if every sub-command has a route).
   */
  subcommand(path: string, execute: (i: CommandInteractionAny) => Maybe<void>): this {
    this.paths.set(path, execute);
    this.lastGuards = this.guardsFor(path);
    return this;
  }

  private guardsFor(path: string): GuardState {
    const g = this.guardsByPath.get(path) ?? new GuardState();
    this.guardsByPath.set(path, g);
    return g;
  }

  /** Handles clicks and choices whose custom id matches. */
  component(match: Match, handler: (i: MessageComponentInteraction) => Maybe<void>): this {
    this.lastGuards = new GuardState();
    this.componentRoutes.push([match, handler, this.lastGuards]);
    return this;
  }

  /** Handles submitted modals whose custom id matches. */
  modal(match: Match, handler: (i: ModalSubmitInteraction) => Maybe<void>): this {
    this.lastGuards = new GuardState();
    this.modalRoutes.push([match, handler, this.lastGuards]);
    return this;
  }

  private guard_(patch: Guards): this {
    if (this.lastGuards) Object.assign(this.lastGuards.guards, patch);
    return this;
  }

  /** The route added last runs only where the bot holds `needed`; otherwise the invoker reads what it lacks. */
  botNeeds(needed: PermissionsResolvable): this {
    return this.guard_({ botNeeds: needed });
  }

  /** The route added last runs only for members holding at least one of `roleIds`. */
  roles(roleIds: readonly string[]): this {
    return this.guard_({ roles: roleIds });
  }

  /** Each member may use the route added last once per `ms`. */
  cooldown(ms: number): this {
    return this.guard_({ cooldownMs: ms });
  }

  /** The route added last runs only when `check` returns nothing (a returned sentence, or a thrown `UserError`, refuses). */
  check(check: Guards['check']): this {
    return this.guard_({ check });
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

  /**
   * Runs `f`, reporting a thrown error or a rejected promise: to `error` listeners and the log,
   * and to the invoker as an ephemeral answer (a `UserError`'s own words, a sentence for a host
   * refusal, else "Something went wrong."), or a follow-up when it was answered already.
   */
  private guard(f: () => unknown, where: string, i?: Interaction): void {
    const fail = (e: unknown) => {
      if (!(e instanceof UserError)) {
        this.log.error(`${where}:`, e);
        if (where !== 'error') this.emit('error', e instanceof Error ? e : new Error(String(e)));
      }
      if (!i || !i.isRepliable() || !('reply' in i)) return;
      const answer = { content: errorSentence(e), ephemeral: true };
      try {
        if (i.replied) i.followUp(answer);
        else i.reply(answer);
      } catch {
        // Too late, or already answered: nothing more to do.
      }
    };
    try {
      const r = f();
      if (r instanceof Promise) r.catch(fail);
    } catch (e) {
      fail(e);
    }
  }

  /** Runs `handler` for `i` once `state`'s guards pass. */
  private run<I extends Interaction>(state: GuardState | undefined, i: I, handler: (i: I) => Maybe<void>, where: string): void {
    this.guard(() => {
      state?.pass(i, this.now());
      return handler(i);
    }, where, i);
  }

  private interaction(raw: wit.Interaction): void {
    const i = interactionFromWit(raw);
    if (i instanceof MessageComponentInteraction) {
      const route = this.componentRoutes.find(([m]) => matches(m, i.customId));
      if (route) this.run(route[2], i, route[1], `component ${i.customId}`);
    } else if (i instanceof ModalSubmitInteraction) {
      const route = this.modalRoutes.find(([m]) => matches(m, i.customId));
      if (route) this.run(route[2], i, route[1], `modal ${i.customId}`);
    } else if (!(i instanceof AutocompleteInteraction)) {
      const path = pathOf(i);
      const handlers = [...this.paths.entries()];
      for (const [name, c] of this.commands) if (c.execute) handlers.push([name, c.execute]);
      const hit = best(handlers, path);
      if (hit) this.run(this.guardsByPath.get(hit[0]), i, hit[1], `/${path}`);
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
        if (!this.seen.firstTime(event)) return;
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
