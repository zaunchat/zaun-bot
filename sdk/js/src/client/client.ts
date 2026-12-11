/**
 * `Client`: a Zaun bot as an event emitter whose events carry objects that act on themselves.
 *
 * ```ts
 * import { Client, SlashCommandBuilder } from '@zaun/bot';
 *
 * const client = new Client();
 * client.on('messageCreate', async (message) => {
 *   if (message.content === '!ping') await message.reply('pong');
 * });
 * client.commands.add(new SlashCommandBuilder().setName('ping').setDescription('Pong'),
 *   (interaction) => interaction.reply({ content: 'pong', ephemeral: true }));
 * export default client;
 * ```
 *
 * There is no `login`: the host starts the bot and gives it its connection. `export default
 * client` (or `export const { init, … } = client.exports()`) is the entry point.
 */

import type * as wit from 'zaun:bot/types@1.2.0';
import * as api from '../api.js';
import { audio } from '../audio.js';
import { Collection } from '../collection.js';
import type { ReviewHandler } from '../review.js';
import { presence } from '../presence.js';
import { voice } from '../voice.js';
import type { voiceTypes } from '../wit.js';
import { CommandRegistry, type Route } from './commands.js';
import { InteractionRoutes } from './routes.js';
import { dispatchEvent } from './dispatch.js';
import { Seen } from '../seen.js';
import type { ClientEvents } from './events.js';
import {
  createInteraction, type BaseInteraction, type Interaction, type MessageComponentInteraction, type ModalSubmitInteraction,
} from './interactions/index.js';
import { LimitedCollection } from './limited.js';
import { guarded } from './report.js';
import { clientHttp, clientStorage } from './storage.js';
import { Community } from './structures/community.js';
import { Message } from './structures/message.js';
import type { ClientUser } from './structures/user.js';
import { UserManager } from './managers/members.js';
import type { MemberSummary } from './managers/member-cache.js';

/** Cache sizes, and whether to read channels and roles at `ready`. */
export interface ClientOptions {
  /** How many of each the client keeps (least recently seen dropped first). */
  cache?: {
    /** Members seen in events, interactions and fetches (default 5 000). */
    members?: number;
    /**
     * How long (ms) a cached member is trusted before `members.fetch`, `displayName`, `hasRole`
     * and `permissionsOf` ask the host again (default 600 000, ten minutes). Whether a member is a
     * bot never changes, so `isBot` answers from an entry of any age.
     */
    memberTtl?: number;
    /** Identities (default 1 000). */
    users?: number;
    /**
     * Messages from `messageCreate`/`messageUpdate` (default 200; 0 keeps none). Deletions arrive
     * in the same `messages` group, so a deleted message leaves the cache with its content.
     */
    messages?: number;
  };
  /** Read the channels, roles and community settings at `ready` (three host calls; default `true`). */
  prefetch?: boolean;
}

type Listener<K extends keyof ClientEvents> = (...args: ClientEvents[K]) => unknown;

/** One Zaun bot. */
export class Client {
  /** The bot itself, from `ready` on. */
  user: ClientUser | null = null;
  /** When `ready` arrived, ms. */
  readyTimestamp: number | null = null;
  /** The community the bot runs in (`client.guild` too). */
  readonly community: Community;
  readonly users: UserManager;
  /** Commands and their handlers (sub-commands: `client.commands.subcommand('tickets open', …)`). */
  readonly commands = new CommandRegistry();
  /** Button and select handlers, by custom id (`client.components.add('vote:', …)`). */
  readonly components = new InteractionRoutes<MessageComponentInteraction>('component');
  /** Modal handlers, by custom id (`client.modals.add('feedback', …)`). */
  readonly modals = new InteractionRoutes<ModalSubmitInteraction>('modal');
  /** The clock cooldowns read (ms since the epoch); replace it in tests. */
  now: () => number = Date.now;
  /** The bot's voice stay and music player (capability `voice`). */
  readonly voice = voice;
  /** Low-level audio output in the bot's voice channel. */
  readonly audio = audio;
  /** Storage, with atomic `update` / `updateJSON`, `increment` and expiring values. */
  readonly storage = clientStorage;
  readonly timers = api.timers;
  /** HTTPS to granted hosts: `fetch`, and `stream` (zaun:bot 1.1). */
  readonly http = clientHttp;
  readonly log = api.log;
  readonly presence = presence;
  /** The configuration (`[config]` in the manifest), from `init` on. */
  config: ReadonlyMap<string, string> = new Map();
  /** @internal Messages seen in events. */
  readonly _messages: LimitedCollection<string, Message>;
  /** The message events already handled: one the host hands over again is not emitted twice. */
  seen = new Seen();
  private readonly listeners = new Map<keyof ClientEvents, { fn: Listener<never>; once: boolean }[]>();
  private reviewer: ReviewHandler | undefined;

