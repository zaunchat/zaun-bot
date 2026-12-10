/** `interaction.options`: typed reads of a command's options, as objects. */

import type * as wit from 'zaun:bot/types@1.1.0';
import { ZaunValidationError } from '../../errors.js';
import type { Client } from '../client.js';
import { Attachment } from '../structures/attachment.js';
import type { Channel } from '../structures/channels.js';
import type { GuildMember } from '../structures/member.js';
import type { Role } from '../structures/role.js';
import type { User } from '../structures/user.js';

function missing(name: string): never {
  throw new ZaunValidationError(`options.${name}`, 'is required but was not given');
}

/** The options the invoker filled in, the sub-command path, and their resolved objects. */
export class CommandInteractionOptionResolver {
  constructor(readonly client: Client, private readonly command: wit.CommandData, private readonly channelId?: string) {}

  /** Every option as received (a sub-command's are flattened). */
  get data(): readonly wit.ReceivedOption[] {
    return this.command.options;
  }

  getSubcommand(required?: true): string;
  getSubcommand(required: boolean): string | null;
  getSubcommand(required = true): string | null { return this.command.subCommand ?? (required ? missing('subcommand') : null); }
  getSubcommandGroup(required = false): string | null { return this.command.group ?? (required ? missing('subcommand group') : null); }

  getString(name: string, required: true): string;
  getString(name: string, required?: boolean): string | null;
  getString(name: string, required = false): string | null { return this.value(name, required, (v) => (v.tag === 'text' ? v.val : undefined)); }
  getInteger(name: string, required: true): number;
  getInteger(name: string, required?: boolean): number | null;
  getInteger(name: string, required = false): number | null { return this.value(name, required, (v) => (v.tag === 'integer' ? Number(v.val) : undefined)); }
  getNumber(name: string, required: true): number;
  getNumber(name: string, required?: boolean): number | null;
  getNumber(name: string, required = false): number | null { return this.value(name, required, (v) => (v.tag === 'number' ? v.val : v.tag === 'integer' ? Number(v.val) : undefined)); }
  getBoolean(name: string, required: true): boolean;
  getBoolean(name: string, required?: boolean): boolean | null;
  getBoolean(name: string, required = false): boolean | null { return this.value(name, required, (v) => (v.tag === 'boolean' ? v.val : undefined)); }

  /** The option being typed (autocomplete). */
  getFocused(): string;
  getFocused(full: true): { name: string; value: string };
  getFocused(full = false): string | { name: string; value: string } {
    const o = this.command.options.find((x) => x.focused);
    const value = !o ? '' : o.value.tag === 'text' || o.value.tag === 'id' ? o.value.val : String(o.value.val);
    return full ? { name: o?.name ?? '', value } : value;
  }

  private value<T>(name: string, required: boolean, pick: (v: wit.OptionValue) => T | undefined): T | null {
    const o = this.command.options.find((x) => x.name === name);
    const v = o ? pick(o.value) : undefined;
    if (v === undefined) return required ? missing(name) : null;
    return v;
  }

  private id(name: string, required: boolean): string | null {
    const o = this.command.options.find((x) => x.name === name);
    if (o?.value.tag === 'id') return o.value.val;
    return required ? missing(name) : null;
  }

  /** A user option's identity. */
  getUser(name: string, required: true): User;
  getUser(name: string, required?: boolean): User | null;
  getUser(name: string, required = false): User | null {
    const id = this.id(name, required);
    if (id === null) return null;
    this.getMember(name);
    return this.client.users._add(id);
  }

  /** A user option's member, from the interaction's resolved data. */
  getMember(name: string): GuildMember | null {
    const id = this.id(name, false);
    const m = id === null ? undefined : this.command.resolved.members.find((x) => x.memberId === id);
    return m ? this.client.community.members._add(m) : null;
  }

  /** A channel option's channel. */
  getChannel(name: string, required: true): Channel;
  getChannel(name: string, required?: boolean): Channel | null;
  getChannel(name: string, required = false): Channel | null {
    const id = this.id(name, required);
    const c = id === null ? undefined : this.command.resolved.channels.find((x) => x.channelId === id);
    return c ? this.client.channels._add(c) : id === null ? null : this.client.channels._partial(id, 'text');
  }

  /** A role option's role. */
  getRole(name: string, required: true): Role;
  getRole(name: string, required?: boolean): Role | null;
  getRole(name: string, required = false): Role | null {
    const id = this.id(name, required);
    const r = id === null ? undefined : this.command.resolved.roles.find((x) => x.roleId === id);
    return r ? this.client.community.roles._add(r) : null;
  }

  /** A mentionable option's member or role. */
  getMentionable(name: string, required = false): GuildMember | Role | null {
    return this.getMember(name) ?? this.getRole(name, required);
  }

  /** An attachment option's file (described; see `Attachment`). */
  getAttachment(name: string, required: true): Attachment;
  getAttachment(name: string, required?: boolean): Attachment | null;
  getAttachment(name: string, required = false): Attachment | null {
    const id = this.id(name, required);
    const a = id === null ? undefined : this.command.resolved.attachments.find((x) => x.attachmentId === id);
    return a ? new Attachment(a, this.channelId) : null;
  }
}
