/** Component interactions: button clicks and select menus. */

import type * as wit from 'zaun:bot/types@1.2.0';
import { Collection } from '../../collection.js';
import { bodyOf } from '../payload.js';
import type { Client } from '../client.js';
import type { Channel } from '../structures/channels.js';
import type { GuildMember } from '../structures/member.js';
import { Message } from '../structures/message.js';
import type { Role } from '../structures/role.js';
import type { User } from '../structures/user.js';
import { InteractionType, ModalCapableInteraction, type InteractionReplyOptions, type InteractionResponse } from './base.js';

/** Component types (the protocol's numbers). */
export const ComponentType = {
  ActionRow: 1, Button: 2, StringSelect: 3, TextInput: 4, UserSelect: 5, RoleSelect: 6,
  MentionableSelect: 7, ChannelSelect: 8, Section: 9, TextDisplay: 10, Thumbnail: 11,
  MediaGallery: 12, File: 13, Separator: 14, Container: 17, Label: 18, FileUpload: 19,
  RadioGroup: 21, CheckboxGroup: 22, Checkbox: 23,
} as const;

/** A click or a choice on one of the bot's messages. */
export class MessageComponentInteraction extends ModalCapableInteraction {
  readonly type = InteractionType.MessageComponent;
  readonly customId: string;
  /** `ComponentType`: 2 button, 3 string select, 5 user, 6 role, 7 mentionable, 8 channel. */
  readonly componentType: number;
  /** The message holding the component. */
  readonly message: Message | null;

  constructor(client: Client, raw: wit.Interaction, readonly component: wit.ComponentData) {
    super(client, raw);
    this.customId = component.customId;
    this.componentType = component.componentType;
    this.message = raw.message ? new Message(client, raw.message) : null;
  }

  override isMessageComponent(): this is MessageComponentInteraction { return true; }

  /** Replaces the message holding the component (it must be the bot's). */
  update(payload: InteractionReplyOptions): Promise<InteractionResponse> {
    return this.respond(() => ({ tag: 'update-message', val: bodyOf(this.channelId, payload) }));
  }

  /** Acknowledges without changing anything yet; finish with `editReply`. */
  deferUpdate(): Promise<InteractionResponse> {
    return this.respond(() => ({ tag: 'deferred-update' }), true);
  }
}

/** A button click. */
export class ButtonInteraction extends MessageComponentInteraction {
  override isButton(): this is ButtonInteraction { return true; }
}

/** Any select menu: `values` are the chosen option values or ids. */
export class AnySelectMenuInteraction extends MessageComponentInteraction {
  override isAnySelectMenu(): this is AnySelectMenuInteraction { return true; }
  get values(): string[] { return this.component.values; }
}

export class StringSelectMenuInteraction extends AnySelectMenuInteraction {
  override isStringSelectMenu(): this is StringSelectMenuInteraction { return true; }
}

export class UserSelectMenuInteraction extends AnySelectMenuInteraction {
  override isUserSelectMenu(): this is UserSelectMenuInteraction { return true; }
  get users(): Collection<string, User> { return new Collection(this.values.map((id) => [id, this.client.users._add(id)] as const)); }
  get members(): Collection<string, GuildMember> {
    return new Collection(this.component.resolved.members.map((m) => [m.memberId, this.client.community.members._add(m)] as const));
  }
}

export class RoleSelectMenuInteraction extends AnySelectMenuInteraction {
  override isRoleSelectMenu(): this is RoleSelectMenuInteraction { return true; }
  get roles(): Collection<string, Role> {
    return new Collection(this.component.resolved.roles.map((r) => [r.roleId, this.client.community.roles._add(r)] as const));
  }
}

export class MentionableSelectMenuInteraction extends AnySelectMenuInteraction {
  override isMentionableSelectMenu(): this is MentionableSelectMenuInteraction { return true; }
  get members(): Collection<string, GuildMember> {
    return new Collection(this.component.resolved.members.map((m) => [m.memberId, this.client.community.members._add(m)] as const));
  }
  get roles(): Collection<string, Role> {
    return new Collection(this.component.resolved.roles.map((r) => [r.roleId, this.client.community.roles._add(r)] as const));
  }
}

export class ChannelSelectMenuInteraction extends AnySelectMenuInteraction {
  override isChannelSelectMenu(): this is ChannelSelectMenuInteraction { return true; }
  get channels(): Collection<string, Channel> {
    return new Collection(this.component.resolved.channels.map((c) => [c.channelId, this.client.channels._add(c)] as const));
  }
}

/** The class for a component interaction's type. */
export function componentInteraction(client: Client, raw: wit.Interaction, data: wit.ComponentData): MessageComponentInteraction {
  switch (data.componentType) {
    case ComponentType.Button: return new ButtonInteraction(client, raw, data);
    case ComponentType.StringSelect: return new StringSelectMenuInteraction(client, raw, data);
    case ComponentType.UserSelect: return new UserSelectMenuInteraction(client, raw, data);
    case ComponentType.RoleSelect: return new RoleSelectMenuInteraction(client, raw, data);
    case ComponentType.MentionableSelect: return new MentionableSelectMenuInteraction(client, raw, data);
    case ComponentType.ChannelSelect: return new ChannelSelectMenuInteraction(client, raw, data);
    default: return new MessageComponentInteraction(client, raw, data);
  }
}