  constructor(readonly options: ClientOptions = {}) {
    this.community = new Community(this, { members: options.cache?.members ?? 5000, memberTtl: options.cache?.memberTtl ?? 600_000 });
    this.users = new UserManager(this, options.cache?.users ?? 1000);
    this._messages = new LimitedCollection(options.cache?.messages ?? 200);
  }

  /** The same as {@link community}. */
  get guild(): Community { return this.community; }
  /** The channels (`community.channels`). */
  get channels() { return this.community.channels; }
  /** The one community, as a collection (`client.guilds.cache.get(id)`). */
  get guilds(): { cache: Collection<string, Community> } { return { cache: new Collection([[this.community.id, this.community]]) }; }
  get readyAt(): Date | null { return this.readyTimestamp === null ? null : new Date(this.readyTimestamp); }
  isReady(): this is Client & { user: ClientUser } { return this.user !== null; }

  on<K extends keyof ClientEvents>(event: K, listener: Listener<K>): this { return this.add(event, listener, false); }
  once<K extends keyof ClientEvents>(event: K, listener: Listener<K>): this { return this.add(event, listener, true); }
  addListener<K extends keyof ClientEvents>(event: K, listener: Listener<K>): this { return this.on(event, listener); }

  off<K extends keyof ClientEvents>(event: K, listener: Listener<K>): this {
    this.listeners.set(event, (this.listeners.get(event) ?? []).filter((l) => l.fn !== listener));
    return this;
  }

  removeListener<K extends keyof ClientEvents>(event: K, listener: Listener<K>): this { return this.off(event, listener); }
  removeAllListeners(event?: keyof ClientEvents): this {
    if (event === undefined) this.listeners.clear();
    else this.listeners.delete(event);
    return this;
  }
  listenerCount(event: keyof ClientEvents): number { return this.listeners.get(event)?.length ?? 0; }

  private add<K extends keyof ClientEvents>(event: K, fn: Listener<K>, once: boolean): this {
    this.listeners.set(event, [...(this.listeners.get(event) ?? []), { fn: fn as Listener<never>, once }]);
    return this;
  }

  /** Calls `event`'s listeners; their errors go to `error` listeners and the log. */
  emit<K extends keyof ClientEvents>(event: K, ...args: ClientEvents[K]): boolean {
    const all = this.listeners.get(event) ?? [];
    if (all.some((l) => l.once)) this.listeners.set(event, all.filter((l) => !l.once));
    const i = event === 'interactionCreate' ? (args[0] as Interaction) : undefined;
    for (const l of all) guarded(() => (l.fn as (...a: unknown[]) => unknown)(...args), String(event), (e) => event !== 'error' && this.emit('error', e), i);
    return all.length > 0;
  }

  /**
   * Reviews members' posts and edits before anyone sees them (capability `review`): return
   * `Verdict.allow()`, `.block(reason)` or `.flag(reason)`, synchronously. Without a handler
   * every item is allowed. A handler that throws (or returns a promise) gives no verdict: the
   * community's `review_failure` decides, as for a bot that timed out.
   */
  onReview(handler: ReviewHandler): this {
    this.reviewer = handler;
    return this;
  }

  /** @internal A message the bot just sent, as it sent it (partial). */
  _sentMessage(channelId: string, messageId: string, body: wit.MessageBody, replyTo?: string): Message {
    const f = body.flags;
    const flags = (f.suppressEmbeds ? 4 : 0) | (f.ephemeral ? 64 : 0) | (f.suppressNotifications ? 4096 : 0) | (f.componentsV2 ? 32768 : 0);
    return new Message(this, {
      messageId, channelId, sequence: 0n, authorId: this.user?.id ?? '', createdAt: BigInt(Date.now()), editedAt: undefined,
      content: body.content ?? '', embeds: body.embeds, components: body.components, flags, replyTo,
      mentions: body.mentions ?? { everyone: false, members: [], roles: [] }, attachments: [], interaction: undefined,
    }, { partial: true, isDM: this.channels.cache.get(channelId)?.isDMBased() ?? false });
  }

