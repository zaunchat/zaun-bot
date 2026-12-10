import { host } from './host.mjs';

export const list = (...a) => host.call('expressions.list', a);
export const create = (...a) => host.call('expressions.create', a);
export const edit = (...a) => host.call('expressions.edit', a);
const _delete = (...a) => host.call('expressions.delete', a);
export { _delete as delete };
