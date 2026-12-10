import { host } from './host.mjs';

export const create = (...a) => host.call('roles.create', a);
export const edit = (...a) => host.call('roles.edit', a);
const _delete = (...a) => host.call('roles.delete', a);
export { _delete as delete };
export const reorder = (...a) => host.call('roles.reorder', a);
