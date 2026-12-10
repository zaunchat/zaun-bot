import { host } from './host.mjs';

export const list = (...a) => host.call('reactions.list', a);
export const remove = (...a) => host.call('reactions.remove', a);
export const clear = (...a) => host.call('reactions.clear', a);
