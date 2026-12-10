/** `client.commands`: the bot's application commands and their handlers. */

import type * as wit from 'zaun:bot/types@1.1.0';
import { Collection } from '../collection.js';
import type { CommandLike, ContextMenuCommandBuilder } from '../builders/command.js';
import * as w from '../wit.js';
import { request } from './request.js';
import type {
  AutocompleteInteraction, ChatInputCommandInteraction, MessageContextMenuCommandInteraction,
  UserContextMenuCommandInteraction,
} from './interactions/index.js';

/** The interaction a command of definition `D` receives. */
export type InteractionFor<D> = D extends ContextMenuCommandBuilder
  ? UserContextMenuCommandInteraction | MessageContextMenuCommandInteraction
  : ChatInputCommandInteraction;

/** A command as one module: `{ data, execute, autocomplete }`. */
export interface ClientCommand<D extends CommandLike = CommandLike> {
  data: D;
  execute?: (interaction: InteractionFor<D>) => unknown;
  autocomplete?: (interaction: AutocompleteInteraction) => unknown;
}

/**
 * The commands, by name. Those added before the bot starts are registered by the host at start;
 * {@link deploy} replaces them while it runs.
 *
 * ```ts
 * client.commands.add(
 *   new SlashCommandBuilder().setName('ping').setDescription('Check the bot'),
 *   async (interaction) => { await interaction.reply('pong'); },
 * );
 * ```
 */
export class CommandRegistry extends Collection<string, ClientCommand> {
  /** Adds a command and its handler (sub-commands: `interaction.options.getSubcommand()`). */
  add<D extends CommandLike>(data: D, execute?: ClientCommand<D>['execute'], autocomplete?: ClientCommand<D>['autocomplete']): this;
  add<D extends CommandLike>(command: ClientCommand<D>): this;
  add<D extends CommandLike>(a: D | ClientCommand<D>, execute?: ClientCommand<D>['execute'], autocomplete?: ClientCommand<D>['autocomplete']): this {
    const c: ClientCommand<D> = 'data' in a ? a : { data: a, execute, autocomplete };
    this.set(c.data.name, c as unknown as ClientCommand);
    return this;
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