  /** @internal */
  _cacheMessage(m: Message): void { this._messages.set(m.id, m); }
  /** @internal Drops a deleted message (and its content). */
  _forgetMessage(id: string): void { this._messages.delete(id); }

  /** @internal Reads channels and roles at `ready`, unless turned off; refusals leave the caches empty. */
  _prefetch(): void {
    if (this.options.prefetch === false) return;
    this.channels.fetch().catch((e: unknown) => this.log.debug('prefetch channels:', e));
    this.community.roles.fetch().catch((e: unknown) => this.log.debug('prefetch roles:', e));
    this.community.fetch().catch((e: unknown) => this.log.debug('prefetch community:', e));
  }

  /**
   * Routes an interaction to its handler (a command's or sub-command's, an autocomplete, a
   * component or modal route), then emits `interactionCreate`.
   */
  private interaction(raw: wit.Interaction): Interaction {
    const i = createInteraction(this, raw);
    const onError = (e: Error) => this.emit('error', e);
    if (i.isAutocomplete()) {
      const c = this.commands.get(i.commandName);
      if (c?.autocomplete) guarded(() => c.autocomplete?.(i), `autocomplete ${i.commandName}`, onError);
    } else if (i.isCommand()) {
      this.run(i, this.commands._route(i));
    } else if (i.isMessageComponent()) {
      this.run(i, this.components._route(i.customId));
    } else if (i.isModalSubmit()) {
      this.run(i, this.modals._route(i.customId));
    }
    this.emit('interactionCreate', i);
    return i;
  }

  /** Runs `route`'s handler for `i` once its guards pass; a refusal answers the invoker. */
  private run<I extends BaseInteraction>(i: I, route: Route<I> | undefined): void {
    if (!route) return;
    guarded(() => {
      route.guards.pass(i, this.now());
      return route.handler(i);
    }, route.where, (e) => this.emit('error', e), i);
  }

  private voiceEvent(e: voiceTypes.VoiceEvent): void {
    this.emit('voiceEvent', e);
    switch (e.tag) {
      case 'track-start': return void this.emit('trackStart', e.val);
      case 'track-end': return void this.emit('trackEnd', e.val);
      case 'track-error': return void this.emit('trackError', e.val);
      case 'member-joined': return void this.emit('voiceMemberJoin', e.val);
      case 'member-left': return void this.emit('voiceMemberLeave', e.val);
      case 'ended': return void this.emit('voiceEnd', e.val);
      case 'queue-ended': return void this.emit('queueEnd');
      case 'audio-low': return void this.emit('audioLow', e.val);
      case 'audio-closed': return void this.emit('audioClose');
    }
  }

  /**
   * The `zaun:bot/bot-sdk` world's exports. `export default client` uses them for you. A host that
   * runs zaun:bot 1.2 calls `eventMembers.onEvent` with the members each event names (kept in
   * `community.members`); an older one calls `onEvent`.
   */
  exports() {
    const onEvent = (event: wit.Event): void => {
      if (this.seen.firstTime(event)) dispatchEvent(this, event);
    };
    return {
      eventMembers: {
        onEvent: (event: wit.Event, members: MemberSummary[]): void => {
          for (const m of members) this.community.members._remember(m.memberId, m);
          onEvent(event);
        },
      },
      init: (config: [string, string][]): wit.Registration => {
        this.config = new Map(config);
        this.emit('init', this);
        return { commands: this.commands.toWit() };
      },
      onConfigChange: (config: [string, string][]): void => {
        this.config = new Map(config);
        this.emit('config', this.config, this);
      },
      onEvent,
      onInteraction: (interaction: wit.Interaction): void => void this.interaction(interaction),
      onAutocomplete: (interaction: wit.Interaction): wit.Choice[] => {
        const i = this.interaction(interaction);
        return i.isAutocomplete() ? i.choices : [];
      },
      onTimer: (id: bigint, tag: string): void => void this.emit('timer', { id: Number(id), tag }),
      onVoiceEvent: (event: voiceTypes.VoiceEvent): void => this.voiceEvent(event),
      onReview: (item: wit.ReviewItem): wit.Verdict => {
        if (!this.reviewer) return { tag: 'allow' };
        try {
          const v: unknown = this.reviewer(item);
          if (v instanceof Promise) throw new Error('an onReview handler must answer synchronously');
          return v as wit.Verdict;
        } catch (e) {
          // No verdict: the community's `review_failure` decides, as for a bot that timed out.
          this.log.error('onReview:', e);
          throw e;
        }
      },
    };
  }
}
