import { host } from './host.mjs';

export const getMember = (...a) => host.call('community.getMember', a);
export const listMembers = (...a) => host.call('community.listMembers', a);
export const getChannel = (...a) => host.call('community.getChannel', a);
export const listChannels = (...a) => host.call('community.listChannels', a);
export const getRole = (...a) => host.call('community.getRole', a);
export const listRoles = (...a) => host.call('community.listRoles', a);
export const addRole = (...a) => host.call('community.addRole', a);
export const removeRole = (...a) => host.call('community.removeRole', a);
export const timeout = (...a) => host.call('community.timeout', a);
export const kick = (...a) => host.call('community.kick', a);
export const ban = (...a) => host.call('community.ban', a);
export const unban = (...a) => host.call('community.unban', a);
export const setDisplayName = (...a) => host.call('community.setDisplayName', a);
export const searchMembers = (...a) => host.call('community.searchMembers', a);
export const membersWithRole = (...a) => host.call('community.membersWithRole', a);
