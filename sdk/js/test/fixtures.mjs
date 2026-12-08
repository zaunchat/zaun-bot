// WIT-shaped interactions, as the host delivers them.
const member = { memberId: 'M1', displayName: 'Ada', roleIds: [], joinedAt: 1n, botId: undefined, voiceChannel: undefined,
  statusText: undefined, statusEmoji: undefined };
const empty = { members: [], roles: [], channels: [], messages: [], attachments: [] };

function base(data) {
  return { interactionId: 'I1', botId: 'B1', channelId: 'C1', member, appPermissions: 0n, locale: 'en', message: undefined, data, createdAt: 1700000000000n };
}

export const slash = (name, options = [], extra = {}) => base({
  tag: 'command',
  val: { commandId: 'X1', name, kind: 'chat-input', group: undefined, subCommand: undefined, options, resolved: empty, targetId: undefined, ...extra },
});
export const autocomplete = (name, options) => base({
  tag: 'autocomplete',
  val: { commandId: 'X1', name, kind: 'chat-input', group: undefined, subCommand: undefined, options, resolved: empty, targetId: undefined },
});
export const click = (customId, componentType = 2, values = []) => base({ tag: 'component', val: { customId, componentType, values, resolved: empty } });
export const submit = (customId, components, resolved = empty) => base({ tag: 'modal-submit', val: { customId, components, resolved } });
export { member, empty };
