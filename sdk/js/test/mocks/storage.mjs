import { host } from './host.mjs';

export const get = (...a) => host.call('storage.get', a);
export const set = (...a) => host.call('storage.set', a);
const _delete = (...a) => host.call('storage.delete', a);
export { _delete as delete };
export const listKeys = (...a) => host.call('storage.listKeys', a);
export const increment = (...a) => host.call('storage.increment', a);
export const compareAndSet = (...a) => host.call('storage.compareAndSet', a);
export const setExpiring = (...a) => host.call('storage.setExpiring', a);
