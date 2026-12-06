/** `interaction.options`: typed reads of a command's options (discord.js's resolver). */

import type * as wit from 'zaun:bot/types@0.3.0';
import { ZaunValidationError } from '../errors.js';
import { Member, member } from '../member.js';

function missing(name: string): never {
  throw new ZaunValidationError(`options.${name}`, 'is required but was not given');
}

/** The options the invoker filled in, the sub-command path, and resolved objects. */
export class CommandInteractionOptionResolver {
  constructor(private readonly data: wit.CommandData) {}

  /** Every option as received (sub-command options are flattened). */
  get all(): readonly wit.ReceivedOption[] {
    return this.data.options;
  }

  private find(name: string): wit.ReceivedOption | undefined {
    return this.data.options.find((o) => o.name === name);
  }

  private value<T>(name: string, required: boolean, pick: (v: wit.OptionValue) => T | undefined): T | null {
    const o = this.find(name);
    const v = o ? pick(o.value) : undefined;
    if (v === undefined) return required ? missing(name) : null;
    return v;
  }

  getSubcommand(required = true): string | null {
    return this.data.subCommand ?? (required ? missing('subcommand') : null);
  }
  getSubcommandGroup(required = false): string | null {
    return this.data.group ?? (required ? missing('subcommand group') : null);
  }

  getString(name: string, required: true): string;
  getString(name: string, required?: boolean): string | null;
  getString(name: string, required = false): string | null {
    return this.value(name, required, (v) => (v.tag === 'text' ? v.val : undefined));
  }
  getInteger(name: string, required: true): number;
  getInteger(name: string, required?: boolean): number | null;
  getInteger(name: string, required = false): number | null {
    return this.value(name, required, (v) => (v.tag === 'integer' ? Number(v.val) : undefined));
  }
  getNumber(name: string, required: true): number;
  getNumber(name: string, required?: boolean): number | null;
  getNumber(name: string, required = false): number | null {
    return this.value(name, required, (v) => (v.tag === 'number' ? v.val : v.tag === 'integer' ? Number(v.val) : undefined));
  }
  getBoolean(name: string, required: true): boolean;
  getBoolean(name: string, required?: boolean): boolean | null;
  getBoolean(name: string, required = false): boolean | null {
    return this.value(name, required, (v) => (v.tag === 'boolean' ? v.val : undefined));
  }

  private id(name: string, required: boolean): string | null {
    return this.value(name, required, (v) => (v.tag === 'id' ? v.val : undefined));
  }

  /** A user option's member (discord.js: `getUser` / `getMember`). */
  getUser(name: string, required = false): Member | null {
    const id = this.id(name, required);
    return id === null ? null : member(this.data.resolved.members.find((m) => m.memberId === id)) ?? null;
  }
  getMember(name: string, required = false): Member | null {
    return this.getUser(name, required);
  }
  getChannel(name: string, required = false): wit.Channel | null {
    const id = this.id(name, required);
    return id === null ? null : this.data.resolved.channels.find((c) => c.channelId === id) ?? null;
  }
  getRole(name: string, required = false): wit.Role | null {
    const id = this.id(name, required);
    return id === null ? null : this.data.resolved.roles.find((r) => r.roleId === id) ?? null;
  }
  getMentionable(name: string, required = false): Member | wit.Role | null {
    const id = this.id(name, required);
    if (id === null) return null;
    const r = this.data.resolved;
    return member(r.members.find((m) => m.memberId === id)) ?? r.roles.find((x) => x.roleId === id) ?? null;
  }
  getAttachment(name: string, required = false): wit.Attachment | null {
    const id = this.id(name, required);
    return id === null ? null : this.data.resolved.attachments.find((a) => a.attachmentId === id) ?? null;
  }

  /** The option being typed (autocomplete): its value, or `{ name, value }` with `full`. */
  getFocused(): string;
  getFocused(full: true): { name: string; value: string };
  getFocused(full = false): string | { name: string; value: string } {
    const o = this.data.options.find((x) => x.focused);
    const value = !o ? '' : o.value.tag === 'text' || o.value.tag === 'id' ? o.value.val : String(o.value.val);
    return full ? { name: o?.name ?? '', value } : value;
  }
}
