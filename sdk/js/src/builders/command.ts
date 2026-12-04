/** Application commands (spec §8.14): slash commands and user/message context menus. */

import type * as wit from 'zaun:bot/types@0.1.0';
import { ZaunValidationError } from '../errors.js';
import { Limits } from '../limits.js';
import { commandName, count, text } from '../validate.js';
import { OptionBuilder, toOptionKind, type ApplicationCommandOptionType } from './options.js';

export { ApplicationCommandOptionType, OptionBuilder } from './options.js';

/** Command types (Discord's numbers). */
export const ApplicationCommandType = { ChatInput: 1, User: 2, Message: 3 } as const;
export type ApplicationCommandType = (typeof ApplicationCommandType)[keyof typeof ApplicationCommandType];

/** A slash-command or option name: lower case letters, digits, `-` and `_`, 1–32. */
export function checkName(field: string, name: string): string {
  return commandName(field, name);
}

function localized(map: Record<string, string> | undefined): wit.Localized[] {
  return Object.entries(map ?? {}).map(([locale, t]) => ({ locale, text: t }));
}

/** Shared name/description/localization setters. */
abstract class Named {
  name = '';
  description = '';
  nameLocalizations?: Record<string, string>;
  descriptionLocalizations?: Record<string, string>;

  setName(name: string): this {
    this.name = checkName('name', name);
    return this;
  }
  setDescription(description: string): this {
    this.description = text('description', description, 1, Limits.commandDescription);
    return this;
  }
  setNameLocalizations(map: Record<string, string>): this {
    this.nameLocalizations = map;
    return this;
  }
  setDescriptionLocalizations(map: Record<string, string>): this {
    this.descriptionLocalizations = map;
    return this;
  }
  protected named() {
    checkName('name', this.name);
    text('description', this.description, 1, Limits.commandDescription);
    return {
      name: this.name,
      nameLocalizations: localized(this.nameLocalizations),
      description: this.description,
      descriptionLocalizations: localized(this.descriptionLocalizations),
    };
  }
}

type OptionFn = (o: OptionBuilder) => OptionBuilder;

/** Option adders shared by commands and sub-commands. */
abstract class WithOptions extends Named {
  readonly options: OptionBuilder[] = [];

  protected add(kind: ApplicationCommandOptionType, f: OptionFn): this {
    this.options.push(f(new OptionBuilder(kind)));
    count('options', this.options.length, 0, Limits.commandOptions);
    return this;
  }
  addStringOption(f: OptionFn): this { return this.add(3, f); }
  addIntegerOption(f: OptionFn): this { return this.add(4, f); }
  addBooleanOption(f: OptionFn): this { return this.add(5, f); }
  addUserOption(f: OptionFn): this { return this.add(6, f); }
  addChannelOption(f: OptionFn): this { return this.add(7, f); }
  addRoleOption(f: OptionFn): this { return this.add(8, f); }
  addMentionableOption(f: OptionFn): this { return this.add(9, f); }
  addNumberOption(f: OptionFn): this { return this.add(10, f); }
  addAttachmentOption(f: OptionFn): this { return this.add(11, f); }

  protected optionsWit(): wit.CommandOption[] {
    let optional = false;
    return this.options.map((o) => {
      if (o.required && optional) throw new ZaunValidationError('options.required', 'required options come first');
      optional ||= !o.required;
      return o.toWit();
    });
  }
}

/** Type 1 option: a sub-command. */
export class SlashCommandSubcommandBuilder extends WithOptions {
  toWit(): wit.SubCommand {
    return { ...this.named(), options: this.optionsWit() };
  }
}

/** Type 2 option: a group of sub-commands. */
export class SlashCommandSubcommandGroupBuilder extends Named {
  readonly subcommands: SlashCommandSubcommandBuilder[] = [];
  addSubcommand(f: (s: SlashCommandSubcommandBuilder) => SlashCommandSubcommandBuilder): this {
    this.subcommands.push(f(new SlashCommandSubcommandBuilder()));
    return this;
  }
  toWit(): wit.SubCommandGroup {
    count('subcommands', this.subcommands.length, 1, Limits.commandOptions);
    return { ...this.named(), subCommands: this.subcommands.map((s) => s.toWit()) };
  }
}

/** Anything that becomes an application command. */
export interface CommandLike {
  readonly name: string;
  toWit(): wit.ApplicationCommand;
}

/** A slash command (`CHAT_INPUT`). */
export class SlashCommandBuilder extends WithOptions implements CommandLike {
  private subcommands: (SlashCommandSubcommandBuilder | SlashCommandSubcommandGroupBuilder)[] = [];
  private permissions?: bigint;

  addSubcommand(f: (s: SlashCommandSubcommandBuilder) => SlashCommandSubcommandBuilder): this {
    this.subcommands.push(f(new SlashCommandSubcommandBuilder()));
    return this;
  }
  addSubcommandGroup(f: (g: SlashCommandSubcommandGroupBuilder) => SlashCommandSubcommandGroupBuilder): this {
    this.subcommands.push(f(new SlashCommandSubcommandGroupBuilder()));
    return this;
  }
  /** Bits the invoker needs (`0n` = owner only; `null` = everyone, the default). */
  setDefaultMemberPermissions(bits: bigint | number | null): this {
    this.permissions = bits === null ? undefined : BigInt(bits);
    return this;
  }

  toWit(): wit.ApplicationCommand {
    if (this.subcommands.length && this.options.length) {
      throw new ZaunValidationError('options', 'sub-commands cannot be mixed with other options');
    }
    const options: wit.CommandEntry[] = this.subcommands.length
      ? this.subcommands.map((s) => s instanceof SlashCommandSubcommandGroupBuilder
        ? { tag: 'group' as const, val: s.toWit() }
        : { tag: 'sub-command' as const, val: s.toWit() })
      : this.optionsWit().map((val) => ({ tag: 'value-option' as const, val }));
    count('options', options.length, 0, Limits.commandOptions);
    return { kind: 'chat-input', ...this.named(), options, defaultMemberPermissions: this.permissions };
  }

  /** discord.js compatibility: the WIT form. */
  toJSON(): wit.ApplicationCommand {
    return this.toWit();
  }
}

/** A user or message context-menu command. */
export class ContextMenuCommandBuilder implements CommandLike {
  name = '';
  private type: ApplicationCommandType = ApplicationCommandType.User;
  private localizations?: Record<string, string>;
  private permissions?: bigint;

  /** 1–32 characters; spaces and capitals allowed. */
  setName(name: string): this {
    this.name = text('name', name, 1, Limits.commandName);
    return this;
  }
  setType(type: typeof ApplicationCommandType.User | typeof ApplicationCommandType.Message): this {
    this.type = type;
    return this;
  }
  setNameLocalizations(map: Record<string, string>): this {
    this.localizations = map;
    return this;
  }
  setDefaultMemberPermissions(bits: bigint | number | null): this {
    this.permissions = bits === null ? undefined : BigInt(bits);
    return this;
  }
  toWit(): wit.ApplicationCommand {
    text('name', this.name, 1, Limits.commandName);
    return {
      kind: this.type === ApplicationCommandType.Message ? 'message' : 'user',
      name: this.name,
      nameLocalizations: localized(this.localizations),
      description: '',
      descriptionLocalizations: [],
      options: [],
      defaultMemberPermissions: this.permissions,
    };
  }
}

export { toOptionKind };
