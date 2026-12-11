/**
 * `client.commands`: the bot's application commands and the handlers that answer them, by
 * command path (sub-commands included), each behind optional guards.
 */

import type * as wit from 'zaun:bot/types@1.2.0';
import { Collection } from '../collection.js';
import type { CommandLike, ContextMenuCommandBuilder } from '../builders/command.js';
import { GuardState, type Guards } from '../guards.js';
import * as w from '../wit.js';
import { request } from './request.js';
import type {
  AutocompleteInteraction, ChatInputCommandInteraction, CommandInteraction,
  MessageContextMenuCommandInteraction, UserContextMenuCommandInteraction,
} from './interactions/index.js';

/** The interaction a command of definition `D` receives. */
export type InteractionFor<D> = D extends ContextMenuCommandBuilder
  ? UserContextMenuCommandInteraction | MessageContextMenuCommandInteraction
  : ChatInputCommandInteraction;

/** A command's autocomplete handler, and the guards its `execute` runs behind. */
export interface CommandOptions extends Guards {
  autocomplete?: (interaction: AutocompleteInteraction) => unknown;
}

/** A command as one module: `{ data, execute, autocomplete, cooldown, … }`. */
export interface ClientCommand<D extends CommandLike = CommandLike> extends CommandOptions {
  data: D;
  execute?: (interaction: InteractionFor<D>) => unknown;
}

/** A route found for an interaction: its handler, guards, and what to call it in the log. */
export interface Route<I> {
  handler: (interaction: I) => unknown;
  guards: GuardState;
  where: string;
}

/** The longest key `path` falls under (`'a b'` under `'a'`). */
function best<T>(entries: Iterable<[string, T]>, path: string): [string, T] | undefined {
  let hit: [string, T] | undefined;
  for (const e of entries) {
    const under = path === e[0] || path.startsWith(`${e[0]} `);
    if (under && (!hit || e[0].length > hit[0].length)) hit = e;
  }
  return hit;
}

/**
 * The commands, by name. Those added before the bot starts are registered by the host at start;
 * {@link deploy} replaces them while it runs.
 *
 * ```ts
 * client.commands.add(
 *   new SlashCommandBuilder().setName('ping').setDescription('Check the bot'),
 *   async (interaction) => { await interaction.reply('pong'); },
 *   { cooldown: 5_000 },
 * );
 * ```
 */
export class CommandRegistry extends Collection<string, ClientCommand> {
  /** Sub-command handlers by path (`'tickets open'`). */
  private readonly paths = new Map<string, Route<ChatInputCommandInteraction>>();
  private readonly states = new Map<string, GuardState>();

  /**
   * Adds a command and its handler. The third argument is its options (`autocomplete` and the
   * {@link Guards}: `cooldown`, `botNeeds`, `roles`, `check`), or its autocomplete handler.
   */
  add<D extends CommandLike>(data: D, execute?: ClientCommand<D>['execute'], options?: CommandOptions | CommandOptions['autocomplete']): this;
  add<D extends CommandLike>(command: ClientCommand<D>): this;
  add<D extends CommandLike>(a: D | ClientCommand<D>, execute?: ClientCommand<D>['execute'], options?: CommandOptions | CommandOptions['autocomplete']): this {
    const opts = typeof options === 'function' ? { autocomplete: options } : options ?? {};
    const c: ClientCommand<D> = 'data' in a ? a : { ...opts, data: a, execute };
    this.set(c.data.name, c as unknown as ClientCommand);
    this.states.set(c.data.name, new GuardState(c));
    return this;
  }

  /**
   * Handles one sub-command, by path: `'tickets open'`, or `'tickets settings set'` for a group's.
   * The longest path that matches wins; the command's own `execute` catches the rest. Add the
   * command's definition with {@link add} (without `execute` when every sub-command has a route).
   */
  subcommand(path: string, execute: (interaction: ChatInputCommandInteraction) => unknown, guards: Guards = {}): this {
    const key = path.trim().split(/\s+/).join(' ');
    this.paths.set(key, { handler: execute, guards: new GuardState(guards), where: `/${key}` });
    return this;
  }

  /** @internal The handler for a command interaction: its sub-command's, else its command's. */
  _route(i: CommandInteraction): Route<CommandInteraction> | undefined {
    const o = i.options;
    const path = [i.commandName, o.getSubcommandGroup(false), i.isChatInputCommand() ? o.getSubcommand(false) : null].filter(Boolean).join(' ');
    const routes: [string, Route<CommandInteraction>][] = [];
    if (i.isChatInputCommand()) for (const e of this.paths) routes.push(e as [string, Route<CommandInteraction>]);
    const c = this.get(i.commandName);
    if (c?.execute) routes.push([i.commandName, { handler: c.execute as (i: CommandInteraction) => unknown, guards: this.stateOf(c), where: `/${path}` }]);
    return best(routes, path)?.[1];
  }

  private stateOf(c: ClientCommand): GuardState {
    const hit = this.states.get(c.data.name);
    if (hit && hit.guards === c) return hit;
    const s = new GuardState(c);
    this.states.set(c.data.name, s);
    return s;
  }

  /** The definitions, as the host registers them. */
  toWit(): wit.ApplicationCommand[] {
    return [...this.values()].map((c) => c.data.toWit());
  }

  /** Replaces the bot's registered commands with these, now (`commands.set`). */
  deploy(): Promise<wit.RegisteredCommand[]> {
    return request('commands.set', () => w.commands.set(this.toWit()));
  }
}
