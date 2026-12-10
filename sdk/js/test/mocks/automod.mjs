import { host } from './host.mjs';

export const list = (...a) => host.call('automod.list', a);
export const create = (...a) => host.call('automod.create', a);
export const edit = (...a) => host.call('automod.edit', a);
const _delete = (...a) => host.call('automod.delete', a);
export { _delete as delete };
