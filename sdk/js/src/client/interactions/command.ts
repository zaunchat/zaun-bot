/** Command interactions: slash and context-menu commands, and autocomplete. */

import type * as wit from 'zaun:bot/types@1.2.0';
import { Limits } from '../../limits.js';
import { count } from '../../validate.js';
import type { Client } from '../client.js';
import type { GuildMember } from '../structures/member.js';
import { Message } from '../structures/message.js';
import type { User } from '../structures/user.js';
import { BaseInteraction, InteractionType, ModalCapableInteraction } from './base.js';
import { CommandInteractionOptionResolver } from './options.js';

/** A choice returned to autocomplete. */
export interface AutocompleteChoice {
  name: string;
  value: string | number;
  nameLocalizations?: Record<string, string>;
}

/** Command kinds as numbers: 1 slash, 2 user, 3 message. */
const COMMAND_TYPE = { 'chat-input': 1, user: 2, message: 3 } as const;

/** Shared by slash and context-menu commands. */
export abstract class CommandInteraction extends ModalCapableInteraction {
  readonly type = InteractionType.ApplicationCommand;
  readonly commandId: string;
  readonly commandName: string;
  /** 1 slash, 2 user, 3 message. */
  readonly commandType: 1 | 2 | 3;
  readonly options: CommandInteractionOptionResolver;

  constructor(client: Client, raw: wit.Interaction, readonly command: wit.CommandData) {
    super(client, raw);
    this.commandId = command.commandId;
    this.commandName = command.name;
    this.commandType = COMMAND_TYPE[command.kind];
    this.options = new CommandInteractionOptionResolver(client, command, raw.channelId);
  }

  override isCommand(): this is CommandInteraction { return true; }
}

/** `/command`. */
export class ChatInputCommandInteraction extends CommandInteraction {
  override isChatInputCommand(): this is ChatInputCommandInteraction { return true; }

  /** `/name group sub`, as the invoker typed it. */
  override toString(): string {
    return `/${[this.commandName, this.options.getSubcommandGroup(), this.options.getSubcommand(false)].filter(Boolean).join(' ')}`;
  }
}

/** A user context-menu command. */
export class UserContextMenuCommandInteraction extends CommandInteraction {
  override isContextMenuCommand(): this is UserContextMenuCommandInteraction { return true; }
  override isUserContextMenuCommand(): this is UserContextMenuCommandInteraction { return true; }
  get targetId(): string { return this.command.targetId ?? ''; }
  get targetUser(): User { return this.client.users._add(this.targetId); }
  get targetMember(): GuildMember | null {
    const m = this.command.resolved.members.find((x) => x.memberId === this.targetId);
    return m ? this.client.community.members._add(m) : null;
  }
}

/** A message context-menu command. */
export class MessageContextMenuCommandInteraction extends CommandInteraction {
  override isContextMenuCommand(): this is MessageContextMenuCommandInteraction { return true; }
  override isMessageContextMenuCommand(): this is MessageContextMenuCommandInteraction { return true; }
  get targetId(): string { return this.command.targetId ?? ''; }
  /** The message acted on (`null` when the host could not resolve it). */
  get targetMessage(): Message | null {
    const m = this.command.resolved.messages.find((x) => x.messageId === this.targetId);
    return m ? new Message(this.client, m) : null;
  }
}

function choice(c: AutocompleteChoice, kind: wit.OptionKind | undefined): wit.Choice {
  let value: wit.ChoiceValue;
  if (typeof c.value === 'string') value = { tag: 'text', val: c.value };
  else if (kind === 'integer' && Number.isSafeInteger(c.value)) value = { tag: 'integer', val: BigInt(c.value) };
  else value = { tag: 'number', val: c.value };
  const nameLocalizations = Object.entries(c.nameLocalizations ?? {}).map(([locale, text]) => ({ locale, text }));
  return { name: c.name, nameLocalizations, value };
}

/**
 * Typing in an autocomplete option. Call {@link respond} before the handler's first `await` of
 * anything but a host call: the choices go back when the handler returns.
 */
export class AutocompleteInteraction extends BaseInteraction {
  readonly type = InteractionType.ApplicationCommandAutocomplete;
  readonly commandId: string;
  readonly commandName: string;
  readonly options: CommandInteractionOptionResolver;
  /** What {@link respond} was given, as the host takes it. */
  choices: wit.Choice[] = [];
  /** Whether {@link respond} was called. */
  responded = false;

  constructor(client: Client, raw: wit.Interaction, readonly command: wit.CommandData) {
    super(client, raw);
    this.commandId = command.commandId;
    this.commandName = command.name;
    this.options = new CommandInteractionOptionResolver(client, command);
  }

  override isAutocomplete(): this is AutocompleteInteraction { return true; }

  /** Up to 25 suggestions. */
  respond(choices: readonly AutocompleteChoice[]): Promise<void> {
    try {
      count('choices', choices.length, 0, Limits.autocompleteChoices);
      const kind = this.command.options.find((o) => o.focused)?.kind;
      this.choices = choices.map((c) => choice(c, kind));
      this.responded = true;
      return Promise.resolve();
    } catch (e) {
      return Promise.reject(e);
    }
  }
}
