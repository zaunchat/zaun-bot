/** Command interactions: slash, user and message commands, and autocomplete. */

import type * as wit from 'zaun:bot/types@0.6.0';
import { Limits } from '../limits.js';
import { count } from '../validate.js';
import { BaseInteraction, ModalCapableInteraction } from './base.js';
import { CommandInteractionOptionResolver } from './options.js';
import { Member, member } from '../member.js';
import { type Message, message } from '../message-object.js';

/** A choice returned to autocomplete. */
export interface AutocompleteChoice {
  name: string;
  value: string | number;
  nameLocalizations?: Record<string, string>;
}

/** Shared by the command interaction classes. */
abstract class CommandInteraction extends ModalCapableInteraction {
  readonly commandId: string;
  readonly commandName: string;
  readonly options: CommandInteractionOptionResolver;
  /** The WIT command data. */
  readonly command: wit.CommandData;

  constructor(raw: wit.Interaction, data: wit.CommandData) {
    super(raw);
    this.command = data;
    this.commandId = data.commandId;
    this.commandName = data.name;
    this.options = new CommandInteractionOptionResolver(data);
  }
}

/** `/command` (discord.js's `ChatInputCommandInteraction`). */
export class ChatInputCommandInteraction extends CommandInteraction {
  override isChatInputCommand(): this is ChatInputCommandInteraction { return true; }
}

/** A user context-menu command. */
export class UserContextMenuCommandInteraction extends CommandInteraction {
  override isContextMenuCommand(): boolean { return true; }
  override isUserContextMenuCommand(): this is UserContextMenuCommandInteraction { return true; }
  /** The member acted on. */
  get targetId(): string {
    return this.command.targetId ?? '';
  }
  get targetMember(): Member | undefined {
    return member(this.command.resolved.members.find((m) => m.memberId === this.targetId));
  }
}

/** A message context-menu command. */
export class MessageContextMenuCommandInteraction extends CommandInteraction {
  override isContextMenuCommand(): boolean { return true; }
  override isMessageContextMenuCommand(): this is MessageContextMenuCommandInteraction { return true; }
  /** The message acted on. */
  get targetId(): string {
    return this.command.targetId ?? '';
  }
  get targetMessage(): Message | undefined {
    return message(this.command.resolved.messages.find((m) => m.messageId === this.targetId));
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

/** Typing in an autocomplete option. Call {@link respond} before the handler returns. */
export class AutocompleteInteraction extends BaseInteraction {
  readonly commandId: string;
  readonly commandName: string;
  readonly options: CommandInteractionOptionResolver;
  /** The choices given to {@link respond}; the SDK returns them to the host. */
  choices: wit.Choice[] = [];
  private readonly kind: wit.OptionKind | undefined;

  constructor(raw: wit.Interaction, data: wit.CommandData) {
    super(raw);
    this.commandId = data.commandId;
    this.commandName = data.name;
    this.options = new CommandInteractionOptionResolver(data);
    this.kind = data.options.find((o) => o.focused)?.kind;
  }

  override isAutocomplete(): this is AutocompleteInteraction { return true; }

  /** Up to 25 suggestions. */
  respond(choices: AutocompleteChoice[]): void {
    count('choices', choices.length, 0, Limits.autocompleteChoices);
    this.choices = choices.map((c) => choice(c, this.kind));
    this.replied = true;
  }
}
