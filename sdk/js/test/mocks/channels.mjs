import { host } from './host.mjs';

export const create = (...a) => host.call('channels.create', a);
export const edit = (...a) => host.call('channels.edit', a);
const del = (...a) => host.call('channels.delete', a);
export { del as delete };
export const overrides = (...a) => host.call('channels.overrides', a);
export const setOverrides = (...a) => host.call('channels.setOverrides', a);
export const encrypted = (...a) => host.call('channels.encrypted', a);
export const createEncrypted = (...a) => host.call('channels.createEncrypted', a);
