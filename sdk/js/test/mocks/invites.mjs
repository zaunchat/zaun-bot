import { host } from './host.mjs';

export const create = (...a) => host.call('invites.create', a);
export const list = (...a) => host.call('invites.list', a);
export const revoke = (...a) => host.call('invites.revoke', a);
export const uses = (...a) => host.call('invites.uses', a);
